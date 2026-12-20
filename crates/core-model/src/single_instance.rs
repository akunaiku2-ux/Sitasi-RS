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

const LOCK_CONTENT_PREFIX: &str = "SITASIRS_LOCK_V1 port=";
const FOCUS_MSG: &str = "FOCUS_MAIN\n";
const ACK_MSG: &str = "SITASIRS_ACK\n";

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
        if let Some(existing_port) = read_port_from_lock(&lock_path) {
            if try_notify_existing(existing_port) {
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
                let lock_body = format!("{LOCK_CONTENT_PREFIX}{port}\n");
                let _ = fs::create_dir_all(data_root);
                let _ = atomic_write_text(&lock_path, &lock_body);

                let stop_flag = Arc::new(AtomicBool::new(false));
                let thread_flag = Arc::clone(&stop_flag);
                let handle = thread::Builder::new()
                    .name("sitasirs-single-instance-ipc".to_string())
                    .spawn(move || {
                        run_ipc_loop(&listener, &thread_flag, &on_signal);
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

fn run_ipc_loop(listener: &TcpListener, stop: &AtomicBool, on_signal: &(dyn Fn(String) + Send)) {
    let deadline_fallback = Instant::now() + Duration::from_secs(60 * 60 * 24 * 30);
    while !stop.load(Ordering::SeqCst) && Instant::now() < deadline_fallback {
        match listener.accept() {
            Ok((mut stream, _addr)) => {
                let _ = stream.set_read_timeout(Some(Duration::from_millis(700)));
                let _ = stream.set_write_timeout(Some(Duration::from_millis(700)));
                let mut buf = [0_u8; 64];
                if let Ok(n) = stream.read(&mut buf) {
                    let msg = String::from_utf8_lossy(&buf[..n]);
                    let first_line = msg.lines().next().unwrap_or("").trim();
                    if first_line == "FOCUS_MAIN" || first_line == "OPEN_QUICK_PICKER" {
                        let _ = stream.write_all(ACK_MSG.as_bytes());
                        let _ = stream.flush();
                        on_signal(first_line.to_string());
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

fn read_port_from_lock(lock_path: &Path) -> Option<u16> {
    let content = fs::read_to_string(lock_path).ok()?;
    let token = content
        .split_whitespace()
        .find(|t| t.starts_with("port="))?;
    token.strip_prefix("port=")?.parse::<u16>().ok()
}

fn try_notify_existing(port: u16) -> bool {
    if port == 0 {
        return false;
    }
    let addr = SocketAddrV4::new(Ipv4Addr::LOCALHOST, port);
    let timeout = Duration::from_millis(600);
    let Ok(mut stream) = TcpStream::connect_timeout(&addr.into(), timeout) else {
        return false;
    };
    let _ = stream.set_read_timeout(Some(timeout));
    let _ = stream.set_write_timeout(Some(timeout));
    if stream.write_all(FOCUS_MSG.as_bytes()).is_err() || stream.flush().is_err() {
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
}
