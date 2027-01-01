//! Tabel string tunggal untuk bahasa Indonesia (`id`) dan Inggris (`en`).
//! Kunci adalah frasa Bahasa Indonesia yang tampil apa adanya saat bahasa `Indonesia` aktif;
//! saat bahasa `English` dipilih, frasa diterjemahkan lewat tabel di bawah (fallback ke kunci bila belum terdaftar).
//! Hanya satu tabel aktif yang dibaca setiap render (`MASTER_PROMPT.md` §6.3).

use sitasirs_core_model::UiLanguage;

pub fn tr(lang: UiLanguage, key: &str) -> &str {
    match lang {
        UiLanguage::Indonesian => key,
        UiLanguage::English => match key {
            "Semua Referensi" => "All References",
            "Belum Difolderkan" => "Unfiled",
            "Baru Ditambahkan" => "Recently Added",
            "Sampah (Trash)" => "Trash",
            "Pustaka" => "Library",
            "Tanpa PDF" => "Without PDF",
            "Peringatan Retraksi/Koreksi" => "Retraction/Correction Alert",
            "Kemungkinan Duplikat" => "Possible Duplicates",
            "Terbitan 5 Tahun Terakhir" => "Published in Last 5 Years",
            "Ditambahkan 7 Hari Terakhir" => "Added in Last 7 Days",
            "melebihi batas, dilewati:" => "over limit, skipped:",
            "Memproses…" => "Working…",
            "Mencari metadata…" => "Looking up metadata…",
            "Batalkan antrean" => "Cancel queue",
            "Palet Perintah" => "Command Palette",
            "Cari perintah…" => "Search commands…",
            "Tidak ada perintah yang cocok." => "No matching command.",
            "Verifikasi Metadata" => "Verify Metadata",
            "Tema Terang" => "Light Theme",
            "Tema Gelap" => "Dark Theme",
            "Tema Sepia" => "Sepia Theme",
            "Pintasan Papan Ketik" => "Keyboard Shortcuts",
            "Kosongkan Sampah" => "Empty Trash",
            "Antrean impor PDF dibatalkan." => "PDF import queue cancelled.",
            "Sinkronisasi Word…" => "Word sync…",
            "Isi DOI/PMID/ISBN/URL atau judul dulu." => "Enter a DOI/PMID/ISBN/URL or title first.",
            "Nama koleksi wajib diisi." => "Collection name is required.",
            "Nama Smart Folder wajib diisi." => "Smart Folder name is required.",
            "Antrean impor dijeda: dialog verifikasi terbuka" => {
                "Import queue paused: verification dialog is open"
            }
            "Antrean impor dijeda: analisis PDF masih berjalan" => {
                "Import queue paused: PDF analysis still running"
            }
            "Draf belum disimpan. Klik Batalkan lagi untuk membuang." => {
                "Draft not saved. Click Cancel again to discard it."
            }
            "Buang draf" => "Discard draft",
            "Tab panel kanan:" => "Right panel tab:",
            "Gagal memuat koleksi:" => "Failed to load collections:",
            "Gagal memuat Smart Folder:" => "Failed to load Smart Folders:",
            "Gagal memuat tag:" => "Failed to load tags:",
            "Gagal membaca statistik pustaka:" => "Failed to read library statistics:",
            "Gagal memuat referensi:" => "Failed to load references:",
            "Perbesaran antarmuka:" => "Interface zoom:",
            "Perbesaran antarmuka dikembalikan ke 100%." => "Interface zoom reset to 100%.",
            "berkas PDF dibersihkan." => "PDF files cleaned up.",
            "Retraksi" => "Retracted",
            "Koleksi" => "Collections",
            "Smart Folder" => "Smart Folders",
            "Tag" => "Tags",
            "Cari judul, penulis, DOI, citekey, tag..." => {
                "Search title, author, DOI, citekey, tag..."
            }
            "Tambah DOI/PMID/ISBN/URL" => "Add DOI/PMID/ISBN/URL",
            "Tambah" => "Add",
            "Impor PDF" => "Import PDF",
            "Impor Berkas" => "Import File",
            "Impor .docx (Traveling Library)" => "Import .docx (Traveling Library)",
            "Audit .docx" => "Audit .docx",
            "Duplikat" => "Duplicates",
            "Sisipkan ke Word" => "Insert into Word",
            "Buka PDF" => "Open PDF",
            "Pratinjau" => "Preview",
            "Daftar Pustaka" => "Bibliography",
            "Catatan" => "Notes",
            "Detail & Edit" => "Details & Edit",
            "Sitasi & Daftar Pustaka" => "Citation & Bibliography",
            "Tidak ada referensi terpilih." => "No reference selected.",
            "Simpan Perubahan" => "Save Changes",
            "Simpan Referensi" => "Save Reference",
            "Batalkan" => "Cancel",
            "Pengaturan" => "Settings",
            "Pengaturan Aplikasi" => "Application Settings",
            "Bahasa Tampilan" => "Interface Language",
            "Tema Warna" => "Color Theme",
            "Email Polite Pool (opsional)" => "Polite Pool Email (optional)",
            "Gaya Sitasi (CSL)" => "Citation Style (CSL)",
            "Locale CSL" => "CSL Locale",
            "Hotkey Quick Picker di Word" => "Quick Picker Hotkey in Word",
            "Max Unduh PDF (MB)" => "Max PDF Download (MB)",
            "Simpan Pengaturan" => "Save Settings",
            "Pintasan & Integrasi Word" => "Shortcuts & Word Integration",
            "Status Word" => "Word Status",
            "Hotkey Terdaftar" => "Registered Hotkey",
            "Auto-sync BibTeX (.bib) ke exports/" => "Auto-sync BibTeX (.bib) to exports/",
            "Auto-sync Hayagriva (.yml) ke exports/" => "Auto-sync Hayagriva (.yml) to exports/",
            "Baris tabel ringkas (compact)" => "Compact table rows",
            "Verifikasi Metadata (Side-by-Side)" => "Verify Metadata (Side-by-Side)",
            "PDF Halaman 1" => "PDF Page 1",
            "Metadata Lokal" => "Local Metadata",
            "Metadata Online / Pilihan" => "Online / Candidate Metadata",
            "Ambil Metadata Online" => "Fetch Online Metadata",
            "Gunakan Metadata Kanan untuk Semua Field" => "Use Right Column for All Fields",
            "Gunakan Hasil & Lampirkan PDF" => "Use Result & Attach PDF",
            "Smart Duplicate Merger (Non-destruktif)" => "Smart Duplicate Merger (Non-destructive)",
            "Gabungkan ke Item Kiri" => "Merge into Left Item",
            "Undo (Batalkan Aksi)" => "Undo",
            "Redo (Ulangi Aksi)" => "Redo",
            "Ekspor Clean Copy (.docx)" => "Export Clean Copy (.docx)",
            "Hapus ke Trash" => "Move to Trash",
            "Pulihkan dari Trash" => "Restore from Trash",
            "Kosongkan Trash (Permanen)" => "Empty Trash (Permanent)",
            "Buat Koleksi Baru" => "New Collection",
            "Nama koleksi" => "Collection name",
            "Judul" => "Title",
            "Penulis (1 nama per baris; 'Keluarga, Depan' atau nama tunggal)" => {
                "Authors (one per line; 'Family, Given' or single name)"
            }
            "Tahun" => "Year",
            "Jurnal / Buku / Konferensi" => "Journal / Book / Conference",
            "Penerbit" => "Publisher",
            "Volume" => "Volume",
            "Nomor (Issue)" => "Issue",
            "Halaman" => "Pages",
            "DOI" => "DOI",
            "ISBN" => "ISBN",
            "URL" => "URL",
            "Citekey" => "Citekey",
            "Jenis Referensi" => "Item Type",
            "Abstrak" => "Abstract",
            "Halaman PDF" => "PDF Page",
            "Teks kutipan dari PDF (opsional)" => "Quote text from PDF (optional)",
            "Tulis catatan Markdown sederhana..." => "Write plain Markdown note...",
            "Simpan Catatan" => "Save Note",
            "Hapus" => "Delete",
            "Buka File PDF dari Disk..." => "Open PDF File from Disk...",
            "Halaman Sebelumnya" => "Previous Page",
            "Halaman Berikutnya" => "Next Page",
            "Zoom" => "Zoom",
            "Pembaca PDF SitasiRS" => "SitasiRS PDF Reader",
            "Cari di perpustakaan..." => "Search in library...",
            "Pilih referensi" => "Select references",
            "Dipilih untuk sitasi" => "Selected for citation",
            "Sisipkan Sitasi" => "Insert Citation",
            "Salin Sitasi (Teks)" => "Copy Citation (Text)",
            "Mode Sitasi" => "Citation Mode",
            "Normal (dengan penulis)" => "Normal (with authors)",
            "Narrative (Penulis (tahun))" => "Narrative (Author (year))",
            "Tanpa Penulis ((tahun))" => "Suppress Author ((year))",
            "Halaman (locator, mis. 23)" => "Page (locator, e.g. 23)",
            "Prefiks" => "Prefix",
            "Sufiks" => "Suffix",
            "Status" => "Status",
            "Laporan Audit Kesehatan .docx" => ".docx Health Audit Report",
            "Jalankan Audit .docx" => "Run .docx Audit",
            "Simpan Laporan (.docx)" => "Save Report (.docx)",
            "Cek Retraksi (CSV Retraction Watch Lokal)" => {
                "Check Retractions (Local Retraction Watch CSV)"
            }
            "Jalankan Cek Retraksi" => "Run Retraction Check",
            "Export Clean Copy dari Berkas .docx" => "Export Clean Copy from .docx File",
            "Buat Clean Copy (.docx)" => "Create Clean Copy (.docx)",
            "Impor dari Zotero/Mendeley (.sqlite)" => "Import from Zotero/Mendeley (.sqlite)",
            "Ekspor Pustaka" => "Export Library",
            "Saring Cepat Status:" => "Quick Status Filter:",
            "Semua" => "All",
            "Belum Jelas" => "Unresolved",
            "Perlu Cek" => "Needs Review",
            "Terverifikasi" => "Verified",
            "Tahun Awal - Akhir" => "Year From - To",
            "Filter Kustom" => "Custom Filter",
            "(1–64 MB, default 20 MB untuk metadata JSON/XML)" => {
                "(1–64 MB, default 20 MB for JSON/XML metadata)"
            }
            "(2–120 detik, default 20 detik)" => "(2–120 seconds, default 20 seconds)",
            "Aksi ini belum dapat dijalankan pada konteks tampilan saat ini." => {
                "This action is not available in the current view context."
            }
            "Audit Dokumen .docx…" => "Audit .docx Document…",
            "Auto-Sync Bibliografi untuk LaTeX / Pandoc / Typst:" => {
                "Bibliography Auto-Sync for LaTeX / Pandoc / Typst:"
            }
            "Auto-Sync Ekspor Bibliografi" => "Bibliography Export Auto-Sync",
            "Bahasa (mis. id / en)" => "Language (e.g. id / en)",
            "Bantuan" => "Help",
            "Baris Tabel Compact (26 px)" => "Compact Table Rows (26 px)",
            "Baris tabel compact (26 px)" => "Compact table rows (26 px)",
            "Basis Data Retraksi…" => "Retraction Database…",
            "Batalkan Perubahan" => "Discard Changes",
            "Batas maksimum unduh PDF (MB)" => "Max PDF download size (MB)",
            "Batas ukuran respons HTTP (MB)" => "Max HTTP response size (MB)",
            "Belum Dikoleksikan" => "Unfiled",
            "Belum ada koleksi." => "No collections yet.",
            "Belum ada lampiran PDF pada referensi ini." => {
                "No PDF attachment on this reference yet."
            }
            "Berjalan di thread latar setiap metadata tersimpan; muncul notifikasi kecil di bawah." => {
                "Runs in a background thread whenever metadata is saved; a small toast appears at the bottom."
            }
            "Berkas & Lampiran PDF" => "Files & PDF Attachments",
            "Browse..." => "Browse...",
            "Buka Artikel" => "Open Article",
            "Buka DOI / URL di Browser" => "Open DOI / URL in Browser",
            "Buka Impor & Migrasi" => "Open Import & Migration",
            "Buka Quick Citation Picker" => "Open Quick Citation Picker",
            "Buka Quick Citation Picker (pilih sitasi lalu sisip ke Word)" => {
                "Open Quick Citation Picker (pick citations then insert into Word)"
            }
            "Buka lampiran PDF referensi ini di pembaca PDF SitasiRS" => {
                "Open this reference's PDF attachment in the SitasiRS PDF reader"
            }
            "Buka salah satu koleksi terlebih dahulu di sidebar kiri (aksi ini untuk koleksi aktif)." => {
                "Open one collection in the left sidebar first (this action applies to the active collection)."
            }
            "Cadangkan Pustaka (JSON)…" => "Backup Library (JSON)…",
            "Cari di Tabel Referensi" => "Search in Reference Table",
            "Clean Copy (Hilangkan Field CSL)…" => "Clean Copy (Remove CSL Fields)…",
            "Clean Copy…" => "Clean Copy…",
            "Detail Publikasi" => "Publication Details",
            "Dipilih" => "Selected",
            "Edit" => "Edit",
            "Edit Metadata" => "Edit Metadata",
            "Edit Metadata (Detail & Edit)" => "Edit Metadata (Details & Edit)",
            "Edit Metadata (Panel Kanan)" => "Edit Metadata (Right Panel)",
            "Ekspor & Sinkronisasi BibTeX / YAML…" => "Export & Sync BibTeX / YAML…",
            "Ekspor BibTeX Referensi Terpilih" => "Export Selected References as BibTeX",
            "Ekspor Hasil Tampilan Saat Ini" => "Export Current View",
            "Ekspor Pustaka & Sinkronisasi…" => "Export Library & Sync…",
            "Ekspor Referensi Terpilih" => "Export Selected References",
            "Ekspor Seluruh Pustaka" => "Export Entire Library",
            "Email Polite Pool (Crossref/OpenAlex)" => "Polite Pool Email (Crossref/OpenAlex)",
            "Gabungkan Duplikat" => "Merge Duplicates",
            "Alat SitasiRS" => "SitasiRS Tools",
            "Status saat ini" => "Current status",
            "Pilih Semua Online" => "Select All Online",
            "File" => "File",
            "Berkas" => "File",
            "Alat" => "Tools",
            "Detail" => "Details",
            "Terapkan Perubahan" => "Apply Changes",
            "Terapkan & Lampirkan PDF" => "Apply & Attach PDF",
            "Folder Sampah masih kosong — tidak ada item untuk dikosongkan." => {
                "Trash is empty — there are no items to delete permanently."
            }
            "Folder gaya tambahan:" => "Additional styles folder:",
            "Formulir dikembalikan ke metadata tersimpan." => "Form restored to saved metadata.",
            "Gabungkan Semua Pasangan" => "Merge All Pairs",
            "Ganti Nama Koleksi…" => "Rename Collection…",
            "Gelap" => "Dark",
            "Geser untuk memindahkan jendela • Klik dua kali untuk memaksimalkan / memulihkan ukuran" => {
                "Drag to move window • Double-click to maximize / restore"
            }
            "Hanya memengaruhi tampilan sitasi dan daftar pustaka di pratinjau — format BibTeX dan RIS tidak berubah." => {
                "Only affects citation and bibliography preview — BibTeX and RIS formats are unchanged."
            }
            "Hapus Koleksi Aktif…" => "Delete Active Collection…",
            "Hapus Permanen Item Terpilih…" => "Delete Selected Items Permanently…",
            "Hapus Permanen…" => "Delete Permanently…",
            "Hotkey Word (Quick Citation Picker)" => "Word Hotkey (Quick Citation Picker)",
            "Impor & Migrasi (BibTeX, RIS, Zotero)…" => "Import & Migrate (BibTeX, RIS, Zotero)…",
            "Impor PDF…" => "Import PDF…",
            "Impor Referensi (BibTeX, RIS, dll.)…" => "Import References (BibTeX, RIS, etc.)…",
            "Impor dari Zotero / Mendeley (.sqlite)…" => {
                "Import from Zotero / Mendeley (.sqlite)…"
            }
            "Impor file PDF (bisa multi-file atau seret ke jendela)" => {
                "Import PDF files (multi-select or drag into window)"
            }
            "Informasi Utama" => "Core Information",
            "Integrasi Microsoft Word" => "Microsoft Word Integration",
            "Isi minimal Judul atau DOI. Simpan untuk menambahkan ke pustaka." => {
                "Fill in at least Title or DOI. Click Save to add to the library."
            }
            "Isi path file PDF terlebih dahulu atau klik Browse." => {
                "Enter a PDF file path first or click Browse."
            }
            "Jaringan & Layanan Metadata" => "Network & Metadata Services",
            "Jurnal" => "Journal",
            "Keluar" => "Quit",
            "Buka SitasiRS" => "Open SitasiRS",
            "Autostart gagal:" => "Autostart failed:",
            "Tab panel kanan: Detail & Edit / Pratinjau / Catatan" => {
                "Right panel tabs: Details & Edit / Preview / Notes"
            }
            "Cari gaya di katalog (10.876)" => "Search the style catalog (10,876)",
            "mis. apa, ieee, nature" => "e.g. apa, ieee, nature",
            "Tersedia di dalam aplikasi" => "Available inside the app",
            "Belum diunduh. Sediakan berkas .csl untuk id:" => {
                "Not downloaded yet. Provide a .csl file for id:"
            }
            "Tidak ada gaya yang cocok." => "No matching style.",
            "Keluarkan" => "Remove",
            "Keluarkan Terpilih dari Koleksi Aktif" => "Remove Selected from Active Collection",
            "Keluarkan dari Koleksi Ini" => "Remove from This Collection",
            "Kertas Sepia" => "Sepia Paper",
            "Klik Simpan Pengaturan agar tema, bahasa, CSL & jaringan langsung diterapkan." => {
                "Click Save Settings to apply theme, language, CSL & network settings."
            }
            "Koleksi Baru…" => "New Collection…",
            "Kosongkan Sampah…" => "Empty Trash…",
            "Lainnya" => "More",
            "Lampirkan PDF" => "Attach PDF",
            "Lampirkan file PDF baru dari disk (file disalin ke folder pdfs/ SitasiRS):" => {
                "Attach a new PDF file from disk (file is copied into SitasiRS pdfs/ folder):"
            }
            "Maksimalkan" => "Maximize",
            "Manual" => "Manual",
            "Masukkan ke Koleksi" => "Add to Collection",
            "Memproses..." => "Processing...",
            "Menyinkronkan..." => "Syncing...",
            "Minimalkan" => "Minimize",
            "Minimalkan ke system tray saat ditutup" => "Minimize to system tray on close",
            "Mode Portabel" => "Portable Mode",
            "Nama file PDF sudah sesuai template (tidak ada perubahan)." => {
                "PDF filename already matches the template (no changes)."
            }
            "Nonaktif = tinggi baris nyaman (28 px); Aktif = baris compact (26 px)." => {
                "Off = comfortable row height (28 px); On = compact rows (26 px)."
            }
            "Path lengkap file .pdf" => "Full path to .pdf file",
            "Penamaan File PDF" => "PDF File Naming",
            "Penampilan Teks & PDF" => "Text & PDF Appearance",
            "Pengaturan…" => "Settings…",
            "Pengidentifikasi, Tag & Abstrak" => "Identifiers, Tags & Abstract",
            "Penulis" => "Authors",
            "Penulis (1 per baris: 'Keluarga, Depan' atau satu nama seperti 'Masroni')" => {
                "Authors (one per line: 'Family, Given' or a single name such as 'Masroni')"
            }
            "Perbarui Sitasi & Daftar Pustaka di Word" => "Update Citations & Bibliography in Word",
            "Pilih minimal satu referensi pada tabel tengah terlebih dahulu." => {
                "Select at least one reference in the center table first."
            }
            "Pilih minimal satu referensi pada tabel terlebih dahulu untuk disisipkan ke Word" => {
                "Select at least one reference in the table first to insert into Word"
            }
            "Pilih referensi terlebih dahulu pada tabel tengah." => {
                "Select a reference in the center table first."
            }
            "Pilih satu referensi saja untuk membuka PDF." => {
                "Select only one reference to open its PDF."
            }
            "Pindahkan ke Sampah" => "Move to Trash",
            "Pindai & Gabungkan Duplikat…" => "Scan & Merge Duplicates…",
            "Pintasan Keyboard…" => "Keyboard Shortcuts…",
            "Pratinjau Kanan" => "Right Preview",
            "Pratinjau sitasi/daftar pustaka saja; BibTeX & RIS tetap standar." => {
                "Citation/bibliography preview only; BibTeX & RIS stay standard."
            }
            "Pulihkan Cadangan (Gabungkan)…" => "Restore Backup (Merge)…",
            "Pulihkan dari Sampah" => "Restore from Trash",
            "Pulihkan ukuran jendela" => "Restore Window Size",
            "Quick Add" => "Quick Add",
            "Quick Citation Picker — SitasiRS" => "Quick Citation Picker — SitasiRS",
            "Referensi ini belum memiliki lampiran PDF." => "This reference has no PDF attachment.",
            "Rename Ulang" => "Re-rename",
            "Reset Semua Filter Pencarian" => "Reset All Search Filters",
            "Retraksi & Peringatan" => "Retractions & Alerts",
            "Salin" => "Copy",
            "Salin DOI" => "Copy DOI",
            "Salin DOI ke Clipboard" => "Copy DOI to Clipboard",
            "Salin Kutipan + Sitasi" => "Copy Quote + Citation",
            "Salin Sitasi ke Clipboard" => "Copy Citation to Clipboard",
            "Sampah" => "Trash",
            "Sedang menyinkronkan bibliografi di latar belakang..." => {
                "Syncing bibliography in the background..."
            }
            "Segarkan Pustaka" => "Refresh Library",
            "Sembunyikan Panel Kanan" => "Hide Right Panel",
            "Sembunyikan Panel Kiri" => "Hide Left Panel",
            "Simpan PDF dalam subfolder per tahun" => "Store PDFs in per-year subfolders",
            "Sinkronkan references.bib & references.yml Sekarang" => {
                "Sync references.bib & references.yml Now"
            }
            "Sisipkan Referensi Terpilih ke Word" => "Insert Selected References into Word",
            "Sisipkan ke Microsoft Word" => "Insert into Microsoft Word",
            "Sisipkan referensi terpilih ke Microsoft Word" => {
                "Insert selected references into Microsoft Word"
            }
            "Sitasi (in-text)" => "In-text Citation",
            "Status Baca" => "Reading Status",
            "Subkoleksi di Koleksi Aktif…" => "Subcollection in Active Collection…",
            "Tag (pisahkan dengan koma)" => "Tags (comma-separated)",
            "Tambah Item Manual…" => "Add Manual Item…",
            "Tambah Referensi Manual" => "Add Manual Reference",
            "Tambah referensi dari DOI, PMID, URL DOI, atau judul artikel (Ctrl+Shift+A)" => {
                "Add reference from DOI, PMID, DOI URL, or article title (Ctrl+Shift+A)"
            }
            "Tambah referensi secara manual lewat formulir lengkap (Ctrl+Shift+M)" => {
                "Add reference manually via the full form (Ctrl+Shift+M)"
            }
            "Tambah via DOI / Judul…" => "Add via DOI / Title…",
            "Tambah via DOI / PMID / Judul…" => "Add via DOI / PMID / Title…",
            "Tambahkan ke Koleksi" => "Add to Collection",
            "Tampilan" => "View",
            "Tampilan & Bahasa" => "Appearance & Language",
            "Tampilkan DOI sebagai Tautan URL" => "Show DOI as URL Link",
            "Tampilkan DOI sebagai tautan (https://doi.org/...)" => {
                "Show DOI as a link (https://doi.org/...)"
            }
            "Tampilkan Panel Kanan" => "Show Right Panel",
            "Tampilkan Panel Kiri" => "Show Left Panel",
            "Tampilkan di Explorer" => "Show in File Explorer",
            "Tandai Status Retraksi" => "Mark Retraction Status",
            "Template Nama File PDF (tanpa .pdf)" => "PDF Filename Template (without .pdf)",
            "Tentang SitasiRS…" => "About SitasiRS…",
            "Terakhir Ditambahkan" => "Recently Added",
            "Terang" => "Light",
            "Tidak ada perubahan yang dapat diulangi (Redo) saat ini." => {
                "There are no changes to redo right now."
            }
            "Tidak ada perubahan yang dapat diurungkan (Undo) saat ini." => {
                "There are no changes to undo right now."
            }
            "Timeout permintaan HTTP (detik)" => "HTTP request timeout (seconds)",
            "Tips: seret file .pdf, .bib, atau .ris langsung ke jendela." => {
                "Tip: drag .pdf, .bib, or .ris files directly into the window."
            }
            "Token: {year}, {first_author}, {authors_short}, {title}, {short_title}, {journal}, {citekey}, {doi_suffix}" => {
                "Tokens: {year}, {first_author}, {authors_short}, {title}, {short_title}, {journal}, {citekey}, {doi_suffix}"
            }
            "Tools" => "Tools",
            "Tools SitasiRS" => "SitasiRS Tools",
            "Traveling Library…" => "Traveling Library…",
            "Tutup" => "Close",
            "Tutup jendela" => "Close Window",
            "Ubah nama PDF otomatis saat metadata berubah" => {
                "Automatically rename PDF when metadata changes"
            }
            "Ubah nama file PDF sesuai template nama file saat ini" => {
                "Rename PDF file according to the current filename template"
            }
            "Ulangi (Redo)" => "Redo",
            "Unduh PDF Open Access (Legal)" => "Download Open Access PDF (Legal)",
            "Urungkan (Undo)" => "Undo",
            "Verifikasi Metadata Online…" => "Verify Metadata Online…",
            "Verifikasi Metadata Terpilih…" => "Verify Selected Metadata…",
            "Word" => "Word",
            "dipilih" => "selected",
            "referensi dipilih" => "references selected",
            "Teks pratinjau disalin ke papan klip." => "Preview text copied to clipboard.",
            "Pratinjau hanya-baca (tidak berupa kotak edit). Klik Salin untuk menyalin ke Word/dokumen." => {
                "Read-only preview (not an edit box). Click Copy to paste into Word or another document."
            }
            "PDF terbuka: hal." => "PDF open: page",
            "Pakai halaman PDF aktif" => "Use active PDF page",
            "(0 = tanpa halaman)" => "(0 = no page)",
            "Kutipan teks dari PDF (opsional)" => "Quoted text from PDF (optional)",
            "Catatan Anda" => "Your notes",
            "Simpan Edit Catatan" => "Save Note Edits",
            "Nama PDF diubah menjadi" => "PDF renamed to",
            "Gaya" => "Style",
            "Gaya sitasi aktif" => "Active citation style",
            "1–120 detik" => "1–120 seconds",
            "1–64 MB" => "1–64 MB",
            "10–500 MB" => "10–500 MB",
            "Aktif" => "On",
            "Auto-sync BibTeX (.bib)" => "Auto-sync BibTeX (.bib)",
            "Auto-sync Hayagriva (.yml)" => "Auto-sync Hayagriva (.yml)",
            "Bahasa (id / en)" => "Language (id / en)",
            "Bahasa antarmuka" => "Interface language",
            "Bahasa istilah sitasi" => "Citation terms language",
            "Baki sistem khusus perangkat Windows." => {
                "System tray is only available on Windows devices."
            }
            "Baki sistem tidak tersedia di perangkat ini — jendela diminimalkan." => {
                "System tray is unavailable on this device — the window was minimized."
            }
            "Bandingkan metadata referensi ini dengan katalog online" => {
                "Compare this reference metadata with online catalogs"
            }
            "Batal" => "Cancel",
            "Batas ukuran respons web" => "Web response size limit",
            "Batas unduh PDF" => "PDF download size limit",
            "Batas waktu tunggu" => "Request timeout",
            "Bawaan" => "Default",
            "Belum ada PDF yang terlampir." => "No PDF attached yet.",
            "Belum ada catatan. Catatan yang Anda tulis dapat dicari dari kotak pencarian pustaka." => {
                "No notes yet. Notes you write can be found through the library search box."
            }
            "Buka Folder Gaya Sitasi…" => "Open Citation Styles Folder…",
            "Buka Quick Citation Picker untuk memilih referensi dan menyalin atau menyisipkan kutipannya ke dokumen" => {
                "Open Quick Citation Picker to select references and copy or insert their citations into a document"
            }
            "Catatan Tersimpan" => "Saved Notes",
            "Contoh cepat pola" => "Quick filename presets",
            "Di Folder" => "In Folder",
            "Dipakai untuk format kutipan di pratinjau dan dokumen." => {
                "Used for citation formatting in previews and documents."
            }
            "Email bersifat opsional dan tidak pernah ditampilkan di dokumen." => {
                "Email is optional and never appears in your documents."
            }
            "Email layanan katalog" => "Catalog service email",
            "Esc untuk batal" => "Esc to cancel",
            "Folder tidak dapat dibuka di perangkat ini." => {
                "Could not open the folder on this device."
            }
            "Gaya Sitasi" => "Citation Style",
            "Gaya daftar pustaka" => "Citation style",
            "Halaman terbuka:" => "Open page:",
            "Impor file PDF dari komputer (bisa banyak sekaligus atau seret langsung ke jendela)" => {
                "Import PDF files from your computer (select several at once or drag them into the window)"
            }
            "Isi 0 bila tanpa nomor halaman" => "Enter 0 if there is no page number",
            "Isi lokasi file PDF terlebih dahulu atau klik Telusuri." => {
                "Enter the PDF file location first or click Browse."
            }
            "Kelompokkan PDF per tahun" => "Group PDFs by year",
            "Keluar dari aplikasi" => "Quit application",
            "Kutip Cepat" => "Quick Cite",
            "Kutipan dan sitasi disalin." => "Quote and citation copied.",
            "Kutipan dari teks PDF (opsional)" => "Quote from PDF text (optional)",
            "Lampirkan PDF baru" => "Attach a new PDF",
            "Layanan Metadata" => "Metadata Services",
            "Lokasi file PDF dari komputer…" => "Location of PDF file on this computer…",
            "Memperbarui berkas ekspor saat metadata referensi berubah." => {
                "Updates export files when reference metadata changes."
            }
            "Minimalkan ke baki sistem" => "Minimize to system tray",
            "Muat ulang daftar referensi dan perbarui pustaka (F5)" => {
                "Reload the reference list and refresh the library (F5)"
            }
            "Nama file PDF sudah sesuai pola nama yang dipilih." => {
                "The PDF filename already matches the selected naming pattern."
            }
            "Nonaktif" => "Off",
            "Opsional: dipakai sebagai identitas permintaan ramah ke layanan metadata akademik." => {
                "Optional: used as identification for polite requests to academic metadata services."
            }
            "Opsional: kunci API OpenAlex untuk kuota pencarian yang lebih tinggi." => {
                "Optional: OpenAlex API key for higher search quotas."
            }
            "Opsional: kunci API Semantic Scholar untuk kuota pencarian yang lebih tinggi." => {
                "Optional: Semantic Scholar API key for higher search quotas."
            }
            "Panel Kiri" => "Left Panel",
            "Penamaan & Penyimpanan PDF" => "PDF Naming & Storage",
            "Pengaturan disimpan" => "Settings saved",
            "Penulis_Tahun" => "Author_Year",
            "Perubahan metadata disimpan ke pustaka lokal Anda." => {
                "Metadata changes are saved to your local library."
            }
            "Perubahan tampilan berlaku setelah disimpan." => {
                "Appearance changes take effect after saving."
            }
            "Pilihan DOI hanya mengubah tampilan teks di pratinjau." => {
                "The DOI option only changes text display in the preview."
            }
            "Pintasan Word Saat Ini" => "Current Word Shortcuts",
            "Pintasan Word baru berlaku setelah pengaturan disimpan." => {
                "New Word shortcuts take effect after settings are saved."
            }
            "Pintasan di Microsoft Word" => "Microsoft Word shortcut",
            "Pola nama file PDF" => "PDF filename pattern",
            "Pola nama file PDF tanpa .pdf — contoh: {first_author}_{year}." => {
                "PDF filename pattern without .pdf — for example: {first_author}_{year}."
            }
            "Pratinjau hanya-baca — klik Salin untuk menyalin ke dokumen." => {
                "Read-only preview — click Copy to paste into a document."
            }
            "Saat ditutup aplikasi tetap di baki; klik ikon baki untuk membuka." => {
                "Closing hides the app to the system tray; click the tray icon to reopen."
            }
            "Salin kutipan beserta sitasinya ke papan klip" => {
                "Copy the quote along with its citation to the clipboard"
            }
            "Salinan bibliografi diperbarui otomatis sesuai opsi di bawah setiap kali pustaka berubah." => {
                "Bibliography copies are updated automatically according to the options below whenever the library changes."
            }
            "Auto-sync YAML (.yml)" => "Auto-sync YAML (.yml)",
            "Balik urutan nama depan dan belakang setiap baris penulis." => {
                "Swap first and last name order on each author line."
            }
            "Format didukung: BibTeX (.bib), RIS (.ris), EndNote (.enw), PubMed (.nbib), JSON (.json), YAML (.yml/.yaml), serta PDF (.pdf)." => {
                "Supported formats: BibTeX (.bib), RIS (.ris), EndNote (.enw), PubMed (.nbib), JSON (.json), YAML (.yml/.yaml), and PDF (.pdf)."
            }
            "Membaca metadata sitasi tertanam di dalam berkas .docx sehingga daftar literatur tetap dapat diimpor tanpa database asli penulis." => {
                "Reads embedded citation metadata inside .docx files so references can be imported without the author's original database."
            }
            "Tukar Nama" => "Swap Name",
            "5 Tahun Terakhir" => "Last 5 Years",
            "Aturan Filter" => "Filter Rule",
            "Belum Dibaca" => "Unread",
            "Buat Smart Folder" => "Create Smart Folder",
            "Contoh: Referensi Belum Punya PDF" => "Example: References Without PDF",
            "Ditambahkan 30 Hari Terakhir" => "Added Last 30 Days",
            "Hapus Smart Folder" => "Delete Smart Folder",
            "Nama Smart Folder" => "Smart Folder Name",
            "Perlu Verifikasi" => "Needs Verification",
            "Peringatan Retraksi" => "Retraction Alerts",
            "Potensi Duplikat" => "Potential Duplicates",
            "Smart Folder Baru" => "New Smart Folder",
            "Smart Folder dihapus." => "Smart Folder deleted.",
            "Tandai semua referensi Perlu Tinjau yang memiliki DOI & judul lengkap sebagai Terverifikasi." => {
                "Mark all Needs Review references that have a DOI & title as Verified."
            }
            "Tanpa Lampiran PDF" => "Without PDF Attachment",
            "Terima Semua Hijau (DOI Lengkap)" => "Accept All Green (Complete DOI)",
            "Antrekan pencarian metadata online untuk referensi terpilih atau Perlu Tinjau (maksimal 10 per klik)." => {
                "Queue online metadata lookup for selected or Needs Review references (up to 10 per click)."
            }
            "Cari berkas .pdf terbaru di folder Downloads lalu antrekan untuk diimpor & diekstrak." => {
                "Find the newest .pdf file in Downloads and queue it for import & extraction."
            }
            "Dari Downloads" => "From Downloads",
            "Folder Downloads tidak ditemukan." => "Downloads folder not found.",
            "Lookup Metadata Massal (Maks. 10)" => "Batch Metadata Lookup (Max 10)",
            "Sentence case" => "Sentence case",
            "Tangkap PDF Terbaru dari Downloads" => "Capture Latest PDF from Downloads",
            "Tidak ada berkas PDF di folder Downloads." => {
                "No PDF files found in Downloads folder."
            }
            "Title Case" => "Title Case",
            "Ubah judul ke huruf kalimat (nama diri & akronim terlindungi)." => {
                "Convert title to sentence case (proper nouns & acronyms protected)."
            }
            "Ubah judul ke huruf kapital awal kata." => "Convert title to title case.",
            "Satu nama penulis per baris (contoh: Mukhlis, A.)." => {
                "One author per line (for example: Mukhlis, A.)."
            }
            "Satu penulis per baris (contoh: Mukhlis, A.)." => {
                "One author per line (for example: Mukhlis, A.)."
            }
            "Segarkan" => "Refresh",
            "Sembunyikan ke baki sistem (keluar lewat File → Keluar atau Ctrl+Q)" => {
                "Hide to system tray (quit via File → Quit or Ctrl+Q)"
            }
            "Sinkronisasi Otomatis" => "Auto-sync",
            "Tampilan baris padat" => "Compact row density",
            "Tampilkan file PDF di folder penyimpanan" => "Show the PDF file in its storage folder",
            "Tautan DOI aktif" => "Clickable DOI links",
            "Telusuri…" => "Browse…",
            "Token pola: {year}, {first_author}, {short_title}, {citekey}" => {
                "Tokens: {year}, {first_author}, {short_title}, {citekey}"
            }
            "Ubah Nama" => "Rename",
            "Ubah nama PDF otomatis" => "Rename PDFs automatically",
            "Ubah nama file PDF sesuai pola nama file yang dipilih" => {
                "Rename the PDF file to match the selected naming pattern"
            }
            "Unduh PDF Open Access" => "Download Open Access PDF",
            "Verifikasi Metadata…" => "Verify Metadata…",
            "Menu" => "Menu",
            "Pustaka Referensi" => "Reference Library",
            "Quick Add (Ctrl+N)" => "Quick Add (Ctrl+N)",
            "Kutip Cepat (Word)" => "Quick Cite (Word)",
            "Alat & Audit" => "Tools & Audit",
            "Panel Detail" => "Inspector Panel",
            "Pengaturan (Ctrl+,)" => "Settings (Ctrl+,)",
            "Tampilan Kartu Editorial" => "Editorial Cards view",
            "Tampilan Tabel Kompak" => "Compact Table view",
            "Tampilan Baris Padat" => "Compact row density",
            "Tidak ada filter atau pencarian yang aktif." => "No active search or filters.",
            "Tambah referensi dari DOI, PMID, URL DOI, atau judul artikel (Ctrl+N / Ctrl+Shift+A)" => {
                "Add reference from DOI, PMID, DOI URL, or article title (Ctrl+N / Ctrl+Shift+A)"
            }
            "Tema: Terang → Gelap" => "Theme: Light → Dark",
            "Tema: Gelap → Sepia" => "Theme: Dark → Sepia",
            "Tema: Sepia → Terang" => "Theme: Sepia → Light",
            "Word & Jendela" => "Word & Window",
            "item" => "items",
            "Cari judul, penulis, tag, tahun — atau tempel https://doi.org/10.xxxx/..." => {
                "Search title, author, tag, year — or paste https://doi.org/10.xxxx/..."
            }
            "Hapus isi pencarian" => "Clear search",
            "Semua status" => "All statuses",
            "Urutan menaik — klik untuk membalik menjadi menurun" => {
                "Ascending order — click to switch to descending"
            }
            "Urutan menurun — klik untuk membalik menjadi menaik" => {
                "Descending order — click to switch to ascending"
            }
            "Halaman sebelumnya (Panah Kiri / PgUp)" => "Previous page (Left Arrow / PgUp)",
            "Halaman berikutnya (Panah Kanan / PgDn)" => "Next page (Right Arrow / PgDn)",
            "Perkecil (Ctrl+-)" => "Zoom out (Ctrl+-)",
            "Perbesar (Ctrl+=)" => "Zoom in (Ctrl+=)",
            "Reset zoom 100% (Ctrl+0)" => "Reset zoom 100% (Ctrl+0)",
            "Cari di PDF:" => "Search in PDF:",
            "Kata atau frasa di dalam PDF (luring)..." => "Word or phrase inside PDF (offline)...",
            "Cari" => "Find",
            "Reset" => "Reset",
            "Tambah Referensi Cepat (Quick Add)" => "Quick Add Reference",
            "Tambah Referensi Cepat" => "Quick Add Reference",
            "Ambil metadata otomatis dari Crossref, DataCite, PubMed, atau OpenAlex." => {
                "Fetch metadata automatically from Crossref, DataCite, PubMed, or OpenAlex."
            }
            "DOI, URL DOI, PMID, atau judul artikel:" => "DOI, DOI URL, PMID, or article title:",
            "Contoh: https://doi.org/10.1093/jopart/muag033 atau judul lengkap artikel" => {
                "Example: https://doi.org/10.1093/jopart/muag033 or full article title"
            }
            "Koleksi tujuan:" => "Target collection:",
            "Koleksi aktif" => "Active collection",
            "Otomatis (koleksi aktif, jika ada)" => "Automatic (active collection, if any)",
            "Otomatis" => "Automatic",
            "Setelah tersimpan, filter lama dibersihkan dan item baru langsung dibuka & disorot." => {
                "After saving, previous filters are cleared and the new item is opened & highlighted."
            }
            "Ambil & Tambahkan" => "Fetch & Add",
            "Tentang SitasiRS" => "About SitasiRS",
            "Manajemen referensi & sitasi akademik untuk Windows." => {
                "Academic reference & citation manager for Windows."
            }
            "Simpan pustaka di perangkat Anda dengan pencarian cepat, pratinjau sitasi standar, lampiran PDF, dan integrasi Microsoft Word." => {
                "Keep your library on your device with instant search, standard citation preview, PDF attachments, and Microsoft Word integration."
            }
            "Mode portabel aktif — seluruh data tersimpan di folder aplikasi." => {
                "Portable mode active — all data is stored in the application folder."
            }
            "Mode standar — data tersimpan di folder aplikasi pengguna." => {
                "Standard mode — data is stored in the user application folder."
            }
            "Folder data" => "Data folder",
            "Lisensi MIT OR Apache-2.0  •" => "MIT OR Apache-2.0 License  •",
            "Pintasan Keyboard & Tips" => "Keyboard Shortcuts & Tips",
            "Fokus ke kolom pencarian cepat" => "Focus quick search box",
            "Buka dialog Quick Add (DOI / PMID / Judul)" => {
                "Open Quick Add dialog (DOI / PMID / Title)"
            }
            "Buka formulir Tambah Item Manual" => "Open Manual Entry form",
            "Salin sitasi referensi terpilih ke clipboard" => {
                "Copy selected reference citation to clipboard"
            }
            "Buka Pengaturan Aplikasi" => "Open Application Settings",
            "Urungkan (Undo) / Ulangi (Redo)" => "Undo / Redo",
            "Pindahkan pilihan item di tabel" => "Move selection in the list",
            "Buka tab Detail & Edit untuk referensi terpilih" => {
                "Open Details & Edit tab for selected reference"
            }
            "Pindah ke Sampah" => "Move to Trash",
            "Segarkan daftar pustaka" => "Refresh library list",
            "Bersihkan pencarian / tutup dialog" => "Clear search / close dialog",
            "Keluar sepenuhnya dari aplikasi" => "Quit application completely",
            "Navigasi halaman di Pembaca PDF" => "Navigate pages in PDF Reader",
            "Perbesar / perkecil / reset zoom PDF" => "Zoom in / out / reset zoom in PDF",
            "Pintasan Microsoft Word" => "Microsoft Word shortcut",
            "Seret berkas .pdf, .bib, atau .ris langsung ke jendela untuk mengimpor." => {
                "Drag .pdf, .bib, or .ris files directly into the window to import."
            }
            "↑/↓ pilih item · Tab tambah ke multi-sitasi · Enter sisipkan ke Word · Esc tutup" => {
                "↑/↓ select item · Tab add to multi-citation · Enter insert into Word · Esc close"
            }
            "Cari:" => "Search:",
            "Judul, penulis, DOI, citekey..." => "Title, author, DOI, citekey...",
            "Cari Ulang" => "Refresh",
            "Retraksi!" => "Retracted!",
            "Tidak ada referensi yang cocok." => "No matching references.",
            "Bersihkan pilihan" => "Clear selection",
            "PERINGATAN: Referensi terpilih berstatus retraksi (Retracted)! Periksa sebelum mengutip." => {
                "WARNING: Selected reference is Retracted! Verify before citing."
            }
            "Halaman/Bab" => "Page/Chapter",
            "mis. 23 atau Bab 3" => "e.g. 23 or Ch. 3",
            "Lihat juga " => "See also ",
            ", penekanan" => ", emphasis",
            "Buka Library Utama" => "Open Main Library",
            "Koleksi Baru" => "New Collection",
            "Subkoleksi di dalam" => "Subcollection inside",
            "Nama koleksi:" => "Collection name:",
            "Buat Koleksi" => "Create Collection",
            "Ganti Nama Koleksi" => "Rename Collection",
            "Nama koleksi baru:" => "New collection name:",
            "Simpan Nama" => "Save Name",
            "Konfirmasi Hapus Koleksi" => "Confirm Delete Collection",
            "Hapus koleksi" => "Delete collection",
            "Referensi di dalamnya TIDAK akan dihapus — seluruh item tetap aman di pustaka (buka 'Semua Referensi' untuk melihatnya). Subkoleksi di bawahnya otomatis naik satu tingkat." => {
                "References inside will NOT be deleted — all items stay safe in your library (open 'All References' to see them). Subcollections move up one level."
            }
            "Ya, Hapus Koleksi Saja" => "Yes, Delete Collection Only",
            "Konfirmasi Kosongkan Sampah" => "Confirm Empty Trash",
            "Hapus permanen" => "Permanently delete",
            "item di Sampah" => "items in Trash",
            "Tindakan ini permanen dan tidak dapat dibatalkan." => {
                "This action is permanent and cannot be undone."
            }
            "Kosongkan Sampah Permanen" => "Empty Trash Permanently",
            "Konfirmasi Hapus Permanen" => "Confirm Permanent Delete",
            "referensi terpilih dari database" => "selected references from database",
            "Referensi ini tidak akan dipindah ke Sampah — langsung dihapus permanen." => {
                "These references will not go to Trash — they will be permanently deleted."
            }
            "Hapus Permanen" => "Delete Permanently",
            "Buka Koleksi Ini" => "Open This Collection",
            "Subkoleksi Baru di Dalamnya" => "New Subcollection Inside",
            "Menghapus koleksi tidak menghapus referensi." => {
                "Deleting a collection does not delete references."
            }
            "Hapus Koleksi…" => "Delete Collection…",
            "Reset Filter" => "Reset Filters",
            "Klik pilih • Ctrl/Shift+klik banyak • Klik ganda buka PDF • Seret ke koleksi" => {
                "Click select • Ctrl/Shift+click multi • Double-click open PDF • Drag to collection"
            }
            "Ubah daftar Tag…" => "Edit Tags…",
            "Manual…" => "Manual…",
            "BibTeX/RIS…" => "BibTeX/RIS…",
            "Belum ada koleksi. Buat di sidebar kiri." => {
                "No collections yet. Create one in the left sidebar."
            }
            "Hapus Koleksi" => "Delete Collection",
            "Tambah Manual" => "Add Manually",
            "Membuka DOI atau URL artikel di peramban default" => {
                "Open the article's DOI or URL in the default browser"
            }
            "Mencari PDF akses terbuka resmi melalui Unpaywall dan OpenAlex" => {
                "Search for official open-access PDFs via Unpaywall and OpenAlex"
            }
            "Buka koleksi di tengah:" => "Open collection in center:",
            "Keluarkan referensi dari koleksi ini. Item tetap ada di Semua Referensi." => {
                "Remove reference from this collection. The item remains in All References."
            }
            "Klik untuk membuka tag" => "Click to open tag",
            "Umum (tanpa halaman)" => "General (no page)",
            "Halaman cocok (klik untuk loncat):" => "Matching pages (click to jump):",
            "Menyiapkan tampilan PDF..." => "Preparing PDF view...",
            "Panel Catatan PDF (terikat nomor halaman)" => "PDF Notes Panel (bound to page number)",
            "Halaman aktif:" => "Active page:",
            "Pilih referensi pemilik PDF ini di Library Utama agar catatan tertaut ke referensi." => {
                "Select the reference owning this PDF in the Main Library to link notes to it."
            }
            "Belum ada catatan untuk halaman ini." => "No notes for this page yet.",
            "Catatan baru untuk halaman ini:" => "New note for this page:",
            "Nomor halaman:" => "Page number:",
            "Catatan (Markdown sederhana)" => "Note (simple Markdown)",
            "Hapus isian" => "Clear input",
            "Ketik kata/frasa terlebih dahulu." => "Type a word or phrase first.",
            "(Item baru — belum tersimpan)" => "(New item — not saved yet)",
            "PDF terdeteksi hasil pindai (scan) — cocokkan metadata secara manual." => {
                "PDF appears scanned — verify metadata manually."
            }
            "Tidak ada saran penggabungan duplikat saat ini." => {
                "No duplicate merge suggestions right now."
            }
            "Path lengkap file .docx yang akan diaudit" => "Full path to .docx file to audit",
            "Menghasilkan salinan *_clean.docx tanpa field ADDIN (Zotero/Mendeley/SitasiRS di-unlink) sambil mempertahankan italic jurnal dan teks hasil. File asli tidak diubah." => {
                "Produces a *_clean.docx copy without ADDIN fields (Zotero/Mendeley/SitasiRS unlinked) while preserving journal italics and rendered text. Original file is untouched."
            }
            "File .docx sumber:" => "Source .docx file:",
            "Tujuan .docx:" => "Destination .docx file:",
            "Simpan ke..." => "Save to...",
            "Dari Word yang Sedang Terbuka (via Snapshot)" => {
                "From Currently Open Word (via Snapshot)"
            }
            "Impor Traveling Library dari Berkas .docx (Zotero, Mendeley Desktop, atau SitasiRS)" => {
                "Import Traveling Library from .docx (Zotero, Mendeley Desktop, or SitasiRS)"
            }
            "Path file .docx teman/kolega" => "Path to colleague's .docx file",
            "100% offline & deterministik: gunakan snapshot CSV Retraction Watch milik Anda sendiri. CSV ditempatkan di folder retraction_watch/ di bawah folder data." => {
                "100% offline & deterministic: use your own Retraction Watch CSV snapshot. Place the CSV inside retraction_watch/ under your data folder."
            }
            "Path file retraction-watch.csv" => "Path to retraction-watch.csv",
            "Folder lokal:" => "Local folder:",
            "Path file .bib/.ris/.enw/.nbib/.json/.yml atau .pdf" => {
                "Path to .bib/.ris/.enw/.nbib/.json/.yml or .pdf"
            }
            "Dibaca READ-ONLY dari salinan sementara — database asli Zotero/Mendeley Anda tidak pernah diubah maupun dibuka langsung." => {
                "Read READ-ONLY from a temporary copy — your original Zotero/Mendeley database is never modified or opened directly."
            }
            "Impor Zotero" => "Import Zotero",
            "Impor Mendeley" => "Import Mendeley",
            "Ekspor seluruh pustaka aktif (jika tidak dicentang: ekspor yang dicentang/terpilih)" => {
                "Export entire active library (unchecked: export checked/selected items)"
            }
            "Format:" => "Format:",
            "File tujuan:" => "Destination file:",
            "Simpan sebagai..." => "Save as...",
            "Sitasi disalin ke clipboard:" => "Citation copied to clipboard:",
            "Gagal format sitasi:" => "Failed to format citation:",
            "Gagal memuat gaya:" => "Failed to load style:",
            "Pilih minimal satu referensi terlebih dahulu (klik '+' atau tekan Tab)." => {
                "Select at least one reference first (click '+' or press Tab)."
            }
            "Sitasi berhasil disisipkan ke dokumen Word:" => {
                "Citation inserted into Word document:"
            }
            "Gagal menyisipkan ke Word:" => "Failed to insert into Word:",
            "halaman mengandung kata/frasa tersebut." => "page(s) contain that word/phrase.",
            "0 halaman cocok (teks PDF mungkin hasil scan tanpa lapisan teks)." => {
                "0 matching pages (PDF may be scanned without a text layer)."
            }
            "Pencarian gagal:" => "Search failed:",
            "Audit gagal:" => "Audit failed:",
            "Gagal menulis laporan .docx:" => "Failed to write .docx report:",
            "Gagal strip field snapshot:" => "Failed to strip snapshot fields:",
            "Gagal menyimpan referensi hasil traveling library:" => {
                "Failed to save traveling library references:"
            }
            "Gagal menyimpan status retraksi:" => "Failed to save retraction status:",
            "Gagal memuat CSV Retraction Watch:" => "Failed to load Retraction Watch CSV:",
            "Mengimpor di latar belakang:" => "Importing in background:",
            "Isi path zotero.sqlite terlebih dahulu." => "Enter the zotero.sqlite path first.",
            "Membaca salinan zotero.sqlite di latar belakang..." => {
                "Reading zotero.sqlite copy in background..."
            }
            "Isi path database .sqlite Mendeley Desktop terlebih dahulu." => {
                "Enter the Mendeley Desktop .sqlite database path first."
            }
            "Membaca salinan database Mendeley di latar belakang..." => {
                "Reading Mendeley database copy in background..."
            }
            "Ekspor gagal:" => "Export failed:",
            "Smart Folder dibuat:" => "Smart Folder created:",
            "Gagal membuat Smart Folder:" => "Failed to create Smart Folder:",
            "Nama koleksi tidak boleh kosong." => "Collection name cannot be empty.",
            "Koleksi berhasil dibuat:" => "Collection created:",
            "Gagal membuat koleksi:" => "Failed to create collection:",
            "Koleksi diganti nama menjadi:" => "Collection renamed to:",
            "Gagal mengganti nama koleksi:" => "Failed to rename collection:",
            "Gagal menghapus koleksi:" => "Failed to delete collection:",
            "Pilih minimal satu referensi untuk menyalin sitasi." => {
                "Select at least one reference to copy its citation."
            }
            "Gagal memformat sitasi:" => "Failed to format citation:",
            "Gagal memuat gaya CSL:" => "Failed to load CSL style:",
            "Referensi terpilih tidak memiliki DOI." => "Selected reference has no DOI.",
            "DOI disalin ke papan klip." => "DOI(s) copied to clipboard.",
            "Membuka di peramban:" => "Opening in browser:",
            "Pilih referensi terlebih dahulu." => "Select a reference first.",
            "Tidak ada referensi untuk diekspor." => "No references to export.",
            "Ekspor dibatalkan oleh pengguna." => "Export cancelled by user.",
            "File tersimpan di:" => "File saved to:",
            "Gagal mengekspor ke" => "Failed to export to",
            "Pembuatan cadangan dibatalkan." => "Backup cancelled.",
            "Gagal membuat cadangan ke" => "Failed to create backup at",
            "Pemulihan cadangan lewat pemilih file tersedia di Windows. Anda juga dapat membuka Tools > Impor untuk jalur berkas." => {
                "Backup restore via file picker is available on Windows. You can also open Tools > Import for a file path."
            }
            "Gagal memulihkan cadangan:" => "Failed to restore backup:",
            "Gagal membaca file cadangan:" => "Failed to read backup file:",
            "Mengimpor berkas referensi:" => "Importing reference file:",
            "Ketik atau tempel path file .bib/.ris/.enw/.nbib/.json/.yml di kolom path lalu klik 'Impor Berkas' (atau seret & letakkan berkas langsung ke jendela SitasiRS)." => {
                "Type or paste a .bib/.ris/.enw/.nbib/.json/.yml path in the input field and click 'Import File' (or drag & drop directly onto SitasiRS)."
            }
            "Ketik/tempel path file .pdf lalu klik 'Impor Berkas', atau seret & letakkan file PDF langsung ke jendela SitasiRS." => {
                "Type or paste a .pdf path and click 'Import File', or drag & drop the PDF directly onto SitasiRS."
            }
            "referensi berhasil dipulihkan dari Sampah." => "reference(s) restored from Trash.",
            "referensi dihapus permanen dari database." => {
                "reference(s) permanently deleted from database."
            }
            "Gagal mengosongkan Sampah:" => "Failed to empty Trash:",
            "Gagal mengeluarkan dari koleksi:" => "Failed to remove from collection:",
            "Gagal memasukkan ke koleksi:" => "Failed to add to collection:",
            "Gagal menyimpan pengaturan:" => "Failed to save settings:",
            "Status baca diperbarui:" => "Reading status updated:",
            "Status retraksi diperbarui:" => "Retraction status updated:",
            "Tidak ada aksi untuk di-Undo." => "Nothing to undo.",
            "Gagal menjalankan Undo:" => "Undo failed:",
            "Tidak ada aksi untuk di-Redo." => "Nothing to redo.",
            "Gagal menjalankan Redo:" => "Redo failed:",
            "Pilih minimal satu referensi untuk diverifikasi." => {
                "Select at least one reference to verify."
            }
            "Gagal memuat daftar referensi:" => "Failed to load reference list:",
            "Perubahan disimpan:" => "Changes saved:",
            "Gagal menyimpan perubahan:" => "Failed to save changes:",
            "Isi minimal Judul atau DOI sebelum menyimpan." => {
                "Enter at least a Title or DOI before saving."
            }
            "Referensi berhasil ditambahkan:" => "Reference added:",
            "Gagal menambah referensi manual:" => "Failed to add manual reference:",
            "Gagal menyimpan hasil verifikasi:" => "Failed to save verification result:",
            "Gagal melampirkan PDF dari:" => "Failed to attach PDF from:",
            "Pilih referensi yang memiliki PDF terlebih dahulu." => {
                "Select a reference with a PDF first."
            }
            "Path PDF tidak valid:" => "Invalid PDF path:",
            "Pilih referensi untuk menulis catatan." => "Select a reference to write a note.",
            "Catatan halaman disimpan." => "Page note saved.",
            "Gagal menyimpan catatan:" => "Failed to save note:",
            "Catatan dihapus." => "Note deleted.",
            "Gagal menghapus catatan:" => "Failed to delete note:",
            "Ketik DOI, PMID, ISBN, arXiv ID, atau judul di kolom 'Tambah DOI/PMID/ISBN/URL' lalu tekan Tambah." => {
                "Type a DOI, PMID, ISBN, arXiv ID, or title in the Quick Add box and press Add."
            }
            "Gagal memindai duplikat:" => "Failed to scan duplicates:",
            "Gagal menyimpan metadata:" => "Failed to save metadata:",
            "Tidak ada hasil untuk:" => "No results for:",
            "Unduh PDF Open Access gagal:" => "Open Access PDF download failed:",
            "Gagal menyimpan ke DB:" => "Failed to save to DB:",
            "Gagal membaca salinan SQLite:" => "Failed to read SQLite copy:",
            "Gagal membuka File Explorer:" => "Failed to open File Explorer:",
            "PDF terbaru diantrekan:" => "Latest PDF queued:",
            "Lookup metadata dimulai untuk:" => "Metadata lookup started for:",
            "Referensi pemilik catatan tidak ditemukan di pustaka lokal." => {
                "The reference owning this note was not found in the local library."
            }
            "Gagal membaca referensi dari SQLite:" => "Failed to read reference from SQLite:",
            "Catatan ini belum memiliki teks kutipan maupun isi." => {
                "This note has no quoted text or body yet."
            }
            "Gagal memuat gaya sitasi:" => "Failed to load citation style:",
            "Gagal merender sitasi CSL:" => "Failed to render CSL citation:",
            "Gaya sitasi aktif:" => "Active citation style:",
            "Salin sitasi ke dokumen untuk mendapatkan format paragraf lengkap." => {
                "Copy the citation into your document for full paragraph formatting."
            }
            "Gagal memformat daftar pustaka:" => "Failed to format bibliography:",
            "Gagal mengambil metadata online:" => "Failed to fetch online metadata:",
            "Gagal menyimpan hasil impor ke database:" => {
                "Failed to save imported references to database:"
            }
            "Gagal membaca file:" => "Failed to read file:",
            "Gagal membuat Clean Copy:" => "Failed to create Clean Copy:",
            "Mendukung field sitasi standar dari Zotero, Mendeley Desktop, dan SitasiRS (itemData / CSL JSON)." => {
                "Supports standard citation fields from Zotero, Mendeley Desktop, and SitasiRS (itemData / CSL JSON)."
            }
            "Mendukung CSL-JSON (.json) dan Hayagriva YAML (.yml/.yaml) untuk alur kerja Pandoc/Typst." => {
                "Supports CSL-JSON (.json) and Hayagriva YAML (.yml/.yaml) for Pandoc/Typst workflows."
            }
            "Gagal menghapus Smart Folder:" => "Failed to delete Smart Folder:",
            "Belum ada koleksi. Klik + di atas untuk membuat." => {
                "No collections yet. Click + above to create one."
            }
            "klik untuk membuka koleksi; klik kanan untuk opsi; letakkan referensi yang diseret ke sini." => {
                "click to open collection; right-click for options; drop dragged references here."
            }
            "Tidak ada referensi yang cocok dengan tampilan saat ini" => {
                "No references match the current view"
            }
            "Pustaka Anda masih kosong" => "Your library is empty",
            "Tambahkan dari DOI/PMID/judul, buat entri manual, atau impor berkas PDF / BibTeX / RIS." => {
                "Add via DOI/PMID/title, create a manual entry, or import PDF / BibTeX / RIS files."
            }
            "STATUS RETRAKSI / PERINGATAN: artikel memiliki tanda retraksi atau pernyataan kekhawatiran." => {
                "RETRACTION / ALERT STATUS: article carries a retraction notice or expression of concern."
            }
            "STATUS RETRAKSI / PERINGATAN:" => "RETRACTION / ALERT STATUS:",
            "Pilih salah satu referensi pada tabel di tengah untuk melihat pratinjau sitasi, menulis catatan per halaman PDF, atau mengedit metadata." => {
                "Select a reference in the center table to preview citations, write PDF page notes, or edit metadata."
            }
            "PERINGATAN RETRAKSI:" => "RETRACTION ALERT:",
            "Artikel ini memiliki status retraksi/pernyataan kekhawatiran." => {
                "This article has a retraction notice or expression of concern."
            }
            "Referensi ini belum punya lampiran PDF. Lampirkan PDF dari tab Detail & Edit atau unduh Open Access." => {
                "This reference has no PDF attachment yet. Attach a PDF in Details & Edit or download Open Access."
            }
            "Referensi ini belum memiliki DOI — isi DOI di Detail & Edit agar pencarian PDF Open Access dapat berjalan." => {
                "This reference has no DOI yet — add a DOI in Details & Edit to enable Open Access PDF lookup."
            }
            "Belum masuk ke koleksi mana pun." => "Not in any collection yet.",
            "Sudah di semua koleksi" => "In all collections",
            "+ Tambah ke koleksi…" => "+ Add to collection…",
            "Referensi ditambahkan ke koleksi" => "Reference added to collection",
            "Belum ada tag pada referensi ini." => "No tags on this reference yet.",
            "Render PDFium gagal:" => "PDFium render failed:",
            "Kutipan + sitasi disalin ke clipboard:" => "Quote + citation copied to clipboard:",
            "Salin PDF ke folder pdfs/ & tautkan" => "Copy PDF to pdfs/ folder & link",
            "Pratinjau PDF belum tersedia untuk berkas ini." => {
                "PDF preview is not available for this file yet."
            }
            "Item duplikat dipindahkan ke Sampah. Tag, catatan, dan lampiran PDF digabung ke item utama dan dapat diurungkan (Undo)." => {
                "Duplicate items are moved to Trash. Tags, notes, and PDF attachments are merged into the primary item and can be undone."
            }
            "Audit selesai:" => "Audit complete:",
            "field sitasi ditemukan" => "citation fields found",
            "Laporan audit .docx ditulis ke" => "Audit report .docx written to",
            "Ringkasan sitasi/field:" => "Summary citations/fields:",
            "retraksi dikutip" => "retracted cited",
            "belum dikutip" => "uncited",
            "kurang metadata" => "missing metadata",
            "field Zotero/Mendeley lama" => "legacy Zotero/Mendeley fields",
            "Clean Copy berhasil dibuat di" => "Clean Copy created at",
            "field ADDIN di-unlink, italic & teks hasil tetap utuh" => {
                "ADDIN fields unlinked, italics & rendered text preserved"
            }
            "Clean Copy dari Word aktif tersimpan:" => "Clean Copy from active Word saved:",
            "field di-unlink" => "fields unlinked",
            "Gagal menyimpan salinan dokumen dari Word (pastikan Microsoft Word terbuka):" => {
                "Failed to save document copy from Word (make sure Microsoft Word is open):"
            }
            "Traveling Library berhasil dibaca:" => "Traveling Library read:",
            "field diperiksa" => "fields inspected",
            "referensi baru" => "new references",
            "duplikat dilewati" => "duplicates skipped",
            "Gagal membaca file .docx sebagai OOXML:" => "Failed to read .docx file as OOXML:",
            "Berhasil mengekspor referensi:" => "Exported references:",
            "Sinkronisasi auto-sync sedang berjalan di latar belakang — mohon tunggu." => {
                "Auto-sync is already running in the background — please wait."
            }
            "Gagal membuka basis data untuk auto-sync:" => "Failed to open database for auto-sync:",
            "Auto-sync gagal:" => "Auto-sync failed:",
            "Sinkronisasi selesai (entri ditulis):" => "Sync complete (entries written):",
            "Menyinkronkan references.bib & references.yml di latar belakang..." => {
                "Syncing references.bib & references.yml in the background..."
            }
            "Gagal memulai thread auto-sync:" => "Failed to start auto-sync thread:",
            _ => key,
        },
    }
}

#[cfg(test)]
mod paritas_tests {
    use super::*;

    /// Istilah yang memang identik di kedua bahasa (nama produk, satuan, tombol teknis baku).
    const IDENTIK_DIIZINKAN: &[&str] = &[
        "Audit .docx",
        "Volume",
        "DOI",
        "ISBN",
        "URL",
        "Citekey",
        "Zoom",
        "Status",
        "Browse...",
        "Clean Copy…",
        "Edit",
        "Edit Metadata",
        "File",
        "Manual",
        "Quick Add",
        "Quick Citation Picker — SitasiRS",
        "Tools",
        "Traveling Library…",
        "Word",
        "1–64 MB",
        "10–500 MB",
        "Auto-sync BibTeX (.bib)",
        "Auto-sync Hayagriva (.yml)",
        "Auto-sync YAML (.yml)",
        "Sentence case",
        "Title Case",
        "Menu",
        "Quick Add (Ctrl+N)",
        "Reset zoom 100% (Ctrl+0)",
        "Reset",
        "Manual…",
        "BibTeX/RIS…",
        "Format:",
    ];

    /// Memecah setiap baris `"kunci" => "padanan",` menjadi pasangan.
    fn pasangan() -> Vec<(String, String)> {
        let src = include_str!("i18n.rs");
        let mut out = Vec::new();
        for line in src.lines() {
            let line = line.trim();
            let Some(rest) = line.strip_prefix('"') else {
                continue;
            };
            let Some(idx) = rest.find("\" => \"") else {
                continue;
            };
            let key = &rest[..idx];
            let after = &rest[idx + 6..];
            let Some(vend) = after.find('"') else {
                continue;
            };
            out.push((key.to_string(), after[..vend].to_string()));
        }
        out
    }

    #[test]
    fn tidak_ada_kunci_padanan_ganda() {
        // Kunci ganda menghasilkan `unreachable_pattern` dan menggagalkan clippy -D warnings
        // di job Windows; gerbang ini menangkapnya lebih awal (audit A-P4-03/A-P5-05).
        let mut seen: Vec<String> = Vec::new();
        for (key, _) in pasangan() {
            assert!(!seen.contains(&key), "kunci i18n ganda terdeteksi: {key}");
            seen.push(key);
        }
        assert!(seen.len() > 100, "gerbang i18n harus membaca ratusan kunci");
    }

    #[test]
    fn setiap_kunci_padanan_punya_terjemahan_bermakna() {
        for (key, en) in pasangan() {
            assert!(!en.trim().is_empty(), "padanan '{key}' kosong");
            assert_ne!(tr(UiLanguage::English, &key), "", "kunci '{key}' kosong");
            if key == en {
                assert!(
                    IDENTIK_DIIZINKAN.contains(&key.as_str()),
                    "kunci '{key}' belum diterjemahkan (padanan identik dengan Bahasa Indonesia)"
                );
            }
        }
    }
}
