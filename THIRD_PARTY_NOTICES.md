# THIRD-PARTY NOTICES — Data Aset dan Pustaka Pihak Ketiga

Dokumen ini mencatat komponen pihak ketiga (aset data non-kode yang dibundel ke dalam aplikasi serta pustaka pihak ketiga utama). Kode aplikasi SitasiRS sendiri dilisensikan sebagai **`MIT OR Apache-2.0`** (`LICENSE-MIT` dan `LICENSE-APACHE`).

## 1. Font JetBrains Mono — Lisensi SIL Open Font License 1.1

- **Berkas fisik yang dibundel di repositori dan biner:**
  - `assets/fonts/JetBrainsMono-Regular.ttf` (270.224 byte)
  - `assets/fonts/LICENSE-OFL.txt` (4.399 byte — teks lisensi OFL 1.1 utuh dari sumbernya)
- **Sumber:** Repositori resmi JetBrains, `https://github.com/JetBrains/JetBrainsMono` (branch `master`, folder `fonts/ttf/JetBrainsMono-Regular.ttf` dan `OFL.txt`, diambil pada 2026-12-20).
- **Lisensi:** SIL Open Font License, Version 1.1 (`OFL-1.1`), seperti tercantum di repositori sumber dan di berkas `assets/fonts/LICENSE-OFL.txt`. OFL 1.1 secara eksplisit mengizinkan penyematan (*embedding*) font ke dalam dokumen dan aplikasi perangkat lunak tanpa mewajibkan perangkat lunak tersebut berlisensi OFL; kewajibannya adalah menyertakan lisensi font saat mendistribusikan berkas font itu sendiri dan tidak menjual font secara terpisah sebagai produk font mandiri. Teks lisensinya disertakan penuh di `assets/fonts/LICENSE-OFL.txt` dan dicantumkan pula dalam berkas distribusi paket rilis maupun dokumentasi ini (`README.md`/`THIRD_PARTY_NOTICES.md` dan isi `README_PORTABLE.txt`).
- **Penggunaan di aplikasi:** Font dimuat ke `egui` lewat `FontData` (`include_bytes!("../../../assets/fonts/JetBrainsMono-Regular.ttf")` atau path relatif sesuai lokasi modul) sebagai keluarga font monospace khusus (`FontFamily::Monospace` tambahan — teks monospace/angka tabular, pratinjau BibTeX/RIS, nomor DOI, SHA-256) sehingga tampilan konsisten di semua PC Windows tanpa perlu instalasi font.

## 2. Berkas XML Gaya dan Locale CSL — CC BY-SA 3.0

- **Berkas fisik XML yang dibundel di repositori dan di-embed ke biner (`assets/csl/` dan `assets/locales/`):**
  - `assets/csl/apa.csl` — *APA Style 7th edition* (id `http://www.zotero.org/styles/apa`, 85.817 byte)
  - `assets/csl/apa-6th-edition.csl` — *APA Style 6th edition* (58.681 byte — disertakan sebagai variasi bonus)
  - `assets/csl/ieee.csl` — *IEEE Reference Guide version 11.29.2023* (17.720 byte)
  - `assets/csl/nlm-citation-sequence-brackets.csl` — *NLM/Vancouver: Citing Medicine 2nd edition (citation-sequence, brackets)* (18.286 byte — sitasi `[1]` dan daftar pustaka `[1]`, dipakai untuk pilihan gaya `Vancouver`)
  - `assets/csl/nlm-citation-sequence.csl` — *NLM/Vancouver: Citing Medicine 2nd edition (citation-sequence)* (18.126 byte — varian NLM/Vancouver default tanpa kurung pada label daftar, juga dapat dipilih)
  - `assets/csl/harvard-cite-them-right.csl` — *Cite Them Right 12th edition (author-date/Harvard)* (10.747 byte — gaya *Harvard*)
  - `assets/csl/chicago-author-date.csl` — *Chicago Manual of Style 18th edition (author-date)* (167.761 byte — gaya *Chicago Author-Date*)
  - `assets/csl/chicago-notes.csl` — *Chicago Manual of Style 18th edition (notes without bibliography)* (197.494 byte — gaya *Chicago Notes*)
  - `assets/csl/modern-language-association.csl` — *MLA Handbook 9th edition (in-text citations)* (44.381 byte — gaya *MLA 9*)
  - `assets/locales/locales-id-ID.xml` — Locale Bahasa Indonesia (25.245 byte)
  - `assets/locales/locales-en-US.xml` — Locale Bahasa Inggris Amerika Serikat (32.649 byte)
- **Sumber:**
  - Gaya `.csl`: `https://github.com/citation-style-language/styles` (branch `master`, snapshot diambil 2026-12-20).
  - Locale `.xml`: `https://github.com/citation-style-language/locales` (branch `master`, diambil 2026-12-20).
- **Lisensi:**
  - Seluruh 2.868 berkas gaya independen di root repositori `citation-style-language/styles` (termasuk kesembilan berkas `.csl` di atas) mencantumkan tag lisensi `<rights license="http://creativecommons.org/licenses/by-sa/3.0/">` — yaitu **Creative Commons Attribution-ShareAlike 3.0 Unported (CC BY-SA 3.0)**.
  - Berkas locale `locales-en-US.xml` dan `locales-id-ID.xml` juga mencantumkan tag `<rights license="http://creativecommons.org/licenses/by-sa/3.0/">` di dalam `<info>` — **CC BY-SA 3.0** (termasuk nama para penerjemah locale `id-ID` yang tertera di tag `<translator>` — semuanya dipertahankan utuh tanpa dihapus!).
- **Pemisahan data XML dan kode aplikasi:** Berkas `.csl` dan `locales-*.xml` adalah **berkas data standar aturan format sitasi XML** (karya dokumenter/definisi gaya, bukan source code program Rust). Kami mendistribusikan berkas-berkas tersebut **apa adanya tanpa modifikasi**, tetap membawa elemen `<rights license="...">` dan metadata pembuat aslinya di dalam isi XML, dan mencantumkan atribusi ini di `THIRD_PARTY_NOTICES.md`. Lisensi CC BY-SA 3.0 berlaku terhadap berkas data `.csl`/locale tersebut dan setiap karya adaptasi XML darinya; kode aplikasi Rust yang memuat berkas data tersebut tetap dilisensikan `MIT OR Apache-2.0` sesuai lisensi proyek. Pengguna dapat memuat berkas `.csl` miliknya sendiri tanpa batasan.

## 3. Indeks Katalog Gaya CSL (`assets/csl-catalog.json`)

- **Ukuran dan komposisi yang sebenarnya (dibangkitkan langsung dari tarball resmi `citation-style-language/styles` `master` tanggal 2026-12-20):**
  - **`total_count = 10.876`** entri gaya `.csl` unik di katalog luring:
    - **`independent_count = 2.868`** berkas `.csl` independen di root repositori (`<stem>.csl`).
    - **`dependent_count = 8.008`** berkas `.csl` dependen jurnal/masyarakat ilmiah di subfolder `dependent/` (`dependent/<stem>.csl`) — keseluruhan **8.008 entri ini memiliki field `parent`** yang diambil secara nyata dari tag `<link rel="independent-parent" href="...">` di dalam masing-masing XML gaya tersebut!
  - Setiap entri di JSON (`entries`) memiliki struktur lengkap: `{"id", "title", "path", "parent", "format"}` — judul diambil dari elemen `<title>` resmi berkas `.csl` terkait, `path` adalah lokasi persis di repositori (`apa.csl` atau `dependent/<nama>.csl`), dan `format` berasal dari atribut `citation-format` elemen `<category>` bila ada.
  - Daftar `bundled_styles` berisi sembilan `id` gaya XML yang sudah dibundel di dalam biner untuk penggunaan langsung tanpa internet.

## 4. PDFium (`pdfium.dll`) dan SQLite (`libsqlite3`)

- **PDFium (`pdfium.dll`):**
  - SitasiRS tidak menyimpan `pdfium.dll` di pohon Git. Saat build dan rilis di GitHub Actions, CI mengunduh berkas arsip resmi dari `https://github.com/bblanchon/pdfium-binaries` (tag terpin `chromium/8206`), memverifikasi hash SHA-256 arsip (`pdfium-win-x64.tgz`: `6b24b1d1247e2471ef90042546ec8500bffc3d6948b03c367bc148e87dd45489`; untuk test non-Windows di Ubuntu CI: `pdfium-linux-x64.tgz` dengan SHA-256 `d9a0530e58ba813240eb699ad47c1c699e4dd6f967941b4a76ca1e9e61f38d89`), dan menempatkan `pdfium.dll` di sebelah `SitasiRS.exe` di dalam zip portabel.
  - PDFium berasal dari proyek PDFium (`https://pdfium.googlesource.com/pdfium/`), dilisensikan utama **BSD-3-Clause** (dengan beberapa komponen pihak ketiga internalnya memiliki lisensi open-source masing-masing seperti Apache-2.0/MIT). Paket `pdfium-render` yang menghubungkan Rust ke PDFium ini dilisensikan **MIT OR Apache-2.0**.

## 5. SQLite dan Crate Rust Lainnya

- **SQLite (`rusqlite` `bundled`):** kode amalgamasi SQLite dikompilasi dari crate `libsqlite3-sys` (lisensi crate MIT). Kode SQLite itu sendiri berada di **domain publik** (`https://www.sqlite.org/copyright.html`).
- Seluruh dependensi Rust lainnya merupakan crate open-source permisif di crates.io (MIT, MIT OR Apache-2.0, Apache-2.0, BSD-3-Clause, ISC, Zlib, Unicode-3.0, dll.), diverifikasi oleh `cargo-deny` pada setiap eksekusi workflow CI (`deny.toml` mengatur `copyleft = "deny"` dan daftar lisensi yang diizinkan).
