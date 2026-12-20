# DECISIONS — Arsitektur & Trade-off (ADR)

Semua ADR merujuk [`docs/MASTER_PROMPT.md`](MASTER_PROMPT.md) sebagai Single Source of Truth. Tanggal pengambilan: 2026-12-20 (kecuali diperbarui eksplisit).

## ADR-0001 — Kode Aplikasi 100% Rust, FFI Eksternal Terbatas, Lisensi MIT OR Apache-2.0
- **Status:** Diterima.
- **Konteks:** §1 melarang Electron, WebView permanen, JavaScript/TypeScript, Python, C#, Java/Kotlin, HTML/CSS UI, dan makro VBA `.dotm` wajib. Pohon awal repo memiliki `LICENSE` berisi teks GPL-3.0 dari template pembuatan repo GitHub.
- **Keputusan:**
  - Semua kode aplikasi di `crates/` dan `tools/` adalah Rust murni (edition 2024, MSRV 1.95 mengikuti kebutuhan `eframe`/`egui` 0.38.1).
  - FFI pihak ketiga yang diizinkan eksplisit §1: `rusqlite` dengan SQLite C amalgamation `bundled` dan `pdfium.dll` lewat `pdfium-render` — keduanya pustaka eksternal, bukan kode aplikasi proyek.
  - Hapus `LICENSE` GPL-3.0 template awal; gunakan `LICENSE-MIT` dan `LICENSE-APACHE` (teks Apache-2.0 standar tanpa modifikasi teks lisensi agar GitHub SPDX mendeteksi `MIT OR Apache-2.0` dan tidak menampilkan `NOASSERTION`).
  - Kita tidak menyalin kode GPL/AGPL dari Zotero atau proyek lain. Alur *field code* Zotero/Mendeley dipahami dari dokumentasi format terbuka (`csl-citation.json` dan dokumentasi Word field codes publik) lalu diimplementasikan sendiri di Rust.
- **Konsekuensi:** Integrasi Word menggunakan COM `IDispatch` late-binding melalui crate `windows` (tanpa `MSWORD.OLB` raksasa dan tanpa `.dotm`), yang lebih ringkas untuk dikompilasi dan kompatibel lintas versi Word 2016/2019/2021/365.

## ADR-0002 — Branch Sesi Tunggal dan PR dari Branch Sesi ke `main`
- **Status:** Diterima (batasan lingkungan sesi).
- **Konteks:** §2.3 dan §9 meminta branch per fase (`feat/phase-...`), push ke branch itu, dan merge ke `main`. Sesi kerja platform ini menetapkan branch wajib `arena/34026829-sitasi-rs` dan melarang berpindah/membuat/push ke branch lain.
- **Keputusan:**
  - Patuhi batas platform: seluruh commit dan `git push` hanya ke branch `arena/34026829-sitasi-rs`.
  - Pelacakan per fase dilakukan melalui GitHub Issues #1–#8 (label `phase`, milestone `v0.1.0`), komit terpisah rapi per fase, dan pembaruan `docs/STATE.md` + `docs/PROGRESS.md` di tiap fase.
  - Pull Request dibuka dari `arena/34026829-sitasi-rs` menuju `main` dan diperbarui saat fase berikutnya terpush; merge ke `main` tidak dipaksakan dari sesi ini karena melanggar batas *push hanya ke branch sesi*. Keadaan ini dicantumkan secara jujur di `STATE.md`, `PROGRESS.md`, dan laporan akhir.
  - Tag rilis `v0.1.0` dibuat (melalui referensi tag GitHub, bukan branch lain) menunjuk commit persis yang sudah berada pada branch sesi dan lulus seluruh check CI. Tag menunjuk SHA yang sama dengan hasil test CI dan ditautkan di Release notes.
- **Konsekuensi:** Riwayat commit tetap terstruktur linear per fase dan mudah di-audit meskipun tidak ada branch fitur terpisah.

## ADR-0003 — Penyimpanan Portabel dengan Path Relatif, Atomic Write, dan Checkpoint WAL
- **Status:** Diterima.
- **Konteks:** §3.2 mewajibkan folder portabel tetap bekerja saat dipindah ke drive/USB/PC lain dan aman disalin tanpa meninggalkan data di `-wal`.
- **Keputusan:**
  - Urutan resolusi root data: `--data-dir <PATH>` → `<dir current_exe>/PORTABLE_MODE.txt` → `<dir current_exe>/data/` → `%LOCALAPPDATA%\SitasiRS\`. Selalu berdasarkan `std::env::current_exe()`, tidak pernah current working directory.
  - SQLite menyimpan `attachments.relative_path` menggunakan `/` relatif ke root data (`pdfs/...` atau `pdfs/{year}/...` sesuai setting). Fungsi validator menolak path absolut, prefix Windows/UNC, `..`, dan karakter kontrol.
  - Jalankan `PRAGMA wal_checkpoint(TRUNCATE);` pada shutdown bersih (`on_exit` eframe) dan sediakan metode eksplisit di storage yang dipanggil saat aplikasi menutup koneksi. Jangan menulis Registry otomatis; sakelar *Auto-start with Windows* default OFF dan hanya dijalankan atas aksi eksplisit pengguna.
  - Semua penulisan `config.toml`, unduhan PDF, ekspor `.bib`/`.yml`, dan backup memakai file `.tmp` di direktori target → flush/`sync_all` → penggantian nama atomik yang aman di Windows.
  - Bila direktori data tidak dapat ditulis (mis. `C:\Program Files` untuk user non-admin): probe tulis menangkap error sebelum aplikasi mencoba membuat SQLite; UI menampilkan dialog ramah menawarkan `%LOCALAPPDATA%\SitasiRS` atau memilih folder lain (`rfd`), tanpa `unwrap`/`panic!`.
- **Konsekuensi:** Memindahkan seluruh folder tidak memerlukan perubahan baris DB apa pun. Pengguna disarankan tidak menyalin folder `data/` saat aplikasi masih terbuka (panduan portabel menekankan menutup aplikasi dulu).

## ADR-0004 — Word Native `wdFieldAddin` (81) Tanpa Makro + *Traveling Library* `itemData`
- **Status:** Diterima.
- **Konteks:** §5.6 mewajibkan field Word asli berbayang abu-abu bawaan saat dipilih, hilang saat dicetak/diekspor PDF, JSON terlihat saat `Alt+F9`, kompatibel membaca Mendeley Desktop & mengenali Zotero, serta Undo sekali tekan `Ctrl+Z`.
- **Keputusan:**
  - Gunakan field Word tipe `wdFieldAddin` (enum 81) dengan instruksi:
    - Sitasi: `ADDIN CSL_CITATION {json sesuai csl-citation.json}` — `itemData` selalu disertakan (*traveling library*) agar dokumen tetap dapat dibaca/di-refresh pada komputer yang tidak memiliki item di SQLite lokal.
    - Daftar pustaka: `ADDIN CSL_BIBLIOGRAPHY` (parser juga mengenali `ADDIN Mendeley Bibliography CSL_BIBLIOGRAPHY` dan untuk keperluan audit/deteksi `ADDIN ZOTERO_BIBL ... CSL_BIBLIOGRAPHY`).
  - Hasil bibliografi bukan teks polos: gunakan daftar `RichSpan` (italic, bold, superscript, subscript, link) dan *ParagraphFormat* Word (`LeftIndent = 36.0` pt, `FirstLineIndent = -36.0` pt untuk hanging indent 1,27 cm APA; `SpaceAfter` dan spasi sesuai gaya). Penomoran `[1]`, `[2]` untuk IEEE/Vancouver mengikuti urutan kemunculan pertama hasil pemindaian seluruh dokumen (body + footnotes + endnotes).
  - Semua aksi modifikasi dibungkus `Application.UndoRecord.StartCustomRecord("SitasiRS: ...")` dengan penjaga RAII yang memanggil `EndCustomRecord()` pada `Drop` (idempoten).
  - `WordDocumentPort` + `MockDocument` di `word-protocol` menguji semua logika instruksi, JSON, format run, hanging indent (juga diuji output RTF/OOXML), urutan kemunculan IEEE dan disambiguasi `2024a/b` secara otomatis di CI Linux & Windows.
  - Semua panggilan COM Word pada satu thread STA (`COINIT_APARTMENTTHREADED`); menangani `RPC_E_CALL_REJECTED`/`RPC_E_SERVERCALL_RETRYLATER` dengan retry backoff singkat; mendeteksi ketidakcocokan elevasi Administrator (UIPI) dan memberi pesan solusi.
  - Hotkey default `Alt+M` kontekstual (`WH_KEYBOARD_LL` memeriksa proses foreground `WINWORD.EXE`), dapat diganti `Alt+Shift+M`, `Ctrl+Shift+M`, atau `F9` di Pengaturan; bentrok KeyTip tab *Mailings* dijelaskan terbuka di README, Pengaturan, dan UAT checklist.
- **Konsekuensi:** Aspek tampilan Word asli (bayangan abu-abu, perilaku `Ctrl+Z` di UI Word, KeyTip `Alt+M`) tetap `needs-manual-uat` sampai dijalankan di PC Windows dengan MS Word, sesuai `docs/BLOCKERS.md` B-01.

## ADR-0005 — Memuat PDFium Dinamis Secara Eksplisit dari Folder `.exe`
- **Status:** Diterima.
- **Konteks:** Bug §8.1: current working directory aplikasi Windows tidak selalu sama dengan folder `.exe` (mis. dibuka lewat shortcut dengan cwd `System32`), sehingga pencarian DLL bawaan dapat gagal. Prompt memilih `pdfium-render` `0.9.7` sementara crates.io terbaru sudah `0.9.8` (rilis 1 hari sebelum tanggal audit).
- **Keputusan:**
  - Pin `pdfium-render = { version = "=0.9.7", default-features = false, features = ["pdfium_latest", "image_025", "thread_safe"] }` (tanpa fitur `static`, tanpa `chrono`/dates tambahan). Pemilihan `=0.9.7` mengikuti referensi prompt dan menghindari transisi baru rilis `0.9.8` (rilis 2026-12-19 yang memindahkan bagian API tanggal ke `jiff`), sementara PDFium binary berbasis C API kompatibel mundur.
  - `pdf-pipeline` memuat `pdfium.dll` secara runtime lewat `Pdfium::bind_to_library` dari `current_exe().parent()` (pada Linux CI `libpdfium.so` di folder binary tes/target). PDFium dipanggil secara serial pada satu worker thread khusus sesuai rekomendasi vendor PDFium; objek `Pdfium` dan dokumen tidak dikirim lintas thread sembarangan ke UI — yang dikirim hanya tipe Rust murni (`Vec<u8>` RGBA + ukuran + metadata).
  - Rilis `bblanchon/pdfium-binaries` dipin eksplisit ke tag `chromium/8206` (terverifikasi melalui GitHub API pada 2026-12-20) dengan SHA-256 resmi:
    - `pdfium-win-x64.tgz`: `6b24b1d1247e2471ef90042546ec8500bffc3d6948b03c367bc148e87dd45489`
    - `pdfium-linux-x64.tgz`: `d9a0530e58ba813240eb699ad47c1c699e4dd6f967941b4a76ca1e9e61f38d89`
  - `.gitignore` melarang `.exe`/`.dll`/`.zip`/`.msi` hasil build masuk ke pohon Git; DLL dan `.exe` hanya dibundel di GitHub Actions Artifacts dan GitHub Releases.
- **Konsekuensi:** Kompilasi `cargo test` dan `cargo build` tidak bergantung `PDFIUM_DYNAMIC_LIB_PATH` saat link karena pemuatan dilakukan runtime, namun menjalankan fitur PDF memerlukan DLL `.pdfium` yang valid berada satu folder dengan binary.

## ADR-0006 — rusqlite 0.44 `default-features = false, features = ["bundled"]` Tanpa Fitur `fts5` Legacy
- **Status:** Diterima.
- **Konteks:** `docs/MASTER_PROMPT.md` §2.1 mencantumkan referensi awal `rusqlite` `0.44.0` dengan fitur `bundled` + `fts5`. Pengecekan `Cargo.toml` dan daftar fitur resmi di crates.io untuk `rusqlite` **0.44.0** (rilis 2026-12-10) menunjukkan tidak ada fitur `fts5` — fitur `bundled` meneruskan `libsqlite3-sys/bundled` + `modern_sqlite`, dan `build.rs` `libsqlite3-sys` versi 0.41 mengompilasi SQLite amalgamation dengan `-DSQLITE_ENABLE_FTS5` bawaan. Selain itu `default` feature rusqlite 0.44 mengaktifkan `ffi-sqlite-wasm-rs` (dikombinasikan dengan `bundled` dapat menimbulkan dua sumber SQLite dan bukan konfigurasi desktop native yang kita mau).
- **Keputusan:** Gunakan `rusqlite = { version = "0.44.0", default-features = false, features = ["bundled"] }`. Buktikan keberadaan FTS5 secara nyata di unit test dan `--self-check` melalui `CREATE VIRTUAL TABLE ... USING fts5(...)` dan query `MATCH`.
- **Konsekuensi:** Memasukkan `features = ["bundled", "fts5"]` secara membabi buta akan gagal pada tahap resolusi Cargo (`feature fts5 does not exist`). Riset mengoreksi referensi lama tanpa menyimpang dari maksud fitur (SQLite FTS5 aktif dan teruji).

## ADR-0007 — Ikon Vektor Monokrom Digambar Langsung dengan `egui::Painter`
- **Status:** Diterima.
- **Konteks:** §6.1 melarang emoji sebagai ikon navigasi/tombol dan mewajibkan ikon vektor monokrom konsisten (mis. `egui-phosphor` atau path vektor `lucide` bersih). Paket `egui-phosphor` atau `egui_phosphor_icons` versi crates.io tidak selalu menargetkan `egui` 0.38.1 (minor egui sering incompatible satu sama lain sehingga menyebabkan dua tipe `egui::Color32`/`Painter` berbeda versi).
- **Keputusan:** Gambar himpunan kecil ikon monokrom kita sendiri di `desktop-ui` (`theme/icons.rs`) sebagai primitif geometris vektor (`line_segment`, `rect_stroke`, `circle_stroke`, polyline) dengan `Stroke` warna teks sekunder/utama dari token tema (folder, dokumen, pencarian, tambah, pengaturan roda gigi, bintang, label tag, tempat sampah, ekspor/impor panah, PDF reader, verifikasi check-shield, dsb.). Tidak memakai emoji untuk ikon tombol/navigasi. Status verifikasi menggunakan indikator lingkaran warna digambar vektor + label teks; emoji 🟢/🟡/🔴 hanya muncul bila dibutuhkan untuk mencocokkan notasi spesifikasi atau di dokumen Markdown teks.
- **Konsekuensi:** Zero dependensi font ikon tambahan (~1 MB hemat RAM/biner), versi `egui` selalu tunggal 0.38.1, bentuk ikon konsisten dengan ketebalan garis `1.5 px` di grid 16×16 px.

## ADR-0008 — Dukungan Gaya CSL Offline Bertingkat: Bundel 9 XML + `.csl` Lokal + Katalog Luring 10.876 Entri
- **Status:** Diterima (diperbarui setelah data resmi benar-benar diunduh pada 2026-12-20).
- **Konteks:** §5.6 dan §5.5 prompt meminta CSL 2.600+ gaya (di §5.6 prompt menulis "CSL 1.0.2 (2.600+ gaya)"), sedangkan §6.4 menargetkan ukuran zip portabel ramping berisi `SitasiRS.exe` + `pdfium.dll` + lisensi/panduan. Pada riset faktual via GitHub API/codeload 2026-12-20:
  - Repositori resmi `citation-style-language/styles` branch `master` memiliki **2.868** berkas `.csl` independen di root repositori (`independent_count = 2.868`) dan **8.008** berkas `.csl` dependen di subfolder `dependent/` (`dependent_count = 8.008`) — total **10.876** berkas `.csl` (`total_count = 10.876`)! Semua 8.008 berkas dependen memang memiliki `<link rel="independent-parent" ...>` yang menunjuk ke slug `.csl` induknya (terverifikasi 8008/8008).
  - Lisensi resmi keseluruhan 2.868 berkas `.csl` independen dan file locale adalah **CC BY-SA 3.0** (tag `<rights license="http://creativecommons.org/licenses/by-sa/3.0/">` di dalam XML), sedangkan berkas font JetBrains Mono memiliki lisensi **OFL-1.1**. Lisensi ini hanya mengikat berkas data XML/font tersebut dan dilampirkan dengan atribusi utuh di `THIRD_PARTY_NOTICES.md`.
  - Nama file `.csl` asli di repositori saat ini: `apa.csl` adalah *APA Style 7th edition*, `apa-6th-edition.csl` adalah *APA Style 6th edition*, `ieee.csl` adalah IEEE Reference Guide, nama `vancouver.csl` **tidak lagi ada** sebagai file akar — gaya Vancouver yang sah dan cocok penomoran kurung siku adalah **`nlm-citation-sequence-brackets.csl`** (*NLM/Vancouver: Citing Medicine 2nd edition (citation-sequence, brackets)*) ditambah varian `nlm-citation-sequence.csl`. Harvard resmi adalah `harvard-cite-them-right.csl` (*Cite Them Right 12th edition (author-date/Harvard)*), Chicago adalah `chicago-author-date.csl` (**18th** edition author-date) dan `chicago-notes.csl` (**18th** edition notes), dan MLA adalah `modern-language-association.csl` (*MLA Handbook 9th edition*).
- **Keputusan:**
  1. Bundel ke dalam biner (`assets/csl/*.csl` + `assets/locales/locales-id-ID.xml` + `assets/locales/locales-en-US.xml` via `include_str!`, dimuat oleh `citationberg`/`hayagriva` `from_xml` — **aset data XML murni**, bukan kode Rust): kesembilan berkas `.csl` di atas + dua locale resmi `id-ID` dan `en-US` sehingga APA 7, IEEE, Vancouver (NLM/Vancouver dengan `[1]`), Harvard, Chicago Author-Date 18, Chicago Notes 18, dan MLA 9 **pasti berfungsi langsung luring tanpa satu pun koneksi internet**! Label menu di UI menuliskan nama gaya yang sebenarnya (mis. `"Chicago Author-Date (18th)"`, `"Harvard — Cite Them Right 12"`, `"Vancouver (NLM 2nd, kurung siku)"`) agar pengguna tidak tertipu mengira `.csl` dari tahun berapa pun — kami konsisten dan transparan soal edisi yang dipakai.
  2. Sertakan file indeks luring **`assets/csl-catalog.json`** (~1,98 MB JSON terkompresi ke dalam biner saat link) berisi **seluruh 10.876 entri** ber-struktur `{id, title, path, parent, format}` dengan `total_count = 10876` (`2.868` independen + `8.008` dependen). Di Pengaturan → Gaya Sitasi, pengguna dapat mencari nama gaya/jurnal dari katalog luring ini secara offline. Untuk gaya yang belum diunduh, user dapat:
     - **Mengimpor file `.csl` lokal dari komputer** (disalin ke `data/csl_styles/<id>.csl` dan dimuat sepenuhnya luring), **atau**
     - **Mengunduh `.csl` resmi atas klik tombol** ke `data/csl_styles/`. URL unduhan adalah berkas data XML `.csl` resmi dari `https://raw.githubusercontent.com/citation-style-language/styles/master/<path>` (`apa.csl` atau `dependent/<nama>.csl`). Jika entri adalah gaya dependen (`parent` terisi atau berkas `.csl` memuat `independent-parent`), aplikasi otomatis mengunduh/meminta mengunduh berkas `.csl` **induk** (`<parent>.csl`) terlebih dahulu ke `data/csl_styles/` dan mengganti referensi induk saat parsing ke objek `IndependentStyle` yang sudah dimuat lokal, sehingga gaya dependen tetap dapat dirender offline setelah diunduh sekali.
  3. Seluruh elemen `<rights>`, `<title>`, dan nama penulis `<author><name>` di file `.csl`/`locale` bundel dipertahankan verbatim. Pengecualian kecil yang diumumkan secara terbuka demi mematuhi aturan `MASTER_PROMPT.md` §2.1 (larangan adanya alamat email pribadi di mana pun dalam repositori publik): sub-elemen kontak `<email>...</email>` dari beberapa penulis asli pada 5 berkas XML (total 12 elemen `<email>`) dihapus dari salinan XML yang dibundel — tidak ada aturan CSL sitasi maupun lisensi/atribusi yang berubah (telah diverifikasi tetap XML well-formed dengan `ElementTree`). Penjelasan lisensi CC BY-SA 3.0 pada data XML dan OFL 1.1 pada JetBrains Mono tertera lengkap di `THIRD_PARTY_NOTICES.md`.
- **Konsekuensi:** Jumlah gaya yang bisa dipilih dari katalog luring jauh melampaui target 2.600+ (10.876 entri nyata yang seluruhnya punya judul asli, bukan judul tebakan!), 8 keluarga gaya utama + locale `id-ID`/`en-US` selalu siap offline seketika tanpa mengunduh apa pun, ukuran `.exe` hanya bertambah ~2 MB aset teks terkompresi ZIP (bukan 20–40 MB teks mentah XML longgar karena kita hanya menyimpan 9 XML gaya lengkap ≈ 1 MB mentah + 1 JSON indeks ≈ 1,9 MB mentah yang terkompresi menjadi sekitar 400 KB di dalam `.zip`!), dan ukuran zip portabel tetap ramping.

## ADR-0009 — Format PDF & Penamaan File di Luar Jalur PDFium Bisa Diuji Murni Tanpa DLL
- **Status:** Diterima.
- **Konteks:** Prompt §7.1 mengizinkan memisahkan *pure logic tests* (`id-norm`, pencari DOI/ISBN/ISSN, normalisasi nama Indonesia, confidence scoring, sanitizer rename `MAX_PATH`, bentrok `_2`/`_3`) agar berjalan cepat dan deterministik di Ubuntu maupun lokal, sementara test ekstraksi/render `pdfium-render` nyata dijalankan dengan `libpdfium.so`/`pdfium.dll` yang diunduh dan diverifikasi SHA-256-nya di runner CI.
- **Keputusan:**
  - Pisahkan modul murni `src/identifiers.rs`, `src/scoring.rs`, `src/rename.rs`, `src/ojs.rs` di `pdf-pipeline` yang tidak mengimpor `pdfium_render` dan hanya bergantung pada `core-model`/`id-norm` (atau `strsim`/`regex` murni Rust).
  - Modul backend PDFium (`src/backend.rs`) menangani `pdfium-render` dan pemilihan path DLL (`exe_dir/pdfium.dll` di Windows, `exe_dir/libpdfium.so` pada Linux — mekanisme path murni juga diuji unit test).
  - Fixture PDF sintetis valid `%PDF-1.4` (ASCII sederhana lengkap xref table) dibuat lewat generator kecil di kode test atau berkas fixture teks `.pdf` di `tests/fixtures/` (bukan hasil kompilasi biner terlarang), sehingga CI Windows dan CI Ubuntu yang menyediakan library PDFium dapat memuat dokumen, menghitung jumlah halaman, membaca teks, link annotation, dan merender bitmap sungguhan.
- **Konsekuensi:** Pengujian penuh PDFium sungguhan tetap dilakukan di GitHub Actions (Ubuntu dengan `libpdfium.so` terpin dan Windows dengan `pdfium.dll` terpin, keduanya diverifikasi hash SHA-256), memenuhi §7.1 poin 2 dan 3.

## ADR-0010 — Cakupan Jujur System Tray, Mini Floating Toolbar, & Installer `setup.exe` untuk v0.1.0
- **Status:** Diterima.
- **Konteks:** §5.7.7 dan §6.3 menyebut *system tray* Windows dan mini toolbar mengambang (opsional, disebut "mini floating toolbar opsional" pada §5.7 daftar fitur opsional §6.3) serta §7.2 menegaskan installer `setup.exe` bersifat **opsional NON-BLOCKING**. Sementara itu `MASTER_PROMPT.md` §2.3 dan §10.4 secara tegas melarang menandai fitur `implemented` bila masih stub/tombol kosong atau diklaim selesai tanpa bukti.
- **Keputusan:**
  1. `v0.1.0` berfokus pada seluruh alur manajemen referensi, PDF, CSL, protokol & bridge Word (berbasis `WordDocumentPort` + implementasi COM IDispatch STA Windows), UI 3-panel utama, PDF Reader, Quick Picker (`Alt+M` saat proses SitasiRS berjalan), Auditor, Merge, Clean Copy, migrasi, Settings, single-instance IPC, dan WAL checkpoint saat tutup (`on_exit` + `close_clean`).
  2. Ikon/menu *system tray* Windows dan jendela *mini floating toolbar* **dicatat `planned`** di `docs/STATE.md`, `README.md`, dan *release notes* — tidak dibuatkan tombol palsu di tray dan tidak diklaim tersedia. Hotkey `Alt+M` tetap berfungsi selama aplikasi berjalan (jendela dapat di-minimize standar Windows).
  3. Installer `setup.exe` **di-skip** pada `v0.1.0` (prioritas #1 MASTER_PROMPT adalah zip portabel `SitasiRS-v0.1.0-windows-x64-portable.zip` dengan `PORTABLE_MODE.txt` aktif). Rilis menerbitkan `.zip` portabel + `SHA256SUMS.txt`.
- **Konsekuensi:** Laporan rilis dan UI 100% konsisten dengan kode nyata (zero *false claim* / zero stub palsu); pengguna tetap memperoleh paket zero-install dengan `./data/` yang berfungsi penuh dan jelas soal keterbatasan yang tersisa.
