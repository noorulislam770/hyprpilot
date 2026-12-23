//! Self-updater for HyprPilot binaries via GitHub Releases.
//!
//! Checks `https://api.github.com/repos/noorulislam770/hyprpilot/releases/latest`,
//! compares semantic versions against [`crate::APP_VERSION`], downloads the
//! architecture-matched tarball, verifies its SHA-256 digest against
//! `SHA256SUMS.txt`, and atomically replaces the four HyprPilot binaries
//! (`hyprpilot`, `hyprpilot-tui`, `hyprpilot-toggle`, `hyprpilotd`).

use anyhow::{Context, Result, bail};
use futures_util::StreamExt;
use serde::Deserialize;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::APP_VERSION;
use crate::platform::fs::{atomic_replace_file, binary_filename, set_private_dir_perms};

pub const GITHUB_REPO: &str = "noorulislam770/hyprpilot";
pub const RELEASES_API_URL: &str =
    "https://api.github.com/repos/noorulislam770/hyprpilot/releases/latest";
pub const RELEASES_LIST_API_URL: &str =
    "https://api.github.com/repos/noorulislam770/hyprpilot/releases?per_page=30";
pub const RELEASES_PAGE_URL: &str =
    "https://github.com/noorulislam770/hyprpilot/releases/latest";

/// Binaries packaged inside every HyprPilot release archive.
pub const RELEASE_BINARIES: &[&str] = &[
    "hyprpilot",
    "hyprpilot-tui",
    "hyprpilot-toggle",
    "hyprpilotd",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseNoteEntry {
    pub tag_name: String,
    pub version: String,
    pub published_at: String,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateInfo {
    pub current_version: String,
    pub latest_version: String,
    pub tag_name: String,
    pub release_url: String,
    pub release_notes: String,
    pub skipped_releases: Vec<ReleaseNoteEntry>,
    pub cumulative_changelog: String,
    pub tarball_url: Option<String>,
    pub tarball_name: Option<String>,
    pub checksums_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateCheckResult {
    UpToDate {
        current_version: String,
        latest_version: String,
    },
    UpdateAvailable(UpdateInfo),
}

#[derive(Debug, Clone)]
pub struct InstallOutcome {
    pub installed_version: String,
    pub install_dir: PathBuf,
    pub installed_binaries: Vec<String>,
    pub verified_checksum: bool,
}

#[derive(Debug, Deserialize)]
struct GitHubRelease {
    tag_name: String,
    #[serde(default)]
    html_url: String,
    #[serde(default)]
    body: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    published_at: String,
    #[serde(default)]
    assets: Vec<GitHubAsset>,
}

#[derive(Debug, Deserialize)]
struct GitHubAsset {
    name: String,
    browser_download_url: String,
}

/// Returns the current CPU architecture string matching `uname -m` / Rust `ARCH`.
pub fn current_arch() -> &'static str {
    std::env::consts::ARCH
}

/// Returns the release OS slug (`linux`, `macos`, or `windows`).
pub fn current_os() -> &'static str {
    match std::env::consts::OS {
        "macos" => "macos",
        "windows" => "windows",
        _ => "linux",
    }
}

/// Parses a semantic version like `"v0.9.0"`, `"0.10.2"`, or `"0.9.0-rc.1"`.
pub fn parse_semver(raw: &str) -> Option<(u64, u64, u64, bool)> {
    let trimmed = raw.trim().trim_start_matches(['v', 'V']);
    if trimmed.is_empty() {
        return None;
    }
    let (core, is_prerelease) = match trimmed.split_once('-') {
        Some((c, _)) => (c, true),
        None => (trimmed, false),
    };
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    let patch = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    Some((major, minor, patch, is_prerelease))
}

/// Returns `true` when `candidate` is strictly newer than `current`.
pub fn is_newer_version(current: &str, candidate: &str) -> bool {
    let (Some((cmaj, cmin, cpat, cpre)), Some((nmaj, nmin, npat, npre))) =
        (parse_semver(current), parse_semver(candidate))
    else {
        return false;
    };
    match (nmaj, nmin, npat).cmp(&(cmaj, cmin, cpat)) {
        std::cmp::Ordering::Greater => true,
        std::cmp::Ordering::Less => false,
        // A stable release (npre == false) is newer than a prerelease of the same version.
        std::cmp::Ordering::Equal => cpre && !npre,
    }
}

/// Parses a GitHub Releases API JSON payload and selects the archive + checksum assets for `arch` on Linux.
pub fn parse_github_release_json(json: &str, arch: &str) -> Result<UpdateInfo> {
    parse_github_release_json_for(json, "linux", arch)
}

/// Parses a GitHub Releases API JSON payload and selects the archive + checksum assets for `(os, arch)`.
pub fn parse_github_release_json_for(json: &str, os: &str, arch: &str) -> Result<UpdateInfo> {
    let release: GitHubRelease =
        serde_json::from_str(json).context("failed to parse GitHub release JSON")?;
    build_update_info_from_release(&release, APP_VERSION, os, arch)
}

fn build_update_info_from_release(
    release: &GitHubRelease,
    current_version: &str,
    os: &str,
    arch: &str,
) -> Result<UpdateInfo> {
    build_update_info_from_release_with_edition(
        release,
        current_version,
        os,
        arch,
        cfg!(not(feature = "gui")),
    )
}

fn build_update_info_from_release_with_edition(
    release: &GitHubRelease,
    current_version: &str,
    os: &str,
    arch: &str,
    tui_only: bool,
) -> Result<UpdateInfo> {
    let tag_name = release.tag_name.trim().to_string();
    let latest_version = tag_name.trim_start_matches(['v', 'V']).to_string();
    if latest_version.is_empty() {
        bail!("GitHub release response contained an empty tag_name");
    }

    let ext = if os == "windows" { "zip" } else { "tar.gz" };
    let versioned_pkg = format!("hyprpilot-{tag_name}-{os}-{arch}.{ext}");
    let generic_pkg = format!("hyprpilot-{os}-{arch}.{ext}");

    let pkg_asset = if os == "linux" && tui_only {
        let versioned_tui = format!("hyprpilot-{tag_name}-{os}-{arch}-tui.{ext}");
        let generic_tui = format!("hyprpilot-{os}-{arch}-tui.{ext}");
        release
            .assets
            .iter()
            .find(|a| a.name == versioned_tui)
            .or_else(|| release.assets.iter().find(|a| a.name == generic_tui))
            .or_else(|| release.assets.iter().find(|a| a.name == versioned_pkg))
            .or_else(|| release.assets.iter().find(|a| a.name == generic_pkg))
    } else {
        release
            .assets
            .iter()
            .find(|a| a.name == versioned_pkg)
            .or_else(|| release.assets.iter().find(|a| a.name == generic_pkg))
    };

    let checksum_asset = release
        .assets
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case("SHA256SUMS.txt"));

    let release_url = if release.html_url.trim().is_empty() {
        format!("https://github.com/{GITHUB_REPO}/releases/tag/{tag_name}")
    } else {
        release.html_url.clone()
    };

    let release_notes = release.body.trim().to_string();
    Ok(UpdateInfo {
        current_version: current_version.to_string(),
        latest_version,
        tag_name,
        release_url,
        cumulative_changelog: release_notes.clone(),
        release_notes,
        skipped_releases: Vec::new(),
        tarball_url: pkg_asset.map(|a| a.browser_download_url.clone()),
        tarball_name: pkg_asset.map(|a| a.name.clone()),
        checksums_url: checksum_asset.map(|a| a.browser_download_url.clone()),
    })
}

fn compare_semver_desc(a: &str, b: &str) -> std::cmp::Ordering {
    let pa = parse_semver(a).unwrap_or((0, 0, 0, true));
    let pb = parse_semver(b).unwrap_or((0, 0, 0, true));
    match (pb.0, pb.1, pb.2).cmp(&(pa.0, pa.1, pa.2)) {
        std::cmp::Ordering::Equal => pa.3.cmp(&pb.3),
        ord => ord,
    }
}

/// Parses a GitHub Releases list JSON array, finds the newest non-draft release strictly newer than
/// `current_version`, and aggregates changelogs for all skipped versions in between.
pub fn parse_github_releases_list_for(
    json: &str,
    current_version: &str,
    os: &str,
    arch: &str,
) -> Result<Option<UpdateInfo>> {
    let releases: Vec<GitHubRelease> =
        serde_json::from_str(json).context("failed to parse GitHub releases list JSON")?;
    let mut eligible: Vec<&GitHubRelease> = releases
        .iter()
        .filter(|r| !r.draft && !r.prerelease && parse_semver(&r.tag_name).is_some())
        .collect();
    eligible.sort_by(|a, b| compare_semver_desc(&a.tag_name, &b.tag_name));

    let Some(latest_rel) = eligible.first().copied() else {
        return Ok(None);
    };
    if !is_newer_version(current_version, &latest_rel.tag_name) {
        return Ok(None);
    }

    let mut info = build_update_info_from_release(latest_rel, current_version, os, arch)?;
    let mut skipped = Vec::new();
    let mut sections = Vec::new();
    for rel in eligible {
        if !is_newer_version(current_version, &rel.tag_name) {
            break;
        }
        let tag = rel.tag_name.trim().to_string();
        let ver = tag.trim_start_matches(['v', 'V']).to_string();
        let body = rel.body.trim().to_string();
        let published = rel.published_at.trim().to_string();
        let header = match published.get(..10).filter(|d| !d.is_empty()) {
            Some(day) => format!("## {tag} ({day})"),
            None => format!("## {tag}"),
        };
        if body.is_empty() {
            sections.push(header);
        } else {
            sections.push(format!("{header}\n\n{body}"));
        }
        skipped.push(ReleaseNoteEntry {
            tag_name: tag,
            version: ver,
            published_at: published,
            body,
        });
    }
    info.cumulative_changelog = if sections.is_empty() {
        info.release_notes.clone()
    } else {
        sections.join("\n\n---\n\n")
    };
    info.skipped_releases = skipped;
    Ok(Some(info))
}

/// Extracts all `## [X.Y.Z]` sections from a `CHANGELOG.md` document where `current < version <= latest`.
pub fn extract_changelog_range(changelog_md: &str, current: &str, latest: &str) -> String {
    let mut sections: Vec<String> = Vec::new();
    let mut cur_heading: Option<String> = None;
    let mut cur_include = false;
    let mut cur_lines: Vec<&str> = Vec::new();

    let flush = |heading: &mut Option<String>,
                 include: &mut bool,
                 buf: &mut Vec<&str>,
                 out: &mut Vec<String>| {
        if let Some(h) = heading.take() {
            if *include {
                let body = buf.join("\n").trim().to_string();
                if body.is_empty() {
                    out.push(h);
                } else {
                    out.push(format!("{h}\n\n{body}"));
                }
            }
        }
        *include = false;
        buf.clear();
    };

    for line in changelog_md.lines() {
        let trimmed = line.trim();
        if let Some(after) = trimmed.strip_prefix("## [") {
            flush(&mut cur_heading, &mut cur_include, &mut cur_lines, &mut sections);
            if let Some(end_br) = after.find(']') {
                let ver = &after[..end_br];
                if parse_semver(ver).is_some()
                    && is_newer_version(current, ver)
                    && !is_newer_version(latest, ver)
                {
                    cur_heading = Some(trimmed.to_string());
                    cur_include = true;
                }
            }
        } else if cur_include && trimmed != "---" {
            cur_lines.push(line);
        }
    }
    flush(&mut cur_heading, &mut cur_include, &mut cur_lines, &mut sections);
    sections.join("\n\n---\n\n")
}

/// Verifies `actual_sha256` against the matching entry for `filename` in a `sha256sum` manifest.
pub fn verify_checksum_manifest(
    manifest: &str,
    filename: &str,
    actual_sha256: &str,
) -> Result<()> {
    let expected = manifest
        .lines()
        .find_map(|line| {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                return None;
            }
            let mut parts = trimmed.split_whitespace();
            let hash = parts.next()?;
            let name = parts.next()?.trim_start_matches('*');
            if name == filename {
                Some(hash.to_ascii_lowercase())
            } else {
                None
            }
        })
        .with_context(|| format!("checksum entry for '{filename}' not found in SHA256SUMS.txt"))?;

    let actual = actual_sha256.trim().to_ascii_lowercase();
    if actual != expected {
        bail!(
            "SHA-256 checksum mismatch for {filename}: expected {expected}, got {actual}"
        );
    }
    Ok(())
}

/// Returns `true` when a raw Windows path string points inside `Program Files`.
pub fn is_protected_windows_install_dir(raw: &str) -> bool {
    let norm = raw.replace('\\', "/").to_ascii_lowercase();
    norm.contains("/program files/")
        || norm.ends_with("/program files")
        || norm.contains("/program files (x86)/")
        || norm.ends_with("/program files (x86)")
}

/// Returns `true` when `path` is a system/admin-owned installation directory.
pub fn is_protected_install_dir(path: &Path) -> bool {
    let s = path.to_string_lossy();
    if cfg!(target_os = "windows") || is_protected_windows_install_dir(&s) {
        return is_protected_windows_install_dir(&s);
    }
    let norm = s.as_ref();
    norm == "/usr/bin"
        || norm.starts_with("/usr/bin/")
        || norm == "/usr/local/bin"
        || norm.starts_with("/usr/local/bin/")
        || norm == "/opt"
        || norm.starts_with("/opt/")
}

/// Determines the target directory where updated HyprPilot binaries should be installed,
/// returning an actionable error when the running installation resides in a protected
/// system directory without write permission.
pub fn resolve_install_dir_checked() -> Result<PathBuf> {
    if let Ok(explicit) = std::env::var("HYPRPILOT_INSTALL_DIR") {
        let p = PathBuf::from(explicit.trim());
        if !p.as_os_str().is_empty() {
            return Ok(p);
        }
    }

    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            let parent_str = parent.to_string_lossy().replace('\\', "/");
            let is_cargo_target =
                parent_str.ends_with("/target/debug") || parent_str.ends_with("/target/release");
            if !is_cargo_target {
                if dir_is_writable(parent) {
                    return Ok(parent.to_path_buf());
                }
                if is_protected_install_dir(parent) {
                    if cfg!(target_os = "windows") {
                        bail!(
                            "HyprPilot is installed in {} which requires Administrator permission to update. Open PowerShell as Administrator and run install-windows.ps1 or 'hyprpilot-tui --update'.",
                            parent.display()
                        );
                    }
                    bail!(
                        "HyprPilot is installed in {} which requires elevated permissions to update. Run 'sudo hyprpilot --update' or re-run 'sudo ./install.sh --system'.",
                        parent.display()
                    );
                }
            }
        }
    }

    Ok(dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".local")
        .join("bin"))
}

/// Determines the target directory where updated HyprPilot binaries should be installed.
///
/// Prefers the directory of the running binary if writable and not inside a Cargo `target/`
/// build tree; otherwise falls back to `~/.local/bin`.
pub fn resolve_install_dir() -> PathBuf {
    resolve_install_dir_checked().unwrap_or_else(|_| {
        dirs::home_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join(".local")
            .join("bin")
    })
}

fn dir_is_writable(dir: &Path) -> bool {
    if !dir.is_dir() {
        return false;
    }
    let probe = dir.join(format!(".hyprpilot-write-probe-{}", std::process::id()));
    match fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&probe)
    {
        Ok(_) => {
            let _ = fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

fn build_http_client(timeout_secs: u64) -> Result<reqwest::Client> {
    reqwest::Client::builder()
        .user_agent(format!("HyprPilot/{APP_VERSION} (+https://github.com/{GITHUB_REPO})"))
        .timeout(Duration::from_secs(timeout_secs))
        .build()
        .context("failed to initialize HTTP client")
}

/// Asynchronously queries GitHub Releases for the latest HyprPilot version and aggregates
/// changelogs across all skipped versions between [`crate::APP_VERSION`] and latest.
pub async fn check_for_update() -> Result<UpdateCheckResult> {
    let client = build_http_client(12)?;
    let list_resp = client
        .get(RELEASES_LIST_API_URL)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .context("failed to reach GitHub Releases API")?;

    if list_resp.status() == reqwest::StatusCode::FORBIDDEN {
        bail!(
            "GitHub Releases API rate limit exceeded (HTTP 403) — visit {RELEASES_PAGE_URL} to check manually"
        );
    }

    let mut info_opt = if list_resp.status().is_success() {
        let body = list_resp
            .text()
            .await
            .context("failed to read GitHub Releases list")?;
        parse_github_releases_list_for(&body, APP_VERSION, current_os(), current_arch())?
    } else {
        None
    };

    if info_opt.is_none() {
        let resp = client
            .get(RELEASES_API_URL)
            .header("Accept", "application/vnd.github+json")
            .send()
            .await
            .context("failed to reach GitHub Releases API")?;
        if resp.status() == reqwest::StatusCode::FORBIDDEN {
            bail!(
                "GitHub Releases API rate limit exceeded (HTTP 403) — visit {RELEASES_PAGE_URL} to check manually"
            );
        }
        if !resp.status().is_success() {
            bail!("GitHub Releases API returned HTTP {}", resp.status());
        }
        let body = resp
            .text()
            .await
            .context("failed to read GitHub Releases response")?;
        let single = parse_github_release_json_for(&body, current_os(), current_arch())?;
        if !is_newer_version(&single.current_version, &single.latest_version) {
            return Ok(UpdateCheckResult::UpToDate {
                current_version: single.current_version,
                latest_version: single.latest_version,
            });
        }
        info_opt = Some(single);
    }

    let mut info = info_opt.expect("checked Some above");
    // Enrich with raw CHANGELOG.md from the target release tag if multiple versions were skipped
    // or GitHub release bodies were sparse.
    let needs_changelog_enrichment = info.skipped_releases.iter().any(|r| r.body.trim().is_empty())
        || info.cumulative_changelog.trim().is_empty()
        || info.skipped_releases.len() <= 1;
    if needs_changelog_enrichment {
        let changelog_url = format!(
            "https://raw.githubusercontent.com/{GITHUB_REPO}/{}/CHANGELOG.md",
            info.tag_name
        );
        if let Ok(cl_resp) = client
            .get(&changelog_url)
            .timeout(Duration::from_secs(6))
            .send()
            .await
        {
            if cl_resp.status().is_success() {
                if let Ok(cl_text) = cl_resp.text().await {
                    let extracted = extract_changelog_range(
                        &cl_text,
                        &info.current_version,
                        &info.latest_version,
                    );
                    if !extracted.trim().is_empty() {
                        info.cumulative_changelog = extracted;
                    }
                }
            }
        }
    }

    Ok(UpdateCheckResult::UpdateAvailable(info))
}

/// Blocking wrapper around [`check_for_update`] safe to invoke from a background OS thread or CLI.
pub fn check_for_update_blocking() -> Result<UpdateCheckResult> {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .context("failed to build async runtime for update check")?;
    rt.block_on(check_for_update())
}

struct TempDirGuard(PathBuf);

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn make_temp_dir() -> Result<TempDirGuard> {
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    let path = std::env::temp_dir().join(format!("hyprpilot-update-{}-{ts}", std::process::id()));
    fs::create_dir_all(&path)
        .with_context(|| format!("failed to create temp update dir {}", path.display()))?;
    set_private_dir_perms(&path);
    Ok(TempDirGuard(path))
}

/// Pure-Rust FIPS 180-4 SHA-256 digest (lowercase hex), avoiding external CLI dependencies.
pub fn sha256_bytes(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut padded = Vec::with_capacity((data.len() + 9).div_ceil(64) * 64);
    padded.extend_from_slice(data);
    padded.push(0x80);
    while (padded.len() % 64) != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in padded.chunks_exact(64) {
        let mut w = [0u32; 64];
        for (i, word) in chunk.chunks_exact(4).enumerate() {
            w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        for (slot, delta) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *slot = slot.wrapping_add(delta);
        }
    }
    let mut out = String::with_capacity(64);
    for word in h {
        use std::fmt::Write as _;
        let _ = write!(out, "{word:08x}");
    }
    out
}

fn sha256_file(path: &Path) -> Result<String> {
    let mut f = fs::File::open(path)
        .with_context(|| format!("failed to open {} for SHA-256 verification", path.display()))?;
    let mut buf = Vec::new();
    f.read_to_end(&mut buf)?;
    Ok(sha256_bytes(&buf))
}

fn extract_release_archive(archive_path: &Path, extract_dir: &Path) -> Result<()> {
    let is_zip = archive_path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("zip"));

    if is_zip {
        // Windows 10/11 ships bsdtar (`tar -xf` handles .zip); fall back to PowerShell Expand-Archive.
        let tar_res = Command::new("tar")
            .arg("-xf")
            .arg(archive_path)
            .arg("-C")
            .arg(extract_dir)
            .output();
        if tar_res.as_ref().is_ok_and(|o| o.status.success()) {
            return Ok(());
        }
        #[cfg(windows)]
        {
            let ps_out = Command::new("powershell")
                .args([
                    "-NoProfile",
                    "-Command",
                    &format!(
                        "Expand-Archive -LiteralPath '{}' -DestinationPath '{}' -Force",
                        archive_path.display(),
                        extract_dir.display()
                    ),
                ])
                .output()
                .context("failed to run PowerShell Expand-Archive")?;
            if ps_out.status.success() {
                return Ok(());
            }
            bail!(
                "Expand-Archive failed: {}",
                String::from_utf8_lossy(&ps_out.stderr).trim()
            );
        }
        #[cfg(not(windows))]
        {
            let unzip_out = Command::new("unzip")
                .arg("-qo")
                .arg(archive_path)
                .arg("-d")
                .arg(extract_dir)
                .output()
                .context("failed to extract .zip archive (tried tar and unzip)")?;
            if !unzip_out.status.success() {
                bail!(
                    "unzip failed: {}",
                    String::from_utf8_lossy(&unzip_out.stderr).trim()
                );
            }
            Ok(())
        }
    } else {
        let tar_out = Command::new("tar")
            .arg("-xzf")
            .arg(archive_path)
            .arg("-C")
            .arg(extract_dir)
            .output()
            .context("failed to run 'tar' to extract release archive")?;
        if !tar_out.status.success() {
            bail!(
                "tar extraction failed: {}",
                String::from_utf8_lossy(&tar_out.stderr).trim()
            );
        }
        Ok(())
    }
}

/// Downloads, SHA-256 verifies, extracts, and atomically installs all HyprPilot binaries.
pub async fn download_and_install<F>(info: &UpdateInfo, mut on_progress: F) -> Result<InstallOutcome>
where
    F: FnMut(&str),
{
    let tarball_url = info.tarball_url.as_deref().with_context(|| {
        format!(
            "No prebuilt {}-{} archive found for {}. Download manually from {}",
            current_os(),
            current_arch(),
            info.tag_name,
            info.release_url
        )
    })?;
    let tarball_name = info
        .tarball_name
        .as_deref()
        .unwrap_or("hyprpilot-release.tar.gz");

    let tmp = make_temp_dir()?;
    let tar_path = tmp.0.join(tarball_name);
    let extract_dir = tmp.0.join("extracted");
    fs::create_dir_all(&extract_dir)?;

    let client = build_http_client(180)?;

    on_progress(&format!("Downloading {}...", info.tag_name));
    let resp = client
        .get(tarball_url)
        .send()
        .await
        .with_context(|| format!("failed to download {tarball_url}"))?;
    if !resp.status().is_success() {
        bail!("download failed with HTTP {}", resp.status());
    }
    let total_bytes = resp.content_length();
    let mut file = fs::File::create(&tar_path)
        .with_context(|| format!("failed to create {}", tar_path.display()))?;
    let mut downloaded: u64 = 0;
    let mut last_pct: u64 = 0;
    let mut stream = resp.bytes_stream();
    while let Some(chunk) = stream.next().await {
        let bytes = chunk.context("error while streaming release archive")?;
        file.write_all(&bytes)?;
        downloaded += bytes.len() as u64;
        if let Some(total) = total_bytes.filter(|&t| t > 0) {
            let pct = (downloaded.saturating_mul(100)) / total;
            if pct >= last_pct + 10 || pct == 100 {
                last_pct = pct;
                on_progress(&format!("Downloading {}... {pct}%", info.tag_name));
            }
        }
    }
    file.flush()?;
    drop(file);

    let mut verified_checksum = false;
    if let Some(checksums_url) = info.checksums_url.as_deref() {
        on_progress("Verifying SHA-256 checksum...");
        let sum_resp = client
            .get(checksums_url)
            .send()
            .await
            .context("failed to download SHA256SUMS.txt")?;
        if !sum_resp.status().is_success() {
            bail!("failed to fetch SHA256SUMS.txt (HTTP {})", sum_resp.status());
        }
        let manifest = sum_resp.text().await?;
        let actual = sha256_file(&tar_path)?;
        verify_checksum_manifest(&manifest, tarball_name, &actual)?;
        verified_checksum = true;
    }

    on_progress("Extracting release archive...");
    extract_release_archive(&tar_path, &extract_dir)?;

    // Release archives contain a single top-level directory `hyprpilot-<tag>-<os>-<arch>/`.
    let source_root = find_extracted_root(&extract_dir);

    let install_dir = resolve_install_dir_checked()?;
    fs::create_dir_all(&install_dir)
        .with_context(|| format!("failed to create install directory {}", install_dir.display()))?;

    on_progress(&format!("Installing binaries to {}...", install_dir.display()));
    let mut installed_binaries = Vec::new();
    for bin in RELEASE_BINARIES {
        let bin_file = binary_filename(bin);
        let src = source_root.join(&bin_file);
        if !src.is_file() {
            continue;
        }
        let dst = install_dir.join(&bin_file);
        atomic_replace_file(&src, &dst, true)?;
        installed_binaries.push(bin_file);
    }

    if installed_binaries.is_empty() {
        bail!(
            "release archive did not contain any HyprPilot binaries under {}",
            source_root.display()
        );
    }

    // Keep any existing duplicate HyprPilot binaries in writable PATH dirs / ~/.local/bin in sync
    // so GUI, TUI, toggle, and daemon never diverge across versions.
    sync_existing_binary_mirrors(&source_root, &install_dir);

    #[cfg(target_os = "windows")]
    sync_windows_runtime_assets(&source_root, &install_dir);

    // Also update the SVG icon if bundled in the release archive.
    let icon_src = source_root.join("dev.noor.HyprPilot.svg");
    if icon_src.is_file() {
        if let Some(data_dir) = dirs::data_local_dir() {
            let icon_dir = data_dir.join("icons/hicolor/scalable/apps");
            if fs::create_dir_all(&icon_dir).is_ok() {
                let _ = atomic_replace_file(&icon_src, &icon_dir.join("dev.noor.HyprPilot.svg"), false);
            }
        }
    }

    // Stop any running pre-upgrade `hyprpilotd` so the next client connect / restart uses the new daemon.
    crate::daemon::stop_running_daemon_for_upgrade();

    on_progress(&format!("Updated to v{}!", info.latest_version));
    Ok(InstallOutcome {
        installed_version: info.latest_version.clone(),
        install_dir,
        installed_binaries,
        verified_checksum,
    })
}

/// Blocking wrapper around [`download_and_install`].
pub fn download_and_install_blocking<F>(info: &UpdateInfo, on_progress: F) -> Result<InstallOutcome>
where
    F: FnMut(&str),
{
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .context("failed to build async runtime for update install")?;
    rt.block_on(download_and_install(info, on_progress))
}

fn sync_existing_binary_mirrors(source_root: &Path, primary_dir: &Path) {
    let primary_canon = fs::canonicalize(primary_dir).unwrap_or_else(|_| primary_dir.to_path_buf());
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(home) = dirs::home_dir() {
        candidates.push(home.join(".local").join("bin"));
    }
    if let Some(path_var) = std::env::var_os("PATH") {
        candidates.extend(std::env::split_paths(&path_var));
    }
    let mut seen = std::collections::HashSet::new();
    seen.insert(primary_canon);
    for dir in candidates {
        let Ok(canon) = fs::canonicalize(&dir) else {
            continue;
        };
        if !seen.insert(canon) || !dir_is_writable(&dir) {
            continue;
        }
        for bin in RELEASE_BINARIES {
            let bin_file = binary_filename(bin);
            let dst = dir.join(&bin_file);
            let src = source_root.join(&bin_file);
            if dst.is_file() && src.is_file() {
                let _ = atomic_replace_file(&src, &dst, true);
            }
        }
    }
}

#[cfg(target_os = "windows")]
fn sync_windows_runtime_assets(source_root: &Path, install_dir: &Path) {
    if let Ok(entries) = fs::read_dir(source_root) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file()
                && path
                    .extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| e.eq_ignore_ascii_case("dll"))
            {
                if let Some(name) = path.file_name() {
                    let _ = atomic_replace_file(&path, &install_dir.join(name), false);
                }
            }
        }
    }
    for subdir in ["share", "lib", "etc"] {
        let src_sub = source_root.join(subdir);
        if src_sub.is_dir() {
            let _ = copy_dir_recursive(&src_sub, &install_dir.join(subdir));
        }
    }
}

#[cfg(target_os = "windows")]
fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let sp = entry.path();
        let dp = dst.join(entry.file_name());
        if sp.is_dir() {
            copy_dir_recursive(&sp, &dp)?;
        } else if sp.is_file() {
            let _ = atomic_replace_file(&sp, &dp, false);
        }
    }
    Ok(())
}

fn find_extracted_root(extract_dir: &Path) -> PathBuf {
    let probe_bin = binary_filename("hyprpilot-tui");
    if extract_dir.join(&probe_bin).is_file() {
        return extract_dir.to_path_buf();
    }
    if let Ok(entries) = fs::read_dir(extract_dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() && p.join(&probe_bin).is_file() {
                return p;
            }
        }
    }
    extract_dir.to_path_buf()
}

/// CLI helper for `--check-update` across `hyprpilot` and `hyprpilot-tui`.
pub fn run_cli_check_update() -> Result<()> {
    println!("Checking for HyprPilot updates (current: v{APP_VERSION})...");
    match check_for_update_blocking()? {
        UpdateCheckResult::UpToDate {
            current_version,
            latest_version,
        } => {
            println!("HyprPilot is up to date (v{current_version}, latest: v{latest_version}).");
        }
        UpdateCheckResult::UpdateAvailable(info) => {
            println!(
                "Update available: v{} -> v{} ({})",
                info.current_version, info.latest_version, info.release_url
            );
            println!("Run 'hyprpilot --update' or 'hyprpilot-tui --update' to download and install.");
        }
    }
    Ok(())
}

/// CLI helper for `--update` across `hyprpilot` and `hyprpilot-tui`.
pub fn run_cli_update() -> Result<()> {
    println!("Checking for HyprPilot updates (current: v{APP_VERSION})...");
    match check_for_update_blocking()? {
        UpdateCheckResult::UpToDate {
            current_version,
            latest_version,
        } => {
            println!("Already on the latest version (v{current_version}, latest: v{latest_version}).");
            Ok(())
        }
        UpdateCheckResult::UpdateAvailable(info) => {
            println!(
                "Found HyprPilot {} (current: v{}).",
                info.tag_name, info.current_version
            );
            let outcome = download_and_install_blocking(&info, |msg| {
                println!("  {msg}");
            })?;
            println!(
                "Installed v{} ({}) into {}.",
                outcome.installed_version,
                outcome.installed_binaries.join(", "),
                outcome.install_dir.display()
            );
            if outcome.verified_checksum {
                println!("SHA-256 checksum verified.");
            }
            println!(
                "Restart any running HyprPilot GUI ('hyprpilot --quit') or TUI to use v{}.",
                outcome.installed_version
            );
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_comparison_handles_v_prefix_and_numeric_order() {
        assert!(is_newer_version("0.9.0", "0.10.0"));
        assert!(is_newer_version("v0.9.0", "v1.0.0"));
        assert!(is_newer_version("0.9.0-rc.1", "0.9.0"));
        assert!(!is_newer_version("0.9.0", "0.9.0"));
        assert!(!is_newer_version("0.10.0", "0.9.9"));
        assert!(!is_newer_version("0.9.0", "0.9.0-rc.2"));
    }

    #[test]
    fn parses_github_release_and_picks_matching_arch_assets() {
        let json = r###"{
            "tag_name": "v0.10.0",
            "html_url": "https://github.com/noorulislam770/hyprpilot/releases/tag/v0.10.0",
            "body": "## Highlights\n- Built-in updater",
            "assets": [
                {"name": "SHA256SUMS.txt", "browser_download_url": "https://example.com/SHA256SUMS.txt"},
                {"name": "hyprpilot-v0.10.0-linux-x86_64.tar.gz", "browser_download_url": "https://example.com/tar.gz"},
                {"name": "hyprpilot-linux-x86_64.tar.gz", "browser_download_url": "https://example.com/generic.tar.gz"}
            ]
        }"###;
        let info = parse_github_release_json(json, "x86_64").unwrap();
        assert_eq!(info.latest_version, "0.10.0");
        assert_eq!(info.tag_name, "v0.10.0");
        assert_eq!(
            info.tarball_name.as_deref(),
            Some("hyprpilot-v0.10.0-linux-x86_64.tar.gz")
        );
        assert_eq!(
            info.checksums_url.as_deref(),
            Some("https://example.com/SHA256SUMS.txt")
        );
        assert!(info.release_notes.contains("Built-in updater"));
    }

    #[test]
    fn tui_only_linux_updater_prefers_tui_tarball_with_fallback() {
        let with_tui: GitHubRelease = serde_json::from_str(
            r#"{
                "tag_name": "v0.35.0",
                "html_url": "https://example.com/v0.35.0",
                "body": "Notes",
                "assets": [
                    {"name": "hyprpilot-v0.35.0-linux-x86_64.tar.gz", "browser_download_url": "https://example.com/full.tar.gz"},
                    {"name": "hyprpilot-v0.35.0-linux-x86_64-tui.tar.gz", "browser_download_url": "https://example.com/tui.tar.gz"}
                ]
            }"#,
        )
        .unwrap();
        let tui_info =
            build_update_info_from_release_with_edition(&with_tui, "0.34.1", "linux", "x86_64", true)
                .unwrap();
        assert_eq!(
            tui_info.tarball_name.as_deref(),
            Some("hyprpilot-v0.35.0-linux-x86_64-tui.tar.gz")
        );
        let gui_info =
            build_update_info_from_release_with_edition(&with_tui, "0.34.1", "linux", "x86_64", false)
                .unwrap();
        assert_eq!(
            gui_info.tarball_name.as_deref(),
            Some("hyprpilot-v0.35.0-linux-x86_64.tar.gz")
        );

        let fallback_only: GitHubRelease = serde_json::from_str(
            r#"{
                "tag_name": "v0.35.0",
                "html_url": "https://example.com/v0.35.0",
                "body": "Notes",
                "assets": [
                    {"name": "hyprpilot-v0.35.0-linux-x86_64.tar.gz", "browser_download_url": "https://example.com/full.tar.gz"}
                ]
            }"#,
        )
        .unwrap();
        let fb_info = build_update_info_from_release_with_edition(
            &fallback_only,
            "0.34.1",
            "linux",
            "x86_64",
            true,
        )
        .unwrap();
        assert_eq!(
            fb_info.tarball_name.as_deref(),
            Some("hyprpilot-v0.35.0-linux-x86_64.tar.gz")
        );
    }

    #[test]
    fn pure_rust_sha256_matches_nist_vectors() {
        assert_eq!(
            sha256_bytes(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_bytes(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn checksum_manifest_verification_catches_mismatch() {
        let manifest = "aaaa1111  hyprpilot-v0.10.0-linux-x86_64.tar.gz\nbbbb2222  other.bin\n";
        assert!(verify_checksum_manifest(
            manifest,
            "hyprpilot-v0.10.0-linux-x86_64.tar.gz",
            "AAAA1111"
        )
        .is_ok());
        assert!(verify_checksum_manifest(
            manifest,
            "hyprpilot-v0.10.0-linux-x86_64.tar.gz",
            "deadbeef"
        )
        .is_err());
        assert!(verify_checksum_manifest(manifest, "missing.tar.gz", "aaaa1111").is_err());
    }

    #[test]
    fn aggregates_cumulative_changelog_across_skipped_versions() {
        let list_json = r#"[
          {"tag_name": "v0.21.0", "published_at": "2026-12-12T10:00:00Z", "body": "- Live Web Search", "assets": []},
          {"tag_name": "v0.20.0", "published_at": "2026-12-12T02:00:00Z", "body": "- Visual Overhaul", "assets": []},
          {"tag_name": "v0.19.0", "published_at": "2026-12-11T10:00:00Z", "body": "- Agent Mode", "assets": []},
          {"tag_name": "v0.14.0", "published_at": "2026-12-01T10:00:00Z", "body": "- Attachments", "assets": []},
          {"tag_name": "v0.22.0-beta.1", "prerelease": true, "body": "- Ignored prerelease", "assets": []}
        ]"#;
        let info = parse_github_releases_list_for(list_json, "0.14.0", "linux", "x86_64")
            .unwrap()
            .expect("update expected");
        assert_eq!(info.tag_name, "v0.21.0");
        assert_eq!(info.skipped_releases.len(), 3);
        assert!(info.cumulative_changelog.contains("v0.21.0"));
        assert!(info.cumulative_changelog.contains("v0.20.0"));
        assert!(info.cumulative_changelog.contains("v0.19.0"));
        assert!(!info.cumulative_changelog.contains("v0.14.0"));
        assert!(!info.cumulative_changelog.contains("v0.22.0-beta.1"));
    }

    #[test]
    fn extracts_changelog_md_range_between_versions() {
        let cl = "# Changelog\n\n## [0.20.0] - 2026-12-12\n- Visual polish\n---\n## [0.19.0] - 2026-12-11\n- Agent Mode\n---\n## [0.14.0] - 2026-12-01\n- Attachments\n";
        let out = extract_changelog_range(cl, "0.14.0", "0.20.0");
        assert!(out.contains("0.20.0") && out.contains("Visual polish"));
        assert!(out.contains("0.19.0") && out.contains("Agent Mode"));
        assert!(!out.contains("0.14.0"));
    }

    #[test]
    fn protected_windows_install_dir_detection() {
        assert!(is_protected_windows_install_dir(
            r"C:\Program Files\HyprPilot"
        ));
        assert!(is_protected_windows_install_dir(
            r"C:\Program Files (x86)\HyprPilot"
        ));
        assert!(!is_protected_windows_install_dir(
            r"C:\Users\Alice\.local\bin"
        ));
    }
}
