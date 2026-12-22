//! Structured rotating daemon logger with pure-Rust GZIP compression and 30-day retention.
//!
//! Writes owner-only (`0o600`) structured logs to the OS default log directory
//! ([`crate::storage::config::daemon_log_dir`]), rotates daily or above 5 MiB, compresses
//! rotated logs to `.gz` without external crates, and prunes archives older than 30 days.

use anyhow::{Context, Result};
use chrono::{DateTime, Duration as ChronoDuration, NaiveDate, Utc};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

pub const ACTIVE_LOG_FILENAME: &str = "hyprpilotd.log";
pub const MAX_DAEMON_LOG_BYTES: u64 = 5 * 1024 * 1024;
pub const LOG_RETENTION_DAYS: i64 = 30;

/// Summary of a log maintenance pass.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LogMaintenanceReport {
    pub rotated: bool,
    pub compressed: usize,
    pub pruned: usize,
}

/// Computes the IEEE 802.3 CRC-32 checksum used by GZIP (RFC 1952).
pub fn crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &b in data {
        crc ^= u32::from(b);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

struct BitWriter {
    out: Vec<u8>,
    acc: u64,
    bits: u32,
}

impl BitWriter {
    fn new(capacity: usize) -> Self {
        Self {
            out: Vec::with_capacity(capacity),
            acc: 0,
            bits: 0,
        }
    }

    /// Writes `nbits` (<= 32) LSB-first.
    fn write_bits_lsb(&mut self, value: u32, nbits: u32) {
        self.acc |= u64::from(value) << self.bits;
        self.bits += nbits;
        while self.bits >= 8 {
            self.out.push((self.acc & 0xFF) as u8);
            self.acc >>= 8;
            self.bits -= 8;
        }
    }

    /// Writes a Huffman code MSB-first (reversed into the LSB-first DEFLATE bitstream).
    fn write_huffman_msb(&mut self, code: u32, nbits: u32) {
        let rev = code.reverse_bits() >> (32 - nbits);
        self.write_bits_lsb(rev, nbits);
    }

    fn flush_align_byte(&mut self) {
        if self.bits > 0 {
            self.out.push((self.acc & 0xFF) as u8);
            self.acc = 0;
            self.bits = 0;
        }
    }
}

fn write_fixed_lit_len(bw: &mut BitWriter, sym: u32) {
    // RFC 1951 Section 3.2.6 fixed Huffman codes
    if sym <= 143 {
        bw.write_huffman_msb(0b0011_0000 + sym, 8);
    } else if sym <= 255 {
        bw.write_huffman_msb(0b1_1001_0000 + (sym - 144), 9);
    } else if sym <= 279 {
        bw.write_huffman_msb(sym - 256, 7);
    } else {
        bw.write_huffman_msb(0b1100_0000 + (sym - 280), 8);
    }
}

const LEN_BASE: [u16; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115,
    131, 163, 195, 227, 258,
];
const LEN_EXTRA: [u32; 29] = [
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
];
const DIST_BASE: [u16; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
    2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
];
const DIST_EXTRA: [u32; 30] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13,
    13,
];

fn write_length_distance(bw: &mut BitWriter, length: usize, distance: usize) {
    let l = length as u16;
    let mut len_idx = 0usize;
    for i in (0..LEN_BASE.len()).rev() {
        if l >= LEN_BASE[i] {
            len_idx = i;
            break;
        }
    }
    write_fixed_lit_len(bw, 257 + len_idx as u32);
    let le = LEN_EXTRA[len_idx];
    if le > 0 {
        bw.write_bits_lsb(u32::from(l - LEN_BASE[len_idx]), le);
    }

    let d = distance as u16;
    let mut dist_idx = 0usize;
    for i in (0..DIST_BASE.len()).rev() {
        if d >= DIST_BASE[i] {
            dist_idx = i;
            break;
        }
    }
    bw.write_huffman_msb(dist_idx as u32, 5);
    let de = DIST_EXTRA[dist_idx];
    if de > 0 {
        bw.write_bits_lsb(u32::from(d - DIST_BASE[dist_idx]), de);
    }
}

/// Pure-Rust RFC 1952 GZIP compressor using a single fixed-Huffman LZ77 DEFLATE block.
pub fn gzip_compress(input: &[u8]) -> Vec<u8> {
    let mut bw = BitWriter::new((input.len() / 2).max(64) + 18);
    // 10-byte GZIP header (DEFLATE, no flags, mtime=0, xfl=0, OS=unknown)
    bw.out
        .extend_from_slice(&[0x1f, 0x8b, 0x08, 0x00, 0, 0, 0, 0, 0x00, 0xff]);

    // BFINAL=1 (1 bit), BTYPE=01 (fixed Huffman, 2 bits, LSB-first)
    bw.write_bits_lsb(1, 1);
    bw.write_bits_lsb(1, 2);

    const HASH_SIZE: usize = 1 << 14; // 16384 buckets
    const WINDOW_SIZE: usize = 32_768;
    let mut head = vec![u32::MAX; HASH_SIZE];
    let hash3 = |pos: usize| -> usize {
        let a = usize::from(input[pos]);
        let b = usize::from(input[pos + 1]);
        let c = usize::from(input[pos + 2]);
        ((a << 10) ^ (b << 5) ^ c) & (HASH_SIZE - 1)
    };

    let mut pos = 0usize;
    while pos < input.len() {
        let mut best_len = 0usize;
        let mut best_dist = 0usize;
        if pos + 3 <= input.len() {
            let h = hash3(pos);
            let prev = head[h];
            head[h] = pos as u32;
            if prev != u32::MAX {
                let p = prev as usize;
                let dist = pos.saturating_sub(p);
                if dist > 0 && dist <= WINDOW_SIZE {
                    let max_len = (input.len() - pos).min(258);
                    let mut len = 0usize;
                    while len < max_len && input[p + len] == input[pos + len] {
                        len += 1;
                    }
                    if len >= 3 {
                        best_len = len;
                        best_dist = dist;
                    }
                }
            }
        }
        if best_len >= 3 {
            write_length_distance(&mut bw, best_len, best_dist);
            let end = (pos + best_len).min(input.len());
            for k in (pos + 1)..end {
                if k + 3 <= input.len() {
                    let h = hash3(k);
                    head[h] = k as u32;
                }
            }
            pos += best_len;
        } else {
            write_fixed_lit_len(&mut bw, u32::from(input[pos]));
            pos += 1;
        }
    }

    // End-of-block symbol (256)
    write_fixed_lit_len(&mut bw, 256);
    bw.flush_align_byte();

    // 8-byte trailer: CRC32 + ISIZE mod 2^32 (little-endian)
    bw.out.extend_from_slice(&crc32(input).to_le_bytes());
    bw.out
        .extend_from_slice(&(input.len() as u32).to_le_bytes());
    bw.out
}

fn file_mtime_utc_date(meta: &fs::Metadata) -> Option<NaiveDate> {
    let mtime = meta.modified().ok()?;
    let dt: DateTime<Utc> = mtime.into();
    Some(dt.date_naive())
}

fn parse_date_from_rotated_name(name: &str) -> Option<NaiveDate> {
    let rest = name.strip_prefix("hyprpilotd-")?;
    if rest.len() < 10 {
        return None;
    }
    NaiveDate::parse_from_str(&rest[..10], "%Y-%m-%d").ok()
}

fn is_rotated_uncompressed_log(name: &str) -> bool {
    if name == ACTIVE_LOG_FILENAME || name.ends_with(".gz") {
        return false;
    }
    (name.starts_with("hyprpilotd-") && name.ends_with(".log")) || name.starts_with("daemon.log.")
}

fn is_rotated_any_log(name: &str) -> bool {
    if name == ACTIVE_LOG_FILENAME {
        return false;
    }
    (name.starts_with("hyprpilotd-") && (name.ends_with(".log") || name.ends_with(".log.gz")))
        || name.starts_with("daemon.log.")
}

fn pick_rotation_dest(dir: &Path, stamp_date: NaiveDate, now: DateTime<Utc>) -> PathBuf {
    let d_str = stamp_date.format("%Y-%m-%d").to_string();
    let base = dir.join(format!("hyprpilotd-{d_str}.log"));
    let base_gz = dir.join(format!("hyprpilotd-{d_str}.log.gz"));
    if !base.exists() && !base_gz.exists() {
        return base;
    }
    let hms = now.format("%H%M%S").to_string();
    let timed = dir.join(format!("hyprpilotd-{d_str}-{hms}.log"));
    let timed_gz = dir.join(format!("hyprpilotd-{d_str}-{hms}.log.gz"));
    if !timed.exists() && !timed_gz.exists() {
        return timed;
    }
    let mut seq = 1u32;
    loop {
        let cand = dir.join(format!("hyprpilotd-{d_str}-{hms}-{seq}.log"));
        let cand_gz = dir.join(format!("hyprpilotd-{d_str}-{hms}-{seq}.log.gz"));
        if !cand.exists() && !cand_gz.exists() {
            return cand;
        }
        seq += 1;
    }
}

/// Rotates the active log if oversized or from a prior UTC day, compresses rotated logs
/// to `.gz` with private `0o600` permissions, and prunes archives older than `retention_days`.
pub fn rotate_and_prune_logs(
    dir: &Path,
    now: DateTime<Utc>,
    max_active_bytes: u64,
    retention_days: i64,
) -> Result<LogMaintenanceReport> {
    fs::create_dir_all(dir)
        .with_context(|| format!("failed to create log dir {}", dir.display()))?;
    crate::platform::fs::set_private_dir_perms(dir);

    let mut report = LogMaintenanceReport::default();
    let today = now.date_naive();
    let active_path = dir.join(ACTIVE_LOG_FILENAME);

    if let Ok(meta) = fs::metadata(&active_path) {
        let len = meta.len();
        let mtime_date = file_mtime_utc_date(&meta);
        let needs_size_rotate = len > max_active_bytes;
        let needs_day_rotate = len > 0 && mtime_date.is_some_and(|d| d < today);
        if needs_size_rotate || needs_day_rotate {
            let stamp_date = mtime_date.unwrap_or(today);
            let dest = pick_rotation_dest(dir, stamp_date, now);
            fs::rename(&active_path, &dest).with_context(|| {
                format!(
                    "failed to rotate {} -> {}",
                    active_path.display(),
                    dest.display()
                )
            })?;
            report.rotated = true;
        }
    }

    // Compress any rotated uncompressed logs.
    let entries = fs::read_dir(dir)
        .with_context(|| format!("failed to read log dir {}", dir.display()))?;
    let mut to_compress = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if is_rotated_uncompressed_log(&name) {
            to_compress.push(entry.path());
        }
    }
    for src in to_compress {
        if let Ok(raw) = fs::read(&src) {
            let compressed = gzip_compress(&raw);
            let mut gz_os = src.as_os_str().to_owned();
            gz_os.push(".gz");
            let gz_path = PathBuf::from(gz_os);
            if crate::platform::fs::write_private_file(&gz_path, &compressed).is_ok() {
                let _ = fs::remove_file(&src);
                report.compressed += 1;
            }
        }
    }

    // Prune rotated archives older than retention_days.
    let cutoff = today - ChronoDuration::days(retention_days.max(1));
    let entries2 = fs::read_dir(dir)
        .with_context(|| format!("failed to read log dir {}", dir.display()))?;
    for entry in entries2.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !is_rotated_any_log(&name) {
            continue;
        }
        let path = entry.path();
        let entry_date = parse_date_from_rotated_name(&name)
            .or_else(|| fs::metadata(&path).ok().and_then(|m| file_mtime_utc_date(&m)));
        if entry_date.is_some_and(|d| d < cutoff) && fs::remove_file(&path).is_ok() {
            report.pruned += 1;
        }
    }

    Ok(report)
}

/// Runs log maintenance and opens the active `hyprpilotd.log` in append mode with `0o600` perms.
pub fn open_active_log_file(dir: &Path) -> Result<fs::File> {
    let _ = rotate_and_prune_logs(dir, Utc::now(), MAX_DAEMON_LOG_BYTES, LOG_RETENTION_DAYS);
    let path = dir.join(ACTIVE_LOG_FILENAME);
    let mut options = fs::OpenOptions::new();
    options.create(true).append(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let file = options
        .open(&path)
        .with_context(|| format!("failed to open daemon log {}", path.display()))?;
    crate::platform::fs::set_private_file_perms(&path);
    Ok(file)
}

struct DaemonLogWriter {
    dir: PathBuf,
    file: Option<fs::File>,
    active_date: NaiveDate,
    bytes_written: u64,
}

impl DaemonLogWriter {
    fn open(dir: PathBuf) -> Self {
        let now = Utc::now();
        let file = open_active_log_file(&dir).ok();
        let bytes_written = file
            .as_ref()
            .and_then(|f| f.metadata().ok())
            .map(|m| m.len())
            .unwrap_or(0);
        Self {
            dir,
            file,
            active_date: now.date_naive(),
            bytes_written,
        }
    }

    fn rotate_and_reopen(&mut self, now: DateTime<Utc>) {
        if let Some(ref mut f) = self.file {
            let _ = f.flush();
        }
        self.file = None;
        let _ = rotate_and_prune_logs(
            &self.dir,
            now,
            MAX_DAEMON_LOG_BYTES,
            LOG_RETENTION_DAYS,
        );
        self.file = open_active_log_file(&self.dir).ok();
        self.active_date = now.date_naive();
        self.bytes_written = self
            .file
            .as_ref()
            .and_then(|f| f.metadata().ok())
            .map(|m| m.len())
            .unwrap_or(0);
    }

    fn write_line(&mut self, level: &str, target: &str, msg: &str) {
        let now = Utc::now();
        let today = now.date_naive();
        if self.file.is_none()
            || today != self.active_date
            || self.bytes_written >= MAX_DAEMON_LOG_BYTES
        {
            self.rotate_and_reopen(now);
        }
        let clean_msg = msg.replace('\r', " ").replace('\n', " \\n ");
        let line = format!(
            "{} [{level:<5}] [{target}] {clean_msg}\n",
            now.format("%Y-%m-%dT%H:%M:%S%.3fZ")
        );
        if let Some(ref mut f) = self.file {
            if f.write_all(line.as_bytes()).is_ok() {
                let _ = f.flush();
                self.bytes_written = self.bytes_written.saturating_add(line.len() as u64);
            }
        }
    }
}

static DAEMON_LOGGER: OnceLock<Mutex<DaemonLogWriter>> = OnceLock::new();

/// Initializes the global structured daemon logger in `dir` and performs initial maintenance.
pub fn init_daemon_logger(dir: PathBuf) {
    if let Some(existing) = DAEMON_LOGGER.get() {
        let mut guard = existing.lock().unwrap_or_else(|e| e.into_inner());
        guard.dir = dir;
        guard.rotate_and_reopen(Utc::now());
    } else {
        let _ = DAEMON_LOGGER.set(Mutex::new(DaemonLogWriter::open(dir)));
    }
}

/// Runs periodic log rotation, GZIP compression, and 30-day pruning if initialized.
pub fn run_log_maintenance_now() {
    if let Some(logger) = DAEMON_LOGGER.get() {
        let mut guard = logger.lock().unwrap_or_else(|e| e.into_inner());
        guard.rotate_and_reopen(Utc::now());
    }
}

fn log_event(level: &str, target: &str, msg: &str) {
    if let Some(logger) = DAEMON_LOGGER.get() {
        let mut guard = logger.lock().unwrap_or_else(|e| e.into_inner());
        guard.write_line(level, target, msg);
    }
}

pub fn log_info(target: &str, msg: &str) {
    log_event("INFO", target, msg);
}

pub fn log_warn(target: &str, msg: &str) {
    log_event("WARN", target, msg);
}

pub fn log_error(target: &str, msg: &str) {
    log_event("ERROR", target, msg);
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    /// Minimal pure-Rust fixed-Huffman GZIP decoder for cross-platform round-trip verification.
    fn gzip_decompress_fixed(gz: &[u8]) -> Vec<u8> {
        assert!(gz.len() >= 18);
        assert_eq!(&gz[..4], &[0x1f, 0x8b, 0x08, 0x00]);
        let payload = &gz[10..gz.len() - 8];
        let mut bit_pos = 0usize;
        let read_bit = |bp: &mut usize| -> u32 {
            let byte = payload[*bp / 8];
            let bit = (byte >> (*bp % 8)) & 1;
            *bp += 1;
            u32::from(bit)
        };
        let read_lsb = |bp: &mut usize, n: u32| -> u32 {
            let mut v = 0u32;
            for i in 0..n {
                v |= read_bit(bp) << i;
            }
            v
        };
        let bfinal = read_lsb(&mut bit_pos, 1);
        let btype = read_lsb(&mut bit_pos, 2);
        assert_eq!(bfinal, 1);
        assert_eq!(btype, 1);

        let mut out = Vec::new();
        loop {
            // Read 7 bits MSB-first
            let mut code = 0u32;
            for _ in 0..7 {
                code = (code << 1) | read_bit(&mut bit_pos);
            }
            let sym = if code <= 0b0010_111 {
                256 + code
            } else {
                code = (code << 1) | read_bit(&mut bit_pos);
                if (0b0011_0000..=0b1011_1111).contains(&code) {
                    code - 0b0011_0000
                } else if (0b1100_0000..=0b1100_0111).contains(&code) {
                    280 + (code - 0b1100_0000)
                } else {
                    code = (code << 1) | read_bit(&mut bit_pos);
                    144 + (code - 0b1_1001_0000)
                }
            };
            if sym < 256 {
                out.push(sym as u8);
            } else if sym == 256 {
                break;
            } else {
                let len_idx = (sym - 257) as usize;
                let extra = read_lsb(&mut bit_pos, LEN_EXTRA[len_idx]);
                let length = usize::from(LEN_BASE[len_idx]) + extra as usize;
                let mut dcode = 0u32;
                for _ in 0..5 {
                    dcode = (dcode << 1) | read_bit(&mut bit_pos);
                }
                let dextra = read_lsb(&mut bit_pos, DIST_EXTRA[dcode as usize]);
                let dist = usize::from(DIST_BASE[dcode as usize]) + dextra as usize;
                for _ in 0..length {
                    let b = out[out.len() - dist];
                    out.push(b);
                }
            }
        }
        let expected_crc = u32::from_le_bytes(gz[gz.len() - 8..gz.len() - 4].try_into().unwrap());
        let expected_len = u32::from_le_bytes(gz[gz.len() - 4..].try_into().unwrap());
        assert_eq!(crc32(&out), expected_crc);
        assert_eq!(out.len() as u32, expected_len);
        out
    }

    #[test]
    fn crc32_and_gzip_compress_match_rfc1952_and_roundtrip() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);

        let sample = "2026-12-22T12:00:00.000Z [INFO ] [daemon] hyprpilotd active stream tick ok\n"
            .repeat(80);
        let gz = gzip_compress(sample.as_bytes());
        assert!(
            gz.len() * 2 < sample.len(),
            "expected >50% compression: {} -> {}",
            sample.len(),
            gz.len()
        );
        assert_eq!(gzip_decompress_fixed(&gz), sample.as_bytes());

        let empty_gz = gzip_compress(b"");
        assert_eq!(gzip_decompress_fixed(&empty_gz), b"");
    }

    #[test]
    fn rotates_compresses_and_prunes_logs_older_than_30_days() {
        let dir = std::env::temp_dir().join(format!(
            "hyprpilot-log-maint-{}-{}",
            std::process::id(),
            Utc::now().timestamp_nanos_opt().unwrap_or(0)
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();

        let now = Utc.with_ymd_and_hms(2026, 12, 22, 12, 0, 0).unwrap();
        let day_29_ago = (now - ChronoDuration::days(29)).format("%Y-%m-%d").to_string();
        let day_31_ago = (now - ChronoDuration::days(31)).format("%Y-%m-%d").to_string();

        let keep_29 = dir.join(format!("hyprpilotd-{day_29_ago}.log.gz"));
        let drop_31 = dir.join(format!("hyprpilotd-{day_31_ago}.log.gz"));
        fs::write(&keep_29, gzip_compress(b"keep me")).unwrap();
        fs::write(&drop_31, gzip_compress(b"prune me")).unwrap();

        // Active log exceeding max_active_bytes triggers rotation + compression.
        fs::write(dir.join(ACTIVE_LOG_FILENAME), vec![b'A'; 4096]).unwrap();

        let rep = rotate_and_prune_logs(&dir, now, 1024, 30).unwrap();
        assert!(rep.rotated);
        assert_eq!(rep.compressed, 1);
        assert_eq!(rep.pruned, 1);
        assert!(keep_29.exists(), "29-day archive should be kept");
        assert!(!drop_31.exists(), "31-day archive should be pruned");
        assert!(!dir.join(ACTIVE_LOG_FILENAME).exists());

        let gz_today: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().ends_with(".log.gz"))
            .collect();
        assert_eq!(gz_today.len(), 2);

        let f = open_active_log_file(&dir).unwrap();
        drop(f);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(dir.join(ACTIVE_LOG_FILENAME))
                .unwrap()
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(mode, 0o600);
        }

        let _ = fs::remove_dir_all(&dir);
    }
}
