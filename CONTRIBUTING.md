# Berkontribusi ke SitasiRS

Terima kasih telah tertarik berkontribusi! Proyek ini mengikuti prinsip yang tegas dan tertulis agar desain tidak bergeser di tengah jalan.

## 1. Baca Dokumen Otoritas

- `docs/MASTER_PROMPT.md` — **Single Source of Truth**. Semua fitur, gaya UI, skema database, aturan Word, aturan CI $0, dan aturan repo $0 berasal dari dokumen ini.
- `AGENTS.md` — ringkasan hukum teknis harian.
- `docs/ARCHITECTURE.md` — batas masing-masing crate, desain SQLite, protokol Word, dan penyelesaian masalah UI.
- `docs/DECISIONS.md` — Architecture Decision Records (`ADR-0001` dst.) beserta trade-off yang sudah dipilih. Jika Anda ingin mengubah keputusan yang sudah tercatat, ajukan diskusi/PR berisi ADR baru (`ADR-0010` dst.) yang merujuk pada keputusan yang digantikan — jangan mengubah sejarah ADR lama secara diam-diam.

## 2. Aturan Struktur Repositori (Wajib, Dijaga CI)

1. **Kode aplikasi harus 100% Rust** di `crates/` dan `tools/`.
   - Dilarang memasukkan file `.js`, `.ts`, `.html`, `.css`, `.py`, `.vba`, `.dotm`, `.cs`, `.java`, `.kt` (termasuk varian `.jsx`, `.tsx`, `.mjs`, `.cjs` untuk kehati-hatian ekstra) ke dalam `crates/` atau `tools/`.
   - Dilarang membuat folder `app/`, `gradle/`, atau `public/` di root repositori.
   - Pemeriksaan otomatis dilakukan oleh tool Rust murni `tools/verify_rust_only` yang berjalan di CI. Test internal `verify_rust_only` juga membuktikan bahwa sebuah berkas terlarang sengaja diletakkan di struktur tiruan akan membuat alat ini **gagal (exit code non-nol)**.
   - Data non-kode seperti aset XML `.csl` / `locales-*.xml` resmi, font `.ttf` berlisensi OFL, gambar ikon dokumentasi, dan `THIRD_PARTY_NOTICES.md` ditempatkan di **`assets/`** (di luar `crates/` dan `tools/`) dan di-embed secara statis ke dalam Rust menggunakan `include_str!`/`include_bytes!` untuk pemakaian offline.
2. **Jangan pernah commit file biner hasil build (`.exe`, `.dll`, `.zip`, `.msi`) ke Git.** Biner didistribusikan hanya melalui GitHub Actions Artifacts dan GitHub Releases.
   - Pengecualian data uji dokumenter: file dokumen fixture `.docx` (bukan `.zip`/`.exe`/`.dll`/`.msi`) boleh ada di `tests/fixtures/` bila diperlukan sebagai data uji pengujian Word OpenXML, karena `.docx` adalah format dokumen `.docx` (dan tidak dilarang oleh daftar `.exe`/`.dll`/`.zip`/`.msi` maupun ekstensi terlarang `verify_rust_only`). Lokasi fixture di `tests/fixtures/` tidak berada di `crates/`/`tools/`.
3. **Jangan commit data pribadi atau rahasia:**
   - Email contoh di unit test, dokumen, dan komentar hanya boleh memakai `researcher@example.com` (domain contoh standar IANA RFC 2606).
   - Jangan pernah menuliskan email pribadi Anda ke dalam `User-Agent`, kode sumber, contoh `config.toml` yang ditracking, URL test produksi, atau pesan commit.
   - Jangan commit folder `data/` maupun `config.toml` (`config.toml` sudah di `.gitignore`). Untuk menguji lokal di mesin Anda sendiri, gunakan path di luar repo atau folder `target/` (sudah di-ignore).
   - Penyetelan git author repositori ini untuk kontribusi sesi build menggunakan identitas generik proyek (`SitasiRS Build Agent <researcher@example.com>`), bukan email pribadi siapa pun.

## 3. Standar Kode & Kualitas

- Toolchain minimum: Rust **1.95** (`edition = "2024"`, `resolver = "2"`).
- Sebelum mengirim perubahan (atau mengandalkan hasil CI), jalankan:
  ```bash
  cargo fmt --all --check
  cargo run -p verify_rust_only
  cargo clippy --workspace --exclude sitasirs-desktop-ui --exclude sitasirs-word-bridge-win --all-targets -- -D warnings
  cargo test --workspace --exclude sitasirs-desktop-ui --exclude sitasirs-word-bridge-win
  ```
  Pada target Windows, jalankan juga:
  ```bash
  cargo clippy -p sitasirs-word-bridge-win -p sitasirs-desktop-ui --all-targets -- -D warnings
  cargo test -p sitasirs-word-bridge-win -p sitasirs-desktop-ui --lib
  cargo run -p sitasirs-desktop-ui --bin SitasiRS -- --self-check --data-dir target/self-check-temp
  ```
- Aturan penulisan kode:
  - Seluruh crate memakai `[lints] workspace = true` di `Cargo.toml` masing-masing. Aturan lint terpusat berada di `[workspace.lints.clippy]` pada `Cargo.toml` root: `clippy::all` di-*deny* (priority -1) dan CI menambahkan `-D warnings`, ditambah 8 aturan `clippy::pedantic` terukur yang di-*deny* (`ref_option`, `ref_option_box`, `enum_glob_use`, `default_trait_access`, `items_after_test_module`, `bool_to_int_with_if`, `unseparated_literal_suffix`, `manual_is_multiple_of`), sementara `clippy::pedantic` secara umum `allow` sesuai `docs/MASTER_PROMPT.md` §3.3 (aturan *pedantic* ditegakkan secara terukur, bukan mematikan seluruh pedantic global tanpa pilih-pilih maupun membombardir semua lints pedantic sekaligus).
  - **Dilarang `.unwrap()` atau `.expect()` di jalur pengolahan input eksternal** (input file, PDF, XML, RIS, BibTeX, JSON, HTTP, SQLite, COM, variabel lingkungan). Tangani dengan tipe error berbasis `thiserror` di crate library dan `anyhow` di binary (`src/main.rs` atau utilitas CLI tertentu bila diperlukan). `expect`/`unwrap` boleh dipakai di unit test yang memang ingin segera gagal saat setup tidak valid, atau untuk invariant literal konstanta kompilasi (`OnceLock` initialization non-fallible) — tetap hindari di kode produksi.
  - Kata kunci `unsafe` **hanya** diperbolehkan pada batas FFI Win32/COM/single-instance mutex/maker loopback dan penanganan pointer library FFI bila tak terhindarkan. Setiap blok `unsafe` **wajib** memiliki komentar `// SAFETY:` tepat di atasnya yang menjelaskan alasan keamanan konkret (validitas pointer, ukuran buffer, kepemilikan handle/BSTR/VARIANT, inisialisasi memori, dan siapa yang membebaskan memori).
  - Seluruh I/O file besar, query SQLite, request HTTP, pemrosesan PDFium, dan pemanggilan COM Word **tidak boleh berjalan di thread UI**. Gunakan worker thread / Tokio runtime background, kirim hasil lewat channel (`std::sync::mpsc` atau `crossbeam-channel`) ke UI, lalu panggil `ctx.request_repaint()` dari thread pengirim setelah event selesai. **Jangan** menjalankan `request_repaint()` tanpa syarat di loop UI utama (menyebabkan CPU 100% padahal aplikasi sedang diam!).
  - Penulisan file konfigurasi, PDF, `.bib`, `.yml`, dan backup dilakukan dengan pola **atomic write**: tulis ke file sementara `.tmp` di direktori yang sama → `flush()` → `sync_all()` → rename ke nama final (di Windows tangani kasus tujuan sudah ada dengan aman).
  - Batas ukuran respons HTTP (`Content-Length` atau pembacaan stream yang menghentikan bila melewati batas) dan timeout wajib disertakan pada seluruh HTTP client.

## 4. Panduan Menambah Fitur / Memperbaiki Bug

1. Buka GitHub Issue (atau kerjakan Issue phase yang sudah ada — label `phase`, milestone `v0.1.0`) dan jelaskan masalah serta pendekatannya.
2. Buat perubahan pada cabang Anda. Pastikan fitur baru memiliki unit test / integration test nyata. Bila fitur menyentuh HTTP API, gunakan `wiremock` (server mock HTTP lokal di `127.0.0.1`) — **jangan** membuat unit test yang bergantung pada API internet sungguhan atau berpotensi kena rate limit/blocked dan mengirim email contoh ke API live.
3. Pastikan `docs/STATE.md` dan `docs/PROGRESS.md` diperbarui secara jujur mengikuti perubahan Anda. Status fitur harus salah satu dari:
   - `implemented` — benar-benar bekerja end-to-end, teruji, dan tidak berupa mock/tombol kosong (dengan catatan kelulusan test CI bila berlaku).
   - `partial` — sebagian bekerja, bagian lain masih belum lengkap (sebutkan bagian yang belum).
   - `in-progress` — sedang dikerjakan dalam komit/PR aktif ini.
   - `planned` — belum dikerjakan.
   - `needs-manual-uat` — bagian yang memerlukan pengujian manual pada Microsoft Word asli di PC Windows (mengacu `docs/UAT_CHECKLIST_WINDOWS_WORD.md`).
4. **Anti-klaim palsu:** Jangan menulis "lulus CI" tanpa menyertakan **commit SHA** dan **URL GitHub Actions run** yang nyata hijau dan log-nya sudah Anda baca. Jangan menandai fitur Word yang hanya lulus `MockDocument` sebagai lulus integrasi MS Word asli — itu adalah contoh persis yang dilarang oleh proyek.

## 5. Lisensi Kontribusi

Dengan mengirimkan kontribusi ke repositori ini, Anda setuju bahwa kontribusi Anda didistribusikan di bawah lisensi **`MIT OR Apache-2.0`** proyek ini, tanpa syarat tambahan. Pastikan Anda tidak menyalin kode dari proyek berlisensi copyleft (misalnya Zotero/AGPL atau Mendeley/penutup) ke dalam kode proyek ini.
