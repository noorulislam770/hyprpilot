//! Cross-platform local IPC (`UnixListener`/`UnixStream` on Unix; authenticated loopback TCP on Windows).

use std::io::{self, Read, Write};
use std::net::Shutdown;
use std::path::Path;
use std::time::Duration;

#[cfg(unix)]
use std::os::unix::net::{UnixListener, UnixStream};

#[cfg(not(unix))]
use std::net::{TcpListener, TcpStream};

/// A bidirectional local IPC stream.
pub struct LocalStream {
    #[cfg(unix)]
    inner: UnixStream,
    #[cfg(not(unix))]
    inner: TcpStream,
}

/// A local IPC listener bound to a filesystem endpoint path.
pub struct LocalListener {
    #[cfg(unix)]
    inner: UnixListener,
    #[cfg(not(unix))]
    inner: TcpListener,
    #[cfg(not(unix))]
    auth_token: String,
    #[cfg(not(unix))]
    endpoint_path: std::path::PathBuf,
}

impl LocalStream {
    /// Connects to a [`LocalListener`] bound at `path`.
    pub fn connect(path: &Path) -> io::Result<Self> {
        #[cfg(unix)]
        {
            Ok(Self {
                inner: UnixStream::connect(path)?,
            })
        }
        #[cfg(not(unix))]
        {
            let raw = std::fs::read_to_string(path)?;
            let mut parts = raw.split_whitespace();
            let port: u16 = parts
                .next()
                .and_then(|p| p.parse().ok())
                .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "invalid IPC port"))?;
            let token = parts
                .next()
                .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "missing IPC token"))?;
            let mut stream = TcpStream::connect(("127.0.0.1", port))?;
            let _ = stream.set_nodelay(true);
            write!(stream, "AUTH {token}\n")?;
            stream.flush()?;
            Ok(Self { inner: stream })
        }
    }

    pub fn try_clone(&self) -> io::Result<Self> {
        Ok(Self {
            inner: self.inner.try_clone()?,
        })
    }

    pub fn set_read_timeout(&self, dur: Option<Duration>) -> io::Result<()> {
        self.inner.set_read_timeout(dur)
    }

    pub fn set_write_timeout(&self, dur: Option<Duration>) -> io::Result<()> {
        self.inner.set_write_timeout(dur)
    }

    pub fn shutdown(&self, how: Shutdown) -> io::Result<()> {
        self.inner.shutdown(how)
    }
}

impl Read for LocalStream {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.inner.read(buf)
    }
}

impl Write for LocalStream {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.inner.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

impl LocalListener {
    /// Binds a new local IPC listener at `path` (removing any stale endpoint file first).
    pub fn bind(path: &Path) -> io::Result<Self> {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
            super::fs::set_private_dir_perms(parent);
        }
        let _ = std::fs::remove_file(path);

        #[cfg(unix)]
        {
            let listener = UnixListener::bind(path)?;
            super::fs::set_private_file_perms(path);
            Ok(Self { inner: listener })
        }
        #[cfg(not(unix))]
        {
            let listener = TcpListener::bind(("127.0.0.1", 0))?;
            let port = listener.local_addr()?.port();
            let token = generate_auth_token();
            let content = format!("{port} {token}\n");
            super::fs::write_private_file(path, content.as_bytes())
                .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))?;
            Ok(Self {
                inner: listener,
                auth_token: token,
                endpoint_path: path.to_path_buf(),
            })
        }
    }

    /// Accepts the next incoming client connection.
    pub fn accept(&self) -> io::Result<LocalStream> {
        #[cfg(unix)]
        {
            let (stream, _) = self.inner.accept()?;
            Ok(LocalStream { inner: stream })
        }
        #[cfg(not(unix))]
        {
            loop {
                let (mut stream, _) = self.inner.accept()?;
                let _ = stream.set_nodelay(true);
                let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
                let mut line = Vec::with_capacity(96);
                let mut byte = [0u8; 1];
                let mut ok = false;
                while line.len() < 256 {
                    match stream.read(&mut byte) {
                        Ok(0) => break,
                        Ok(_) => {
                            if byte[0] == b'\n' {
                                ok = true;
                                break;
                            }
                            if byte[0] != b'\r' {
                                line.push(byte[0]);
                            }
                        }
                        Err(_) => break,
                    }
                }
                let _ = stream.set_read_timeout(None);
                let expected = format!("AUTH {}", self.auth_token);
                if ok && line.as_slice() == expected.as_bytes() {
                    return Ok(LocalStream { inner: stream });
                }
            }
        }
    }
}

#[cfg(not(unix))]
impl Drop for LocalListener {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.endpoint_path);
    }
}

#[cfg(not(unix))]
fn generate_auth_token() -> String {
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};
    let mut out = String::with_capacity(32);
    for _ in 0..2 {
        let s = RandomState::new();
        let mut h = s.build_hasher();
        h.write_u32(std::process::id());
        out.push_str(&format!("{:016x}", h.finish()));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_ipc_roundtrip_works() {
        let dir = std::env::temp_dir().join(format!("hyprpilot-ipc-test-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let sock = dir.join("test.sock");
        let listener = LocalListener::bind(&sock).expect("bind");

        let sock_c = sock.clone();
        let client_handle = std::thread::spawn(move || {
            let mut s = LocalStream::connect(&sock_c).expect("connect");
            s.write_all(b"PING\n").unwrap();
            s.flush().unwrap();
            let mut buf = [0u8; 5];
            s.read_exact(&mut buf).unwrap();
            assert_eq!(&buf, b"PONG\n");
        });

        let mut server_s = listener.accept().expect("accept");
        let mut buf = [0u8; 5];
        server_s.read_exact(&mut buf).unwrap();
        assert_eq!(&buf, b"PING\n");
        server_s.write_all(b"PONG\n").unwrap();
        server_s.flush().unwrap();

        client_handle.join().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }
}
