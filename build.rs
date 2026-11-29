use std::fs;
use std::path::{Path, PathBuf};

fn fnv1a64(mut hash: u64, bytes: &[u8]) -> u64 {
    for &b in bytes {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            collect_rs_files(&p, out);
        } else if p.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(p);
        }
    }
}

fn main() {
    let mut h: u64 = 0xcbf29ce484222325;
    h = fnv1a64(h, env!("CARGO_PKG_VERSION").as_bytes());

    let mut files = Vec::new();
    collect_rs_files(Path::new("src"), &mut files);
    files.sort();
    for p in &files {
        println!("cargo:rerun-if-changed={}", p.display());
        h = fnv1a64(h, p.to_string_lossy().as_bytes());
        if let Ok(bytes) = fs::read(p) {
            h = fnv1a64(h, &bytes);
        }
    }
    if let Ok(cargo_toml) = fs::read("Cargo.toml") {
        h = fnv1a64(h, &cargo_toml);
    }
    println!("cargo:rustc-env=HYPRPILOT_BUILD_ID={h:016x}");
    println!("cargo:rerun-if-changed=src");
    println!("cargo:rerun-if-changed=Cargo.toml");
}
