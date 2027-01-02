<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/hero-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset=".github/assets/hero-light.svg">
    <img alt="Poster SitasiRS, manajer referensi buat draf yang belum kelar" src=".github/assets/hero-light.svg" width="520">
  </picture>
</p>

<p align="center">
  <a href="https://github.com/akunaiku2-ux/Sitasi-RS/releases">Unduh</a> ·
  <a href="#gimana-cara-kerjanya">Cara kerjanya</a> ·
  <a href="#yang-bisa-dipake">Yang bisa dipake</a> ·
  <a href="#angkanya-ini">Angkanya</a> ·
  <a href="#yang-belum-beres">Yang belum beres</a> ·
  <a href="#cara-pakenya">Cara pakenya</a> ·
  <a href="#mau-bangun-sendiri">Bangun sendiri</a> ·
  <a href="#lisensinya">Lisensinya</a>
</p>

<p align="center">
  <a href="https://github.com/akunaiku2-ux/Sitasi-RS/releases"><img alt="Rilis terbaru" src="https://img.shields.io/github/v/release/akunaiku2-ux/Sitasi-RS?label=rilis&color=1A6454&style=flat-square"></a>
  <a href="https://github.com/akunaiku2-ux/Sitasi-RS/actions/workflows/ci.yml"><img alt="Status CI" src="https://img.shields.io/github/actions/workflow/status/akunaiku2-ux/Sitasi-RS/ci.yml?branch=main&label=CI&color=1A6454&style=flat-square"></a>
  <img alt="Platform Windows 10/11 x64" src="https://img.shields.io/badge/Platform-Windows%2010%2F11%20x64-57606a?style=flat-square">
  <img alt="Rust edition 2024" src="https://img.shields.io/badge/Rust-edition%202024-57606a?style=flat-square">
  <a href="LICENSE-MIT"><img alt="Lisensi MIT atau Apache-2.0" src="https://img.shields.io/badge/Lisensi-MIT%20OR%20Apache--2.0-1A6454?style=flat-square"></a>
</p>

Woi cok, cak lah ko tengok ni.

Ko lagi nulis skripsi, kan? Bagian sitasi yang bikin palak. Baru selesai satu gaya, disuruh ganti gaya lagi. Daftar pustaka udah rapi, terus ada satu jurnal yang ternyata salah tulis dari awal. Palak kali, bah.

Awak pun pernah kena gitu, jadi tau rasanya.

Gausa pusing. Soalnya begini, `Alt+M` di Word, cari referensinya, Enter. Sitasi masuk, kelar. Bukan gambar tempelan, tapi field asli. Disalin ke laptop kawan pun field-nya ikut jalan. Mau ganti gaya, gausa ngulang dari awal, sekali klik.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/divider-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset=".github/assets/divider-light.svg">
    <img alt="Garis pembatas" src=".github/assets/divider-light.svg" width="100%">
  </picture>
</p>

> [!IMPORTANT]
> Satu dulu, jan salah sangka. Yang belum teruji otomatis itu Word Desktop yang beneran kebuka di layar. CI cuma nguji kompilasi COM, protokol field, dan dokumen uji. Jadi statusnya masih `needs-manual-uat`. Daftar periksa manualnya di [docs/UAT_CHECKLIST_WINDOWS_WORD.md](docs/UAT_CHECKLIST_WINDOWS_WORD.md), catatan hasilnya di Issue [#6](https://github.com/akunaiku2-ux/Sitasi-RS/issues/6).

## Gimana cara kerjanya

Jalurnya ada dua. Dari Word, lewat `Alt+M`. Dari berkas, lewat impor. Dua-duanya satu muara, `library.sqlite`. Habis itu hasilnya balik lagi ke halaman Word.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/arch-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset=".github/assets/arch-light.svg">
    <img alt="Poster diagram dua jalur SitasiRS, ketikan dari Microsoft Word dan impor berkas masuk ke library.sqlite, lalu balik ke Word jadi field sitasi" src=".github/assets/arch-light.svg" width="520">
  </picture>
</p>

Jadi gini. Ketik `Alt+M`, sitasinya masuk. Datanya kurang? Dia sendiri yang ngambilin dari PDF sama layanan daring. `csl-engine` nyusun sesuai gaya yang ko pilih, terus dikirim balik ke Word jadi field `ADDIN CSL_CITATION` sama daftar pustaka `ADDIN CSL_BIBLIOGRAPHY`. Tiap perubahan dibungkus `UndoRecord`, jadi salah ketik masih bisa `Ctrl+Z`. Aman lah.

Yang nyimpen itu satu thread latar, namanya `worker`. Ditulisnya satu-satu dalam satu transaksi, indeks FTS5-nya ikut. Makanya jendela nggak ngadat walau ko lagi enak-enak ngetik.

Berkas yang baru masuk diolah `pdf-pipeline`. Teksnya dibaca, DOI sama metadata XMP-nya diambil, nama filenya dirapiin, baru masuk `data/`. Ketikan Word sama berkas impor diperlakukan sama aja, nggak ada yang dibedain.

## Yang bisa dipake

Nih yang bisa dipake. Nggak semuanya kepake di satu skripsi, ya. Tapi kalau butuh, tinggal pake.

| Bidang | Isi |
| --- | --- |
| Pustaka lokal | Koleksi, Smart Folder, tag, catatan, sampah, dan riwayat undo tersimpan dalam satu rumah SQLite dengan indeks FTS5 untuk pencarian sekejap. Tabel pustaka tervirtualisasi untuk koleksi besar. |
| Word | Sisipkan sitasi dan daftar pustaka sebagai field asli yang menempel pada kalimatmu, perbarui gayanya, buat salinan dokumen bersih, impor *Traveling Library* dari `.docx`, dan baca field yang kompatibel dengan Zotero dan Mendeley Desktop. |
| PDF | Pratinjau halaman PDFium, pencarian teks, ekstraksi DOI dan metadata XMP, serta saran nama berkas. PDF disimpan dengan path relatif terhadap root data. |
| Metadata online | Lengkapi dan verifikasi dari Crossref, OpenAlex, DataCite, PubMed, arXiv, Semantic Scholar, Google Books/Open Library, dan halaman OJS. Unduh PDF hanya dari sumber akses terbuka yang legal. |
| Format berkas | Impor dan ekspor BibTeX (`.bib`), RIS (`.ris`), EndNote (`.enw`), PubMed (`.nbib`), JSON (`.json`), dan YAML (`.yml`). Sinkronisasi otomatis berkas BibTeX/YAML tersedia untuk alur LaTeX, Pandoc, dan Typst. |
| Pemeriksaan pustaka | Deteksi duplikat dengan penggabungan, peringatan retraksi dari data Retraction Watch, dan audit dokumen `.docx` yang melaporkan field sitasi yang ditemukan. |
| Antarmuka | Tema Terang, Gelap, dan Kertas Sepia dengan palet *Naskah* di `crates/desktop-ui/src/theme.rs`. Bahasa Indonesia dan English. Baki sistem dengan penjaga satu instans. |

Terus ada auditor. Kasih dia `.docx` lama, dibacanya semua field satu-satu, terus dia ngasih tau mana yang masih idup. Cuma ngitung, nggak ngubah apa pun. Jadi dokumen lama aman, hasilnya juga bisa dicek ulang.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/flow-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset=".github/assets/flow-light.svg">
    <img alt="Poster lima tahap impor berkas sampai tabel pustaka, ada cabang lencana retraksi" src=".github/assets/flow-light.svg" width="520">
  </picture>
</p>

Satu lagi, ini sering kelewat. Ada artikel yang ternyata udah ditarik penerbitnya, tapi masih disitasi. Datanya dari Retraction Watch, terus muncul lencana di pemilih sitasi. Jadi ketahuan sebelum kalimatnya kekirim. Masih sempat diganti.

Ketahuan dari aplikasinya sendiri lebih enak daripada ketahuan penguji sidang, bah.

Gaya sitasi milih sekali aja. Setelah itu `csl-engine` yang pegang, mau APA, IEEE, Vancouver, atau Chicago. Satu dokumen nggak bakal campur-campur.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/vox-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset=".github/assets/vox-light.svg">
    <img alt="Poster empat gaya sitasi, APA, IEEE, Vancouver, dan Chicago, masuk ke csl-engine lalu keluar jadi field ADDIN CSL_CITATION dan ADDIN CSL_BIBLIOGRAPHY" src=".github/assets/vox-light.svg" width="520">
  </picture>
</p>

## Angkanya ini

Isinya angka semua. Semuanya bisa dicek di repo, gausa percaya gitu aja. Kalau ada yang nggak cocok sama yang ko alami, lempar aja ke Issue. Nggak usah sungkan.

| Aspek | Nilai terverifikasi |
| --- | --- |
| Platform | Windows 10/11 x64 (`x86_64-pc-windows-msvc`). CI juga menjalankan pengujian crate inti di Ubuntu. |
| Bahasa dan toolchain | Rust, edition 2024, `rust-version = "1.95"` di `Cargo.toml`, versi workspace `0.13.0`. |
| Penyimpanan | SQLite (`rusqlite`, bundled, FTS5). Penulisan atomik lewat berkas `.tmp` lalu rename. Path PDF relatif, path traversal ditolak. |
| Mode data | `--data-dir <PATH>` menang atas semua mode. Jika `PORTABLE_MODE.txt` ada di samping `.exe`, data berada di `<folder exe>/data/`. Tanpa penanda itu, data berada di `%LOCALAPPDATA%/SitasiRS`. Aplikasi tidak menulis Registry Windows secara otomatis. |
| Jaringan | HTTPS ke API metadata publik dan unduhan PDF akses terbuka. Respons dibatasi ukurannya. Unduhan PDF wajib diawali header `%PDF-`, sehingga halaman login HTML tidak tersimpan sebagai PDF. |
| Rahasia | API key OpenAlex dan Semantic Scholar ditulis terenkripsi DPAPI (`dpapi:<hex>`) di `config.toml` pada Windows. Kunci enkripsinya milik akun Windows yang sedang aktif, jadi berkas hasil salin tidak terbuka di akun atau mesin lain. Berkas `config.toml`, salinan DB migrasi, dan `instance.lock` dibuat `0600` di Unix. |
| Telemetri | Tidak ada. Pencarian di kode sumber tidak menemukan telemetri, analitik, atau pelaporan error pihak ketiga. |
| Word | COM di satu thread STA. Hotkey global hanya bereaksi saat jendela depan adalah `WINWORD.EXE`. Field memakai `wdFieldAddin = 81` (`ADDIN CSL_CITATION`, `ADDIN CSL_BIBLIOGRAPHY`). |
| Kualitas kode | Tanpa `.unwrap()`/`panic!` di jalur berkas, PDF, XML, HTTP, SQL, dan COM menurut aturan `AGENTS.md`. CI menjalankan `cargo fmt --check`, Clippy `-D warnings`, `cargo deny check`, dan pemeriksaan Rust-only. |
| Pelaporan kerentanan | Lihat [SECURITY.md](SECURITY.md). |

Semuanya naro di satu folder. Pustaka, PDF, pengaturan, catatan pemeriksaan, nggak ada yang nyempil di luar. Pindahin foldernya, ikut pindah semua. Gitu aja.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/vault-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset=".github/assets/vault-light.svg">
    <img alt="Poster isi folder data di samping SitasiRS.exe, yaitu library.sqlite, pdfs, csl_styles, retraction_watch, exports, cache, config.toml, logs, dan instance.lock, plus penanda PORTABLE_MODE.txt" src=".github/assets/vault-light.svg" width="520">
  </picture>
</p>

## Yang belum beres

Yang belum beres jangan dibiarin ngumpet. Ini daftarnya, biar ko tau batasnya sebelum mulai.

| Batas | Sejauh mana |
| --- | --- |
| Word Desktop asli | Interaksi visual seperti *Field Shading*, `Alt+F9`, `Alt+M` di atas KeyTip tab *Mailings*, dan `Ctrl+Z` satu tekan masih berstatus `needs-manual-uat`. CI hanya membuktikan kompilasi COM, protokol field, dan pembacaan `.docx` uji. |
| Platform rilis | Biner resmi hanya untuk Windows 10/11 x64 MSVC. Crate inti diuji di Ubuntu, tetapi tidak ada GUI yang dipaketkan untuk Linux maupun macOS. |
| Tanda tangan biner | Belum ada sertifikat code-signing komersial. SmartScreen boleh jadi memperingatkan, dan hash SHA-256 adalah bukti yang bisa kau periksa sendiri. |
| Toolbar mengambang | Opsi `mini_floating_toolbar` sudah tersimpan di `config.toml`, jendelanya belum dibuat. Statusnya `planned`. |
| Data bersama | Satu folder data untuk satu pengguna. Tidak ada sinkronisasi ke awan, tidak ada penyuntingan bersama, dan tidak ada telemetri yang mengintip. |
| Pratinjau PDF | PDFium menempel statis di dalam biner. Unduhan hanya dari sumber akses terbuka yang legal, tanpa menembus halaman login siapa pun. |

## Cara pakenya

Dari nol sampai kepake. Empat langkah, gausa ribet.

Rilisnya bentuknya `.zip` portabel, isi enam berkas datar. Ada `SitasiRS.exe`, `PORTABLE_MODE.txt`, `README_PORTABLE.txt`, `THIRD_PARTY_NOTICES.md`, `LICENSE-MIT`, sama `LICENSE-APACHE`. PDFium nempel di dalam biner, jadi gausa naruh `pdfium.dll` terpisah.

1. Unduh `SitasiRS-v<versi>-windows-x64-portable.zip` sama `SHA256SUMS.txt` dari [GitHub Releases](https://github.com/akunaiku2-ux/Sitasi-RS/releases).
2. Jalanin ini di PowerShell, cocokkan sama isi `SHA256SUMS.txt`.

   ```powershell
   (Get-FileHash ./SitasiRS-v<versi>-windows-x64-portable.zip -Algorithm SHA256).Hash.ToLower()
   Get-Content ./SHA256SUMS.txt
   ```

3. Ekstrak ke folder mana aja. Di drive D boleh, di flashdisk juga boleh.
4. Klik dua kali `SitasiRS.exe`. Folder `data/` dibikin sendiri di sampingnya, soalnya `PORTABLE_MODE.txt` aktif.

Binernya belum ditandatangani sertifikat komersial, makanya SmartScreen bakal protes. Kalau hash-nya udah cocok, klik **More info**, lanjut **Run anyway**. Jangan cemen, tinggal jalan.

Nambah referensi gampang. Tempel DOI, PMID, ISBN, arXiv ID, atau judul ke kolom Tambah Cepat. Bisa juga seret PDF ke jendelanya, atau impor `.bib` dan kawan-kawan lewat menu Berkas.

Habis itu buka Word, tekan `Alt+M`, cari, Enter. Kalau mau aman, cadangkan lewat Berkas lalu Cadangkan Pustaka (JSON). Sekali aja, gausa diulang-ulang.

### Tombol cepat

| Pintasan | Fungsi |
| --- | --- |
| `Alt+M` | Buka pemilih sitasi cepat di Microsoft Word. Dapat diubah di Pengaturan. |
| `Ctrl+F` / `Ctrl+K` | Fokus ke kolom pencarian pustaka |
| `Ctrl+N` | Buka dialog Tambah Cepat |
| `Ctrl+Z` / `Ctrl+Y` | Undo / redo perubahan metadata |
| `Ctrl+,` | Buka Pengaturan |
| `Delete` | Pindahkan referensi terpilih ke Sampah |

## Mau bangun sendiri

Mau bangun sendiri? Silakan. Nggak ada langkah rahasia, perintahnya persis sama dengan yang dipakai CI.

Butuhnya toolchain Rust stabil edition 2024 sama pustaka statis PDFium buat Windows. Versi dan checksum PDFium-nya dikunci di `.github/workflows/release-windows.yml`. `chromium/8196` buat Windows, `chromium/8206` buat pengujian inti di Linux. Taruh pustaka itu di folder `pdfium-lib`, baru jalanin perintah ini dari PowerShell.

```powershell
$env:PDFIUM_STATIC_LIB_PATH = (Resolve-Path .\pdfium-lib).Path
$env:RUSTFLAGS = "-C target-feature=+crt-static"
cargo build --release --package sitasirs-desktop-ui --target x86_64-pc-windows-msvc
.\target\x86_64-pc-windows-msvc\release\SitasiRS.exe --version
.\target\x86_64-pc-windows-msvc\release\SitasiRS.exe --self-check
```

Nggak percaya? Cek sendiri. Ini yang dijalankan CI, persis sama.

```bash
cargo fmt --all -- --check
cargo deny check
cargo run --package verify_rust_only
# Crate inti di Ubuntu
cargo test --workspace --exclude sitasirs-word-bridge-win --exclude sitasirs-desktop-ui
cargo clippy --workspace --exclude sitasirs-word-bridge-win --exclude sitasirs-desktop-ui --all-targets -- -D warnings
# Seluruh workspace di Windows MSVC
cargo test --workspace --target x86_64-pc-windows-msvc
```

Ada beberapa mode lain juga. `--data-dir <folder>` buat nentuin lokasi data. `-V` sama aja dengan `--version`. `--self-check` nulis `self-check-report.txt` tanpa buka jendela.

<details>
<summary>Struktur repositori</summary>

| Crate | Tanggung jawab |
| --- | --- |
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

Dokumen lain ada di [docs/STATE.md](docs/STATE.md), [docs/PROGRESS.md](docs/PROGRESS.md), [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md), [AUDIT_CHECKLIST.md](AUDIT_CHECKLIST.md) buat status tiap temuan audit sekaligus bukti run CI-nya, dan [CHANGELOG.md](CHANGELOG.md). Buat yang mau ngoprek lebih jauh, silakan.

`crates/desktop-ui` dipecah per fitur (`app/`, `views_dialogs/`, `headless_ui_tests/`) supaya nggak ada satu berkas yang jadi ribuan baris. Baki sistem Windows pakai crate `windows` resmi. Nggak ada FFI bikinan sendiri.

</details>

<details>
<summary>Kontribusi dan pengembangan</summary>

Mau ngirim perubahan? Baca dulu [CONTRIBUTING.md](CONTRIBUTING.md) sama [AGENTS.md](AGENTS.md). Isi `AGENTS.md` itu aturan wajib buat siapa pun yang ngedit repo ini, termasuk agen. Kalau perubahanmu ngubah perilaku, arsitektur, perintah build, atau posisi keamanan, `README.md` wajib ikut di PR yang sama. Aturan lengkapnya ada di `.agents/skills/repo-readme/SKILL.md`.

Kelen yang ngoprek repo ini, jaga suaranya. Jan dibalikin ke bahasa kaku. Udah, gitu aja.

</details>

<details>
<summary>Pertanyaan umum dan batasan jujur</summary>

**Word asli udah teruji otomatis?**
Belum, jangan berharap dulu. CI cuma ngecek antarmuka headless, protokol field, dan dokumen uji. Yang visual di Word Desktop masih UAT manual. Daftar periksanya di `docs/UAT_CHECKLIST_WINDOWS_WORD.md`, catatannya di Issue #6.

**Aplikasinya ngirim data ke internet?**
Cuma ke API metadata publik yang diminta, plus unduhan PDF akses terbuka. Telemetri nggak ada sama sekali. Datamu di laptop sendiri, nggak ada yang ngintip dari balik layar.

**Kenapa SmartScreen ngasih peringatan?**
Karena binernya belum disertifikasi. Cek SHA-256 dulu. Cocok? Lanjut pakai aja.

**Boleh nggak dibangun di luar Windows?**
Crate intinya bisa dites di Linux, CI juga gitu. Tapi antarmuka desktop dan jembatan Word ya buat Windows MSVC.

**Hotkey apa aja yang ada?**
`Alt+M` sebagai bawaan. Terus ada `Alt+Shift+M`, `Ctrl+Shift+M`, dan `F9` yang bisa dipilih di Pengaturan. Hotkey-nya cuma aktif kalau jendela paling depan itu `WINWORD.EXE`. Selain itu diterusin utuh ke aplikasi lain.

</details>

## Lisensinya

Lisensinya ganda, [MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE). Pihak ketiga ikut dicatat. PDFium BSD-3-Clause, gaya CSL CC BY-SA 3.0, font JetBrains Mono OFL-1.1, dan SQLite domain publik. Pemberitahuan lengkapnya di [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

Udah, segitu dulu. Silakan dicoba. Kalau nanti ada yang nanya angkanya dari mana, tinggal tunjuk sitasinya. Gampang kan?
