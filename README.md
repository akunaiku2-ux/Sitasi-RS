# SitasiRS

**Manajer referensi & sitasi Windows yang portabel, lokal-dulu (local-first), dan terintegrasi langsung dengan Microsoft Word — 100% kode aplikasi Rust.**

SitasiRS adalah aplikasi desktop Windows portabel ringan untuk mengumpulkan referensi, mengambil metadata secara legal, mengatur PDF dan catatan riset, memformat sitasi dan daftar pustaka dengan standar **CSL (Citation Style Language)**, serta mengedit sitasi di **Microsoft Word** memakai **field asli Word (`wdFieldAddin`)** yang berbayang abu-abu bawaan Word saat dipilih — tanpa makro `.dotm`, tanpa plugin VBA, tanpa instalasi admin, dan tanpa mengirim perpustakaan Anda ke cloud server mana pun.

[![Release v0.2.0](https://img.shields.io/badge/release-v0.2.0-1F5D99)](https://github.com/akunaiku2-ux/Sitasi-RS/releases/tag/v0.2.0)

> **Kejujuran status (terpenting sebelum mengunduh):**
> - **Versi terbaru: `v0.2.0` (revisi besar UI/UX desktop) sudah benar-benar terbit dan asetnya terverifikasi terunggah** di **[GitHub Release `v0.2.0`](https://github.com/akunaiku2-ux/Sitasi-RS/releases/tag/v0.2.0)**: `SitasiRS-v0.2.0-windows-x64-portable.zip` (6 file datar, `14.036.155` byte, SHA-256 `2c4c7199f310da27229a6ed0b9e360c8c5d1bcb07b6496d253fa6a633a627ce7`) dan `SHA256SUMS.txt` (`107` byte, berisi hash yang sama persis). Tag `v0.2.0` menunjuk commit `ea4cbe309d67b5b4cb8b54039b4a1b0fd5df1c08` yang **lulus `ci.yml` penuh** di GitHub Actions (run branch [`50633713904`](https://github.com/akunaiku2-ux/Sitasi-RS/actions/runs/50633713904) dan run tag [`50634455625`](https://github.com/akunaiku2-ux/Sitasi-RS/actions/runs/50634455625), ketiga job gate `success`) serta dibangun/diuji *smoke headless* (`--version` → `SitasiRS 0.2.0`, `--self-check --data-dir`, mode `PORTABLE_MODE.txt`) dan dipublikasikan oleh [`release-windows.yml` run `50634455667`](https://github.com/akunaiku2-ux/Sitasi-RS/actions/runs/50634455667) (`completed/success`). Rincian lengkap status fitur dan bukti CI ada di [`docs/STATE.md`](docs/STATE.md).
> - **Rilis sebelumnya `v0.1.0` tetap terbit dan tersedia untuk diunduh** di **[GitHub Release `v0.1.0`](https://github.com/akunaiku2-ux/Sitasi-RS/releases/tag/v0.1.0)**: `SitasiRS-v0.1.0-windows-x64-portable.zip` (6 file datar, `13.611.126` byte, SHA-256 `1e7fa622ce2701ddc57d27f7a9d917fb5699127fab5794991c8a0acdf0b660f1`) dan `SHA256SUMS.txt` (`107` byte), dibangun serta diuji *headless smoke test* oleh [`release-windows.yml` run `50618350949`](https://github.com/akunaiku2-ux/Sitasi-RS/actions/runs/50618350949) pada runner `windows-latest`. Riwayat dan checksum `v0.1.0` ini tidak diubah.
> Sebagian pengujian integrasi Microsoft Word Desktop memerlukan instalasi Word asli pada PC Windows (MS Word tidak tersedia di runner CI gratis `windows-latest`). Bagian tersebut ditandai `needs-manual-uat` dan dilengkapi [`docs/UAT_CHECKLIST_WINDOWS_WORD.md`](docs/UAT_CHECKLIST_WINDOWS_WORD.md).

---

## Mengunduh dan Menjalankan (5 Langkah Singkat)

1. **Unduh paket rilis.** Pada halaman [**Releases → v0.2.0**](https://github.com/akunaiku2-ux/Sitasi-RS/releases/tag/v0.2.0) (rilis terbaru), unduh:
   - `SitasiRS-v0.2.0-windows-x64-portable.zip`
   - `SHA256SUMS.txt`
   *(Bila Anda memerlukan versi sebelumnya, [`Releases → v0.1.0`](https://github.com/akunaiku2-ux/Sitasi-RS/releases/tag/v0.1.0) juga tetap tersedia — cocokkan dengan checksum `v0.1.0` yang tertera pada box kejujuran di atas.)*
2. **Cocokkan SHA-256** agar yakin paket tidak rusak/salah. Buka PowerShell di folder hasil unduh:
   ```powershell
   Get-FileHash -Algorithm SHA256 .\SitasiRS-v0.2.0-windows-x64-portable.zip
   Get-Content .\SHA256SUMS.txt
   ```
   Pastikan 64 karakter hash SHA-256 dari perintah pertama **persis sama** dengan hash pada baris `SitasiRS-v0.2.0-windows-x64-portable.zip` di `SHA256SUMS.txt`.
3. **Ekstrak SELURUH isi `.zip`** ke satu folder, misalnya `D:\SitasiRS` atau langsung ke flashdisk USB. Di dalamnya Anda akan menemukan:
   - `SitasiRS.exe` (aplikasi utama, tanpa konsol CMD saat dibuka)
   - `pdfium.dll` (mesin pembaca & render PDF — **harus tetap satu folder dengan `SitasiRS.exe`**)
   - `PORTABLE_MODE.txt` (**file penanda mode portabel yang sudah aktif secara default** di dalam paket rilis)
   - `README_PORTABLE.txt` (panduan singkat)
   - `LICENSE-MIT` dan `LICENSE-APACHE`
   > **Catatan jujur tentang paket rilis lama vs build kode sumber saat ini:** Daftar di atas adalah isi arsip GitHub Release `v0.2.0` yang sudah terbit secara historis (`v0.1.0` juga berisi `pdfium.dll` — keduanya memang demikian dan tidak diubah). Pada **kode sumber saat ini (pasca-`v0.2.0`)**, PDFium ditautkan **secara statis di dalam `SitasiRS.exe`** Windows (`pdfium-render` fitur `static` dengan `lib` dari `kernoeb/pdfium-static` `chromium/8196` yang SHA-256-nya diverifikasi), sehingga paket `.zip` portabel baru tetap berjumlah **tepat 6 file flat** tetapi berisi `SitasiRS.exe` (sudah termasuk PDFium — **tanpa `pdfium.dll`**), `PORTABLE_MODE.txt`, `README_PORTABLE.txt`, `THIRD_PARTY_NOTICES.md` (lisensi PDFium BSD-3-Clause ikut disertakan di sini), `LICENSE-MIT`, dan `LICENSE-APACHE`.
4. **Tentang peringatan Windows SmartScreen.** Karena proyek ini dirilis gratis **tanpa sertifikat *code-signing* komersial**, Windows SmartScreen dapat menampilkan layar *"Windows protected your PC"* pada saat pertama dijalankan.
   - Setelah Anda **sudah memverifikasi hash SHA-256 cocok** dengan `SHA256SUMS.txt` pada langkah 2, klik **`More info`** → **`Run anyway`**.
5. **Klik `SitasiRS.exe` — langsung jalan.**
   - Tanpa installer, tanpa hak Administrator (tanpa prompt UAC), dan **tanpa menulis Windows Registry**.
   - Karena `PORTABLE_MODE.txt` ada di sebelah `.exe`, semua data otomatis disimpan di **`./data/` di sebelah `SitasiRS.exe`** (bukan folder `Downloads`, bukan `%AppData%` saat mode portabel aktif):
     `data/library.sqlite`, `data/pdfs/`, `data/csl_styles/`, `data/retraction_watch/`, `data/exports/`, `data/cache/`, `data/logs/`, dan `data/config.toml` lokal.

---

## 1. Cara Kerja Mode Portabel dan Migrasi Data

Resolusi lokasi penyimpanan data dilakukan dalam urutan prioritas berikut:

1. Opsi baris perintah `--data-dir <PATH>` (jika diberikan) — selalu menjadi prioritas tertinggi.
2. Jika file **`PORTABLE_MODE.txt`** ada di folder tempat **`SitasiRS.exe` berada** (`<dir exe>`, bukan current working directory) → root data = **`<dir exe>\data\`**.
3. Jika `PORTABLE_MODE.txt` tidak ada dan tidak ada `--data-dir` → mode standar Windows: **`%LOCALAPPDATA%\SitasiRS\`**.

Konsekuensinya:

- **Mode portabel USB / PC lain:** Tutup SitasiRS dengan benar terlebih dahulu (ini memicu `PRAGMA wal_checkpoint(TRUNCATE);` sehingga data tidak tertinggal di jurnal `-wal` SQLite). Lalu salin **seluruh folder** termasuk `data/` ke flashdisk atau komputer lain. Semua tautan PDF di database disimpan sebagai **path relatif** terhadap root data (`pdfs/2024_Penulis_Judul.pdf`), sehingga huruf drive yang berubah dari `D:` ke `E:` tidak merusak tautan PDF Anda.
- **Mode standar di `C:\` (non-portabel):** hapus atau pindahkan `PORTABLE_MODE.txt` (ke luar folder aplikasi) lalu jalankan `SitasiRS.exe` — data akan dibuat/dibaca dari `%LOCALAPPDATA%\SitasiRS\`.
- **Jika aplikasi berada di folder yang tidak dapat ditulis** (mis. `C:\Program Files\...` dengan `PORTABLE_MODE.txt` di dalamnya): aplikasi **tidak crash** dan **tidak panik**. Aplikasi menampilkan dialog ramah yang menawarkan memakai `%LOCALAPPDATA%\SitasiRS` atau memilih folder penyimpanan data lain yang dapat ditulis.
- **Pengaturan sensitif lokal:** Email polite pool (opsional — hanya dikirim ke API seperti Crossref/Unpaywall bila Anda mengisinya sendiri di Pengaturan), API key OpenAlex opsional, dan API key Semantic Scholar opsional disimpan hanya di `data/config.toml` lokal Anda yang **di-ignore Git** (`.gitignore`). Tidak ada email pribadi atau kunci API bawaan di dalam aplikasi.

---

## 2. Fitur Inti

### Sorotan Revisi Antarmuka `v0.2.0`
- **Tata letak tiga panel bergaya Zotero/Mendeley dengan komponen vektor:** menu bar (`File`, `Edit`, `Tampilan`, `Koleksi`, `Word`, `Tools`, `Bantuan`), toolbar ikon, panel navigasi kiri yang bisa di-*collapse*, tabel referensi tengah, panel detail kanan ber-tab (`Details`, `Notes`, `Preview`), dan status bar bawah. Semua ikon (`IconKind`) digambar lewat `Painter` egui (tanpa berkas gambar baru atau emoji) dan memakai palet warna yang sudah teruji rasio kontras WCAG AA.
- **Tabel 5 kolom (`Status`, `Judul`, `Penulis`, `Tahun`, `Jurnal`) dengan `TableBuilder`:** baris 26 px, *striped*, lebar kolom dapat diatur ulang, sort klik header dengan penanda arah panah, tooltip lengkap saat *hover*, serta label `Retraksi` merah terpisah untuk referensi yang memiliki penanda retraksi (*warning* tidak mencampuradukkan status verifikasi).
- **Pilihan fleksibel & menu konteks lengkap:** klik biasa, `Ctrl+Klik` untuk multi-pilihan, `Shift+Klik` untuk pilih rentang; klik kanan menyediakan impor sitasi ke Word, salin sitasi/DOI, buka browser/PDF, edit metadata, verifikasi online, masukkan/keluarkan dari koleksi, serta pindah ke Sampah / Pulihkan / Hapus Permanen (sesuai mode Sampah).
- **Drag-and-drop ke koleksi & simpan yang cepat:** seret satu atau beberapa baris tabel terpilih ke salah satu koleksi di panel kiri (`add_ids_to_collection` — referensi tetap ada di pustaka). Seret file `.pdf` atau berkas referensi (`.bib`, `.ris`, `.enw`, `.nbib`, `.json`, `.yml`) langsung ke jendela aplikasi untuk memasukkannya ke antrean impor/analisis PDF.
- **Pencarian cepat mengenali URL DOI penuh:** menempelkan `https://doi.org/...`, `dx.doi.org/...`, atau `doi:10....` ke kotak pencarian kini otomatis dinormalisasi ke DOI bersih sehingga menemukan referensinya (memperbaiki kendala pencarian URL DOI di `v0.1.0`). Pencarian juga menerima banyak kata sekaligus lintas judul, penulis, tag, jurnal, dan tahun.
- **Pratinjau sitasi & daftar pustaka read-only (tanpa kotak edit teks sitasi):** pratinjau CSL *Citation* dan *Bibliography* (CSL `hayagriva`), plus BibTeX dan RIS ditampilkan sebagai teks `Label` *selectable* (dapat diblok/diseleksi dan disalin, tanpa risiko mengubah hasil render). Teks daftar pustaka murni (`plain_text()`) ditampilkan bersih, sedangkan catatan format indentasi/gaya ditempatkan terpisah.
- **Pintasan keyboard praktis:** `Ctrl+F` fokus pencarian, `Ctrl+Shift+A` Quick Add (cari/tambah lewat DOI/ISBN/dll.), `Ctrl+Shift+M` Tambah Manual, `Ctrl+Shift+C` salin sitasi item terpilih, `Ctrl+Z` Undo, `Ctrl+Y` atau `Ctrl+Shift+Z` Redo (saat tidak sedang mengetik di kolom teks), `F5` segarkan daftar, `↑`/`↓` pilih baris berurutan, `Enter` buka detail item di panel kanan, `Delete` pindah ke Sampah (atau buka konfirmasi hapus permanen bila sedang di Sampah), dan `Esc` menutup dialog atau mereset pencarian.
- **Batas kejujuran rilis ini:** GUI desktop dan integrasi Microsoft Word Desktop asli tetap **`needs-manual-uat`** (dijalankan headless di CI sehingga tidak diverifikasi visual secara manual oleh CI). Ikon *system tray* dan *mini floating toolbar* Word tetap **`planned`** (belum diimplementasikan pada `v0.1.0` maupun `v0.2.0`).

### Perpustakaan Lokal, Koleksi Bersarang & Cerdas
- Penyimpanan lokal **SQLite (`rusqlite` dengan SQLite bundled + FTS5)** dalam mode **WAL**, `foreign_keys = ON`, `busy_timeout = 5000`.
- **Search FTS5** cepat di atas judul, penulis, jurnal, abstrak, DOI, tag, catatan, dan teks PDF yang berhasil diekstrak.
- **Koleksi/sub-folder tak terbatas (`New Folder` dan `New Subfolder`):** satu referensi dapat dimasukkan ke banyak folder berbeda **tanpa menggandakan file PDF fisik** di `data/pdfs/` (model relasi *many-to-many*).
  - **Hapus dari koleksi ≠ menghapus referensi:** mengeluarkan referensi dari satu folder hanya menghapus hubungan item↔folder tersebut. Referensi tetap ada di *All References* dan di folder lain, dan **file PDF fisiknya tidak ikut terhapus**.
  - Referensi yang tidak berada di koleksi mana pun tampil pada tampilan pintar **Unfiled**.
- **Tags berwarna**, *Smart Folders* bawaan (Tanpa PDF, Perlu Verifikasi, Terkait Retraksi, Duplikat, 5 Tahun Terakhir, Belum Dibaca, Baru Ditambahkan 7 Hari) plus Smart Folder kustom berdasarkan filter.
- Catatan Markdown dengan **nomor halaman PDF** (`notes` terhubung ke halaman tertentu), **Trash** dengan pemulihan (*Restore*), riwayat **Undo/Redo**, dan **Backup JSON** (serta Restore).

### Pengambilan Metadata Multi-API yang Legal & Ramah Batas Kuota (Tanpa Scraping Google Scholar)
Kami **tidak pernah melakukan scraping Google Scholar**. Lookup metadata menggunakan API publik yang memang menyediakan layanan metadata:

- **DOI** (`10.xxxx/...` atau URL `https://doi.org/...`):
  - **Crossref REST API** (mendukung parameter `mailto` polite pool **bila Anda mengisi email di Pengaturan** — tanpa email aplikasi memakai *public pool* dengan rate limit konservatif), **DataCite** (untuk DOI dataset, laporan, repositori institusi/non-Crossref), **OpenAlex** (lookup satu DOI bebas biaya kredit; mendukung API key opsional pengguna — lihat catatan kebijakan 2026 di bawah).
- **ISBN** (10 atau 13 digit): **Open Library** dengan fallback **Google Books API**.
- **arXiv ID** (mis. `1706.03762`): **arXiv API resmi** (`export.arxiv.org/api/query`) — membatasi permintaan maksimal **1 permintaan tiap ≥3 detik**.
- **PMID** (angka): **PubMed E-utilities** (`efetch` XML dari NCBI) — dibatasi maksimal **≤3 permintaan/detik**.
- **Cari berdasarkan Judul (fuzzy):** **Crossref query bibliographic** dan **Semantic Scholar Graph API** (API key opsional dari pengguna di Pengaturan via header `x-api-key`).
- **Impor URL Halaman OJS (jurnal SINTA / kampus Indonesia):** membaca tag meta standar HTML `<meta name="citation_*">` (`citation_title`, `citation_author` berulang untuk banyak penulis, `citation_journal_title`, `citation_volume`, `citation_issue`, `citation_firstpage`, `citation_lastpage`, `citation_doi`, `citation_issn`, `citation_publication_date`, `citation_pdf_url`). Cocok untuk halaman artikel portal OJS/SINTA yang kaya meta tag meskipun PDF-nya belum tentu punya teks internal bagus.
- **Penanganan HTTP 429 (`Too Many Requests`) dan `5xx`:** *exponential backoff* dengan jitter (penundaan naik 1x → 2x → 4x...) serta **selalu menghormati header `Retry-After`** bila server mengirimnya. Batch lookup online memiliki **progres per baris**, ringkasan akhir (Berhasil/Gagal/Batal), dan **tombol Cancel** yang benar-benar menghentikan antrean.
- **Kebijakan API 2026 yang perlu diketahui pengguna (ringkas):**
  - *Crossref:* batas publik dibatasi sejak Desember 2025 (±5 req/s single DOI, 1 req/s list/query dengan konkurensi 1; polite pool dengan `mailto` ±10 req/s single & 3 req/s query).
  - *OpenAlex:* mulai 2026 menggunakan anggaran dolar harian untuk permintaan tertentu (`$0.10/hari` tanpa API key dibagi per jaringan/IP, `$1/hari` untuk API key gratis terverifikasi yang Anda daftarkan sendiri di OpenAlex). **Lookup satu DOI tunggal (`/works/doi:...`) tidak memotong anggaran biaya**, sedangkan pencarian judul (`search`) dan list besar memotong anggaran kecil — sebab itu API key OpenAlex disediakan sebagai isian opsional milik Anda, bukan kunci yang kami tanam.
  - *Unpaywall:* API mengharuskan parameter `email` yang valid. Untuk menghormati privasi dan mencegah penolakan HTTP 422 pada email contoh, SitasiRS **hanya memanggil Unpaywall bila Anda mengisi email di Pengaturan**. Jika belum diisi, pipeline OA langsung menggunakan **OpenAlex** (`best_oa_location.pdf_url` / `locations` yang `is_oa`).

### 7 Format Impor/Ekspor Lossless + Migrasi 1-Klik Zotero & Mendeley
- **BibTeX & BibLaTeX** (`.bib`): parser & penulis buatan sendiri yang menjaga kurung pelindung huruf besar (`{Indonesia}`, `{COVID-19}`, `{IEEE}`), penulis beraksen, *organization literal*, dan menyimpan field khusus tambahan di `extra_json` sehingga tidak mudah hilang saat dibaca lalu ditulis ulang (*round-trip*).
- **RIS** (`.ris`), **EndNote Tagged** (`.enw`), **NBIB PubMed** (`.nbib`).
- **CSL-JSON** (`.json`) — format yang juga dapat diimpor dari **Zotero** dan **Mendeley**.
- **Hayagriva YAML** (`.yml` — format ekspor sitasi resmi untuk **Typst**).
- Deteksi pengkodean teks input: **UTF-8**, **UTF-8 dengan BOM**, dan fallback **Windows-1252 (CP1252)** untuk file ekspor lama.
- **Migrasi Zotero / Mendeley 1 klik:** impor file ekspor resmi Zotero/Mendeley (CSL-JSON, BibTeX, atau RIS) dalam sekali pilih file — aplikasi mengimpor item, penulis, tag, DOI, dan **otomatis menautkan/menyalin lampiran PDF lokal** yang dirujuk pada field `file`/`L1`/path lampiran pada ekspor ke `./data/pdfs/` (hanya menyalin, tidak mengubah atau menghapus file sumber Anda).

### Pipeline PDF Multi-Tahap — Tidak Menebak DOI Pertama Secara Buta
Masalah klasik manajer referensi: mengambil DOI pertama yang muncul di halaman PDF ternyata adalah DOI makalah lain yang **dikutip di footnote/daftar pustaka**, sehingga metadata artikel tertukar! Pipeline SitasiRS menangani ini secara berlapis:

1. **Tahap 1 — Cepat & Murah:**
   - Validasi awal: ukuran file & **header 5 byte wajib `%PDF-`** (file non-PDF atau HTML yang salah nama ekstensi langsung ditolak).
   - **SHA-256** isi file untuk deteksi duplikat biner PDF yang sama.
   - Baca metadata internal **`/Info` dictionary** (Title, Author, Subject, Keywords, CreationDate) dan **XMP metadata** (`dc:title`, `dc:creator`) — **diberi bobot rendah** karena judul di metadata PDF sering hanya nama file (`download.pdf`, `s11517-022-0000.pdf`) atau kosong.
   - Baca **link annotation / URI link** PDF (`http`/`doi.org` yang tersemat dalam elemen klik di PDF).
   - Ekstrak teks halaman **1 dan 2 saja** dengan pengenalan blok & pola yang sadar posisi halaman (mengurangi risiko mengambil string dari blok daftar pustaka/footnote).
2. **Tahap 2 — Kandidat Identifier & Ambil Metadata Online:**
   - Kandidat DOI diurutkan berdasarkan **posisi dan konteks** (header judul vs baris citation vs daftar pustaka), dicocokkan dengan DOI dari PDF `/Info`/XMP/link annotation.
   - Pola lokal berguna untuk jurnal Indonesia/OJS/SINTA: `Vol.` + `No.`, halaman (`hal. 10–20` / `hlm.` / `pp.` / rentang halaman), `ISSN` / `p-ISSN` / `e-ISSN` (dengan pengecekan digit checksum ISSN/ISBN), dan arXiv ID.
   - Lookup kandidat DOI ke Crossref/DataCite/OpenAlex.
3. **Tahap 3 — Verifikasi Judul & Penulis Anti-DOI-Kutipan:**
   - Bandingkan judul artikel hasil ekstraksi teks halaman awal dengan **judul dari API metadata** menggunakan kesamaan string normalisasi.
   - Periksa apakah **penulis pertama** dari metadata API juga terlihat di teks halaman awal PDF (di luar daftar pustaka).
   - Hitung **Skor Keyakinan (Confidence Score 0–100)** dan status:
     - 🟢 **≥85 — Verified (Hijau):** DOI cocok dan judul sangat cocok dengan metadata API serta penulis pertama konsisten.
     - 🟡 **50–84 — Needs Review (Kuning):** ada kecocokan sebagian (mis. dari metadata internal, teks pola Vol/hal, atau DOI saja tanpa cocok kuat judul/penulis). Bisa dilengkapi kandidat pencarian judul bila belum ada DOI cocok.
     - 🔴 **<50 — Unresolved (Merah):** ketidakcocokan kuat (misalnya kandidat DOI mengarah ke artikel lain di daftar pustaka sehingga judul berbeda jauh) atau metadata tidak ditemukan. Jika kemiripan judul hasil API jauh di bawah ambang kemiripan, kandidat tersebut **ditolak** sebagai metadata utama — menangani akar masalah DOI kutipan.
   - **Deteksi PDF hasil scan:** jika jumlah karakter teks yang dapat diekstrak di halaman 1–2 sangat sedikit (misalnya `< 40` karakter huruf/angka bermakna), PDF ditandai sebagai **`is_scanned` / PDF pindai** dengan status **`Unresolved` (Merah)** — tidak mengarang metadata, tetapi aplikasi menampilkan **thumbnail/render visual halaman 1** agar Anda bisa membaca judulnya dengan mata lalu mengetik DOI/judul manual.
4. **Thumbnail:** halaman pertama dirender ke gambar mini melalui **PDFium** (`pdfium-render`) di background worker thread dan di-cache di `data/cache/thumbnails/` dengan batas cache LRU terukur.
5. **Layar Verify Metadata Side-by-Side:** menampilkan **gambar render PDF halaman 1 (dan dapat diganti halaman 2) dengan zoom di sebelah kiri** dan **form metadata dapat diedit di sebelah kanan**, dilengkapi indikator warna status 🟢/🟡/🔴 + label teks, sumber metadata, penjelasan alasan skor, **daftar kandidat alternatif** yang bisa diklik sekali untuk memuatnya ke form, serta tombol **Terima** dan **Terima Semua yang Hijau** (hanya yang berstatus 🟢).
6. **Rename PDF Bersih & Aman Windows:**
   - Template default: `{year}_{first_author}_{short_title}.pdf` (contoh: `2024_Masroni_ManajemenMutuRumahSakit.pdf`).
   - Menghapus karakter ilegal Windows (`\ / : * ? " < > |` dan kontrol ASCII), menambahkan spasi antar kata, mengganti spasi dengan `_`, memangkas panjang judul (mis. maksimal 6 kata atau ±50 karakter), dan menghindari kata cadangan Windows (`CON`, `PRN`, `AUX`, `NUL`, `COM1`–`COM9`, `LPT1`–`LPT9`).
   - Menjaga **batas panjang path total Windows (`MAX_PATH` = 260 karakter)**: bila path hasil `root_data/pdfs/<nama file>` terlalu panjang, judul file dipotong otomatis di batas kata terdekat agar total path tetap aman di bawah 250 karakter.
   - Jika nama file sudah dipakai referensi lain di folder yang sama, menambahkan suffix **`_2`**, **`_3`**, dst. (tidak pernah menimpa PDF artikel berbeda secara diam-diam!).
   - Penyimpanan PDF di `pdfs/` **datar (flat)** secara default, atau folder tahun `pdfs/{year}/` opsional yang dapat dipilih di Pengaturan.

### Unduh PDF Open Access Hanya dari Sumber Legal (Tanpa Sci-Hub)
- Urutan pencarian URL PDF legal: **Unpaywall** (hanya bila Anda mengisi email di Pengaturan) → **OpenAlex** (`best_oa_location.pdf_url` / `open_access.oa_url` / `locations` berpenanda OA — menggunakan endpoint API OpenAlex gratis, bukan layanan konten berbayar) → repositori resmi **arXiv / PubMed Central (PMC)** → tautan meta resmi halaman penerbit/OJS **`citation_pdf_url`**.
- **Tidak mengintegrasikan Sci-Hub atau situs pembajakan literatur apa pun**, dan **tidak merangkak/melanggar paywall**.
- **Validasi anti-"HTTP 200 palsu":** banyak server penerbit membalas kode status `200 OK` tetapi isinya adalah halaman **HTML login, halaman lisensi, atau tantangan CAPTCHA**. SitasiRS memeriksa:
  - Tidak langsung percaya ekstensi atau `Content-Type` saja;
  - Menulis unduhan ke file `.tmp` di folder target dan memeriksa **5 byte pertama == `%PDF-`** sebelum menerima sebagai PDF;
  - Menolak halaman yang ternyata berupa HTML/teks (bila tidak mulai dengan `%PDF-` setelah melewati BOM/spasi yang tidak sah di file PDF standar — kami cek byte awal persis `%PDF-` sesuai spesifikasi PDF ISO 32000); juga membatasi **ukuran unduhan maksimal (default 100 MB, dapat diubah di Pengaturan)** dan timeout permintaan.
- **Jika tidak tersedia PDF Open Access legal (Paywall):** status referensi ditampilkan jelas sebagai **`Paywall / Butuh Browser`**, disertai tombol **Buka di Browser** (membuka halaman DOI resmi di browser Anda) dan tombol pintar **Tangkap PDF Terbaru dari Folder Downloads**: setelah Anda sendiri membuka halaman legal dan mengunduh PDF-nya secara manual ke folder `Downloads` Windows Anda, satu klik pada tombol ini akan mengambil file `.pdf` terbaru yang valid `%PDF-` di folder `Downloads`, lalu menyalinnya ke `data/pdfs/` dengan nama rapi dan menautkannya ke referensi tersebut.

### Pembersihan Nama Penulis Indonesia (Tanpa Merusak Judul!)
Prompt pengujian kita menekankan kejujuran bagian ini: **gelar akademik dibersihkan hanya dari string penulis (`author`)** — **tidak pernah** dari string **judul artikel/jurnal** (`title`).
- Pola gelar Indonesia yang dibersihkan dari nama penulis: `Dr.`, `Dr`, `Dra.`, `Drs.`, `Prof.`, `Prof`, `Ir.`, `Ir`, `H.`, `Hj.`, `KH.`, `KH.`, gelar sarjana/magister di belakang nama yang dipisahkan koma atau titik (`S.T.`, `S.T`, `S.Kom.`, `S.E.`, `S.E`, `S.Sos.`, `S.H.`, `S.H`, `S.Pd.`, `S.Pd`, `S.Si.`, `M.Si.`, `M.T.`, `M.Kom.`, `M.Pd.`, `M.M.`, `M.A.`, `M.Sc.`, `M.P.H.`, `M.Kes.`, `Sp.PD`, `Sp.A`, `Sp.OG`, `dr.`, `dr`, `ns.`, `Ns.`, `apt.`, `Apt.`, `Ph.D.`, `Ph.D`, `PhD`, `M.Sc.`, `B.Sc.`, `B.Eng.`, `S.IP.`, `S.Kep.`, `S.Farm.`, `S.Gz.`, `S.Psi.`, `S.Kep.Ners.` dsb.).
- Pemecahan nama penulis Asia Tenggara / Indonesia:
  - `"Masroni"` (satu kata tanpa koma/titik gelar) → ditandai **nama satu kata (`literal`)** agar pada CSL-JSON diwakili sebagai `{"literal": "Masroni"}` dan dicetak sebagai `Masroni` (bukan dibalik atau diinisialkan jadi `M.` yang keliru).
  - `"Nama Belakang, Nama Depan"` (bentuk koma) → otomatis memisahkan bagian sebelum koma sebagai `family_name` dan setelah koma sebagai `given_name`.
  - Nama multi-kata tanpa koma (`"Nurul Aini Rahmawati"`) → pemecahan yang konsisten (token terakhir sebagai komponen marga `family_name` dengan token sebelumnya sebagai `given_name`, dengan opsi **Swap nama sekali klik** pada editor UI bila pengguna ingin mempertukarkan komponen Given ↔ Family untuk pola penamaan Indonesia seperti `"Budi Santoso"` di mana `Budi` adalah nama utama — tombol **Swap** dapat diakses dari layar Info dan Verify Metadata).

---

## 3. Integrasi Microsoft Word (`wdFieldAddin`, Tanpa Makro, Tanpa `.dotm`)

### Cara Kerjanya
SitasiRS menggunakan teknologi **field Word asli** (tipe **81 `wdFieldAddin`**) — teknologi yang sama dengan **Mendeley Desktop klasik** dan **kompatibel dibaca oleh sistem pembaca CSL klasik**:

- **Menyisipkan sitasi:** membuat field Word berisi instruksi `ADDIN CSL_CITATION {JSON}` dengan struktur sesuai skema resmi **`csl-citation.json`**, berisi `citationItems` dan **`itemData` lengkap** (*traveling library* — metadata referensi ikut tersimpan di dalam dokumen Word, sehingga kolega yang membuka dokumen di komputer lain dapat melihat dan mengaudit sitasi meski database SitasiRS Anda tidak ada di PC mereka!).
- **Kenapa warnanya abu-abu saat dipilih (Field Shading)?** Karena kita membuat **field Word asli**, bukan mewarnai teks abu secara manual. Microsoft Word otomatis memberi *Field Shading* abu-abu pada *hasil field* ketika field diklik/disorot (tergantung pengaturan *Field shading: When selected / Always*). Warna abu ini **hanya tampilan layar editor Word** — **tidak ikut tercetak dan tidak muncul saat diekspor ke PDF**!
- **Menekan `Alt+F9`:** Microsoft Word akan menampilkan kode field instruksi lengkap (`ADDIN CSL_CITATION {...json...}`). Tekan `Alt+F9` sekali lagi untuk kembali ke tampilan hasil sitasi.
- **Menyisipkan daftar pustaka:** membuat field Word `ADDIN CSL_BIBLIOGRAPHY` dengan *result* terformat (**italic** untuk nama jurnal dan judul buku sesuai gaya, **hanging indent 36 pt = 1,27 cm** yang rapi — tidak lagi teks polos *plain-text* tanpa format!).
- **Mengenali dan membaca dokumen lama:**
  - Field lama **Mendeley Desktop** (`ADDIN CSL_CITATION {...}` dan bibliografi `ADDIN Mendeley Bibliography CSL_BIBLIOGRAPHY` maupun `ADDIN CSL_BIBLIOGRAPHY`) dapat dibaca, dan SitasiRS dapat menyegarkan/mengambil metadata `itemData`-nya (*traveling library*) ke perpustakaan Anda.
  - Dokumen dengan sitasi **Zotero** (`ADDIN ZOTERO_ITEM CSL_CITATION{...} RND...` — juga mengatasi JSON yang **terpotong-potong di beberapa `<w:instrText>`** dan huruf tanpa spasi antara `CSL_CITATION` dan `{` maupun akhiran kode `RND`) **dikenali dengan benar** dan ditampilkan jumlah serta daftarnya pada laporan **Audit `.docx`**. Catatan desain kehati-hatian: SitasiRS **tidak diam-diam merusak field Zotero aktif** di dalam dokumen Zotero — instruksi dan detail perilaku Refresh pada field Zotero dijelaskan di UI/UAT.
- **Mendeley Cite modern berbasis `w:sdt`:** Mendeley Cite modern (add-in Office 365 terbaru) menyimpan sitasi sebagai Structured Document Tag (`<w:sdt>` dengan tag `MENDELEY_CITATION_v3_...`), bukan field `ADDIN`. Auditor SitasiRS dapat mengenali keberadaan tag SDT tersebut sebagai informasi di laporan audit, tetapi integrasi Refresh utama SitasiRS memang dirancang untuk **field `ADDIN CSL_CITATION` klasik** sesuai spesifikasi proyek.

### Lima Aksi Utama Word
1. **Insert Citation** — Memasukkan sitasi di posisi kursor (mendukung multi-sitasi sekaligus, *Prefix*, *Suffix*, nomor halaman *Locator* mis. `hlm. 12`/`p. 12`, label locator seperti `page`/`chapter`, dan **Suppress Author** untuk gaya naratif mis. `"Masroni dkk. (2024)"` → ditulis `Masroni dkk. ` sebagai teks lalu sisipkan field `(...)` dengan Suppress Author — picker memberi tombol/opsi yang jelas).
2. **Insert Bibliography** — Menyisipkan daftar pustaka terformat (gaya aktif, dengan *italic* & hanging indent) ke dalam field `ADDIN CSL_BIBLIOGRAPHY`. Jika sudah ada field bibliografi SitasiRS/Mendeley di dokumen, daftar pustaka tersebut **diperbarui di tempatnya** (atau Anda dapat memilih menempatkannya di akhir dokumen — lihat tombol Refresh).
3. **Switch Style / Refresh** — Mengganti gaya sitasi (APA 7, IEEE, Vancouver, Harvard, Chicago, MLA 9, atau `.csl` lain yang Anda muat) dan **menghitung ulang seluruh dokumen**: mengumpulkan sitasi dari seluruh dokumen termasuk **footnotes dan endnotes**, menomori ulang `[1]`, `[2]`, `[3]` berdasarkan **urutan kemunculan pertama yang sebenarnya di dokumen saat ini** (berguna untuk IEEE/Vancouver setelah Anda memindah-pindah paragraf), dan menulis ulang bibliografi agar urutan dan penomorannya konsisten. Juga menangani **disambiguasi tahun `2024a` / `2024b`** untuk penulis dan tahun yang sama.
4. **Edit Citation** — Membuka Quick Citation Picker terisi komponen sitasi yang sudah ada untuk mengubah locator/prefix/suffix/item.
5. **Export Clean Copy (Unlink Fields)** — Menyimpan salinan **`nama_file_clean.docx`** di sebelah file asli di mana seluruh instruksi field Sitasi/Mendeley/Zotero (`fldChar`/`instrText` atau `fldSimple`) diubah menjadi **teks biasa dengan format tampilannya tetap dipertahankan** (italic, hanging indent, dan isi bibliografi tetap ada), sementara **file asli sama sekali tidak disentuh** (dicek hash-nya tetap identik!). Ini persis yang biasa dibutuhkan saat mengirim naskah ke jurnal yang melarang field sitasi dinamis.

### Pintasan `Alt+M` dan Bentrok Bawaan Word dengan Tab *Mailings*
- Default pintasan membuka **Quick Citation Picker** adalah **`Alt + M`** sesuai desain proyek.
- **Peringatan jujur bentrok `Alt+M` di Word:**
  - Di Microsoft Word bawaan, menekan `Alt` lalu `M` adalah *KeyTip* untuk membuka **tab Mailings (Surat Menyurat)** pada ribbon Word!
  - SitasiRS menangani ini dengan dua lapis mekanisme: hook keyboard tingkat rendah Windows (`WH_KEYBOARD_LL`) yang **hanya bertindak ketika jendela yang sedang foreground (`GetForegroundWindow`) benar-benar milik proses `WINWORD.EXE`** dan **menelan (`suppress`) tombol tersebut** saat hotkey SitasiRS cocok agar tidak diteruskan sebagai KeyTip Mailings ke Word (dapat dimatikan di Pengaturan bila Anda justru ingin KeyTip Mailings tetap berjalan).
  - Namun karena perilaku hook global dan *KeyTip* dapat berbeda antar versi Office, kami juga menyediakan **pilihan hotkey alternatif siap pakai di Pengaturan → Integrasi Word**:
    - **`Alt+Shift+M`** (direkomendasikan bila `Alt+M` bentrok di PC Anda)
    - **`Ctrl+Shift+M`**
    - **`F9`**
  - Di luar jendela Word (misalnya saat Anda sedang mengetik di Browser, Explorer, atau Notepad), hotkey SitasiRS **tidak mencegat** tombol — Anda tetap dapat mengetik/menavigasi aplikasi lain secara normal.
- **Privilege (UIPI — User Interface Privilege Isolation):** Jika Word dibuka dengan **Run as administrator** sedangkan SitasiRS dijalankan sebagai **user biasa** (atau sebaliknya), Windows mencegah komunikasi/hotkey lintas tingkat hak akses. SitasiRS memeriksa tingkat *elevation* proses Word dan menampilkan pesan jelas yang menyarankan menjalankan **Word dan SitasiRS keduanya dengan level hak akses yang sama** (saran terbaik: jalankan **keduanya sebagai user biasa tanpa Administrator**).

### Cara Kerja STA COM & `UndoRecord`
- Semua komunikasi dengan `WINWORD.EXE` dilakukan lewat COM `IDispatch` *late-binding* pada **satu thread STA (`COINIT_APARTMENTTHREADED`) khusus** di crate `word-bridge-win` (crate Windows dengan fitur `Win32_System_Com`, `Win32_System_Ole`, `Win32_UI_WindowsAndMessaging` dll.).
- Panggilan COM ke Word dapat menolak sementara bila Word sedang menampilkan dialog modal atau sibuk — SitasiRS menangani **`RPC_E_CALL_REJECTED`** (`0x80010001`) dan **`RPC_E_SERVERCALL_RETRYLATER`** (`0x8001010A`) dengan *retry* jeda singkat terbatas (tidak hang selamanya).
- Semua aksi perubahan dokumen Word dibungkus **satu `Application.UndoRecord` (`StartCustomRecord` … `EndCustomRecord` dijamin lewat RAII `Drop`)** sehingga cukup **satu kali menekan `Ctrl+Z` di Word** untuk membatalkan satu aksi SitasiRS (misalnya membatalkan ganti gaya atau sisip bibliografi sekaligus, bukan hanya membatalkan satu huruf).
- Bagian yang hanya dapat dipastikan di Microsoft Word asli (bayangan abu-abu visual, `Alt+F9` interaktif, perilaku KeyTip, dan `Ctrl+Z` Word) memiliki status **`needs-manual-uat`** pada `docs/STATE.md` dan prosedur langkah demi langkah di [`docs/UAT_CHECKLIST_WINDOWS_WORD.md`](docs/UAT_CHECKLIST_WINDOWS_WORD.md).

---

## 4. Gaya Sitasi CSL & Bahasa Sitasi Indonesia / English

- **Mesin CSL:** `hayagriva 0.10` dan `citationberg 0.7` — pustaka pemroses CSL murni Rust yang juga dipakai ekosistem Typst. Pengolahan locale CSL (`en-US` dan `id-ID`) diambil dari data resmi CSL (`locales-id-ID.xml` dan `locales-en-US.xml`) yang dibundel di dalam biner untuk pemakaian offline.
- **Gaya utama siap pakai offline:**
  - **APA 7th** (`apa`)
  - **IEEE** (`ieee` — bernomor `[1]`, `[2]`, disusun menurut urutan kemunculan di dokumen)
  - **Vancouver** (`nlm-citation-sequence-brackets` — *NLM/Vancouver: Citing Medicine 2nd edition (citation-sequence, brackets)*, bernomor `[1]`)
  - **Harvard** (`harvard-cite-them-right` — Cite Them Right 12th edition)
  - **Chicago** — *Author-Date* (`chicago-author-date`, Chicago Manual of Style **18th** edition) dan *Notes* (`chicago-notes`, Chicago **18th** notes). Label gaya di aplikasi menyebut versi edisi 18th secara jujur sesuai berkas `.csl` resmi 2026.
  - **MLA 9th** (`modern-language-association` / MLA 9)
- **Custom `.csl` (2.600+ (katalog luring kami berisi **10.876** entri: **2.868** gaya independen + **8.008** gaya jurnal dependen) gaya resmi CSL):**
  - Letakkan berkas gaya `.csl` apa pun ke folder **`data/csl_styles/`** (atau klik tombol **Impor `.csl`** di Pengaturan untuk menyalinnya ke sana). Aplikasi membaca dan memuatnya lewat `citationberg`/`hayagriva`.
  - Untuk menemukan ribuan gaya jurnal/kampus resmi (memenuhi dan melampaui target 2.600+ gaya), kami menyediakan **indeks katalog luring berisi 10.876 entri nyata (`2.868` gaya independen dan `8.008` gaya jurnal dependen beserta ID induknya)** yang diambil langsung dari repositori resmi `citation-style-language/styles` — Anda dapat mengetik kata kunci untuk mencari nama jurnal/instansi secara offline di Pengaturan → Gaya Sitasi, lalu:
    - memilih **Impor file `.csl` dari komputer** bila Anda sudah punya file `.csl`-nya, **atau**
    - bila tersedia koneksi internet dan Anda mengklik **Unduh `.csl` resmi**, aplikasi mengambil berkas `.csl` teks tersebut dari repositori publik resmi CSL (`https://raw.githubusercontent.com/citation-style-language/styles/master/<path>` di mana `<path>` adalah `<id>.csl` untuk gaya independen atau `dependent/<id>.csl` untuk gaya jurnal dependen — dicatat sebagai URL berkas data XML `.csl`, bukan situs kode) dan menyimpannya di `data/csl_styles/` untuk dipakai **selamanya secara offline**. Jika file `.csl` tersebut adalah *dependent style* yang menunjuk `<link rel="independent-parent" href="...">`, aplikasi mendeteksi gaya induknya dan dapat mengunduh/meminta Anda mengimpor induknya terlebih dahulu. Penjelasan lengkap ada di ADR-0008 (`docs/DECISIONS.md`).
- **Bahasa Sitasi (`id-ID` vs `en-US`):** Pemilih bahasa sitasi mengatur apakah istilah pendek gaya memakai **`dkk.` dan `dan`** (locale Indonesia `id-ID`) atau **`et al.` dan `&`** (locale `en-US`), bergantung pada ketersediaan *terms* `et-al` dan penghubung penulis (`and`) pada berkas `.csl` yang Anda pilih. Jika sebuah berkas `.csl` tertentu menuliskan penghubung literal secara eksplisit di XML (bukan lewat variabel locale CSL), perilaku ikut aturan berkas `.csl` tersebut — kami menuliskannya apa adanya dalam catatan UAT.

---

## 5. Auditor Dokumen, Duplikat, Retraksi & Auto-Sync `.bib`/`.yml`

- **Retraction Watch (Data Retraksi Lokal):**
  - Anda dapat mengimpor file CSV Retraction Watch lokal yang Anda unduh sendiri dari sumber resmi (Crossref Retraction Watch database menyediakan data Retraction Watch dengan lisensi **CC0 1.0** — lihat info sumber data di Pengaturan aplikasi) ke `data/retraction_watch/`.
  - Jika Anda menekan tombol **Impor / Perbarui Snapshot Retraction Watch**, aplikasi hanya mengunduh berkas dari URL dataset publik resmi yang ditampilkan di UI dan **hanya setelah Anda menekan tombol izin itu** — tidak mengunduh diam-diam di latar belakang saat aplikasi pertama kali dinyalakan.
  - Jika salah satu referensi perpustakaan cocok dengan baris retraksi di dataset lokal (mencocokkan `OriginalPaperDOI` atau `DOI` melalui DOI yang sudah dinormalisasi lowercase), status `retraction_status` ditandai merah jelas **di tabel utama**, **di panel detail**, **di Quick Citation Picker** sebelum Anda mengutipnya, dan di **laporan Audit `.docx`**.
- **Deteksi Duplikat & Merge Non-Destruktif:**
  - Duplikat terdeteksi dari: DOI identik, SHA-256 file PDF identik, atau kemiripan judul + tahun + penulis pertama yang tinggi.
  - Modal **Duplicate Merger** menyandingkan data **A vs B** dan memungkinkan memilih metadata mana yang lebih lengkap/benar.
  - Hasil merge **non-destruktif dan dapat di-Undo**: tag, koleksi, catatan, lampiran dari kedua entri digabungkan ke entri tujuan tanpa menggandakan file PDF, sedangkan entri duplikat tidak langsung dihapus permanen tetapi dipindahkan ke **Trash** (atau ditandai digabungkan dalam riwayat Undo) sehingga Anda selalu bisa membatalkan atau memulihkan.
- **Audit File `.docx`:** jalankan audit langsung pada file `.docx` tersimpan tanpa perlu membuka Microsoft Word (berjalan di lintas OS — dapat diuji di CI Linux dan Windows!). Laporannya memuat:
  1. **Sitasi yang terkait retraksi** di dalam dokumen.
  2. **Referensi di library/koleksi terpilih yang belum dikutip** di dokumen tersebut (membantu Anda memastikan daftar referensi yang dikumpulkan memang semuanya masuk ke naskah).
  3. **Daftar referensi yang metadata wajibnya kurang** (misalnya tahun kosong, jurnal/penerbit kosong untuk artikel jurnal, atau penulis kosong).
  4. **Ringkasan field sitasi lama Mendeley dan field Zotero** yang masih ada di dokumen tersebut.
  - Anda juga dapat mengimpor `itemData` (*traveling library*) dari sitasi-sitasi dalam `.docx` ke perpustakaan SitasiRS dengan satu klik bila ingin mengumpulkan referensi dari naskah lama.
- **Auto-Sync `.bib` dan/atau `.yml` ke Folder Tujuan:** bila diaktifkan di Pengaturan, setiap perubahan referensi memperbarui secara otomatis file `references.bib` (BibTeX/BibLaTeX) dan/atau `references.yml` (Hayagriva YAML untuk pengguna Typst) di folder `data/exports/` menggunakan **penulisan atomik** (`.tmp` → flush → rename) sehingga editor LaTeX (`latexmk`/`bibtex`/`biber`) atau Typst (`typst watch`) Anda selalu membaca file yang sudah lengkap dan konsisten.

---

## 6. PDF Reader Bawaan, Desain UI, Bahasa & Performa

### Tampilan Bersih, Cepat, dan Tidak "AI-Slop"
- Dibangun dengan **`eframe` / `egui` 0.38 native (`glow`, Rust murni — tanpa Electron, tanpa WebView permanen, tanpa HTML/CSS UI)**.
- Prinsip desainnya rujukan disiplin visual *Zed / Linear / Tokui*:
  - Palet warna tenang tanpa gradien, tanpa efek glow, tanpa *glassmorphism*, tanpa kartu besar membulat berlapis-lapis.
  - **Tiga tema pilihan:**
    - **Light** (default — latar `#FFFFFF`, sidebar `#F6F7F9`, border tipis `#E3E6EC`, teks utama `#17191C`, aksen biru tenang `#1F5D99`)
    - **Dark** (latar `#15171A`, permukaan `#1C1F24`, teks `#E8EBF0`, aksen biru terang yang tetap kontras)
    - **Warm Paper** (latar kertas hangat/sepio `#F7F3E8` — nyaman untuk membaca lama).
    Semua pasangan warna teks vs latar dirancang lolos kontras **WCAG AA minimal 4.5:1**.
  - Ikon tombol dan navigasi menggunakan **ikon vektor monokrom** (garis/geomteri bersih yang digambar via `egui::Painter`) — **bukan emoji seperti 📁 🔥 🚀 ✨ 🔍**!
  - Skala jarak berbasis kelipatan 4 px, sudut melengkung kecil **4–6 px**, tinggi baris tabel ringkas **26–28 px** sehingga puluhan referensi terlihat sekaligus.
  - Tipografi monospaced (termasuk font monospace berlisensi SIL OFL yang dibundel dari repositori resmi — lihat `THIRD_PARTY_NOTICES.md` untuk lisensinya) dipakai untuk nomor halaman, SHA-256, volume, tahun, jumlah referensi, pratinjau BibTeX/RIS, dan kode field. Animasi pengalih tab/panel dibatasi dan minimal (cepat/fade singkat, tanpa *bounce*).
  - Bahasa UI tersedia dalam **Indonesia** (default) dan **English** — hanya **satu** tabel kamus bahasa yang aktif dimuat ke memori pada satu waktu.
  - **Cara repaint hemat daya/CPU:** aplikasi berbasis *event-driven repaint* — jendela hanya digambar ulang saat ada interaksi pengguna atau ketika worker thread mengirim pesan hasil lewat channel lalu memanggil `ctx.request_repaint()`. Saat aplikasi diam tanpa interaksi dan tidak ada pesan *worker* baru, aplikasi tidak meminta penggambaran ulang terus-menerus (target **~0% CPU** saat idle — dapat diverifikasi di Task Manager). Cache gambar thumbnail PDF dibatasi ukuran maksimumnya menggunakan kebijakan **LRU**.

### Tata Letak 3 Panel
- **Command Bar atas (setinggi ±38 px):**
  - Tombol **`+ Tambah`** membuka menu aksi nyata: *Tambah via DOI/ISBN/arXiv/PMID*, *Batch Lookup*, *Impor PDF*, *Impor Folder PDF*, *Impor BibTeX/RIS/CSL-JSON/Hayagriva YAML*, *Impor Ekspor Zotero/Mendeley*, *Impor dari URL OJS*, dan *Tambah Manual*.
  - Kolom pencarian cepat (`Cari... (Ctrl+K)`).
  - Pemilih gaya sitasi aktif (APA 7, IEEE, dst.) & pengaturan locale (`id-ID`/`en-US`).
  - Indikator status integrasi Word (`Word Siap` / `Word Belum Terbuka` / `Khusus Windows` pada non-Windows) dan chip **`PORTABLE`** tipis hanya bila mode portabel aktif.
  - Indikator progres tugas background (jika ada) dan tombol **Pengaturan**.
- **Panel Kiri (sidebar 220–260 px):**
  - *All References*, *Recently Added*, *Unfiled*.
  - *Collections* (pohon folder bersarang + tombol *New Folder* / *New Subfolder* di tiap folder — bisa klik kanan folder juga).
  - *Smart Folders* (7 bawaan + kustom dengan jumlah item di sebelah kanannya).
  - *Tags* (dengan indikator warna tag).
  - *Duplicates* (jumlah kelompok duplikat yang terdeteksi) dan *Trash*.
- **Panel Tengah (tabel utama):**
  - Tabel **`egui_extras::TableBuilder` tervirtualisasi** yang hanya menggambar baris yang sedang terlihat di layar — ringan meski berisi **10.000+ referensi**.
  - Kolom judul, penulis, tahun (angka rata kanan/monospace), jurnal/penerbit, status PDF, indikator status verifikasi (lencana warna dengan label/status), dan tag.
  - Klik judul kolom untuk **mengurutkan** (naik/turun). Bagian atas tabel dapat menampilkan baris *Drop PDFs here* atau Anda cukup menjatuhkan file PDF / `.bib` / `.ris` ke jendela kapan saja.
  - **Drag & drop:**
    - Dari **Windows Explorer**: jatuhkan file `.pdf` langsung ke panel daftar referensi (secara otomatis diimpor ke koleksi yang sedang dibuka di sidebar), jatuhkan ke **folder koleksi di sidebar** (masuk ke folder koleksi tersebut), atau jatuhkan file `.bib`/`.ris`/`.json`/`.yml`/`.nbib`/`.enw` (langsung diimpor).
    - **Di dalam aplikasi:** tahan baris referensi lalu tarik (*drag*) ke nama folder koleksi di sidebar kiri → referensi ditambahkan ke koleksi tersebut tanpa menggandakan PDF.
  - **Shortcut salin sitasi cepat** pada baris terpilih (dapat disesuaikan gaya aktif):
    - `Ctrl + C` — Salin sitasi dalam teks (*in-text citation*) sesuai gaya aktif (mis. `(Santoso & Wibowo, 2023)`).
    - `Ctrl + Shift + C` — Salin entri *daftar pustaka* lengkap (formatted bibliography entry).
    - `Ctrl + Alt + C` — Salin pasangan **BibTeX + citekey** (siap ditempel ke `.tex` atau berbagi citekey).
  - Double-click baris membuka PDF di tab **PDF Reader** (jika punya PDF), single-click memilih untuk diedit di panel kanan. Menu konteks klik-kanan baris menyediakan aksi lengkap (Buka di PDF Reader, Buka di Browser/Folder, Edit Metadata, Lookup Ulang Metadata, Cari PDF Open Access, Rename PDF, Tambah/Hapus dari Koleksi, Pindah ke Trash).
- **Panel Kanan (320–420 px) — Detail Referensi (4 tab):**
  1. **Info** — Form metadata lengkap yang dapat diedit & disimpan, daftar penulis dengan tombol pembersih gelar (*Bersihkan Gelar Penulis* — hanya menyentuh field penulis!), **Nama satu kata (literal)** toggle, dan tombol **Swap** untuk mempertukarkan `given_name` ↔ `family_name`, pencarian ulang ke API (*Lookup Metadata*), tombol **Cari PDF Open Access**, tombol **Verifikasi Visual** (membuka modal side-by-side), status retraksi.
  2. **Abstrak & Catatan** — Menampilkan abstrak lengkap dan editor catatan Markdown per referensi (serta tautan cepat ke catatan yang terhubung ke nomor halaman tertentu).
  3. **BibTeX / RIS** — Pratinjau langsung BibTeX/BibLaTeX dan RIS referensi itu dalam font monospace + tombol *Salin BibTeX* / *Salin RIS*.
  4. **Berkas** — Daftar lampiran PDF dengan nama relatif, ukuran file, jumlah halaman, indikator PDF scan, dan **SHA-256** lengkap (dengan tombol salin SHA-256), tombol *Buka PDF Eksternal*, *Buka Folder PDF di Explorer* (Windows), *Rename Ulang PDF*, dan *Tangkap PDF dari Folder Downloads*.
- **Empty State (saat belum ada referensi):**
  Menampilkan pesan sederhana, tenang, dan **3 tombol aksi nyata yang langsung membuka fungsi masing-masing**: **[Tambah via DOI]**, **[Impor PDF]**, dan **[Impor BibTeX/RIS]**. Tanpa ilustrasi berlebihan, tanpa teks marketing.

### PDF Reader Terintegrasi & Catatan Per Halaman
- Jendela utama memiliki **tab Library dan tab PDF Reader** (multi-tab: dapat membuka beberapa PDF sekaligus di tab terpisah dan berpindah di antara tab Library ↔ tab PDF).
- Alat bantu membaca PDF:
  - **Zoom** (perbesar/perkecil persentase halaman, tombol `-` dan `+`, dan reset `100%`).
  - **Pindah halaman** (tombol Previous/Next, kotak input nomor halaman langsung, tampilan `Halaman X dari Y`).
  - **Pencarian teks di dalam PDF** (kotak cari teks PDF — menampilkan nomor-nomor halaman yang mengandung kata yang dicari dan tombol untuk **loncat ke halaman tersebut**).
- **Panel Catatan PDF:**
  - Terletak di samping halaman PDF yang sedang dibaca, otomatis menampilkan catatan yang tertaut ke **nomor halaman yang sedang dibuka**.
  - Anda dapat menulis catatan baru (Markdown sederhana didukung melalui teks berformat), mengisi nomor halaman terkait, menyimpan ke database SQLite, mengedit atau menghapus catatan.
  - Tombol **Salin Kutipan + Sitasi** pada tiap catatan menyalin ke clipboard teks kutipan/catatan ditambah sitasi referensi tersebut dengan **nomor halaman locator yang sesuai** (contoh untuk APA: `"Isi kutipan catatan" (Masroni, 2024, hlm. 24)` atau format hasil render gaya aktif yang menyertakan halaman).

### Status System Tray pada v0.1.0 dan v0.2.0 (`planned`)
- Ikon *system tray* Windows dan menu konteks tray **belum diimplementasikan pada v0.1.0 maupun v0.2.0** — statusnya dicatat jujur sebagai `planned` di `docs/STATE.md` dan **tidak diklaim berfungsi** pada rilis mana pun.
- Aplikasi dijalankan melalui jendela desktop utama standar (`SitasiRS.exe`); menutup jendela menutup proses aplikasi dengan bersih (hook `eframe::App::on_exit` menjalankan `PRAGMA wal_checkpoint(TRUNCATE);` pada basis data SQLite). Pintasan hotkey Word `Alt+M` aktif selama proses SitasiRS sedang berjalan.

---

## 7. Pilihan Integrasi PDF Lokal dan Migrasi Tanpa Menyentuh Data Lama

- PDF yang diimpor disalin ke `data/pdfs/` (default nama file bersih hasil rename otomatis) **kecuali** pada mode impor metadata murni (BibTeX/CSL-JSON) di mana lampiran dapat disalin ke `data/pdfs/` secara otomatis oleh wizard migrasi Zotero/Mendeley.
- **Impor Zotero / Mendeley:**
  - Zotero: *File → Export Library...* → pilih format **CSL JSON** (direkomendasikan, paling lengkap untuk `extra`, tag, dan catatan) atau **BibTeX** dengan opsi *Export Files* — tetapi untuk kestabilan Anda juga cukup mengekspor **CSL JSON** lalu menyimpan bersama folder lampiran Zotero (jika JSON berisi jalur lampiran `file`, wizard akan menyalinnya otomatis ke `data/pdfs/`).
  - Mendeley Desktop: *File → Export All References...* / pilih folder → pilih **BibTeX (`.bib`)** atau **RIS (`.ris`)**. Jika file tersebut menyertakan jalur file lampiran (tag `L1` pada RIS atau field `file` pada BibTeX, atau field `attachments` pada format ekspor tertentu), aplikasi membaca dan menyalin PDF yang ada di jalur tersebut ke folder `data/pdfs/`.
  - Dokumen `.docx` dari Mendeley Desktop lama tidak perlu diimpor manual satu-satu: gunakan **Audit `.docx` → Impor `itemData` ke Library** agar metadata referensi dari dokumen tersebut tersalin ke SitasiRS tanpa harus memiliki aplikasi Mendeley di PC itu lagi!

---

## 8. Menjalankan dari Source Code & Menjalankan Test

Persyaratan: **Rust stable ≥ 1.95** (edition 2024; CI menggunakan `stable` dengan `rustfmt` & `clippy`) dan paket build standar OS.

### Menjalankan Uji & Linter di Lokal Anda Sendiri
> Catatan jujur pengembangan: lingkungan sandbox sesi pembangunan ini **memblokir koneksi HTTPS ke `crates.io`** di jaringan keluar sandbox, sehingga pengujian resmi keseluruhan dilakukan di **GitHub Actions** pada `ubuntu-latest` dan `windows-latest`. Untuk pengembang yang menjalankan di mesin sendiri dengan akses normal ke crates.io, perintah berikut berlaku penuh.

```bash
# Di Ubuntu/Linux (intisari crate non-GUI/non-COM, persis job test-core-ubuntu):
cargo fmt --all -- --check
cargo run --package verify_rust_only
cargo clippy --workspace --exclude sitasirs-word-bridge-win --exclude sitasirs-desktop-ui --all-targets -- -D warnings
cargo test --workspace --exclude sitasirs-word-bridge-win --exclude sitasirs-desktop-ui
```

```powershell
# Di Windows (persis job build-and-test-windows — PDFium statis tertaut di exe, tanpa pdfium.dll):
$pdfiumBuildDir = Join-Path $env:LOCALAPPDATA "sitasirs-pdfium-build"
New-Item -ItemType Directory -Force -Path $pdfiumBuildDir | Out-Null
curl.exe -L --fail -o "$pdfiumBuildDir\pdfium-windows-x64.lib" "https://github.com/kernoeb/pdfium-static/releases/download/chromium/8196/pdfium-windows-x64.lib"
$hashLib = (Get-FileHash "$pdfiumBuildDir\pdfium-windows-x64.lib" -Algorithm SHA256).Hash.ToLowerInvariant()
if ($hashLib -ne "8c0436841454a637523c18d8d6408df7d317aad124e5d9238291f35b746d5684") { throw "SHA-256 pdfium.lib salah: $hashLib" }
$pdfiumLibDir = Join-Path $pdfiumBuildDir "lib"
New-Item -ItemType Directory -Force -Path $pdfiumLibDir | Out-Null
Copy-Item -Force "$pdfiumBuildDir\pdfium-windows-x64.lib" "$pdfiumLibDir\pdfium.lib"
$env:PDFIUM_STATIC_LIB_PATH = $pdfiumLibDir
$env:RUSTFLAGS = "-Ctarget-feature=+crt-static -ldylib=gdi32 -ldylib=user32 -ldylib=advapi32"
cargo clippy --workspace --all-targets --target x86_64-pc-windows-msvc -- -D warnings
cargo test --workspace --target x86_64-pc-windows-msvc
cargo build --release --package sitasirs-desktop-ui --target x86_64-pc-windows-msvc
# Tidak perlu menaruh pdfium.dll di sebelah SitasiRS.exe — PDFium sudah di dalam biner!
.\target\x86_64-pc-windows-msvc\release\SitasiRS.exe --version
.\target\x86_64-pc-windows-msvc\release\SitasiRS.exe --self-check --data-dir "$env:TEMP\sitasirs-selfcheck"
```

**Mengapa beberapa crate di-exclude pada clippy/test Ubuntu di workflow CI?**
Mengikuti `docs/MASTER_PROMPT.md` §7.1 secara persis: workflow Ubuntu menjalankan perintah persis `cargo clippy --workspace --exclude sitasirs-word-bridge-win --exclude sitasirs-desktop-ui --all-targets -- -D warnings` dan `cargo test --workspace --exclude sitasirs-word-bridge-win --exclude sitasirs-desktop-ui`, sedangkan job Windows (`build-and-test-windows`) menjalankan `cargo clippy --workspace --all-targets --target x86_64-pc-windows-msvc -- -D warnings` dan `cargo test --workspace --target x86_64-pc-windows-msvc` **tanpa `--exclude` apa pun**. Dengan demikian seluruh crate — termasuk `sitasirs-desktop-ui` (`SitasiRS.exe`) dan `sitasirs-word-bridge-win` — diperiksa `clippy -D warnings` dan diuji pada `windows-latest`. Logika model & protokol (`word-protocol` + `MockDocument`, `id-norm`, `formats`, `storage`, `csl-engine`, `auditor`, skor PDF) diuji di kedua OS.

### Menjalankan Mode Self-Check (Tanpa Membuka GUI)
Binary `SitasiRS.exe` mendukung argumen CLI:

```powershell
# Menampilkan versi
.\SitasiRS.exe --version

# Self-check tanpa membuka jendela GUI; mengembalikan kode exit 0 bila semuanya lolos
.\SitasiRS.exe --self-check --data-dir "$env:TEMP\sitasirs-selfcheck"
$LASTEXITCODE   # harus 0
```

Apa saja yang diverifikasi oleh `--self-check`:
1. Resolusi mode data dir (`--data-dir` eksplisit mengatur root data ke folder yang Anda berikan) dan hak tulis ke root data.
2. Inisialisasi **SQLite dengan WAL dan FTS5 nyata** (membuat tabel uji/tabel aplikasi, memasukkan baris uji, menjalankan kueri `MATCH` FTS5 untuk membuktikan FTS5 aktif — lalu menghapus data uji di root sementara Anda) serta `PRAGMA wal_checkpoint(TRUNCATE);` saat selesai.
3. **Render sitasi APA 7 dan IEEE nyata melalui `hayagriva`** terhadap data contoh internal untuk memastikan `csl-engine` bekerja.
4. **Menginisialisasi PDFium asli** melalui `pdfium-render` (`global_pdfium()`): pada **Windows (build kode saat ini)** PDFium diinisialisasi langsung dari pustaka statis yang sudah tertaut di dalam biner (`bind_to_statically_linked_library()`, jadi berjalan walau folder hanya berisi `SitasiRS.exe` tanpa `pdfium.dll`), sedangkan pada **Linux/Ubuntu CI (non-Windows)** PDFium tetap dimuat secara dinamis dari `libpdfium.so` (`bblanchon/pdfium-binaries` `chromium/8206` di folder target/binari). Keberhasilan ditandai baris **`PDFium loaded: OK`**. *(Arsip rilis historis `v0.1.0`/`v0.2.0` yang sudah terbit memang masih memakai `pdfium.dll` dinamis dari folder `SitasiRS.exe`.)*
5. Menutup semua handle file dengan benar dan keluar dengan exit code `0` tanpa pernah membuka loop GUI (`eframe::run_native` tidak dipanggil pada jalur CLI `--self-check` maupun `--version`).

---

## 9. Integritas Rekaman Git & Repositori $0

- Workflow GitHub Actions:
  - `.github/workflows/ci.yml` — berjalan pada push dan pull request, memiliki blok **`concurrency` dengan `cancel-in-progress: true`** (push baru membatalkan build lama pada ref yang sama untuk menghemat menit Actions), menjalankan format check, pemeriksaan repo bersih Rust (`verify_rust_only`), `clippy` (`clippy::all` `-D warnings` ditambah delapan aturan `clippy::pedantic` terukur yang di-set `deny` di `Cargo.toml` root), unit & integration tests, `cargo deny check` lisensi/advisories, kompilasi fitur Windows `word-bridge-win` dan `desktop-ui` pada `windows-latest`, uji CLI `--self-check`, dan mengunggah paket portabel uji sebagai **GitHub Actions Artifacts** (retensi pendek 7–14 hari) — bukan sebagai commit biner di Git.
  - `.github/workflows/release-windows.yml` — berjalan hanya ketika tag `v*.*.*` didorong, **tanpa** `cancel-in-progress`, membangun biner rilis Windows x86_64 MSVC dengan PDFium yang **tertaut statis** (`pdfium-windows-x64.lib` dari `kernoeb/pdfium-static` tag `chromium/8196` yang ukuran dan hash SHA-256-nya diverifikasi, `PDFIUM_STATIC_LIB_PATH` dan `RUSTFLAGS=-Ctarget-feature=+crt-static -ldylib=gdi32 -ldylib=user32 -ldylib=advapi32`), menjalankan smoke test `--version` dan `--self-check` (termasuk dari folder yang hanya berisi `SitasiRS.exe` tanpa `pdfium.dll` dan mode portabel `./data/`) di runner `windows-latest` **sebelum** paket dipublikasikan, mengemas zip portabel **tepat 6 file** (`SitasiRS.exe`, `PORTABLE_MODE.txt`, `README_PORTABLE.txt`, `THIRD_PARTY_NOTICES.md`, `LICENSE-MIT`, `LICENSE-APACHE` — tanpa `pdfium.dll`, dengan lisensi PDFium tetap disertakan di `THIRD_PARTY_NOTICES.md`), membuat `SHA256SUMS.txt`, dan membuat **GitHub Release** dengan aset tersebut menggunakan `GITHUB_TOKEN` bawaan GitHub Actions (`permissions: contents: write` — tidak memerlukan secret pribadi!).
- Seluruh job memakai `runs-on: ubuntu-latest` atau `runs-on: windows-latest` (**tanpa runner berbayar, self-hosted, atau SaaS CI berbayar**). Caching dependensi memakai **`Swatinem/rust-cache@v2`**.
- Lisensi proyek: **`MIT OR Apache-2.0`** — lihat `LICENSE-MIT` dan `LICENSE-APACHE`. Font bundel dan berkas XML `.csl`/locale resmi memiliki lisensinya masing-masing yang ramah distribusi (OFL 1.1 dan CSL lisensi atribusi non-kode) — dibaca rinci di **`THIRD_PARTY_NOTICES.md`**.
- Desain proyek, skema database lengkap, kontrak `WordDocumentPort`, ADR, dan kontrak server **MCP lokal read-only untuk masa depan (yang memang tidak dibangun di v0.1.0 sesuai §5.7.8)** didokumentasikan di [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) dan [`docs/DECISIONS.md`](docs/DECISIONS.md).

---

## Lisensi

Kode aplikasi SitasiRS dilisensikan di bawah salah satu dari dua lisensi berikut, terserah Anda memilih (`MIT OR Apache-2.0`):
- Lisensi MIT ([`LICENSE-MIT`](LICENSE-MIT))
- Lisensi Apache, Versi 2.0 ([`LICENSE-APACHE`](LICENSE-APACHE))

Menggunakan PDFium (pustaka C/C++ PDF open source dari `https://pdfium.googlesource.com/pdfium/`, lisensi **BSD-3-Clause** serta komponen `Apache-2.0` terkait; pada build Windows saat ini PDFium tertaut **statis** ke dalam `SitasiRS.exe` dari `pdfium-windows-x64.lib` rilis terpin `kernoeb/pdfium-static` `chromium/8196` tanpa `pdfium.dll` terpisah, sedangkan test Ubuntu CI memuat `libpdfium.so` dinamis dari `bblanchon/pdfium-binaries` `chromium/8206` — tidak disalin ke repositori Git sebagai biner) dan SQLite (`rusqlite` bundled — domain publik SQLite). Teks lisensi PDFium lengkap serta atribusi data pihak ketiga lainnya disertakan utuh di [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md) (yang juga disertakan di dalam paket `.zip` baru).
