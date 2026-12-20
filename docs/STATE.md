# STATE — Status Real-Time SitasiRS

Terakhir diperbarui: **2026-12-20** — Implementasi workspace Rust lengkap ditulis di branch `arena/34026829-sitasi-rs`; **verifikasi GitHub Actions dijalankan berikutnya** (status belum `implemented` untuk modul kode sebelum CI hijau dengan SHA & URL run nyata).

Legenda wajib (`docs/MASTER_PROMPT.md` §2.3): `implemented` / `partial` / `in-progress` / `planned` / `needs-manual-uat`.
Aturan kejujuran proyek: modul di bawah baru dinaikkan dari `in-progress` menjadi `implemented` setelah ada commit SHA dan run ID/URL GitHub Actions yang lulus, dan file ini diperbarui di PR menuju `main`.

## Ringkasan Fase

| Fase | Issue GitHub | Cakupan | Status | Bukti SHA / Run CI |
|---|---|---|---|---|
| Phase 0 | [#1](https://github.com/akunaiku2-ux/Sitasi-RS/issues/1) | Audit, riset, bootstrap memori, lisensi `MIT OR Apache-2.0`, `deny.toml`, template portabel, aset CSL/font berlisensi | `implemented` | Dokumen & lisensi sudah ada di `origin/main` (`3a584c4`, merge PR #9: https://github.com/akunaiku2-ux/Sitasi-RS/pull/9); detail riset di `docs/RESEARCH_LOG.md` dan `docs/DECISIONS.md`. |
| Phase 1 | [#2](https://github.com/akunaiku2-ux/Sitasi-RS/issues/2) | Workspace 12 crate, `core-model` (portable resolver, atomic write, single-instance guard), `storage` (SQLite WAL+FTS5, koleksi/tag/smart folder/catatan/trash/undo/backup), `id-norm`, `verify_rust_only` | `in-progress` | Kode & unit test sudah ditulis di branch sesi; menunggu hasil run `ci.yml` hijau di GitHub Actions. |
| Phase 2 | [#3](https://github.com/akunaiku2-ux/Sitasi-RS/issues/3) | `formats` (BibTeX, BibLaTeX, RIS, ENW, NBIB, CSL-JSON, Hayagriva YAML + migrasi Zotero/Mendeley) & `net-lookup` (sumber metadata Crossref/DataCite/OpenAlex/Unpaywall/PubMed/arXiv/Semantic Scholar/ISBN, OJS meta, OA legal, rate limiter, `wiremock` tests) | `in-progress` | Kode & unit test sudah ditulis di branch sesi; menunggu hasil run `ci.yml` hijau. |
| Phase 3 | [#4](https://github.com/akunaiku2-ux/Sitasi-RS/issues/4) | `pdf-pipeline` (`pdfium-render` dari folder `.exe`, `%PDF-`, SHA-256, skor keyakinan, scan detect, thumbnail, rename `MAX_PATH`) | `in-progress` | Kode & unit test sudah ditulis di branch sesi; CI mengunduh PDFium terpin `chromium/8206` dengan verifikasi SHA-256. |
| Phase 4 | [#5](https://github.com/akunaiku2-ux/Sitasi-RS/issues/5) | `csl-engine` (`hayagriva` + `citationberg`), `word-protocol` (`ADDIN CSL_CITATION`/`CSL_BIBLIOGRAPHY`, `WordDocumentPort` + mock, `.docx` clean copy) & `auditor` | `in-progress` | Kode & unit test sudah ditulis di branch sesi; menunggu hasil run `ci.yml` hijau. |
| Phase 5 | [#6](https://github.com/akunaiku2-ux/Sitasi-RS/issues/6) | `word-bridge-win` COM IDispatch STA, UndoRecord RAII, `RPC_E_CALL_REJECTED`, UIPI, hotkey kontekstual `Alt+M` khusus `WINWORD.EXE` | `in-progress` | Kode & test logika non-Word-nyata sudah ditulis; clippy & unit test dijalankan pada job Windows CI (`build-and-test-windows`). Integrasi Word nyata `needs-manual-uat`. |
| Phase 6 | [#7](https://github.com/akunaiku2-ux/Sitasi-RS/issues/7) | `desktop-ui` (`SitasiRS`): 3-panel virtualisasi anti-slop, palet WCAG AA, Verify side-by-side, Quick Picker, PDF Reader + catatan, Duplicate Merger, Audit/Clean Copy/Impor/Migrasi/Sync, Settings, `--self-check` | `in-progress` | Kode ditulis; GUI `eframe` tidak dibuka di runner headless — verifikasi via `cargo clippy` Windows, unit test Windows, dan smoke headless `SitasiRS.exe --version` / `--self-check`. Ikon *system tray* Windows & jendela *mini floating toolbar* `planned` (tidak diklaim ada). |
| Phase 7 | [#8](https://github.com/akunaiku2-ux/Sitasi-RS/issues/8) | Hardening CI (`fmt`, `clippy`, `test`, `cargo deny`, `verify_rust_only`), tag `v0.1.0` & GitHub Release (`SitasiRS-v0.1.0-windows-x64-portable.zip` + `SHA256SUMS.txt`) | `in-progress` | `.github/workflows/ci.yml` dan `.github/workflows/release-windows.yml` ditulis lengkap; hasil run & URL release akan dicatat setelah benar-benar ada di GitHub. |

## Detail Fitur Individu & Keterbatasan Jujur

| Area | Status | Keterangan jujur |
|---|---|---|
| `docs/MASTER_PROMPT.md` utuh & tidak diubah | `implemented` | Ada di `main`; diverifikasi tidak diedit selama implementasi. |
| Lisensi `MIT OR Apache-2.0`, `.gitignore`, `deny.toml` | `implemented` | `LICENSE-MIT`, `LICENSE-APACHE` standar tanpa modifikasi; `deny.toml` tanpa field cargo-deny deprecated. |
| Portable resolver & `PORTABLE_MODE.txt` aktif di zip | `in-progress` | Logika di `core-model` dan uji unit ditulis; paket zip 6 file di CI/rilis dibuktikan oleh langkah smoke (`Portable data directory: OK` di `<dir exe>/data/self-check-report.txt`) setelah run CI hijau. |
| Katalog CSL luring & gaya bundel luring | `in-progress` | 10.876 entri di `assets/csl-catalog.json` (2.868 independen + 8.008 dependen ber-`parent`) diindeks untuk pencarian judul offline; 9 berkas `.csl` (APA 7, APA 6, IEEE, Vancouver/NLM 2 varian, Harvard Cite Them Right 12, Chicago 18 author-date, Chicago 18 notes, MLA 9) + 2 locale (`id-ID`, `en-US`) disematkan penuh untuk render luring. Verifikasi render menunggu run CI (`CSL APA: OK` / `CSL IEEE: OK` pada smoke). |
| Build/test/clippy/cargo-deny lulus CI | `in-progress` | Belum ada run CI kode aplikasi yang selesai. Klaim resmi hanya dari GitHub Actions sesuai `MASTER_PROMPT.md` §2.1. |
| Uji visual Field Shading, `Alt+F9`, `Alt+M` pada fokus Word, `Ctrl+Z` di Word Desktop asli | `needs-manual-uat` | Permanen memerlukan PC Windows dengan Microsoft Word Desktop asli — tidak tersedia di runner GitHub gratis. Prosedur: `docs/UAT_CHECKLIST_WINDOWS_WORD.md`. |
| System tray Windows (ikon + menu konteks tray) | `planned` | Belum diimplementasikan di v0.1.0. Tidak ada stub ikon tray kosong yang diklaim selesai. |
| Mini floating toolbar Word (jendela toolbar terpisah di dekat kursor Word) | `planned` | Opsi konfigurasi `mini_floating_toolbar` tersedia dan disimpan di `config.toml`, tetapi jendela toolbar mengambang khusus belum diimplementasikan pada v0.1.0. |
| Installer `setup.exe` | `planned` (opsional) | Opsional NON-BLOCKING menurut `MASTER_PROMPT.md` §7.2; sengaja di-skip pada `v0.1.0` agar rilis portabel utama tidak tertunda. |
| Pengaturan metadata GitHub (description repo) | `planned` (manual) | `PATCH` metadata repo mengembalikan HTTP 403 untuk token integrasi sesi (`docs/BLOCKERS.md` B-02). |

## Catatan Rilis & Branch Sesi
- Seluruh commit & push sesi ini dilakukan di branch `arena/34026829-sitasi-rs`, lalu dibawa ke `main` melalui Pull Request GitHub yang check-nya hijau (sesuai catatan batas sesi di `AGENTS.md`).
- Tag `v0.1.0` dibuat menunjuk commit pada `main` setelah CI di `main` hijau. SHA tag dan URL run `release-windows.yml` dicatat otomatis di body GitHub Release (lewat variabel konteks GitHub Actions) dan ditambahkan ke `docs/PROGRESS.md`/`CHANGELOG.md` melalui PR pembaruan memori setelah rilis terbit.
