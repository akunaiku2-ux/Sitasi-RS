# Changelog

Semua perubahan mencolok dicatat di file ini, mengikuti prinsip [Keep a Changelog](https://keepachangelog.com/id/1.1.0/) dengan penomoran versi proyek.

## [Unreleased]

### Added
- Menetapkan fondasi dokumen tata kelola dan Single Source of Truth proyek (`docs/MASTER_PROMPT.md`) beserta sistem memori hidup `AGENTS.md`, `docs/ARCHITECTURE.md`, `docs/STATE.md`, `docs/PROGRESS.md`, `docs/DECISIONS.md` (ADR-0001..0009), `docs/BLOCKERS.md`, `docs/RESEARCH_LOG.md`, `docs/UAT_CHECKLIST_WINDOWS_WORD.md`, `SECURITY.md`, `CONTRIBUTING.md`, dan `README.md`.
- Menetapkan lisensi ganda **`MIT OR Apache-2.0`** dengan `LICENSE-MIT` dan `LICENSE-APACHE` teks standar utuh (menggantikan `LICENSE` GPL-3.0 awal yang berasal dari template repo).

### Security
- Menetapkan `.gitignore` yang memblokir direktori data lokal (`data/`), `config.toml` lokal, basis data SQLite pribadi, log, token/berkas `.env`, serta seluruh artefak hasil build (`*.exe`, `*.dll`, `*.zip`, `*.msi`) agar tidak masuk ke pohon Git.

## [0.1.0] — 2026-12-20
Rilis portabel Windows x64 **`v0.1.0` telah terbit** di **[https://github.com/akunaiku2-ux/Sitasi-RS/releases/tag/v0.1.0](https://github.com/akunaiku2-ux/Sitasi-RS/releases/tag/v0.1.0)** dari commit tag `3ea6c38c63e308e6c8fd676856f928c6b3f9e89a` (kode aplikasi yang sama dengan commit `915c23a0617637e9816ffdc1679fe747142972c9` yang lulus `ci.yml` pada run [`50615349073`](https://github.com/akunaiku2-ux/Sitasi-RS/actions/runs/50615349073)). Build, *packaging* 6 file datar, dan seluruh *smoke test* headless dijalankan serta lulus di GitHub Actions runner `windows-latest` melalui [`release-windows.yml` run `50618350949`](https://github.com/akunaiku2-ux/Sitasi-RS/actions/runs/50618350949) (`completed/success`).

**Artefak rilis nyata yang terunggah:**
- **`SitasiRS-v0.1.0-windows-x64-portable.zip`** (`13.611.126` byte) — berisi tepat 6 file flat: `SitasiRS.exe`, `pdfium.dll`, `PORTABLE_MODE.txt`, `README_PORTABLE.txt`, `LICENSE-MIT`, `LICENSE-APACHE`.
- **`SHA256SUMS.txt`** (`107` byte) — checksum SHA-256 resmi:
  `1e7fa622ce2701ddc57d27f7a9d917fb5699127fab5794991c8a0acdf0b660f1  SitasiRS-v0.1.0-windows-x64-portable.zip`

### Added (terverifikasi otomatis di CI `ci.yml` run `50615349073`)
- **Workspace Rust (`resolver = "2"`, 12 member)** dan `Cargo.lock` ter-commit; lisensi `MIT OR Apache-2.0` (`deny.toml` memeriksa lisensi, sumber crates.io, dan versi ganda).
- **`core-model` & `id-norm`:** resolusi mode portabel (`--data-dir` → `PORTABLE_MODE.txt` di samping `.exe` → `<exe>/data/` → `%LOCALAPPDATA%\SitasiRS`), tulis atomik `.tmp`+`sync_all`+rename, sanitasi path relatif anti-`..`, guard satu instance via IPC loopback, normalisasi DOI/ISBN/ISSN/PMID/arXiv, normalisasi gelar & nama Indonesia, generator citekey deterministik, pengubah kapitalisasi judul.
- **`storage`:** SQLite `bundled` WAL + FTS5 dengan migrasi berversi, koleksi bersarang, tag berwarna, smart folders, catatan ter-link halaman, *Trash*, *Undo/Redo*, *backup/restore* JSON, *import* PDF dengan hash SHA-256, `PRAGMA wal_checkpoint(TRUNCATE)` saat keluar.
- **`formats` & `net-lookup`:** impor/ekspor BibTeX/BibLaTeX, RIS, ENW, NBIB, CSL-JSON, Hayagriva YAML dengan uji *round-trip*, migrasi salinan `.sqlite` Zotero/Mendeley (dibuka *read-only*); *lookup* Crossref, DataCite, OpenAlex, Unpaywall, PubMed, arXiv, Semantic Scholar, Open Library/Google Books, ekstraktor meta tag HTML OJS, rate limiter, backoff, batas ukuran respons HTTP, pengujian HTTP lewat `wiremock`.
- **`pdf-pipeline`:** pemuatan `pdfium.dll` dari direktori executable via `pdfium-render` 0.9.7 (pemuatan dinamis runtime tanpa menaut statis), validasi `%PDF-`, metadata `/Info`/URI link, teks halaman 1–2, skor keyakinan 0–100, deteksi scan, render thumbnail RGBA, penamaan ulang aman `MAX_PATH` dan bentrok `_2`/`_3`.
- **`csl-engine`, `word-protocol`, `auditor`:** render CSL `hayagriva` 0.10.1 + `citationberg` 0.7.0 (9 berkas gaya bundel offline mencakup APA 7, APA 6, IEEE, Vancouver/NLM, Harvard, Chicago 18, MLA 9 serta locale `id-ID`/`en-US`, katalog luring 10.876 entri gaya); field Word asli `ADDIN CSL_CITATION` / `ADDIN CSL_BIBLIOGRAPHY` (`wdFieldAddin = 81`) kompatibel *traveling library* Mendeley & pembacaan Zotero, trait `WordDocumentPort` + `MockDocument` (diuji di Ubuntu & Windows), baca/tulis `.docx` (*hanging indent* & *italic* format runs, *Export Clean Copy* `.docx`); pemeriksa Retraction Watch CSV, deteksi & penggabungan duplikat non-destruktif, laporan audit kesehatan sitasi & sitasi yatim, *auto-sync* atomik `.bib`/`.yml`.
- **`word-bridge-win` (`#[cfg(windows)]`):** *late-binding* COM `IDispatch` di *worker thread* STA (`CoInitializeEx(COINIT_APARTMENTTHREADED)`), `UndoRecord` RAII (`StartCustomRecord`/`EndCustomRecord` lewat `Drop`), penanganan `RPC_E_CALL_REJECTED`, deteksi UIPI, hotkey kontekstual `Alt+M` (dan preset lain) yang hanya memicu Quick Picker bila jendela depan adalah `WINWORD.EXE`. Diuji unit logika non-COM di CI Windows; integrasi Word Desktop nyata `needs-manual-uat`.
- **`desktop-ui` (`SitasiRS`):** `egui`/`eframe` 0.38.1 tiga panel dengan `TableBuilder` tervirtualisasi, palet Light/Dark/Sepia token §6.2 WCAG AA, ikon vektor monokrom `Painter`, font `JetBrains Mono` bundel, Quick Search `Ctrl+K`, Quick Picker Word, PDF Reader + catatan halaman, Verify Metadata side-by-side, Smart Duplicate Merger, Audit/Clean Copy/Impor/Migrasi/Sinkronisasi, Pengaturan lengkap (bahasa `id`/`en` satu tabel aktif di memori), guard satu instance, dan CLI headless `--version` serta `--self-check`.
- **CI/CD $0 (`ubuntu-latest` & `windows-latest` saja):** `.github/workflows/ci.yml` (`lint-audit-ubuntu`, `test-core-ubuntu`, `build-and-test-windows` dengan `cargo deny check`, `verify_rust_only`, `cargo fmt --check`, `clippy -D warnings`, `cargo test` Ubuntu & Windows, PDFium SHA-256 terpin `chromium/8206`, headless smoke `--version` & `--self-check` portabel, artefak CI `SitasiRS-ci-windows-x64-portable.zip` retensi 14 hari) dan `.github/workflows/release-windows.yml` (tag `v*.*.*` → build release → paket 6 file datar + smoke mode portabel `./data/` → GitHub Release `SitasiRS-vX.Y.Z-windows-x64-portable.zip` + `SHA256SUMS.txt`).

### Keterbatasan yang diketahui pada v0.1.0
- Uji visual interaktif di **Microsoft Word Desktop asli** (Field Shading abu-abu, `Alt+F9`, `Ctrl+Z` di dokumen nyata, fokus `Alt+M`/KeyTip, UIPI) berstatus **`needs-manual-uat`** — Microsoft Word tidak tersedia di runner gratis `windows-latest`; prosedur lengkap di [`docs/UAT_CHECKLIST_WINDOWS_WORD.md`](docs/UAT_CHECKLIST_WINDOWS_WORD.md).
- Ikon dan menu *system tray* Windows serta jendela *mini floating toolbar* belum diimplementasikan di v0.1.0 (`planned` di `docs/STATE.md`).
- Paket installer `setup.exe` opsional dilewati (*skip*) demi fokus rilis zip portabel utama sesuai keputusan NON-BLOCKING di `MASTER_PROMPT.md` §7.2.
- Biner rilis belum di-*code-sign* (kebijakan $0): Windows SmartScreen dapat muncul (`More info` → `Run anyway` setelah memeriksa `SHA256SUMS.txt`).
