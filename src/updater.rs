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
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::APP_VERSION;

pub const GITHUB_REPO: &str = "noorulislam770/hyprpilot";
pub const RELEASES_API_URL: &str =
    "https://api.github.com/repos/noorulislam770/hyprpilot/releases/latest";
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
pub struct UpdateInfo {
    pub current_version: String,
    pub latest_version: String,
    pub tag_name: String,
    pub release_url: String,
    pub release_notes: String,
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

/// Parses a GitHub Releases API JSON payload and selects the tarball + checksum assets for `arch`.
pub fn parse_github_release_json(json: &str, arch: &str) -> Result<UpdateInfo> {
    let release: GitHubRelease =
        serde_json::from_str(json).context("failed to parse GitHub release JSON")?;
    let tag_name = release.tag_name.trim().to_string();
    let latest_version = tag_name.trim_start_matches(['v', 'V']).to_string();
    if latest_version.is_empty() {
        bail!("GitHub release response contained an empty tag_name");
    }

    let versioned_tar = format!("hyprpilot-{tag_name}-linux-{arch}.tar.gz");
    let generic_tar = format!("hyprpilot-linux-{arch}.tar.gz");

    let tar_asset = release
        .assets
        .iter()
        .find(|a| a.name == versioned_tar)
        .or_else(|| release.assets.iter().find(|a| a.name == generic_tar));

    let checksum_asset = release
        .assets
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case("SHA256SUMS.txt"));

    let release_url = if release.html_url.trim().is_empty() {
        format!("https://github.com/{GITHUB_REPO}/releases/tag/{tag_name}")
    } else {
        release.html_url
    };

    Ok(UpdateInfo {
        current_version: APP_VERSION.to_string(),
        latest_version,
        tag_name,
        release_url,
        release_notes: release.body.trim().to_string(),
        tarball_url: tar_asset.map(|a| a.browser_download_url.clone()),
        tarball_name: tar_asset.map(|a| a.name.clone()),
        checksums_url: checksum_asset.map(|a| a.browser_download_url.clone()),
    })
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

/// Determines the target directory where updated HyprPilot binaries should be installed.
///
/// Prefers the directory of the running binary if writable and not inside a Cargo `target/`
/// build tree; otherwise falls back to `~/.local/bin`.
pub fn resolve_install_dir() -> PathBuf {
    if let Ok(explicit) = std::env::var("HYPRPILOT_INSTALL_DIR") {
        let p = PathBuf::from(explicit.trim());
        if !p.as_os_str().is_empty() {
            return p;
        }
    }

    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            let parent_str = parent.to_string_lossy();
            let is_cargo_target =
                parent_str.ends_with("/target/debug") || parent_str.ends_with("/target/release");
            if !is_cargo_target && dir_is_writable(parent) {
                return parent.to_path_buf();
            }
        }
    }

    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".local")
        .join("bin")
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

/// Asynchronously queries GitHub Releases for the latest HyprPilot version.
pub async fn check_for_update() -> Result<UpdateCheckResult> {
    let client = build_http_client(12)?;
    let resp = client
        .get(RELEASES_API_URL)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .context("failed to reach GitHub Releases API")?;

    if !resp.status().is_success() {
        bail!("GitHub Releases API returned HTTP {}", resp.status());
    }

    let body = resp
        .text()
        .await
        .context("failed to read GitHub Releases response")?;
    let info = parse_github_release_json(&body, current_arch())?;

    if is_newer_version(&info.current_version, &info.latest_version) {
        Ok(UpdateCheckResult::UpdateAvailable(info))
    } else {
        Ok(UpdateCheckResult::UpToDate {
            current_version: info.current_version,
            latest_version: info.latest_version,
        })
    }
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
    let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o700));
    Ok(TempDirGuard(path))
}

fn sha256_file(path: &Path) -> Result<String> {
    let out = Command::new("sha256sum")
        .arg(path)
        .output()
        .context("failed to run 'sha256sum' to verify download integrity")?;
    if !out.status.success() {
        bail!(
            "sha256sum failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    let stdout = String::from_utf8_lossy(&out.stdout);
    stdout
        .split_whitespace()
        .next()
        .map(|s| s.to_string())
        .context("unexpected output from sha256sum")
}

/// Downloads, SHA-256 verifies, extracts, and atomically installs all HyprPilot binaries.
pub async fn download_and_install<F>(info: &UpdateInfo, mut on_progress: F) -> Result<InstallOutcome>
where
    F: FnMut(&str),
{
    let tarball_url = info.tarball_url.as_deref().with_context(|| {
        format!(
            "No prebuilt linux-{} tarball found for {}. Download manually from {}",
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
    let tar_out = Command::new("tar")
        .arg("-xzf")
        .arg(&tar_path)
        .arg("-C")
        .arg(&extract_dir)
        .output()
        .context("failed to run 'tar' to extract release archive")?;
    if !tar_out.status.success() {
        bail!(
            "tar extraction failed: {}",
            String::from_utf8_lossy(&tar_out.stderr).trim()
        );
    }

    // Release tarballs contain a single top-level directory `hyprpilot-<tag>-linux-<arch>/`.
    let source_root = find_extracted_root(&extract_dir);

    let install_dir = resolve_install_dir();
    fs::create_dir_all(&install_dir)
        .with_context(|| format!("failed to create install directory {}", install_dir.display()))?;

    on_progress(&format!("Installing binaries to {}...", install_dir.display()));
    let mut installed_binaries = Vec::new();
    for bin in RELEASE_BINARIES {
        let src = source_root.join(bin);
        if !src.is_file() {
            continue;
        }
        let dst = install_dir.join(bin);
        atomic_install_file(&src, &dst, 0o755)?;
        installed_binaries.push((*bin).to_string());
    }

    if installed_binaries.is_empty() {
        bail!(
            "release archive did not contain any HyprPilot binaries under {}",
            source_root.display()
        );
    }

    // Also update the SVG icon if bundled in the release tarball.
    let icon_src = source_root.join("dev.noor.HyprPilot.svg");
    if icon_src.is_file() {
        if let Some(data_dir) = dirs::data_local_dir() {
            let icon_dir = data_dir.join("icons/hicolor/scalable/apps");
            if fs::create_dir_all(&icon_dir).is_ok() {
                let _ = atomic_install_file(&icon_src, &icon_dir.join("dev.noor.HyprPilot.svg"), 0o644);
            }
        }
    }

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

fn find_extracted_root(extract_dir: &Path) -> PathBuf {
    if extract_dir.join("hyprpilot").is_file() {
        return extract_dir.to_path_buf();
    }
    if let Ok(entries) = fs::read_dir(extract_dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() && p.join("hyprpilot").is_file() {
                return p;
            }
        }
    }
    extract_dir.to_path_buf()
}

/// Atomically installs `src` over `dst` using a sibling temp file + `rename`,
/// avoiding `ETXTBSY` when replacing running Linux executables.
fn atomic_install_file(src: &Path, dst: &Path, mode: u32) -> Result<()> {
    let parent = dst.parent().unwrap_or_else(|| Path::new("."));
    let file_name = dst
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("binary");
    let staging = parent.join(format!(".{file_name}.new.{}", std::process::id()));
    fs::copy(src, &staging)
        .with_context(|| format!("failed to stage {} -> {}", src.display(), staging.display()))?;
    fs::set_permissions(&staging, fs::Permissions::from_mode(mode))
        .with_context(|| format!("failed to chmod {}", staging.display()))?;
    fs::rename(&staging, dst).with_context(|| {
        let _ = fs::remove_file(&staging);
        format!("failed to replace {}", dst.display())
    })?;
    Ok(())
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
}
