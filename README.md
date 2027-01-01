<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/hero-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset=".github/assets/hero-light.svg">
    <img alt="Poster SitasiRS. Manajer referensi untuk draf yang belum selesai." src=".github/assets/hero-light.svg" width="520">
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

Pukul sebelas lewat, draf masih separuh jalan. Dua halaman sudah rapi sejak sore, lalu satu artikel yang kemarin terasa begitu penting lenyap dari ingatan tanpa pamit. Judulnya kembar dengan tiga judul lain. DOI-nya tenggelam di antara tumpukan unduhan. Kursor berkedip sendirian di ujung kalimat yang menggantung, menunggu seseorang yang mulai lupa sumbernya sendiri.

SitasiRS dibuat untuk malam-malam seperti itu. Ia tinggal di folder yang sama dengan tempatmu menyimpan naskah, menaruh seluruh catatan di `data/` di samping `SitasiRS.exe`, dan rela ikut pindah ke flashdisk kapan pun kamu mau. Tidak ada server yang menampung ingatanmu. Tidak ada akun yang harus dibuat lebih dulu.

Tekan `Alt+M` di Word dan ia datang membawa daftar yang tepat. Satu pilihan, lalu sitasi masuk sebagai field asli di tengah kalimatmu. Field itu bukan tempelan gambar. Ia bagian dari dokumen, ikut berpindah saat naskah disalin ke laptop lain, dan masih bisa dibaca Word bertahun kemudian, seperti surat kecil yang tetap terlipat rapi di dalam amplopnya.

Skripsi tetap harus kamu tulis sendiri sampai titik terakhir. SitasiRS hanya merapikan serpihan yang biasanya tercecer di meja, supaya pikiranmu bisa kembali ke kalimat yang sebenarnya penting.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/divider-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset=".github/assets/divider-light.svg">
    <img alt="Garis pembatas" src=".github/assets/divider-light.svg" width="100%">
  </picture>
</p>

> [!IMPORTANT]
> Satu pengakuan perlu disampaikan terus terang. Interaksi dengan Microsoft Word Desktop yang sedang terbuka belum teruji otomatis. CI menguji kompilasi COM, protokol field, dan dokumen uji, bukan Word yang sedang hidup di layarmu. Statusnya `needs-manual-uat`. Langkah pemeriksaannya tersimpan rapi di [docs/UAT_CHECKLIST_WINDOWS_WORD.md](docs/UAT_CHECKLIST_WINDOWS_WORD.md) dan catatannya hidup di Issue [#6](https://github.com/akunaiku2-ux/Sitasi-RS/issues/6).

## Arsitektur

*Ikuti garis folio itu pulang. Setiap sitasi berangkat dari pintasan kecil di Word, lalu kembali tertera di halaman sebagai bagian dari kalimatmu sendiri. Diagram dan kartunya berbentuk poster, jadi tetap terbaca utuh di layar ponsel maupun laptop.*

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/arch-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset=".github/assets/arch-light.svg">
    <img alt="Poster diagram dua jalur SitasiRS, jalur ketikan dari Microsoft Word dan jalur berkas impor bertemu di library.sqlite, lalu kembali ke Word sebagai field sitasi" src=".github/assets/arch-light.svg" width="520">
  </picture>
</p>

Pintasan `Alt+M` masuk lewat jembatan COM bertumpuk STA, singgah sebentar di antarmuka desktop, lalu menemukan rumahnya di SQLite. Metadata dari PDF dan layanan daring melengkapi catatan yang semula pincang. Mesin CSL merapikan sitasi menjadi gaya yang kamu pilih, lalu hasilnya kembali ke Word sebagai field `ADDIN CSL_CITATION` dan daftar pustaka `ADDIN CSL_BIBLIOGRAPHY`. Setiap perubahan dokumen dibungkus `UndoRecord`. Ketikan yang keliru selalu punya jalan pulang.

Di lantai bawah, `worker` mengambil alih pekerjaan yang berat. Satu thread latar menyimpan baris demi baris dalam satu transaksi, memperbarui indeks pencariannya di dalam transaksi yang sama, dan tidak pernah menahan jendela saat kamu sedang mengetik. Berkas yang baru diunduh turun lewat `pdf-pipeline` untuk dibaca teksnya, diambil DOI dan metadata XMP-nya, lalu dirapikan namanya sebelum mendarat di `data/`. Keduanya masuk ke mulut yang sama, satu thread yang menyimpan dengan sabar dan tidak pernah mengeluh soal jam berapa sekarang.

## Kemampuan

*Benda-benda kecil inilah yang diam-diam menentukan apakah draf berlanjut atau berhenti di tengah paragraf.*

| Bidang | Isi |
| --- | --- |
| Pustaka lokal | Koleksi, Smart Folder, tag, catatan, sampah, dan riwayat undo tersimpan dalam satu rumah SQLite dengan indeks FTS5 untuk pencarian sekejap. Tabel pustaka tervirtualisasi untuk koleksi besar. |
| Word | Sisipkan sitasi dan daftar pustaka sebagai field asli yang menempel pada kalimatmu, perbarui gayanya, buat salinan dokumen bersih, impor *Traveling Library* dari `.docx`, dan baca field yang kompatibel dengan Zotero dan Mendeley Desktop. |
| PDF | Pratinjau halaman PDFium, pencarian teks, ekstraksi DOI dan metadata XMP, serta saran nama berkas. PDF disimpan dengan path relatif terhadap root data. |
| Metadata online | Lengkapi dan verifikasi dari Crossref, OpenAlex, DataCite, PubMed, arXiv, Semantic Scholar, Google Books/Open Library, dan halaman OJS. Unduh PDF hanya dari sumber akses terbuka yang legal. |
| Format berkas | Impor dan ekspor BibTeX (`.bib`), RIS (`.ris`), EndNote (`.enw`), PubMed (`.nbib`), JSON (`.json`), dan YAML (`.yml`). Sinkronisasi otomatis berkas BibTeX/YAML tersedia untuk alur LaTeX, Pandoc, dan Typst. |
| Pemeriksaan pustaka | Deteksi duplikat dengan penggabungan, peringatan retraksi dari data Retraction Watch, dan audit dokumen `.docx` yang melaporkan field sitasi yang ditemukan. |
| Antarmuka | Tema Terang, Gelap, dan Kertas Sepia dengan palet *Naskah* di `crates/desktop-ui/src/theme.rs`. Bahasa Indonesia dan English. Baki sistem dengan penjaga satu instans. |

Suatu sore kamu membuka kembali dokumen lama dan bertanya diam-diam apakah semua rujukannya masih hidup. Auditor menyusuri `.docx` halaman demi halaman, membaca field satu per satu, lalu melaporkan berapa yang masih tertera dengan tenang. Tidak ada yang diubahnya. Ia hanya menghitung, karena dokumen setua itu pantas diperiksa tanpa luka.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/flow-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset=".github/assets/flow-light.svg">
    <img alt="Poster lima tahap impor berkas sampai tabel pustaka, dengan cabang lencana retraksi" src=".github/assets/flow-light.svg" width="520">
  </picture>
</p>

Ada pula kabar yang tidak ingin didengar siapa pun. Artikel yang kamu sayangi ternyata sudah ditarik penerbitnya. SitasiRS menyampaikannya pelan lewat lencana retraksi, termasuk di dalam pemilih sitasi, di tempat kamu masih bisa menggantinya sebelum kalimat itu selesai. Kabar pahit dari diri sendiri tentu jauh lebih baik daripada kabar pahit itu datang dari penguji sidang.

*Gaya sitasi cukup dipilih sekali. Setelah itu mesin CSL yang menjaga bentuknya tetap sama di setiap kalimat, dari paragraf pertama sampai lampiran.*

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/vox-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset=".github/assets/vox-light.svg">
    <img alt="Poster empat gaya sitasi, APA, IEEE, Vancouver, dan Chicago, masuk ke csl-engine lalu keluar sebagai field ADDIN CSL_CITATION dan ADDIN CSL_BIBLIOGRAPHY" src=".github/assets/vox-light.svg" width="520">
  </picture>
</p>

## Spesifikasi dan posisi keamanan

*Bagian ini sengaja ditulis dingin. Kepercayaan tumbuh dari angka yang bisa kamu periksa sendiri, jauh dari janji manis.*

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

*Satu folder kecil itu sudah cukup. Di dalamnya ada pustaka, PDF, pengaturan, dan catatan pemeriksaan, semuanya ikut pindah bersama binernya.*

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/vault-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset=".github/assets/vault-light.svg">
    <img alt="Poster isi folder data di samping SitasiRS.exe, yaitu library.sqlite, pdfs, csl_styles, retraction_watch, exports, cache, config.toml, logs, dan instance.lock, dengan penanda PORTABLE_MODE.txt" src=".github/assets/vault-light.svg" width="520">
  </picture>
</p>

## Batas yang diakui

*Setiap alat punya pinggiran. Bagian ini menyebut pinggirannya lebih dulu, supaya kamu tidak menemukannya sendiri di tengah malam yang salah.*

| Batas | Sejauh mana |
| --- | --- |
| Word Desktop asli | Interaksi visual seperti *Field Shading*, `Alt+F9`, `Alt+M` di atas KeyTip tab *Mailings*, dan `Ctrl+Z` satu tekan masih berstatus `needs-manual-uat`. CI hanya membuktikan kompilasi COM, protokol field, dan pembacaan `.docx` uji. |
| Platform rilis | Biner resmi hanya untuk Windows 10/11 x64 MSVC. Crate inti diuji di Ubuntu, tetapi tidak ada GUI yang dipaketkan untuk Linux maupun macOS. |
| Tanda tangan biner | Belum ada sertifikat code-signing komersial. SmartScreen boleh jadi memperingatkan, dan hash SHA-256 adalah bukti yang bisa kamu periksa sendiri. |
| Toolbar mengambang | Opsi `mini_floating_toolbar` sudah tersimpan di `config.toml`, jendelanya belum dibuat. Statusnya `planned`. |
| Data bersama | Satu folder data untuk satu pengguna. Tidak ada sinkronisasi ke awan, tidak ada penyuntingan bersama, dan tidak ada telemetri yang mengintip. |
| Pratinjau PDF | PDFium menempel statis di dalam biner. Unduhan hanya dari sumber akses terbuka yang legal, tanpa menembus halaman login siapa pun. |

## Mulai menggunakan

*Kalau kamu baru tiba larut malam, baca bagian ini sekali saja. Besok pagi semuanya tetap akan menunggu di tempat yang sama.*

Rilis datang sebagai arsip portabel `.zip` berisi enam berkas datar. Isinya `SitasiRS.exe`, `PORTABLE_MODE.txt`, `README_PORTABLE.txt`, `THIRD_PARTY_NOTICES.md`, `LICENSE-MIT`, dan `LICENSE-APACHE`. PDFium tertaut statis ke dalam biner, jadi tidak ada `pdfium.dll` terpisah yang ikut berkeliaran.

1. Unduh `SitasiRS-v<versi>-windows-x64-portable.zip` dan `SHA256SUMS.txt` dari [GitHub Releases](https://github.com/akunaiku2-ux/Sitasi-RS/releases).
2. Verifikasi hash di PowerShell, lalu samakan hasilnya dengan isi `SHA256SUMS.txt` berikut ini.

   ```powershell
   (Get-FileHash ./SitasiRS-v<versi>-windows-x64-portable.zip -Algorithm SHA256).Hash.ToLower()
   Get-Content ./SHA256SUMS.txt
   ```

3. Ekstrak seluruh isi arsip ke satu folder pilihanmu, misalnya di drive D atau di flashdisk USB.
4. Klik dua kali `SitasiRS.exe`. Folder `data/` dibuat di sampingnya karena `PORTABLE_MODE.txt` aktif.

Biner rilis belum memakai sertifikat code-signing komersial, jadi SmartScreen mungkin mengetuk dengan peringatan. Setelah hash terverifikasi cocok, pilih **More info**, lalu **Run anyway**.

Hari-hari berikutnya berjalan sederhana. Tambah referensi lewat kolom Tambah Cepat dengan DOI, PMID, ISBN, arXiv ID, atau judul. Seret dan letakkan PDF ke jendela aplikasi, atau impor berkas bibliografi dari menu Berkas. Di Word, letakkan kursor lalu tekan `Alt+M`, cari referensi, dan tekan Enter. Cadangkan pustaka lewat Berkas, lalu Cadangkan Pustaka (JSON).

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

*Bagi yang ingin memeriksa dapurnya sendiri, atau bagi yang memang tidak suka percaya begitu saja. Keduanya alasan yang masuk akal.*

Persyaratan awalnya toolchain Rust stabil edition 2024 dan pustaka statis PDFium terpin untuk build Windows. Versi dan checksum PDFium dikunci di `.github/workflows/release-windows.yml` dengan `chromium/8196` untuk Windows dan `chromium/8206` untuk pengujian inti Linux. Unduh pustaka statis itu lalu letakkan di folder `pdfium-lib` sebelum menjalankan perintah berikut dari PowerShell.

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

Mode perintah lain dari biner ini meliputi `--data-dir <folder>` untuk memilih root data, `-V` sama dengan `--version`, dan `--self-check` yang menulis `self-check-report.txt` tanpa membuka jendela.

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

Modul `crates/desktop-ui` dipecah per fitur (`app/`, `views_dialogs/`, dan `headless_ui_tests/`) supaya tidak ada berkas yang menumpuk jadi ribuan baris. Baki sistem Windows memakai crate `windows` resmi, tanpa deklarasi FFI buatan sendiri.

</details>

<details>
<summary>Kontribusi dan pengembangan</summary>

Baca [CONTRIBUTING.md](CONTRIBUTING.md) dan [AGENTS.md](AGENTS.md) sebelum mengirim perubahan. `AGENTS.md` adalah aturan wajib untuk semua agen atau kontributor yang mengedit repo ini. Isi yang mengubah perilaku terdokumentasi, arsitektur, perintah build, atau posisi keamanan wajib memperbarui `README.md` pada PR yang sama. Kriteria lengkapnya tersimpan di `.agents/skills/repo-readme/SKILL.md` bersama sidik jari suara repo ini. Tolong jaga suaranya tetap hidup dan jauh dari bahasa kaku saat kamu memperbaruinya.

</details>

<details>
<summary>Pertanyaan umum dan batasan jujur</summary>

**Apakah Word asli sudah teruji otomatis?**
Belum sama sekali. CI menjalankan pengujian headless atas antarmuka, protokol field, dan dokumen uji. Pengujian visual di Word Desktop yang terbuka adalah UAT manual sesuai `docs/UAT_CHECKLIST_WINDOWS_WORD.md` dengan catatan pada Issue #6.

**Apakah aplikasi mengirim data ke internet?**
Hanya ke API metadata publik yang kamu minta untuk verifikasi dan unduhan PDF akses terbuka. Tidak ada telemetri yang mengintip dari balik layar.

**Mengapa SmartScreen memperingatkan aplikasi?**
Biner gratis ini tidak memakai sertifikat code-signing komersial. Verifikasi SHA-256 dulu, baru pilih Run anyway dengan tenang.

**Bolehkah membangun di luar Windows?**
Crate inti dapat diuji di Linux seperti pada CI. Antarmuka desktop dan jembatan Word menargetkan Windows MSVC.

**Hotkey mana saja yang tersedia?**
`Alt+M` sebagai bawaan, ditambah `Alt+Shift+M`, `Ctrl+Shift+M`, dan `F9` yang bisa dipilih di Pengaturan. Hotkey hanya menyala saat jendela paling depan adalah `WINWORD.EXE`, selebihnya diteruskan utuh ke aplikasi lain.

</details>

## Lisensi dan atribusi

SitasiRS dilisensikan ganda di bawah [MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE). Pemberitahuan lengkap untuk komponen pihak ketiga termasuk PDFium dengan lisensi BSD-3-Clause, gaya CSL dengan CC BY-SA 3.0, font JetBrains Mono dengan OFL-1.1, dan SQLite berstatus domain publik tersedia di [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

*Selamat menulis sampai paragraf terakhir. Draf malam ini jauh lebih dekat ke selesai daripada yang berani diakui rasa kantukmu.*

*Dan kalau nanti ada yang bertanya dari mana angka-angka itu datang, kursor akan tahu jawabannya.*
