// Setel subsystem Windows GUI pada rilis (tidak memunculkan terminal hitam saat klik ganda),
// namun CLI `--version`/`--self-check` tetap mengattach konsol induk dan keluar dengan kode pasti.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

#[cfg(windows)]
fn attach_parent_console_if_windows() {
    use windows::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};
    // SAFETY: memanggil fungsi Win32 sederhana `AttachConsole` untuk melampirkan stdout/stderr proses ke terminal induk.
    unsafe {
        let _ = AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

#[cfg(not(windows))]
fn attach_parent_console_if_windows() {}

fn print_help() {
    println!("SitasiRS {}", env!("CARGO_PKG_VERSION"));
    println!("Pengelola referensi & sitasi Microsoft Word (Rust murni).");
    println!();
    println!("Pemakaian:");
    println!("  SitasiRS.exe [--data-dir <folder>]");
    println!("  SitasiRS.exe --version");
    println!("  SitasiRS.exe --self-check [--data-dir <folder>]");
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut cli_data_dir: Option<PathBuf> = None;
    let mut want_version = false;
    let mut want_self_check = false;
    let mut want_help = false;

    let mut i = 0_usize;
    while i < args.len() {
        match args[i].as_str() {
            "--version" | "-V" => want_version = true,
            "--self-check" => want_self_check = true,
            "--help" | "-h" => want_help = true,
            "--data-dir" => {
                if let Some(val) = args.get(i + 1) {
                    cli_data_dir = Some(PathBuf::from(val));
                    i += 1;
                } else {
                    eprintln!("Opsi --data-dir memerlukan argumen folder.");
                    return ExitCode::from(2);
                }
            }
            other => {
                eprintln!("Argumen tidak dikenal: {other}. Gunakan --help untuk bantuan.");
                return ExitCode::from(2);
            }
        }
        i += 1;
    }

    if want_version || want_self_check || want_help {
        attach_parent_console_if_windows();
    }

    if want_version {
        println!("SitasiRS {}", env!("CARGO_PKG_VERSION"));
        let _ = std::io::stdout().flush();
        std::process::exit(0);
    }

    if want_help {
        print_help();
        let _ = std::io::stdout().flush();
        std::process::exit(0);
    }

    let exe_path = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("SitasiRS.exe"));
    let local_appdata = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    let decision = sitasirs_core_model::resolve_data_root(
        cli_data_dir.as_deref(),
        &exe_path,
        local_appdata.as_deref(),
    );

    if want_self_check {
        let out = sitasirs_desktop_ui::run_self_check(&decision.root, true);
        for line in &out.lines {
            println!("{line}");
        }
        println!("Report: {}", out.report_path.display());
        let _ = std::io::stdout().flush();
        if out.success {
            std::process::exit(0);
        } else {
            std::process::exit(1);
        }
    }

    let focus_flag = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let ui_ctx_slot: std::sync::Arc<std::sync::Mutex<Option<egui::Context>>> =
        std::sync::Arc::new(std::sync::Mutex::new(None));
    let cb_flag = std::sync::Arc::clone(&focus_flag);
    let cb_ctx_slot = std::sync::Arc::clone(&ui_ctx_slot);
    let _instance_guard = match sitasirs_core_model::SingleInstanceGuard::acquire_or_signal(
        &decision.root,
        Box::new(move |_command| {
            cb_flag.store(true, std::sync::atomic::Ordering::Release);
            if let Ok(guard) = cb_ctx_slot.lock() {
                if let Some(ctx) = guard.as_ref() {
                    ctx.request_repaint();
                }
            }
        }),
    ) {
        sitasirs_core_model::InstanceDecision::Primary(guard) => guard,
        sitasirs_core_model::InstanceDecision::SentToExistingInstance => {
            println!(
                "Instance SitasiRS lain sudah berjalan untuk folder data ini; proses kedua keluar tanpa mengunci basis data."
            );
            return ExitCode::SUCCESS;
        }
    };

    match sitasirs_desktop_ui::run_gui_app_with_signal(
        decision.root.clone(),
        decision.is_portable,
        focus_flag,
        ui_ctx_slot,
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            sitasirs_core_model::append_log(&decision.root, "ERROR", "main", &e);
            eprintln!("SitasiRS gagal membuka jendela desktop: {e}");
            let _ = std::io::stderr().flush();
            ExitCode::FAILURE
        }
    }
}
