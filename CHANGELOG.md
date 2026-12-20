# Changelog

Semua perubahan mencolok dicatat di file ini, mengikuti prinsip [Keep a Changelog](https://keepachangelog.com/id/1.1.0/) dengan penomoran versi proyek.

## [Unreleased]

### Added
- Menetapkan fondasi dokumen tata kelola dan Single Source of Truth proyek (`docs/MASTER_PROMPT.md`) beserta sistem memori hidup `AGENTS.md`, `docs/ARCHITECTURE.md`, `docs/STATE.md`, `docs/PROGRESS.md`, `docs/DECISIONS.md` (ADR-0001..0009), `docs/BLOCKERS.md`, `docs/RESEARCH_LOG.md`, `docs/UAT_CHECKLIST_WINDOWS_WORD.md`, `SECURITY.md`, `CONTRIBUTING.md`, dan `README.md`.
- Menetapkan lisensi ganda **`MIT OR Apache-2.0`** dengan `LICENSE-MIT` dan `LICENSE-APACHE` teks standar utuh (menggantikan `LICENSE` GPL-3.0 awal yang berasal dari template repo).

### Security
- Menetapkan `.gitignore` yang memblokir direktori data lokal (`data/`), `config.toml` lokal, basis data SQLite pribadi, log, token/berkas `.env`, serta seluruh artefak hasil build (`*.exe`, `*.dll`, `*.zip`, `*.msi`) agar tidak masuk ke pohon Git.

## [0.1.0] — Belum dirilis
Fitur dan bukti CI/rilis aktual untuk rilis pertama akan dicatat di sini dan di halaman GitHub Releases hanya setelah seluruh check wajib lulus dan artefak zip portabel serta `SHA256SUMS.txt` benar-benar tersedia di GitHub Releases.
