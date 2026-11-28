use std::fs;

fn fnv1a64(mut hash: u64, bytes: &[u8]) -> u64 {
    for &b in bytes {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

fn main() {
    let mut h: u64 = 0xcbf29ce484222325;
    h = fnv1a64(h, env!("CARGO_PKG_VERSION").as_bytes());
    if let Ok(daemon_src) = fs::read("src/daemon.rs") {
        h = fnv1a64(h, &daemon_src);
    }
    if let Ok(cargo_toml) = fs::read("Cargo.toml") {
        h = fnv1a64(h, &cargo_toml);
    }
    println!("cargo:rustc-env=HYPRPILOT_BUILD_ID={h:016x}");
    println!("cargo:rerun-if-changed=src/daemon.rs");
    println!("cargo:rerun-if-changed=Cargo.toml");
}
