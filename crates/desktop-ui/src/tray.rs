//! Integrasi baki sistem (system tray) nyata untuk opsi `minimize_to_tray`.
//!
//! Di Windows modul ini memakai Win32 API (`Shell_NotifyIconW` + jendela pesan tersembunyi
//! dengan thread message loop sendiri dan menu konteks popup) melalui deklarasi FFI langsung
//! ke pustaka sistem bawaan `user32.dll`, `shell32.dll`, dan `kernel32.dll` — tanpa menambah
//! dependensi Cargo baru. Di non-Windows opsi berperilaku meminimalkan jendela ke taskbar.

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
    use core::ffi::c_void;
    use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU8, Ordering};
    use std::sync::{Arc, OnceLock, mpsc};
    use std::thread::JoinHandle;
    use std::time::Duration;

    type Handle = *mut c_void;
    type Hwnd = Handle;
    type Hicon = Handle;
    type Hmenu = Handle;
    type Hinstance = Handle;

    type WndProcFn = Option<unsafe extern "system" fn(Hwnd, u32, usize, isize) -> isize>;

    #[repr(C)]
    #[allow(dead_code)]
    struct WndClassW {
        style: u32,
        lpfnWndProc: WndProcFn,
        cbClsExtra: i32,
        cbWndExtra: i32,
        hInstance: Hinstance,
        hIcon: Hicon,
        hCursor: Handle,
        hbrBackground: Handle,
        lpszMenuName: *const u16,
        lpszClassName: *const u16,
    }

    #[repr(C)]
    #[allow(dead_code)]
    struct GuidFfi {
        data1: u32,
        data2: u16,
        data3: u16,
        data4: [u8; 8],
    }

    #[repr(C)]
    #[allow(dead_code)]
    struct NotifyIconDataW {
        cbSize: u32,
        hWnd: Hwnd,
        uID: u32,
        uFlags: u32,
        uCallbackMessage: u32,
        hIcon: Hicon,
        szTip: [u16; 128],
        dwState: u32,
        dwStateMask: u32,
        szInfo: [u16; 256],
        uVersion: u32,
        szInfoTitle: [u16; 64],
        dwInfoFlags: u32,
        guidItem: GuidFfi,
        hBalloonIcon: Hicon,
    }

    #[repr(C)]
    #[allow(dead_code)]
    struct MsgFfi {
        hwnd: Hwnd,
        message: u32,
        wParam: usize,
        lParam: isize,
        time: u32,
        pt_x: i32,
        pt_y: i32,
        l_private: u32,
    }

    #[repr(C)]
    #[allow(dead_code)]
    struct PointFfi {
        x: i32,
        y: i32,
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn RegisterClassW(wnd_class: *const WndClassW) -> u16;
        fn CreateWindowExW(
            ex_style: u32,
            class_name: *const u16,
            window_name: *const u16,
            style: u32,
            x: i32,
            y: i32,
            width: i32,
            height: i32,
            parent: Hwnd,
            menu: Handle,
            instance: Hinstance,
            param: *const c_void,
        ) -> Hwnd;
        fn DefWindowProcW(hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> isize;
        fn DestroyWindow(hwnd: Hwnd) -> i32;
        fn DispatchMessageW(msg: *const MsgFfi) -> isize;
        fn GetMessageW(msg: *mut MsgFfi, hwnd: Hwnd, filter_min: u32, filter_max: u32) -> i32;
        fn PeekMessageW(
            msg: *mut MsgFfi,
            hwnd: Hwnd,
            filter_min: u32,
            filter_max: u32,
            remove: u32,
        ) -> i32;
        fn PostMessageW(hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> i32;
        fn PostQuitMessage(exit_code: i32);
        fn CreatePopupMenu() -> Hmenu;
        fn AppendMenuW(menu: Hmenu, flags: u32, item: usize, text: *const u16) -> i32;
        fn DestroyMenu(menu: Hmenu) -> i32;
        fn TrackPopupMenu(
            menu: Hmenu,
            flags: u32,
            x: i32,
            y: i32,
            reserved: i32,
            hwnd: Hwnd,
            rect: *const c_void,
        ) -> u32;
        fn SetForegroundWindow(hwnd: Hwnd) -> i32;
        fn GetCursorPos(point: *mut PointFfi) -> i32;
        fn LoadIconW(instance: Hinstance, icon_name: *const u16) -> Hicon;
    }

    #[link(name = "shell32")]
    unsafe extern "system" {
        fn Shell_NotifyIconW(message: u32, data: *mut NotifyIconDataW) -> i32;
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetModuleHandleW(module_name: *const u16) -> Handle;
    }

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

    const NIM_ADD: u32 = 0x0000_0000;
    const NIM_MODIFY: u32 = 0x0000_0001;
    const NIM_DELETE: u32 = 0x0000_0002;
    const NIF_MESSAGE: u32 = 0x0000_0001;
    const NIF_ICON: u32 = 0x0000_0002;
    const NIF_TIP: u32 = 0x0000_0004;
    const NIF_INFO: u32 = 0x0000_0010;
    const NIIF_INFO: u32 = 0x0000_0001;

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
            let hwnd = shared.hwnd.load(Ordering::SeqCst);
            if hwnd == 0 {
                return false;
            }
            let mut nid = build_notify(hwnd);
            let ok = if shared.icon_added.load(Ordering::SeqCst) {
                // SAFETY: `nid` adalah struct `#[repr(C)]` valid dan `hWnd` berasal dari window milik thread tray aktif.
                unsafe { Shell_NotifyIconW(NIM_MODIFY, &mut nid) != 0 }
            } else {
                // SAFETY: sama seperti di atas; `Shell_NotifyIconW` mendaftarkan pasangan (hWnd, uID).
                let res = unsafe { Shell_NotifyIconW(NIM_ADD, &mut nid) != 0 };
                shared.icon_added.store(res, Ordering::SeqCst);
                res
            };
            if ok && !BALLOON_SHOWN.swap(true, Ordering::SeqCst) {
                show_balloon_once(hwnd as Hwnd);
            }
            ok
        }

        pub(super) fn remove_icon(&mut self) {
            if let Some(shared) = SHARED.get() {
                remove_icon_for(shared, shared.hwnd.load(Ordering::SeqCst) as Hwnd);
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
                let hwnd = shared.hwnd.load(Ordering::SeqCst);
                if hwnd != 0 {
                    // SAFETY: mengirim pesan kustom ke window milik thread tray untuk mematikannya dengan rapi.
                    unsafe {
                        let _ = PostMessageW(hwnd as Hwnd, WM_TRAY_SHUTDOWN, 0, 0);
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

    fn size_of_notify() -> u32 {
        std::mem::size_of::<NotifyIconDataW>() as u32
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

    fn empty_guid() -> GuidFfi {
        GuidFfi {
            data1: 0,
            data2: 0,
            data3: 0,
            data4: [0_u8; 8],
        }
    }

    fn load_app_icon() -> Hicon {
        // IDI_APPLICATION = 32512 (MAKEINTRESOURCEW dari ID resource bawaan Windows).
        let idi_application: usize = 32_512;
        // SAFETY: resource ikon bawaan sistem Windows dimuat oleh `LoadIconW` dengan HINSTANCE null.
        unsafe { LoadIconW(std::ptr::null_mut(), idi_application as *const u16) }
    }

    fn build_notify(hwnd_raw: isize) -> NotifyIconDataW {
        let tip = to_wide("SitasiRS");
        let hicon = load_app_icon();
        NotifyIconDataW {
            cbSize: size_of_notify(),
            hWnd: hwnd_raw as Hwnd,
            uID: TRAY_ICON_ID,
            uFlags: if hicon.is_null() {
                NIF_MESSAGE | NIF_TIP
            } else {
                NIF_MESSAGE | NIF_ICON | NIF_TIP
            },
            uCallbackMessage: WM_TRAY_CALLBACK,
            hIcon: hicon,
            szTip: copy_fixed::<128>(&tip),
            dwState: 0,
            dwStateMask: 0,
            szInfo: [0_u16; 256],
            uVersion: 0,
            szInfoTitle: [0_u16; 64],
            dwInfoFlags: 0,
            guidItem: empty_guid(),
            hBalloonIcon: std::ptr::null_mut(),
        }
    }

    fn show_balloon_once(hwnd: Hwnd) {
        let title = to_wide("SitasiRS");
        let body =
            to_wide("Aplikasi tetap berjalan di baki sistem. Klik ikon ini untuk membuka kembali.");
        let mut info_nid = NotifyIconDataW {
            cbSize: size_of_notify(),
            hWnd: hwnd,
            uID: TRAY_ICON_ID,
            uFlags: NIF_INFO,
            uCallbackMessage: WM_TRAY_CALLBACK,
            hIcon: std::ptr::null_mut(),
            szTip: [0_u16; 128],
            dwState: 0,
            dwStateMask: 0,
            szInfo: copy_fixed::<256>(&body),
            uVersion: 0,
            szInfoTitle: copy_fixed::<64>(&title),
            dwInfoFlags: NIIF_INFO,
            guidItem: empty_guid(),
            hBalloonIcon: std::ptr::null_mut(),
        };
        // SAFETY: `info_nid` valid di stack selama pemanggilan Win32.
        unsafe {
            let _ = Shell_NotifyIconW(NIM_MODIFY, &mut info_nid);
        }
    }

    fn remove_icon_for(shared: &TrayShared, hwnd_ptr: Hwnd) {
        if shared.icon_added.swap(false, Ordering::SeqCst) && !hwnd_ptr.is_null() {
            let mut nid = build_notify(hwnd_ptr as isize);
            // SAFETY: `nid` valid di stack dengan `cbSize` yang sesuai.
            unsafe {
                let _ = Shell_NotifyIconW(NIM_DELETE, &mut nid);
            }
        }
    }

    fn restore_window(shared: &TrayShared, hwnd_ptr: Hwnd) {
        remove_icon_for(shared, hwnd_ptr);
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

    fn show_context_menu(hwnd: Hwnd, shared: &TrayShared) {
        // SAFETY: menu popup dibuat, diisi, dilacak secara modal di thread tray, lalu dihancurkan.
        unsafe {
            let menu: Hmenu = CreatePopupMenu();
            if menu.is_null() {
                return;
            }
            let lang = if shared.lang.load(Ordering::SeqCst) == 1 {
                sitasirs_core_model::UiLanguage::English
            } else {
                sitasirs_core_model::UiLanguage::Indonesian
            };
            let lbl_open = to_wide(crate::i18n::tr(lang, "Buka SitasiRS"));
            let lbl_quit = to_wide(crate::i18n::tr(lang, "Keluar"));
            let _ = AppendMenuW(menu, MF_STRING, MENU_OPEN_ID as usize, lbl_open.as_ptr());
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
            let _ = AppendMenuW(menu, MF_STRING, MENU_QUIT_ID as usize, lbl_quit.as_ptr());

            let _ = SetForegroundWindow(hwnd);
            let mut pt = PointFfi { x: 0, y: 0 };
            let _ = GetCursorPos(&mut pt);
            let cmd = TrackPopupMenu(
                menu,
                TPM_RIGHTBUTTON | TPM_RETURNCMD,
                pt.x,
                pt.y,
                0,
                hwnd,
                std::ptr::null(),
            );
            let _ = DestroyMenu(menu);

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
    }

    unsafe extern "system" fn tray_wnd_proc(
        hwnd: Hwnd,
        msg: u32,
        wparam: usize,
        lparam: isize,
    ) -> isize {
        if let Some(shared) = SHARED.get() {
            match msg {
                WM_TRAY_CALLBACK => {
                    let ev = lparam as u32;
                    if ev == WM_LBUTTONUP || ev == WM_LBUTTONDBLCLK {
                        restore_window(shared, hwnd);
                        return 0;
                    }
                    if ev == WM_RBUTTONUP || ev == WM_CONTEXTMENU {
                        show_context_menu(hwnd, shared);
                        return 0;
                    }
                }
                WM_TRAY_SHUTDOWN | WM_CLOSE => {
                    remove_icon_for(shared, hwnd);
                    // SAFETY: `hwnd` adalah window pesan internal milik thread ini (bukan jendela aplikasi).
                    unsafe {
                        let _ = DestroyWindow(hwnd);
                    }
                    return 0;
                }
                WM_DESTROY => {
                    // SAFETY: menghentikan loop pesan thread tray setelah window dihancurkan.
                    unsafe { PostQuitMessage(0) };
                    return 0;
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
            let mut warmup = MsgFfi {
                hwnd: std::ptr::null_mut(),
                message: 0,
                wParam: 0,
                lParam: 0,
                time: 0,
                pt_x: 0,
                pt_y: 0,
                l_private: 0,
            };
            let _ = PeekMessageW(&mut warmup, std::ptr::null_mut(), 0, 0, PM_REMOVE);
        }

        // SAFETY: GetModuleHandleW(NULL) mengambil HINSTANCE modul executable saat ini.
        let hinst = unsafe { GetModuleHandleW(std::ptr::null()) };
        let cls_name = to_wide("SitasirsTrayMessageWindow");
        let wnd_name = to_wide("SitasiRS Tray");
        let wc = WndClassW {
            style: 0,
            lpfnWndProc: Some(tray_wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinst,
            hIcon: std::ptr::null_mut(),
            hCursor: std::ptr::null_mut(),
            hbrBackground: std::ptr::null_mut(),
            lpszMenuName: std::ptr::null(),
            lpszClassName: cls_name.as_ptr(),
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
                0,
                cls_name.as_ptr(),
                wnd_name.as_ptr(),
                WS_POPUP,
                0,
                0,
                0,
                0,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                hinst,
                std::ptr::null(),
            )
        };
        if hwnd.is_null() {
            let _ = init_tx.send(false);
            return;
        }

        shared.hwnd.store(hwnd as isize, Ordering::SeqCst);
        let _ = init_tx.send(true);

        loop {
            let mut msg = MsgFfi {
                hwnd: std::ptr::null_mut(),
                message: 0,
                wParam: 0,
                lParam: 0,
                time: 0,
                pt_x: 0,
                pt_y: 0,
                l_private: 0,
            };
            // SAFETY: menunggu pesan thread ini sampai WM_QUIT; `msg` pointer valid di stack.
            let ret = unsafe { GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) };
            if ret <= 0 {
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
