# UAT CHECKLIST — SitasiRS v0.1.0 di PC Windows 10/11 + Microsoft Word Asli

Dokumen ini adalah prosedur **pengujian manual (User Acceptance Testing / UAT)** wajib untuk fitur yang **tidak dapat dijalankan di GitHub-hosted runner CI**, terutama integrasi dengan **Microsoft Word Desktop asli** (Word 2016, 2019, 2021, atau Microsoft 365).

> **Prinsip kejujuran (`docs/MASTER_PROMPT.md` §2.3):** Item di sini berstatus **`needs-manual-uat`** sampai seorang penguji menjalankannya pada PC Windows dengan Microsoft Word asli dan mencatat **Lulus** pada nomor butirnya. Kelulusan unit test `MockDocument` atau `cargo test` di CI **tidak menggantikan** UAT ini.

---

## A. Identitas Uji (Isi oleh Penguji)

- Tanggal uji: __________________
- Nama/alias penguji (bukan email pribadi): __________________
- Windows: ☐ Windows 10  ☐ Windows 11 | Build/edisi: __________________
- Microsoft Word versi: ☐ 2016 ☐ 2019 ☐ 2021 ☐ Microsoft 365 | Nomor build (`File → Account → About Word`): __________________
- Bit arsitektur Word (terlihat di dialog About Word): ☐ 64-bit ☐ 32-bit
  *(Catatan jujur: paket portable v0.1.0 berupa `windows-x64`. Pada Office 32-bit, komunikasi out-of-process `Word.Application` COM melalui `IDispatch` normalnya tetap berjalan lintas bitness, namun ini justru bagian yang perlu dicatat hasil ujinya!)*
- Cara Word dijalankan: ☐ Normal (tanpa Administrator) ☐ Run as administrator
- Cara SitasiRS dijalankan: ☐ Normal ☐ Run as administrator

---

## 1. Verifikasi Unduhan, SmartScreen, dan Ekstraksi Portabel

1. Unduh dari halaman GitHub Release `v0.1.0`:
   - `SitasiRS-v0.1.0-windows-x64-portable.zip`
   - `SHA256SUMS.txt`
2. Buka **PowerShell**, pindah ke folder unduhan, dan hitung hash SHA-256:
   ```powershell
   Get-FileHash -Algorithm SHA256 .\SitasiRS-v0.1.0-windows-x64-portable.zip
   Get-Content .\SHA256SUMS.txt
   ```
   - ☐ **1.1 Lulus** — Nilai `Hash` cocok persis (64 karakter hex, tidak peduli huruf besar/kecil) dengan nilai baris yang memuat nama `SitasiRS-v0.1.0-windows-x64-portable.zip` di `SHA256SUMS.txt`.
3. Klik kanan `.zip` → **Extract All...** ke folder baru, misalnya `D:\Uji-SitasiRS` (atau folder di flashdisk USB).
   - ☐ **1.2 Lulus** — Isi folder setelah diekstrak langsung berisi:
     `SitasiRS.exe`, `pdfium.dll`, `PORTABLE_MODE.txt`, `README_PORTABLE.txt`, `LICENSE-MIT`, `LICENSE-APACHE`.
4. Klik dua kali `SitasiRS.exe`. Jika Windows menampilkan layar biru **"Windows protected your PC"** (*SmartScreen*):
   - Ingat: ini wajar karena biner rilis gratis ini **tidak code-signed** (tidak memakai sertifikat komersial berbayar).
   - Hanya setelah hash SHA-256 terverifikasi cocok pada langkah 1.1, klik **More info → Run anyway**.
   - ☐ **1.3 Lulus** — `SitasiRS` terbuka tanpa meminta instalasi, tanpa permintaan izin Administrator (UAC), dan **tidak crash** saat mencari `pdfium.dll` (uji ini membuktikan `pdfium.dll` dimuat dari direktori `.exe`, bukan hanya `PATH`).
5. Lihat sidebar/top bar dan folder di sebelah `SitasiRS.exe`:
   - ☐ **1.4 Lulus** — Chip tipis `PORTABLE` tampil di bar perintah atas, dan folder `data/` otomatis dibuat **di sebelah `SitasiRS.exe`** berisi `library.sqlite`, `pdfs/`, `csl_styles/`, `retraction_watch/`, `exports/`, `cache/`, `logs/`, dan `config.toml`.
6. Buka `regedit` hanya untuk **melihat** (jangan mengubah apa pun) dan periksa `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run`:
   - ☐ **1.5 Lulus** — Tidak ada entri `SitasiRS` yang dibuat otomatis (opsi *Auto-start with Windows* di Pengaturan berada di posisi **OFF** secara default).

---

## 2. Uji Perpindahan Folder Portabel, USB, Read-Only & Single-Instance

1. Masukkan 3 referensi (misalnya lewat *Tambah via DOI* memakai DOI artikel yang valid menurut Anda, atau *Tambah Manual*):
   - Contoh A (Indonesia): Penulis `Dr. Budi Santoso, S.Kom., M.Kom.` (contoh penulis Indonesia dengan gelar) → harus tersimpan sebagai komponen nama bersih tanpa gelar di nama penulis (gelar dibuang dari nama penulis, mis. family `Santoso` dan given `Budi` atau diberi tag review sesuai keputusan Anda — catat hasilnya).
   - Contoh B (satu kata): Penulis `Sukarno` — ceklit pilihan **Nama satu kata / literal** pada editor penulis.
   - Impor 1–2 file PDF dari komputer Anda (*Tambah → Impor PDF*).
   - Buat 2 folder: *Koleksi A* dan *Koleksi B*, lalu masukkan referensi pertama ke **kedua folder**.
   - ☐ **2.1 Lulus** — Referensi yang sama tampil di *Koleksi A* dan *Koleksi B* **tanpa menggandakan file PDF fisik** di folder `data/pdfs/` (jumlah file `.pdf` di `data/pdfs/` tetap sesuai jumlah file PDF berbeda yang Anda impor).
2. Pada referensi pertama di *Koleksi B*, pilih aksi **Hapus dari koleksi ini** (bukan *Move to Trash*) atau klik folder lain lalu periksa lagi.
   - ☐ **2.2 Lulus** — Item hilang dari *Koleksi B* tetapi **tetap ada** di *All References* dan *Koleksi A*, dan **file PDF-nya tidak terhapus** dari `data/pdfs/`.
3. Tutup aplikasi (`File → Keluar` / tombol × lalu pilih Quit dari tray bila diminta). Pastikan di Task Manager proses `SitasiRS.exe` sudah berhenti.
   - ☐ **2.3 Lulus** — File `library.sqlite-wal` dan `library.sqlite-shm` tidak menyisakan jurnal aktif yang belum di-checkpoint (file `-wal` hilang atau berukuran 0 byte setelah `PRAGMA wal_checkpoint(TRUNCATE);`).
4. Pindahkan **seluruh folder ekstrak beserta subfolder `data/`** ke lokasi berbeda dengan huruf drive berbeda (contoh dari `D:\Uji-SitasiRS` ke `E:\Simpan Baru\SitasiUSB` atau ke flashdisk `F:\SitasiRS`).
   - Klik dua kali `SitasiRS.exe` **dari folder baru itu** (jangan lewat shortcut lama).
   - ☐ **2.4 Lulus** — Seluruh referensi, folder koleksi, tag, dan catatan tetap lengkap; tombol **Buka PDF** pada tab *Berkas* membuka file PDF yang ikut pindah (karena path tersimpan relatif `pdfs/...`, bukan `D:\...`).
5. Letakkan aplikasi di direktori yang **tidak dapat ditulis** oleh user biasa (misalnya subfolder di `C:\Program Files\` yang izin tulisnya dibatasi, dengan `PORTABLE_MODE.txt` tetap ada).
   - Jalankan `SitasiRS.exe` sebagai user normal (tanpa Run as administrator).
   - ☐ **2.5 Lulus** — Muncul dialog ramah yang menawarkan menggunakan `%LOCALAPPDATA%\SitasiRS` atau memilih folder tulis lain (`Pilih folder...`). Aplikasi **tidak panic/crash**.
6. Buka `SitasiRS.exe` satu kali, lalu klik dua kali `SitasiRS.exe` sekali lagi (atau dua kali berurutan sangat cepat).
   - ☐ **2.6 Lulus** — **Tidak muncul proses kedua** yang terus berjalan dan mengunci database; jendela aplikasi yang sudah ada **difokuskan/dimunculkan ke depan** (atau Quick Picker terbuka bila dikirim dengan parameter `--picker`).
7. Uji argumen baris perintah headless dari PowerShell:
   ```powershell
   .\SitasiRS.exe --version
   .\SitasiRS.exe --self-check --data-dir "$env:TEMP\sitasirs-selfcheck-uat"
   $LASTEXITCODE
   ```
   - ☐ **2.7 Lulus** — `--version` mencetak versi (`SitasiRS 0.1.0`) dan keluar. `--self-check` berjalan **tanpa membuka jendela GUI** dan mengembalikan kode keluar **`0`** (`$LASTEXITCODE` bernilai `0`), membuktikan inisialisasi SQLite WAL + FTS5, render CSL APA 7 & IEEE oleh `hayagriva`, dan pemuatan `pdfium.dll` berhasil. Cek juga dengan `PRAGMA`/log bahwa data `--data-dir` dibuat di path yang Anda tentukan (bukan di `data/` sebelah exe).

---

## 3. Menyiapkan Microsoft Word untuk Integrasi

1. Buka **Microsoft Word Desktop** (jalankan **Normal**, jangan *Run as administrator*, supaya setara dengan `SitasiRS`).
2. Buat dokumen baru (**File → New → Blank document**) dan simpan sementara sebagai `uji-sitasi.docx` di folder uji (misal `D:\Uji-Word\`).
3. Atur opsi bayangan field Word:
   - Klik **File → Options → Advanced**.
   - Gulir ke **Show document content** → cari dropdown **Field shading** → pilih **When selected** (atau **Always** jika Anda ingin bayangan terus terlihat tanpa perlu seleksi).
   - Pastikan centang **Print field codes instead of their values** **TIDAK aktif**.
   - Klik **OK**.
4. Tekan **`Alt + F9`** sekali di dokumen kosong, lalu sekali lagi kembali.
   - ☐ **3.1 Lulus** — Anda memahami tombol `Alt+F9` sebagai tombol *toggle* melihat kode field vs tampilan hasil di Word (jika keyboard laptop membutuhkan tombol `Fn`, tekan `Fn+Alt+F9`).

---

## 4. Uji Pintasan `Alt+M` Kontekstual, Anti-Bentrok & UIPI

> Catatan fakta teknis: di Word bawaan, `Alt + M` adalah **KeyTip tab Mailings** (surat menyurat). Prompt menetapkan `Alt+M` sebagai default dan mewajibkan pengaturan ganti pintasan serta opsi toolbar mini. Uji keduanya dengan jujur!

1. Jendelakan `SitasiRS` tetap berjalan (boleh di-tray atau di taskbar). Buka **Notepad** (`notepad.exe`) dan klik di area ketiknya sehingga Notepad menjadi jendela depan. Tekan **`Alt + M`**.
   - ☐ **4.1 Lulus** — Quick Citation Picker SitasiRS **TIDAK muncul**. `Alt+M` tidak dibajak ketika aplikasi non-Word sedang aktif (di Notepad, `Alt+M` biasanya tidak melakukan apa-apa atau menu yang sesuai `Alt` — yang penting SitasiRS tidak membuka picker).
2. Klik badan dokumen `uji-sitasi.docx` di **Microsoft Word** sehingga jendela depan milik proses `WINWORD.EXE`, lalu tekan **`Alt + M`**.
   - Catat salah satu hasil nyata di bawah:
     - ☐ Picker SitasiRS muncul langsung tanpa munculnya tab Mailings terpilih, **atau**
     - ☐ Muncul KeyTip Mailings bawaan Word (`M` pada tab Mailings menyala) — catat hasil ini apa adanya pada catatan di bawah lalu lanjutkan ke butir 4.3 untuk memakai alternatif hotkey!
   - Catatan perilaku `Alt+M` di mesin Word Anda: ______________________________________
3. Buka **Pengaturan SitasiRS → Integrasi Word → Pintasan** → pilih **`Alt+Shift+M`** (lalu uji juga **`Ctrl+Shift+M`** dan/atau **`F9`** sesuai preferensi).
   - Tekan tombol **Simpan Pengaturan**.
   - Pastikan fokus kembali ke dokumen Word (`uji-sitasi.docx`) lalu tekan pintasan baru tersebut.
   - ☐ **4.2 Lulus** — Quick Citation Picker muncul **di atas Word**, berukuran kompak sekitar **620 × 380 px**, *always-on-top*, dengan kursor sudah aktif berkedip di **kolom pencarian FTS5** (langsung bisa mengetik tanpa klik mouse). Tekan **`Esc`** → Picker tertutup kembali.
4. Aktifkan opsi **Mini Floating Word Toolbar** di Pengaturan (opsional — uji keberadaannya, lalu matikan lagi di akhir bagian ini bila tidak ingin memakainya).
   - ☐ **4.3 Lulus** — Bilah kecil ramping berisi label teks jelas (*Insert Citation*, *Insert Bibliography*, *Refresh*, *Style*, *Open Library* / padanan bahasanya yang singkat — **tanpa ikon emoji**) muncul saat Word aktif dan kelima tombolnya melakukan aksi nyata (tidak ada tombol kosong).
5. **Uji UIPI (User Interface Privilege Isolation):**
   - Tutup `SitasiRS`. Jalankan `SitasiRS.exe` sebagai **user normal (klik biasa)**.
   - Jalankan Microsoft Word dengan klik kanan → **Run as administrator**.
   - Tekan pintasan picker dan coba tekan `Enter` pada hasil pencarian untuk menyisipkan sitasi ke Word.
   - ☐ **4.4 Lulus** — SitasiRS tidak crash dan tidak diam tanpa pesan; muncul pesan informatif yang menjelaskan bahwa Word berjalan sebagai Administrator sedangkan SitasiRS tidak (UIPI), disertai saran menjalankan keduanya di level yang sama.
   - Setelah selesai, tutup Word dan buka kembali Word secara **Normal** untuk lanjut uji berikutnya.
6. **Uji Retry `RPC_E_CALL_REJECTED` (Word sedang sibuk/dialog modal):**
   - Di Word, buka dialog modal (misalnya tekan `Ctrl+O` untuk jendela *Open* dan **jangan dulu ditutup**), atau ketik huruf `\` untuk memicu komponen tertentu bila mode edit formula aktif.
   - Lewat ikon tray SitasiRS (atau tombol Insert Citation di aplikasi utama SitasiRS) kirim perintah sisip sitasi.
   - ☐ **4.5 Lulus** — Setelah percobaan ulang singkat beberapa kali, aplikasi memberi pesan ramah bahwa Word sedang sibuk / menampilkan dialog dan meminta mencoba lagi setelah dialog ditutup — **tidak hang forever** dan **tidak membuat proses SitasiRS crash**.

---

## 5. Quick Citation Picker: Navigasi, Multi-Sitasi, Locator, Suppress Author & Retraksi

Gunakan gaya **APA 7th** dan bahasa sitasi **`id-ID`** pada dropdown gaya di SitasiRS / pengaturan dokumen untuk pengamatan awal.

1. Tekan pintasan picker aktif di Word (mis. `Alt+Shift+M`).
2. Ketik sebagian judul/penulis di kolom pencarian → daftar hasil tersaring (tanpa klik mouse).
   - Gunakan tombol panah **`↓`** dan **`↑`** untuk berpindah sorotan baris hasil.
   - ☐ **5.1 Lulus** — Sorotan baris bergerak mulus dengan tombol `↑`/`↓`.
3. Pada baris pertama tekan **`Tab`** → baris masuk ke daftar **Multi-Sitasi** yang akan disisipkan (ada penanda/chip jumlah item terpilih = 1). Pindah ke baris kedua dengan `↓` lalu tekan **`Tab`** lagi (terpilih = 2).
4. Isi kolom:
   - **Prefix**: `Lihat juga `
   - **Suffix**: `, argumen penulis ditekankan`
   - **Locator**: `12–15` (pastikan dropdown label locator berisi `page` / halaman, dan coba juga label `chapter` untuk input `Bab 3` pada percobaan kedua).
5. Tekan **`Enter`**.
   - ☐ **5.2 Lulus** — Satu sitasi gabungan multi-item disisipkan pada posisi kursor di Word dalam **satu** field Word (mis. `Lihat juga (Masroni et al., 2024; Budi, 2025), argumen penulis ditekankan` — posisi persis prefix/suffix mengikuti gaya CSL APA yang berlaku). Pemeriksaan dengan `Alt+F9` menunjukkan `citationItems` berisi **2 objek** masing-masing dengan `itemData`, `prefix`, `suffix`, dan/atau `locator`.
6. Uji **Suppress Author** untuk gaya naratif:
   - Ketik secara manual di Word: `Masroni dan rekan-rekannya` (atau `Masroni dkk.` sesuai tulisan Anda).
   - Buka Quick Picker, centang **Suppress Author** (*Sembunyikan nama penulis*), pilih referensi Masroni (tahun 2024), dan tekan `Enter`.
   - ☐ **5.3 Lulus** — Field Word yang muncul menampilkan bagian tahun/nomor tanpa mengulang penulisnya (misalnya `(2024)` pada gaya author-date — pastikan gaya APA menampilkan tahun dalam kurung saat `suppress-author: true` pada field).
7. **Peringatan Retraksi:**
   - Jika Anda sudah mengimpor snapshot CSV Retraction Watch yang memuat DOI salah satu referensi uji (atau menandai referensi uji dengan status retraksi bila tersedia di fitur uji/metadata), cari referensi tersebut di Quick Citation Picker.
   - ☐ **5.4 Lulus** — Muncul **peringatan merah** yang jelas di samping referensi tersebut di dalam Quick Citation Picker (memuat teks peringatan retraksi, bukan hanya warna kecil tanpa penjelasan). Anda tetap dapat membatalkan (`Esc`) dan tidak terpaksa mengutipnya.

---

## 6. Word Field Asli, Field Shading Abu-abu, Cetak/PDF & `Alt+F9`

Lakukan pada sitasi hasil Bagian 5 di `uji-sitasi.docx` (kembali ke tampilan hasil dengan `Alt+F9` bila sedang menampilkan kode).

1. Gunakan tombol panah keyboard `←`/`→` atau klik **di atas teks sitasi** tersebut sehingga kursor berada di dalam sitasi, lalu seleksi sitasi tersebut (mis. blok teksnya atau klik satu kali pada field).
   - ☐ **6.1 Lulus** — Tampak **bayangan abu-abu (*Field Shading*) bawaan Microsoft Word** di belakang sitasi (bukan kotak bergaris warna biru hyperlink dan bukan warna highlight abu permanen yang tercetak). Bila tidak muncul saat tidak diseleksi, ini normal jika `Field shading` diset `When selected`; coba pilih `Always` sementara di `File → Options → Advanced` untuk mengonfirmasi itu memang bayangan field bawaan Word.
2. Tekan **`Alt + F9`**.
   - ☐ **6.2 Lulus** — Teks berubah memperlihatkan kode field Word lengkap: `{ ADDIN CSL_CITATION {"citationID":...,"citationItems":[{"id":...,"itemData":{"type":...,"title":...,"author":[...],"issued":...}}...],"properties":{...},"schema":"https://github.com/citation-style-language/schema/raw/master/csl-citation.json"} }` (JSON dapat tampil utuh dalam satu instruksi; periksa bahwa JSON tersebut valid dan memuat judul/penulis/tahun yang benar). Tekan **`Alt + F9`** lagi untuk kembali ke hasil.
3. Ekspor dokumen ke PDF melalui **File → Save As → Browse → Save as type: PDF (*.pdf)** dengan nama `uji-sitasi.pdf` lalu buka PDF tersebut di pembaca PDF atau SitasiRS PDF Reader.
   - ☐ **6.3 Lulus** — Pada PDF hasil, sitasi tampil **sebagai teks sitasi rapi `(Masroni, 2024)` dan TIDAK tampak bayangan abu-abu di belakangnya**, dan kode JSON field juga tidak tampak.

---

## 7. Insert Bibliography, Italic, Hanging Indent, Disambiguasi & Refresh IEEE

Siapkan 4 referensi:
- Masroni (2024) — judul A, jurnal `Jurnal Manajemen Kesehatan`
- Masroni (2024) — judul B berbeda dari judul A (sengaja sama penulis & tahun untuk menguji disambiguasi!)
- Suharto (2021) — buku berjudul *Metodologi Penelitian Kuantitatif* (jenis item `book` supaya judul buku juga dapat diperiksa italic-nya)
- Sutrisno (2019) — artikel jurnal

1. Sisipkan keempat sitasi tersebut di paragraf berbeda dalam urutan acak (misal urutan kemunculan pertama: **Sutrisno → Masroni B → Suharto → Masroni A**).
2. Di SitasiRS (atau melalui jendela picker / toolbar Word bila tersedia tombolnya) tekan tombol **Insert Bibliography**.
   - ☐ **7.1 Lulus** — Daftar pustaka disisipkan di akhir posisi yang benar **di dalam Word Field `ADDIN CSL_BIBLIOGRAPHY`** (periksa dengan `Alt+F9` bahwa kode fieldnya adalah `ADDIN CSL_BIBLIOGRAPHY` — bukan sekadar mengetik teks biasa tanpa field). Tekan `Alt+F9` kembali untuk melihat hasil.
3. Periksa format daftar pustaka APA 7:
   - ☐ **7.2 Lulus (Italic)** — Nama jurnal (`Jurnal Manajemen Kesehatan`) dan nomor volume sesuai gaya APA tampak ***italic***; pada entri buku, **judul buku** (*Metodologi Penelitian Kuantitatif*) tampak ***italic***. Anda bisa mengklik dua kali kata jurnal lalu melihat tombol italic (`I`) pada ribbon Font Word menyala aktif.
   - ☐ **7.3 Lulus (Hanging indent 1,27 cm / 0,5 in)** — Pada entri daftar pustaka yang memanjang ke baris kedua, **baris pertama rata kiri dan baris lanjutan menjorok ke dalam**. Blok seluruh entri daftar pustaka, klik kanan → **Paragraph → Indents and Spacing**: pastikan *Left indent* = `1,27 cm` (atau `0.5"` pada Word satuan inci) dan *Special* = `Hanging` dengan *By* = `1,27 cm` / `0.5"`.
   - ☐ **7.4 Lulus (Abjad & Disambiguasi `2024a`/`2024b`)** — Urutan daftar pustaka berdasarkan alfabet marga (`Masroni...` sebelum `Suharto...` dan `Sutrisno...`) dan kedua karya Masroni 2024 diberi penanda tahun **`2024a`** dan **`2024b`** yang konsisten dengan label tahun pada sitasi di badan teks.
4. Uji beralih gaya ke **IEEE**:
   - Ubah gaya aktif ke **IEEE** di pemilih gaya SitasiRS lalu tekan tombol **Refresh**.
   - ☐ **7.5 Lulus** — Semua sitasi `ADDIN CSL_CITATION` dalam dokumen berubah menjadi nomor kurung siku `[1]`, `[2]`, dst., dan daftar pustaka di dalam field `ADDIN CSL_BIBLIOGRAPHY` diubah menjadi daftar bernomor `[1]`, `[2]`, dst. yang cocok dengan nomor sitasi di paragraf.
5. **Renumbering setelah memindah paragraf (`Refresh`):**
   - Blok seluruh paragraf yang berisi sitasi `Sutrisno` (yang semula mendapat nomor paling besar, misalnya `[4]` — catat nomor pastinya di sini: `____`), tekan **`Ctrl+X`** (*Cut*).
   - Klik di awal dokumen (sebelum paragraf pertama), tekan **`Ctrl+V`** (*Paste*) sehingga paragraf itu kini menjadi **paragraf pertama yang mengandung sitasi**.
   - Tekan tombol **Refresh** satu kali di SitasiRS (atau pada Mini Floating Word Toolbar).
   - ☐ **7.6 Lulus** — Paragraf yang baru dipindah ke paling atas kini berisi sitasi **`[1]`**, sitasi yang sebelumnya `[1]` turun menjadi `[2]` (dan seterusnya secara konsisten sesuai urutan kemunculan baru), dan daftar pustaka `ADDIN CSL_BIBLIOGRAPHY` otomatis diurutkan ulang sesuai nomor `[1]`, `[2]`, `[3]` yang baru!
6. Uji gaya **Vancouver, Harvard, Chicago (Author-Date), Chicago (Notes — bila menggunakan footnote Word, coba sisipkan sitasi lewat footnote Word: `References → Insert Footnote` lalu sisipkan sitasi ke dalam footnote, lalu Insert Bibliography / Refresh!) dan MLA 9th**.
   - ☐ **7.7 Lulus** — Gaya Vancouver, Harvard, Chicago Author-Date, MLA 9 bekerja mengubah gaya sitasi & bibliografi. Untuk pengujian footnote/endnote (sesuai §5.6 poin 5 prompt mewajibkan pemindaian seluruh dokumen termasuk **footnotes & endnotes**):
     - Sisipkan sebuah sitasi melalui Quick Picker saat kursor berada **di dalam teks footnote** di bagian bawah halaman Word.
     - Kembali ke badan dokumen dan jalankan **Refresh** / **Insert Bibliography**.
     - ☐ **7.8 Lulus** — Sitasi yang berada di footnote (dan bila dicoba di endnote, juga terpindai) ikut terdeteksi dan itemnya muncul di daftar pustaka dokumen.

---

## 8. Gaya Bahasa `id-ID` vs `en-US` (`dkk.`/`et al.`, `dan`/`&`) dan Custom `.csl`

1. Pilih gaya **APA 7th** dengan bahasa **English (`en-US`)** → Refresh.
   - ☐ **8.1 Lulus** — Pada referensi dengan ≥3 penulis sitasi tampil memakai `et al.` dan pada referensi dua penulis penghubung memakai `&` di sitasi parentetis (misal `(Santoso & Wibowo, 2023)`) sesuai CSL.
2. Ganti bahasa sitasi/locale ke **Indonesia (`id-ID`)** → Refresh.
   - ☐ **8.2 Lulus** — Terminologi `et al.` berubah menjadi **`dkk.`** dan penghubung pada sitasi memakai **`dan`** (catatan: cek perilaku nyata locale `id-ID` resmi CSL — beberapa gaya seperti `apa.csl` versi tertentu menyembunyikan `et al.` via `<terms>` lokal atau menaruh `&` secara default style; catat hasil aktual yang muncul di sini dan laporkan sebagai bug bila tidak memenuhi keinginan `id-ID`: ____________________).
3. Muat file `.csl` kustom:
   - Unduh atau siapkan salah satu file `.csl` dari katalog gaya (misalnya gaya jurnal kampus Indonesia, contoh `sinta-journal` bila tersedia atau salah satu file dari katalog 2.600+ di Settings → Gaya Sitasi).
   - ☐ **8.3 Lulus** — Fitur impor `.csl` menyalin file tersebut ke folder `./data/csl_styles/` dan nama gayanya muncul di dropdown gaya, lalu dapat dipilih dan merender sitasi & daftar pustaka tanpa pesan error. Matikan Wi-Fi/koneksi internet Anda lalu klik **Refresh** lagi → sitasi tetap dapat diperbarui secara **offline** menggunakan file `.csl` tersebut!

---

## 9. Undo Satu Langkah (`Ctrl+Z` Melalui `UndoRecord`)

Lakukan tiap percobaan pada dokumen `uji-sitasi.docx` yang sudah menyimpan isi teks biasa Anda (sehingga mudah melihat batas undo). Untuk **setiap** baris berikut, lakukan aksinya sekali, lalu tekan **`Ctrl+Z` tepat SATU kali**:

| Aksi | Jumlah `Ctrl+Z` untuk kembali seperti semula | Lulus? |
|---|---|---|
| Sisip satu sitasi baru (`Insert Citation`) | 1 kali | ☐ |
| Ubah prefix/locator sitasi yang sudah ada (`Edit Citation` — edit lewat picker dari sitasi terpilih) | 1 kali | ☐ |
| Sisipkan daftar pustaka baru (`Insert Bibliography`) | 1 kali | ☐ |
| Ganti gaya dari APA ke IEEE / sebaliknya (`Switch Style`) | 1 kali | ☐ |
| Jalankan `Refresh` setelah urutan paragraf dipindah (`Refresh`) | 1 kali | ☐ |

- Catatan jika ada baris yang membutuhkan lebih dari 1 kali `Ctrl+Z` (tuliskan berapa kali dan perilaku yang muncul — ini indikasi `UndoRecord` tidak dibungkus utuh dan harus diperbaiki): ______________________________________

---

## 10. Kompatibilitas Mendeley Desktop Lama, Zotero & *Traveling Library*

> Gunakan dua file fixture `.docx` yang disediakan proyek di folder `tests/fixtures/` (`mendeley_sample.docx` dan `zotero_sample.docx`) — tersedia publik di repositori dan tidak memerlukan akun Mendeley maupun Zotero. Untuk keselamatan, salin keduanya ke folder uji `D:\Uji-Word\` terlebih dahulu:
> 1. Unduh dua file fixture `.docx` yang **sudah tersedia di repositori** (dapat diunduh langsung dari tombol Download raw pada pratinjau file GitHub):
>    - `https://github.com/akunaiku2-ux/Sitasi-RS/blob/arena/34026829-sitasi-rs/tests/fixtures/mendeley_sample.docx` → simpan sebagai `mendeley-sample.docx`
>    - `https://github.com/akunaiku2-ux/Sitasi-RS/blob/arena/34026829-sitasi-rs/tests/fixtures/zotero_sample.docx` → simpan sebagai `zotero-sample.docx`
>    Keduanya adalah paket OpenXML `.docx` asli berisi struktur `<w:fldChar>` + `<w:instrText>` field nyata (dan sengaja dipecah ke beberapa `<w:instrText>` seperti keluaran Word asli). Buka kedua file itu di Microsoft Word untuk melihatnya tampil sebagai field Word.

1. Buka `mendeley-sample.docx` (containing instruksi `ADDIN CSL_CITATION {...itemData...}` dengan beberapa item yang **tidak ada** di library SitasiRS lokal Anda — misalnya judul `"Old Mendeley Traveling Paper"`).
   - Klik tombol **Audit `.docx`** di SitasiRS dan pilih file dokumen tersebut (atau biarkan SitasiRS memindai dokumen Word yang sedang aktif bila fitur pemindaian dokumen aktif disediakan).
   - ☐ **10.1 Lulus** — Auditor membaca dan melaporkan sitasi-sitasi `ADDIN CSL_CITATION` beserta penulis/tahun/judul dari **`itemData` (*traveling library*)**, tanpa menuntut item itu sudah ada di SQLite lokal.
2. Jalankan **Refresh** pada dokumen tersebut dari SitasiRS (pilih pembaruan menggunakan *traveling library* `itemData` bila muncul dialog tanya, karena itemnya belum ada di library lokal).
   - ☐ **10.2 Lulus** — Tampilan hasil sitasi dan daftar pustaka diperbarui mengikuti gaya aktif SitasiRS dengan benar, bukan menghilangkan sitasi yang itemnya tidak ada di database lokal.
3. Klik opsi **Impor referensi dari dokumen ini ke Library**.
   - ☐ **10.3 Lulus** — Referensi dari `itemData` tersebut masuk ke *All References* di SitasiRS dengan judul, penulis, tahun, dan identifier yang sesuai (tanpa duplikat ketika Anda menekan tombol itu dua kali untuk dokumen yang sama — logika merge berdasarkan ID/DOI/itemData yang sama). Tekan **Move to Trash / undo** di aplikasi tidak merusak teks hasil dokumen sampai Anda memilih refresh kembali.
4. Buka `zotero-sample.docx` yang berisi instruksi field `ADDIN ZOTERO_ITEM CSL_CITATION{...} RND...` dan/atau `ADDIN ZOTERO_BIBL ... CSL_BIBLIOGRAPHY`.
   - Jalankan **Audit `.docx`** pada file itu (atau perintah pemeriksaan dokumen Word aktif).
   - ☐ **10.4 Lulus** — Laporan auditor menampilkan secara terpisah dan eksplisit **daftar sitasi Zotero (`ADDIN ZOTERO_ITEM CSL_CITATION`) yang ditemukan di dokumen** serta membaca metadata `itemData`-nya dengan benar (tidak gagal gara-gara spasi tanpa jarak setelah `CSL_CITATION` maupun akhiran `RND...` — apalagi bila instruksi `instrText` terpotong ke beberapa `<w:r>`!). Sistem **tidak merusak** instruksi Zotero di dokumen asli bila Anda hanya menjalankan Audit.

---

## 11. Export Clean Copy (`Unlink Fields`) — Menyimpan Salinan, Asli Utuh

1. Buka `uji-sitasi.docx` yang sudah berisi sitasi aktif dan bibliografi di Word (atau gunakan file yang sudah disimpan dengan Ctrl+S dan ditutup bila memakai fitur Clean Copy langsung dari file di aplikasi).
2. Jalankan fitur **Export Clean Copy (Unlink Fields)** → simpan ke folder yang sama; aplikasi menamainya atau menyimpan sebagai `uji-sitasi_clean.docx`.
   - ☐ **11.1 Lulus** — File baru `uji-sitasi_clean.docx` benar-benar ada di disk. File asli `uji-sitasi.docx` **tidak berubah** (masih memiliki field aktif — buka file asli di Word dan tekan `Alt+F9` membuktikan `ADDIN CSL_CITATION` masih ada).
3. Buka `uji-sitasi_clean.docx` di Microsoft Word:
   - ☐ **11.2 Lulus** — Isi tampilan sitasi dan daftar pustaka tampak sama (termasuk huruf *italic* jurnal/buku dan hanging indent tetap terlihat rapi), tetapi saat menekan **`Alt + F9`** kode instruksi `ADDIN` sudah **hilang/digantikan menjadi teks biasa** (sitasi tidak berbayang abu field lagi, karena sudah menjadi teks biasa siap kirim ke editor jurnal).

---

## 12. Auditor `.docx` Lengkap, Retraksi, Duplikat, Merge, Auto-Sync

1. Siapkan 1 folder koleksi berisi 5 referensi di SitasiRS:
   - Ref 1: dikutip di `uji-sitasi.docx`, metadata lengkap.
   - Ref 2: **tidak dikutip** di `uji-sitasi.docx` (harus muncul sebagai referensi belum dikutip).
   - Ref 3: metadata kurang (misal volume/halaman/DOI sengaja dikosongkan pada jenis artikel jurnal) dan dikutip atau ada di koleksi uji.
   - Ref 4: memiliki DOI yang ada di file CSV Retraction Watch contoh yang Anda impor melalui Pengaturan → Retraction Watch (*Impor CSV lokal*), lalu dikutip ke dalam dokumen `.docx` uji.
2. Buka **Audit `.docx`** di SitasiRS, pilih `uji-sitasi.docx`, pilih cakupan koleksi uji (atau seluruh library sesuai label jelas UI) → klik **Jalankan Audit**.
   - ☐ **12.1 Lulus (Retraksi dikutip)** — Bagian peringatan retraksi menampilkan Ref 4 yang dikutip di dokumen.
   - ☐ **12.2 Lulus (Belum dikutip)** — Bagian referensi yang belum pernah dikutip menampilkan Ref 2.
   - ☐ **12.3 Lulus (Metadata kurang)** — Bagian kelengkapan metadata menampilkan Ref 3 dan menyebutkan jenis field yang kurang secara tegas (tahun/volume/halaman/DOI yang kosong).
   - ☐ **12.4 Lulus (Sitasi lama Mendeley/Zotero)** — Bagian statistik menunjukkan jumlah sitasi field lama Mendeley (`ADDIN CSL_CITATION` lama) dan/atau Zotero (`ADDIN ZOTERO_ITEM CSL_CITATION`) yang ada di file `.docx` tersebut (membedakan sitasi milik SitasiRS bila dilacak — jika format field SitasiRS sama dengan Mendeley klasik maka tampilkan keterangan jujur bahwa SitasiRS dan Mendeley Desktop berbagi penanda `ADDIN CSL_CITATION` yang sama).
3. **Deteksi duplikat & Merge Non-Destruktif:**
   - Buat 2 referensi dengan DOI yang sama (atau judul sangat mirip & tahun sama) di mana masing-masing punya tag berbeda (`tagA` vs `tagB`), koleksi berbeda (`KolA` vs `KolB`), catatan berbeda, dan satu punya lampiran PDF lokal.
   - Buka tampilan **Duplicates / Kemungkinan Duplikat** di sidebar kiri → klik **Merge / Gabungkan** → modal *Duplicate Merger* muncul → pilih metadata yang lebih lengkap dan klik **Konfirmasi Merge**.
   - ☐ **12.5 Lulus** — Item hasil penggabungan memiliki gabungan **kedua koleksi** (`KolA` + `KolB`), **kedua tag** (`tagA` + `tagB`), **kedua catatan**, dan **lampiran PDF tetap ada** tanpa PDF fisik diduplikasi di disk! Item yang digabung masuk ke status trashed/riwayat non-destruktif (dapat di-*Undo* atau dipulihkan dari Trash sesuai mekanisme undo aplikasi), tidak dihapus permanen langsung dari disk.
4. **Auto-Sync `.bib` / `.yml`:**
   - Di **Pengaturan**, aktifkan *Auto-sync references.bib* dan/atau *Auto-sync references.yml* lalu simpan.
   - Edit judul salah satu referensi di panel kanan (*Info*) lalu klik **Simpan**.
   - Buka file di `data/exports/references.bib` dan/atau `data/exports/references.yml` dengan editor teks.
   - ☐ **12.6 Lulus** — Isi file langsung mencerminkan judul yang baru disimpan (ditulis ulang secara atomik tanpa file setengah tertulis `.tmp` tertinggal) dan memiliki sintaks valid.

---

## 13. Multi-Stage PDF Pipeline, UI Verifikasi Side-by-Side, OJS/SINTA & Unduh OA Legal

1. **Impor PDF jurnal Indonesia ber-DOI (OJS/SINTA):**
   - Seret file PDF artikel berbahasa Indonesia (yang mencantumkan penulis dengan gelar seperti `Dr. Nama Belakang, S.Si., M.Si.`, `Vol. X, No. Y`, `hal. ...`, dan URL/DOI di halaman 1 atau 2) dari Windows Explorer langsung ke tabel tengah aplikasi atau ke folder koleksi di sidebar kiri.
   - ☐ **13.1 Lulus (Drag-and-Drop file)** — File PDF yang dijatuhkan ke aplikasi masuk antrean impor dan diolah di background (UI tetap bisa digerakkan, ada indikator antrean background yang bergerak dan hilang saat selesai). Menjatuhkan ke folder koleksi di sidebar otomatis mengaitkan referensi hasil impor ke koleksi tersebut.
   - Klik tombol **Verifikasi Visual** pada item PDF yang baru masuk.
   - ☐ **13.2 Lulus (Side-by-side gambar PDF + form + lencana)** — Muncul layar **Verify Metadata Side-by-Side**: sisi **kiri menampilkan gambar render halaman 1 PDF yang tajam** (coba tombol **Zoom +**, **Zoom -**, dan **Halaman 2** → gambar halaman PDF benar-benar berubah tajam, bukan placeholder kotak kosong!). Sisi **kanan menampilkan formulir metadata**, **lencana/indikator warna 🟢/🟡/🔴 + label status**, sumber metadata (mis. `crossref` / `openalex` / `pdf_internal` / `ris` / `manual`), dan **alasan skor kepercayaan** berbahasa manusiawi (misalnya "DOI ditemukan di teks halaman 1; judul cocok 94% dengan Crossref; nama belakang penulis pertama cocok").
   - Gelar akademik penulis di panel penulis (misal `Dr.`, `Prof.`, `Ir.`, `H.`, `S.T.`, `S.Kom.`, `M.T.`, `Ph.D.`, `Sp.PD`) telah dibersihkan dari nama penulis. **Pastikan kata "Dr." atau "Sp.PD" yang sengaja ada di JUDUL artikel (jika ada) TIDAK ikut terhapus dari field Judul!** (buat referensi manual uji dengan judul mengandung `"Peran Dr. dan Praktik S.Kep"` dan klik tombol pembersihan nama → hanya daftar penulis yang berubah, **judul tetap utuh**).
   - ☐ **13.3 Lulus (Pembersihan gelar & nama Indonesia benar)** — Gelar dibersihkan hanya pada nama penulis, nama satu kata (`Sukarno`) dapat diset **Nama satu kata** atau **Swap** 1 klik mengembalikan/tukar Given dan Family dengan benar tanpa muncul koma ganda saat disalin CSL/BibTeX.
   - Untuk PDF berstatus hijau: tekan tombol **Terima** pada baris pertama (atau impor 3 PDF hijau dan tekan **Terima Semua yang Hijau**).
     - ☐ **13.4 Lulus** — Status item tersimpan ke perpustakaan dan tanda status di tabel utama berubah jadi hijau terverifikasi. Untuk item berstatus kuning (`Needs Review`), klik salah satu kandidat alternatif yang disediakan di modal → formulir kanan terisi data kandidat itu → tekan **Terima** → data tersimpan. Untuk item merah (`Unresolved`) / PDF hasil scan (file PDF hasil scan gambar tanpa teks yang bisa Anda siapkan sendiri, misal dari pindai halaman kertas menjadi 1 halaman gambar PDF) → aplikasi menandai status **Unresolved / PDF scan**, menampilkan thumbnail halaman 1 PDF scan di panel kiri agar Anda bisa membaca judulnya dengan mata lalu mengetik DOI atau judul pada form dan klik **Lookup Ulang DOI** atau mengedit manual.
2. **Pengulangan DOI pada footnote / daftar pustaka (uji klasik Mendeley salah ambil artikel lain):**
   - Gunakan PDF artikel X yang di halaman 1–2nya mengutip referensi lain Y (ada baris `doi.org/10.xxxx/DOI_YANG_BUKAN_MILIK_ARTIKEL_INI` pada daftar pustaka).
   - ☐ **13.5 Lulus** — Pipeline menolak mengambil DOI Y dari daftar pustaka sebagai DOI utama artikel X tanpa verifikasi keselarasan judul! Bila DOI yang salah tetap terambil sebagai kandidat, layar verifikasi menunjukkan skor rendah/kuning/merah dengan alasan ketidakcocokan judul — pengguna melihat ketidakcocokan itu secara transparan.
3. **Unduh Open Access Legal & Anti HTTP-200 HTML Palsu:**
   - Pilih referensi dengan DOI Open Access terkenal (mis. artikel PLOS/PeerJ/eLife atau arXiv yang Anda ketahui memang gratis terbuka) → klik **Cari PDF** (satuan atau pilih beberapa baris lalu klik batch Cari PDF bila tersedia).
   - ☐ **13.6 Lulus (Unduh OA legal berhasil)** — PDF terunduh lewat sumber legal (Unpaywall bila email diisi, OpenAlex, arXiv/PMC, atau `citation_pdf_url` halaman OJS resmi), lulus validasi 5 byte `%PDF-` (tab *Berkas* menunjukkan status PDF valid dan `sha256` terisi), tersimpan di `data/pdfs/` dengan nama rapi seperti `2024_Masroni_ManajemenMutuRumahSakit.pdf` (tidak ada karakter `\ / : * ? " < > |`, panjang path total jauh di bawah 260 karakter, dan bila nama file sudah ada untuk artikel berbeda diberi akhiran `_2`).
   - Pilih referensi ber-DOI dari jurnal berbayar (paywall, mis. artikel Elsevier/Springer berbayar tertentu yang tidak memiliki salinan OA di Unpaywall/OpenAlex) → klik **Cari PDF**.
   - ☐ **13.7 Lulus (Fallback Paywall Ramah — bukan crash/bukan mengunduh HTML login sebagai PDF)** — Status informasi menampilkan **`Paywall / Butuh Browser`**, tidak muncul file PDF palsu berisi halaman HTML login, dan muncul tombol **Buka di Browser** (mengkliknya membuka halaman artikel DOI resmi di browser default Anda).
   - Simpanlah sebuah file `.pdf` sungguhan secara manual dari browser Anda ke folder **`Downloads`** Windows Anda (misalnya artikel yang Anda akses legal melalui langganan institusi kampus). Di SitasiRS klik tombol **Tangkap PDF Terbaru dari Folder Downloads** pada referensi tersebut (fitur opsional watcher/tombol dari §5.5 — klik tombol, bukan watcher otomatis tanpa izin).
   - ☐ **13.8 Lulus** — File PDF terbaru dari folder Downloads disalin (atau dipindah sesuai opsi UI yang tertulis jelas — pastikan UI menyatakan salin/pindah!) ke `data/pdfs/` dengan nama rapi sesuai template, ditautkan ke referensi, dan path di database tetap relatif.
4. **Impor URL Halaman OJS (Meta HTML):**
   - Salin URL halaman landing sebuah artikel jurnal berbasis OJS Indonesia (domain kampus `.ac.id` atau domain jurnal OJS terbuka) yang memiliki tag `<meta name="citation_title">` dan `<meta name="citation_pdf_url">` di sumber HTML-nya.
   - Pilih menu **Tambah → Impor dari URL OJS / Halaman Jurnal**, tempel URL tersebut, tekan OK.
   - ☐ **13.9 Lulus** — Judul, banyak penulis (`citation_author` berulang — semua penulis masuk, bukan hanya penulis pertama!), nama jurnal (`citation_journal_title`), volume, nomor (`citation_volume`, `citation_issue`), halaman (`citation_firstpage`–`citation_lastpage`), tanggal/tahun, DOI dan ISSN terisi di pratinjau/tambahan metadata. Jika URL meta menyediakan `citation_pdf_url` dan PDF-nya berstatus Open Access publik tanpa login, klik **Cari PDF** mengambil PDF legal tersebut dengan validasi `%PDF-`.

---

## 14. Lookup Online (DOI, Batch DOI, ISBN, arXiv, PMID, Judul) & Impor/Ekspor Lossless

1. **Lookup satuan:** klik **Tambah via DOI**, masukkan satu DOI artikel valid (atau URL lengkap `https://doi.org/10.xxxx/...` dengan prefiks `doi:` untuk menguji pembersihan prefiks).
   - ☐ **14.1 Lulus** — Proses berjalan asinkron (UI tidak freeze), timeout terkendali, dan metadata muncul lengkap (penulis lengkap sesuai urutan, tahun, judul, jurnal, volume/nomor/halaman bila tersedia di Crossref/DataCite/OpenAlex).
2. **Batch Lookup & Cancel:** klik menu `+ Tambah` → **Batch DOI/ISBN/PMID/arXiv**, tempel sekitar **25–40 baris** berisi campuran DOI valid, `https://doi.org/...`, satu arXiv ID valid (`1706.03762`), satu ISBN valid (contoh ISBN buku terkenal), satu PMID valid dari PubMed, dan 2 string sengaja salah (`10.99999/doi-yang-tidak-ada-123456`).
   - Klik **Mulai**. Biarkan 3–4 baris terproses lalu klik tombol **Cancel**.
   - Ulangi sekali dengan 10 baris tanpa menekan Cancel sampai selesai (perhatikan log interval permintaan arXiv bila Anda memasukkan beberapa arXiv ID: harus berjarak **minimal 3 detik** satu sama lain — Anda dapat mengukur jam di layar untuk dua baris arXiv berurutan!).
   - ☐ **14.2 Lulus (Progres per baris & summary)** — Setiap baris menampilkan statusnya masing-masing (`Menunggu`, `Mencari...`, `Berhasil`, `Gagal: ...`) dan di akhir muncul ringkasan jumlah `Berhasil X · Gagal Y`.
   - ☐ **14.3 Lulus (Tombol Cancel bekerja)** — Tombol Cancel menghentikan permintaan lanjutan tanpa hang dan baris yang belum diproses ditandai `Dibatalkan`, ringkasan menampilkan jumlah batal dengan benar, dan UI tetap responsif.
   - ☐ **14.4 Lulus (Rate limit arXiv dihormati)** — Dua lookup arXiv berurutan dilakukan dengan jeda minimal sekitar 3 detik (tidak mem-burst puluhan request per detik ke arXiv). Catatan pengamatan waktu: ____________
3. **Impor & Ekspor Round-Trip Multi-Format:**
   - Gunakan fixture uji multi-bahasa/aksen Anda atau buat referensi berisi: penulis beraksen (`José García`, `François Müller`), huruf non-Latin pada judul atau nama (`李 明` / `山田 太郎` / `Иван Петров`), simbol dasar (`α`, `β`, `ΔG`), judul berakronim/istilah khusus `Pengaruh {COVID-19} terhadap {Indonesia} dalam era {AI}` (atau string biasa `COVID-19 dan Indonesia` bila melalui BibTeX — saat ekspor BibTeX nama `Indonesia`, `COVID-19`, `IEEE`, `SQL` harus mendapat kurung kurawal pelindung `{Indonesia}` / `{COVID-19}` sesuai kemampuan proteksi BibTeX kita).
   - Ekspor satu per satu sebagai: **BibTeX `.bib`**, **BibLaTeX `.bib`**, **RIS `.ris`**, **EndNote `.enw`**, **NBIB `.nbib`**, **CSL-JSON `.json`**, dan **Hayagriva YAML `.yml`**.
   - Kemudian pada perpustakaan uji `--data-dir` terpisah (jalankan `SitasiRS.exe --data-dir "D:\UjiRoundtrip"`), impor ulang ketujuh file ekspor tersebut satu per satu dan bandingkan dengan referensi asli.
   - ☐ **14.5 Lulus (Round-trip & UTF-8)** — Penulis, urutan penulis, judul, nama jurnal/buku, tahun, volume, nomor, halaman awal–akhir, DOI lowercase bersih, ISBN/ISSN, URL, abstrak, dan tag utama tersalin sesuai format yang memang menampung field tersebut, karakter beraksen/non-Latin UTF-8 tidak berubah menjadi tanda tanya/huruf rusak (`Ã©`, `?` sembarang), dan kunci penulis satu kata tidak berubah menjadi koma aneh. Catat field khusus apa saja yang secara format memang tidak ada di tag RIS/NBIB sederhana sehingga disimpan/dibaca lewat field catatan/extra — lihat hasil pengamatan: ____________
   - Uji encoding file input: buat file `.ris` dan `.enw` tersimpan sebagai **UTF-8 dengan BOM** (Notepad → Save as → Encoding: UTF-8 with BOM) dan salinan lain sebagai **ANSI / Windows-1252** (berisi karakter aksen `é`, `ö`, `ñ` — simpan di Notepad lama sebagai ANSI).
   - ☐ **14.6 Lulus (UTF-8 BOM & Windows-1252)** — Kedua file berhasil diimpor dan huruf aksen dibaca benar tanpa mojibake (`Ã©` tidak muncul pada file ANSI Windows-1252).
4. **Migrasi 1-Klik Zotero / Mendeley dari File Ekspor:**
   - Gunakan file ekspor nyata `Zotero_CSL.json` / `Mendeley.bib` / `Mendeley.ris` milik Anda (atau ekspor contoh Zotero CSL-JSON yang menyertakan jalur PDF lokal pada metadata `file` — misal field CSL-JSON `"file": "file:///C:/Users/.../pdfs/paper.pdf"` atau objek attachments bila memakai format Zotero export JSON yang memuat lampiran file lokal — catat format file Anda yang berhasil ditautkan).
   - Pilih **Impor Zotero/Mendeley (1 klik)** di menu `+ Tambah` dan pilih file tersebut (serta folder lampiran asal bila diminta atau pengaitan otomatis dari jalur yang tertulis di `file`/`L1`).
   - ☐ **14.7 Lulus** — Referensi dari ekspor terimpor dengan lengkap dan PDF lokal yang dirujuk jalur `file`/`L1` disalin ke `./data/pdfs/` dengan nama bersih lalu ditautkan sebagai attachment relatif ke item yang baru diimpor. File asli di folder ekspor sumber **tidak dimodifikasi atau dihapus**.

---

## 15. PDF Reader Bawaan & Catatan Ter-link Halaman

1. Pada baris referensi yang punya lampiran PDF (minimal 5–10 halaman), klik dua kali baris itu atau tombol **Baca PDF** / **Buka di Pembaca Internal**.
   - ☐ **15.1 Lulus** — Tab pembaca PDF terbuka **di dalam aplikasi SitasiRS** (tab baru di samping tab *Library*), menampilkan halaman 1 hasil render `pdfium-render` yang tajam (bukan hanya membuka Adobe/Edge — catat bahwa tombol *Buka PDF* eksternal juga tetap tersedia).
2. Uji **Zoom in / Zoom out**, isi nomor halaman ke halaman **7** lalu tekan Enter atau tombol *Go* / tombol panah *Halaman Berikutnya*.
   - ☐ **15.2 Lulus** — Gambar diperbesar/diperkecil tajam pada level zoom baru dan tampilan benar-benar berpindah ke **halaman 7 dari total N halaman**.
3. Ketik sebuah kata yang memang ada di halaman 7 PDF tersebut (misal kata kunci umum dari abstrak/jurnal itu) ke kotak **Cari di PDF** pada toolbar PDF Reader lalu tekan Enter.
   - ☐ **15.3 Lulus** — Daftar/bilangan hasil pencarian muncul menyebut nomor halaman yang memuat kata itu; klik salah satu hasil halaman 7 → tampilan melompat ke halaman 7.
4. Di panel catatan samping PDF Reader, isi **Nomor halaman** `7`, isi kutipan singkat (`"Kalimat contoh yang disalin dari halaman tujuh"`), tulis catatan Markdown sederhana (`Poin penting untuk Bab 2 literatur`), lalu tekan **Simpan Catatan**.
   - Tutup tab PDF Reader, lalu buka kembali item tersebut → pilih catatan tadi.
   - ☐ **15.4 Lulus** — Catatan tersimpan di basis data SQLite (tetap ada setelah dibuka ulang), terhubung ke **halaman 7** (`p. 7`), dan memiliki teks kutipan serta isi catatan Anda.
5. Klik tombol **Salin Kutipan + Sitasi** pada catatan halaman 7 tersebut, lalu buka Microsoft Word dan tekan **`Ctrl + V`**.
   - ☐ **15.5 Lulus** — Teks yang tertempel di Word berisi kutipan Anda beserta sitasi referensi tersebut yang menyertakan lokator halaman (`... hlm. 7` atau `, p. 7` / `[n]` sesuai gaya sitasi aktif yang dipilih untuk tombol salin tersebut — UAT mencatat format aktual yang muncul dan memastikan nomor halaman 7 muncul).

---

## 16. Desain UI Anti-"AI Slop", Tema, Bahasa UI Tunggal & Performa 10.000+ Baris

1. Buka **Pengaturan → Tampilan / Tema** → ganti berurutan ke:
   - **Light (Default)**
   - **Dark (Arang Netral)**
   - **Warm Paper (Sepia)**
2. Pada masing-masing tema periksa dengan mata (bisa bantu gunakan alat eyedropper layar seperti PowerToys Color Picker `Win+Shift+C`):
   - Light: latar utama mendekati `#FFFFFF`, sidebar/toolbar `#F6F7F9`, border pemisah tipis `#E3E6EC`, teks utama gelap `#17191C`, aksen tenang biru tua `#1F5D99`.
   - Dark: latar utama abu-arang netral `#15171A` (bukan hitam biru neon!), aksen `#5B9BD5`, teks terang terangkannya jelas `#E8EBF0`.
   - Sepia: latar kertas hangat `#F7F3E8`, sidebar `#EFE9DA`, teks cokelat tua `#2C261F`.
   - ☐ **16.1 Lulus (Tema & Token Visual)** — Ketiga tema cocok dengan palet tenang di atas dan teks mudah dibaca (kontras jelas minimal WCAG AA 4.5:1).
3. Periksa secara keseluruhan seluruh layar aplikasi (Command Bar, Sidebar, Tabel, Panel Kanan, Modal, PDF Reader, Quick Picker, Mini Toolbar):
   - ☐ **16.2 Lulus (Anti-Slop)** — **Tidak ada** gradien ungu/biru/neon/pelangi, **tidak ada** efek glow bercahaya, **tidak ada** *glassmorphism*, **tidak ada** kartu raksasa membulat penuh dengan padding lebar yang menyia-nyiakan baris jurnal, **tidak ada** ikon navigasi/tombol berupa **emoji** (`📁`, `🔥`, `🚀`, `✨`, `🔍`) — semua tombol menggunakan teks ringkas atau **ikon vektor monokrom** garis konsisten! Tidak ada kalimat promosi marketing basi seperti *"Revolusikan riset masa depan Anda!"* di dalam aplikasi. Baris tabel berukuran padat nyaman sekitar **26–28 px** (coba beralih opsi kepadatan *Compact* / *Comfortable* bila tersedia).
4. Ubah bahasa UI di Pengaturan dari **Indonesia** ke **English** → Simpan.
   - ☐ **16.3 Lulus (Single-Language UI)** — Label tombol, menu, tab, dan teks bantuan berubah ke Bahasa Inggris (bukan campuran dua bahasa sekaligus dalam satu label/tombol). Ubah lagi ke **Indonesia** → label kembali ke Bahasa Indonesia secara konsisten.
5. Uji performa tabel 10.000+ referensi:
   - Gunakan cara yang disediakan di Pengaturan (*Opsi Pengujian / Pengembang → Generate 10.000 referensi uji ke `--data-dir` uji* — **jalankan aplikasi uji khusus dengan `--data-dir` terpisah di folder uji, bukan pada perpustakaan riset asli Anda!**) atau impor file CSL-JSON hasil generator 10.000 entri yang Anda buat sendiri.
   - Setelah 10.000+ referensi termuat, gulir tabel dengan mouse scroll dan drag scrollbar dengan cepat dari atas ke bawah; lakukan pencarian kata umum di Quick Search (`Ctrl+K` memfokuskan kotak pencarian).
   - Saat tidak menyentuh mouse/keyboard dan jendela aplikasi hanya diam terbuka (bukan animasi berjalan), buka Task Manager dan perhatikan kolom **CPU** untuk proses `SitasiRS.exe` selama 10 detik.
   - ☐ **16.4 Lulus (Tabel Virtualisasi & Event-Driven Repaint)** — Tabel tetap responsif/mulus menampilkan ribuan baris tanpa menunggu penggambaran 10.000 baris sekaligus (scrolling lancar). Saat diam tanpa input/pekerjaan latar, pemakaian CPU proses **`SitasiRS.exe` rata-rata ~0%** (tidak terus-menerus naik 5–30% karena loop repaint nonstop).
6. Minimalkan jendela utama `SitasiRS` ke taskbar / sistem tray selama 15 detik:
   - ☐ **16.5 Lulus (Minimize ke Tray & Hemat CPU)** — Ikon SitasiRS berada di **system tray** (ikon tray Windows dengan tooltip tegas `SitasiRS`), CPU tetap ~0%, klik kanan ikon tray menampilkan menu aksi nyata (*Buka SitasiRS / Library*, *Quick Citation Picker*, *Keluar / Quit*) yang berfungsi. Klik *Keluar* dari menu tray mematikan proses secara bersih dan melakukan checkpoint database.

---

## Z. Ringkasan Akhir UAT (Disalin ke Laporan atau Isu Hasil UAT)

- Jumlah butir bernomor Lulus: ______ dari total butir yang dijalankan (______).
- Nomor butir yang **Gagal / Partial**: ______________________________________
- Deskripsi detail setiap kegagalan (langkah yang dilakukan, hasil yang diharapkan vs aktual, pesan kesalahan, dan cuplikan `data/logs/log-YYYY-MM-DD.txt` — **hapus API key dan email pribadi sebelum membagikan log!**):
  ______________________________________________________________________
- Apakah menyarankan status fitur integrasi Word dinaikkan dari `needs-manual-uat` menjadi `implemented` pada versi Word yang diuji di atas? ☐ Ya (sebut versi Word-nya)  ☐ Tidak

Terima kasih telah menjalankan UAT ini dengan jujur — laporan Anda adalah satu-satunya cara sah mengubah label `needs-manual-uat` untuk pengalaman Microsoft Word asli (`docs/MASTER_PROMPT.md` §2.3 dan §10).
