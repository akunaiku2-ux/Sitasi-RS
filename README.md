# SitasiRS

**SitasiRS** adalah manajer referensi dan pustaka ilmiah desktop untuk **Windows 10/11 64-bit** yang bekerja sepenuhnya dengan basis data lokal di komputer Anda. Aplikasi ini menulis sitasi dan daftar pustaka ke **Microsoft Word Desktop untuk Windows** dalam bentuk *field* Word (`wdFieldAddin`) standar — **tanpa makro, tanpa berkas `.dotm`**, dan tanpa mengubah antarmuka pita (*ribbon*) Word Anda.

SitasiRS dibangun dalam bahasa **Rust** dengan antarmuka grafis native (`egui`), penyimpanan basis data lokal **SQLite**, pembuatan sitasi dan daftar pustaka berbasis gaya **CSL (Citation Style Language)**, serta mesin **PDFium** untuk membaca dan mengolah berkas PDF.

Hal yang dipegang SitasiRS:

- **Privasi dan kendali lokal.** Basis data referensi dan file PDF Anda disimpan di folder data Anda sendiri. Pencarian metadata online hanya dijalankan ketika Anda meminta (misalnya Quick Add, impor PDF, atau verifikasi metadata).
- **Sumber unduhan PDF yang legal.** Pencarian unduhan PDF terbuka (*Open Access*) hanya diarahkan ke sumber akses terbuka resmi melalui **Unpaywall dan OpenAlex**. SitasiRS **tidak** memakai Sci-Hub dan **tidak** melakukan *scraping* Google Scholar.
- **Gaya sitasi CSL resmi.** Sembilan gaya CSL populer sudah dibundel bersama aplikasi, dan Anda dapat menambah gaya `.csl` milik kampus atau jurnal Anda sendiri. Bahasa istilah sitasi dapat dipilih (`Bahasa Indonesia` atau `English (US)`).
- **Dokumen Anda tetap bisa diserahkan dengan aman.** Sitasi yang disisipkan menyimpan metadata pustaka di dalam field Word (*Traveling Library*), dapat dibaca oleh auditor berkas `.docx`, dan dapat diubah menjadi teks biasa melalui **Clean Copy** tanpa menyentuh berkas dokumen asli.

---

## Daftar Isi

1. [Mengunduh dan Menjalankan SitasiRS](#1-mengunduh-dan-menjalankan-sitasirs)
2. [Mode Portabel dan Lokasi Penyimpanan Data](#2-mode-portabel-dan-lokasi-penyimpanan-data)
3. [Mengenal Jendela Utama SitasiRS](#3-mengenal-jendela-utama-sitasirs)
4. [Pengaturan (6 Bagian)](#4-pengaturan-6-bagian)
5. [Menambah dan Mengimpor Referensi](#5-menambah-dan-mengimpor-referensi)
6. [Mengelola Pustaka, Koleksi, Tag, Catatan, dan Lampiran](#6-mengelola-pustaka-koleksi-tag-catatan-dan-lampiran)
7. [Integrasi Microsoft Word Desktop](#7-integrasi-microsoft-word-desktop)
8. [Alat Dokumen `.docx`, Duplikat, Retraksi, dan Sinkronisasi Bibliografi](#8-alat-dokumen-docx-duplikat-retraksi-dan-sinkronisasi-bibliografi)
9. [Baki Sistem Windows (System Tray)](#9-baki-sistem-windows-system-tray)
10. [Pintasan Keyboard](#10-pintasan-keyboard)
11. [Batas Kemampuan dan Status Uji yang Jujur](#11-batas-kemampuan-dan-status-uji-yang-jujur)
12. [Menjalankan dari Kode Sumber dan Pengujian di GitHub Actions](#12-menjalankan-dari-kode-sumber-dan-pengujian-di-github-actions)
13. [Lisensi dan Atribusi](#13-lisensi-dan-atribusi)

---

## 1. Mengunduh dan Menjalankan SitasiRS

### 1.1. Pilih sumber paket yang Anda inginkan

Saat ini ada dua jenis paket Windows yang berbeda — **keduanya tetap menyandang nomor versi aplikasi `0.2.0`**, tetapi isi mesin PDF dan antarmukanya berbeda. Baca tabel ini agar tidak bingung ketika melihat nama berkas di dalam zip:

| Aspek | Rilis publik bertag `v0.2.0` (rilis historis yang sudah terbit) | Artefak CI dari kode `main` / branch (hasil build GitHub Actions) |
|---|---|---|
| Tempat mendapatkan | Halaman GitHub Releases resmi: `https://github.com/akunaiku2-ux/Sitasi-RS/releases/tag/v0.2.0` | Tab **Actions → CI** pada repositori GitHub, pilih run yang berstatus **Success**, lalu klik nama artefak `SitasiRS-ci-windows-x64-portable` di bagian bawah halaman run (wajib login ke akun GitHub) |
| Nama zip di dalam unduhan | `SitasiRS-v0.2.0-windows-x64-portable.zip` — di halaman rilis juga disertakan berkas pendamping **`SHA256SUMS.txt`** (isinya hash SHA-256 dari **file zip**, bukan dari `.exe`) | `SitasiRS-ci-windows-x64-portable.zip` — berada di dalam satu lapis zip GitHub Actions (nama unduhan di browser `SitasiRS-ci-windows-x64-portable.zip`), **tanpa** berkas `SHA256SUMS.txt` |
| Daftar **6 berkas** di dalam zip (keduanya sama-sama 6 file, tetapi **satu nama berbeda**!) | 1. `SitasiRS.exe`<br>2. **`pdfium.dll`**<br>3. `PORTABLE_MODE.txt`<br>4. `README_PORTABLE.txt`<br>5. `LICENSE-MIT`<br>6. `LICENSE-APACHE`<br><br>(Tidak ada `THIRD_PARTY_NOTICES.md` di dalam zip `v0.2.0` ini; atribusi lisensi PDFium pada paket `v0.2.0` ada di `README_PORTABLE.txt`.) | 1. `SitasiRS.exe`<br>2. `PORTABLE_MODE.txt`<br>3. `README_PORTABLE.txt`<br>4. **`THIRD_PARTY_NOTICES.md`** (menggantikan posisi `pdfium.dll` di daftar 6 berkas)<br>5. `LICENSE-MIT`<br>6. `LICENSE-APACHE`<br><br>(Sudah diverifikasi oleh langkah `package_ci` pada `ci.yml` yang membuka ulang isi arsip zip dan menolak adanya `pdfium.dll`.) |
| Cara PDFium disertakan | **PDFium dinamis (`pdfium.dll`)** dari `bblanchon/pdfium-binaries` tag `chromium/8206` — Anda wajib mengekstrak `pdfium.dll` satu folder dengan `SitasiRS.exe` | **PDFium statis di dalam `SitasiRS.exe`** (pustaka `pdfium.lib` dari `kernoeb/pdfium-static` tag `chromium/8196` tertaut dengan `+crt-static`) — paket tidak memuat maupun membutuhkan file `pdfium.dll` |
| Antarmuka & baki sistem yang ada di paket | Antarmuka `v0.2.0` seperti saat commit tag `ea4cbe309d67b5b4cb8b54039b4a1b0fd5df1c08` dibekukan (**belum** memuat ikon baki sistem dan belum memuat penyegaran antarmuka terbaru dalam PR ini) | Mengikuti commit yang membangun paket itu:<br>• Artefak CI lama dari commit `main` **sebelum** PR penyegaran UI & baki sistem ini digabungkan sudah memakai PDFium statis, **tetapi belum** memuat penyegaran antarmuka atau baki sistem baru.<br>• Artefak CI dari **run branch PR ini** (setelah run `Success`) atau dari **`main` setelah PR ini digabungkan** sudah memuat penyegaran antarmuka (`Terang`/`Gelap`/`Kertas Sepia` yang dipoles, menu Word, Detail/Pratinjau/Catatan) **dan** ikon baki sistem Windows yang dijelaskan pada README ini. |
| Nomor versi & tag | Menampilkan `0.2.0`, tag rilis resmi `v0.2.0` (SHA-256 aset & tag tidak diubah) | Menampilkan `0.2.0` (`version = "0.2.0"` di `Cargo.toml` tidak diubah), **bukan rilis bertag** — artefak disimpan selama **14 hari** sejak run CI dijalankan |

> **Catatan penting tentang berkas PDFium (`pdfium.dll`):**
> - Jika Anda memakai paket dari **GitHub Release `v0.2.0`**, pastikan `pdfium.dll` ikut diekstrak dan berada tepat satu folder dengan `SitasiRS.exe`. Menyalin `SitasiRS.exe` saja dari paket `v0.2.0` tanpa `pdfium.dll` akan membuat PDFium tidak dapat dimuat.
> - Jika Anda memakai paket dari **CI sumber terbaru** (pasca-PDFium statis), **tidak perlu meletakkan `pdfium.dll` di mana pun** karena PDFium sudah ada di dalam `SitasiRS.exe`. Jangan terkecoh melihat ada nama `THIRD_PARTY_NOTICES.md` sebagai berkas ke-6 di dalam zip — itulah yang disengaja (bukan isi zip kurang satu).
> - Tag dan rilis historis `v0.1.0` maupun `v0.2.0`, aset zip aslinya, dan file `SHA256SUMS.txt` milik rilis-rilis tersebut **tidak diubah sama sekali** oleh pengembangan di repositori ini.

### 1.2. Lima langkah menjalankan aplikasi di Windows 10/11 (64-bit)

1. **Unduh paketnya** sesuai pilihan pada tabel 1.1.
   - Untuk paket CI dari tab *Actions*, unduh artefak `SitasiRS-ci-windows-x64-portable` dari run yang Anda pilih (untuk mendapatkan antarmuka baru dan baki sistem, pilih run dari branch PR ini yang sudah **Success** atau run `main` setelah PR ini tergabung). File yang terunduh dari tombol artefak GitHub Actions adalah satu zip pembungkus GitHub yang **di dalamnya berisi zip `SitasiRS-ci-windows-x64-portable.zip`** — dan di dalam zip itulah 6 berkas aplikasi berada. Ekstrak berlapis bila menemui dua lapis zip ini.
2. **Ekstrak isi zip ke satu folder** di komputer Anda, misalnya `D:\SitasiRS\` atau folder di flashdisk USB. Pastikan semua berkas yang ada di dalam zip diekstrak ke folder yang sama, bukan hanya file `.exe` saja bila Anda ingin mode portabel langsung aktif.
3. **Klik dua kali `SitasiRS.exe`** untuk membuka aplikasi. Tidak diperlukan proses instalasi, hak akses Administrator, maupun penulisan Registry Windows.
4. **Jika muncul peringatan "Windows protected your PC" (Microsoft Defender SmartScreen):**
   - Penyebabnya sederhana: biner aplikasi tidak ditandatangani sertifikat tanda tangan kode komersial (*unsigned*).
   - Untuk paket rilis `v0.2.0`, cocokkan terlebih dahulu nilai *hash* SHA-256 **berkas `.zip` unduhan Anda (sebelum diekstrak)** dengan isi `SHA256SUMS.txt` dari halaman rilis yang sama (jangan menghitung hash `SitasiRS.exe` karena `SHA256SUMS.txt` di rilis `v0.2.0` mencantumkan hash berkas zip). Cara mengeceknya di PowerShell:
     ```powershell
     Get-FileHash .\SitasiRS-v0.2.0-windows-x64-portable.zip -Algorithm SHA256
     ```
   - Setelah Anda yakin berkasnya berasal dari repositori resmi ini, klik **More info**, lalu klik **Run anyway**.
5. **Simpan dan gunakan pustaka Anda.** Pada peluncuran pertama, folder data dan basis data `library.sqlite` dibuat otomatis sesuai aturan pada bagian 2. Satu folder data hanya dapat dibuka oleh satu instans SitasiRS dalam satu waktu — jika Anda membuka `SitasiRS.exe` kedua kali untuk folder data yang sama, aplikasi kedua akan keluar dengan pesan bahwa instance pertama sudah berjalan.

---

## 2. Mode Portabel dan Lokasi Penyimpanan Data

SitasiRS menentukan folder tempat basis data, lampiran PDF, gaya sitasi kustom, dan pengaturan disimpan mengikuti urutan prioritas berikut (urutan ini juga memeriksa lokasi file `SitasiRS.exe`, bukan folder kerja terminal):

| Urutan | Syarat | Folder data yang dipakai |
|---|---|---|
| 1 (prioritas tertinggi) | Menjalankan aplikasi dengan argumen baris perintah `--data-dir <folder>` (contoh: `SitasiRS.exe --data-dir D:\DataTesis\SitasiRS`) | Folder yang Anda tulis setelah `--data-dir` |
| 2 | Ada berkas penanda **`PORTABLE_MODE.txt`** di folder yang sama dengan `SitasiRS.exe` (berkas ini sudah disertakan di dalam paket zip) | `<folder SitasiRS.exe>\data\` — mode portabel aktif |
| 3 | Tidak ada `PORTABLE_MODE.txt` di sebelah `SitasiRS.exe`, dan variabel Windows `LOCALAPPDATA` tersedia | `%LOCALAPPDATA%\SitasiRS\` — mode per-pengguna di komputer tersebut |
| 4 (cadangan terakhir) | Tidak ada `PORTABLE_MODE.txt` dan `LOCALAPPDATA` tidak tersedia di lingkungan Windows | `<folder SitasiRS.exe>\data\` |

### Cara beralih dari mode portabel ke mode per-pengguna (atau sebaliknya)

- **Untuk beralih ke mode portabel:** tutup aplikasi sepenuhnya (`File → Keluar` atau `Ctrl+Q`), lalu letakkan berkas penanda `PORTABLE_MODE.txt` (boleh berisi catatan singkat yang tidak kosong, atau salin berkas `PORTABLE_MODE.txt` dari paket zip) di folder tempat `SitasiRS.exe` berada. Saat dijalankan lagi, aplikasi menggunakan `.\data\` di sebelahnya.
- **Untuk beralih ke mode per-pengguna:** tutup aplikasi sepenuhnya, hapus berkas `PORTABLE_MODE.txt` dari folder `SitasiRS.exe`, lalu jalankan lagi. Aplikasi akan memakai `%LOCALAPPDATA%\SitasiRS\`.

### Apa saja yang tersimpan di dalam folder data?

Di dalam folder data root (`.\data\` pada mode portabel, atau `%LOCALAPPDATA%\SitasiRS\` pada mode biasa), SitasiRS memakai struktur folder yang rapi:

- **`library.sqlite`** — basis data lokal pustaka Anda (metadata referensi, koleksi, tag, catatan, status baca, lampiran, dan Sampah).
- **`pdfs/`** — salinan berkas PDF yang Anda lampirkan ke referensi. Path lampiran disimpan sebagai **path relatif** terhadap folder data (bukan path `C:\...` yang kaku). Bila opsi subfolder per tahun diaktifkan di Pengaturan, salinan PDF dikelompokkan ke dalam subfolder tahun di bawah `pdfs/` dan diberi nama sesuai pola penamaan yang Anda pilih.
- **`csl_styles/`** — tempat Anda menaruh berkas gaya sitasi kustom (`.csl`).
- **`retraction_watch/`** — tempat Anda menaruh snapshot berkas CSV Retraction Watch untuk pengecekan status retraksi 100% luring.
- **`exports/`** — folder bawaan untuk hasil ekspor pustaka, laporan audit `.docx`, salinan *Clean Copy*, dan hasil auto-sync `.bib`/`.yml` bila tidak Anda arahkan ke folder lain.

**Membawa pustaka ke laptop lain lewat USB:** matikan aplikasi sepenuhnya dengan `File → Keluar` atau `Ctrl+Q` (pastikan jendela tidak hanya diminimalkan — lihat bagian Baki Sistem), lalu salin **seluruh folder aplikasi beserta subfolder `data\`**. Karena referensi path PDF di basis data bersifat relatif terhadap folder data, tautan lampiran tidak rusak saat dipindahkan ke huruf drive atau komputer lain.

---

## 3. Mengenal Jendela Utama SitasiRS

SitasiRS menggunakan tata letak tiga panel yang tenang dengan satu tujuan: Anda fokus menulis di Word, sedangkan pustaka tetap rapi dan mudah dibaca di satu layar.

### 3.1. Tiga tema warna dan dua bahasa antarmuka

- Tema warna dapat diganti kapan saja melalui **`Tampilan → Tema Warna`** atau di **`Pengaturan → Tampilan & Bahasa`**:
  - **`Terang`** — latar terang bersih untuk ruangan terang.
  - **`Gelap`** — latar gelap yang nyaman untuk kerja malam hari.
  - **`Kertas Sepia`** — latar warna kertas hangat yang lembut di mata untuk membaca metadata lama-lama.
- Bahasa antarmuka dapat dipilih **`Indonesia`** atau **`English`** di `Pengaturan → Tampilan & Bahasa` (menu `File → Pengaturan…` juga dapat dibuka kapan saja).
  - Pengaturan antarmuka mengikuti pola *ubah draf lalu simpan*: pilihan yang Anda klik pada modal Pengaturan baru mulai dipakai setelah Anda menekan **`Simpan Pengaturan`**, dan tersimpan langsung ke folder data. Menekan **`Batal`** (atau tombol `Esc`) menutup modal tanpa menyimpan draf tersebut.
- **Bahasa istilah sitasi berbeda dari bahasa tombol.** Bahasa tombol/jendela mengatur label antarmuka aplikasi; sedangkan kata penghubung di dalam kutipan (misalnya `dkk.` versus `et al.`, dan `dan` versus `&`) diatur terpisah melalui opsi **`Bahasa istilah sitasi`** di bagian `Gaya Sitasi`.

### 3.2. Bilah judul, bilah menu, bilah alat, dan bilah status

- **Bilah menu (32 px):**
  - **`File`** — menambah item (`Tambah via DOI / PMID / Judul…` dengan pintasan `Ctrl+Shift+A`, `Tambah Item Manual…` dengan pintasan `Ctrl+Shift+M`), mengimpor PDF atau berkas bibliografi, impor dari database Zotero/Mendeley (`.sqlite`), ekspor referensi terpilih/hasil tampilan seluruh pustaka, `Ekspor & Sinkronisasi BibTeX / YAML…`, cadangan dan pemulihan (`Cadangkan Pustaka (JSON)…`, `Pulihkan Cadangan (Gabungkan)…`), `Pengaturan…`, serta **`Keluar` (`Ctrl+Q`)**.
  - **`Edit`** — `Urungkan (Undo)` (`Ctrl+Z`), `Ulangi (Redo)` (`Ctrl+Y`), `Salin Sitasi ke Clipboard` (`Ctrl+Shift+C` — menyalin entri bibliografi CSL referensi terpilih sebagai teks biasa), `Salin DOI ke Clipboard`, `Buka DOI / URL di Browser`, `Edit Metadata (Detail & Edit)`, `Verifikasi Metadata Online…`, `Status Baca`, `Tandai Status Retraksi`, `Tambahkan ke Koleksi`, dan opsi Sampah (`Pulihkan dari Sampah`, `Pindahkan ke Sampah`, `Hapus Permanen Item Terpilih…`).
  - **`Tampilan`** — `Tema Warna`, `Gaya Sitasi (CSL)` (termasuk `Buka Folder Gaya Sitasi…` untuk menuju folder `csl_styles/`), `Pratinjau Kanan` (memilih tampilan tab kanan), tampilan baris tabel padat, opsi menampilkan DOI sebagai tautan URL, `Segarkan Pustaka`, dan `Reset Semua Filter Pencarian`.
  - **`Koleksi`** — membuat koleksi baru, opsi pada koleksi yang sedang aktif, memindahkan/mengeluarkan referensi terpilih dari koleksi aktif, serta `Kosongkan Sampah…` (dengan konfirmasi sebelum penghapusan permanen).
  - **`Word`** — pintu masuk ke semua aksi Microsoft Word (dibahas lengkap pada bagian 7) dan `Pintasan Word Saat Ini` (membuka dialog daftar pintasan).
  - **`Tools`** — alat kurasi pustaka: `Verifikasi Metadata Terpilih…`, `Pindai & Gabungkan Duplikat…`, `Impor & Migrasi (BibTeX, RIS, Zotero)…`, `Ekspor Pustaka & Sinkronisasi…`, `Audit Dokumen .docx…`, `Clean Copy…`, `Traveling Library…`, dan `Basis Data Retraksi…` (dibahas pada bagian 8).
  - **`Bantuan`** — `Pengaturan…`, `Pintasan Keyboard…` (daftar lengkap pintasan yang berlaku), dan `Tentang SitasiRS…` (info versi `v0.2.0` serta pintasan Word yang sedang aktif).
  - Di ujung kanan bilah menu terdapat penunjuk gaya sitasi aktif yang ditulis dengan format `Gaya: …` (nama gaya diringkas secara ringkas; bila kursor diarahkan ke teks itu muncul tooltip `Gaya sitasi aktif: <id gaya>` beserta petunjuk lokasi `Tampilan > Gaya Sitasi (CSL)`) dan tombol ikon Pengaturan (roda gigi).
- **Bilah alat (44 px):** tombol berlabel ringkas dengan ikon:
  - **`Panel Kiri`** — menyembunyikan atau memunculkan panel kiri.
  - **`Quick Add`** (`Ctrl+Shift+A`) — menambah referensi cepat dari DOI, URL DOI, PMID, atau judul artikel.
  - **`Manual`** (`Ctrl+Shift+M`) — membuka jendela formulir lengkap `Tambah Referensi Manual`.
  - **`Impor PDF`** — memilih satu atau beberapa file PDF dari komputer untuk diproses lewat alur verifikasi metadata.
  - **`Sisipkan ke Word`** — tombol ini **aktif bila ada minimal satu referensi yang dipilih/dicentang**; menyisipkan referensi tersebut sebagai sitasi langsung ke dokumen Word yang sedang terbuka. Jika belum ada referensi yang dipilih, tombol berada dalam keadaan nonaktif (kursor akan menampilkan petunjuk untuk memilih minimal satu referensi di tabel).
  - **`Kutip Cepat`** — membuka *Quick Citation Picker* (jendela pemilihan sitasi ringkas untuk menulis).
  - **`Segarkan`** (`F5` saat tidak mengetik di kolom teks) — memuat ulang daftar pustaka dari basis data.
  - **`Lainnya`** — menu cepat berisi aksi pelengkap (pengelolaan panel, pintasan, dan lainnya).
- **Bilah status bawah (28 px):** menampilkan informasi jumlah referensi pada tampilan saat ini, pesan hasil aksi terakhir (misalnya hasil audit, impor, simpan metadata, atau keterangan bila Word belum terbuka), serta indikator proses latar belakang yang sedang berjalan.

### 3.3. Panel kiri — navigasi pustaka dan koleksi

Panel kiri (lebar bawaan 238 px, dapat digeser lebarnya) berisi bagian-bagian berikut:

- Bagian **`Pustaka`**:
  - `Semua Referensi` (jumlah seluruh referensi aktif ditampilkan di kanan label)
  - `Belum Dikoleksikan` (referensi yang belum dimasukkan ke koleksi mana pun)
  - `Terakhir Ditambahkan`
  - `Retraksi & Peringatan` (menampilkan item yang ditandai berstatus retraksi atau perlu diperhatikan)
  - `Sampah` (item yang sudah dipindahkan ke Sampah tetapi belum dihapus permanen)
- Bagian **`Koleksi`**:
  - Klik **`+`** di samping judul `Koleksi` untuk membuat koleksi baru (`Buat Koleksi`).
  - Koleksi mendukung **subkoleksi bertingkat**. Klik kanan pada nama koleksi menampilkan opsi: `Buka Koleksi Ini`, `Subkoleksi Baru di Dalamnya`, `Ganti Nama Koleksi…`, dan `Hapus Koleksi…`.
  - Menghapus sebuah koleksi **tidak menghapus referensinya** dari pustaka — hanya hubungan pengelompokannya (aplikasi juga menampilkan penegasan `Menghapus koleksi tidak menghapus referensi.` pada opsi ini). Anda juga dapat melepas item dari koleksi tertentu lewat `Keluarkan Terpilih dari Koleksi Aktif`.
  - Referensi dari tabel tengah dapat **diseret langsung ke salah satu nama koleksi** di panel kiri (petunjuk teks pada pohon koleksi menjelaskan: *letakkan referensi yang diseret ke sini*).
- Bagian **`Smart Folder`** dan **`Tag`**:
  - `Smart Folder` (folder pintar berbasis aturan/filter) dan daftar `Tag` memudahkan Anda menyaring pustaka berdasarkan topik penelitian.

Di bagian bawah panel kiri terdapat kartu **`Integrasi Microsoft Word`** dengan tombol `Quick Picker` dan penunjuk versi aplikasi.

### 3.4. Panel tengah — tabel pustaka (5 kolom)

Tabel referensi di tengah menampilkan tepat **5 kolom**:

| Kolom | Isi dan cara menggunakannya |
|---|---|
| **`Status`** | Titik warna status verifikasi metadata (misalnya terverifikasi, perlu ditinjau, belum terselesaikan) beserta penanda khusus bila referensi berstatus retraksi. |
| **`Judul`** | Judul lengkap referensi. Klik baris untuk memilih satu referensi; gunakan checkbox di tabel atau kombinasi Ctrl/Shift pada klik untuk memilih beberapa referensi sekaligus. |
| **`Penulis`** | Daftar penulis secara ringkas. |
| **`Tahun`** | Tahun terbit (bisa dikosongkan bila metadata belum memuat tahun). |
| **`Jurnal`** | Nama jurnal atau wadah publikasi. |

- **Mengurutkan tabel:** empat kolom berjudul teks — **`Judul`**, **`Penulis`**, **`Tahun`**, dan **`Jurnal`** — dapat diklik untuk mengganti urutan menaik (*ascending*) atau menurun (*descending*). Indikator arah urutan digambar di samping teks judul kolom yang sedang aktif tanpa menggeser posisi teks judul. Kolom **`Status`** berisi indikator titik warna status pada baris data, dan label headernya (`Status`) diselaraskan secara horizontal dengan letak teks/konten kolom tersebut.
- **Menu konteks klik kanan:** klik kanan pada baris tabel membuka menu cepat tanpa harus berpindah ke bilah menu atas (aksi umum seperti salin sitasi, salin DOI, buka DOI di browser, status baca, menambahkan ke koleksi, mengedit metadata, serta memindahkan ke Sampah — ketersediaan tiap aksi bergantung pada apakah Anda sedang berada di Sampah atau tampilan biasa).
- **Pencarian cepat:** tekan **`Ctrl+F`** (atau klik kolom pencarian di bagian atas tabel) dan ketik sebagian judul, penulis, DOI, tag, atau isi catatan. Pencarian memfilter tampilan tabel secara langsung. Untuk menghapus filter pencarian, tekan **`Esc`** saat tidak ada modal terbuka, atau pilih `Tampilan → Reset Semua Filter Pencarian`.
- **Navigasi keyboard pada tabel:** tombol panah `↑` dan `↓` memindahkan seleksi baris demi baris; `Enter` membuka tab `Detail & Edit` referensi yang dipilih; `Delete` memindahkan item terpilih ke Sampah (atau membuka konfirmasi hapus permanen bila Anda sedang berada di dalam tampilan `Sampah`). Semua tombol navigasi/pintasan ini tidak aktif saat kursor Anda sedang mengetik di dalam kolom teks (`Ctrl+F` tetap berfungsi untuk memfokuskan kolom pencarian).

### 3.5. Panel kanan (`Pratinjau`, `Catatan`, `Detail & Edit`)

Panel kanan menampilkan rincian referensi yang sedang dipilih (lebar bawaan 368 px; dapat digeser antara 300–600 px). Di bagian atasnya tampil kartu ringkas berisi status metadata, tipe referensi, dan judul referensi terpilih, diikuti tiga tombol tab: **`Pratinjau`**, **`Catatan`**, dan **`Detail & Edit`**.

#### Tab `Pratinjau`
Menampilkan pratinjau format referensi yang dihasilkan mesin CSL aktif beserta tombol aksi langsung di bawahnya:

- **Dropdown jenis pratinjau** di baris atas tab `Pratinjau` untuk memilih tampilan **`Sitasi (in-text)`** (kutipan di dalam kalimat), **`Daftar Pustaka`**, **`BibTeX`**, atau **`RIS`**. Pilihan yang sama juga tersedia pada menu **`Tampilan → Pratinjau Kanan`** (`Sitasi (in-text)`, `Daftar Pustaka`, `BibTeX`, `RIS`) yang sekaligus memastikan panel kanan tampil pada tab `Pratinjau`.
- Bahasa istilah sitasi pada pratinjau sitasi/daftar pustaka mengikuti pengaturan `Bahasa istilah sitasi` (`id-ID` atau `en-US`), dan format memakai gaya CSL yang sedang aktif.
- Tombol **`Salin`** di sebelah dropdown menyalin teks pratinjau tersebut ke papan klip Windows.
- Bar tombol aksi referensi di bagian tengah tab:
  - **`Edit Metadata`** — berpindah ke tab `Detail & Edit` untuk referensi ini.
  - **`Buka PDF`** — membuka lampiran PDF referensi di pembaca PDF bawaan SitasiRS. Tombol ini hanya aktif bila referensi sudah memiliki lampiran PDF; bila belum ada PDF, tombol tampil nonaktif dan petunjuk *hover*-nya menjelaskan cara melampirkan PDF atau mengunduhnya dari Open Access (tombol yang sama dengan label `Buka PDF` juga tersedia pada kartu lampiran di tab `Detail & Edit`).
  - **`Verifikasi Metadata…`** — membuka alur verifikasi untuk membandingkan metadata referensi ini dengan katalog/metadata online.
  - **`Buka Artikel`** — membuka DOI atau URL artikel di peramban (*browser*) bawaan sistem (aktif bila referensi mempunyai DOI atau alamat URL).
- Tombol **`Unduh PDF Open Access`** di bagian bawah — mencari PDF akses terbuka resmi melalui **Unpaywall dan OpenAlex** (pekerjaan dilakukan di latar belakang; berkas yang berhasil ditemukan disimpan terlebih dahulu ke folder `cache/oa_download/` di dalam folder data lalu diproses sebagai lampiran PDF). **Catatan penting:** tombol ini membutuhkan **DOI** yang terisi — bila kolom DOI referensi kosong, aplikasi menampilkan pesan jelas di bilah status yang meminta Anda mengisi DOI di `Detail & Edit` terlebih dahulu.

#### Tab `Catatan`
Catatan penelitian disimpan terpisah per referensi di basis data lokal (bukan menimpa field abstrak):
- Isian **nomor halaman PDF** (`DragValue` angka — isi `0` bila catatan tidak merujuk ke nomor halaman tertentu).
- Bila pembaca PDF bawaan sedang terbuka untuk referensi tersebut, tombol **`Pakai halaman PDF aktif`** mengisi nomor halaman otomatis sesuai halaman PDF yang sedang Anda baca.
- Kolom **`Kutipan dari teks PDF (opsional)`** untuk menyalin kutipan mentah dari artikel, dan kolom **`Catatan Anda`** untuk tulisan ringkasan Anda sendiri.
- Tombol utama **`Simpan Catatan`** menyimpan catatan baru. Setiap catatan tersimpan muncul sebagai kartu pada bagian **`Catatan Tersimpan`** lengkap dengan label halaman (`Halaman X` atau `Umum (tanpa halaman)`), kutipan, dan isi catatan, serta tombol kecil:
  - **`Salin`** — menyalin kutipan beserta teks sitasinya ke papan klip.
  - **`Edit`** — memuat catatan itu kembali ke formulir atas (judul formulir berubah menjadi `Ubah Catatan` dan tombol simpan menjadi **`Simpan Edit Catatan`**, plus tombol **`Batal`** untuk membatalkan mode edit tanpa menambah baris baru).
  - **`Hapus`** — menghapus catatan tersebut dari basis data.
- Catatan yang tersimpan juga ikut dapat ditemukan lewat kotak pencarian pustaka.

#### Tab `Detail & Edit`
Berisi formulir metadata referensi terpilih yang dibagi menjadi **4 kelompok yang dapat dibuka/ditutup (CollapsingHeader)**, dan **keempatnya terbuka secara bawaan**:
1. **`Informasi Utama`** — judul, penulis, tahun, jenis referensi, dan informasi inti lainnya.
2. **`Detail Publikasi`** — nama jurnal/konferensi/penerbit, volume, nomor/issue, halaman, dan rincian terbit.
3. **`Pengidentifikasi, Tag & Abstrak`** — DOI dan pengenal lain, tag, abstrak, dan tautan URL.
4. **`Berkas & Lampiran PDF`** — daftar PDF yang sudah terlampir pada referensi beserta tombol **`Buka PDF`** (membuka PDF di pembaca bawaan SitasiRS), **`Ubah Nama`** (mengganti nama berkas salinan PDF sesuai pola penamaan yang dipilih, dan menampilkan pesan jelas bila nama sudah sesuai pola), serta **`Di Folder`** (membuka lokasi file PDF di File Explorer / pengelola berkas sistem). Bila belum ada PDF, tampil keterangan `Belum ada PDF yang terlampir.`

Di bagian bawah kelompok lampiran tersedia kolom **`Lampirkan PDF baru`** (ketik/tempel lokasi file `.pdf` atau gunakan tombol **`Telusuri…`** untuk memilih dari jendela berkas) dan tombol **`Lampirkan PDF`**. File PDF yang dilampirkan disalin ke folder penyimpanan `pdfs/` SitasiRS (dengan penamaan yang mengikuti aturan aplikasi) dan didaftarkan pada tabel lampiran di basis data.

- **Cara mengisi kolom Penulis:** tulis **satu penulis per baris**. Anda dapat memakai pola `NamaBelakang, NamaDepan` (contoh: `Mukhlis, A.` atau `Salman, Fairuz`) maupun satu nama lengkap pada barisnya tersendiri.
- **Jenis referensi:** dipilih dari dropdown yang berisi 15 tipe item standar CSL berbasis ID `ItemType` (`article-journal` — artikel jurnal, `book`, `chapter`, `paper-conference`, `preprint`, `thesis`, `report`, `webpage`, `dataset`, `article-newspaper`, `article-magazine`, `review`, `manuscript`, `document`, dan `article`). Catatan kecil mesin CSL: `preprint` diteruskan ke mesin CSL sebagai tipe `manuscript` dengan `genre: preprint` sesuai konvensi pemodelan CSL.
- **Bar tombol tetap (*sticky footer*) di bagian bawah panel kanan** (selalu berada di luar area gulir, sehingga tidak pernah terpotong atau tertinggal saat menggulir formulir ke bawah):
  - **`Simpan Perubahan`** — menyimpan perubahan metadata dan tag referensi terpilih ke basis data `library.sqlite`, memperbarui tampilan tabel dan pratinjau sitasi, dan menjalankan sinkronisasi otomatis `.bib`/`.yml` bila fitur tersebut diaktifkan.
  - **`Batalkan Perubahan`** — mengembalikan semua isian formulir ke metadata yang terakhir tersimpan (tanpa mengubah isi basis data), dan memberi keterangan `Formulir dikembalikan ke metadata tersimpan.`

---

## 4. Pengaturan (6 Bagian)

Buka Pengaturan lewat tombol roda gigi di kanan bilah menu, menu **`File → Pengaturan…`**, atau menu **`Bantuan → Pengaturan…`**.

Jendela modal **`Pengaturan Aplikasi`** dirancang dengan latar lembut, lebar kolom label dan kontrol yang konsisten, dan pembagian **6 bagian** dengan penjelasan bantuannya dalam bahasa sehari-hari (bukan istilah internal pemrograman):

| No | Judul bagian | Isi yang dapat Anda atur |
|---|---|---|
| 1 | **`Tampilan & Bahasa`** | **Bahasa antarmuka** (`Indonesia` atau `English`) dengan tombol pilihan tersegmentasi; **Tema Warna** (`Terang`, `Gelap`, atau `Kertas Sepia`); **Tampilan baris padat** (baris tabel lebih ramping agar satu layar memuat lebih banyak referensi); **Tautan DOI aktif** (opsi menampilkan DOI dalam format URL pada pratinjau). |
| 2 | **`Gaya Sitasi`** | Memilih **gaya sitasi (CSL)** yang sedang aktif dari daftar gaya yang tersedia (termasuk gaya kustom Anda dari folder `csl_styles/` bila terdeteksi) dan mengatur **`Bahasa istilah sitasi`** (`Bahasa Indonesia` untuk `id-ID`, atau `English (US)` untuk `en-US`). Pilihan ini dipakai saat memformat kutipan di pratinjau dan dokumen. |
| 3 | **`Penamaan & Penyimpanan PDF`** | Mengatur **`Pola nama file PDF`** (kolom teks pola nama berkas, contoh pola bawaan `{year}_{first_author}`, dengan catatan token pola yang tersedia: `{year}` untuk tahun, `{first_author}` untuk penulis pertama, `{short_title}` untuk potongan judul pendek, dan `{citekey}` untuk kunci sitasi), baris **Contoh cepat pola** untuk memilih pola siap pakai secara sekali klik, opsi pengalih **`Ubah nama PDF otomatis`** (mengganti nama file salinan PDF secara otomatis sesuai pola ini saat metadata disimpan), serta opsi pengalih **`Kelompokkan PDF per tahun`** (menaruh salinan PDF di dalam subfolder tahun di bawah folder `pdfs/`). |
| 4 | **`Word & Jendela`** | Dropdown **`Pintasan di Microsoft Word`** dengan empat pilihan tombol pemicu: **`Alt+M`** (bawaan), **`Alt+Shift+M`**, **`Ctrl+Shift+M`**, dan **`F9`**, disertai penjelasan bahwa pintasan ini hanya berfungsi saat jendela dokumen Microsoft Word sedang berada di depan, serta catatan *"Pintasan Word baru berlaku setelah pengaturan disimpan."* Baris berikutnya menampilkan label **`Minimalkan ke baki sistem`** di semua sistem operasi, dengan kotak centang yang **aktif (dapat dicentang) di Windows** dan **nonaktif (*disabled*) di sistem operasi selain Windows**. Catatan kecil di bawahnya berbunyi *"Saat ditutup aplikasi tetap di baki; klik ikon baki untuk membuka."* pada Windows, dan *"Baki sistem khusus perangkat Windows."* pada non-Windows. |
| 5 | **`Sinkronisasi Otomatis`** | Opsi auto-sync berkas **BibTeX (`.bib`)** dan **Hayagriva (`.yml`)** ke folder `exports/` (tepatnya folder `exports/` di bawah folder data Anda) setiap kali pustaka berubah, berguna untuk alur kerja LaTeX, Pandoc, atau Typst. |
| 6 | **`Layanan Metadata`** | Pengaturan akses layanan metadata dan PDF online: **`Email layanan katalog`** (alamat email opsional yang dikirim sebagai identitas `polite pool` pada permintaan layanan seperti Crossref/OpenAlex/Unpaywall — di UI tertulis catatan penegasan: *"Email bersifat opsional dan tidak pernah ditampilkan di dokumen."*), kolom kunci API opsional **`OpenAlex API`** dan **`Semantic Scholar API`**, serta tiga parameter batas keamanan jaringan berupa penggeser/pemilih nilai: **`Batas ukuran respons web`** (rentang yang tertera: `1–64 MB`), **`Batas waktu tunggu`** (rentang `1–120 detik`), dan **`Batas unduh PDF`** (rentang `10–500 MB`). |

**Cara kerja tombol dan tombol pintasan pada modal Pengaturan:**
- Bagian isi pengaturan berada di dalam satu area gulir (*scroll area*) utama yang tingginya disesuaikan layar, sedangkan bar tombol paling bawah **`Simpan Pengaturan`** dan **`Batal`** (beserta pengingat `Esc untuk batal`) sengaja diletakkan **di luar area gulir** sehingga selalu tampak di layar tanpa perlu menggulir sampai ke bawah.
- **`Simpan Pengaturan`** menyimpan seluruh perubahan sekaligus ke folder data Anda, **menerapkannya segera ke sesi aplikasi** (termasuk tema warna, bahasa antarmuka, kepadatan baris, mode tampilan DOI, gaya sitasi, dan pengikatan ulang pintasan Word bila tombol pintasannya berubah), menutup modal, dan memicu auto-sync `.bib`/`.yml` bila Anda mengaktifkannya.
- **`Batal`**, tombol **×** di pojok kanan atas modal, atau tombol **`Esc`** (selama Quick Picker tidak sedang terbuka) menutup Pengaturan dan membuang perubahan draf sehingga pengaturan yang sedang aktif tidak berubah.
- Opsi pilihan yang panjang memakai *dropdown* berlebar terukur dan pemendekan teks (truncation) yang rapi sehingga jendela tidak melebar melampaui batas layar.

---

## 5. Menambah dan Mengimpor Referensi

### 5.1. Quick Add — tambah cepat dari DOI, PMID, atau judul (`Ctrl+Shift+A`)

1. Klik tombol **`Quick Add`** di bilah alat, tekan **`Ctrl+Shift+A`**, atau pilih **`File → Tambah via DOI / PMID / Judul…`**.
2. Pada kolom berlabel `DOI, URL DOI, PMID, atau judul artikel:`, masukkan salah satu dari:
   - **DOI** murni (`10.1093/jopart/muag033`) atau **URL DOI** (`https://doi.org/10.1093/jopart/muag033`).
   - **PMID** (nomor PubMed, misalnya dari PubMed/NCBI).
   - **Judul lengkap artikel** (untuk dicarikan kandidat metadata melalui layanan pencarian bibliografi online).
3. Pilih opsional **`Koleksi tujuan`** agar referensi hasil pencarian langsung dimasukkan ke koleksi tertentu, lalu **tekan `Enter`** di dalam kolom isian (atau klik tombol tambah di bagian bawah dialog).
4. Hasil pencarian dijalankan melalui pekerja latar belakang agar aplikasi tidak membeku. Pesan status pada bilah status memperbarui Anda saat referensi berhasil diambil dan ditambahkan, atau bila koneksi layanan sedang menolak permintaan (kuota/rate limit).

**Layanan metadata yang didukung (dipilih otomatis sesuai jenis input):**
Crossref, DataCite, OpenAlex, Open Library (ISBN buku), Google Books (ISBN), arXiv, PubMed, Semantic Scholar, dan penangkapan tag meta HTML `citation_*` (pola metadata standar yang banyak dipakai situs jurnal Open Journal Systems — OJS — di Indonesia).

Semua pengambilan metadata dilakukan secara **bertahap dan mengikuti batas kecepatan (*rate limiting*)** yang wajar untuk tiap layanan (misalnya jeda antar permintaan untuk arXiv dan penghormatan batas laju PubMed). Anda dapat memasukkan alamat email pada kolom **`Email layanan katalog`** (identitas `polite pool` untuk layanan katalog) dan kunci API pribadi opsional pada kolom **`OpenAlex API`** serta **`Semantic Scholar API`** di `Pengaturan → Layanan Metadata` agar permintaan Anda diperlakukan lebih stabil oleh penyedia layanan. SitasiRS **tidak mengambil halaman Google Scholar dengan scraping** dan **tidak mengunduh PDF dari Sci-Hub**.

### 5.2. `Tambah Referensi Manual` (`Ctrl+Shift+M`)

Jendela formulir manual ini dipakai untuk artikel lama yang belum terindeks DOI, buku lokal, laporan penelitian, dokumen kebijakan, atau referensi apa pun yang ingin Anda ketik sendiri:

1. Tekan **`Ctrl+Shift+M`**, klik **`Manual`** di bilah alat, atau pilih **`File → Tambah Item Manual…`**.
2. Jendela berjudul **`Tambah Referensi Manual`** akan terbuka. Isiannya memakai komponen formulir yang **sama persis** dengan tab `Detail & Edit` di panel kanan (`Informasi Utama`, publikasi, pengidentifikasi/tag/abstrak, dan lainnya), sehingga cara pengisiannya seragam.
3. Aturan wajib sederhana: isi **minimal Judul atau DOI**. Bila keduanya kosong lalu Anda menekan tombol simpan, jendela **tidak menutup** dan bilah status menampilkan pesan permintaan pengisian judul/DOI.
4. Penulis diisi **satu nama per baris** (petunjuk di bawah kolom Penulis menampilkan contoh format `NamaKeluarga, Inisial`, misalnya `Mukhlis, A.`). Tag dipisahkan dengan koma.
5. Klik tombol utama **`Simpan Referensi`** di bagian bawah formulir untuk menyimpan referensi ke pustaka (dan ke koleksi tujuan yang Anda pilih, bila Anda sedang berada di tampilan koleksi tertentu). Klik **`Batalkan`** untuk menutup tanpa menyimpan.

### 5.3. Impor PDF (tunggal, banyak sekaligus, atau seret-dan-lepas)

Ada dua cara memasukkan PDF:
- Klik **`Impor PDF`** pada bilah alat (atau menu `File → Impor PDF…`) untuk memilih satu atau beberapa file `.pdf` sekaligus.
- **Tarik dan lepas (*drag-and-drop*) langsung dari File Explorer Windows** ke jendela SitasiRS. Anda boleh menjatuhkan beberapa file sekaligus:
  - File **`.pdf`** masuk ke antrean pemrosesan PDF dan jendela verifikasi metadata.
  - File bibliografi **`.bib`, `.ris`, `.enw`, `.nbib`, `.json`, `.yml` / `.yaml`** langsung diproses sebagai impor bibliografi.
  - Ekstensi lain yang tidak dikenali dilewati dengan pesan jelas di bilah status yang menyebut format yang didukung.

Apa yang dilakukan SitasiRS pada berkas PDF:
1. **Ekstraksi teks & pemeriksaan struktur PDF:** berkas dibaca dengan PDFium untuk mengambil teks halaman awal, metadata tertanam bila ada, dan DOI yang tercetak di dalam halaman. Berkas diverifikasi sebagai PDF (`%PDF-`) dengan checksum SHA-256.
2. **Deteksi PDF hasil pindai (*scan*) tanpa lapisan teks:** PDF yang merupakan pindaian gambar murni dikenali sebagai PDF pindaian dan diarahkan ke verifikasi manual. **Teknologi OCR tidak dibundel di dalam SitasiRS**, sehingga aplikasi tidak berpura-pura menebak teks dari gambar secara buta.
3. **Pencarian kandidat metadata terpercaya:** DOI yang ditemukan diverifikasi ke layanan seperti Crossref/DataCite; untuk artikel jurnal Indonesia yang halamannya menyediakan meta tag `citation_*` (umum pada OJS/SINTA), metadata dikombinasikan dengan sumber resmi tersebut dan sumber pelengkap seperti OpenAlex/Semantic Scholar. Skor keyakinan ditampilkan dan aplikasi **tidak menebak DOI pertama secara buta** bila ada lebih dari satu kandidat yang mirip — Anda diarahkan melihat perbandingan.
4. **Tahap verifikasi sebelum masuk pustaka:** referensi yang berasal dari PDF ditampilkan di alur verifikasi (Verify side-by-side) supaya Anda dapat memeriksa judul, penulis, tahun, dan DOI sebelum menyimpan dan menghubungkan file PDF tersebut ke referensi.

### 5.4. Impor format bibliografi dan migrasi dari Zotero / Mendeley

Melalui **`Tools → Impor & Migrasi (BibTeX, RIS, Zotero)…`** (atau `File → Impor Referensi (BibTeX, RIS, dll.)…`) Anda dapat mengimpor **6 format bibliografi** berikut (bisa diimpor balik hasil ekspor dengan setia pada field bibliografinya):

| Format | Ekstensi berkas |
|---|---|
| BibTeX / BibLaTeX | `.bib` |
| RIS (RefMan, Zotero, EndNote, dll.) | `.ris` |
| EndNote Tagged | `.enw` |
| PubMed / MEDLINE (NBIB) | `.nbib` |
| CSL-JSON | `.json` |
| Hayagriva YAML (Typst) — menerima baik `.yml` maupun `.yaml` | `.yml` / `.yaml` |

**Migrasi dari Zotero atau Mendeley Desktop (`.sqlite`) — dibaca hanya-baca (*READ-ONLY*):**
- Anda dapat memasukkan lokasi file `zotero.sqlite` milik Zotero atau file database `.sqlite` milik Mendeley Desktop pada bagian impor Zotero/Mendeley (tombol **`Impor Zotero`** / **`Impor Mendeley`** atau submenu `File → Impor dari Zotero / Mendeley (.sqlite)…`).
- Database aplikasi lain tersebut dibaca dari **salinan sementara** di tempat lain, bukan membuka file aslinya secara langsung — penjelasan di UI menyatakannya secara tegas: database asli Zotero/Mendeley Anda **tidak pernah diubah maupun dibuka langsung**.
- Isi database Zotero/Mendeley sedang dibaca di latar belakang dengan pesan progres pada status aplikasi; referensi baru ditambahkan ke pustaka Anda tanpa menghapus koleksi referensi yang sudah ada.

---

## 6. Mengelola Pustaka, Koleksi, Tag, Catatan, dan Lampiran

- **Koleksi vs. Status Baca vs. Tag:**
  - Sebuah referensi dapat dimasukkan ke satu atau beberapa koleksi. Klik kanan atau pilih `Edit → Tambahkan ke Koleksi` (atau seret item ke nama koleksi di panel kiri).
  - `Edit → Status Baca` mengatur tanda status baca (misalnya belum dibaca / sedang dibaca / sudah dibaca — sesuai pilihan pada submenu aplikasi).
  - Tag dapat ditambah/dihapus melalui kolom Tag pada `Detail & Edit` (dipisahkan koma) dan disaring melalui bagian `Tag` di panel kiri.
- **Sampah dan keamanan penghapusan:**
  - Menekan tombol **`Delete`** atau memilih **`Pindahkan ke Sampah`** hanya memindahkan referensi ke **Sampah** (tidak langsung menghapus permanen).
  - Dari Sampah Anda bisa memilih **`Pulihkan dari Sampah`** untuk mengembalikannya ke pustaka aktif.
  - Untuk menghapus permanen gunakan `Hapus Permanen Item Terpilih…` (menu konfirmasi khusus `Hapus Permanen`) atau **`Koleksi → Kosongkan Sampah…`** yang akan meminta konfirmasi sekali lagi lewat tombol **`Kosongkan Sampah Permanen`** sebelum berkas referensi benar-benar dihapus dari basis data.
- **Undo / Redo di dalam SitasiRS:**
  - Tekan **`Ctrl+Z`** (Undo) atau **`Ctrl+Y`** / **`Ctrl+Shift+Z`** (Redo) **saat kursor tidak sedang mengetik di dalam kolom teks** (ketika mengetik teks, `Ctrl+Z` diserahkan ke fungsi batal ketik standar kotak teks). Pintasan ini juga tersedia lewat menu **`Edit → Urungkan (Undo)`** dan **`Edit → Ulangi (Redo)`**.
  - Banyak aksi perubahan pustaka (misalnya memindahkan ke Sampah atau penggabungan duplikat) dapat diurungkan kembali lewat `Edit → Urungkan (Undo)`.
- **Cadangan dan pemulihan pustaka:**
  - Pilih **`File → Cadangkan Pustaka (JSON)…`** untuk menyimpan cadangan metadata pustaka ke berkas JSON.
  - Pilih **`File → Pulihkan Cadangan (Gabungkan)…`** untuk memulihkan isi berkas cadangan tersebut dengan cara **menggabungkan** ke pustaka yang sedang ada (bukan menimpa seluruh pustaka tanpa peringatan — pemulihan menambah/menggabungkan data dari berkas cadangan).

---

## 7. Integrasi Microsoft Word Desktop

Bagian ini menjelaskan **cara kerja nyata** integrasi Word di SitasiRS agar Anda tidak salah ekspektasi.

### 7.1. Integrasi ini berjalan di mana?

- Bekerja untuk **Microsoft Word Desktop di Windows** (aplikasi Word yang terinstal di PC Windows Anda, misalnya Word 2016/2019/2021 atau Microsoft 365 versi desktop). Ini **bukan** add-in untuk Word Online, bukan untuk macOS/Linux, dan tidak mengintegrasikan dokumen Google Docs secara langsung.
- Komunikasi terjadi melalui **otomasi COM Windows** (`Word.Application`) dari aplikasi SitasiRS yang berjalan. Karena menggunakan field Word asli:
  - **Tidak perlu mengaktifkan makro (*Enable Macros*)** dan SitasiRS **tidak memasang makro maupun template `.dotm`** ke Word Anda.
  - Anda dapat membuka Word seperti biasa tanpa melihat tombol tambahan di pita (*ribbon*) Word — tombol dan jendela integrasinya ada di aplikasi SitasiRS.

### 7.2. Langkah kerja harian yang disarankan

1. **Buka Microsoft Word secara normal** — klik dua kali ikon Word seperti biasa, **jangan klik kanan lalu "Run as administrator"**.
   - **Mengapa penting (aturan izin Windows / UIPI)?** Windows menerapkan *User Interface Privilege Isolation* (UIPI). Jika Word dijalankan dengan hak Administrator sedangkan SitasiRS tidak (atau sebaliknya), Windows memblokir komunikasi antar proses dan tombol pintasan lintas aplikasi. SitasiRS menyertakan pengecekan tingkat izin dan menampilkan pesan anjuran yang jelas apabila deteksi izin menunjukkan ketidaksesuaian.
2. **Buka dokumen `.docx` Anda** di Word (bisa dokumen baru maupun skripsi/makalah yang sudah setengah jadi). Simpan dokumen dengan format `.docx` standar (bukan hanya salinan baca-saja). Jika Anda membuka dokumen dari kategori `.doc` lama (Word 97–2003), simpan dulu sebagai `.docx` modern agar bekerja dengan format OOXML dan Audit/Clean Copy.
3. **Letakkan kursor di dalam dokumen Word** pada titik di mana sitasi ingin disisipkan, lalu gunakan salah satu dari dua alur di bawah ini.

### 7.3. Alur A — Menyisipkan dari pustaka (`Sisipkan ke Word` dan menu `Word`)

1. Kembali ke jendela SitasiRS (biarkan Word tetap terbuka dengan dokumen yang sudah dipilih baris kursornya).
2. Pada tabel pustaka, **pilih atau centang satu atau beberapa referensi** yang ingin Anda kutip.
3. Tekan tombol **`Sisipkan ke Word`** di bilah alat (tombol ini hanya aktif bila ada referensi terpilih) atau pilih menu **`Word → Sisipkan Referensi Terpilih ke Word`**.
4. SitasiRS menghitung format sitasi sesuai **gaya CSL yang sedang aktif** dan mode sitasi standar (`Normal`, dengan penulis) lalu memasukkannya pada posisi kursor di dokumen Word yang sedang dibuka.
5. Perhatikan bilah status SitasiRS:
   - Bila berhasil, pesan status mengonfirmasi jumlah referensi yang berhasil dimasukkan dan teks sitasinya.
   - Bila gagal karena Word tidak terbuka atau dokumen Word belum siap/kursor tidak aktif, bilah status menampilkan pesan: *"Sisip ke Word gagal: … — pastikan Microsoft Word sedang terbuka dan kursor berada di dokumen."* Situasi ini **tidak mengotak-atik dokumen lain** dan **tidak membuat salinan palsu** — buka/fokuskan Word terlebih dahulu, pastikan kursor di halaman dokumen, lalu coba kembali.

Menu **`Word`** menyediakan tujuh item berikut dengan fungsi yang ringkas dan pasti:

| Item menu `Word` | Fungsi |
|---|---|
| `Buka Quick Citation Picker` | Membuka jendela **Quick Citation Picker** untuk mencari dan memilih referensi dengan opsi tata bahasa sitasi (dijelaskan di bagian 7.4). |
| `Sisipkan Referensi Terpilih ke Word` | Menyisipkan referensi yang sedang dipilih/dicentang pada tabel ke posisi kursor dokumen Word (setara tombol bilah alat `Sisipkan ke Word`). |
| `Perbarui Sitasi & Daftar Pustaka di Word` | Memperbarui (*refresh*) field sitasi dan daftar pustaka (`CSL_BIBLIOGRAPHY`) pada dokumen Word yang sedang dibuka mengikuti gaya CSL yang sedang aktif di SitasiRS. Berguna setelah Anda mengganti gaya dari APA ke IEEE (atau sebaliknya), mengubah metadata referensi di SitasiRS, atau menambah sitasi baru. Bilah status melaporkan jumlah sitasi dan jumlah entri daftar pustaka yang diperbarui, atau pesan kesalahan bila Word belum dibuka. |
| `Audit Dokumen .docx…` | Membuka jendela `Tools SitasiRS` pada tab **Audit .docx** untuk memeriksa berkas `.docx` dari komputer Anda secara luring (bagian 8.1). |
| `Clean Copy (Hilangkan Field CSL)…` | Membuka tab **Ekspor Clean Copy (.docx)** untuk membuat salinan `.docx` tanpa field `ADDIN` sementara dokumen asli tetap utuh (bagian 8.2). |
| `Traveling Library…` | Membuka tab **Traveling Library** untuk menarik metadata referensi dari dalam sitasi sebuah berkas `.docx` ke pustaka SitasiRS Anda (bagian 8.3). |
| `Pintasan Word Saat Ini` | Membuka dialog `Pintasan Keyboard & Tips` yang menampilkan daftar tombol pintasan aplikasi beserta status hotkey Word yang sedang berlaku saat ini. |

### 7.4. Alur B — `Kutip Cepat` (*Quick Citation Picker*)

`Kutip Cepat` adalah cara yang paling fleksibel untuk menulis kutipan karena Anda dapat memilih beberapa sumber sekaligus, mengatur mode kalimat, dan menambahkan nomor halaman sebelum menyisipkan ke Word:

1. **Cara membuka jendela Kutip Cepat (ada beberapa jalan, mana pun boleh):**
   - Saat Anda sedang mengetik di Word, tekan pintasan hotkey kontekstual **`Alt+M`** (bawaan; saat jendela dokumen Word menjadi jendela aktif/depan). SitasiRS akan membuka *Quick Citation Picker* dengan status jendela selalu di atas (*always on top*) selama picker terbuka sehingga Anda tidak perlu berganti jendela secara manual.
   - Atau dari jendela SitasiRS, klik tombol **`Kutip Cepat`** di bilah alat, klik tombol **`Quick Picker`** di kartu `Integrasi Microsoft Word` di bagian bawah panel kiri, atau pilih **`Word → Buka Quick Citation Picker`**.
2. **Cari referensi:** ketik sebagian judul, nama penulis, kata kunci, atau DOI pada kotak pencarian di bagian atas picker.
3. **Pilih satu atau beberapa referensi:**
   - Gunakan tombol panah **`↓` / `↑`** untuk menggerakkan kursor sorot pada daftar hasil.
   - Tekan **`Tab`** pada baris hasil untuk **menambahkan referensi tersebut ke daftar terpilih (multi-sitasi)** tanpa langsung menyisipkannya — Anda bisa menekan `Tab` beberapa kali pada referensi berbeda untuk mengumpulkan beberapa sumber dalam satu titik kutipan.
   - Jika daftar terpilih (multi-sitasi) masih kosong, tindakan sisip (tombol `Sisipkan Sitasi` atau `Enter`) menggunakan **referensi yang sedang disorot kursor** (`picker_cursor`). Jika daftar terpilih sudah berisi item dari tombol `Tab`, tindakan sisip memakai kumpulan item yang sudah Anda pilih tersebut (atau yang ditandai terpilih). Perhatikan peringatan berwarna yang muncul di bagian atas picker bila ada referensi terpilih yang tercatat berstatus retraksi — aplikasi sengaja memperingatkan Anda supaya Anda meninjau ulang sebelum mengutip karya yang ditarik (*retracted*).
4. **Atur tata cara sitasi (opsional, tepat di bawah pencarian):**
   - Dropdown **`Mode Sitasi`** dengan 3 pilihan:
     - **`Normal (dengan penulis)`** — contoh bentuk standar kurung `(Mukhlis, 2024)`.
     - **`Narrative (Penulis (tahun))`** — bentuk narasi menyebut nama penulis sebagai subjek kalimat (misalnya `Mukhlis (2024)`).
     - **`Tanpa Penulis ((tahun))`** — menahan nama penulis (*suppress author*) sehingga hanya tahun yang ditampilkan (berguna bila Anda sudah menulis nama penulis di kalimat dan ingin menambahkan tahun + halaman di sampingnya).
   - Kolom **`Halaman/Bab`** — isi angka halaman atau nomor bab, misalnya `23` atau `Bab 3` (petunjuk contoh muncul di isian abu-abu).
   - Kolom **`Prefiks`** — teks sebelum kutipan, misalnya `Lihat juga `.
   - Kolom **`Sufiks`** — teks setelah kutipan, misalnya `, penekanan`.
5. **Kirim hasilnya ke Word atau ke papan klip melalui tiga tombol di bagian bawah picker:**
   - **`Sisipkan Sitasi`** (atau tekan tombol **`Enter`** di keyboard saat fokus berada di dalam dialog picker): menyisipkan sitasi dengan format field CSL (`CSL_CITATION`) yang dinamis ke dokumen Microsoft Word. Pilihan mode sitasi, halaman/bab, prefiks, dan sufiks ikut dibawa dalam perintah penyisipan tersebut.
   - **`Salin Sitasi (Teks)`**: menyalin bentuk teks sitasi biasa (tanpa field CSL dinamis) ke papan klip Windows. Berguna jika Anda ingin menempel (`Ctrl+V`) teksnya secara manual ke dokumen lain, tapi ingat bahwa teks yang ditempel sebagai teks biasa tersebut tidak otomatis berubah lagi ketika Anda mengganti gaya CSL.
   - **`Buka Library Utama`**: menutup jendela Quick Citation Picker sekaligus menampilkan, mengeluarkan dari mode minimasi, dan memfokuskan jendela utama pustaka SitasiRS (pesan status di bagian bawah jendela utama menjadi *"Jendela Library Utama SitasiRS dibuka dan difokuskan."*). Sangat praktis ketika jendela utama sebelumnya disembunyikan ke baki sistem dan Anda ingin mencari atau mengelola referensi lain dengan tampilan penuh.
6. Tekan **`Esc`** untuk menutup jendela Quick Citation Picker. Selama picker terbuka, tingkat jendela aplikasi (`WindowLevel`) diatur ke `AlwaysOnTop` dan otomatis kembali ke `Normal` saat picker ditutup.

### 7.5. Pintasan keyboard kontekstual `Alt+M` (dan alternatifnya)

- **Empat tombol pilihan di Pengaturan (`Word & Jendela → Pintasan di Microsoft Word`):**
  - **`Alt+M`** (bawaan)
  - **`Alt+Shift+M`**
  - **`Ctrl+Shift+M`**
  - **`F9`**
- **Sifat kontekstual (hanya saat Word berada di depan):** pendengar (*hook*) pintasan ini dirancang kontekstual — kombinasi tersebut **hanya memicu pembukaan Quick Citation Picker bila jendela dokumen Microsoft Word sedang menjadi jendela latar depan (*foreground*)**. Ketika jendela aplikasi lain (browser, aplikasi kantor lain, pemutar media, dsb.) yang sedang berada di depan, pintasan ini **tidak diambil alih** dan aplikasi lain tetap menerima kombinasi tombolnya secara normal. Logika keputusan ini juga dilindungi oleh unit test terpisah pada modul integrasi Word.
- **Kelebihan `Ctrl+Shift+M` dan perbedaannya dengan Manual Add:** di dalam jendela SitasiRS sendiri, `Ctrl+Shift+M` adalah tombol untuk membuka jendela *Tambah Referensi Manual* (aktif hanya saat tidak ada modal terbuka). Sedangkan hotkey Word yang terpicu lewat *hook* khusus Word bekerja ketika **Word** yang berada di latar depan. Karena keduanya bergantung pada jendela mana yang sedang aktif, keduanya tidak saling mengganggu saat Anda sedang menulis di Word.
- **Mengapa `Alt+M` kadang bentrok dengan tab *Mailings* di Word?**
  - Pada Microsoft Word Desktop (khususnya tampilan bahasa Inggris), menekan tombol **`Alt`** sendirian memunculkan *KeyTips* — huruf penanda kecil pada pita menu seperti **`M`** untuk tab **`Mailings`** (*Mailings / Surat & Surat Menyurat*).
  - Akibatnya, pada sebagian komputer atau susunan keyboard tertentu, kombinasi `Alt+M` dapat tertangkap Word sebagai perintah masuk ke tab *Mailings* alih-alih sampai ke pendengar hotkey SitasiRS, atau bentrok dengan aktivasi KeyTip setelah penekanan tombol lepas.
  - **Solusi praktis:** buka **`Pengaturan → Word & Jendela`**, ubah **`Pintasan di Microsoft Word`** menjadi **`Alt+Shift+M`** lalu klik **`Simpan Pengaturan`**. Aplikasi langsung mengikat ulang hotkey ke kombinasi baru (`rebind_hotkey` dipanggil otomatis saat pilihan tombol berubah dan disimpan). Kombinasi `Alt+Shift+M` jauh lebih jarang dipakai sebagai KeyTip pita bawaan Word sehingga direkomendasikan sebagai alternatif utama bila `Alt+M` bentrok.
  - Bila ingin mencoba **`F9`**, ingat bahwa di Word tombol `F9` juga merupakan tombol bawaan Word untuk *Update Fields* (memperbarui field yang sedang dipilih) — jadi untuk penggunaan harian menulis sitasi, `Alt+M` atau `Alt+Shift+M` adalah pilihan yang paling jelas tujuan penggunaannya. Anda juga selalu bisa membuka *Quick Picker* lewat klik tombol `Kutip Cepat` tanpa bergantung pada hotkey sama sekali.

### 7.6. Jujur tentang bayangan abu-abu (*field shading*) dan kode `wdFieldAddin`

Ketika Anda menyisipkan sitasi ke dokumen Word lewat SitasiRS, sitasi tersebut disimpan sebagai **field Word (`wdFieldAddin`, kode tipe field nomor 81)** yang instruksinya berbentuk `ADDIN CSL_CITATION` diikuti data JSON sitasi serta metadata lengkap referensi (`itemData`). Daftar pustaka disimpan sebagai field **`CSL_BIBLIOGRAPHY`** (SitasiRS juga mengenali nama instruksi daftar pustaka Mendeley klasik pada dokumen yang sudah ada).

Apa artinya ini bagi tampilan dan dokumen Anda?

1. **Abu-abu itu adalah penanda layar bawaan Word, bukan warna latar teks dan bukan highlight pencetakan.**
   - Microsoft Word mewarnai latar bidang field dengan bayangan abu-abu untuk menandai bahwa potongan tulisan itu adalah sebuah field otomatis, bukan ketikan manual biasa.
   - **Bayangan ini tidak ikut tercetak ke kertas** dan tidak muncul pada dokumen PDF yang dicetak/diekspor normal dari Word.
   - Bila Anda merasa terganggu dengan abu-abu yang selalu tampak atau malah ingin melihat batas field-nya agar tidak salah menimpa sitasi, atur di Word Anda sendiri:
     **Word → File → Options → Advanced → bagian *Show document content* → dropdown `Field shading`** → pilih **`When selected`** (hanya abu-abu ketika field diklik/diseleksi — paling umum dipakai saat menulis), **`Never`** (tanpa bayangan di layar sama sekali), atau **`Always`**.
   - Pada pengaturan Word tersebut, pastikan kotak centang **`Print field codes instead of their values`** **tidak dicentang** (jika tercentang, Word malah mencetak kode perintah field di kertas!).
2. **Tombol `Alt+F9` di Word (tombol *toggle*, bukan penghapus field):**
   - Di dalam dokumen Word, tekan **`Alt+F9`** sekali untuk melihat kode instruksi field (Anda akan melihat teks kode field seperti `{ ADDIN CSL_CITATION {...} }` — pada keyboard laptop tertentu mungkin perlu menekan `Fn+Alt+F9`).
   - Tekan **`Alt+F9`** sekali lagi untuk kembali ke tampilan sitasi yang cantik (`(Mukhlis, dkk., 2024)`).
   - Menekan `Alt+F9` **tidak menghapus, tidak memutus, dan tidak merusak** sitasi atau field Word — itu hanyalah mode *toggle* tampilan kode field di Word.
3. **Mengapa ada data JSON di dalam field (`itemData`)?**
   - Data JSON (`itemData`) yang disematkan di dalam instruksi `CSL_CITATION` adalah ringkasan metadata lengkap referensi tersebut (judul, penulis, tahun, jurnal, DOI, tipe item, dsb.).
   - Keberadaan metadata yang "ikut bepergian" di dalam file `.docx` inilah yang disebut konsep ***Traveling Library***: kolega Anda bisa mengambil metadata referensi dari file Word Anda meskipun Anda tidak mengirimkan file database `library.sqlite` Anda!
4. **Pengambilan dari dokumen Mendeley Desktop lama, Zotero, atau field *content control*:**
   - SitasiRS mengenali field klasik berformat `CSL_CITATION` (SitasiRS / Mendeley Desktop klasik) maupun instruksi berpenanda Zotero (`ZOTERO_ITEM` — pembaca `.docx` menggabungkan potongan `<w:instrText>` yang terpecah di XML Word dan membuang akhiran ID acak khas Zotero `RND...` dengan benar).
   - Apa yang belum dilakukan otomatis oleh SitasiRS: format sitasi modern berbasis *Structured Document Tag* (elemen `w:sdt` pada dokumen) dapat **dilaporkan keberadaannya oleh Audit `.docx`**, tetapi SitasiRS **tidak mengklaim dapat menyegarkan/menulis ulang field *content control* modern Mendeley Cite tersebut** seperti field `CSL_CITATION` klasik. Fitur ini tetap tunduk pada hasil UAT Word Desktop nyata.

### 7.7. *Clean Copy* — menyerahkan dokumen ke dosen/reviewer tanpa mengunci dokumen

Apakah Anda perlu menyerahkan naskah yang sudah selesai dalam bentuk teks mati supaya editor jurnal tidak bingung dengan field `ADDIN`?

- Pilih **`Word → Clean Copy (Hilangkan Field CSL)…`** atau **`Tools → Clean Copy…`** (keduanya membuka tab **Ekspor Clean Copy (.docx)** pada jendela `Tools SitasiRS`).
- Anda dapat memilih file `.docx` sumber dari komputer (`File .docx sumber` + tombol penjelajah berkas) atau memakai tombol **`Dari Word yang Sedang Terbuka (via Snapshot)`** (untuk keperluan tombol snapshot ini, aplikasi terlebih dahulu meminta Word menyimpan salinan sementara dari dokumen yang sedang terbuka, lalu memproses salinan tersebut — dokumen asli di Word Anda tetap memiliki field lengkap).
- Tentukan lokasi simpan **`Tujuan .docx`** atau biarkan kosong agar otomatis memakai pola penamaan **`namafile_asli_clean.docx`** (selanjutnya tombol aksi **`Buat Clean Copy (.docx)`**).
- Hasilnya: **semua instruksi field `ADDIN` di-unlink (dilepas pengikatan field-nya)** menjadi teks biasa, sementara **bentuk miring (*italic*) nama jurnal dan teks hasil tampilan sitasi tetap utuh**. Pada pengujian otomatis di CI Windows dengan fixture `.docx` Zotero, 3 field `ADDIN` berhasil dilepas dengan teks `(Pratama, 2019)` tetap tampil sebagai teks biasa dan **file `.docx` sumber terbukti tidak berubah satu byte pun**.

### 7.8. Pembatalan satu langkah (`Ctrl+Z`) di dokumen Word

- Aksi yang dilakukan SitasiRS ke Word (seperti penyisipan sitasi, penyisipan daftar pustaka, penggantian gaya, dan penyegaran/refresh dokumen) dirancang dibungkus menjadi satu kelompok pembatalan (*undo scope*) di sisi Word. Tujuannya agar satu tindakan dari SitasiRS dapat dibatalkan dengan menekan **`Ctrl+Z` sekali di dalam jendela Word**.
- Namun karena perilaku undo bergantung pada cara Microsoft Word Desktop mengelola riwayat *undo* pada dokumen dan versi Word tertentu, fitur ini secara tegas dikategorikan sebagai **`needs-manual-uat`** — jadi uji pada salinan dokumen uji `.docx` Anda (bukan langsung pada skripsi utama yang belum dicadangkan) dengan mencoba satu penyisipan lalu menekan `Ctrl+Z` satu kali di Word.

---

## 8. Alat Dokumen `.docx`, Duplikat, Retraksi, dan Sinkronisasi Bibliografi

Menu **`Tools`** membuka beberapa pintu ke jendela alat bantu `Tools SitasiRS`. Jendela ini memiliki bar tab di bagian atasnya (dapat digulir mendatar bila lebar jendela tidak cukup) dengan 6 tab:

1. `Audit .docx`
2. `Ekspor Clean Copy (.docx)`
3. `Traveling Library`
4. `Cek Retraksi (CSV Retraction Watch Lokal)`
5. `Impor Berkas`
6. `Ekspor Pustaka`

Isi utama tiap tab berada di dalam satu area gulir vertikal yang tingginya dibatasi proporsional terhadap layar (maksimal 480 px), sehingga tombol-tombol aksi utama tetap mudah dijangkau.

### 8.1. Audit Dokumen `.docx` (tab `Audit .docx`)

Audit adalah cara memeriksa kesehatan referensi sebuah naskah Word dari luar dokumen — **murni membaca berkas `.docx` secara luring**, tidak memerlukan aplikasi Word sedang terbuka dan tidak mengubah berkas yang diperiksa:

1. Buka `Tools → Audit Dokumen .docx…` atau `Word → Audit Dokumen .docx…`.
2. Isi lokasi file `.docx` pada kolom input (atau tombol `Browse...` bila ingin memilih lewat File Explorer).
3. Klik **`Jalankan Audit .docx`**.
4. Ringkasan hasil dan laporan lengkap akan tampil pada tab tersebut, antara lain:
   - Jumlah total field sitasi yang ditemukan.
   - Daftar referensi berstatus retraksi yang ikut terkutip di naskah (dicek terhadap status pustaka Anda dan indeks CSV Retraction Watch bila jalur CSV sudah terisi).
   - Referensi dari pustaka yang belum terkutip, daftar sitasi yang kurang metadata penting, serta keberadaan field Zotero/Mendeley versi lama atau bentuk lain.
5. Untuk menyimpan hasil laporan dalam bentuk dokumen Word yang rapi agar bisa diserahkan ke pembimbing/dosen, klik **`Simpan Laporan (.docx)`** (muncul setelah audit berhasil dijalankan). File laporan disimpan sebagai `Laporan_Audit_SitasiRS.docx` di dalam folder `exports/` aplikasi — hasil ini sudah diuji dibuat dan dibaca ulang oleh pengujian CI Windows.

### 8.2. *Traveling Library* — menyalin metadata referensi dari Word orang lain (tab `Traveling Library`)

Fitur yang sangat berguna bagi mahasiswa: seorang pembimbing atau teman mengirimkan berkas `.docx` yang di dalamnya sudah terdapat kutipan Zotero (dengan `ZOTERO_ITEM`) atau kutipan Mendeley Desktop klasik/SitasiRS (dengan `CSL_CITATION` yang membawa `itemData`), lalu Anda ingin memasukkan referensi-referensi itu ke pustaka SitasiRS Anda tanpa mengetik ulang satu per satu.

1. Buka `Word → Traveling Library…` atau `Tools → Traveling Library…`.
2. Masukkan lokasi file `.docx` tersebut pada kolom input.
3. Klik **`Impor .docx (Traveling Library)`**.
4. SitasiRS membaca field sitasi di dalam berkas `.docx` tersebut dan mengambil objek metadata tertanamnya (`itemData`), lalu:
   - Menambahkan referensi baru yang belum Anda miliki ke basis data pustaka Anda.
   - Melewati (*skip*) item yang terdeteksi sebagai duplikat dari referensi yang sudah ada di pustaka Anda (tidak menggandakannya).
   - Menampilkan ringkasan hasil jumlah field yang diperiksa, jumlah referensi baru yang diimpor, dan jumlah duplikat yang dilewati pada pesan hasil.

### 8.3. Pengecekan retraksi dengan CSV Retraction Watch luring (tab `Cek Retraksi (CSV Retraction Watch Lokal)` atau `Tools → Basis Data Retraksi…`)

- Fitur ini bekerja **100% luring (offline) dan deterministik** memakai **berkas CSV Retraction Watch milik Anda sendiri** — aplikasi tidak mengambil data Retraction Watch melalui *scraping* atau mengambil secara diam-diam dari internet.
- Cara memakai:
  1. Letakkan snapshot CSV Retraction Watch Anda (misalnya unduhan resmi `retraction-watch.csv`) di dalam subfolder **`retraction_watch/`** yang berada di dalam **folder data** aplikasi (`<folder data>/retraction_watch/`). Anda dapat melihat nama folder lengkapnya pada baris `Folder lokal: ...` di dalam tab ini.
  2. File `.csv` yang Anda simpan di folder itu akan terdeteksi otomatis dan ditampilkan sebagai daftar tombol **`Gunakan CSV lokal: <namafile.csv>`** — klik salah satu tombol itu untuk mengisi path CSV tersebut ke kolom jalur (atau isi path secara manual pada kolom input dan klik `Browse...` bila file Anda berada di folder lain).
  3. Klik **`Jalankan Cek Retraksi`**.
  4. Aplikasi membaca indeks DOI dari CSV tersebut lalu memeriksa seluruh referensi pustaka Anda. Referensi yang DOI-nya cocok diperbarui status retraksinya (`Retracted`, `Expression of Concern`/`EoC`, atau koreksi sesuai isi kolom CSV, tersimpan di basis data beserta catatan alasan `RetractionNature`/`Reason` dari CSV dan penanda di kolom `Status` tabel serta tampilan kategori `Retraksi & Peringatan` di sidebar). Ringkasan jumlah DOI dalam CSV dan jumlah referensi yang cocok ditampilkan pada pesan hasil.

### 8.4. Verifikasi metadata massal dan pembersihan duplikat

- **`Tools → Verifikasi Metadata Terpilih…`** (juga `Edit → Verifikasi Metadata Online…`): menjalankan pengecekan ulang metadata online (DOI/bibliografi) terhadap item yang Anda pilih untuk memperbaiki informasi yang belum lengkap atau salah ketik.
- **`Tools → Pindai & Gabungkan Duplikat…`**: membuka jendela pemindai duplikat yang mencari pasangan referensi yang tampaknya sama (berdasarkan kemiripan metadata judul, DOI, dll.) lalu memberi tahu Anda alasan mengapa dua entri dianggap duplikat dan field apa saja yang dapat diperkaya dari entri lain.
  - Anda dapat menggabungkan pasangan satu per satu lewat tombol **`Gabungkan ke Item Kiri`** pada masing-masing kartu saran.
  - Atau klik **`Gabungkan Semua Pasangan`** untuk menggabungkan seluruh saran yang terdaftar. Item yang digabung akan menyerap metadata tambahan ke item utama (*keep*), sedangkan salinan duplikatnya **dipindahkan ke Sampah (bukan dihapus permanen) dan dapat di-Undo**. Pesan status merangkum berapa pasangan berhasil digabung dan memunculkan pesan kesalahan bila ada pasangan yang gagal.

### 8.5. Ekspor pustaka dan auto-sync untuk LaTeX / Pandoc / Typst (tab `Ekspor Pustaka`)

Buka lewat **`Tools → Ekspor Pustaka & Sinkronisasi…`** atau menu **`File → Ekspor & Sinkronisasi BibTeX / YAML…`**:

- Pilih cakupan data yang ingin diekspor lewat checkbox: mengekspor seluruh pustaka aktif, atau hanya referensi yang sedang Anda centang/pilih (atau mengikuti hasil filter tampilan saat ini bila tidak ada yang dipilih).
- Pilih **`Format`** dari enam format bibliografi: `BibTeX / BibLaTeX` (`.bib`), `RIS / RefMan` (`.ris`), `EndNote Tagged` (`.enw`), `PubMed / NBIB` (`.nbib`), `CSL-JSON` (`.json`), dan `Hayagriva YAML (Typst)` (`.yml`).
- Isi lokasi **File tujuan** (atau biarkan kosong untuk menyimpan ke `references.<ext>` di dalam folder `exports/` bawaan) lalu klik tombol **`Ekspor Pustaka`**. Bilah pesan status di tab tersebut mengonfirmasi jumlah referensi, tujuan berkas, dan format yang ditulis (`Berhasil mengekspor ... referensi ke ... (...)`). Anda juga bisa melakukan ekspor lewat menu `File` (`Ekspor Referensi Terpilih`, `Ekspor Hasil Tampilan Saat Ini`, atau `Ekspor Seluruh Pustaka` yang menyediakan format-format di atas).
- Bagian bawah tab `Ekspor Pustaka` berisi **Auto-Sync Bibliografi untuk LaTeX / Pandoc / Typst**:
  - Opsi checkbox **`Auto-sync BibTeX (.bib) ke exports/`** dan **`Auto-sync Hayagriva (.yml) ke exports/`**.
  - Begitu salah satu dicentang/dimatikan, pilihan itu disimpan segera ke konfigurasi pengaturan dan proses sinkronisasi berjalan di **utas latar belakang (non-blocking — aplikasi tidak macet)**. Selama sinkronisasi sedang berjalan, status diperbarui otomatis dan tombol sync manual sementara dinonaktifkan agar tidak terjadi proses ganda bertumpuk.
  - Tombol **`Sinkronkan references.bib & references.yml Sekarang`** memicu penulisan ulang berkas `exports/references.bib` dan `exports/references.yml` secara manual sesuai isi pustaka terkini. (Fungsionalitas penulisan berkas ini telah lulus pengujian klik UI di CI Windows: berkas `.bib` dan `.yml` terbentuk di `exports/` dan memuat judul referensi yang diuji.)

---

## 9. Baki Sistem Windows (System Tray)

> **Perbedaan versi:** Baki sistem **tersedia pada paket yang dibangun dari kode sumber terbaru yang sudah memuat fitur ini** (bukan pada rilis publik `v0.2.0` yang sudah terbit lebih dulu, dan bukan di Windows CI build yang tidak memuat commit baki sistem). Di Windows, perilaku baki sistem ini bekerja memakai API sistem asli Windows (`Shell_NotifyIconW`, jendela pesan tersembunyi khusus pada *thread* tersendiri, dan menu konteks popup) **tanpa menambah dependensi krate Cargo baru**.

### Cara kerja baki sistem di Windows:

1. **Pengaturan tombol tutup (X) — minimalkan ke baki sistem secara bawaan:**
   - Opsi bawaan aplikasi (`minimize_to_tray = true`, dapat diubah di **`Pengaturan → Word & Jendela`** lewat kotak centang **"Minimalkan ke baki sistem"** pada Windows) membuat tombol **tutup (`X`)** jendela utama — baik tombol X pada bilah judul kustom aplikasi maupun tombol tutup jendela dari sistem Windows — *menyembunyikan jendela ke baki sistem (system tray / area notifikasi di pojok kanan bawah taskbar Windows)*, bukan langsung mematikan aplikasi. Ketika opsi ini aktif, arahkan kursor ke tombol `X` pada bilah judul atas aplikasi dan Anda akan melihat tooltip penjelas: *"Sembunyikan ke baki sistem (keluar lewat File → Keluar atau Ctrl+Q)"*.
   - Setiap kali jendela disembunyikan ke baki, aplikasi memasang ikon baki (`Shell_NotifyIconW` dengan tooltip nama **`SitasiRS`**) dan — hanya pada pemasangan ikon pertama dalam satu proses aplikasi — menampilkan pemberitahuan balon Windows satu kali berisi penjelasan singkat: *"Aplikasi tetap berjalan di baki sistem. Klik ikon ini untuk membuka kembali."* (Dengan demikian Anda tahu aplikasi masih berjalan dan tidak terhapus begitu saja.)
   - **Kapan ikon baki terlihat di taskbar:** ikon baki hanya ditampilkan **selama jendela utama sedang disembunyikan ke baki**. Begitu jendela dipulihkan kembali tampil di desktop, ikon baki dilepas dari taskbar agar tidak menumpuk ikon yang tidak diperlukan — dan akan muncul lagi di baki sistem setiap kali Anda menekan tombol `X` untuk menyembunyikan jendela lagi.
   - **Perlindungan bila ikon baki tidak tersedia (graceful fallback):** jika karena suatu alasan ikon baki Windows **gagal dibuat/dipasang**, aplikasi **tidak akan menyembunyikan jendela ke tempat yang tak terjangkau** — sebagai gantinya jendela **diminimalkan ke taskbar biasa** dan bilah status menampilkan pesan jujur: `Baki sistem tidak tersedia di perangkat ini — jendela diminimalkan.` Demikian juga, opsi baki sistem di luar Windows berperilaku meminimalkan ke taskbar.

2. **Cara membuka kembali jendela utama dari baki sistem (tiga cara):**
   - **Klik kiri** (atau klik kiri dua kali) pada ikon `SitasiRS` di baki sistem Windows — jendela utama langsung dimunculkan kembali (`Visible(true)`), dikeluarkan dari status minimized (`Minimized(false)`), dan diberi fokus, lalu ikon baki dilepas karena jendela sudah tampil normal.
   - **Klik kanan** pada ikon baki untuk membuka menu kecil berisi dua pilihan:
     - **`Buka SitasiRS`** — memunculkan kembali jendela utama dengan efek yang sama seperti klik kiri (dan ikon baki dibersihkan dari taskbar setelah jendela pulih).
     - **`Keluar`** — keluar sepenuhnya dari aplikasi (lihat poin 3).
   - Menekan hotkey Word (`Alt+M` atau tombol pilihan Anda) ketika Word berada di depan **juga memunculkan kembali** SitasiRS dari baki (bila sedang disembunyikan) dan langsung membuka *Quick Citation Picker*.

3. **Cara keluar sepenuhnya (*full quit*) dan membersihkan ikon:**
   - Penting: jika opsi `Minimalkan ke baki sistem` sedang aktif, menutup jendela lewat `X` **bukan** cara keluar sepenuhnya — aplikasi tetap hidup di baki agar pintasan Word bisa terus dipakai kapan pun.
   - Untuk benar-benar keluar dan menutup proses aplikasi, gunakan salah satu jalan resmi berikut:
     - Menu **`File → Keluar`** (pintasan **`Ctrl+Q`**), atau
     - Klik kanan ikon baki lalu pilih **`Keluar`**.
   - Pada ketiga jalur keluar ini aplikasi memasang penanda keluar paksa (`force_quit`) dan mengirim perintah tutup jendela sehingga pengaman "tutup → sembunyikan ke baki" dilewati. Aplikasi kemudian membersihkan ikon dari baki sistem (`Shell_NotifyIconW` dengan `NIM_DELETE` lewat fungsi `remove_tray_icon()` dan pemberhentian utas pesan `shutdown()` juga dipanggil saat aplikasi keluar pada `on_exit`), melakukan *checkpoint* WAL basis data agar tulisan tersimpan rapi ke `library.sqlite`, dan proses keluar dengan bersih.
   - **Bila Anda mematikan opsi `"Minimalkan ke baki sistem"` di Pengaturan** lalu menekan **`Simpan Pengaturan`**, maka klik **X** pun akan langsung menutup aplikasi sepenuhnya (tanpa masuk ke baki sistem).

---

## 10. Pintasan Keyboard

### Pintasan di dalam jendela SitasiRS

Daftar berikut sesuai dengan fungsi `handle_keyboard_shortcuts` dan dialog **`Pintasan Keyboard & Tips`** (dapat dibuka melalui **`Bantuan → Pintasan Keyboard…`** atau **`Word → Pintasan Word Saat Ini`**):

| Tombol | Fungsi |
|---|---|
| **`Ctrl+F`** | Memfokuskan kolom pencarian pustaka (tetap berfungsi meskipun sedang membuka dialog). |
| **`Ctrl+Shift+A`** | Membuka dialog Quick Add (`DOI / PMID / Judul`), aktif bila tidak ada jendela modal lain yang terbuka. |
| **`Ctrl+Shift+M`** | Membuka jendela formulir `Tambah Referensi Manual` (aktif bila tidak ada jendela modal lain yang terbuka). |
| **`Ctrl+Shift+C`** | Tombol **`Salin Sitasi ke Clipboard`** (ada di menu `Edit` maupun menu klik kanan baris): mengambil referensi terpilih/dicentang, memformatnya dengan gaya sitasi CSL yang sedang aktif (`format_bibliography` — teks entri daftar pustaka tanpa *field* dinamis), lalu menyalinnya sebagai teks biasa ke papan klip Windows. Bila beberapa referensi disalin sekaligus, tiap entri dipisahkan satu baris kosong — **bukan** `Ctrl+C` biasa. |
| **`Ctrl+Z`** | Urungkan (*Undo*) tindakan pustaka di SitasiRS — aktif hanya saat fokus tidak berada di dalam kotak teks. |
| **`Ctrl+Y`** atau **`Ctrl+Shift+Z`** | Ulangi (*Redo*) tindakan pustaka — aktif hanya saat fokus tidak berada di dalam kotak teks. |
| **`F5`** | Segarkan daftar pustaka dan muat ulang tampilan (aktif saat fokus tidak berada di kotak teks). |
| **`↑` / `↓`** | Memindahkan pilihan baris satu baris ke atas atau ke bawah pada tabel tengah (saat tidak mengetik di kotak teks). |
| **`Enter`** | Membuka tab **`Detail & Edit`** pada panel kanan untuk referensi yang sedang dipilih (saat tidak mengetik di kotak teks). |
| **`Delete`** | Memindahkan item terpilih ke Sampah, atau membuka konfirmasi hapus permanen bila Anda sedang di tampilan Sampah (saat tidak mengetik di kotak teks). |
| **`Ctrl+Q`** | **Keluar sepenuhnya** dari aplikasi dan membersihkan ikon baki sistem (berfungsi kapan saja, melewati mode minimalkan ke baki). |
| **`Esc`** | Urutan kerjanya bertingkat dan aman: (1) menutup dialog `Pintasan Keyboard & Tips` bila terbuka; (2) menutup dialog `Tentang SitasiRS` bila terbuka; (3) menutup modal Pengaturan dan membatalkan drafnya bila Pengaturan terbuka dan Quick Picker tidak terbuka; (4) membersihkan kata pencarian/filter bila tidak ada modal yang terbuka. Pada jendela Quick Picker sendiri, `Esc` menutup picker tersebut. |

Di dalam **Quick Citation Picker**, berlaku pula: **`↑` / `↓`** memilih kandidat baris, **`Tab`** menambah referensi terpilih (multi-sitasi), **`Enter`** menyisipkan sitasi terpilih/sorotan ke dokumen Word, dan **`Esc`** menutup picker.

### Pintasan di dalam dokumen Microsoft Word (saat Word adalah jendela terdepan)

- **`Alt+M`** (atau salah satu dari **`Alt+Shift+M`**, **`Ctrl+Shift+M`**, **`F9`** sesuai yang Anda pilih di `Pengaturan → Word & Jendela`): membuka **Quick Citation Picker** untuk menulis sitasi langsung ke dokumen Word yang sedang Anda buka.
- **`Alt+F9`** (tombol standar Word, bukan tombol SitasiRS): beralih tampilan antara melihat kode instruksi field dan melihat tampilan hasil sitasi/daftar pustaka.
- **`Ctrl+Z`** (standar Word): membatalkan langkah terakhir di dalam dokumen Word — untuk penyisipan yang dilakukan lewat grup pembatalan aplikasi ini dirancang dapat dibatalkan dengan satu tekan `Ctrl+Z` (lihat catatan `needs-manual-uat` pada bagian 7.8).

---

## 11. Batas Kemampuan dan Status Uji yang Jujur

Kami sengaja menuliskan batas-batas ini secara terbuka agar Anda bisa mengambil keputusan yang tepat sebelum mempercayakan naskah akademik Anda pada aplikasi ini.

### Label status proyek yang dipakai

Istilah status yang dipakai dalam pencatatan proyek adalah: `implemented` (sudah diimplementasikan dan diverifikasi otomatis sesuai lingkupnya), `partial`, `in-progress`, `planned` (direncanakan, belum ada di aplikasi), dan `needs-manual-uat` (memerlukan uji manual nyata oleh manusia di perangkat target).

### Apa yang diuji otomatis di CI GitHub Actions (Windows & Ubuntu)

Repositori ini menjalankan workflow **GitHub Actions CI** pada setiap *push* dan *pull request*. Gerbang CI (`Enforce job gate`) mensyaratkan ketiga job berikut lulus:
1. **`lint-audit-ubuntu`**:
   - `cargo fmt --all -- --check` (konsistensi format kode).
   - `verify_rust_only` (memeriksa 3 aturan integritas repositori: (1) tidak ada berkas kode non-Rust seperti JS/TS/HTML/CSS/Python/VBA/`.dotm` maupun C/C++/Java di dalam `crates/` dan `tools/`; (2) tidak ada folder warisan template non-Rust (`app/`, `gradle/`, `public/`) di akar repositori; dan (3) tidak ada file biner build `.exe`, `.dll`, `.zip`, `.msi` yang ikut disimpan di luar folder `target/`).
   - `cargo deny` (pemeriksaan advisori keamanan dependensi, lisensi, ban list, dan sumber registry).
   - `cargo clippy` untuk krate inti (non-Windows GUI/COM) dengan **`-D warnings`**.
2. **`test-core-ubuntu`**:
   - `cargo test` untuk krate-krate inti (model data, format bibliografi, penyimpanan SQLite, pencarian metadata dengan server HTTP tiruan `wiremock` — **bukan** menjanjikan bahwa API penerbit sungguhan di internet selalu bebas batas kuota atau captcha, format CSL, protokol dokumen Word, auditor `.docx`, pipeline PDF, dan logika aplikasi), serta `clippy -D warnings`.
3. **`build-and-test-windows`** (`runs-on: windows-latest`, target `x86_64-pc-windows-msvc`):
   - Menyiapkan PDFium statis terpin (*pinned* tag `chromium/8196` dari `pdfium-static`) dan memverifikasi **SHA-256** paket library statis sebelum dikompilasi (lihat pula berkas `.github/workflows/ci.yml`).
   - **`cargo clippy --workspace --all-targets --target x86_64-pc-windows-msvc -- -D warnings`** — seluruh workspace termasuk `sitasirs-desktop-ui` dan kodenya di bawah `#[cfg(windows)]` harus bersih dari warning clippy.
   - **`cargo test --workspace --target x86_64-pc-windows-msvc`** — menjalankan seluruh unit test, termasuk **23 pengujian integrasi UI headless** di `crates/desktop-ui/src/headless_ui_tests.rs` (total 39 test pada binary `sitasirs-desktop-ui` bila digabung dengan 16 unit test lain di crate tersebut) yang menguji interaksi dengan antarmuka nyata `SitasiRsApp::ui_contents` lewat `egui::Context` offscreen dan mengklik tombol UI melalui event pointer ke tombol:
     - Tombol Pengaturan `"Kertas Sepia"` lalu `"Simpan Pengaturan"` (memeriksa perbedaan draf vs tersimpan, persistensi konfigurasi ke disk, dan pratinjau setelah gaya diganti).
     - Tombol `Auto-sync` `.bib` & `.yml` dan tombol sinkronisasi segera (memeriksa berkas nyata yang ditulis ke `exports/`).
     - Tombol `"Jalankan Audit .docx"`, `"Simpan Laporan (.docx)"`, `"Buat Clean Copy (.docx)"`, `"Impor .docx (Traveling Library)"`.
     - Tombol `"Gunakan CSV lokal: ..."` dan `"Jalankan Cek Retraksi"`.
     - Tombol Catatan (`"Simpan Catatan"`, `"Edit"`, `"Simpan Edit Catatan"`, `"Hapus"`) dan Detail (`"Batalkan Perubahan"`, `"Simpan Perubahan"`, `"Lampirkan PDF"`).
     - Ekspor/impor balik 6 format bibliografi serta pengujian tombol Sampah, koleksi, gabung duplikat, dan pintasan keyboard.
   - **`cargo build --release` untuk `SitasiRS.exe`** pada target `x86_64-pc-windows-msvc`.
   - **Smoke test CLI** memakai `SitasiRS.exe --version` (mengeluarkan `SitasiRS 0.2.0`) dan `SitasiRS.exe --self-check` pada folder *staging* yang **hanya berisi `SitasiRS.exe` dan tidak punya satu pun file `.dll`** (tanpa `pdfium.dll`). Uji mandiri ini memeriksa folder data portabel, basis data SQLite dan fitur pencarian teksnya, format CSL `apa` dan `ieee`, serta berhasil memuat PDFium statis (`PDFium loaded: OK` tercatat di `self-check-report.txt` dan keluaran standar, kode keluar `0`), tanpa membuka jendela GUI sama sekali.
   - **Pengemasan zip portabel CI 6 berkas** (`SitasiRS.exe`, `PORTABLE_MODE.txt`, `README_PORTABLE.txt`, `THIRD_PARTY_NOTICES.md`, `LICENSE-MIT`, `LICENSE-APACHE`) yang diverifikasi isinya tepat 6 file tersebut dan tidak memuat `pdfium.dll`, lalu diunggah sebagai artefak GitHub Actions bernama `SitasiRS-ci-windows-x64-portable` dengan **retensi 14 hari**. Artefak ini **bukan rilis bertag baru** dan tidak mengubah aset rilis `v0.2.0`.

### Apa yang **tetap `needs-manual-uat`** (belum dibuktikan otomatis sepenuhnya di CI)

1. **Integrasi dengan Microsoft Word Desktop asli:**
   - Uji otomatis menggunakan objek simulasi (*mock* `WordDocumentPort`) untuk jalur pemformatan dan protokol field, ditambah pengujian berkas `.docx` nyata (Audit, Clean Copy, Traveling Library). CI tidak menjalankan Microsoft Word Desktop berlisensi penuh secara interaktif.
   - Oleh karena itu, perilaku saat berhadapan langsung dengan instalasi Microsoft Word Desktop asli di PC Windows — seperti kestabilan otomasi COM pada berbagai versi Word, penanganan *dialog modal* atau tombol *Protected View* yang muncul di dalam Word, perintah Word berbahasa selain Indonesia/Inggris, peletakan kursor aktif, tampilan field setelah penyisipan, dan pengurungan satu kali `Ctrl+Z` — tetap berstatus **`needs-manual-uat`**.
   - Daftar prosedur uji langkah demi langkah untuk Anda (atau tim QA) yang sudah disiapkan proyek tersedia di **[`docs/UAT_CHECKLIST_WINDOWS_WORD.md`](docs/UAT_CHECKLIST_WINDOWS_WORD.md)**.
2. **Baki sistem Windows (System Tray) pada desktop Windows nyata:**
   - Kode baki sistem baru di `crates/desktop-ui/src/tray.rs` dikompilasi dan diperiksa `clippy -D warnings` pada target Windows di job `build-and-test-windows`, dan logika cadangan (minimize ke taskbar bila ikon tray gagal dibuat) sudah ditempatkan pada aplikasi.
   - Tetapi pengalaman visual klik kanan/kiri pada ikon baki di taskbar Windows 10/11 sungguhan (kecepatan reaksi menu popup, tampilan balon notifikasi, pembersihan ikon tak bersisa setelah proses keluar — fenomena ikon baki "bayangan" sampai kursor menyapu area baki dapat terjadi di Windows apabila aplikasi tertutup paksa lewat Task Manager daripada keluar bersih) tetap berstatus **`needs-manual-uat`**. Selalu keluar lewat `File → Keluar` (`Ctrl+Q`) atau `Keluar` pada menu baki agar ikon dibersihkan dengan benar.
3. **Tampilan visual & interaksi manusia pada GUI desktop Windows (`eframe` yang dibuka sebagai jendela OS asli):**
   - Uji headless CI membuktikan tombol-tombol dapat digambar dan diklik lewat `egui` *offscreen* pada resolusi 1440×900, namun uji tersebut tidak membuka jendela monitor Windows yang dapat dilihat manusia. Pengamatan estetika jarak, keterbacaan tema di monitor, skala DPI Windows 125%/150%, dan rasa pakai sehari-hari tetap merupakan bagian dari UAT manual (`needs-manual-uat`).
4. **Keterbatasan teknis lain yang perlu diketahui pengguna:**
   - **Tidak ada OCR bawaan:** PDF berupa gambar pindaian murni tanpa lapisan teks akan dideteksi sebagai hasil pindai dan memerlukan metadata manual (atau cari judulnya lewat Quick Add).
   - **Tidak ada integrasi Google Docs, Word Online, macOS, atau Linux desktop sebagai target integrasi Word:** integrasi Word bekerja lewat COM Windows untuk Microsoft Word Desktop Windows. Pengguna Linux/macOS tetap dapat memakai fitur manajemen pustaka non-Word yang portabel pada kode inti (pengujian inti berjalan di Ubuntu), tetapi integrasi Word hanya untuk Windows.
   - **Gaya CSL kustom harus mandiri (*standalone*) dan tidak bergantung pada `.csl` lain:** berkas `.csl` kustom yang Anda letakkan di folder `csl_styles/` dimaksudkan sebagai gaya induk/mandiri (*independent*); gaya *dependent* (file kecil yang isinya hanya mengarah ke file induk lain tanpa mendefinisikan format sitasinya sendiri) tidak didukung sebagai gaya terpisah yang dimuat langsung. Berkas XML gaya CSL dan *locale* `id-ID`/`en-US` yang dibundel memakai lisensi Creative Commons (lihat bagian 13).
   - **Koneksi internet & kebijakan pihak ketiga saat lookup online:** pencarian metadata ke Crossref, OpenAlex, Semantic Scholar, PubMed, arXiv, Open Library, Google Books, dan lainnya bergantung pada jaringan serta kebijakan layanan pihak ketiga. Uji otomatis di Ubuntu memakai server HTTP tiruan (`wiremock`) sehingga menguji logika pembuatan permintaan dan penulisan respons, bukan menjanjikan setiap pencarian online selalu bebas batas kuota, gangguan server, atau bayar dinding (*paywall*). Unduh PDF Open Access melalui Unpaywall juga hanya berhasil jika penerbit menyediakan PDF akses terbuka untuk artikel tersebut (memerlukan email Anda yang terisi di Pengaturan sebagai identitas yang diwajibkan Unpaywall).

---

## 12. Menjalankan dari Kode Sumber dan Pengujian di GitHub Actions

### 12.1. Membangun dari kode sumber pada Windows 10/11 (64-bit)

Prasyarat di mesin Windows Anda:
- **Rust toolchain stable** dengan target `x86_64-pc-windows-msvc` (edition `2024` digunakan oleh workspace ini; `rustfmt.toml` menetapkan `edition = "2024"` dan lebar baris `max_width = 100`).
- **Toolchain MSVC** (Visual Studio Build Tools atau Visual Studio dengan workload *Desktop development with C++*) karena linker MSVC digunakan untuk `x86_64-pc-windows-msvc`.
- **Pustaka statis PDFium (`pdfium.lib`)** (tidak perlu `pdfium.dll`):
  - Repositori ini tidak menyimpan file `.cargo/config.toml` — variabel lingkungan linker untuk Windows disetel langsung oleh workflow CI di bagian `env` job `build-and-test-windows` pada berkas `.github/workflows/ci.yml`.
  - Sesuai langkah *Download pinned static PDFium for Windows* pada `ci.yml`, berkas `pdfium-windows-x64.lib` diunduh dari rilis `chromium/8196` repositori `kernoeb/pdfium-static` (`https://github.com/kernoeb/pdfium-static/releases/download/chromium/8196/pdfium-windows-x64.lib`), diverifikasi ukuran dan SHA-256-nya, lalu disalin dengan nama **`pdfium.lib`** di dalam satu folder tersendiri (pastikan folder itu hanya berisi `pdfium.lib`).
  - Untuk pengujian inti di Ubuntu, job `test-core-ubuntu` memakai PDFium Linux yang dipasang melalui langkah terpisah di `ci.yml`.

Perintah di Windows PowerShell yang menyamai persis konfigurasi lingkungan CI Windows:

```powershell
# 1. Samakan variabel lingkungan dengan job build-and-test-windows di ci.yml.
#    Ganti path di bawah dengan lokasi folder di komputer Anda yang berisi SATU file bernama "pdfium.lib".
$env:PDFIUM_STATIC_LIB_PATH = "D:\pdfium-lib"
$env:RUSTFLAGS = "-Ctarget-feature=+crt-static -ldylib=gdi32 -ldylib=user32 -ldylib=advapi32"

# 2. Periksa format dan kebersihan repo (opsional di lokal, namun diwajibkan di job lint-audit-ubuntu CI)
cargo fmt --all -- --check
cargo run --package verify_rust_only

# 3. Pemeriksaan lint clippy seluruh workspace pada target Windows MSVC (tanpa warning)
cargo clippy --workspace --all-targets --target x86_64-pc-windows-msvc -- -D warnings

# 4. Menjalankan seluruh test workspace (termasuk 23 uji integrasi UI headless) di Windows
cargo test --workspace --target x86_64-pc-windows-msvc

# 5. Membangun biner rilis SitasiRS.exe (PDFium tertaut statis di dalam exe, tanpa pdfium.dll)
cargo build --release --package sitasirs-desktop-ui --target x86_64-pc-windows-msvc
```

Berkas hasil build rilis ditempatkan di `target\x86_64-pc-windows-msvc\release\SitasiRS.exe`. Anda dapat menyalin `PORTABLE_MODE.txt` dari `packaging/portable/` ke folder yang sama bila ingin data otomatis dibuat di `.\data\` di sebelah executable tersebut.

### 12.2. Perintah inti untuk menjalankan aplikasi dan self-check dari terminal

Argumen baris perintah yang dikenali oleh `SitasiRS.exe` (atau binari hasil build di platform lain untuk fitur non-GUI):

| Perintah | Fungsi |
|---|---|
| `SitasiRS.exe` | Menjalankan aplikasi antarmuka grafis normal (menyimpan ke folder data sesuai aturan bagian 2). |
| `SitasiRS.exe --data-dir <folder>` | Menjalankan aplikasi dan menyimpan seluruh data ke folder khusus yang Anda tentukan. |
| `SitasiRS.exe --version` (atau `-V`) | Menampilkan teks `SitasiRS 0.2.0` ke konsol lalu keluar dengan kode `0` tanpa membuka jendela. |
| `SitasiRS.exe --self-check` | Menjalankan uji mandiri luring tanpa jendela GUI: menguji folder data, SQLite beserta indeks pencariannya, dan gaya CSL `apa`/`ieee`, serta mencoba memuat PDFium. Menulis hasil rinci ke `<folder data>\self-check-report.txt` sekaligus mencetaknya ke konsol, lalu keluar dengan kode `0` bila semua lulus atau `1` bila ada yang gagal. |
| `SitasiRS.exe --self-check --data-dir D:\UjiData` | Menjalankan self-check ke folder data khusus tanpa mengotori folder data utama Anda (dengan opsi ini `self-check-report.txt` dan data uji dibuat di folder `D:\UjiData`). |
| `SitasiRS.exe --help` (atau `-h`) | Menampilkan ringkasan pemakaian argumen lalu keluar. |

### 12.3. Pengujian krate inti di Linux/Ubuntu (seperti job `test-core-ubuntu` di CI)

Job CI Ubuntu tidak menjalankan `sitasirs-desktop-ui` dan `sitasirs-word-bridge-win` (yang memerlukan target Windows/COM), melainkan menjalankan:

```bash
# Pastikan libpdfium.so terpasang/turun dari paket PDFium Linux sesuai langkah di .github/workflows/ci.yml
cargo test --workspace --exclude sitasirs-word-bridge-win --exclude sitasirs-desktop-ui
cargo clippy --workspace --exclude sitasirs-word-bridge-win --exclude sitasirs-desktop-ui --all-targets -- -D warnings
cargo run --package verify_rust_only
cargo fmt --all -- --check
```

Seluruh build, clippy, dan pengujian Cargo berat untuk branch ini memang disiapkan berjalan pada **GitHub Actions** (tidak mengandalkan komputasi lokal yang lambat untuk menyatakan lulus).

---

## 13. Lisensi dan Atribusi

SitasiRS menghormati lisensi semua komponen pihak ketiga dan aset terbuka yang dipakai. Pemberitahuan hak cipta lengkap tersedia pada berkas **`THIRD_PARTY_NOTICES.md`** di akar repositori ini, dan berkas tersebut **disertakan utuh di dalam paket portabel 6 berkas dari CI** bersama dengan `SitasiRS.exe`, `PORTABLE_MODE.txt`, `README_PORTABLE.txt`, `LICENSE-MIT`, dan `LICENSE-APACHE` (total tepat 6 berkas di dalam zip portabel tersebut).

- **Kode aplikasi SitasiRS (kode Rust di repositori ini):** dilisensikan di bawah **`MIT OR Apache-2.0`** — Anda boleh memilih salah satu dari dua lisensi tersebut sesuai kebutuhan proyek Anda. Salinan teks lisensinya terdapat pada berkas **[`LICENSE-MIT`](LICENSE-MIT)** dan **[`LICENSE-APACHE`](LICENSE-APACHE)** di akar repositori.
- **Basis data SQLite (`libsqlite3`, melalui `rusqlite`):** kode SQLite berada di domain publik (*public domain*); pustaka pembungkusnya (`rusqlite`) berlisensi MIT.
- **Mesin PDF `PDFium`:**
  - Sumber resmi PDFium: `https://pdfium.googlesource.com/pdfium/` (cermin GitHub `https://github.com/chromium/pdfium`).
  - Lisensi utama PDFium: **BSD-3-Clause** (dengan ketentuan hak cipta dan pemberitahuan lisensi lengkap yang disertakan secara utuh di dalam **`THIRD_PARTY_NOTICES.md`** dan juga dirangkum di dalam **`README_PORTABLE.txt`** — silakan baca teks lisensi lengkapnya pada berkas-berkas tersebut).
  - Pustaka bawaan statis di Windows untuk paket sumber terbaru memakai pustaka statis terpin `pdfium-windows-x64.lib` dari `https://github.com/kernoeb/pdfium-static` tag **`chromium/8196`**. Pada workflow CI, berkas itu diunduh dan diverifikasi ukuran byte-nya maupun nilai SHA-256 terpin-nya terlebih dahulu, lalu disalin sebagai **`pdfium.lib`** di dalam satu folder khusus yang diteruskan ke proses build melalui variabel lingkungan **`PDFIUM_STATIC_LIB_PATH`**. Penautan menggunakan `+crt-static` (runtime C/C++ statis) serta pustaka sistem Windows (`gdi32`, `user32`, `advapi32` — diperiksa keberadaannya oleh langkah CI sebelum build berjalan). Hasilnya diuji pada smoke test yang hanya berisi satu file `SitasiRS.exe` tanpa `pdfium.dll` dan menghasilkan `PDFium loaded: OK`.
  - Untuk keterangan transparansi: paket rilis historis `v0.1.0` dan `v0.2.0` yang sudah terbit sebelumnya memakai PDFium biner dari `bblanchon/pdfium-binaries` tag `chromium/8206` dalam bentuk `pdfium.dll` (berlisensi BSD-3-Clause dengan atribusi yang sama). Fakta arsip rilis lama tersebut dicatat apa adanya dan tidak ditulis ulang sebagai sejarah.
- **Font monospasi bawaan JetBrains Mono:**
  - Sumber: `https://github.com/JetBrains/JetBrainsMono` — *JetBrains Mono Regular*.
  - Lisensi: **SIL Open Font License 1.1 (OFL-1.1)**. Teks lengkap lisensi OFL-1.1 disertakan secara utuh pada **`THIRD_PARTY_NOTICES.md`** dan **`packaging/portable/README_PORTABLE.txt`**, serta tetap dipertahankan di dalamnya tanpa pengurangan.
- **Berkas gaya sitasi `.csl` dan berkas bahasa (*locale*) CSL yang dibundel** (berasal dari `https://github.com/citation-style-language/styles` dan `https://github.com/citation-style-language/locales`, termasuk locale `id-ID` dan `en-US`):
  - Lisensi: **Creative Commons Attribution-ShareAlike 3.0 Unported (CC BY-SA 3.0)** — `https://creativecommons.org/licenses/by-sa/3.0/`.
  - Tag `<rights>` dan informasi atribusi pembuat di dalam berkas XML `.csl` asli tetap disimpan utuh di dalam berkas tersebut. Lisensi ini berlaku untuk berkas data XML `.csl` dan locale resmi CSL tersebut; kode Rust aplikasi SitasiRS tetap berlisensi `MIT OR Apache-2.0`.

**Tautan dokumentasi pendukung proyek:**
- Daftar UAT manual Windows + Microsoft Word Desktop asli: [`docs/UAT_CHECKLIST_WINDOWS_WORD.md`](docs/UAT_CHECKLIST_WINDOWS_WORD.md)
- Panduan singkat paket portabel (ikon, lisensi PDFium, JetBrains Mono, CSL): [`packaging/portable/README_PORTABLE.txt`](packaging/portable/README_PORTABLE.txt)
- Riwayat status lengkap dan bukti run CI yang dapat ditelusuri (tanpa mengubah catatan rilis historis): [`docs/STATE.md`](docs/STATE.md) dan [`docs/PROGRESS.md`](docs/PROGRESS.md)
