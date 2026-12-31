//! Deteksi Single-Instance lintas OS berbasis *local IPC socket* loopback (`127.0.0.1`).
//!
//! Proses pertama mengikat port ephemeral lokal (`127.0.0.1:0`) dan menulis nomor port ke `<data>/instance.lock`.
//! Proses kedua yang dijalankan membaca `instance.lock`, menghubungi proses pertama dengan pesan `FOCUS_MAIN`,
//! menunggu balasan `SITASIRS_ACK`, lalu keluar dengan tenang (`InstanceDecision::SentToExistingInstance`) —
//! sehingga tidak ada dua proses yang mengunci file SQLite yang sama.

use std::fs;
use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddrV4, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::atomic::atomic_write_text;
use crate::paths::DataLayout;

const LOCK_CONTENT_PREFIX: &str = "SITASIRS_LOCK_V2 port=";
const FOCUS_MSG: &str = "FOCUS_MAIN";
const ACK_MSG: &str = "SITASIRS_ACK\n";
/// Balasan ketika pesan datang tanpa token sesi yang benar (audit A-P1-02).
const DENY_MSG: &str = "SITASIRS_DENY\n";

/// Hasil pencobaan mendapatkan kunci proses tunggal.
pub enum InstanceDecision {
    /// Proses ini adalah instance utama — simpan guard ini selama aplikasi hidup.
    Primary(SingleInstanceGuard),
    /// Sudah ada instance lain yang aktif; pesan fokus sudah dikirim kepadanya sehingga proses ini boleh keluar.
    SentToExistingInstance,
}

/// Guard instance tunggal yang aktif (`Drop` menutup listener, mematikan thread, dan menghapus lock file miliknya).
pub struct SingleInstanceGuard {
    lock_path: PathBuf,
    stop_flag: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl std::fmt::Debug for SingleInstanceGuard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SingleInstanceGuard")
            .field("lock_path", &self.lock_path)
            .finish_non_exhaustive()
    }
}

impl SingleInstanceGuard {
    /// Mencoba menjadi instance utama; bila sudah ada instance lain yang merespons di `data_root`, mengirim sinyal fokus.
    /// Parameter `on_signal` dipanggil dari worker thread internal dengan string perintah (mis. `"FOCUS_MAIN"`), dan pengguna
    /// wajib mengoper ke channel UI lalu memanggil `egui::Context::request_repaint()`.
    pub fn acquire_or_signal(
        data_root: &Path,
        on_signal: Box<dyn Fn(String) + Send + 'static>,
    ) -> InstanceDecision {
        let lock_path = DataLayout::new(data_root).instance_lock_path();
        if let Some((existing_port, existing_token)) = read_lock(&lock_path) {
            if try_notify_existing(existing_port, &existing_token) {
                return InstanceDecision::SentToExistingInstance;
            }
        }

        match TcpListener::bind(SocketAddrV4::new(Ipv4Addr::LOCALHOST, 0)) {
            Ok(listener) => {
                let port = listener.local_addr().map(|a| a.port()).unwrap_or(0);
                if port == 0 {
                    // Jarang terjadi, tetap lanjut sebagai instance pertama tanpa kunci IPC daripada panic.
                    return InstanceDecision::Primary(Self {
                        lock_path: PathBuf::new(),
                        stop_flag: Arc::new(AtomicBool::new(false)),
                        handle: None,
                    });
                }
                let _ = listener.set_nonblocking(true);
                // Token acak per sesi: hanya proses yang bisa membaca instance.lock (0600) yang
                // dapat memerintahkan instance utama (audit A-P1-02).
                let token = session_token();
                let lock_body = format!("{LOCK_CONTENT_PREFIX}{port} token={token}\n");
                let _ = fs::create_dir_all(data_root);
                let _ = atomic_write_text(&lock_path, &lock_body);

                let stop_flag = Arc::new(AtomicBool::new(false));
                let thread_flag = Arc::clone(&stop_flag);
                let handle = thread::Builder::new()
                    .name("sitasirs-single-instance-ipc".to_string())
                    .spawn(move || {
                        run_ipc_loop(&listener, &thread_flag, &token, &on_signal);
                    })
                    .ok();

                InstanceDecision::Primary(Self {
                    lock_path,
                    stop_flag,
                    handle,
                })
            }
            Err(_) => InstanceDecision::Primary(Self {
                lock_path: PathBuf::new(),
                stop_flag: Arc::new(AtomicBool::new(false)),
                handle: None,
            }),
        }
    }
}

impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        self.stop_flag.store(true, Ordering::SeqCst);
        // Bangunkan accept loop agar tidak menunggu 40 ms bila sedang tertidur; cukup join singkat.
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
        if !self.lock_path.as_os_str().is_empty() {
            let _ = fs::remove_file(&self.lock_path);
        }
    }
}

fn run_ipc_loop(
    listener: &TcpListener,
    stop: &AtomicBool,
    token: &str,
    on_signal: &(dyn Fn(String) + Send),
) {
    let deadline_fallback = Instant::now() + Duration::from_secs(60 * 60 * 24 * 30);
    while !stop.load(Ordering::SeqCst) && Instant::now() < deadline_fallback {
        match listener.accept() {
            Ok((mut stream, _addr)) => {
                let _ = stream.set_read_timeout(Some(Duration::from_millis(700)));
                let _ = stream.set_write_timeout(Some(Duration::from_millis(700)));
                let mut buf = [0_u8; 128];
                if let Ok(n) = stream.read(&mut buf) {
                    let msg = String::from_utf8_lossy(&buf[..n]);
                    let first_line = msg.lines().next().unwrap_or("").trim();
                    let mut parts = first_line.split_whitespace();
                    let command = parts.next().unwrap_or("");
                    let presented = parts.next().unwrap_or("");
                    let known = command == FOCUS_MSG || command == "OPEN_QUICK_PICKER";
                    if known && constant_time_eq(presented.as_bytes(), token.as_bytes()) {
                        let _ = stream.write_all(ACK_MSG.as_bytes());
                        let _ = stream.flush();
                        on_signal(command.to_string());
                    } else if known {
                        // Token salah/absen: tolak tanpa memicu aksi apa pun di instance utama.
                        let _ = stream.write_all(DENY_MSG.as_bytes());
                        let _ = stream.flush();
                    }
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(40));
            }
            Err(_) => {
                thread::sleep(Duration::from_millis(50));
            }
        }
    }
}

/// Membaca `(port, token)` dari berkas kunci; `None` bila berkas bukan format `LOCK_V2`.
fn read_lock(lock_path: &Path) -> Option<(u16, String)> {
    let content = fs::read_to_string(lock_path).ok()?;
    if !content.contains(LOCK_CONTENT_PREFIX) {
        return None;
    }
    let port = content
        .split_whitespace()
        .find_map(|t| t.strip_prefix("port="))?
        .parse::<u16>()
        .ok()?;
    let token = content
        .split_whitespace()
        .find_map(|t| t.strip_prefix("token="))?
        .to_string();
    if token.is_empty() {
        return None;
    }
    Some((port, token))
}

/// Token sesi 128-bit: campuran entropi OS (`RandomState`), PID, dan waktu.
fn session_token() -> String {
    use std::hash::{BuildHasher, Hasher};
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0_u128, |d| d.as_nanos());
    let mut first = std::collections::hash_map::RandomState::new().build_hasher();
    first.write_u32(std::process::id());
    first.write_u128(nanos);
    let a = first.finish();
    let mut second = std::collections::hash_map::RandomState::new().build_hasher();
    second.write_u64(a);
    second.write_u128(nanos.rotate_left(17));
    let b = second.finish();
    format!("{a:016x}{b:016x}")
}

/// Perbandingan waktu-konstan sederhana agar token tidak dapat ditebak lewat selisih waktu.
fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0_u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn try_notify_existing(port: u16, token: &str) -> bool {
    if port == 0 || token.is_empty() {
        return false;
    }
    let addr = SocketAddrV4::new(Ipv4Addr::LOCALHOST, port);
    let timeout = Duration::from_millis(600);
    let Ok(mut stream) = TcpStream::connect_timeout(&addr.into(), timeout) else {
        return false;
    };
    let _ = stream.set_read_timeout(Some(timeout));
    let _ = stream.set_write_timeout(Some(timeout));
    let message = format!("{FOCUS_MSG} {token}\n");
    if stream.write_all(message.as_bytes()).is_err() || stream.flush().is_err() {
        return false;
    }
    let mut reply = [0_u8; 32];
    match stream.read(&mut reply) {
        Ok(n) => String::from_utf8_lossy(&reply[..n]).starts_with("SITASIRS_ACK"),
        Err(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    #[test]
    fn second_instance_signals_first_and_leaves_lock_cleanly_on_drop() {
        let dir = std::env::temp_dir().join(format!("sitasirs-si-{}", crate::generate_short_id()));
        fs::create_dir_all(&dir).expect("temp dir");
        let (tx, rx) = mpsc::channel::<String>();
        let decision1 = SingleInstanceGuard::acquire_or_signal(
            &dir,
            Box::new(move |msg| {
                let _ = tx.send(msg);
            }),
        );
        let InstanceDecision::Primary(guard1) = decision1 else {
            panic!("instance pertama harus menjadi Primary");
        };
        assert!(dir.join("instance.lock").exists());

        let decision2 = SingleInstanceGuard::acquire_or_signal(&dir, Box::new(|_| {}));
        assert!(
            matches!(decision2, InstanceDecision::SentToExistingInstance),
            "instance kedua harus mengirim pesan ke instance pertama"
        );
        let received = rx.recv_timeout(Duration::from_secs(3));
        assert_eq!(received.ok().as_deref(), Some("FOCUS_MAIN"));

        drop(guard1);
        assert!(
            !dir.join("instance.lock").exists(),
            "lock file harus dibersihkan saat guard di-drop"
        );

        let decision3 = SingleInstanceGuard::acquire_or_signal(&dir, Box::new(|_| {}));
        assert!(matches!(decision3, InstanceDecision::Primary(_)));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn lock_menyimpan_token_acak_yang_berbeda_tiap_sesi() {
        let dir = std::env::temp_dir().join(format!("sitasirs-si-{}", crate::generate_short_id()));
        fs::create_dir_all(&dir).expect("temp dir");
        let decision = SingleInstanceGuard::acquire_or_signal(&dir, Box::new(|_| {}));
        let InstanceDecision::Primary(guard) = decision else {
            panic!("instance pertama harus Primary");
        };
        let (port_a, token_a) = read_lock(&dir.join("instance.lock")).expect("lock V2 terbaca");
        assert_ne!(port_a, 0);
        assert_eq!(token_a.len(), 32, "token sesi 128-bit dalam hex");
        drop(guard);

        let decision = SingleInstanceGuard::acquire_or_signal(&dir, Box::new(|_| {}));
        let InstanceDecision::Primary(guard) = decision else {
            panic!("instance baru harus Primary");
        };
        let (_, token_b) = read_lock(&dir.join("instance.lock")).expect("lock V2 kedua");
        assert_ne!(token_a, token_b, "token harus berbeda antar sesi");
        drop(guard);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn pesan_tanpa_token_ditolak_dan_tidak_memicu_aksi() {
        let dir = std::env::temp_dir().join(format!("sitasirs-si-{}", crate::generate_short_id()));
        fs::create_dir_all(&dir).expect("temp dir");
        let (tx, rx) = mpsc::channel::<String>();
        let decision = SingleInstanceGuard::acquire_or_signal(
            &dir,
            Box::new(move |msg| {
                let _ = tx.send(msg);
            }),
        );
        let InstanceDecision::Primary(guard) = decision else {
            panic!("instance pertama harus Primary");
        };
        let (port, token) = read_lock(&dir.join("instance.lock")).expect("lock V2");
        assert!(!token.is_empty());

        // 1) Penyerang lokal tanpa token: harus ditolak dan tidak memicu on_signal.
        let addr: std::net::SocketAddr = SocketAddrV4::new(Ipv4Addr::LOCALHOST, port).into();
        let mut stream =
            TcpStream::connect_timeout(&addr, Duration::from_millis(600)).expect("koneksi utama");
        stream
            .set_read_timeout(Some(Duration::from_millis(700)))
            .expect("timeout baca");
        stream
            .write_all(b"FOCUS_MAIN\n")
            .expect("kirim tanpa token");
        let mut reply = [0_u8; 32];
        let n = stream.read(&mut reply).expect("balasan penolakan");
        assert!(
            String::from_utf8_lossy(&reply[..n]).starts_with("SITASIRS_DENY"),
            "pesan tanpa token harus ditolak"
        );
        assert!(
            rx.recv_timeout(Duration::from_millis(400)).is_err(),
            "tidak boleh ada sinyal yang diteruskan ke UI"
        );

        // 2) Token yang benar tetap diterima.
        let mut ok_stream =
            TcpStream::connect_timeout(&addr, Duration::from_millis(600)).expect("koneksi kedua");
        ok_stream
            .write_all(format!("FOCUS_MAIN {token}\n").as_bytes())
            .expect("kirim dengan token");
        let mut ok_reply = [0_u8; 32];
        let n2 = ok_stream.read(&mut ok_reply).expect("balasan ACK");
        assert!(String::from_utf8_lossy(&ok_reply[..n2]).starts_with("SITASIRS_ACK"));
        assert_eq!(
            rx.recv_timeout(Duration::from_secs(3)).ok().as_deref(),
            Some("FOCUS_MAIN")
        );

        drop(guard);
        let _ = fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn berkas_lock_hanya_dapat_dibaca_pemilik() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("sitasirs-si-{}", crate::generate_short_id()));
        fs::create_dir_all(&dir).expect("temp dir");
        let decision = SingleInstanceGuard::acquire_or_signal(&dir, Box::new(|_| {}));
        let InstanceDecision::Primary(guard) = decision else {
            panic!("instance pertama harus Primary");
        };
        let mode = fs::metadata(dir.join("instance.lock"))
            .expect("meta lock")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600, "instance.lock harus 0600, bukan {mode:o}");
        drop(guard);
        let _ = fs::remove_dir_all(&dir);
    }
}
