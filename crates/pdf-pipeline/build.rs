//! Menautkan pustaka CRT statis (`/MT`) yang dipakai `pdfium.lib` dari `kernoeb/pdfium-static` di Windows MSVC.
//!
//! Pustaka `pdfium` itu sendiri (`pdfium.lib` di direktori `PDFIUM_STATIC_LIB_PATH`) sudah di-link oleh
//! build script `pdfium-render` saat fitur `static` aktif. Build GN Chromium untuk desktop Windows dengan
//! `is_component_build = false` memakai `default_crt` -> `static_crt` (`/MT`, `libcmt` dan C++ STL `libcpmt`),
//! sehingga crate ini juga meneruskan `libcpmt.lib` dan mendukung di-build dengan `-Ctarget-feature=+crt-static`.
//!
//! Catatan link `pdfium-render` 0.9.7: manifest dependensi ini memiliki `crate-type = ["lib", "staticlib", "cdylib"]`,
//! sehingga Cargo juga menautkan `pdfium_render.dll` (cdylib) yang menarik objek dari `pdfium.lib` langsung
//! di target `pdfium-render` (bukan lewat crate ini). Karena itu simbol GDI/User32 PDFium (`user32`, `gdi32`,
//! `advapi32`) juga diteruskan pada `RUSTFLAGS` job Windows di `.github/workflows/ci.yml` dan
//! `.github/workflows/release-windows.yml` agar tersedia di semua target link MSVC termasuk cdylib tersebut.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=PDFIUM_STATIC_LIB_PATH");
    println!("cargo:rerun-if-env-changed=PDFIUM_STATIC_LIB_PATH_x86_64_pc_windows_msvc");

    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target_env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if target_os == "windows" && target_env == "msvc" {
        if let Ok(dir) = std::env::var("PDFIUM_STATIC_LIB_PATH") {
            if !dir.trim().is_empty() {
                println!("cargo:rustc-link-search=native={dir}");
            }
        }
        for lib_name in [
            "libcpmt.lib",
            "oldnames.lib",
            "legacy_stdio_definitions.lib",
            "legacy_stdio_wide_specifiers.lib",
        ] {
            println!("cargo:rustc-link-lib=static:+verbatim={lib_name}");
        }
        for sys_lib in ["user32", "gdi32", "advapi32"] {
            println!("cargo:rustc-link-lib={sys_lib}");
        }
    }
}
