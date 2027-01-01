<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/hero-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset=".github/assets/hero-light.svg">
    <img alt="SitasiRS. Manajer referensi untuk draf yang belum selesai." src=".github/assets/hero-light.svg" width="100%">
  </picture>
</p>

<p align="center">
  <a href="https://github.com/akunaiku2-ux/Sitasi-RS/releases">Unduh</a> ·
  <a href="#arsitektur">Arsitektur</a> ·
  <a href="#kemampuan">Kemampuan</a> ·
  <a href="#mulai-menggunakan">Mulai</a> ·
  <a href="#membangun-dari-sumber">Bangun dari sumber</a> ·
  <a href="#lisensi-dan-atribusi">Lisensi</a>
</p>

<p align="center">
  <a href="https://github.com/akunaiku2-ux/Sitasi-RS/releases"><img alt="Rilis terbaru" src="https://img.shields.io/github/v/release/akunaiku2-ux/Sitasi-RS?label=rilis&color=1A6454&style=flat-square"></a>
  <a href="https://github.com/akunaiku2-ux/Sitasi-RS/actions/workflows/ci.yml"><img alt="Status CI" src="https://img.shields.io/github/actions/workflow/status/akunaiku2-ux/Sitasi-RS/ci.yml?branch=main&label=CI&color=1A6454&style=flat-square"></a>
  <img alt="Platform Windows 10/11 x64" src="https://img.shields.io/badge/Platform-Windows%2010%2F11%20x64-57606a?style=flat-square">
  <img alt="Rust edition 2024" src="https://img.shields.io/badge/Rust-edition%202024-57606a?style=flat-square">
  <a href="LICENSE-MIT"><img alt="Lisensi MIT atau Apache-2.0" src="https://img.shields.io/badge/Lisensi-MIT%20OR%20Apache--2.0-1A6454?style=flat-square"></a>
</p>

Aku menulis SitasiRS dari satu kegelisahan kecil yang berulang tiap semester. Kamu menulis dua halaman dengan tenang, lalu berhenti karena satu artikel yang kemarin kamu baca entah hilang dari ingatan. DOI-nya ada di folder unduhan. Judulnya tertukar dengan artikel sebelah. Drafnya menunggu, daftar pustakanya masih kosong.

Jadi SitasiRS tinggal di folder yang sama denganmu. Referensi, koleksi, dan PDF tersimpan di `data/` di samping `SitasiRS.exe`, boleh kamu bawa pulang memakai flashdisk. Tidak ada server SitasiRS, jadi tidak ada tempat ingatanmu menitipkan diri. Saat kamu menekan `Alt+M` di Word, ia datang membawa catatan itu, menyisipkannya sebagai field asli di tengah kalimatmu, lalu diam lagi. Field itu ikut berpindah saat dokumenmu disalin ke laptop lain, karena data sitasi tinggal di dalam fieldnya sendiri.

Aku tidak berjanji aplikasi ini menyelesaikan skripsimu. Ia hanya menjaga hal-hal kecil yang biasanya tercecer, supaya kamu bisa kembali menulis.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/divider-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset=".github/assets/divider-light.svg">
    <img alt="Garis pembatas" src=".github/assets/divider-light.svg" width="100%">
  </picture>
</p>

> [!IMPORTANT]
> Ada satu hal yang perlu aku akui dengan jujur. Interaksi dengan Microsoft Word Desktop yang sedang terbuka belum teruji otomatis. CI menguji kompilasi COM, protokol field, dan dokumen uji, bukan Word yang sedang berjalan di layarmu. Bagian itu berstatus `needs-manual-uat`. Langkah pemeriksaannya kutulis rapi di [docs/UAT_CHECKLIST_WINDOWS_WORD.md](docs/UAT_CHECKLIST_WINDOWS_WORD.md), dan catatannya hidup di Issue [#6](https://github.com/akunaiku2-ux/Sitasi-RS/issues/6).

## Arsitektur

*Garis-garis folio ini adalah jalan pulang setiap sitasi, dari pintasan kecil di Word sampai kembali tertera di halamanmu.*

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/arch-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset=".github/assets/arch-light.svg">
    <img alt="Diagram alur data SitasiRS dari Word sampai penyimpanan" src=".github/assets/arch-light.svg" width="100%">
  </picture>
</p>

Pintasan `Alt+M` masuk lewat jembatan COM bertumpuk STA, diteruskan ke antarmuka desktop, lalu disimpan di SQLite. Metadata dari PDF dan layanan online melengkapi catatan. Mesin CSL memformat sitasi, hasilnya kembali ke Word sebagai field `ADDIN CSL_CITATION` dan daftar pustaka `ADDIN CSL_BIBLIOGRAPHY`. Setiap modifikasi dokumen dibungkus `UndoRecord`, jadi ketikan yang keliru selalu bisa ditarik kembali.

## Kemampuan

*Yang dijaga SitasiRS bukan hal besar. Hal kecil yang tercecer itulah yang biasanya membuat draf berhenti di tengah jalan.*

| Bidang | Isi |
| :--- | :--- |
| Pustaka lokal | Koleksi, Smart Folder, tag, catatan, sampah, dan riwayat undo. Pencarian memakai indeks FTS5 di SQLite. Tabel pustaka tervirtualisasi untuk koleksi besar. |
| Word | Sisipkan sitasi dan daftar pustaka sebagai field asli, perbarui gaya, buat salinan dokumen bersih, impor *Traveling Library* dari `.docx`, dan baca field yang kompatibel dengan Zotero dan Mendeley Desktop. |
| PDF | Pratinjau halaman PDFium, pencarian teks, ekstraksi DOI dan metadata XMP, serta saran nama berkas. PDF disimpan dengan path relatif terhadap root data. |
| Metadata online | Lengkapi dan verifikasi dari Crossref, OpenAlex, DataCite, PubMed, arXiv, Semantic Scholar, Google Books/Open Library, dan halaman OJS. Unduh PDF hanya dari sumber akses terbuka yang legal. |
| Format berkas | Impor dan ekspor BibTeX (`.bib`), RIS (`.ris`), EndNote (`.enw`), PubMed (`.nbib`), JSON (`.json`), dan YAML (`.yml`). Sinkronisasi otomatis berkas BibTeX/YAML tersedia untuk alur LaTeX, Pandoc, dan Typst. |
| Pemeriksaan pustaka | Deteksi duplikat dengan penggabungan, peringatan retraksi dari data Retraction Watch, dan audit dokumen `.docx` yang melaporkan field sitasi yang ditemukan. |
| Antarmuka | Tema Terang, Gelap, dan Kertas Sepia (palet *Naskah* di `crates/desktop-ui/src/theme.rs`). Bahasa Indonesia dan English. Baki sistem dengan penjaga satu instans. |

Kadang kamu perlu tahu apakah dokumen lamamu masih menyebut sumber yang hidup. Auditor menyusuri `.docx` halaman demi halaman, membaca fieldnya, lalu melaporkan berapa yang masih tertera.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/flow-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset=".github/assets/flow-light.svg">
    <img alt="Diagram alur audit dokumen docx" src=".github/assets/flow-light.svg" width="100%">
  </picture>
</p>

Dan bila ada artikel yang ternyata sudah ditarik penerbitnya, SitasiRS mengatakannya pelan lewat lencana retraksi, juga di pemilih sitasi. Lebih baik mendengarnya dari aplikasi sendiri daripada dari penguji sidang.

## Spesifikasi dan posisi keamanan

*Bagian ini kutulis dingin dan apa adanya. Kepercayaanmu layak mendapat angka, bukan janji.*

| Aspek | Nilai terverifikasi |
| :--- | :--- |
| Platform | Windows 10/11 x64 (`x86_64-pc-windows-msvc`). CI juga menjalankan pengujian crate inti di Ubuntu. |
| Bahasa dan toolchain | Rust, edition 2024, `rust-version = "1.95"` di `Cargo.toml`. |
| Penyimpanan | SQLite (`rusqlite`, bundled, FTS5). Penulisan atomik lewat berkas `.tmp` lalu rename. Path PDF relatif, path traversal ditolak. |
| Mode data | `--data-dir <PATH>` menang atas semua mode. Jika `PORTABLE_MODE.txt` ada di samping `.exe`, data berada di `<folder exe>/data/`. Tanpa penanda itu, data berada di `%LOCALAPPDATA%/SitasiRS`. Aplikasi tidak menulis Registry Windows secara otomatis. |
| Jaringan | HTTPS ke API metadata publik dan unduhan PDF akses terbuka. Respons dibatasi ukurannya. Unduhan PDF wajib diawali header `%PDF-`, sehingga halaman login HTML tidak tersimpan sebagai PDF. |
| Telemetri | Tidak ada. Pencarian di kode sumber tidak menemukan telemetri, analitik, atau pelaporan error pihak ketiga. |
| Word | COM di satu thread STA. Hotkey global hanya bereaksi saat jendela depan adalah `WINWORD.EXE`. Field memakai `wdFieldAddin = 81` (`ADDIN CSL_CITATION`, `ADDIN CSL_BIBLIOGRAPHY`). |
| Kualitas kode | Tanpa `.unwrap()`/`panic!` di jalur berkas, PDF, XML, HTTP, SQL, dan COM menurut aturan `AGENTS.md`. CI menjalankan `cargo fmt --check`, Clippy `-D warnings`, `cargo deny check`, dan pemeriksaan Rust-only. |
| Pelaporan kerentanan | Lihat [SECURITY.md](SECURITY.md). |

## Mulai menggunakan

*Kalau kamu baru sampai sini larut malam, bagian ini cukup dibaca sekali. Sisanya bisa menyusul besok.*

Rilis didistribusikan sebagai arsip portabel `.zip` berisi enam berkas datar: `SitasiRS.exe`, `PORTABLE_MODE.txt`, `README_PORTABLE.txt`, `THIRD_PARTY_NOTICES.md`, `LICENSE-MIT`, dan `LICENSE-APACHE`. PDFium tertaut statis, jadi tidak ada `pdfium.dll` terpisah.

1. Unduh `SitasiRS-v<versi>-windows-x64-portable.zip` dan `SHA256SUMS.txt` dari [GitHub Releases](https://github.com/akunaiku2-ux/Sitasi-RS/releases).
2. Verifikasi hash di PowerShell, lalu samakan dengan isi `SHA256SUMS.txt`:

   ```powershell
   (Get-FileHash ./SitasiRS-v<versi>-windows-x64-portable.zip -Algorithm SHA256).Hash.ToLower()
   Get-Content ./SHA256SUMS.txt
   ```

3. Ekstrak seluruh isi arsip ke satu folder, misalnya `D:/SitasiRS` atau flashdisk USB.
4. Klik dua kali `SitasiRS.exe`. Folder `data/` dibuat di sampingnya karena `PORTABLE_MODE.txt` aktif.

Biner rilis tidak memakai sertifikat code-signing komersial. SmartScreen mungkin menampilkan peringatan. Setelah hash terverifikasi cocok, pilih **More info**, lalu **Run anyway**.

Alur kerja harian: tambah referensi lewat kolom Tambah Cepat (DOI, PMID, ISBN, arXiv ID, atau judul), seret dan letakkan PDF ke jendela aplikasi, atau impor berkas bibliografi dari menu Berkas. Di Word, letakkan kursor lalu tekan `Alt+M`, cari referensi, dan tekan Enter. Cadangkan pustaka lewat Berkas, lalu Cadangkan Pustaka (JSON).

### Pintasan keyboard

| Pintasan | Fungsi |
| :--- | :--- |
| `Alt+M` | Buka pemilih sitasi cepat di Microsoft Word. Dapat diubah di Pengaturan. |
| `Ctrl+F` / `Ctrl+K` | Fokus ke kolom pencarian pustaka |
| `Ctrl+N` | Buka dialog Tambah Cepat |
| `Ctrl+Z` / `Ctrl+Y` | Undo / redo perubahan metadata |
| `Ctrl+,` | Buka Pengaturan |
| `Delete` | Pindahkan referensi terpilih ke Sampah |

## Membangun dari sumber

*Untuk kamu yang ingin memeriksa sendiri dapurnya, atau sekadar tidak percaya begitu saja. Keduanya alasan yang baik.*

Persyaratan: toolchain Rust stabil (edition 2024) dan, untuk build Windows, pustaka statis PDFium terpin. Versi dan checksum PDFium dikunci di `.github/workflows/release-windows.yml` (`chromium/8196` untuk Windows, `chromium/8206` untuk pengujian inti Linux).

Windows (PowerShell), sama seperti workflow rilis:

```powershell
$env:PDFIUM_STATIC_LIB_PATH = "C:\path\ke\folder-pdfium-lib"
$env:RUSTFLAGS = "-C target-feature=+crt-static"
cargo build --release --package sitasirs-desktop-ui --target x86_64-pc-windows-msvc
.\target\x86_64-pc-windows-msvc\release\SitasiRS.exe --version
.\target\x86_64-pc-windows-msvc\release\SitasiRS.exe --self-check
```

Perintah pemeriksaan yang sama dengan CI:

```bash
cargo fmt --all -- --check
cargo deny check
cargo run --package verify_rust_only
# Crate inti di Ubuntu:
cargo test --workspace --exclude sitasirs-word-bridge-win --exclude sitasirs-desktop-ui
cargo clippy --workspace --exclude sitasirs-word-bridge-win --exclude sitasirs-desktop-ui --all-targets -- -D warnings
# Seluruh workspace di Windows MSVC:
cargo test --workspace --target x86_64-pc-windows-msvc
```

Mode perintah lain biner: `--data-dir <folder>` untuk memilih root data, `-V` sama dengan `--version`, dan `--self-check` menulis `self-check-report.txt` tanpa membuka jendela.

<details>
<summary>Struktur repositori</summary>

| Crate | Tanggung jawab |
| :--- | :--- |
| `crates/core-model` | Model data, konfigurasi, resolusi folder portabel, logger, penjaga satu instans |
| `crates/storage` | SQLite, indeks FTS5, koleksi, undo, dan impor PDF |
| `crates/id-norm` | Normalisasi DOI, ISBN, ISSN, PMID, arXiv, dan nama penulis |
| `crates/formats` | Parser dan serializer BibTeX, RIS, EndNote, PubMed, JSON, dan YAML |
| `crates/net-lookup` | Klien API metadata resmi dan unduhan PDF akses terbuka |
| `crates/pdf-pipeline` | Teks, metadata XMP, anotasi DOI, dan render halaman PDFium |
| `crates/csl-engine` | Pemformatan gaya sitasi dan daftar pustaka (APA, IEEE, Vancouver, Chicago) |
| `crates/word-protocol` | Protokol field Word dan Traveling Library |
| `crates/word-bridge-win` | Jembatan COM STA dan hotkey kontekstual Windows |
| `crates/auditor` | Pemeriksaan dokumen `.docx`, duplikat, dan retraksi |
| `crates/desktop-ui` | Aplikasi `SitasiRS.exe`, antarmuka egui, baki sistem, dan CLI |
| `tools/verify_rust_only` | Pemeriksaan repositori tetap Rust saja |

Dokumen pendukung: [docs/STATE.md](docs/STATE.md), [docs/PROGRESS.md](docs/PROGRESS.md), [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md), dan [CHANGELOG.md](CHANGELOG.md).

</details>

<details>
<summary>Kontribusi dan pengembangan</summary>

Baca [CONTRIBUTING.md](CONTRIBUTING.md) dan [AGENTS.md](AGENTS.md) sebelum mengirim perubahan. `AGENTS.md` adalah aturan wajib untuk semua agen atau kontributor yang mengedit repo ini. Isi yang mengubah perilaku terdokumentasi, arsitektur, perintah build, atau posisi keamanan wajib memperbarui `README.md` pada PR yang sama. Kriteria lengkapnya ada di `.agents/skills/repo-readme/SKILL.md`, termasuk sidik jari suara repo ini. Tolong jaga suaranya tetap hidup saat kamu memperbaruinya.

</details>

<details>
<summary>Pertanyaan umum dan batasan jujur</summary>

**Apakah Word asli sudah diuji otomatis?**
Belum. CI menjalankan pengujian headless atas antarmuka, protokol field, dan dokumen uji. Pengujian visual di Word Desktop yang terbuka adalah UAT manual sesuai `docs/UAT_CHECKLIST_WINDOWS_WORD.md` (Issue #6).

**Apakah aplikasi mengirim data ke internet?**
Hanya ke API metadata publik yang kamu minta untuk verifikasi dan unduhan PDF akses terbuka. Tidak ada telemetri.

**Mengapa SmartScreen memperingatkan aplikasi?**
Biner gratis ini tidak memakai sertifikat code-signing komersial. Verifikasi SHA-256 dulu, baru pilih Run anyway.

**Bolehkah membangun di luar Windows?**
Crate inti dapat diuji di Linux seperti pada CI. Antarmuka desktop dan jembatan Word menargetkan Windows MSVC.

</details>

## Lisensi dan atribusi

SitasiRS dilisensikan secara ganda di bawah [MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE). Pemberitahuan lengkap untuk komponen pihak ketiga, termasuk PDFium (BSD-3-Clause), gaya CSL (CC BY-SA 3.0), font JetBrains Mono (OFL-1.1), dan SQLite (domain publik), ada di [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

*Selamat menulis. Drafmu jauh lebih dekat selesai daripada yang terasa malam ini.*
