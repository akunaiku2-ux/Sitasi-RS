# STATE — Status Real-Time SitasiRS

Terakhir diperbarui: **2026-12-20** — Commit #1 (Bootstrap Memory & Tata Kelola, Phase 0).

Legenda wajib (`docs/MASTER_PROMPT.md` §2.3): `implemented` / `partial` / `in-progress` / `planned` / `needs-manual-uat`.
Status khusus penerimaan manual Word dapat berupa pasangan penjelas `implemented (protocol tests) / needs-manual-uat (Word asli)` untuk menunjukkan bagian mana yang terbukti otomatis dan bagian mana yang belum dapat diuji CI.

## Ringkasan Fase

| Fase | Issue GitHub | Cakupan | Status | Bukti SHA / Run CI |
|---|---|---|---|---|
| Phase 0 | [#1](https://github.com/akunaiku2-ux/Sitasi-RS/issues/1) | Audit, riset, bootstrap memori, lisensi `MIT OR Apache-2.0`, gate repo awal | `in-progress` | Commit #1 dibuat pada branch sesi; `ci.yml` awal dikirim pada komit kode bootstrap agar job tidak dijalankan di workspace kosong. |
| Phase 1 | [#2](https://github.com/akunaiku2-ux/Sitasi-RS/issues/2) | Workspace, `core-model` (portable), `storage` (SQLite WAL+FTS5, koleksi/tag/smart folder/catatan/trash/undo/backup), `id-norm`, `verify_rust_only` | `planned` | — |
| Phase 2 | [#3](https://github.com/akunaiku2-ux/Sitasi-RS/issues/3) | `formats` (7 format lossless + migrasi Zotero/Mendeley) & `net-lookup` (API metadata, OJS meta, OA, rate limiter, mock HTTP) | `planned` | — |
| Phase 3 | [#4](https://github.com/akunaiku2-ux/Sitasi-RS/issues/4) | `pdf-pipeline` (PDFium, multi-stage skor, scan detect, thumbnail, rename `MAX_PATH`) | `planned` | — |
| Phase 4 | [#5](https://github.com/akunaiku2-ux/Sitasi-RS/issues/5) | `csl-engine`, `word-protocol` (+ `.docx` audit/clean), `auditor` | `planned` | — |
| Phase 5 | [#6](https://github.com/akunaiku2-ux/Sitasi-RS/issues/6) | `word-bridge-win` COM STA, UndoRecord RAII, UIPI, hotkey `Alt+M` kontekstual | `planned` | — |
| Phase 6 | [#7](https://github.com/akunaiku2-ux/Sitasi-RS/issues/7) | `desktop-ui` 3-panel anti-slop, Verify side-by-side, Quick Picker, PDF Reader, Merge, Audit, Settings, Tray, `--self-check` | `planned` | — |
| Phase 7 | [#8](https://github.com/akunaiku2-ux/Sitasi-RS/issues/8) | Hardening, audit akhir & GitHub Release `v0.1.0` (`SitasiRS-v0.1.0-windows-x64-portable.zip` + `SHA256SUMS.txt`) | `planned` | — |

## Detail Fitur Individu (Ringkasan)

| Area | Status | Keterangan jujur |
|---|---|---|
| Master Prompt utuh tersimpan di `docs/MASTER_PROMPT.md` | `implemented` | Ditulis utuh pada Commit #1; diverifikasi 10 bagian utama dan panjang byte. |
| Berkas tata kelola, lisensi MIT/Apache standar, `.gitignore`, `.editorconfig` | `implemented` | Ada pada Commit #1. `LICENSE` GPL-3.0 template awal dihapus. |
| `concurrency` + runner gratis CI (`ci.yml` & `release-windows.yml`) | `planned` | Belum ditambahkan sampai workspace Rust valid ada agar tidak memicu kegagalan palsu pada repo tanpa `Cargo.toml`. |
| Pengaturan metadata GitHub (description "CAPE WOK PAKE MENDLEY") | `planned` (manual) | API PATCH repo mengembalikan HTTP 403 untuk token integrasi sesi (`docs/BLOCKERS.md` B-02); berkas SPDX sudah disiapkan. |
| Build/test lulus CI (`fmt`, `clippy`, `test` Ubuntu & Windows, `deny`, `verify_rust_only`, `--self-check`) | `planned` | Belum ada run CI kode aplikasi. Tidak ada klaim lulus. |
| Fitur aplikasi user-facing (perpustakaan, PDF, CSL, Word, UI) | `planned` | Semua fitur §5 belum diimplementasikan pada titik Commit #1 ini; akan ditandai satu per satu ketika benar-benar ditulis dan lolos CI. |
| Uji visual Field Shading, `Alt+F9`, `Alt+M` pada fokus Word, `Ctrl+Z` di Word asli | `needs-manual-uat` | Permanen memerlukan PC Windows dengan Microsoft Word Desktop asli (`docs/UAT_CHECKLIST_WINDOWS_WORD.md`). |

## Catatan Rilis & Branch Sesi
- Branch kerja sesi ini adalah `arena/34026829-sitasi-rs` (bukan `main`). Commit dan push selama sesi ini hanya dilakukan pada branch itu. Pull Request menuju `main` dibuka/diperbarui dari branch ini. Rilis tag `v0.1.0` hanya akan dibuat menunjuk commit yang telah lulus CI hijau pada branch ini, dan SHA + URL run dirinci di release notes dan `docs/PROGRESS.md`.
