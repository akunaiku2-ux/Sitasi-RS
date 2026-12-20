//! Pembungkus dialog berkas native (`rfd` di Windows). Pada OS non-Windows fungsi ini mengembalikan `None`
//! karena dependensi `rfd` hanya diaktifkan untuk Windows di `Cargo.toml`; pengguna tetap dapat mengetik/menempel path
//! pada kolom teks yang selalu tersedia di samping tombol Browse.

#[cfg(windows)]
pub fn pick_file(
    title: &str,
    filter_label: &str,
    extensions: &[&str],
) -> Option<std::path::PathBuf> {
    rfd::FileDialog::new()
        .add_filter(filter_label, extensions)
        .set_title(title)
        .pick_file()
}

#[cfg(not(windows))]
pub fn pick_file(
    title: &str,
    filter_label: &str,
    extensions: &[&str],
) -> Option<std::path::PathBuf> {
    let _ = (title, filter_label, extensions);
    None
}

#[cfg(windows)]
pub fn save_file(title: &str, file_name: &str) -> Option<std::path::PathBuf> {
    rfd::FileDialog::new()
        .set_title(title)
        .set_file_name(file_name)
        .save_file()
}

#[cfg(not(windows))]
pub fn save_file(title: &str, file_name: &str) -> Option<std::path::PathBuf> {
    let _ = (title, file_name);
    None
}

#[cfg(windows)]
pub fn pick_files(title: &str, filter_label: &str, extensions: &[&str]) -> Vec<std::path::PathBuf> {
    rfd::FileDialog::new()
        .add_filter(filter_label, extensions)
        .set_title(title)
        .pick_files()
        .unwrap_or_default()
}

#[cfg(not(windows))]
pub fn pick_files(title: &str, filter_label: &str, extensions: &[&str]) -> Vec<std::path::PathBuf> {
    let _ = (title, filter_label, extensions);
    Vec::new()
}

#[cfg(windows)]
pub fn pick_save_file(
    title: &str,
    filter_label: &str,
    extension: &str,
) -> Option<std::path::PathBuf> {
    let default_name = format!("pustaka-sitasirs.{extension}");
    rfd::FileDialog::new()
        .add_filter(filter_label, &[extension])
        .set_title(title)
        .set_file_name(default_name)
        .save_file()
}

#[cfg(not(windows))]
pub fn pick_save_file(
    title: &str,
    filter_label: &str,
    extension: &str,
) -> Option<std::path::PathBuf> {
    let _ = (title, filter_label, extension);
    None
}

pub fn supports_native_dialog() -> bool {
    cfg!(windows)
}
