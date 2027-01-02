# AGENTS.md — Petunjuk Operasional SitasiRS

**Otoritas tertinggi:** [`docs/MASTER_PROMPT.md`](docs/MASTER_PROMPT.md) (Single Source of Truth). Setiap keputusan arsitektur, ADR, isu, PR, perubahan UI, dan rilis wajib merujuk serta patuh pada dokumen itu. Jangan mengubah `docs/MASTER_PROMPT.md` kecuali pemilik proyek secara eksplisit memintanya.

## Hukum Teknis
1. **Kode aplikasi 100% Rust** di `crates/` dan `tools/` — tanpa JS/TS, HTML/CSS UI, Electron/WebView permanen, Python, C#, Java/Kotlin, atau makro VBA `.dotm`.
   - Pengecualian FFI eksternal yang diizinkan §1: `rusqlite` (`bundled`, SQLite C amalgamation — FTS5 sudah dikompilasi oleh `libsqlite3-sys` pada mode `bundled`) dan PDFium melalui `pdfium-render` (pada Windows build pasca-`v0.2.0` PDFium tertaut statis ke dalam `SitasiRS.exe` tanpa `pdfium.dll`; non-Windows CI memuat `libpdfium.so` dinamis; rilis historis `v0.1.0`/`v0.2.0` memakai `pdfium.dll`).
2. **Portabel dulu:** `PORTABLE_MODE.txt` ada di sebelah `.exe` → root data `<dir_exe>/data/`; `--data-dir <PATH>` menang atas semua; tanpa marker → `%LOCALAPPDATA%\SitasiRS\`.
   - Path PDF di SQLite selalu **relatif terhadap root data** (contoh `pdfs/2024_Masroni_....pdf`).
   - Saat keluar: `PRAGMA wal_checkpoint(TRUNCATE);`.
   - Tidak menulis Windows Registry secara otomatis. Tidak panik pada direktori read-only — tampilkan dialog ramah pemilihan folder tulis lain (`%LOCALAPPDATA%` atau pemilih folder `rfd`).
3. **Word:** Word Field asli `wdFieldAddin = 81` (`ADDIN CSL_CITATION`, `ADDIN CSL_BIBLIOGRAPHY`), `itemData` *traveling library*, baca kompatibilitas Mendeley Desktop (`ADDIN CSL_CITATION` / `ADDIN Mendeley Bibliography CSL_BIBLIOGRAPHY`) dan pengenalan Zotero (`ADDIN ZOTERO_ITEM CSL_CITATION`), tanpa `.dotm`.
   - Semua panggilan COM di satu thread STA (`CoInitializeEx(COINIT_APARTMENTTHREADED)`).
   - Setiap modifikasi dokumen dibungkus `Application.UndoRecord` (`StartCustomRecord` / `EndCustomRecord` lewat RAII `Drop`).
   - Pintasan global (`Alt+M` default, dapat diganti `Alt+Shift+M`, `Ctrl+Shift+M`, `F9`) hanya memicu picker bila `GetForegroundWindow()` berasal dari proses `WINWORD.EXE`; selain itu diteruskan utuh ke aplikasi lain.
4. **Kualitas & keamanan:**
   - Tidak ada `.unwrap()`/`.expect()` di jalur input eksternal (file, PDF, XML, BibTeX, RIS, JSON, HTTP, SQL, COM). `thiserror` di library, `anyhow` di binary.
   - `unsafe` hanya di batas FFI Win32/COM (atau penanganan pointer `pdfium` bila benar-benar diperlukan), selalu disertai komentar `// SAFETY:` yang menjelaskan invarian keamanan (umur pointer, alignment, inisialisasi `VARIANT`/`BSTR`, reference count).
   - Atomic writes: tulis `.tmp` di direktori yang sama → `flush`/`sync_all` → `rename`. Tolak path traversal `..`, path absolut, atau UNC pada kolom relatif.
   - HTTP respons dibatasi ukurannya; unduh PDF wajib header 5 byte `%PDF-` (tolak HTML login/CAPTCHA HTTP 200). Hanya sumber Open Access legal; dilarang situs *shadow library* / scraping Google Scholar.
   - Seluruh kerja berat (SQLite, HTTP, PDFium, COM Word) di worker thread/runtime Tokio; UI `egui` menerima pesan lewat channel lalu memanggil `ctx.request_repaint()` hanya saat ada pesan atau input.

## Aturan UI Anti-"AI Slop" (Bagian 6 MASTER_PROMPT)
- Tanpa gradien ungu/biru/neon, glow, glassmorphism, kartu raksasa ber-padding boros, emoji sebagai ikon navigasi/tombol (`📁`, `🔥`, `🚀`, `✨`, `🔍`), animasi *bouncing/sliding* berlebihan, atau copywriting marketing basi.
- Gunakan **ikon vektor monokrom** konsisten yang digambar melalui path/bentuk `egui::Painter` (sudut 4–6 px, grid kelipatan 4 px, tinggi baris tabel 26–28 px).
- Palet wajib mengikuti token Bagian 6.2 untuk Light (`#FFFFFF` bg, aksen `#1F5D99`, border `#E3E6EC`, teks `#17191C`), Dark (`#15171A` bg, aksen `#5B9BD5`, border `#2B3038`, teks `#E8EBF0`), dan Warm Paper (`#F7F3E8` bg, aksen `#2A5B84`, border `#DCD3BF`, teks `#2C261F`). Kontras teks ≥ WCAG AA 4.5:1.
- `egui_extras::TableBuilder` tervirtualisasi untuk 10.000+ referensi; satu tabel bahasa aktif saja (`id` atau `en`) dimuat ke memori; event-driven repaint (tanpa loop repaint terus-menerus, berhenti menggambar saat minimized/tertutup).
- Indikator verifikasi selalu menyertakan teks status (*Verified / Needs Review / Unresolved*) selain warna; indikator warna 🟢/🟡/🔴 adalah penanda status domain yang diminta spesifikasi, bukan emoji navigasi. Peringatan retraksi memakai lencana teks merah jelas, juga di Quick Picker.
- Empty state bersih dengan 3 aksi nyata: **Tambah via DOI**, **Impor PDF**, **Impor BibTeX/RIS**.

## Repositori Publik $0 & Sistem Memori Hidup
- Setiap job di `.github/workflows/*.yml` hanya boleh memakai `runs-on: ubuntu-latest` atau `runs-on: windows-latest`. `ci.yml` wajib punya `concurrency` dengan `cancel-in-progress: true`; `release-windows.yml` **tidak** memakai `cancel-in-progress`.
- Gunakan `Swatinem/rust-cache@v2` dan pin rilis PDFium statis + SHA-256 resmi (`kernoeb/pdfium-static` `chromium/8196`, tanpa `pdfium.dll` pada paket Windows portabel).
- Jangan pernah commit email pribadi (contoh hanya `researcher@example.com` RFC 2606), API key, token, atau path lokal sensitif di kode, komentar, fixture, docs, maupun pesan commit. `data/` dan `config.toml` di-ignore.
- Jangan commit `.exe`, `.dll`, `.zip`, `.msi` hasil build ke pohon Git (sudah di `.gitignore`). Distribusi hanya lewat GitHub Actions Artifacts (retensi pendek 7–14 hari) dan GitHub Releases, disertai `SHA256SUMS.txt`.
- Transparan soal SmartScreen: rilis gratis tidak *code-signed*; jelaskan **More info → Run anyway** hanya setelah hash SHA-256 diverifikasi.
- Anti-stub dan anti-klaim palsu: jangan tandai `implemented` bila masih stub, tombol kosong, atau hanya mock. Mock hanya ada untuk menguji `WordDocumentPort` dan `net-lookup` via `wiremock`. Klaim lulus wajib menyebut commit SHA dan URL run GitHub Actions nyata.
- Wajib memperbarui `docs/STATE.md` dan `docs/PROGRESS.md` di setiap komit penutupan fase/PR.

## Konvensi Commit, Issue, dan PR
- Pesan commit ringkas `<type>(<scope>): <ringkasan>` (`feat`, `fix`, `test`, `ci`, `docs`, `refactor`, `chore`), Bahasa Indonesia atau Inggris profesional, tanpa email pribadi.
- Pelacakan fase: GitHub Issues **#1–#8** (label `phase`, milestone **`v0.1.0`**):
  - #1 Phase 0 (Audit, riset, bootstrap memori)
  - #2 Phase 1 (Core, portable resolver, SQLite storage, id-norm)
  - #3 Phase 2 (`formats`, `net-lookup`)
  - #4 Phase 3 (`pdf-pipeline`, OA download, rename)
  - #5 Phase 4 (`csl-engine`, `word-protocol`, `auditor`)
  - #6 Phase 5 (`word-bridge-win`, COM `Alt+M`)
  - #7 Phase 6 (`desktop-ui`, PDF reader, tray, `--self-check`)
  - #8 Phase 7 (Hardening & rilis portabel `v0.1.0`)
- Catatan batas sesi ini: seluruh commit & push pada sesi ini dilakukan pada branch `arena/34026829-sitasi-rs` (tidak membuat/push branch lain atau merge langsung ke `main` dari sesi ini). Pull Request dibuka dari branch sesi menuju `main` dengan ringkasan perubahan, daftar tes otomatis, hasil CI jujur, dan daftar UAT manual Word (`needs-manual-uat`).

## Sinkronisasi README dan aset visual (wajib)

- Sebelum menutup tugas/PR apa pun, evaluasi `.agents/skills/repo-readme/SKILL.md`. Bila perubahan memenuhi kriteria MUST UPDATE di sana, perbarui `README.md` (dan `.github/assets/*.svg` bila arsitektur berubah) dalam commit/PR yang sama; bila trivial, lewati README dan jangan buat churn.
- Ringkasan PR wajib memuat satu baris: `README: Updated (<bagian>)` atau `README: N/A (<alasan>)`.
- `.github/workflows/readme-guard.yml` hanya pengingat advisory untuk poin ini; validasi kerasnya hanya berlaku untuk aset README/SVG yang genuinely rusak.
- README repo ini memakai sidik jari Ngajak Ngobrol Medan + motif folio/pita pembatas + sapaan `ko`, `kau`, `kelen`, dan `kita` yang blak-blakan, tengil, dan santai, tanpa kata ganti `aku`, tanpa sapaan `kamu`, dan tanpa titik dua di prosa (terkunci di `.agents/skills/repo-readme/SKILL.md` v2.6). README dibuka dengan ajakan seperti `Woi bujang, cak lah ko tengok ini.`, bukan dengan memperkenalkan aplikasi. Sel tabel juga ditulis lisan, bukan gaya dokumentasi. Prosa dilarang bernada promosi dan dilarang menjelaskan isi aplikasi seperti buku manual. Judul bagian ditulis lisan dan TOC wajib ikut disinkronkan kalau judul berubah. Rincian fakta tetap di tabel dan blok kode.

### Tiga lapisan yang menjaga identitas ini

1. **Sidik jari terkunci** di `.agents/skills/repo-readme/SKILL.md` berisi arketipe tata letak, motif SVG, palet Naskah, kontrak gerak, dan matriks MUST UPDATE / SKIP.
2. **Paragraf di berkas ini** memastikan setiap agen membaca aturannya sebelum menutup tugas, bahkan ketika skill tidak dipanggil secara eksplisit.
3. **`.github/workflows/readme-guard.yml`** memeriksa kerusakan teknis pada setiap PR yang menyentuh README atau aset. Kesalahan aset menghentikan pemeriksaan. Pelanggaran suara hanya memunculkan peringatan.

### Aturan suara yang berlaku di README dan `<text>` SVG

- Pola `\b(aku|akulah|akupun|diriku)\b` harus berjumlah nol. Orang pertama ditulis dengan awalan `ku-` (`kubilang`, `kulihat`) atau akhiran `-ku` (`catatanku`). Sapaan resmi `ko` dan `kau` untuk satu orang, `kelen` untuk sapaan jamak atau akrab, `kita` untuk mengajak. `kamu` sudah dipensiunkan dan harus berjumlah nol di README maupun di `<text>` SVG. Sapaan opsional, jangan dipaksa masuk ke tiap kalimat.
- Nada tengil itu soal situasi, bukan soal menyerang orang. Tidak ada umpatan, tidak ada hinaan fisik atau pribadi, dan tidak ada candaan SARA. Ungkapan stok Medan seperti `aman lah`, `tak usah ribet`, `selow`, `kek gitu`, atau `gas lah` dipakai hemat, lima sampai delapan penanda per berkas. Sapaan `ko` dan `kau` dipakai selang-seling, bukan salah satu terus-menerus.
- Lapis sastra dan pola baku dilarang di prosa README maupun di `<text>` SVG. Tidak ada majas, simile, personifikasi, rima, kalimat pembuka yang menghakimi perasaan, atau penutup yang menggantung manis. Kalimat dipecah pendek dengan pembuka lisan seperti `terus`, `habis itu`, `soalnya`, dan `makanya`. Sapaan `kau`, `kelen`, `awak`, dan `kita` tidak dipaksa masuk ke tiap kalimat, dan pilihan kata wajib bervariasi.
- Gaya buku manual dilarang. Prosa tidak boleh mendaftar fitur, mendefinisikan istilah, atau merangkum ulang kalimat sebelumnya. Kalau sebuah paragraf bisa dipindah ke tabel tanpa kehilangan arti, paragraf itu bukan prosa. 
- Titik dua tidak dipakai di judul, paragraf, butir daftar, alert, caption, maupun teks di dalam SVG. Blok kode, URL, YAML, izin berkas, dan atribut CSS/XML dikecualikan karena itu bagian mesin.
- Emoji dekoratif, klise marketing, kalke `yang mana` serta `di mana`, dan kontras formulaic `bukan X, melainkan Y` tidak dipakai.
- Klaim status tetap jujur. Yang hanya lolos mock ditulis `needs-manual-uat`, dan fitur yang belum dikirim ditulis `planned`.
- Setiap aset SVG beranimasi wajib memakai CSS `@keyframes` di dalam satu blok `<style>`, punya pasangan `-light.svg` dan `-dark.svg`, memuat `prefers-reduced-motion`, dan menyertakan `role="img"` beserta `<title>` dan `<desc>`.
- Gerak aset memakai kosakata kelas yang terkunci di `.agents/skills/repo-readme/SKILL.md`: `.draw`, `.bead`, `.bead-b`, `.bead-c`, `.breathe`, `.ribbon`, `.hush`, `.gleam`, `.twinkle`, `.rip`, `.pulse`, `.rim`, `.pkt`, `.ring`, `.trace`, `.glint`, `.rise`, `.walk`, `.dia`, `.dia-b`, `.spark`, `.spark-b`, `.track`, `.chip`, `.corner`, `.aura`, `.beam`, `.glow`, `.hush-b`. Kosakata ikon monoline terkunci di skill yang sama, yaitu `doc`, `clipboard`, `archive`, `search`, `book`, `lock`, `shield`, `glasses`, `alert`, `bolt`, `quill`, `ribbon`, `folder`, `db`, `eye`, `brackets`, `calendar`, dan `package`, semuanya digambar di dalam berkas tanpa `fill`. Setiap kelas transform wajib `transform-box: fill-box`, setiap kelas beranimasi wajib masuk blok `prefers-reduced-motion`, periode looping `2.8s` sampai `11s`, maksimal 34 elemen beranimasi per kartu, teks tidak pernah ikut berkedip, dan setiap kelas yang menganimasikan `opacity` atau `scale` wajib menulis nilai dasarnya di aturan kelas.
- Aset `.github/assets/*.svg` berbentuk poster berkanvas `520px` (hero `520 x 544`, arch `520 x 994`, flow `520 x 836`, divider `520 x 32`, vox `520 x 780`, vault `520 x 848`) dengan palet lima keluarga pastel (Light `#FBF7F2` / `#FFFFFF` / `#E4DCD2` / `#2F3634`, pine `#35695B`, rose `#A05060`, ochre `#875D21`, mist `#4A6B8E`, plum `#6E5591`, Dark `#1B2023` / `#232B2D` / `#364043` / `#E7EDEA`, pine `#9ACFB9`, rose `#D9A0A7`, ochre `#E0B77F`, mist `#A3BEDC`, plum `#C3B2E3`), maksimal delapan hex per berkas, jadi satu aset memakai empat dari lima keluarga. Bingkai luar hanya satu rambut `#E4DCD2` atau `#364043` ditambah satu tanda aksen pendek di tengah tepi atas, tanpa gradien keliling. Pendar latar paling banyak dua per aset dengan opasitas puncak `0,5`. Kanvas `520px` dipilih supaya tulisan terbaca di ponsel: pada kolom ~340px gambar menyusut ke 0,654x dan huruf `15px` masih tergambar sekitar `9,8px`. Tint panel lahir dari rect keluarga beropasitas `0.14`, satu kartu memakai satu keluarga sebagai warna judul, ikon, dan tint, dan teks berwarna keluarga hanya dipakai bila keluarganya lolos 4,5:1 di atas latarnya. Jangan kembali ke kanvas `640px` atau `960px` dan jangan sisipkan neon atau gradien pelangi. Setiap aset memakai kosakata geraknya sendiri, tanpa nama kelas atau nama keyframe yang dipakai dua aset, maksimal 18 elemen beranimasi dan 8 keyframe per berkas. Jarak gerak ditulis sebagai angka di dalam `@keyframes`, bukan lewat variabel CSS (`var(--run)`). Semua kelas yang memakai `transform` wajib punya `transform-box: fill-box` dan `transform-origin` eksplisit, dan ukuran huruf terkecil di dalam SVG `14px` pada kanvas `520px`. Setiap teks wajib diukur dengan tabel metrik font sebelum digambar, karena lebar teks yang dikira-kira adalah akar tumpang tindih. Konten duduk di dalam `x=28` sampai `x=492`, lebar kolom isi `464px`, padding kartu minimal `14px`, jarak antar kartu minimal `24px`, dan tidak ada lajur kosong lebih dari `28px` di dalam gambar. Nama keluarga warna dan nama crate tidak pernah dipakai sebagai label lambang, karena itu hiasan tanpa makna bagi pembaca.
- Kalau `.github/assets/*.svg` diubah, render pasangan Light dan Dark lalu periksa dengan mata sebelum menutup PR. Langkah dan lima hal yang diperiksa ada di `.agents/skills/repo-readme/SKILL.md`; alat render boleh dipasang di luar pohon repo.
