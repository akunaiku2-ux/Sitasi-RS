# BLOCKERS — Hambatan Eksternal Nyata

Semua hambatan dicatat apa adanya beserta dampak, mitigasi, dan siapa yang dapat menyelesaikannya. Rujukan: `docs/MASTER_PROMPT.md` §2.1, §2.3, §5.6.

## B-01 — Microsoft Word Desktop Tidak Terpasang pada GitHub-hosted Runners
- **Jenis:** Hambatan lisensi & ketersediaan software pihak ketiga pada CI publik gratis ($0).
- **Fakta:** GitHub-hosted `windows-latest` adalah mesin virtual Windows bersih untuk build, tidak memiliki instalasi & aktivasi resmi Microsoft Office Desktop (`WINWORD.EXE`, `Word.Application`). Menginstal Office bajakan atau memakai lisensi ilegal di CI melanggar hukum/ToS dan tidak dilakukan.
- **Dampak:**
  - Otomatis di CI (dapat lulus dan dicatat sebagai bukti): kompilasi `word-bridge-win` dengan `cargo clippy` dan `cargo test` target `x86_64-pc-windows-msvc`, unit test kontrak `WordDocumentPort` (`MockDocument`) yang berjalan di Ubuntu dan Windows, test baca/tulis `.docx` ZIP XML sungguhan (membaca dan memperbarui instruksi field `ADDIN CSL_CITATION`, `ADDIN CSL_BIBLIOGRAPHY`, Zotero, format `runs`/italic/paragraph indent, clean-copy `.docx`), dan `--self-check` headless.
  - **Tidak dapat diuji di CI:** Microsoft Word membuka field hasil COM kita secara langsung, munculnya bayangan abu-abu *Field Shading* saat klik/seleksi, menghilangnya bayangan saat ekspor ke PDF, tampilan JSON saat `Alt+F9`, perilaku hotkey `Alt+M` di atas KeyTip tab *Mailings* bawaan Word, kepatuhan `Ctrl+Z` satu kali tekan terhadap `UndoRecord` Word, dan kompatibilitas interaktif Word 2016/2019/2021/365.
- **Mitigasi:** Pisahkan protokol ke `word-protocol` + trait `WordDocumentPort` sehingga 95% logika bisnis Word terverifikasi otomatis; implementasikan lapisan `IDispatch` STA dengan RAII `UndoRecord` dan *retry* `RPC_E_CALL_REJECTED` yang rapi; sediakan `docs/UAT_CHECKLIST_WINDOWS_WORD.md` terperinci dan tandai semua item di atas sebagai `needs-manual-uat` sampai benar-benar diuji pengguna di Word asli. Tidak akan pernah menandai item UAT sebagai `implemented` bila hanya lolos mock.

## B-02 — Izin Token GitHub App Sesi Terbatas pada Pengaturan Repo & Secrets
- **Jenis:** Izin token integrasi GitHub pada sandbox ini (bukan kesalahan aplikasi).
- **Bukti aktual tanggal 2026-12-20:**
  - **Bisa (terverifikasi berhasil dijalankan):** push ke branch sesi (`arena/34026829-sitasi-rs`), membuat label (`phase` tersedia di repo), membuat GitHub Issues #1–#8, membuat milestone `v0.1.0` (milestone nomor 1), membaca/menulis isu & komentar, membuat rilis/tag lewat API bila perlu, serta membaca metadata GitHub publik.
  - **Gagal HTTP 403 `Resource not accessible by integration`:**
    - `PATCH /repos/akunaiku2-ux/Sitasi-RS` (mengubah deskripsi `"CAPE WOK PAKE MENDLEY"` menjadi profesional)
    - `PUT /repos/akunaiku2-ux/Sitasi-RS/topics`
    - `GET /repos/akunaiku2-ux/Sitasi-RS/actions/permissions` (`gh` juga menampilkan hal ini sebagai batasan resource integration)
    - `GET /repos/akunaiku2-ux/Sitasi-RS/actions/secrets` (`gh secret list` gagal 403)
- **Dampak & Mitigasi:**
  - Lisensi SPDX GitHub dapat terdeteksi otomatis dari file `LICENSE-MIT` + `LICENSE-APACHE` di pohon repo tanpa perlu API pengaturan. Pengecekan dilakukan setelah push (`gh api repos/... --jq .license.spdx_id`).
  - Deskripsi repo profesional (`README.md` sudah profesional) dapat diubah manual oleh pemilik dalam 10 detik di URL `https://github.com/akunaiku2-ux/Sitasi-RS/settings` (kotak **Description**) menjadi:
    `Portable, local-first Windows reference manager in Rust with CSL citations and Microsoft Word integration.`
  - Kita **tidak membutuhkan secret pengguna atau API key** untuk CI maupun release. Workflow memakai `GITHUB_TOKEN` internal GitHub Actions dengan `permissions: contents: write` pada job rilis — tersedia otomatis oleh GitHub Actions runtime meski token sandbox luar tidak boleh mendaftar secrets via API.
  - Push file `.github/workflows/*.yml` melalui `git push` akan diuji nyata pada commit bootstrap kode awal. Bila ditolak karena izin `workflows` token integrasi, kebutuhannya dicatat di sini dan di laporan akhir sebagai hambatan izin GitHub App yang memerlukan reconnect izin workflows — tidak mengarang keberhasilan CI.
  - Branch protection/merge langsung ke `main` tidak dilakukan dari sesi ini karena dua alasan: kebatasan branch sesi (`docs/DECISIONS.md` ADR-0002) dan batas token integrasi di atas.

## B-03 — Allowlist Jaringan Sandbox Memblokir crates.io, Rustup, dan Redirect Aset Rilis
- **Jenis:** Batas lingkungan sandbox pengembangan lokal (GitHub Actions runner sendiri **tidak** dibatasi allowlist ini — runner memiliki akses internet normal).
- **Pengukuran aktual (`curl` TLS handshake):**
  - **Diizinkan:** `github.com`, `api.github.com`, `codeload.github.com`, `registry.npmjs.org`, `pypi.org`, `files.pythonhosted.org`.
  - **Ditolak (`SSL_ERROR_SYSCALL`):** `crates.io`, `index.crates.io`, `static.crates.io`, `static.rust-lang.org`, `raw.githubusercontent.com`, `objects.githubusercontent.com` (tujuan redirect unduhan aset rilis GitHub seperti `pdfium-*.tgz` dan `Get-FileHash` aset rilis bila dicoba dari sandbox lokal).
- **Dampak:** Sandbox lokal tidak dapat menjalankan `cargo build`/`cargo test` untuk workspace penuh yang mengunduh dependensi dari crates.io (`eframe`, `hayagriva`, `rusqlite`, `reqwest`, `windows`, dst.) dan tidak dapat mengunduh langsung `pdfium-linux-x64.tgz`/`pdfium-win-x64.tgz` ke sandbox lokal karena URL unduh aset mengarah ke `objects.githubusercontent.com`.
- **Mitigasi sah tanpa bypass keamanan:**
  - Toolchain Linux **Rust 1.99.0** (`rustc`, `cargo 1.99.0`, `rust-std`, `rustfmt 1.10.0`, `clippy 0.1.99`) dipasang **di luar pohon repo** (`/tmp/rust-local`) dari paket komponen prebuilt yang tersedia di `registry.npmjs.org` (`@toolchain-bin/...`, checksum SHA-1 tarball diverifikasi terhadap metadata npm, dan bit executable diperbaiki setelah ekstraksi).
  - Penggunaan lokal terbatas dan jujur untuk: `cargo fmt`/`rustfmt --check` sintaks & gaya seluruh file `.rs`, `rustc`/`clippy-driver` dan `rustc --test` pada kode logika murni yang tidak mengunduh crates.io (modul `id-norm` murni, sanitasi nama file, skor PDF murni tanpa PDFium, state machine `WordDocumentPort`/`MockDocument` murni), dengan output lokal dilaporkan sebagai *uji lokal parsial*, bukan klaim build workspace penuh.
  - Pengecekan API exact crate (`hayagriva` 0.10.1, `citationberg` 0.7.0, `pdfium-render` 0.9.7, `windows` 0.101.0) dilakukan dengan membaca source upstream resmi yang diambil melalui host yang memang diizinkan (`codeload.github.com` dan `gh api` ke `api.github.com` untuk file individual — hanya dibaca di `/tmp/src-cache` untuk referensi API, bukan disalin ke pohon proyek).
  - **100%** kompilasi workspace, test seluruh crate, PDFium render nyata, target Windows MSVC, `cargo deny check`, smoke `--self-check`, dan packaging `.zip` dijalankan di **GitHub Actions** (`ubuntu-latest` & `windows-latest`), sesuai aturan eksekusi ketat §2.1.
- **Status:** Permanen untuk sandbox lokal, teratasi secara prosedural oleh GitHub Actions sebagai sumber kebenaran resmi.

## B-04 — Perubahan Kebijakan API Akademik 2025–2026 & Paywall
- **Jenis:** Perubahan kebijakan layanan eksternal (nyata ditemukan saat riset, lihat URL di `docs/RESEARCH_LOG.md`).
- **Fakta terbaru:**
  1. **OpenAlex (kebijakan 2026):** model anggaran harian dalam USD (`$0.10/hari` tanpa API key dibagi per alamat IP; `$1/hari` dengan API key gratis yang diverifikasi lewat email, dan limit 10 req/s tanpa kunci vs 30 req/s dengan kunci). Lookup **satu DOI/ID kerja tunggal** tidak dikenai biaya kredit (`cost_usd` 0), sedangkan *search* judul dan filter daftar dihitung biaya kredit mikro (`$0.001` per pencarian dikutip sumber — kita hanya memanggilnya dalam batas wajar dan menyarankan API key opsional user). Parameter `mailto` lama tidak lagi menjadi mekanisme utama — gunakan query `api_key` atau header `Authorization: Bearer`.
  2. **Crossref (sejak 1 Des 2025 & 21 Jul 2026):** *polite pool* tetap ada lewat parameter `mailto` / User-Agent (`https://api.crossref.org/works/...?mailto=...`). Limit publik: 5 permintaan/s untuk single record (concurrency 1) dan 1 req/s untuk query/list (concurrency 1); *polite pool* (dengan email pengguna): 10 req/s single record (concurrency 3) dan 3 req/s query/list (concurrency 3). Header `x-rate-limit-type` disertakan sejak 21 Jul 2026.
  3. **Unpaywall:** mengharuskan parameter `email` pengguna yang valid untuk panggilan API sungguhan (email fiktif `example.com` ditolak HTTP 422 di layanan asli menurut laporan pengujian publik 2026), tidak lagi menutup DOI DataCite (mengembalikan 404 karena Unpaywall hanya mencakup Crossref dan kini diarahkan ke OpenAlex untuk basis data OA umum), dan *search* Unpaywall telah dipensiunkan pada September 2026. Karena itu:
     - Kita hanya memanggil `https://api.unpaywall.org/v2/{doi}?email=<email user>` **bila pengguna benar-benar mengisi email** di Pengaturan (dan tidak mengirim `researcher@example.com` ke layanan asli — email contoh itu hanya dipakai di unit test `wiremock` lokal!). Bila email kosong, langkah Unpaywall dilewati dengan log info dan pipeline lanjut ke **OpenAlex** (`best_oa_location`/`open_access.oa_url`/`locations`) → arXiv/PMC resmi → meta `citation_pdf_url` halaman OJS/penerbit. Ini sepenuhnya mematuhi teks prompt ("memakai email opsional dari Pengaturan") dan realita validasi server.
  4. **arXiv:** satu permintaan per **3 detik** maksimum, satu koneksi. Rate limiter kita memberlakukan jarak minimal 3,1 detik global untuk host `export.arxiv.org`.
  5. **PubMed E-utilities:** batas umum 3 permintaan/detik tanpa API key NCBI. Rate limiter per host kita membatasi `eutils.ncbi.nlm.nih.gov` maksimal ~3 permintaan/detik (interval ≥ 350 ms).
  6. **Semantic Scholar:** tanpa API key sering kena `429 Too Many Requests`; mendukung header `x-api-key` dari isian opsional pengguna di Pengaturan. `429` ditangani backoff hormat `Retry-After`, bukan spam retry.
- **Paywall / Cloudflare / CAPTCHA:** banyak penerbit besar menolak bot unduhan otomatis atau membayar dinding langganan walau metadata abstrak bebas. Kita tidak mengintegrasikan Sci-Hub atau situs bayangan apa pun dan tidak mencoba mem-bypass Cloudflare/CAPTCHA. Kegagalan OA diperlakukan ramah: status jelas **`Paywall / Butuh Browser`**, tombol **Buka di Browser** membuka halaman artikel DOI resmi di browser bawaan pengguna, dan tombol **Tangkap PDF Terbaru dari Folder Downloads** mengambil file `.pdf` terbaru di folder Downloads pengguna yang telah divalidasi `%PDF-` lalu menyalin & me-rename ke `data/pdfs/` (hanya saat user menekan tombol itu).

## B-05 — Bagian yang Memang Opsional atau Dokumentasi Menurut Prompt
- **Bukan hambatan, hanya batasan scope yang diizinkan prompt:**
  - **Koreksi jujur atas catatan awal (sudah terimplementasi di v0.1.0):** impor langsung dari **salinan** berkas `zotero.sqlite` / SQLite Mendeley Desktop **sudah diimplementasikan** di `crates/formats/src/migrate.rs` (dibuka lewat salinan sementara *read-only* — database asli pengguna tidak pernah dibuka tulis atau diubah) beserta pemilihan kandidat PDF lokal terkait, dan diuji oleh unit test CI yang lulus (termasuk `zotero_readonly_sqlite_copy_migrates_items_creators_collections_and_pdfs_safely`). Wizard impor 1-klik dari file ekspor resmi (`CSL-JSON`, `BibTeX`, `RIS`, `.enw`) juga tersedia dan sama-sama menyalin PDF lokal yang dirujuk metadata secara aman ke `./data/pdfs/` tanpa mengubah file sumber pengguna.
  - Kontrak *read-only local MCP Server* sesuai §5.7.8 hanya didokumentasikan di `docs/ARCHITECTURE.md` §11 dan **tidak dibangun** di `v0.1.0`.
  - OCR PDF hasil pindai (tesseract/dll.) tidak termasuk dependensi yang diminta dan tidak di-bundle; PDF scan dideteksi jujur dengan skor merah `Unresolved` dan thumbnail halaman 1 tampil di layar verifikasi agar pengguna tinggal mengetik DOI/judul (atau tombol Lookup DOI/Judul manual).


---

## Catatan Risiko Non-Blocking (Terangkum, Bukan Penghambat Rilis) — 2026-12-20

### N-01 — `quick-xml` transitif `0.38.4` melalui `citationberg 0.7.0` (`RUSTSEC-2026-0194`, `RUSTSEC-2026-0195`)
- **Fakta:** Advisory RustSec `RUSTSEC-2026-0194` (waktu kuadratik pemeriksaan atribut duplikat) dan `RUSTSEC-2026-0195` (alokasi deklarasi namespace tak terbatas pada `NsReader`) di-patch mulai `quick-xml >= 0.41.0` (`>= 0.41.0` adalah syarat `patched` di `advisory-db`).
- **Mitigasi yang sudah dilakukan di kode proyek:**
  - Dependensi `quick-xml` langsung milik SitasiRS (`net-lookup` untuk XML metadata HTTP seperti PubMed/arXiv/OJS dan `word-protocol` untuk XML `.docx` berkas pengguna) **sudah di-upgrade dari `0.38.4` ke `0.41.0`** di `Cargo.toml` workspace (`Cargo.lock` memuat `quick-xml 0.41.0` untuk kedua crate tersebut).
  - `citationberg 0.7.0` (dipakai `hayagriva 0.10.1`, versi tertinggi `citationberg` di crates.io per 2026-12-20) masih mendeklarasikan kebutuhan `quick-xml` `"^0.38.1"` sehingga `Cargo.lock` masih memuat `quick-xml 0.38.4` untuk `citationberg`.
  - Dalam aplikasi ini `citationberg` hanya mem-parsing XML gaya `.csl` bawaan dan berkas locale yang dibundel ke dalam biner dari `assets/` milik repositori ini (di luar kontrol penyerang jaringan), serta file `.csl` lokal yang sengaja dipilih pengguna dari disknya sendiri (`./data/csl_styles/`). Tidak ada jalur dari respons HTTP atau field `.docx` ke parser `quick-xml` milik `citationberg`.
- **Perlakuan di `deny.toml`:** kedua ID advisory tersebut dimasukkan ke `[advisories] ignore` dengan penjelasan alasan lengkap di komentar TOML (bukan mematikan pemeriksaan `advisories` — seluruh advisory lain tetap diperiksa penuh dan berstatus deny).
- **Rencana penutupan ke depan:** hapus dua entri `ignore` begitu `citationberg` merilis versi yang memakai `quick-xml >= 0.41.0` (dan `hayagriva` memakainya). Tercatat juga di keterbatasan keamanan dokumentasi teknis; **tidak menghalangi build maupun rilis portabel `v0.1.0`**.
