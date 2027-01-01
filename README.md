# SitasiRS

**SitasiRS** adalah manajer referensi dan sitasi desktop untuk **Windows 10/11 (64-bit)** yang cepat, ringan, dan sepenuhnya berbasis penyimpanan lokal. Dibangun sebagai satu berkas eksekutabel **Rust** native dengan mesin **PDFium tertanam statis** serta basis data **SQLite** lokal, SitasiRS membantu peneliti, dosen, dan mahasiswa mengelola literatur ilmiah serta menulis sitasi langsung di **Microsoft Word Desktop**.

---

## Fitur Utama

- **Pustaka Lokal Cepat & Portabel** — Semua referensi, koleksi, tag, catatan, dan berkas PDF disimpan rapi di folder data lokal (`.\data\` di samping `SitasiRS.exe` pada mode portabel) dengan pencarian instan FTS5.
- **Integrasi Langsung Microsoft Word** — Sisipkan sitasi, perbarui gaya kutipan, buat dan segarkan daftar pustaka, serta ekspor salinan dokumen bersih langsung dari SitasiRS.
- **Pemilih Sitasi Cepat (*Quick Picker*)** — Panggil dari Microsoft Word dengan pintasan kontekstual (`Alt+M`, dapat diubah di Pengaturan) untuk mencari dan menyisipkan referensi tanpa mengganggu fokus menulis.
- **Pembaca & Ekstraksi PDF Otomatis** — Mesin PDFium sudah tertanam langsung di dalam `SitasiRS.exe` untuk menampilkan pratinjau halaman, mencari teks, dan mengekstrak DOI, judul, penulis, serta metadata XMP dari berkas PDF.
- **Pencarian & Verifikasi Metadata Online** — Lengkapi dan verifikasi referensi secara langsung dari **Crossref**, **OpenAlex**, **DataCite**, **PubMed**, **arXiv**, **Semantic Scholar**, **Google Books / Open Library**, dan halaman jurnal **OJS**.
- **Dukungan Multi-Format** — Impor dan ekspor pustaka ke **BibTeX (`.bib`)**, **RIS (`.ris`)**, **EndNote (`.enw`)**, **PubMed (`.nbib`)**, **JSON (`.json`)**, dan **YAML (`.yml`)**, termasuk fitur sinkronisasi otomatis untuk alur kerja LaTeX, Pandoc, dan Typst.
- **Audit & Kebersihan Pustaka** — Deteksi referensi duplikat (dengan penggabungan aman), pemeriksaan retraksi melalui **Retraction Watch**, deteksi referensi yang belum terpakai, serta impor *Traveling Library* dari dokumen `.docx`.
- **Antarmuka Native 3 Tema & Dwibahasa** — Pilihan tema **Terang**, **Gelap**, dan **Kertas Sepia** dengan kontras tinggi (WCAG AA), tata letak tanpa bingkai bawaan (*frameless custom title bar*), serta dukungan **Bahasa Indonesia** dan **English**.
- **Baki Sistem (*System Tray*)** — SitasiRS dapat tetap siap di latar belakang untuk pemanggilan pintasan Word yang instan, dengan *single-instance guard* agar tidak membuka duplikat proses.

---

## Cara Mendapatkan & Menjalankan

SitasiRS didistribusikan sebagai arsip portabel `.zip` 64-bit yang dapat langsung diekstrak dan dijalankan:

1. Unduh paket Windows x64 portabel dari halaman [**GitHub Releases**](https://github.com/akunaiku2-ux/Sitasi-RS/releases) (atau artefak **`SitasiRS-ci-windows-x64-portable`** dari run [**GitHub Actions**](https://github.com/akunaiku2-ux/Sitasi-RS/actions) terbaru).
2. Ekstrak seluruh isi arsip ke satu folder pilihan Anda (misalnya `D:\SitasiRS` atau penyimpanan USB).
3. Jalankan **`SitasiRS.exe`**.

### Verifikasi Integritas (Opsional)

Untuk mencocokkan nilai *hash* SHA-256 berkas unduhan di PowerShell:

```powershell
Get-FileHash .\SitasiRS-v0.13.0-windows-x64-portable.zip -Algorithm SHA256
```

Jika Windows SmartScreen menampilkan peringatan karena aplikasi belum menggunakan sertifikat *code-signing* komersial, pilih **More info → Run anyway** setelah memastikan asal unduhan dari repositori resmi ini.

---

## Panduan Singkat

1. **Tambah Referensi** — Gunakan kolom **Tambah Cepat** (tempel DOI, PMID, ISBN, arXiv ID, atau judul), tarik & lepas (*drag-and-drop*) berkas **PDF** langsung ke jendela aplikasi, atau impor berkas bibliografi dari menu **Berkas → Impor**.
2. **Atur & Verifikasi** — Kelompokkan referensi ke dalam **Koleksi**, **Smart Folder**, dan **Tag**. Klik kanan referensi untuk memverifikasi metadata online, membuka berkas PDF, menyalin sitasi, atau menggabungkan duplikat.
3. **Sisipkan ke Microsoft Word** — Buka dokumen Word Anda, letakkan kursor pada posisi kutipan, tekan **`Alt+M`** (atau pilih dari menu **Word**), cari referensi, lalu tekan **Enter**. Gunakan **Word → Segarkan Sitasi** kapan saja untuk memperbarui daftar pustaka dan gaya kutipan.
4. **Cadangkan Pustaka** — Gunakan **Berkas → Cadangkan Pustaka (JSON)** secara berkala atau aktifkan **Auto-sync BibTeX / YAML** di menu **Pengaturan**.

### Pintasan Keyboard Utama

| Pintasan | Fungsi |
| :--- | :--- |
| `Alt+M` | Buka pemilih sitasi cepat di Microsoft Word (dapat disesuaikan di Pengaturan) |
| `Ctrl+F` / `Ctrl+K` | Fokus ke kolom pencarian pustaka |
| `Ctrl+N` | Buka dialog Tambah Cepat (DOI / PMID / ISBN / Judul) |
| `Ctrl+Z` / `Ctrl+Y` | Urungkan (*Undo*) / Ulangi (*Redo*) perubahan metadata |
| `Ctrl+,` | Buka Pengaturan Aplikasi |
| `Delete` | Pindahkan referensi terpilih ke Sampah |

---

## Struktur Proyek

SitasiRS dibangun dengan arsitektur *workspace* Cargo modular:

| Crate | Tanggung Jawab |
| :--- | :--- |
| `core-model` | Model data referensi, konfigurasi, *single-instance guard*, dan resolusi folder portabel |
| `storage` | Basis data SQLite lokal, indeks pencarian FTS5, koleksi, catatan, dan riwayat *undo* |
| `id-norm` | Normalisasi DOI/ISBN/ISSN/PMID/arXiv dan pengolahan nama penulis |
| `formats` | Parser & serializer BibTeX, RIS, EndNote, PubMed, JSON, dan YAML |
| `net-lookup` | Klien API metadata resmi (Crossref, OpenAlex, DataCite, PubMed, arXiv, OJS) & unduh PDF *open-access* |
| `pdf-pipeline` | Ekstraksi teks, metadata XMP, anotasi DOI, skor kepercayaan, dan render halaman PDFium |
| `csl-engine` | Pemformatan gaya sitasi dan daftar pustaka lokal (APA, IEEE, Vancouver, Chicago, dll.) |
| `word-protocol` | Protokol sitasi & manajemen *Traveling Library* untuk dokumen Word |
| `word-bridge-win` | Jembatan COM STA native & pintasan kontekstual Windows untuk Microsoft Word |
| `auditor` | Pemeriksa dokumen `.docx`, deteksi duplikat, dan pemindai retraksi |
| `desktop-ui` | Aplikasi desktop `SitasiRS.exe` (`egui`/`eframe`), baki sistem, dan CLI `--self-check` |

---

## Rujukan cepat

- Daftar istilah UI, aturan kontras `contrast_text_on()`, dan batasan yang diketahui
  (mis. Windows 11 Snap Layouts): [`docs/GLOSARIUM.md`](docs/GLOSARIUM.md).
- Status remediasi audit per temuan beserta bukti run CI: [`AUDIT_CHECKLIST.md`](AUDIT_CHECKLIST.md).

## Pengujian & Verifikasi Build

Seluruh proses format, *linting*, pengujian otomatis, audit lisensi & kerentanan, serta pengemasan rilis portabel dijalankan otomatis di **GitHub Actions** (`ubuntu-latest` dan `windows-latest`):

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace` pada `windows-latest` (seluruh crate, termasuk `desktop-ui` headless & `word-bridge-win`) dan
  `cargo test --workspace --exclude sitasirs-word-bridge-win --exclude sitasirs-desktop-ui` pada `ubuntu-latest`
  (crate inti saja — dua crate Windows-only tidak diuji di Linux)
- `cargo deny check` & pemeriksaan repositori `verify_rust_only`
- Langkah wajib memakai `continue-on-error` **hanya** untuk mengumpulkan diagnostik; langkah
  `Enforce job gate` membandingkan `steps.<id>.outcome` sehingga kegagalan yang bertopeng tetap
  memerahkan job (tidak ada jalur lolos diam-diam)
- Smoke test `SitasiRS.exe --version` & `SitasiRS.exe --self-check` tanpa `.dll` eksternal
- Pengemasan arsip portabel 6 berkas: `SitasiRS.exe`, `PORTABLE_MODE.txt`, `README_PORTABLE.txt`, `THIRD_PARTY_NOTICES.md`, `LICENSE-MIT`, dan `LICENSE-APACHE`

---

## Membangun dari Kode Sumber

Untuk membangun pada Windows x64 dengan toolchain Rust terbaru (`edition 2024`):

```powershell
# 1. Unduh pustaka statis PDFium dan ekspor path direktori ke PDFIUM_STATIC_LIB_PATH
#    (lihat .github/workflows/release-windows.yml untuk versi & checksum terpin)
$env:PDFIUM_STATIC_LIB_PATH = "C:\path\ke\pdfium-lib"

# 2. Build rilis tunggal (PDFium tertaut statis ke SitasiRS.exe)
$env:RUSTFLAGS = "-C target-feature=+crt-static"
cargo build --release --package sitasirs-desktop-ui --bin SitasiRS

# 3. Verifikasi mandiri
.\target\release\SitasiRS.exe --version
.\target\release\SitasiRS.exe --self-check
```

---

## Lisensi & Atribusi

SitasiRS dilisensikan secara ganda di bawah **[MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE)**.

Pemberitahuan dan teks lisensi lengkap untuk komponen pihak ketiga (PDFium, gaya sitasi, font JetBrains Mono, SQLite, serta dependensi Cargo) tersedia di [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md).
