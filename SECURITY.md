# Kebijakan Keamanan (Security Policy)

## Melaporkan Kerentanan (Vulnerabilities)

Jika Anda menemukan potensi masalah keamanan pada SitasiRS (misalnya celah penulisan file di luar direktori data / *path traversal* dari file RIS/BibTeX/CSL-JSON jahat, *memory corruption* saat parsing PDF/XML, penyalahgunaan instruksi field Word, atau kebocoran API key lokal), **harap jangan membuka public issue terlebih dahulu** yang memuat detail eksploitasi.

Cara pelaporan yang disarankan:
1. Gunakan fitur **GitHub Private Security Advisories** pada repositori `akunaiku2-ux/Sitasi-RS` melalui tab **Security → Advisories → Report a vulnerability**.
2. Sertakan langkah reproduksi minimum (contoh file uji non-sensitif, baris log relevan, dan versi commit/tag yang terdampak).
3. Jangan mencantumkan API key asli, email pribadi Anda di luar kanal laporan privat, atau isi perpustakaan pribadi.

## Posisi Privasi & Keamanan Data Pengguna

- **Local-first murni:** perpustakaan referensi, PDF, catatan, tag, dan koleksi disimpan di komputer Anda (default mode portabel: `./data/` di sebelah `SitasiRS.exe`). Tidak ada sinkronisasi cloud pihak ketiga SitasiRS, tidak ada telemetri analitik, dan tidak ada *crash reporting* ke server kami.
- **Koneksi jaringan keluar yang dilakukan aplikasi:**
  - Hanya dilakukan untuk fitur yang Anda minta secara sadar: lookup metadata online (Crossref, DataCite, OpenAlex, PubMed E-utilities, arXiv API, Semantic Scholar, Open Library, Google Books), impor URL halaman OJS (mengambil HTML halaman publik URL yang Anda tempel), unduh PDF dari sumber Open Access legal yang ditemukan lewat Unpaywall (hanya jika Anda mengisi email di Pengaturan), OpenAlex, arXiv/PMC, atau meta tag resmi `citation_pdf_url`, serta impor/unduh `.csl` atau snapshot Retraction Watch atas klik eksplisit Anda.
  - Parameter `mailto` / `email` **tidak dikirim** kecuali Anda mengisi email sendiri di Pengaturan (Unpaywall dilewati bila email belum diisi).
  - API key opsional (OpenAlex `api_key`/Authorization, Semantic Scholar `x-api-key`) hanya dikirim ke host API resmi layanan terkait melalui koneksi **HTTPS (TLS rustls)** dan disimpan hanya di file lokal `config.toml` di root data yang di-ignore Git. UI memperlakukan kolom API key secara tersamarkan (*password mask*) agar tidak terbaca bahu-membahu.
- **HTTP & TLS:** `reqwest` dikonfigurasi `default-features = false` dengan `rustls` (tanpa OpenSSL dinamis yang perlu dicari di sistem). Kami tidak menonaktifkan verifikasi sertifikat TLS.
- **Batas Unduh dan Anti-Malware:**
  - Setiap file PDF unduhan divalidasi memiliki header **`%PDF-`** dan ukuran di bawah batas maksimum (default **100 MB**, dapat diatur di Pengaturan). Halaman login HTML / halaman CAPTCHA yang dikirim dengan kode HTTP `200 OK` **ditolak** dan tidak dianggap PDF.
  - Tidak ada eksekusi kode dari isi PDF. Rendering PDF dikerjakan di worker thread terpisah dan pustaka PDFium dimuat **hanya dari file `pdfium.dll` yang berada di direktori aplikasi (`current_exe()` parent)** — bukan dicari melalui `PATH` atau folder CWD yang dapat dimasukkan berkas jahat.
- **File dan Path:**
  - Path lampiran PDF di SQLite selalu disimpan **relatif terhadap root data** dan divalidasi menolak komponen `..` (*path traversal*), jalur absolut, dan prefix Windows (`C:\`, UNC `\\`).
  - Karakter ilegal Windows dihapus dari nama file hasil rename PDF, kata cadangan Windows (`CON`, `NUL`, dll.) dihindari, dan panjang path total dibatasi aman di bawah 260 karakter.
  - Penulisan file penting (`config.toml`, `library.sqlite` backup JSON, `.bib`/`.yml` sync, PDF hasil unduh, salinan file) dilakukan secara **atomic** melalui file `.tmp` di folder tujuan yang kemudian di-flush dan di-rename — mencegah file terkorupsi saat aplikasi tertutup tiba-tiba.
- **Windows Registry & UAC:** aplikasi dirancang tidak menulis Registry Windows secara otomatis dan tidak meminta izin Administrator (UAC). Auto-start Windows default **OFF** dan hanya ditulis atas tindakan eksplisit pengguna di Pengaturan.

## Batas Keamanan Fitur Word dan PDF

- SitasiRS mengirim instruksi COM ke Word (`Word.Application`) melalui antarmuka resmi Microsoft Office Automation (`IDispatch`) tanpa memasang makro `.dotm` maupun kode VBA.
- PDFium dan SQLite merupakan *third-party native library* eksternal (diperbolehkan secara khusus oleh desain proyek) — keamanan pustaka tersebut bergantung pada rilis resmi upstream (`bblanchon/pdfium-binaries` yang hash SHA-256 arsipnya dipin dan diverifikasi di workflow CI, dan `libsqlite3-sys` melalui crates.io). Kami memperbarui pin PDFium secara berkala setelah memverifikasi hash resmi dari GitHub API.
- Rilis binari gratis ini **tidak ditandatangani sertifikat code-signing**. Selalu cocokkan hash SHA-256 file `.zip` dengan `SHA256SUMS.txt` dari halaman GitHub Releases resmi sebelum mengklik *More info → Run anyway* pada SmartScreen.
