# PROGRESS — Jurnal Kronologis SitasiRS

Rujukan: `docs/MASTER_PROMPT.md` (terutama §2.1, §2.3, §9). Semua catatan waktu dalam UTC. Entri yang menyebut "lulus CI" harus memiliki commit SHA dan URL GitHub Actions run yang nyata.

## 2026-12-20

### Entri A — Audit Sandbox, GitHub & Riset (Phase 0, sebelum Commit #1)
- Repositori: `https://github.com/akunaiku2-ux/Sitasi-RS` (publik, default branch `main`).
  - Commit awal di `main`: `c1c3f3720a7adee62ba82d3d66dbb3964efa5c70` ("Initial commit"), isi hanya `LICENSE` (GPL-3.0, 674 baris). Repo git lokal berstatus shallow (`grafted` pada `c1c3f37`).
  - Branch sesi yang diwajibkan konteks kerja: `arena/34026829-sitasi-rs` (bukan `main`).
  - Metadata awal GitHub: `description = "CAPE WOK PAKE MENDLEY"`, `license.spdx_id = "GPL-3.0"`.
- Ketersediaan tool awal:
  - Tidak ada `rustc`, `cargo`, maupun `rustup` saat pertama login. `git`, `gh`, `gcc`/`cc`, `python3` (utilitas shell saja — tidak pernah disimpan di repositori), `zip`, `unzip`, `tar`, `curl` tersedia. Sistem operasi Debian 12 (bookworm) x86_64.
  - Autentikasi GitHub (`gh auth status`) sukses sebagai akun `akunaiku2-ux` via `GH_TOKEN` (GitHub App integration). Token tidak pernah ditampilkan penuh maupun disimpan ke dalam file repositori.
- Audit izin tulis GitHub (fakta terukur, bukan asumsi):
  - **Berhasil:** membuat label `phase` (`#1F5D99` — diverifikasi lewat `gh label list`), membuat **milestone #1 `v0.1.0`**, membuat **8 issue Phase 0–7 (`#1`–`#8`)**, dan membaca repo/branches/runs/releases. Push git ke branch sesi diverifikasi pada Commit #1 di bawah.
  - **HTTP 403 `Resource not accessible by integration`:** `PATCH` metadata repo (`description`), `PUT` topics, `GET .../actions/permissions`, `GET .../actions/secrets`. Dampak dan cara manual mengatasi dicatat di `docs/BLOCKERS.md` B-02. Lisensi SPDX GitHub akan dicek ulang setelah berkas `LICENSE-MIT`/`LICENSE-APACHE` terpush (deteksi lisensi bekerja dari isi file).
- Audit jaringan keluar sandbox:
  - Host HTTPS yang lulus (`github.com`, `api.github.com`, `codeload.github.com`, `registry.npmjs.org`, `pypi.org`, `files.pythonhosted.org`).
  - Host yang tertolak TLS (`crates.io`, `static.crates.io`, `index.crates.io`, `static.rust-lang.org`, `raw.githubusercontent.com`, `objects.githubusercontent.com` — host tujuan redirect download aset rilis GitHub).
- Toolchain lokal tambahan yang dipasang **hanya di `/tmp` (di luar Git)**:
  - Menggunakan paket komponen prebuilt resmi Rust di registry npm yang memang diizinkan jaringan (`@toolchain-bin/rustc-1.99.0-x86_64-unknown-linux-gnu`, `cargo-1.99.0...`, `rust-std-1.99.0...`, `rustfmt-...`, `clippy-...`) → terpasang Rust **1.99.0** di `/tmp/rust-local` (checksum SHA-1 sesuai metadata npm; izin exec pada `rust-lld` diperbaiki; program uji `println!("ok")` berhasil dikompilasi dan dijalankan).
  - Karena firewall lokal memblokir `crates.io` dan `static.crates.io`, toolchain lokal ini hanya sah dipakai untuk **`rustfmt` seluruh file Rust** dan **unit test `rustc` lokal pada modul logika murni tanpa dependensi crates.io eksternal**. Sesuai `docs/MASTER_PROMPT.md` §2.1, **sumber kebenaran resmi kompilasi & pengujian keseluruhan adalah GitHub Actions (`ubuntu-latest` + `windows-latest`)**. Setiap pengujian lokal yang disebut nanti selalu dilabeli "uji lokal parsial" dengan nama modul yang diuji.
- Riset teknis mendalam (selengkapnya beserta semua URL di `docs/RESEARCH_LOG.md`):
  - `eframe`/`egui`/`egui_extras` **0.38.1** (rilis 2026-12-15, MSRV **1.95**), dipakai dengan `glow` dan `egui_extras` `default-features = false` (hanya `TableBuilder`) agar ringan.
  - `hayagriva` **0.10.1** (`default-features = false, features = ["archive"]`, memuat `ciborium` dan gaya pilihan + locale lengkap `id-ID` & `en-US`) dan `citationberg` **0.7.0** (melalui re-export `hayagriva::citationberg` agar tipe persis sama).
  - `rusqlite` **0.44.0** (**tidak memiliki lagi fitur `fts5`** — `bundled` sudah mengaktifkan `-DSQLITE_ENABLE_FTS5` di `libsqlite3-sys` 0.41). `default-features = false, features = ["bundled"]` agar tidak menarik fitur default `ffi-sqlite-wasm-rs` dan `hashlink`.
  - `pdfium-render` =**0.9.7** (pin `=0.9.7`, menghindari rilis `0.9.8` tanggal 2026-12-19 yang baru satu hari dan mengubah modul tanggal). Dimuat runtime eksplisit dari direktori `current_exe()`.
  - `pdfium-binaries` tag terpin **`chromium/8206`** — SHA-256 resmi dari GitHub API:
    - `pdfium-win-x64.tgz`: `6b24b1d1247e2471ef90042546ec8500bffc3d6948b03c367bc148e87dd45489`
    - `pdfium-linux-x64.tgz`: `d9a0530e58ba813240eb699ad47c1c699e4dd6f967941b4a76ca1e9e61f38d89`
  - `windows` **0.101.0** (source alignment commit `ed9255cdbe37` diperiksa lokal).
  - `reqwest` **0.13.5** dengan fitur TLS bernama `rustls` (`default-features = false, features = ["rustls", "json", "query"]`) — tanpa `native-tls`/OpenSSL.
  - `quick-xml` **0.42.0**, `wiremock` **0.6.5**, `rfd` **0.18.0** (`default-features = false`), `tray-icon` **0.28.0** (`default-features = false` hanya di dependensi Windows), `toml` **1.2**.
  - Kebijakan API 2026 terverifikasi: Crossref (batas baru 1 Des 2025 — publik 5 req/s single/1 conc & 1 req/s list; polite dengan `mailto` user 10 req/s single/3 conc & 3 req/s list; header `x-rate-limit-type` mulai 21 Jul 2026), OpenAlex (anggaran dolar harian $0.10 tanpa kunci / $1 dengan kunci gratis terverifikasi, **single DOI lookup gratis**, `api_key`/Bearer token didukung di Pengaturan, `abstract_inverted_index` perlu direkonstruksi), Unpaywall (email wajib valid di server asli → parameter `email` hanya dikirim bila pengguna mengisinya; email contoh `researcher@example.com` hanya di unit test `wiremock`), arXiv (jeda ≥3 detik antar request), PubMed (≤3 req/s), Semantic Scholar (`x-api-key` opsional), ISBN via Open Library + Google Books, meta tag OJS `citation_*`.
  - Spesifikasi field: `wdFieldAddin = 81`, `ADDIN CSL_CITATION {json}` (SitasiRS/Mendeley Desktop klasik, `itemData` traveling library), `ADDIN CSL_BIBLIOGRAPHY` (plus pembacaan `ADDIN Mendeley Bibliography CSL_BIBLIOGRAPHY`), pengenalan `ADDIN ZOTERO_ITEM CSL_CITATION{json} RND...` (tanpa spasi sebelum JSON, instruksi terpecah beberapa `<w:instrText>` yang harus digabung, dan akhiran `RND` setelah JSON). Field Shading abu-abu berasal dari struktur field Word itu sendiri (tidak diwarnai manual) dan visibilitasnya diatur opsi Word *When selected*/*Always*.

### Entri B — Isu, Label & Milestone (Phase 0)
- Milestone `v0.1.0` (`number = 1`): `https://github.com/akunaiku2-ux/Sitasi-RS/milestone/1`
- Issues (masing-masing terhubung ke label `phase`):
  - #1 `Phase 0 — Audit, riset, bootstrap repo publik & memori` — https://github.com/akunaiku2-ux/Sitasi-RS/issues/1
  - #2 `Phase 1 — Workspace core, portable resolver & SQLite storage` — https://github.com/akunaiku2-ux/Sitasi-RS/issues/2
  - #3 `Phase 2 — Multi-format importer/exporter & online lookup` — https://github.com/akunaiku2-ux/Sitasi-RS/issues/3
  - #4 `Phase 3 — Multi-stage PDF pipeline, OA download & clean rename` — https://github.com/akunaiku2-ux/Sitasi-RS/issues/4
  - #5 `Phase 4 — CSL engine, Word protocol & auditor` — https://github.com/akunaiku2-ux/Sitasi-RS/issues/5
  - #6 `Phase 5 — Windows COM Word bridge (Alt+M)` — https://github.com/akunaiku2-ux/Sitasi-RS/issues/6
  - #7 `Phase 6 — Desktop UI, PDF reader & system tray` — https://github.com/akunaiku2-ux/Sitasi-RS/issues/7
  - #8 `Phase 7 — Hardening & rilis portabel v0.1.0` — https://github.com/akunaiku2-ux/Sitasi-RS/issues/8
- Catatan: penautan 8 issue tersebut ke milestone #1 akan dilakukan setelah Commit #1 bersamaan dengan pembukaan PR dari branch sesi (izin issues sudah terbukti).

### Entri C — Commit #1: Master Prompt & Tata Kelola
- **File wajib §2.3:** `docs/MASTER_PROMPT.md` (isi utuh blok prompt master, tanpa dipotong), `AGENTS.md`, `docs/ARCHITECTURE.md`, `docs/STATE.md`, `docs/PROGRESS.md`, `docs/DECISIONS.md` (ADR-0001 sampai ADR-0009), `docs/BLOCKERS.md`, `docs/RESEARCH_LOG.md`, `docs/UAT_CHECKLIST_WINDOWS_WORD.md`, `CHANGELOG.md`, `SECURITY.md`, `CONTRIBUTING.md`, `README.md`, `LICENSE-MIT`, `LICENSE-APACHE` (standar penuh Apache-2.0 dari sistem, hash SHA-256 lisensi `cfc7749b96f63bd31c3c42b5c471bf756814053e847c10f3eb003417bc523d30`), `.gitignore`, `.editorconfig` — ditambah `rustfmt.toml`, `clippy.toml`, `deny.toml`, dan template `packaging/portable/PORTABLE_MODE.txt` + `packaging/portable/README_PORTABLE.txt`.
- Berkas `LICENSE` GPL-3.0 bawaan commit `c1c3f37` dihapus agar identitas lisensi repo konsisten **`MIT OR Apache-2.0`**.
- - Delapan issue #1–#8 telah dihubungkan ke milestone **`v0.1.0` (milestone nomor 1)** melalui `PATCH /repos/.../issues/<n>` (`milestone: 1` — hasil respons API mengonfirmasi `milestone.title == v0.1.0` untuk semua #1–#8).
- Data aset luring pihak ketiga nyata sudah disiapkan di luar `crates/` dan `tools/` pada `assets/` dan didokumentasikan lisensinya di `THIRD_PARTY_NOTICES.md`:
  - `assets/csl/`: 9 berkas `.csl` resmi utuh (`apa.csl` 7th, `apa-6th-edition.csl` 6th, `ieee.csl`, `nlm-citation-sequence-brackets.csl` & `nlm-citation-sequence.csl` NLM/Vancouver Citing Medicine 2nd — nama file `vancouver.csl` sudah tidak ada lagi di repo resmi 2026!, `harvard-cite-them-right.csl` Cite Them Right 12th, `chicago-author-date.csl` Chicago 18th author-date, `chicago-notes.csl` Chicago 18th notes, `modern-language-association.csl` MLA 9th). Semuanya menyertakan tag `<rights license="http://creativecommons.org/licenses/by-sa/3.0/">`.
  - `assets/locales/`: `locales-id-ID.xml` dan `locales-en-US.xml` resmi CC BY-SA 3.0 lengkap dengan tag `<rights>` dan nama penerjemah.
  - `assets/csl-catalog.json`: indeks luring dengan **10.876 entri nyata** (`independent_count = 2868`, `dependent_count = 8008`, dan ke-8.008 entri dependen terbukti 100% memiliki field `parent` dari tag `<link rel="independent-parent">`), lengkap dengan `title` dari elemen `<title>` asli.
  - `assets/fonts/`: `JetBrainsMono-Regular.ttf` (270.224 byte) dan `LICENSE-OFL.txt` (4.399 byte, SIL Open Font License 1.1 utuh) dari repositori resmi `JetBrains/JetBrainsMono`.
- SHA commit #1 dan hasil push akan dicatat pada entri lanjutan segera setelah commit dibuat dan didorong ke GitHub (SHA commit baru tidak dapat ditulis ke dalam file yang menjadi bagian commit itu sendiri tanpa mengubah SHA — oleh karena itu SHA dan URL run dicatat di commit jurnal berikutnya, pola ini berlaku konsisten untuk seluruh proyek).

### Entri D — Implementasi Penuh Workspace Rust (Phase 1–7 pada branch sesi) & Mulai Verifikasi CI (2026-12-20)
- Seluruh 11 crate aplikasi di bawah `crates/` (`core-model`, `id-norm`, `storage`, `formats`, `net-lookup`, `pdf-pipeline`, `csl-engine`, `word-protocol`, `word-bridge-win`, `auditor`, `desktop-ui` dengan binary `SitasiRS`) dan tool gate `tools/verify_rust_only` telah ditulis beserta *unit/integration test* (mock `WordDocumentPort`, `wiremock` HTTP, PDF sintetis, fixture `.docx` Mendeley & Zotero, uji kontras palet WCAG AA, uji penolakan traversal `..`, uji `--self-check`).
- `Cargo.toml` workspace (`resolver = "2"`, 12 member, `clippy::all` deny + subset terukur `clippy::pedantic` deny, `unsafe_op_in_unsafe_fn = "deny"`) dan `Cargo.lock` disertakan dalam commit ini. `docs/MASTER_PROMPT.md` tidak diubah.
- Empat bug pra-CI yang ditemukan lewat audit kode sebelum push pertama telah diperbaiki:
  1. Makro `string_enum!` di `core-model` kini memiliki `pub(crate) use string_enum;` dan path lengkap `::serde::*` / `$crate::ModelError` agar ekspansi yang dipanggil dari `config.rs` bersih.
  2. Makro lokal `fill_str!` di `net-lookup/src/parsers.rs` kini menerima parameter `$dst`/`$src` eksplisit (mematuhi *hygiene* identifikator lokal `macro_rules!`).
  3. Urutan deklarasi `all_locator_strings` di `csl-engine/src/engine.rs` ditempatkan sebelum `BibliographyDriver` agar pinjaman referensi locator valid selama pemakaian *driver*.
  4. Lint `clippy` di README/CONTRIBUTING diselaraskan secara jujur dengan `Cargo.toml` (`clippy::all` `-D warnings` + 8 aturan pedantic terukur, bukan seluruh `pedantic` di-*deny*), dan README/STATE diperbarui agar tidak mengklaim system tray Windows maupun *mini floating toolbar* sudah ada (`planned`).
- Gate `verify_rust_only` dan tes unitnya telah dijalankan secara lokal sebagai **pemeriksaan persiapan semata (bukan klaim kelulusan resmi)**; sesuai `docs/MASTER_PROMPT.md` §2.1 dan `AGENTS.md`, seluruh klaim `fmt --check`, `clippy -D warnings`, `test` Ubuntu & Windows, `cargo deny check`, build release Windows, smoke `--self-check`, packaging, dan rilis **hanya** diambil dari hasil run GitHub Actions (`ubuntu-latest` dan `windows-latest`).
- Strategi branch mengikuti batas sesi `AGENTS.md` (tidak membuat branch lain dari sesi ini): push dilakukan ke `arena/34026829-sitasi-rs` agar event `push` di `ci.yml` menguji kode secara berulang dengan `cancel-in-progress: true` dan `Swatinem/rust-cache@v2` (`cache-on-failure: true` agar artefak dependensi hasil build yang sudah lulus tidak hilang saat iterasi perbaikan). Setelah `ci.yml` hijau pada commit branch, dibuka satu PR ke `main` (CI `pull_request` dijalankan, `docs/STATE.md` & `CHANGELOG.md` diperbarui menjadi status terbukti dengan SHA & URL run, lalu di-merge via GitHub), kemudian tag `v0.1.0` dibuat pada commit `main` hasil merge untuk memicu `release-windows.yml`. SHA & ID/URL run aktual dicatat pada entri lanjutan setelah run GitHub terjadi.
