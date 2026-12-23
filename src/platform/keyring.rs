//! Opt-in OS keyring backend for API keys and cloud sync tokens.
//!
//! Uses only OS-bundled tools (`secret-tool` on Linux, `/usr/bin/security` on macOS,
//! and PowerShell DPAPI `ProtectedData` on Windows) so zero new external crates are needed.
//! Plaintext secrets are passed via stdin on Linux and Windows (never CLI arguments).

#[cfg(any(all(unix, not(target_os = "macos")), target_os = "windows"))]
use anyhow::Context;
use anyhow::Result;

/// Placeholder written into `config.toml` when a secret has been moved into the OS keyring.
pub const KEYRING_SENTINEL: &str = "@keyring";
/// Keyring service namespace used across Linux, macOS, and Windows.
pub const KEYRING_SERVICE: &str = "hyprpilot";

/// Returns `true` when `value` is the `@keyring` placeholder sentinel.
pub fn is_keyring_sentinel(value: &str) -> bool {
    value.trim() == KEYRING_SENTINEL
}

/// Human-friendly name of the OS keyring backend on this platform.
pub fn backend_name() -> &'static str {
    #[cfg(target_os = "macos")]
    {
        "macOS Keychain"
    }
    #[cfg(target_os = "windows")]
    {
        "Windows DPAPI"
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        "Linux Secret Service (secret-tool)"
    }
}

#[cfg(any(all(unix, not(target_os = "macos")), target_os = "windows"))]
fn command_in_path(bin: &str) -> bool {
    let Ok(path_var) = std::env::var("PATH") else {
        return false;
    };
    #[cfg(target_os = "windows")]
    let candidates = [format!("{bin}.exe"), format!("{bin}.cmd"), bin.to_string()];
    #[cfg(not(target_os = "windows"))]
    let candidates = [bin.to_string()];

    for dir in std::env::split_paths(&path_var) {
        for cand in &candidates {
            if dir.join(cand).is_file() {
                return true;
            }
        }
    }
    false
}

/// Sanitizes an account identifier into a safe filename stem (`[A-Za-z0-9_.-]`).
pub fn sanitize_account_filename(account: &str) -> String {
    let cleaned: String = account
        .trim()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.') {
                c
            } else {
                '_'
            }
        })
        .collect();
    if cleaned.is_empty() {
        "default".to_string()
    } else {
        cleaned.chars().take(96).collect()
    }
}

/// Returns `true` when the platform keyring backend appears usable in the current session.
pub fn is_available() -> bool {
    #[cfg(target_os = "macos")]
    {
        std::path::Path::new("/usr/bin/security").is_file()
    }
    #[cfg(target_os = "windows")]
    {
        command_in_path("powershell") || command_in_path("pwsh")
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        if !command_in_path("secret-tool") {
            return false;
        }
        if std::env::var_os("DBUS_SESSION_BUS_ADDRESS").is_some() {
            return true;
        }
        std::env::var_os("XDG_RUNTIME_DIR")
            .map(|dir| std::path::PathBuf::from(dir).join("bus").exists())
            .unwrap_or(false)
    }
}

/// Stores `secret` under `(KEYRING_SERVICE, account)` in the OS keyring.
pub fn store_secret(account: &str, secret: &str) -> Result<()> {
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        use std::io::Write;
        use std::process::{Command, Stdio};

        let label = format!("HyprPilot ({account})");
        let mut child = Command::new("secret-tool")
            .args([
                "store",
                &format!("--label={label}"),
                "service",
                KEYRING_SERVICE,
                "account",
                account,
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .context("failed to spawn secret-tool")?;
        if let Some(mut stdin) = child.stdin.take() {
            stdin
                .write_all(secret.as_bytes())
                .context("failed to write secret to secret-tool stdin")?;
        }
        let out = child
            .wait_with_output()
            .context("failed waiting for secret-tool store")?;
        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr);
            anyhow::bail!("secret-tool store failed: {}", err.trim());
        }
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        use std::io::Write;
        use std::process::{Command, Stdio};

        let escape_security = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
        let cmd_line = format!(
            "add-generic-password -U -s \"{}\" -a \"{}\" -w \"{}\"\n",
            escape_security(KEYRING_SERVICE),
            escape_security(account),
            escape_security(secret),
        );
        let mut child = Command::new("/usr/bin/security")
            .arg("-i")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()?;
        if let Some(mut stdin) = child.stdin.take() {
            stdin.write_all(cmd_line.as_bytes())?;
        }
        let out = child.wait_with_output()?;
        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr);
            anyhow::bail!("macOS Keychain store failed: {}", err.trim());
        }
        Ok(())
    }
    #[cfg(target_os = "windows")]
    {
        use std::io::Write;
        use std::process::{Command, Stdio};

        let dir = crate::storage::config::config_dir().join("keyring");
        std::fs::create_dir_all(&dir)?;
        let path = dir.join(format!("{}.dpapi", sanitize_account_filename(account)));
        let shell = if command_in_path("pwsh") {
            "pwsh"
        } else {
            "powershell"
        };
        let script = r#"
Add-Type -AssemblyName System.Security
$plain = [Console]::In.ReadToEnd()
$bytes = [System.Text.Encoding]::UTF8.GetBytes($plain)
$enc = [System.Security.Cryptography.ProtectedData]::Protect($bytes, $null, [System.Security.Cryptography.DataProtectionScope]::CurrentUser)
[System.IO.File]::WriteAllBytes($env:HYPRPILOT_KEYRING_PATH, $enc)
"#;
        let mut child = Command::new(shell)
            .args(["-NoProfile", "-NonInteractive", "-Command", script])
            .env("HYPRPILOT_KEYRING_PATH", &path)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .context("failed to spawn PowerShell for DPAPI encryption")?;
        if let Some(mut stdin) = child.stdin.take() {
            stdin.write_all(secret.as_bytes())?;
        }
        let out = child.wait_with_output()?;
        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr);
            anyhow::bail!("Windows DPAPI store failed: {}", err.trim());
        }
        Ok(())
    }
}

/// Loads the secret stored under `(KEYRING_SERVICE, account)`, returning `Ok(None)` if absent.
pub fn load_secret(account: &str) -> Result<Option<String>> {
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        use std::process::{Command, Stdio};

        let out = Command::new("secret-tool")
            .args(["lookup", "service", KEYRING_SERVICE, "account", account])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .context("failed to run secret-tool lookup")?;
        if out.status.success() {
            let s = String::from_utf8_lossy(&out.stdout)
                .trim_end_matches(&['\r', '\n'][..])
                .to_string();
            if s.is_empty() {
                Ok(None)
            } else {
                Ok(Some(s))
            }
        } else {
            let err = String::from_utf8_lossy(&out.stderr);
            if out.status.code() == Some(1) || err.trim().is_empty() {
                Ok(None)
            } else {
                anyhow::bail!("secret-tool lookup failed: {}", err.trim());
            }
        }
    }
    #[cfg(target_os = "macos")]
    {
        use std::process::{Command, Stdio};

        let out = Command::new("/usr/bin/security")
            .args([
                "find-generic-password",
                "-s",
                KEYRING_SERVICE,
                "-a",
                account,
                "-w",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()?;
        if out.status.success() {
            let s = String::from_utf8_lossy(&out.stdout)
                .trim_end_matches(&['\r', '\n'][..])
                .to_string();
            if s.is_empty() {
                Ok(None)
            } else {
                Ok(Some(s))
            }
        } else if out.status.code() == Some(44) {
            Ok(None)
        } else {
            let err = String::from_utf8_lossy(&out.stderr);
            anyhow::bail!("macOS Keychain lookup failed: {}", err.trim());
        }
    }
    #[cfg(target_os = "windows")]
    {
        use std::process::{Command, Stdio};

        let path = crate::storage::config::config_dir()
            .join("keyring")
            .join(format!("{}.dpapi", sanitize_account_filename(account)));
        if !path.is_file() {
            return Ok(None);
        }
        let shell = if command_in_path("pwsh") {
            "pwsh"
        } else {
            "powershell"
        };
        let script = r#"
Add-Type -AssemblyName System.Security
$enc = [System.IO.File]::ReadAllBytes($env:HYPRPILOT_KEYRING_PATH)
$plain = [System.Security.Cryptography.ProtectedData]::Unprotect($enc, $null, [System.Security.Cryptography.DataProtectionScope]::CurrentUser)
[Console]::Out.Write([System.Text.Encoding]::UTF8.GetString($plain))
"#;
        let out = Command::new(shell)
            .args(["-NoProfile", "-NonInteractive", "-Command", script])
            .env("HYPRPILOT_KEYRING_PATH", &path)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .context("failed to spawn PowerShell for DPAPI decryption")?;
        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr);
            anyhow::bail!("Windows DPAPI load failed: {}", err.trim());
        }
        let s = String::from_utf8_lossy(&out.stdout).to_string();
        if s.is_empty() {
            Ok(None)
        } else {
            Ok(Some(s))
        }
    }
}

/// Best-effort deletion of a stored secret from the OS keyring.
pub fn delete_secret(account: &str) -> Result<()> {
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        use std::process::{Command, Stdio};

        let _ = Command::new("secret-tool")
            .args(["clear", "service", KEYRING_SERVICE, "account", account])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        use std::process::{Command, Stdio};

        let _ = Command::new("/usr/bin/security")
            .args(["delete-generic-password", "-s", KEYRING_SERVICE, "-a", account])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        Ok(())
    }
    #[cfg(target_os = "windows")]
    {
        let path = crate::storage::config::config_dir()
            .join("keyring")
            .join(format!("{}.dpapi", sanitize_account_filename(account)));
        let _ = std::fs::remove_file(path);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_keyring_sentinel_and_sanitizes_account_names() {
        assert!(is_keyring_sentinel("@keyring"));
        assert!(is_keyring_sentinel("  @keyring \n"));
        assert!(!is_keyring_sentinel("sk-real-key"));
        assert!(!backend_name().is_empty());
        assert_eq!(sanitize_account_filename("provider:openai"), "provider_openai");
        assert_eq!(sanitize_account_filename("sync/master:key"), "sync_master_key");
        assert_eq!(sanitize_account_filename("   "), "default");
    }
}
