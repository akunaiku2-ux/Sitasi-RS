//! Penerapan opsi "mulai otomatis saat Windows menyala" (audit `A-P3-02`).
//!
//! Sebelumnya field konfigurasi `auto_start_with_windows` hanya tersimpan tanpa kode
//! pendaftaran apa pun, sehingga centang di Pengaturan tidak berefek. Modul ini menulis/menghapus
//! nilai `Run` di `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` lewat utilitas `reg`
//! bawaan Windows — tanpa menambah dependensi baru ke `Cargo.toml`.

/// Nama nilai registry milik aplikasi.
pub(crate) const NAMA_NILAI: &str = "SitasiRS";

/// Menerapkan preferensi autostart ke sistem operasi.
///
/// Mengembalikan `Err` berisi penjelasan bila gagal (mis. kebijakan grup melarang penulisan
/// registry). Di non-Windows fungsi ini melaporkan bahwa fitur tidak didukung, bukan gagal diam.
pub(crate) fn terapkan(aktif: bool) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        if aktif {
            let exe = std::env::current_exe().map_err(|e| format!("exe tidak diketahui: {e}"))?;
            let status = std::process::Command::new("reg")
                .args([
                    "add",
                    r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
                    "/v",
                    NAMA_NILAI,
                    "/t",
                    "REG_SZ",
                    "/d",
                ])
                .arg(format!("\"{}\"", exe.display()))
                .arg("/f")
                .status()
                .map_err(|e| format!("tidak dapat menjalankan reg: {e}"))?;
            if status.success() {
                Ok(())
            } else {
                Err(format!(
                    "reg add gagal (kode keluar {:?})",
                    status.code().unwrap_or(-1)
                ))
            }
        } else {
            let status = std::process::Command::new("reg")
                .args([
                    "delete",
                    r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
                    "/v",
                    NAMA_NILAI,
                    "/f",
                ])
                .status()
                .map_err(|e| format!("tidak dapat menjalankan reg: {e}"))?;
            if status.success() {
                Ok(())
            } else {
                Err(format!(
                    "reg delete gagal (kode keluar {:?})",
                    status.code().unwrap_or(-1)
                ))
            }
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = aktif;
        Err("Autostart hanya didukung di Windows.".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nama_nilai_registry_stabil() {
        // Nama ini dipakai untuk menghapus kembali entri; mengubahnya akan meninggalkan
        // entri yatim di registry pengguna.
        assert_eq!(NAMA_NILAI, "SitasiRS");
    }

    #[cfg(not(target_os = "windows"))]
    #[test]
    fn non_windows_melaporkan_tidak_didukung() {
        let err = terapkan(true).expect_err("non-Windows harus melapor");
        assert!(err.contains("Windows"), "pesan jelas: {err}");
    }
}
