# GLOSARIUM & ATURAN DESAIN

Dokumen ini menutup tiga temuan audit sekaligus dan menjadi rujukan tunggal saat menulis teks
atau mewarnai kontrol baru.

- `U-P3-04` — sinonim istilah untuk konsep yang sama.
- `U-P3-03` — aturan tertulis pemakaian `contrast_text_on()`.
- `U-P3-12` — batasan *title bar* kustom terhadap Windows 11 Snap Layouts.

## 1. Glosarium istilah (satu konsep = satu istilah)

| Konsep | Istilah baku (UI) | Padanan EN | Jangan dipakai | Catatan |
|---|---|---|---|---|
| Seluruh isi perpustakaan | **Pustaka Referensi** (merek/navigasi) / **Semua Referensi** (baris nav) | Reference Library / All References | "Perpustakaan", "Library" bercampur | Dua istilah ini memang beda peran: merek vs ruang daftar. |
| Wadah pengelompokan | **Koleksi** | Collections | "Folder", "Map" | Sub-wadah = **subfolder**. |
| Tempat pembuangan sementara | **Sampah** | Trash | "Tong sampah", "Recycle Bin" | Aksi: **Pindah ke Sampah**, **Pulihkan**, **Kosongkan Sampah**. |
| Penghapusan final | **Hapus permanen** | Delete permanently | "Hapus selamanya" | Hanya dari dalam Sampah. |
| Satu entri pustaka | **Referensi** | Reference | "Item" (kecuali konteks UI daftar) | "Item" dipakai hanya saat merujuk baris daftar. |
| Status verifikasi | **Terverifikasi** / **Perlu Cek** / **Belum Jelas** | Verified / Needs review / Unresolved | "Perlu Tinjau", "NeedsReview" | Istilah internal (`needs_review`) tidak boleh tampil di UI. |
| Kunci sitasi | **Citekey** | Citekey | "kunci kutipan" | Nama teknis dipertahankan (juga di BibTeX). |
| Gaya sitasi | **Gaya** / **Gaya Sitasi** | Style / Citation style | "Format sitasi" | "Format" hanya untuk format berkas (BibTeX/RIS). |
| Berkas lampiran | **PDF** (lampiran) | PDF attachment | "file pdf", "dokumen" | "Dokumen" hanya untuk `.docx` Word. |

Aturan tambahan:

1. **Label tombol** memakai kalimat perintah tanpa titik akhir (`Simpan`, `Batalkan`, `Buang draf`).
2. **Pesan status** selalu diakhiri titik dan menyebut objeknya (`3 referensi dipindah ke Sampah.`).
3. **Galat** menyebut apa yang gagal + langkah berikutnya bila ada (`Sisip ke Word gagal: … — pastikan Microsoft Word sedang terbuka`).
4. Pesan yang menyisipkan nilai **wajib** lewat modul `crates/desktop-ui/src/msgs.rs` agar punya pasangan `id`/`en`.

## 2. Aturan kontras: `contrast_text_on()` wajib

> **Setiap teks yang digambar di atas `pal.accent`, `pal.verified`, `pal.needs_review`, atau
> `pal.unresolved` WAJIB memakai `widgets::contrast_text_on(warna_latar)` sebagai warna teks.**

Alasannya terukur: `text_main` di atas `accent` hanya 2,33:1 (Light) / 1,92:1 (Dark) / 2,01:1
(Sepia) — gagal total WCAG 1.4.3, sedangkan `contrast_text_on()` menghasilkan 7,01 / 7,26 / 7,55:1.

Penjaga otomatis:

- `widgets::audit_contrast_tests` — matriks token × latar untuk 3 tema (teks ≥ 4,5:1, batas ≥ 3:1).
- `widgets::warna_teks_di_atas_aksen` — uji yang memastikan pemilihan warna teks di atas warna
  aksen/status selalu lewat `contrast_text_on()`; menambah pasangan baru tanpa aturan ini akan
  memerahkan CI.

Bila membutuhkan teks di atas warna status dengan latar tipis (*tint*), gunakan versi gelap dari
token status di atas `bg_main`/`bg_sidebar`, bukan `text_main` di atas warna pekat.

## 3. Batasan yang diketahui: Windows 11 Snap Layouts

*Title bar* kustom (`lib.rs` → `with_decorations(false)`, digambar `views_menu.rs::ui_title_bar`)
**tidak** mengimplementasikan `WM_NCHITTEST` → `HTMAXBUTTON`, sehingga hover pada tombol maximize
tidak memunculkan panel Snap Layouts Windows 11 (tata letak 2/3/4 jendela).

Keputusan: ini **batasan yang didokumentasikan**, bukan cacat tersembunyi.

- Pengguna tetap dapat menyusun jendela lewat `Win + ←/→/↑` dan `Win + Z` (menu Snap dapat dibuka
  dari taskbar).
- Implementasi penuh menuntut *subclass* WndProc pada HWND milik `eframe` (menambah FFI baru dan
  risiko regresi pada penanganan pesan jendela), sehingga ditunda bersama `A-P5-04` (penulisan
  ulang tray FFI) dan harus disertai UAT Windows nyata.

## 4. Aturan tipografi label

- Label seksi memakai huruf besar + *tracking* melalui `widgets::label_seksi()` (satu titik
  pemetaan, siap diganti pemetaan berbasis-locale bila suatu saat mendukung bahasa ber-aturan
  i/İ seperti Turki).
- Glif tipografis (`→`, `←`, `↔`) boleh dipakai **di dalam kalimat**.
- Ikon status/aksi memakai ikon vektor grid-24 (`icons::paint_icon`), bukan glif seperti `✓`
  (audit `U-P3-02`).
