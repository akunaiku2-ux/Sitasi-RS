<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/hero-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset=".github/assets/hero-light.svg">
    <img alt="Poster SitasiRS, manajer referensi buat draf yang belum kelar" src=".github/assets/hero-light.svg" width="520">
  </picture>
</p>

<p align="center">
  <a href="https://github.com/akunaiku2-ux/Sitasi-RS/releases">Unduh</a> ·
  <a href="#arsitektur">Arsitektur</a> ·
  <a href="#kemampuan">Kemampuan</a> ·
  <a href="#spesifikasi-dan-posisi-keamanan">Spesifikasi</a> ·
  <a href="#batas-yang-diakui">Batas</a> ·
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

Jam sebelas lewat, draf masih separuh jalan. Dua halaman beres sejak sore, lalu satu artikel yang kemarin penting kali mendadak lenyap dari ingatan. Judulnya kembar empat, DOI-nya tenggelam di antara tumpukan unduhan. Kursor berkedip seenaknya di ujung kalimat yang menggantung, nunggu orang yang mulai lupa sumbernya sendiri.

SitasiRS memang dibuat buat malam-malam begitu. Tinggal satu folder bareng naskahmu, semua catatan masuk `data/` di samping `SitasiRS.exe`, dan ikut pindah ke flashdisk kapan pun kau mau. Tak ada server yang menampung ingatanmu, tak ada akun yang harus dibikin dulu. Aman lah.

Tekan `Alt+M` di Word, dia muncul bawa daftar yang tepat. Pilih satu, sitasi masuk jadi field asli di tengah kalimatmu. Field itu bukan gambar tempelan, dia bagian dari dokumen, ikut pindah waktu naskah disalin ke laptop lain, dan masih kebaca Word bertahun kemudian. Tak usah ribet.

Skripsi tetap kau tulis sendiri sampai titik terakhir. SitasiRS cuma ngerapihin serpihan yang biasanya tercecer di meja, biar pikiranmu balik ke kalimat yang emang penting.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/divider-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset=".github/assets/divider-light.svg">
    <img alt="Garis pembatas" src=".github/assets/divider-light.svg" width="100%">
  </picture>
</p>

> [!IMPORTANT]
> Satu hal perlu dikatakan terang-terangan dulu biar tak salah sangka. Interaksi sama Microsoft Word Desktop yang lagi kebuka belum teruji otomatis. CI cuma nguji kompilasi COM, protokol field, dan dokumen uji, bukan Word yang lagi hidup di layarmu. Statusnya masih `needs-manual-uat`. Langkah pemeriksaannya ada di [docs/UAT_CHECKLIST_WINDOWS_WORD.md](docs/UAT_CHECKLIST_WINDOWS_WORD.md) dan catatannya nongkrong di Issue [#6](https://github.com/akunaiku2-ux/Sitasi-RS/issues/6).

## Arsitektur

*Ikuti garis folio itu pulang. Tiap sitasi berangkat dari satu pintasan kecil di Word, lalu balik terpampang di halaman sebagai bagian dari kalimatmu sendiri. Diagram dan kartunya dibikin poster, jadi tetap kebaca utuh di layar HP maupun laptop.*

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/arch-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset=".github/assets/arch-light.svg">
    <img alt="Poster diagram dua jalur SitasiRS, ketikan dari Microsoft Word dan impor berkas masuk ke library.sqlite, lalu balik ke Word jadi field sitasi" src=".github/assets/arch-light.svg" width="520">
  </picture>
</p>

`Alt+M` masuk lewat jembatan COM bertumpuk STA, mampir sebentar di antarmuka desktop, lalu duduk manis di SQLite. Metadata dari PDF dan layanan daring nambal catatan yang tadinya pincang. Mesin CSL ngerapihin sitasi jadi gaya yang kau pilih, lalu hasilnya balik ke Word sebagai field `ADDIN CSL_CITATION` dan daftar pustaka `ADDIN CSL_BIBLIOGRAPHY`. Semua perubahan dokumen dibungkus `UndoRecord`, jadi ketikan yang keliru masih punya jalan pulang.

Di lantai bawah, `worker` ngambil alih kerjaan berat. Satu thread latar nyimpen baris demi baris dalam satu transaksi, sekalian update indeks pencariannya di transaksi yang sama, dan tak pernah bikin jendela ngadat pas kau lagi ngetik. Berkas yang baru diunduh turun lewat `pdf-pipeline` buat dibaca teksnya, diambil DOI dan metadata XMP-nya, lalu dirapikan namanya sebelum mendarat di `data/`. Dua-duanya masuk ke mulut yang sama, satu thread yang nyimpen pelan-pelan dan tak pernah protes jam berapa sekarang.

## Kemampuan

*Benda-benda kecil inilah yang pelan-pelan nentuin drafmu lanjut atau mandek di tengah paragraf.*

| Bidang | Isi |
| --- | --- |
| Pustaka lokal | Koleksi, Smart Folder, tag, catatan, sampah, dan riwayat undo tersimpan dalam satu rumah SQLite dengan indeks FTS5 untuk pencarian sekejap. Tabel pustaka tervirtualisasi untuk koleksi besar. |
| Word | Sisipkan sitasi dan daftar pustaka sebagai field asli yang menempel pada kalimatmu, perbarui gayanya, buat salinan dokumen bersih, impor *Traveling Library* dari `.docx`, dan baca field yang kompatibel dengan Zotero dan Mendeley Desktop. |
| PDF | Pratinjau halaman PDFium, pencarian teks, ekstraksi DOI dan metadata XMP, serta saran nama berkas. PDF disimpan dengan path relatif terhadap root data. |
| Metadata online | Lengkapi dan verifikasi dari Crossref, OpenAlex, DataCite, PubMed, arXiv, Semantic Scholar, Google Books/Open Library, dan halaman OJS. Unduh PDF hanya dari sumber akses terbuka yang legal. |
| Format berkas | Impor dan ekspor BibTeX (`.bib`), RIS (`.ris`), EndNote (`.enw`), PubMed (`.nbib`), JSON (`.json`), dan YAML (`.yml`). Sinkronisasi otomatis berkas BibTeX/YAML tersedia untuk alur LaTeX, Pandoc, dan Typst. |
| Pemeriksaan pustaka | Deteksi duplikat dengan penggabungan, peringatan retraksi dari data Retraction Watch, dan audit dokumen `.docx` yang melaporkan field sitasi yang ditemukan. |
| Antarmuka | Tema Terang, Gelap, dan Kertas Sepia dengan palet *Naskah* di `crates/desktop-ui/src/theme.rs`. Bahasa Indonesia dan English. Baki sistem dengan penjaga satu instans. |

Suatu sore kau buka lagi dokumen lama, lalu tanya dalam hati apakah semua rujukannya masih idup. Auditor nyusurin `.docx` halaman demi halaman, baca field satu per satu, lalu laporin berapa yang masih terpampang. Tak ada yang diubahnya, dia cuma ngitung. Dokumen setua itu pantas diperiksa tanpa dilukai.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/flow-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset=".github/assets/flow-light.svg">
    <img alt="Poster lima tahap impor berkas sampai tabel pustaka, ada cabang lencana retraksi" src=".github/assets/flow-light.svg" width="520">
  </picture>
</p>

Ada juga kabar yang tak enak didengar. Artikel yang kau sayangi ternyata udah ditarik penerbitnya. SitasiRS nyampeinnya pelan lewat lencana retraksi, termasuk di dalam pemilih sitasi, di tempat kau masih bisa nukar sebelum kalimat itu kelar. Kabar pahit dari aplikasi sendiri jelas lebih enak daripada denger dari penguji sidang.

*Gaya sitasi cukup dipilih sekali. Setelah itu mesin CSL yang jaga bentuknya tetap sama di tiap kalimat, dari paragraf pertama sampai lampiran.*

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/vox-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset=".github/assets/vox-light.svg">
    <img alt="Poster empat gaya sitasi, APA, IEEE, Vancouver, dan Chicago, masuk ke csl-engine lalu keluar jadi field ADDIN CSL_CITATION dan ADDIN CSL_BIBLIOGRAPHY" src=".github/assets/vox-light.svg" width="520">
  </picture>
</p>

## Spesifikasi dan posisi keamanan

*Bagian ini sengaja ditulis dingin. Percaya itu tumbuh dari angka yang bisa kau periksa sendiri, bukan dari janji manis.*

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

*Satu folder kecil sudah cukup. Di dalamnya ada pustaka, PDF, pengaturan, dan catatan pemeriksaan, semuanya ikut pindah bareng binernya.*

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/vault-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset=".github/assets/vault-light.svg">
    <img alt="Poster isi folder data di samping SitasiRS.exe, yaitu library.sqlite, pdfs, csl_styles, retraction_watch, exports, cache, config.toml, logs, dan instance.lock, plus penanda PORTABLE_MODE.txt" src=".github/assets/vault-light.svg" width="520">
  </picture>
</p>

## Batas yang diakui

*Tiap alat punya pinggiran. Bagian ini nyebut pinggirannya lebih dulu, biar kau tak nemuin sendiri di malam yang salah.*

| Batas | Sejauh mana |
| --- | --- |
| Word Desktop asli | Interaksi visual seperti *Field Shading*, `Alt+F9`, `Alt+M` di atas KeyTip tab *Mailings*, dan `Ctrl+Z` satu tekan masih berstatus `needs-manual-uat`. CI hanya membuktikan kompilasi COM, protokol field, dan pembacaan `.docx` uji. |
| Platform rilis | Biner resmi hanya untuk Windows 10/11 x64 MSVC. Crate inti diuji di Ubuntu, tetapi tidak ada GUI yang dipaketkan untuk Linux maupun macOS. |
| Tanda tangan biner | Belum ada sertifikat code-signing komersial. SmartScreen boleh jadi memperingatkan, dan hash SHA-256 adalah bukti yang bisa kau periksa sendiri. |
| Toolbar mengambang | Opsi `mini_floating_toolbar` sudah tersimpan di `config.toml`, jendelanya belum dibuat. Statusnya `planned`. |
| Data bersama | Satu folder data untuk satu pengguna. Tidak ada sinkronisasi ke awan, tidak ada penyuntingan bersama, dan tidak ada telemetri yang mengintip. |
| Pratinjau PDF | PDFium menempel statis di dalam biner. Unduhan hanya dari sumber akses terbuka yang legal, tanpa menembus halaman login siapa pun. |

## Mulai menggunakan

*Kalau kau baru mampir larut malam, baca bagian ini sekali aja. Besok pagi semuanya masih nunggu di tempat yang sama.*

Rilis datang sebagai arsip portabel `.zip` isi enam berkas datar. Isinya `SitasiRS.exe`, `PORTABLE_MODE.txt`, `README_PORTABLE.txt`, `THIRD_PARTY_NOTICES.md`, `LICENSE-MIT`, dan `LICENSE-APACHE`. PDFium ditaut statis ke dalam biner, jadi tak ada `pdfium.dll` terpisah yang ikut berkeliaran.

1. Unduh `SitasiRS-v<versi>-windows-x64-portable.zip` dan `SHA256SUMS.txt` dari [GitHub Releases](https://github.com/akunaiku2-ux/Sitasi-RS/releases).
2. Cocokkan hash-nya di PowerShell, lalu samakan dengan isi `SHA256SUMS.txt` berikut ini.

   ```powershell
   (Get-FileHash ./SitasiRS-v<versi>-windows-x64-portable.zip -Algorithm SHA256).Hash.ToLower()
   Get-Content ./SHA256SUMS.txt
   ```

3. Ekstrak semua isi arsip ke satu folder pilihanmu, misalnya di drive D atau di flashdisk USB.
4. Klik dua kali `SitasiRS.exe`. Folder `data/` dibuat di sampingnya karena `PORTABLE_MODE.txt` aktif.

Biner rilisnya belum pakai sertifikat code-signing komersial, jadi SmartScreen bisa ngetuk dengan peringatan. Begitu hash-nya sudah cocok, pilih **More info**, lalu **Run anyway**.

Hari-hari berikutnya gampang. Tambah referensi lewat kolom Tambah Cepat pakai DOI, PMID, ISBN, arXiv ID, atau judul. Seret dan lepas PDF ke jendela aplikasi, atau impor berkas bibliografi dari menu Berkas. Di Word, taruh kursor lalu tekan `Alt+M`, cari referensi, tekan Enter. Cadangkan pustaka lewat Berkas, lalu Cadangkan Pustaka (JSON).

### Pintasan keyboard

| Pintasan | Fungsi |
| --- | --- |
| `Alt+M` | Buka pemilih sitasi cepat di Microsoft Word. Dapat diubah di Pengaturan. |
| `Ctrl+F` / `Ctrl+K` | Fokus ke kolom pencarian pustaka |
| `Ctrl+N` | Buka dialog Tambah Cepat |
| `Ctrl+Z` / `Ctrl+Y` | Undo / redo perubahan metadata |
| `Ctrl+,` | Buka Pengaturan |
| `Delete` | Pindahkan referensi terpilih ke Sampah |

## Membangun dari sumber

*Buat yang mau ngintip dapurnya sendiri, atau yang memang tak suka percaya gitu aja. Dua-duanya alasan yang masuk akal.*

Syarat awalnya toolchain Rust stabil edition 2024 dan pustaka statis PDFium terpin buat build Windows. Versi dan checksum PDFium dikunci di `.github/workflows/release-windows.yml` dengan `chromium/8196` untuk Windows dan `chromium/8206` untuk pengujian inti Linux. Unduh pustaka statis itu lalu taruh di folder `pdfium-lib` sebelum jalanin perintah berikut dari PowerShell.

```powershell
$env:PDFIUM_STATIC_LIB_PATH = (Resolve-Path .\pdfium-lib).Path
$env:RUSTFLAGS = "-C target-feature=+crt-static"
cargo build --release --package sitasirs-desktop-ui --target x86_64-pc-windows-msvc
.\target\x86_64-pc-windows-msvc\release\SitasiRS.exe --version
.\target\x86_64-pc-windows-msvc\release\SitasiRS.exe --self-check
```

Perintah pemeriksaan berikut sama persis dengan yang dijalankan CI.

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

Mode perintah lain dari biner ini meliputi `--data-dir <folder>` buat milih root data, `-V` sama dengan `--version`, dan `--self-check` yang nulis `self-check-report.txt` tanpa buka jendela.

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

Dokumen pendukung tersimpan di [docs/STATE.md](docs/STATE.md), [docs/PROGRESS.md](docs/PROGRESS.md), [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md), [AUDIT_CHECKLIST.md](AUDIT_CHECKLIST.md) untuk status per temuan audit beserta bukti run CI, dan [CHANGELOG.md](CHANGELOG.md).

Modul `crates/desktop-ui` dipecah per fitur (`app/`, `views_dialogs/`, dan `headless_ui_tests/`) biar tak ada berkas yang menumpuk jadi ribuan baris. Baki sistem Windows pakai crate `windows` resmi, tanpa deklarasi FFI buatan sendiri.

</details>

<details>
<summary>Kontribusi dan pengembangan</summary>

Baca [CONTRIBUTING.md](CONTRIBUTING.md) dan [AGENTS.md](AGENTS.md) sebelum ngirim perubahan. `AGENTS.md` itu aturan wajib buat semua agen atau kontributor yang ngedit repo ini. Isi yang ngubah perilaku terdokumentasi, arsitektur, perintah build, atau posisi keamanan wajib ikut memperbarui `README.md` di PR yang sama. Kriteria lengkapnya ada di `.agents/skills/repo-readme/SKILL.md` bareng sidik jari suara repo ini. Kelen yang ngedit repo ini, tolong jaga suaranya tetap hidup dan jauh dari bahasa kaku waktu memperbaruinya.

</details>

<details>
<summary>Pertanyaan umum dan batasan jujur</summary>

**Apakah Word asli sudah teruji otomatis?**
Belum sama sekali. CI cuma jalanin pengujian headless atas antarmuka, protokol field, dan dokumen uji. Pengujian visual di Word Desktop yang kebuka itu UAT manual sesuai `docs/UAT_CHECKLIST_WINDOWS_WORD.md` dengan catatan pada Issue #6.

**Apakah aplikasi ngirim data ke internet?**
Cuma ke API metadata publik yang kau minta buat verifikasi dan unduhan PDF akses terbuka. Tak ada telemetri yang ngintip dari balik layar.

**Kenapa SmartScreen ngasih peringatan?**
Biner gratis ini tak pakai sertifikat code-signing komersial. Cek SHA-256 dulu, baru pilih Run anyway dengan tenang.

**Boleh nggak dibangun di luar Windows?**
Crate inti bisa diuji di Linux seperti di CI. Antarmuka desktop dan jembatan Word menargetkan Windows MSVC.

**Hotkey apa saja yang tersedia?**
`Alt+M` sebagai bawaan, ditambah `Alt+Shift+M`, `Ctrl+Shift+M`, dan `F9` yang bisa dipilih di Pengaturan. Hotkey cuma nyala saat jendela paling depan itu `WINWORD.EXE`, selebihnya diteruskan utuh ke aplikasi lain.

</details>

## Lisensi dan atribusi

SitasiRS dilisensikan ganda di bawah [MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE). Pemberitahuan lengkap untuk komponen pihak ketiga termasuk PDFium dengan lisensi BSD-3-Clause, gaya CSL dengan CC BY-SA 3.0, font JetBrains Mono dengan OFL-1.1, dan SQLite berstatus domain publik tersedia di [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

*Selamat nulis sampai paragraf terakhir. Draf malam ini jauh lebih dekat ke kelar daripada yang berani diakui rasa ngantukmu.*

*Dan kalau nanti ada yang tanya dari mana angka-angka itu datang, kursor tahu jawabannya.*
