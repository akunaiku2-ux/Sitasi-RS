//! Perlindungan rahasia **at-rest** untuk API key opsional (`AUDIT_REPORT.md` `A-P1-04`).
//!
//! Di Windows nilai rahasia disimpan terenkripsi dengan **DPAPI** (`CryptProtectData`): kunci
//! enkripsinya milik akun Windows yang sedang aktif, sehingga `config.toml` hasil salin tidak dapat
//! dibuka di akun atau mesin lain. Berkas tetap ditulis `0600` (lihat `atomic_write_text`), jadi ada
//! dua lapis: izin berkas dan enkripsi.
//!
//! DPAPI dipanggil lewat deklarasi FFI langsung ke `crypt32.dll` — **tanpa dependensi Cargo baru**
//! (paket `windows` di workspace tidak memuat fitur `Win32_Security_Cryptography`). Di luar Windows
//! tidak ada API setara yang dapat dipakai tanpa dependensi tambahan; karena itu nilai ditulis apa
//! adanya dan hanya dilindungi izin berkas `0600`. Perilaku ini dilaporkan jujur lewat
//! [`proteksi_tersedia`] dan dicatat di `docs/STATE.md`, bukan diklaim setara.
//!
//! Format nilai tersimpan: `dpapi:<hex>` (hex agar tidak perlu dependensi base64).
//! Blob yang tidak dapat dibuka (mis. `config.toml` disalin ke akun Windows lain, atau dipulihkan
//! dari cadangan mesin berbeda) dibaca sebagai string kosong agar aplikasi tetap berjalan dan
//! meminta kunci baru — bukan gagal start.

use serde::{Deserialize, Deserializer, Serializer};

/// Awalan penanda nilai yang tersimpan terenkripsi DPAPI.
pub const PREFIX: &str = "dpapi:";

/// Apakah enkripsi at-rest benar-benar tersedia di platform ini.
pub fn proteksi_tersedia() -> bool {
    cfg!(target_os = "windows")
}

/// Mengubah nilai rahasia menjadi bentuk yang aman diserialisasi.
///
/// Nilai kosong dibiarkan kosong (tidak ada yang perlu dilindungi). Bila DPAPI tidak tersedia atau
/// gagal dipanggil, nilai asli dikembalikan apa adanya — pemanggil tidak boleh menganggap hasil ini
/// selalu terenkripsi; gunakan [`proteksi_tersedia`] untuk memeriksa dukungan platform.
pub fn simpan_secret(plain: &str) -> String {
    if plain.is_empty() {
        return String::new();
    }
    match lindungi(plain) {
        Some(blob) => format!("{PREFIX}{}", hex_encode(&blob)),
        None => plain.to_string(),
    }
}

/// Membaca nilai rahasia hasil [`simpan_secret`], termasuk bentuk lama tanpa awalan (plaintext).
pub fn baca_secret(raw: &str) -> String {
    match raw.strip_prefix(PREFIX) {
        None => raw.to_string(),
        Some(hex) => hex_decode(hex)
            .and_then(|blob| buka(&blob))
            .unwrap_or_default(),
    }
}

/// Enkripsi memakai DPAPI. `None` bila platform tidak mendukung atau pemanggilan gagal.
pub fn lindungi(plain: &str) -> Option<Vec<u8>> {
    #[cfg(target_os = "windows")]
    {
        dpapi::protect(plain.as_bytes())
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = plain;
        None
    }
}

/// Dekripsi blob DPAPI. `None` bila platform tidak mendukung atau blob bukan milik akun ini.
pub fn buka(blob: &[u8]) -> Option<String> {
    #[cfg(target_os = "windows")]
    {
        dpapi::unprotect(blob).and_then(|raw| String::from_utf8(raw).ok())
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = blob;
        None
    }
}

/// Apakah teks `config.toml` masih memuat API key sebagai teks biasa.
///
/// Dipakai `load_config` untuk memigrasikan berkas lama ke bentuk terenkripsi satu kali, tanpa
/// menulis ulang berkas pada setiap peluncuran.
pub fn ada_kunci_plaintext(teks: &str) -> bool {
    teks.lines().any(|line| {
        let trimmed = line.trim_start();
        let kunci = ["openalex_api_key", "semantic_scholar_api_key"];
        kunci.iter().any(|name| {
            trimmed.starts_with(name) && !trimmed.contains(PREFIX) && !trimmed.contains("\"\"")
        })
    })
}

/// Serializer serde untuk field rahasia (`#[serde(serialize_with = "...")]`).
pub fn serialize_field<S: Serializer>(value: &str, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(&simpan_secret(value))
}

/// Deserializer serde untuk field rahasia (`#[serde(deserialize_with = "...")]`).
pub fn deserialize_field<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    let raw = String::deserialize(deserializer)?;
    Ok(baca_secret(&raw))
}

fn hex_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(nibble((byte >> 4) & 0x0F));
        out.push(nibble(byte & 0x0F));
    }
    out
}

fn nibble(value: u8) -> char {
    match value {
        0..=9 => char::from(b'0' + value),
        _ => char::from(b'a' + (value - 10)),
    }
}

fn hex_decode(text: &str) -> Option<Vec<u8>> {
    if text.len() % 2 != 0 {
        return None;
    }
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len() / 2);
    for pair in bytes.chunks(2) {
        let hi = digit(pair[0])?;
        let lo = digit(pair[1])?;
        out.push((hi << 4) | lo);
    }
    Some(out)
}

fn digit(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

#[cfg(target_os = "windows")]
mod dpapi {
    //! Deklarasi FFI minimal DPAPI (`crypt32.dll`) + `LocalFree` (`kernel32.dll`).

    use std::ffi::c_void;
    use std::ptr;

    /// `DATA_BLOB` (`windef.h`).
    #[repr(C)]
    struct DataBlob {
        cb_data: u32,
        pb_data: *mut u8,
    }

    /// `CRYPTPROTECT_UI_FORBIDDEN` — jangan pernah menampilkan dialog UI dari thread mana pun.
    const CRYPTPROTECT_UI_FORBIDDEN: u32 = 0x0000_0001;

    #[link(name = "crypt32")]
    unsafe extern "system" {
        fn CryptProtectData(
            p_data_in: *const DataBlob,
            sz_data_descr: *const u16,
            p_optional_entropy: *const DataBlob,
            pv_reserved: *const c_void,
            p_prompt_struct: *const c_void,
            dw_flags: u32,
            p_data_out: *mut DataBlob,
        ) -> i32;

        fn CryptUnprotectData(
            p_data_in: *const DataBlob,
            ppsz_data_descr: *mut *mut u16,
            p_optional_entropy: *const DataBlob,
            pv_reserved: *const c_void,
            p_prompt_struct: *const c_void,
            dw_flags: u32,
            p_data_out: *mut DataBlob,
        ) -> i32;
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn LocalFree(h_mem: *mut c_void) -> *mut c_void;
    }

    /// Menyalin `DATA_BLOB` keluaran ke `Vec<u8>` lalu membebaskan memorinya dengan `LocalFree`.
    fn take_output(mut blob: DataBlob) -> Option<Vec<u8>> {
        if blob.pb_data.is_null() || blob.cb_data == 0 {
            return None;
        }
        let out = unsafe { std::slice::from_raw_parts(blob.pb_data, blob.cb_data as usize) }
            .to_vec();
        unsafe {
            LocalFree(blob.pb_data as *mut c_void);
        }
        blob.pb_data = ptr::null_mut();
        blob.cb_data = 0;
        Some(out)
    }

    pub(super) fn protect(plain: &[u8]) -> Option<Vec<u8>> {
        let mut input = plain.to_vec();
        let blobin = DataBlob {
            cb_data: u32::try_from(input.len()).ok()?,
            pb_data: input.as_mut_ptr(),
        };
        let mut blobout = DataBlob {
            cb_data: 0,
            pb_data: ptr::null_mut(),
        };
        let ok = unsafe {
            CryptProtectData(
                &blobin,
                ptr::null(),
                ptr::null(),
                ptr::null(),
                ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut blobout,
            )
        };
        if ok == 0 {
            return None;
        }
        take_output(blobout)
    }

    pub(super) fn unprotect(blob: &[u8]) -> Option<Vec<u8>> {
        let mut input = blob.to_vec();
        let blobin = DataBlob {
            cb_data: u32::try_from(input.len()).ok()?,
            pb_data: input.as_mut_ptr(),
        };
        let mut blobout = DataBlob {
            cb_data: 0,
            pb_data: ptr::null_mut(),
        };
        let ok = unsafe {
            CryptUnprotectData(
                &blobin,
                ptr::null_mut(),
                ptr::null(),
                ptr::null(),
                ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut blobout,
            )
        };
        if ok == 0 {
            return None;
        }
        take_output(blobout)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_encoding_bolak_balik_utuh() {
        let data = b"\x00\x01\xfe\xffDPAPI";
        assert_eq!(hex_decode(&hex_encode(data)).as_deref(), Some(&data[..]));
        assert_eq!(hex_encode(b"\x0f\xa0"), "0fa0");
        assert!(hex_decode("abc").is_none(), "panjang ganjil ditolak");
        assert!(hex_decode("zz").is_none(), "bukan hex ditolak");
    }

    #[test]
    fn nilai_kosong_tidak_pernah_diberi_awalan() {
        assert_eq!(simpan_secret(""), "");
        assert_eq!(baca_secret(""), "");
    }

    #[test]
    fn bentuk_lama_tanpa_awalan_tetap_terbaca() {
        // `config.toml` versi lama menyimpan kunci apa adanya; membaca harus tetap berhasil.
        assert_eq!(baca_secret("kunci-lama-biasa"), "kunci-lama-biasa");
    }

    #[test]
    fn blob_rusak_tidak_membuat_panic() {
        assert_eq!(baca_secret("dpapi:"), "");
        assert_eq!(baca_secret("dpapi:bukanhex"), "");
        assert_eq!(baca_secret("dpapi:00010203"), "");
    }

    #[test]
    fn deteksi_kunci_plaintext_menghormati_bentuk_terenkripsi() {
        assert!(ada_kunci_plaintext("openalex_api_key = \"rahasia\"\n"));
        assert!(ada_kunci_plaintext(
            "theme = \"dark\"\nsemantic_scholar_api_key = \"rahasia\"\n"
        ));
        assert!(!ada_kunci_plaintext("openalex_api_key = \"\"\n"));
        assert!(!ada_kunci_plaintext("openalex_api_key = \"dpapi:00ff\"\n"));
        assert!(!ada_kunci_plaintext("theme = \"dark\"\n"));
    }

    #[test]
    fn dpapi_bolak_balik_bila_platform_mendukung() {
        if !proteksi_tersedia() {
            // Non-Windows: tidak ada DPAPI tanpa dependensi tambahan — perilaku ini terdokumentasi.
            assert!(lindungi("rahasia").is_none());
            assert_eq!(simpan_secret("rahasia"), "rahasia");
            return;
        }
        let blob = lindungi("rahasia-uji-dpapi").expect("DPAPI harus tersedia di Windows");
        assert_ne!(blob, b"rahasia-uji-dpapi".to_vec(), "blob harus terenkripsi");
        assert_eq!(buka(&blob).as_deref(), Some("rahasia-uji-dpapi"));
        let tersimpan = simpan_secret("rahasia-uji-dpapi");
        assert!(tersimpan.starts_with(PREFIX));
        assert!(!tersimpan.contains("rahasia-uji-dpapi"));
        assert_eq!(baca_secret(&tersimpan), "rahasia-uji-dpapi");
    }
}
