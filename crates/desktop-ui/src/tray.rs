//! Integrasi baki sistem (system tray) nyata untuk opsi `minimize_to_tray`.
//!
//! Di Windows modul ini memakai crate `windows` 0.101 yang sudah menjadi dependensi workspace:
//! `Shell_NotifyIconW` untuk ikon baki, jendela pesan tersembunyi dengan thread message loop
//! sendiri, serta menu konteks popup (`CreatePopupMenu`/`TrackPopupMenu`). Tidak ada lagi
//! deklarasi `extern "system"` manual atau `#[repr(C)]` tandingan — audit `A-P5-04`.
//! Di non-Windows opsi berperilaku meminimalkan jendela ke taskbar.

pub(crate) struct TrayHandle {
    #[cfg(target_os = "windows")]
    win: win::WinTray,
}

impl TrayHandle {
    pub(crate) fn new() -> Self {
        Self {
            #[cfg(target_os = "windows")]
            win: win::WinTray::new(),
        }
    }

    /// Pasang ikon baki sistem (Windows). Mengembalikan `true` bila ikon benar-benar terpasang,
    /// sehingga pemanggil tidak akan menyembunyikan jendela bila ikon gagal dibuat.
    pub(crate) fn ensure_tray_icon(
        &mut self,
        ctx: &egui::Context,
        lang: sitasirs_core_model::UiLanguage,
    ) -> bool {
        #[cfg(target_os = "windows")]
        {
            self.win.ensure_icon(ctx, lang)
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = (ctx, lang);
            false
        }
    }

    pub(crate) fn remove_tray_icon(&mut self) {
        #[cfg(target_os = "windows")]
        self.win.remove_icon();
    }

    pub(crate) fn poll_restored(&mut self) -> bool {
        #[cfg(target_os = "windows")]
        {
            self.win.poll_restored()
        }
        #[cfg(not(target_os = "windows"))]
        {
            false
        }
    }

    pub(crate) fn take_quit_requested(&self) -> bool {
        #[cfg(target_os = "windows")]
        {
            self.win.take_quit_requested()
        }
        #[cfg(not(target_os = "windows"))]
        {
            false
        }
    }

    pub(crate) fn shutdown(&mut self) {
        #[cfg(target_os = "windows")]
        self.win.shutdown();
    }
}

impl Drop for TrayHandle {
    fn drop(&mut self) {
        self.shutdown();
    }
}

#[cfg(target_os = "windows")]
// Field pada struktur Win32 mengikuti ejaan resmi Microsoft (`cbSize`, `hWnd`, dll.).
#[allow(non_snake_case)]
mod win {
    use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU8, Ordering};
    use std::sync::{Arc, OnceLock, mpsc};
    use std::thread::JoinHandle;
    use std::time::Duration;

    use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, POINT, WPARAM};
    use windows::Win32::Graphics::Gdi::HBRUSH;
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::Shell::{
        NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_TIP, NIIF_INFO, NIM_ADD, NIM_DELETE, NIM_MODIFY,
        NOTIFYICONDATAW, Shell_NotifyIconW,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
        DispatchMessageW, GetCursorPos, GetMessageW, HCURSOR, HICON, LoadIconW, MENU_ITEM_FLAGS,
        MSG, PEEK_MESSAGE_REMOVE_TYPE, PeekMessageW, PostMessageW, PostQuitMessage, RegisterClassW,
        SetForegroundWindow, TRACK_POPUP_MENU_FLAGS, TrackPopupMenu, WINDOW_EX_STYLE, WINDOW_STYLE,
        WNDCLASS_STYLES, WNDCLASSW,
    };
    use windows::core::PCWSTR;

    const WM_DESTROY: u32 = 0x0002;
    const WM_CLOSE: u32 = 0x0010;
    const WM_LBUTTONUP: u32 = 0x0202;
    const WM_LBUTTONDBLCLK: u32 = 0x0203;
    const WM_RBUTTONUP: u32 = 0x0205;
    const WM_CONTEXTMENU: u32 = 0x007B;
    const WM_USER: u32 = 0x0400;
    const WM_TRAY_CALLBACK: u32 = WM_USER + 81;
    const WM_TRAY_SHUTDOWN: u32 = WM_USER + 83;

    const PM_REMOVE: u32 = 0x0001;
    const WS_POPUP: u32 = 0x8000_0000;

    const MF_STRING: u32 = 0x0000;
    const MF_SEPARATOR: u32 = 0x0800;
    const TPM_RETURNCMD: u32 = 0x0100;
    const TPM_RIGHTBUTTON: u32 = 0x0002;

    const TRAY_ICON_ID: u32 = 1;
    const MENU_OPEN_ID: u32 = 1001;
    const MENU_QUIT_ID: u32 = 1002;

    struct TrayShared {
        hwnd: AtomicIsize,
        icon_added: AtomicBool,
        quit_flag: Arc<AtomicBool>,
        ctx: egui::Context,
        tx_evt: mpsc::Sender<()>,
        /// Bahasa UI aktif (0 = Indonesia, 1 = Inggris) agar menu baki ikut berbahasa
        /// pengguna (audit `U-P3-05`).
        lang: AtomicU8,
    }

    static SHARED: OnceLock<TrayShared> = OnceLock::new();
    static BALLOON_SHOWN: AtomicBool = AtomicBool::new(false);

    pub(super) struct WinTray {
        evt_rx: mpsc::Receiver<()>,
        evt_tx: mpsc::Sender<()>,
        quit_flag: Arc<AtomicBool>,
        join: Option<JoinHandle<()>>,
    }

    impl WinTray {
        pub(super) fn new() -> Self {
            let (tx, rx) = mpsc::channel::<()>();
            Self {
                evt_rx: rx,
                evt_tx: tx,
                quit_flag: Arc::new(AtomicBool::new(false)),
                join: None,
            }
        }

        pub(super) fn ensure_icon(
            &mut self,
            ctx: &egui::Context,
            lang: sitasirs_core_model::UiLanguage,
        ) -> bool {
            let shared = SHARED.get_or_init(|| TrayShared {
                hwnd: AtomicIsize::new(0),
                icon_added: AtomicBool::new(false),
                quit_flag: Arc::clone(&self.quit_flag),
                ctx: ctx.clone(),
                tx_evt: self.evt_tx.clone(),
                lang: AtomicU8::new(0),
            });
            shared.lang.store(
                match lang {
                    sitasirs_core_model::UiLanguage::Indonesian => 0,
                    sitasirs_core_model::UiLanguage::English => 1,
                },
                Ordering::SeqCst,
            );

            if shared.hwnd.load(Ordering::SeqCst) == 0 && !self.start_thread(shared) {
                return false;
            }
            let hwnd = hwnd_from(shared.hwnd.load(Ordering::SeqCst));
            if hwnd.0.is_null() {
                return false;
            }
            let nid = build_notify(hwnd);
            let ok = if shared.icon_added.load(Ordering::SeqCst) {
                // SAFETY: `nid` adalah `NOTIFYICONDATAW` valid dan `hWnd` berasal dari window milik
                // thread tray yang aktif; `cbSize` diisi ukuran struct dari crate `windows`.
                unsafe { Shell_NotifyIconW(NIM_MODIFY, &nid).as_bool() }
            } else {
                // SAFETY: sama seperti di atas; `Shell_NotifyIconW` mendaftarkan pasangan (hWnd, uID).
                let res = unsafe { Shell_NotifyIconW(NIM_ADD, &nid).as_bool() };
                shared.icon_added.store(res, Ordering::SeqCst);
                res
            };
            if ok && !BALLOON_SHOWN.swap(true, Ordering::SeqCst) {
                show_balloon_once(hwnd);
            }
            ok
        }

        pub(super) fn remove_icon(&mut self) {
            if let Some(shared) = SHARED.get() {
                remove_icon_for(shared, hwnd_from(shared.hwnd.load(Ordering::SeqCst)));
            }
        }

        pub(super) fn poll_restored(&mut self) -> bool {
            let mut restored = false;
            while self.evt_rx.try_recv().is_ok() {
                restored = true;
            }
            restored
        }

        pub(super) fn take_quit_requested(&self) -> bool {
            self.quit_flag.swap(false, Ordering::SeqCst)
        }

        pub(super) fn shutdown(&mut self) {
            self.remove_icon();
            if let Some(shared) = SHARED.get() {
                let hwnd = hwnd_from(shared.hwnd.load(Ordering::SeqCst));
                if !hwnd.0.is_null() {
                    // SAFETY: mengirim pesan kustom ke window milik thread tray untuk mematikannya.
                    unsafe {
                        let _ = PostMessageW(Some(hwnd), WM_TRAY_SHUTDOWN, WPARAM(0), LPARAM(0));
                    }
                }
            }
            if let Some(j) = self.join.take() {
                let _ = j.join();
            }
        }

        fn start_thread(&mut self, shared: &'static TrayShared) -> bool {
            if let Some(prev) = self.join.take() {
                if prev.is_finished() {
                    let _ = prev.join();
                } else {
                    self.join = Some(prev);
                    return false;
                }
            }

            let (init_tx, init_rx) = mpsc::sync_channel::<bool>(1);
            let join_res = std::thread::Builder::new()
                .name("sitasirs-tray-icon".to_string())
                .spawn(move || tray_thread_main(shared, &init_tx));

            let Ok(join_handle) = join_res else {
                return false;
            };
            if init_rx
                .recv_timeout(Duration::from_secs(3))
                .unwrap_or(false)
            {
                self.join = Some(join_handle);
                true
            } else {
                let _ = join_handle.join();
                false
            }
        }
    }

    fn hwnd_from(raw: isize) -> HWND {
        HWND(raw as *mut core::ffi::c_void)
    }

    fn size_of_notify() -> u32 {
        std::mem::size_of::<NOTIFYICONDATAW>() as u32
    }

    fn to_wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn copy_fixed<const N: usize>(src: &[u16]) -> [u16; N] {
        let mut out = [0_u16; N];
        let take = src.len().min(N.saturating_sub(1));
        out[..take].copy_from_slice(&src[..take]);
        out
    }

    fn load_app_icon() -> HICON {
        // IDI_APPLICATION = 32512 (MAKEINTRESOURCEW dari ID resource bawaan Windows).
        let idi_application = PCWSTR(32_512_usize as *const u16);
        // SAFETY: resource ikon bawaan sistem Windows dimuat oleh `LoadIconW` dengan HINSTANCE null.
        unsafe { LoadIconW(None, idi_application).unwrap_or_default() }
    }

    fn build_notify(hwnd: HWND) -> NOTIFYICONDATAW {
        let tip = to_wide("SitasiRS");
        let hicon = load_app_icon();
        NOTIFYICONDATAW {
            cbSize: size_of_notify(),
            hWnd: hwnd,
            uID: TRAY_ICON_ID,
            uFlags: if hicon.0.is_null() {
                NIF_MESSAGE | NIF_TIP
            } else {
                NIF_MESSAGE | NIF_ICON | NIF_TIP
            },
            uCallbackMessage: WM_TRAY_CALLBACK,
            hIcon: hicon,
            szTip: copy_fixed::<128>(&tip),
            ..Default::default()
        }
    }

    fn show_balloon_once(hwnd: HWND) {
        let title = to_wide("SitasiRS");
        let body =
            to_wide("Aplikasi tetap berjalan di baki sistem. Klik ikon ini untuk membuka kembali.");
        let nid = NOTIFYICONDATAW {
            cbSize: size_of_notify(),
            hWnd: hwnd,
            uID: TRAY_ICON_ID,
            uFlags: NIF_INFO,
            uCallbackMessage: WM_TRAY_CALLBACK,
            hIcon: HICON::default(),
            szInfo: copy_fixed::<256>(&body),
            szInfoTitle: copy_fixed::<64>(&title),
            dwInfoFlags: NIIF_INFO,
            ..Default::default()
        };
        // SAFETY: `nid` valid di stack selama pemanggilan Win32.
        unsafe {
            let _ = Shell_NotifyIconW(NIM_MODIFY, &nid);
        }
    }

    fn remove_icon_for(shared: &TrayShared, hwnd: HWND) {
        if shared.icon_added.swap(false, Ordering::SeqCst) && !hwnd.0.is_null() {
            let nid = build_notify(hwnd);
            // SAFETY: `nid` valid di stack dengan `cbSize` yang sesuai.
            unsafe {
                let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
            }
        }
    }

    fn restore_window(shared: &TrayShared, hwnd: HWND) {
        remove_icon_for(shared, hwnd);
        shared
            .ctx
            .send_viewport_cmd(egui::ViewportCommand::Visible(true));
        shared
            .ctx
            .send_viewport_cmd(egui::ViewportCommand::Minimized(false));
        shared.ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        shared.ctx.request_repaint();
        let _ = shared.tx_evt.send(());
    }

    fn show_context_menu(hwnd: HWND, shared: &TrayShared) {
        let lang = if shared.lang.load(Ordering::SeqCst) == 1 {
            sitasirs_core_model::UiLanguage::English
        } else {
            sitasirs_core_model::UiLanguage::Indonesian
        };
        let lbl_open = to_wide(crate::i18n::tr(lang, "Buka SitasiRS"));
        let lbl_quit = to_wide(crate::i18n::tr(lang, "Keluar"));

        // SAFETY: menu popup dibuat, diisi, dilacak secara modal di thread tray, lalu dihancurkan.
        let menu = unsafe { CreatePopupMenu() };
        let Ok(menu) = menu else {
            return;
        };
        // SAFETY: `menu` baru dibuat di atas; label UTF-16 hidup selama blok ini.
        let cmd = unsafe {
            let _ = AppendMenuW(
                menu,
                MENU_ITEM_FLAGS(MF_STRING),
                MENU_OPEN_ID as usize,
                PCWSTR(lbl_open.as_ptr()),
            );
            let _ = AppendMenuW(menu, MENU_ITEM_FLAGS(MF_SEPARATOR), 0, PCWSTR::null());
            let _ = AppendMenuW(
                menu,
                MENU_ITEM_FLAGS(MF_STRING),
                MENU_QUIT_ID as usize,
                PCWSTR(lbl_quit.as_ptr()),
            );

            let _ = SetForegroundWindow(hwnd);
            let mut pt = POINT::default();
            let _ = GetCursorPos(&mut pt);
            let cmd = TrackPopupMenu(
                menu,
                TRACK_POPUP_MENU_FLAGS(TPM_RIGHTBUTTON | TPM_RETURNCMD),
                pt.x,
                pt.y,
                None,
                hwnd,
                None,
            );
            let _ = DestroyMenu(menu);
            cmd.0 as u32
        };

        if cmd == MENU_OPEN_ID {
            restore_window(shared, hwnd);
        } else if cmd == MENU_QUIT_ID {
            remove_icon_for(shared, hwnd);
            shared.quit_flag.store(true, Ordering::SeqCst);
            // Pastikan jendela tampil sebentar agar loop UI `eframe`/winit aktif memproses
            // perintah `ViewportCommand::Close` (jendela tidak tertinggal berjalan tanpa GUI).
            shared
                .ctx
                .send_viewport_cmd(egui::ViewportCommand::Visible(true));
            shared
                .ctx
                .send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            shared.ctx.request_repaint();
        }
    }

    unsafe extern "system" fn tray_wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if let Some(shared) = SHARED.get() {
            match msg {
                WM_TRAY_CALLBACK => {
                    let ev = lparam.0 as u32;
                    if ev == WM_LBUTTONUP || ev == WM_LBUTTONDBLCLK {
                        restore_window(shared, hwnd);
                        return LRESULT(0);
                    }
                    if ev == WM_RBUTTONUP || ev == WM_CONTEXTMENU {
                        show_context_menu(hwnd, shared);
                        return LRESULT(0);
                    }
                }
                WM_TRAY_SHUTDOWN | WM_CLOSE => {
                    remove_icon_for(shared, hwnd);
                    // SAFETY: `hwnd` adalah window pesan internal milik thread ini (bukan jendela aplikasi).
                    unsafe {
                        let _ = DestroyWindow(hwnd);
                    }
                    return LRESULT(0);
                }
                WM_DESTROY => {
                    // SAFETY: menghentikan loop pesan thread tray setelah window dihancurkan.
                    unsafe { PostQuitMessage(0) };
                    return LRESULT(0);
                }
                _ => {}
            }
        }

        // SAFETY: meneruskan pesan window lain ke prosedur bawaan Windows untuk `hwnd` yang valid.
        unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
    }

    fn tray_thread_main(shared: &'static TrayShared, init_tx: &mpsc::SyncSender<bool>) {
        // SAFETY: inisialisasi antrean pesan Win32 thread ini dengan pesan lokal valid.
        unsafe {
            let mut warmup = MSG::default();
            let _ = PeekMessageW(&mut warmup, None, 0, 0, PEEK_MESSAGE_REMOVE_TYPE(PM_REMOVE));
        }

        // SAFETY: GetModuleHandleW(NULL) mengambil HINSTANCE modul executable saat ini.
        let hinst = unsafe { GetModuleHandleW(None) }.unwrap_or_default();
        let cls_name = to_wide("SitasirsTrayMessageWindow");
        let wnd_name = to_wide("SitasiRS Tray");
        let wc = WNDCLASSW {
            style: WNDCLASS_STYLES(0),
            lpfnWndProc: Some(tray_wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: HINSTANCE(hinst.0),
            hIcon: HICON::default(),
            hCursor: HCURSOR::default(),
            hbrBackground: HBRUSH::default(),
            lpszMenuName: PCWSTR::null(),
            lpszClassName: PCWSTR(cls_name.as_ptr()),
        };
        // SAFETY: `wc` dan seluruh pointer string UTF-16 di dalamnya hidup selama scope thread ini.
        let atom = unsafe { RegisterClassW(&wc) };
        if atom == 0 {
            let _ = init_tx.send(false);
            return;
        }

        // SAFETY: membuat window tersembunyi (WS_POPUP, tidak pernah ShowWindow) milik thread ini.
        let hwnd = unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE(0),
                PCWSTR(cls_name.as_ptr()),
                PCWSTR(wnd_name.as_ptr()),
                WINDOW_STYLE(WS_POPUP),
                0,
                0,
                0,
                0,
                None,
                None,
                Some(HINSTANCE(hinst.0)),
                None,
            )
        };
        let Ok(hwnd) = hwnd else {
            let _ = init_tx.send(false);
            return;
        };
        if hwnd.0.is_null() {
            let _ = init_tx.send(false);
            return;
        }

        shared.hwnd.store(hwnd.0 as isize, Ordering::SeqCst);
        let _ = init_tx.send(true);

        loop {
            let mut msg = MSG::default();
            // SAFETY: menunggu pesan thread ini sampai WM_QUIT; `msg` pointer valid di stack.
            let ret = unsafe { GetMessageW(&mut msg, None, 0, 0) };
            if ret.0 <= 0 {
                break;
            }
            // SAFETY: `msg` telah terisi valid oleh GetMessageW.
            unsafe {
                let _ = DispatchMessageW(&msg);
            }
        }

        remove_icon_for(shared, hwnd);
        shared.hwnd.store(0, Ordering::SeqCst);
    }
}

#[cfg(test)]
mod tests {
    use super::TrayHandle;

    /// `A-P5-04`: modul baki sistem harus aman dipakai di lingkungan uji tanpa jendela nyata.
    ///
    /// Uji ini menyentuh permukaan yang sama dengan jalur produksi (`new`, `poll_restored`,
    /// `take_quit_requested`, `ensure_tray_icon`, `shutdown`) tanpa pernah membuat ikon baki di
    /// Windows, sehingga tidak ada thread pesan Win32 yang tertinggal setelah uji selesai.
    #[test]
    fn tray_handle_aman_tanpa_jendela_nyata() {
        let mut tray = TrayHandle::new();
        assert!(!tray.poll_restored(), "belum ada permintaan pulih");
        assert!(!tray.take_quit_requested(), "belum ada permintaan keluar");
        #[cfg(not(target_os = "windows"))]
        {
            let ctx = egui::Context::default();
            assert!(
                !tray.ensure_tray_icon(&ctx, sitasirs_core_model::UiLanguage::Indonesian),
                "di luar Windows ikon baki tidak dipasang"
            );
            assert!(!tray.poll_restored());
        }
        tray.shutdown();
    }
}
