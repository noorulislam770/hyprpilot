use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    println!("cargo:rustc-env=HYPRPILOT_BUILD_ID={ts}");
    println!("cargo:rerun-if-changed=src/daemon.rs");
    println!("cargo:rerun-if-changed=Cargo.toml");
}
