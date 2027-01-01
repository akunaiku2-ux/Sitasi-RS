//! Listener hotkey global Windows kontekstual via *low-level keyboard hook* (`WH_KEYBOARD_LL`).
//!
//! Berbeda dengan `RegisterHotKey` yang menelan tombol di seluruh sistem operasi, hook `WH_KEYBOARD_LL`
//! hanya memblokir pintasan (`LRESULT(1)`) bila **dua syarat terpenuhi bersamaan** (`§5.6.2`, `§8.7`):
//! 1. Kombinasi tombol yang ditekan cocok dengan preset hotkey aktif, DAN
//! 2. Jendela foreground benar-benar milik proses `WINWORD.EXE` (`win_com::winword_is_foreground`).
//!
//! Di luar Word (mis. Excel, browser, Windows Explorer), tombol yang sama diteruskan 100% normal ke
//! aplikasi tersebut lewat `CallNextHookEx`. Di dalam Word, `Alt+M` tidak memicu KeyTip *Mailings*
//! bawaan karena pesan tombolnya dikonsumsi oleh hook kita saja.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VIRTUAL_KEY, VK_CONTROL, VK_MENU, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetMessageW, KBDLLHOOKSTRUCT, LLKHF_INJECTED, MSG, PM_REMOVE,
    PeekMessageW, PostThreadMessageW, SetWindowsHookExW, TranslateMessage, UnhookWindowsHookEx,
    WH_KEYBOARD_LL, WM_APP, WM_KEYDOWN, WM_QUIT, WM_SYSKEYDOWN,
};

use crate::{HotkeyBinding, win_com};

const WM_HOTKEY_WAKE: u32 = WM_APP + 1;
const REPEAT_DEBOUNCE: Duration = Duration::from_millis(350);

struct HookShared {
    binding: Mutex<HotkeyBinding>,
    last_fire: Mutex<Instant>,
    cb: Arc<dyn Fn() + Send + Sync>,
}

static HOOK_SHARED: Mutex<Option<Arc<HookShared>>> = Mutex::new(None);

fn lock_shared_slot() -> std::sync::MutexGuard<'static, Option<Arc<HookShared>>> {
    match HOOK_SHARED.lock() {
        Ok(g) => g,
        Err(poisoned) => poisoned.into_inner(),
    }
}

/// Memeriksa kecocokan tombol & modifier (`Alt`/`Ctrl`/`Shift` harus cocok persis agar pintasan
/// seperti `Ctrl+Alt+M` tidak memicu preset `Alt+M`).
fn matches_key_combo(
    b: &HotkeyBinding,
    vk_code: u32,
    alt_down: bool,
    ctrl_down: bool,
    shift_down: bool,
) -> bool {
    if alt_down != b.alt || ctrl_down != b.control || shift_down != b.shift {
        return false;
    }
    if b.f_number > 0 {
        let target_fk = 0x70_u32 + u32::from(b.f_number.saturating_sub(1));
        vk_code == target_fk
    } else {
        u32::from(b.key_char.to_ascii_uppercase() as u8) == vk_code
    }
}

/// Kode tombol virtual Win32 utama dari sebuah binding (`F1`..`F24` atau karakter huruf/angka).
///
/// Dipakai sebagai saringan pertama sehingga hook tidak perlu menyentuh `GetAsyncKeyState`
/// untuk setiap ketukan yang bukan milik pintasan (audit `A-P2-14`).
fn binding_primary_vk(b: &HotkeyBinding) -> u32 {
    if b.f_number > 0 {
        0x70 + u32::from(b.f_number.saturating_sub(1))
    } else {
        u32::from(b.key_char.to_ascii_uppercase() as u8)
    }
}

/// Status tiga tombol modifier yang dibaca sekali untuk satu ketukan (audit `A-P2-14`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct ModifierState {
    alt: bool,
    ctrl: bool,
    shift: bool,
}

impl ModifierState {
    /// Membaca seluruh modifier dalam satu rangkaian (hanya dipanggil saat tombol utama cocok).
    fn read() -> Self {
        Self {
            alt: vk_is_down(VK_MENU),
            ctrl: vk_is_down(VK_CONTROL),
            shift: vk_is_down(VK_SHIFT),
        }
    }
}

fn vk_is_down(vk: VIRTUAL_KEY) -> bool {
    // SAFETY: `GetAsyncKeyState` bersifat read-only untuk membaca state bit tombol virtual Win32.
    (unsafe { GetAsyncKeyState(i32::from(vk.0)) } as u16 & 0x8000) != 0
}

unsafe extern "system" fn hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let msg = u32::try_from(wparam.0).unwrap_or(0);
    if code >= 0 && (msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN) && lparam.0 != 0 {
        let kb_ptr = lparam.0 as *const KBDLLHOOKSTRUCT;
        // SAFETY: untuk `WH_KEYBOARD_LL` dengan pesan keyboard, Win32 mengirim `lparam` sebagai
        // pointer valid ke `KBDLLHOOKSTRUCT` yang hidup selama callback hook ini berlangsung.
        let (vk_code, injected) =
            unsafe { ((*kb_ptr).vkCode, (*kb_ptr).flags.0 & LLKHF_INJECTED.0 != 0) };

        if !injected {
            let shared_opt = lock_shared_slot().as_ref().map(Arc::clone);
            if let Some(shared) = shared_opt {
                let binding = match shared.binding.lock() {
                    Ok(g) => *g,
                    Err(poisoned) => *poisoned.into_inner(),
                };
                // Jalur cepat: ketukan yang bukan tombol pintasan tidak memicu pembacaan modifier
                // sama sekali (audit A-P2-14 — sebelumnya 3× `GetAsyncKeyState` per ketukan).
                let mods = if vk_code == binding_primary_vk(&binding) {
                    Some(ModifierState::read())
                } else {
                    None
                };
                if let Some(mods) = mods
                    && matches_key_combo(&binding, vk_code, mods.alt, mods.ctrl, mods.shift)
                    && win_com::winword_is_foreground()
                {
                    let should_fire = {
                        let mut last = match shared.last_fire.lock() {
                            Ok(g) => g,
                            Err(poisoned) => poisoned.into_inner(),
                        };
                        if last.elapsed() >= REPEAT_DEBOUNCE {
                            *last = Instant::now();
                            true
                        } else {
                            false
                        }
                    };
                    if should_fire {
                        (shared.cb)();
                    }
                    // Kembalikan 1 agar Windows memblokir tombol (mencegah KeyTip Mailings bawaan Word).
                    return LRESULT(1);
                }
            }
        }
    }

    // SAFETY: meneruskan pesan keyboard ke chain hook berikutnya sesuai kontrak `WH_KEYBOARD_LL`.
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

enum HotkeyCmd {
    Rebind(HotkeyBinding, mpsc::Sender<Result<(), String>>),
    Stop,
}

pub(crate) struct HotkeyThread {
    tx: mpsc::Sender<HotkeyCmd>,
    tid: Arc<AtomicU32>,
    join: Option<JoinHandle<()>>,
}

impl HotkeyThread {
    pub fn start(b: HotkeyBinding, cb: Arc<dyn Fn() + Send + Sync>) -> Result<Self, String> {
        let (tx, rx) = mpsc::channel::<HotkeyCmd>();
        let (init_tx, init_rx) = mpsc::sync_channel::<Result<(), String>>(1);
        let tid_cell = Arc::new(AtomicU32::new(0));
        let tid_for_thread = Arc::clone(&tid_cell);

        let join = thread::Builder::new()
            .name("sitasirs-hotkey-listener".to_string())
            .spawn(move || {
                // Membuat message queue Win32 untuk thread ini terlebih dahulu (`WH_KEYBOARD_LL`
                // mengirim callback ke thread yang memasang hook lewat message loop thread tersebut).
                // SAFETY: `warmup` pointer valid lokal di stack, `PM_REMOVE` aman dipakai.
                unsafe {
                    let mut warmup: MSG = std::mem::zeroed();
                    let _ = PeekMessageW(&mut warmup, None, 0, 0, PM_REMOVE);
                }

                // SAFETY: `GetCurrentThreadId` bersifat read-only dan selalu valid untuk thread berjalan.
                let tid = unsafe { GetCurrentThreadId() };
                tid_for_thread.store(tid, Ordering::SeqCst);

                let shared = Arc::new(HookShared {
                    binding: Mutex::new(b),
                    last_fire: Mutex::new(Instant::now() - Duration::from_secs(2)),
                    cb,
                });
                {
                    let mut slot = lock_shared_slot();
                    *slot = Some(Arc::clone(&shared));
                }

                // SAFETY: callback `hook_proc` beralamat statis di modul exe ini; untuk hook keyboard
                // tingkat rendah (`WH_KEYBOARD_LL`) callback dijalankan di konteks thread pemasang,
                // `hMod` `None` dan `dwThreadId = 0` adalah pola baku untuk `WH_KEYBOARD_LL` dari EXE.
                let hook = unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook_proc), None, 0) };
                let hook_handle = match hook {
                    Ok(h) => {
                        let _ = init_tx.send(Ok(()));
                        h
                    }
                    Err(e) => {
                        let mut slot = lock_shared_slot();
                        if slot.as_ref().is_some_and(|cur| Arc::ptr_eq(cur, &shared)) {
                            *slot = None;
                        }
                        let _ = init_tx.send(Err(format!(
                            "Gagal memasang hook keyboard kontekstual (`WH_KEYBOARD_LL`): {e}. \
                             Coba preset pintasan lain atau jalankan ulang aplikasi."
                        )));
                        return;
                    }
                };

                let mut running = true;
                while running {
                    while let Ok(cmd) = rx.try_recv() {
                        match cmd {
                            HotkeyCmd::Stop => {
                                running = false;
                                break;
                            }
                            HotkeyCmd::Rebind(nb, reply_tx) => {
                                let mut cur = match shared.binding.lock() {
                                    Ok(g) => g,
                                    Err(poisoned) => poisoned.into_inner(),
                                };
                                *cur = nb;
                                let _ = reply_tx.send(Ok(()));
                            }
                        }
                    }
                    if !running {
                        break;
                    }

                    // SAFETY: `MSG` adalah struct C biasa berisi handle dan integer yang valid saat di-zero.
                    let mut msg: MSG = unsafe { std::mem::zeroed() };
                    // SAFETY: `GetMessageW` memblokir thread dengan CPU ~0% hingga ada pesan (termasuk
                    // delivery callback hook `WH_KEYBOARD_LL` oleh Windows). `hwnd=None` mengambil
                    // pesan milik thread ini (untuk pesan bangun `WM_HOTKEY_WAKE` dan `WM_QUIT`).
                    let ret = unsafe { GetMessageW(&mut msg, None, 0, 0) };
                    if ret.0 <= 0 || msg.message == WM_QUIT {
                        break;
                    }
                    // SAFETY: `msg` telah terisi valid oleh `GetMessageW` dan pointer-nya valid di stack.
                    unsafe {
                        let _ = TranslateMessage(&msg);
                        let _ = DispatchMessageW(&msg);
                    }
                }

                // SAFETY: `hook_handle` didapat dari `SetWindowsHookExW` pada thread ini dan belum dilepas.
                let _ = unsafe { UnhookWindowsHookEx(hook_handle) };
                {
                    let mut slot = lock_shared_slot();
                    if slot.as_ref().is_some_and(|cur| Arc::ptr_eq(cur, &shared)) {
                        *slot = None;
                    }
                }
            })
            .map_err(|e| format!("Gagal membuat thread hotkey listener: {e}"))?;

        match init_rx.recv_timeout(Duration::from_secs(3)) {
            Ok(Ok(())) => Ok(Self {
                tx,
                tid: tid_cell,
                join: Some(join),
            }),
            Ok(Err(msg)) => {
                let _ = join.join();
                Err(msg)
            }
            Err(_) => {
                let _ = tx.send(HotkeyCmd::Stop);
                post_wake(&tid_cell);
                let _ = join.join();
                Err("Timeout saat menginisialisasi hotkey global.".to_string())
            }
        }
    }

    pub fn re_register(&mut self, b: HotkeyBinding) -> Result<(), String> {
        let (rtx, rrx) = mpsc::channel();
        self.tx
            .send(HotkeyCmd::Rebind(b, rtx))
            .map_err(|_| "Thread hotkey sudah berhenti".to_string())?;
        post_wake(&self.tid);
        rrx.recv_timeout(Duration::from_secs(3))
            .map_err(|_| "Timeout saat mengganti hotkey".to_string())?
    }
}

fn post_wake(tid: &Arc<AtomicU32>) {
    let tid_val = tid.load(Ordering::SeqCst);
    if tid_val != 0 {
        // SAFETY: mengirim pesan custom ke thread queue ID `tid_val` (diabaikan bila thread sudah tutup).
        let _ = unsafe { PostThreadMessageW(tid_val, WM_HOTKEY_WAKE, WPARAM(0), LPARAM(0)) };
    }
}

impl Drop for HotkeyThread {
    fn drop(&mut self) {
        let _ = self.tx.send(HotkeyCmd::Stop);
        post_wake(&self.tid);
        if let Some(h) = self.join.take() {
            let _ = h.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn alt_m() -> HotkeyBinding {
        HotkeyBinding {
            alt: true,
            control: false,
            shift: false,
            key_char: 'M',
            f_number: 0,
        }
    }

    #[test]
    fn combo_alt_m_matches_only_exact_modifiers() {
        let b = alt_m();
        assert!(matches_key_combo(&b, 0x4D, true, false, false));
        assert!(!matches_key_combo(&b, 0x4D, false, false, false));
        assert!(!matches_key_combo(&b, 0x4D, true, true, false));
        assert!(!matches_key_combo(&b, 0x4D, true, false, true));
        assert!(!matches_key_combo(&b, 0x58, true, false, false));
    }

    #[test]
    fn combo_f9_and_alt_shift_m_match() {
        let f9 = HotkeyBinding {
            alt: false,
            control: false,
            shift: false,
            key_char: 'F',
            f_number: 9,
        };
        assert!(matches_key_combo(&f9, 0x78, false, false, false));
        assert!(!matches_key_combo(&f9, 0x78, false, true, false));

        let asm = HotkeyBinding {
            alt: true,
            control: false,
            shift: true,
            key_char: 'M',
            f_number: 0,
        };
        assert!(matches_key_combo(&asm, 0x4D, true, false, true));
        assert!(!matches_key_combo(&asm, 0x4D, true, false, false));
    }
}
