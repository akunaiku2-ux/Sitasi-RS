use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};

use sitasirs_auditor::MergeSuggestion;
use sitasirs_core_model::{
    AppConfig, Attachment, Collection, DataLayout, Note, Reference, SmartFolder, Theme,
    VerificationStatus, generate_id, load_config, now_iso8601, save_config,
};
use sitasirs_net_lookup::LookupCredentials;
use sitasirs_storage::{LibraryDb, ListScope, attachment_disk_path};
use sitasirs_word_bridge_win::{ContextualHotkey, WordBridge};

use crate::i18n::tr;
use crate::msgs;
use crate::state::{
    EditForm, ListViewMode, NavSelection, PdfReaderState, PickerMode, PreviewKind, RightTab,
    SortCol, StatusFilter, ToolsModal, VerifyDialogState,
};
use crate::worker::{WorkerEvent, WorkerHandle, WorkerJob};
use crate::{filter_references_local, preview_bibtex_for, preview_ris_for};

mod events;
mod files;
mod lookup;
mod preview;
mod sync;
mod toast;
mod ui;

pub struct SitasiRsApp {
    pub(crate) data_root: PathBuf,
    pub(crate) is_portable: bool,
    pub(crate) layout: DataLayout,
    pub(crate) db: LibraryDb,
    pub(crate) cfg: AppConfig,
    pub(crate) applied_theme: Option<Theme>,
    pub(crate) worker: WorkerHandle,
    pub(crate) word_bridge: WordBridge,
    pub(crate) egui_ctx: egui::Context,
    pub(crate) hotkey_guard: Option<ContextualHotkey>,
    pub(crate) hotkey_rx: Receiver<()>,
    pub(crate) hotkey_tx: Sender<()>,
    pub(crate) hotkey_info: String,

    pub(crate) nav: NavSelection,
    pub(crate) collections: Vec<Collection>,
    pub(crate) smart_folders: Vec<SmartFolder>,
    pub(crate) tags: Vec<(String, String, i64)>,
    pub(crate) scope_refs: Vec<Reference>,
    pub(crate) visible_refs: Vec<Reference>,
    pub(crate) new_collection_name: String,
    pub(crate) filter_dirty: bool,

    pub(crate) search_query: String,
    pub(crate) status_filter: StatusFilter,
    pub(crate) sort_col: SortCol,
    pub(crate) sort_asc: bool,

    pub(crate) selected_id: Option<String>,
    pub(crate) selected_ref: Option<Reference>,
    pub(crate) checked_ids: BTreeSet<String>,

    pub(crate) right_tab: RightTab,
    pub(crate) preview_kind: PreviewKind,
    pub(crate) edit_form: EditForm,
    pub(crate) edit_form_for: Option<String>,
    pub(crate) preview_cache_key: String,
    pub(crate) preview_text: String,

    pub(crate) notes_cache: Vec<Note>,
    pub(crate) note_page_input: u32,
    pub(crate) note_quote_input: String,
    pub(crate) note_text_input: String,
    pub(crate) note_edit_id: Option<String>,

    pub(crate) quick_add_input: String,
    pub(crate) manual_add_open: bool,
    /// Permintaan konfirmasi sebelum draf formulir manual dibuang (audit `U-P3-11`).
    pub(crate) manual_cancel_confirm: bool,
    pub(crate) manual_form: EditForm,
    pub(crate) attach_pdf_path_input: String,

    pub(crate) pdf_reader: PdfReaderState,
    pub(crate) picker_open: bool,
    pub(crate) picker_query: String,
    pub(crate) picker_results: Vec<Reference>,
    pub(crate) picker_query_key: String,
    pub(crate) picker_selected: Vec<Reference>,
    pub(crate) picker_cursor: usize,
    pub(crate) picker_level_synced: bool,
    pub(crate) picker_mode: PickerMode,
    pub(crate) picker_locator: String,
    pub(crate) picker_prefix: String,
    pub(crate) picker_suffix: String,

    pub(crate) verify: VerifyDialogState,
    pub(crate) merger_open: bool,
    pub(crate) merger_sugs: Vec<MergeSuggestion>,
    pub(crate) tools: ToolsModal,
    pub(crate) settings_open: bool,
    pub(crate) settings_epoch: u32,
    pub(crate) settings_draft: AppConfig,
    pub(crate) status_message: String,
    /// Kapan `status_message` terakhir berubah (audit U-P2-03: pesan harus kedaluwarsa).
    pub(crate) status_message_at: std::time::Instant,
    /// Salinan pesan terakhir yang sudah dicatat waktunya.
    pub(crate) status_message_seen: String,
    /// Cache daftar baris panel tengah + revisi data (audit U-P1-02).
    pub(crate) rows_cache: Option<(
        crate::views_center::RowsCacheKey,
        std::sync::Arc<Vec<crate::views_center::RowData>>,
    )>,
    /// Dinaikkan setiap data tampilan berubah sehingga cache baris otomatis tidak valid.
    pub(crate) rows_revision: u64,

    pub(crate) show_left_panel: bool,
    pub(crate) show_right_panel: bool,
    pub(crate) list_view_mode: ListViewMode,
    pub(crate) sidebar_sec_library: bool,
    pub(crate) sidebar_sec_collections: bool,
    pub(crate) sidebar_sec_smart: bool,
    pub(crate) sidebar_sec_tags: bool,
    pub(crate) expanded_collection_ids: BTreeSet<String>,
    pub(crate) collection_counts: BTreeMap<String, usize>,
    pub(crate) total_active_count: usize,
    pub(crate) unfiled_count: usize,
    pub(crate) trash_count: usize,
    pub(crate) pdf_ref_ids: BTreeSet<String>,
    pub(crate) available_styles: Vec<(String, String)>,
    /// Kueri pencarian katalog CSL 10.876 gaya (audit `A-P3-01`).
    pub(crate) catalog_query: String,
    /// Hasil pencarian terakhir beserta kunci kuerinya agar tidak dihitung tiap frame.
    pub(crate) catalog_hits: Vec<sitasirs_csl_engine::CatalogEntry>,
    pub(crate) catalog_hits_key: String,
    pub(crate) sel_anchor: Option<usize>,
    pub(crate) pending_scroll_row: Option<usize>,
    pub(crate) focus_search_requested: bool,
    pub(crate) focus_quick_add_requested: bool,
    pub(crate) quick_add_dialog_open: bool,
    pub(crate) new_collection_dialog_open: bool,
    pub(crate) new_collection_parent: Option<String>,
    pub(crate) smart_folder_dialog_open: bool,
    pub(crate) smart_folder_name_input: String,
    pub(crate) smart_folder_preset_idx: usize,
    pub(crate) rename_collection_open: bool,
    pub(crate) rename_collection_id: Option<String>,
    pub(crate) rename_collection_input: String,
    pub(crate) delete_collection_confirm: Option<(String, String)>,
    pub(crate) empty_trash_confirm_open: bool,
    pub(crate) about_open: bool,
    pub(crate) shortcuts_open: bool,
    /// Command palette (`Ctrl+Shift+P`) — jalur "cari fitur" untuk 60+ aksi (audit `U-P3-07`).
    pub(crate) palette_open: bool,
    pub(crate) palette_query: String,
    pub(crate) palette_index: usize,
    /// Permintaan fokus ke kolom pencarian palette saat baru dibuka.
    pub(crate) focus_palette_requested: bool,
    pub(crate) quick_add_target_col: Option<String>,
    /// Permintaan Quick Add masih berjalan di worker (audit `U-P2-01`).
    ///
    /// Selama bernilai `true`, dialog **tetap terbuka**, kolom isian **tidak** dikosongkan, dan
    /// tombol utama diganti indikator putar + tombol Batal sehingga pengguna melihat prosesnya.
    pub(crate) quick_add_busy: bool,
    /// Galat Quick Add terakhir yang ditampilkan **di dalam dialog** (bukan hanya status bar).
    pub(crate) quick_add_error: Option<String>,
    pub(crate) pdf_import_queue: VecDeque<PathBuf>,
    pub(crate) pdf_analyze_in_flight: bool,
    /// Berapa berkas dari antrean impor PDF yang sudah selesai dianalisis pada batch ini
    /// (audit `U-P1-04`: progres harus terlihat sebagai angka, bukan hanya titik berwarna).
    pub(crate) pdf_import_done: usize,
    /// Apakah alasan jeda antrean impor sudah dilaporkan (audit `U-P2-12`).
    pub(crate) pdf_queue_pause_reported: bool,
    pub(crate) preview_layout_note: String,
    pub(crate) confirm_perm_delete_ids: Vec<String>,
    pub(crate) sync_rx: Option<Receiver<Result<String, String>>>,
    pub(crate) sync_in_flight: bool,
    pub(crate) toast: Option<(String, std::time::Instant)>,
    /// Antrean toast agar pesan beruntun tidak saling menimpa (audit U-P2-04).
    pub(crate) toast_queue: std::collections::VecDeque<String>,
    pub(crate) tray: crate::tray::TrayHandle,
    pub(crate) hidden_to_tray: bool,
    pub(crate) force_quit: bool,
    pub(crate) external_focus_flag: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
}

impl SitasiRsApp {
    /// Membuka aplikasi secara aman tanpa `panic!`: bila folder data tidak dapat ditulis
    /// (mis. diekstrak ke folder *read-only*), menawarkan pemilihan folder data lain lewat dialog OS.
    pub fn try_new(
        ctx: egui::Context,
        mut data_root: PathBuf,
        mut is_portable: bool,
    ) -> Result<Self, String> {
        let db = loop {
            let layout = DataLayout::new(&data_root);
            if let Err(e) = layout.ensure_initialized() {
                eprintln!("Peringatan: gagal inisialisasi folder data {data_root:?}: {e}");
                sitasirs_core_model::append_log(
                    &data_root,
                    "WARN",
                    "startup",
                    &format!("gagal inisialisasi folder data: {e}"),
                );
            }
            match LibraryDb::open(&data_root) {
                Ok(db) => break db,
                Err(err) => {
                    sitasirs_core_model::append_log(
                        &data_root,
                        "ERROR",
                        "startup",
                        &format!("gagal membuka basis data: {err}"),
                    );
                    let msg = format!(
                        "SitasiRS tidak dapat membuka basis data di:\n{}\n\nDetail: {err}\n\nPilih OK untuk menentukan folder data lain yang dapat ditulis, atau Cancel untuk keluar.",
                        data_root.display()
                    );
                    if crate::file_picker::supports_native_dialog()
                        && crate::file_picker::confirm_error_dialog(
                            "SitasiRS — Folder Data Tidak Dapat Dibuka",
                            &msg,
                        )
                    {
                        if let Some(alt_dir) =
                            crate::file_picker::pick_folder("Pilih Folder Data SitasiRS")
                        {
                            data_root = alt_dir;
                            is_portable = false;
                            continue;
                        }
                    }
                    return Err(format!(
                        "SitasiRS tidak dapat membuka basis data di {}: {err}",
                        data_root.display()
                    ));
                }
            }
        };
        let layout = DataLayout::new(&data_root);
        let (cfg, warn_cfg) = load_config(&data_root);
        if let Some(w) = &warn_cfg {
            sitasirs_core_model::append_log(&data_root, "WARN", "config", w);
        }
        sitasirs_core_model::append_log(
            &data_root,
            "INFO",
            "startup",
            &format!(
                "SitasiRS {} dimulai (portable={is_portable})",
                env!("CARGO_PKG_VERSION")
            ),
        );
        let (htx, hrx) = channel::<()>();

        // Kegagalan baca awal tidak boleh tampil sebagai pustaka kosong (audit A-P2-13).
        let scope_refs = match db.list_references(ListScope::All) {
            Ok(v) => v,
            Err(e) => {
                sitasirs_core_model::append_log(
                    &data_root,
                    "ERROR",
                    "startup",
                    &format!("Gagal memuat pustaka awal: {e}"),
                );
                return Err(format!("Gagal memuat pustaka awal: {e}"));
            }
        };
        let init_show_left = cfg.show_left_panel;
        let init_show_right = cfg.show_right_panel;
        let init_list_mode = if cfg.compact_table_view {
            ListViewMode::Table
        } else {
            ListViewMode::Cards
        };
        let mut app = Self {
            data_root: data_root.clone(),
            is_portable,
            layout,
            db,
            settings_draft: cfg.clone(),
            cfg,
            applied_theme: None,
            egui_ctx: ctx.clone(),
            worker: WorkerHandle::spawn(ctx, data_root.clone()),
            word_bridge: WordBridge::new(),
            hotkey_guard: None,
            hotkey_rx: hrx,
            hotkey_tx: htx,
            hotkey_info: String::new(),
            nav: NavSelection::All,
            collections: Vec::new(),
            smart_folders: Vec::new(),
            tags: Vec::new(),
            scope_refs,
            visible_refs: Vec::new(),
            new_collection_name: String::new(),
            filter_dirty: true,
            search_query: String::new(),
            status_filter: StatusFilter::All,
            sort_col: SortCol::Title,
            sort_asc: true,
            selected_id: None,
            selected_ref: None,
            checked_ids: BTreeSet::new(),
            right_tab: RightTab::Preview,
            preview_kind: PreviewKind::Bibliography,
            edit_form: EditForm::blank(),
            edit_form_for: None,
            preview_cache_key: String::new(),
            preview_text: String::new(),
            notes_cache: Vec::new(),
            note_page_input: 1,
            note_quote_input: String::new(),
            note_text_input: String::new(),
            note_edit_id: None,
            quick_add_input: String::new(),
            manual_add_open: false,
            manual_cancel_confirm: false,
            manual_form: EditForm::blank(),
            attach_pdf_path_input: String::new(),
            pdf_reader: PdfReaderState::empty(),
            picker_open: false,
            picker_query: String::new(),
            picker_results: Vec::new(),
            picker_query_key: String::new(),
            picker_selected: Vec::new(),
            picker_cursor: 0,
            picker_level_synced: false,
            picker_mode: PickerMode::Normal,
            picker_locator: String::new(),
            picker_prefix: String::new(),
            picker_suffix: String::new(),
            verify: VerifyDialogState::empty(),
            merger_open: false,
            merger_sugs: Vec::new(),
            tools: ToolsModal::empty(),
            settings_open: false,
            settings_epoch: 0,
            status_message: warn_cfg.unwrap_or_else(|| "SitasiRS siap digunakan.".to_string()),
            status_message_at: std::time::Instant::now(),
            status_message_seen: String::new(),
            rows_cache: None,
            rows_revision: 0,
            show_left_panel: init_show_left,
            show_right_panel: init_show_right,
            list_view_mode: init_list_mode,
            sidebar_sec_library: true,
            sidebar_sec_collections: true,
            sidebar_sec_smart: true,
            sidebar_sec_tags: true,
            expanded_collection_ids: BTreeSet::new(),
            collection_counts: BTreeMap::new(),
            total_active_count: 0,
            unfiled_count: 0,
            trash_count: 0,
            pdf_ref_ids: BTreeSet::new(),
            available_styles: Vec::new(),
            catalog_query: String::new(),
            catalog_hits: Vec::new(),
            catalog_hits_key: String::new(),
            sel_anchor: None,
            pending_scroll_row: None,
            focus_search_requested: false,
            focus_quick_add_requested: false,
            quick_add_dialog_open: false,
            new_collection_dialog_open: false,
            new_collection_parent: None,
            smart_folder_dialog_open: false,
            smart_folder_name_input: String::new(),
            smart_folder_preset_idx: 0,
            rename_collection_open: false,
            rename_collection_id: None,
            rename_collection_input: String::new(),
            delete_collection_confirm: None,
            empty_trash_confirm_open: false,
            about_open: false,
            shortcuts_open: false,
            palette_open: false,
            palette_query: String::new(),
            palette_index: 0,
            focus_palette_requested: false,
            quick_add_target_col: None,
            quick_add_busy: false,
            quick_add_error: None,
            pdf_import_queue: VecDeque::new(),
            pdf_analyze_in_flight: false,
            pdf_import_done: 0,
            pdf_queue_pause_reported: false,
            preview_layout_note: String::new(),
            confirm_perm_delete_ids: Vec::new(),
            sync_rx: None,
            sync_in_flight: false,
            toast: None,
            toast_queue: std::collections::VecDeque::new(),
            tray: crate::tray::TrayHandle::new(),
            hidden_to_tray: false,
            force_quit: false,
            external_focus_flag: None,
        };
        app.rebind_hotkey();
        app.refresh_library_view();
        Ok(app)
    }

    pub fn new(ctx: egui::Context, data_root: PathBuf, is_portable: bool) -> Self {
        Self::try_new(ctx, data_root, is_portable).expect("gagal membuka SitasiRS")
    }

    pub(crate) fn rebind_hotkey(&mut self) {
        self.hotkey_guard = None;
        let preset = self.cfg.word_hotkey;
        let tx_cb = self.hotkey_tx.clone();
        let ctx_cb = self.egui_ctx.clone();
        match ContextualHotkey::start(preset, move || {
            let _ = tx_cb.send(());
            ctx_cb.request_repaint();
        }) {
            Ok(guard) => {
                self.hotkey_guard = Some(guard);
                self.hotkey_info = format!(
                    "{} aktif saat dokumen Microsoft Word dibuka.",
                    preset.label()
                );
            }
            Err(msg) => {
                self.hotkey_info = msg;
            }
        }
    }

    pub(crate) fn lookup_creds(&self) -> LookupCredentials {
        LookupCredentials {
            polite_pool_email: self.cfg.polite_pool_email.clone(),
            openalex_api_key: self.cfg.openalex_api_key.clone(),
            semantic_scholar_api_key: self.cfg.semantic_scholar_api_key.clone(),
        }
    }

    /// Menjalankan pembacaan yang boleh gagal tanpa menutupi kerusakan basis data.
    ///
    /// Sebelumnya seluruh angka sidebar diambil lewat `unwrap_or_default()` sehingga pustaka
    /// yang rusak tampil sebagai "0 referensi" (audit `A-P2-13`). Sekarang galat dilaporkan ke
    /// bilah status sementara nilai terakhir yang diketahui tetap dipakai.
    fn ambil_atau_lapor<T, E: std::fmt::Display>(
        &mut self,
        prefix: &str,
        hasil: Result<T, E>,
    ) -> Option<T> {
        match hasil {
            Ok(v) => Some(v),
            Err(e) => {
                self.status_message = format!("{} {e}", tr(self.cfg.language, prefix));
                self.status_message_at = std::time::Instant::now();
                None
            }
        }
    }

    pub(crate) fn refresh_sidebar(&mut self) {
        let koleksi = self.db.list_collections();
        if let Some(c) = self.ambil_atau_lapor("Gagal memuat koleksi:", koleksi) {
            self.collections = c;
        }
        let pintar = self.db.list_smart_folders();
        if let Some(c) = self.ambil_atau_lapor("Gagal memuat Smart Folder:", pintar) {
            self.smart_folders = c;
        }
        let tag = self.db.list_tags();
        if let Some(c) = self.ambil_atau_lapor("Gagal memuat tag:", tag) {
            self.tags = c;
        }
        // Satu baca agregat untuk seluruh angka sidebar (audit A-P2-01).
        let angka = self.db.sidebar_counts();
        if let Some(counts) = self.ambil_atau_lapor("Gagal membaca statistik pustaka:", angka) {
            self.total_active_count = counts.active_total;
            self.unfiled_count = counts.unfiled;
            self.trash_count = counts.trash;
            self.collection_counts = counts.recursive;
        }

        self.pdf_ref_ids = self
            .db
            .all_attachments()
            .map(|atts| {
                atts.into_iter()
                    .filter(|a| {
                        a.kind == "pdf" || a.relative_path.to_ascii_lowercase().ends_with(".pdf")
                    })
                    .map(|a| a.reference_id)
                    .collect()
            })
            .unwrap_or_default();

        self.available_styles =
            sitasirs_csl_engine::list_available_styles(Some(&self.layout.csl_styles_dir()))
                .into_iter()
                .map(|s| (s.id, s.label))
                .collect();
    }

    pub(crate) fn reload_scope_refs(&mut self) {
        let res = match &self.nav {
            NavSelection::All => self.db.list_references(ListScope::All),
            NavSelection::Collection(cid) => self.db.list_references(ListScope::Collection {
                collection_id: cid.clone(),
                include_subfolders: true,
            }),
            NavSelection::Unfiled => self.db.list_references(ListScope::Unfiled),
            NavSelection::Recent => self.db.list_references(ListScope::RecentlyAdded),
            NavSelection::Trash => self.db.list_references(ListScope::Trash),
            NavSelection::Tag(t) => self.db.list_by_tag(t),
            NavSelection::Retractions => self.db.list_references(ListScope::All).map(|mut v| {
                v.retain(|r| r.retraction_status != sitasirs_core_model::RetractionStatus::None);
                v
            }),
            NavSelection::Smart(sid) => {
                if let Some(sf) = self.smart_folders.iter().find(|s| &s.id == sid) {
                    self.db.evaluate_smart_folder(sf)
                } else {
                    Ok(Vec::new())
                }
            }
        };
        match res {
            Ok(mut list) => {
                if !matches!(self.nav, NavSelection::Trash) {
                    list.retain(|r| !r.is_trashed);
                }
                self.scope_refs = list;
            }
            Err(e) => {
                self.status_message = format!(
                    "{} {e}",
                    tr(self.cfg.language, "Gagal memuat daftar referensi:")
                );
            }
        }
        self.filter_dirty = true;
    }

    pub(crate) fn recompute_visible(&mut self) {
        self.rows_revision = self.rows_revision.wrapping_add(1);
        let mut items = filter_references_local(&self.scope_refs, &self.search_query);
        let wanted_verif = match self.status_filter {
            StatusFilter::All => None,
            StatusFilter::Verified => Some(VerificationStatus::Verified),
            StatusFilter::NeedsReview => Some(VerificationStatus::NeedsReview),
            StatusFilter::Unresolved => Some(VerificationStatus::Unresolved),
        };
        if let Some(wv) = wanted_verif {
            items.retain(|r| r.verification_status == wv);
        }
        match self.sort_col {
            SortCol::Title => {
                items.sort_by_key(|a| a.title.to_lowercase());
            }
            SortCol::Authors => {
                items.sort_by_key(|r| crate::authors_short_text(r).to_lowercase());
            }
            SortCol::Journal => {
                items.sort_by_key(|r| r.container_title.to_lowercase());
            }
            SortCol::Year => {
                items.sort_by_key(|r| (r.year.unwrap_or(0), r.title.to_lowercase()));
            }
            SortCol::Citekey => {
                items.sort_by_key(|a| a.citekey.to_lowercase());
            }
        }
        if !self.sort_asc {
            items.reverse();
        }
        self.visible_refs = items;
        self.filter_dirty = false;

        let visible_ids: Vec<String> = self.visible_refs.iter().map(|r| r.id.clone()).collect();
        let (next_checked, next_primary) = crate::logic::reconcile_checked_primary(
            &visible_ids,
            &self.checked_ids,
            self.selected_id.as_deref(),
        );
        self.checked_ids = next_checked;
        if self.selected_id != next_primary {
            self.select_reference(next_primary);
        }
    }

    /// Apakah ada pekerjaan panjang yang perlu indikator progres (audit `U-P1-04`).
    pub(crate) fn ada_pekerjaan_panjang(&self) -> bool {
        let total_pdf = self.pdf_import_done
            + self.pdf_import_queue.len()
            + usize::from(self.pdf_analyze_in_flight);
        total_pdf > 0 || self.worker.pending > 0 || self.sync_in_flight
    }

    pub(crate) fn refresh_library_view(&mut self) {
        self.refresh_sidebar();
        self.reload_scope_refs();
        self.recompute_visible();
        if let Some(id) = &self.selected_id {
            self.selected_ref = self.db.get_reference(id).ok().flatten();
        }
    }

    pub(crate) fn select_reference(&mut self, id: Option<String>) {
        let changed = self.selected_id != id;
        self.selected_id = id.clone();
        self.selected_ref = match &id {
            Some(rid) => self.db.get_reference(rid).ok().flatten(),
            None => None,
        };
        if changed || self.edit_form_for.as_ref() != id.as_ref() {
            if let Some(r) = &self.selected_ref {
                self.edit_form = EditForm::from_reference(r);
            } else {
                self.edit_form = EditForm::blank();
            }
            self.edit_form_for = id.clone();
            self.reload_notes();
        }
        self.preview_cache_key.clear();
    }

    pub(crate) fn reload_notes(&mut self) {
        if let Some(rid) = &self.selected_id {
            self.notes_cache = self.db.notes_for(rid).unwrap_or_default();
        } else {
            self.notes_cache.clear();
        }
    }

    pub(crate) fn target_collection_for_insert(&self) -> Option<String> {
        if let NavSelection::Collection(cid) = &self.nav {
            Some(cid.clone())
        } else {
            None
        }
    }

    pub(crate) fn save_edit_form_for_selected(&mut self) {
        let Some(base) = self.selected_ref.clone() else {
            self.status_message =
                tr(self.cfg.language, "Tidak ada referensi terpilih.").to_string();
            return;
        };
        let mut updated = self.edit_form.apply_to(&base);
        updated.tags = self.edit_form.tags_vec();
        let tags = updated.tags.clone();
        let id = updated.id.clone();
        match self.db.save_reference(&mut updated) {
            Ok(()) => {
                if let Err(e) = self.db.set_reference_tags(&id, &tags) {
                    self.status_message =
                        msgs::tag_gagal_diperbarui(self.cfg.language, &e.to_string());
                } else {
                    self.status_message = format!(
                        "{} '{}'.",
                        tr(self.cfg.language, "Perubahan disimpan:"),
                        updated.title
                    );
                }
                if self.cfg.auto_rename_pdf {
                    let (renamed, errs) = self.rename_attachments_for(&updated);
                    if renamed > 0 {
                        self.status_message
                            .push_str(&msgs::pdf_dinamai_ulang(self.cfg.language, renamed));
                    }
                    if let Some(first_err) = errs.first() {
                        self.status_message.push_str(&format!(" ({first_err})"));
                    }
                }
                self.refresh_library_view();
                self.select_reference(Some(id));
                self.trigger_auto_sync(false);
            }
            Err(e) => {
                self.status_message = format!(
                    "{} {e}",
                    tr(self.cfg.language, "Gagal menyimpan perubahan:")
                );
            }
        }
        self.preview_cache_key.clear();
    }

    pub(crate) fn save_manual_form(&mut self) {
        if self.manual_form.title.trim().is_empty() && self.manual_form.doi.trim().is_empty() {
            self.status_message = tr(
                self.cfg.language,
                "Isi minimal Judul atau DOI sebelum menyimpan.",
            )
            .to_string();
            return;
        }
        let target_cid = self.target_collection_for_insert();
        let mut r = self.manual_form.apply_to(&Reference::default());
        r.tags = self.manual_form.tags_vec();
        let tags = r.tags.clone();
        match self.db.save_reference(&mut r) {
            Ok(()) => {
                if let Err(e) = self.db.set_reference_tags(&r.id, &tags) {
                    self.status_message =
                        msgs::tag_gagal_disimpan(self.cfg.language, &e.to_string());
                }
                if let Some(cid) = &target_cid {
                    if let Err(e) = self
                        .db
                        .add_to_collections(std::slice::from_ref(&r.id), std::slice::from_ref(cid))
                    {
                        self.status_message =
                            msgs::koleksi_gagal_disimpan(self.cfg.language, &e.to_string());
                    }
                }
                let rid = r.id.clone();
                self.manual_add_open = false;
                self.manual_form = EditForm::blank();
                self.show_toast(format!(
                    "{} '{}'.",
                    tr(self.cfg.language, "Referensi berhasil ditambahkan:"),
                    r.title,
                ));
                self.reveal_added_item(&rid, target_cid);
                self.trigger_auto_sync(false);
            }
            Err(e) => {
                self.status_message = format!(
                    "{} {e}",
                    tr(self.cfg.language, "Gagal menambah referensi manual:")
                );
            }
        }
    }

    pub(crate) fn save_verify_result(&mut self) {
        let mut merged = self.verify.build_merged();
        if self.verify.is_new_item {
            // Item baru (mis. dari Impor PDF atau pencarian judul): bila DOI sudah ada di pustaka,
            // perkaya item yang sudah ada alih-alih membuat baris duplikat baru.
            let existing = if merged.doi.trim().is_empty() {
                None
            } else {
                self.db
                    .list_by_exact_doi(merged.doi.trim())
                    .ok()
                    .and_then(|v| v.into_iter().next())
            };
            if let Some(ex) = existing {
                merged.id = ex.id;
                merged.created_at = ex.created_at;
                for t in &ex.tags {
                    if !merged.tags.contains(t) {
                        merged.tags.push(t.clone());
                    }
                }
            }
        } else {
            merged.id = self.verify.left_local.id.clone();
            merged.created_at = self.verify.left_local.created_at.clone();
            merged.tags = self.verify.left_local.tags.clone();
        }
        let tags = merged.tags.clone();
        match self.db.save_reference(&mut merged) {
            Ok(()) => {
                let mut msg = format!("Metadata '{}' disimpan & diverifikasi.", merged.title);
                if let Err(e) = self.db.set_reference_tags(&merged.id, &tags) {
                    msg.push_str(&format!(" (Tag gagal disimpan: {e})"));
                }
                let target_cid = self
                    .quick_add_target_col
                    .take()
                    .or_else(|| self.target_collection_for_insert());
                if let Some(cid) = &target_cid {
                    if let Err(e) = self.db.add_to_collections(
                        std::slice::from_ref(&merged.id),
                        std::slice::from_ref(cid),
                    ) {
                        msg.push_str(&format!(" (Gagal masuk koleksi: {e})"));
                    }
                }
                if self.verify.attach_pdf_after {
                    if let Some(src) = &self.verify.source_pdf {
                        let pages = if self.verify.page_count > 0 {
                            Some(self.verify.page_count)
                        } else {
                            None
                        };
                        match self.db.attach_pdf_from_disk(
                            &merged.id,
                            src,
                            self.cfg.pdf_subfolder_by_year,
                            pages,
                            self.verify.is_scanned,
                        ) {
                            Ok(att) => {
                                let mut shown_att = att;
                                if self.cfg.auto_rename_pdf {
                                    if let Ok(Some(renamed_att)) =
                                        self.rename_pdf_attachment(&shown_att, &merged)
                                    {
                                        shown_att = renamed_att;
                                    }
                                }
                                msg.push_str(&format!(
                                    " PDF dilampirkan: {}.",
                                    shown_att.original_filename
                                ));
                            }
                            Err(e) => {
                                msg.push_str(&format!(" (PDF gagal ditautkan: {e})"));
                            }
                        }
                    }
                }
                let rid = merged.id.clone();
                self.verify.open = false;
                self.verify.pdf_tex = None;
                self.preview_cache_key.clear();
                self.show_toast(msg);
                self.reveal_added_item(&rid, target_cid);
                self.trigger_auto_sync(false);
            }
            Err(e) => {
                self.status_message = format!(
                    "{} {e}",
                    tr(self.cfg.language, "Gagal menyimpan hasil verifikasi:")
                );
            }
        }
    }

    pub(crate) fn attach_pdf_to_selected(&mut self, pdf_path: &Path) {
        let Some(r) = self.selected_ref.clone() else {
            self.status_message =
                "Pilih referensi terlebih dahulu sebelum melampirkan PDF.".to_string();
            return;
        };
        let p_str = pdf_path.to_string_lossy().to_string();
        match self.db.attach_pdf_from_disk(
            &r.id,
            pdf_path,
            self.cfg.pdf_subfolder_by_year,
            None,
            false,
        ) {
            Ok(att) => {
                let mut final_att = att;
                let mut rename_err_note = String::new();
                if self.cfg.auto_rename_pdf {
                    match self.rename_pdf_attachment(&final_att, &r) {
                        Ok(Some(renamed_att)) => final_att = renamed_att,
                        Ok(None) => {}
                        Err(e) => {
                            rename_err_note = format!(" (Catatan rename PDF: {e})");
                        }
                    }
                }
                let mut msg = format!(
                    "PDF '{}' dilampirkan ke '{}'.{rename_err_note}",
                    final_att.original_filename, r.title
                );
                self.attach_pdf_path_input.clear();
                self.refresh_library_view();
                if let Ok(path_disk) = attachment_disk_path(&self.layout, &final_att) {
                    if let Err(e) = self.pdf_reader.open_file(&path_disk, &r.title) {
                        msg.push_str(&format!(" (Gagal membuka PDF: {e})"));
                    }
                }
                self.show_toast(msg);
            }
            Err(e) => {
                self.status_message = format!(
                    "{} '{p_str}': {e}",
                    tr(self.cfg.language, "Gagal melampirkan PDF dari:")
                );
            }
        }
    }

    pub(crate) fn open_pdf_for_selected(&mut self) {
        let Some(r) = self.selected_ref.clone() else {
            self.status_message = tr(
                self.cfg.language,
                "Pilih referensi yang memiliki PDF terlebih dahulu.",
            )
            .to_string();
            return;
        };
        let atts = self.db.attachments_for(&r.id).unwrap_or_default();
        let first_pdf = atts
            .iter()
            .find(|a| a.kind == "pdf" || a.relative_path.ends_with(".pdf"));
        if let Some(att) = first_pdf {
            match attachment_disk_path(&self.layout, att) {
                Ok(path_disk) => match self.pdf_reader.open_file(&path_disk, &r.title) {
                    Ok(()) => {
                        self.note_page_input = self.pdf_reader.current_page_1;
                        self.status_message =
                            msgs::buka_pdf(self.cfg.language, &r.title, self.pdf_reader.page_count);
                    }
                    Err(e) => {
                        self.status_message = e;
                    }
                },
                Err(e) => {
                    self.status_message =
                        format!("{} {e}", tr(self.cfg.language, "Path PDF tidak valid:"))
                }
            }
        } else if !self.attach_pdf_path_input.trim().is_empty() {
            let p = PathBuf::from(self.attach_pdf_path_input.trim());
            self.attach_pdf_to_selected(&p);
        } else {
            self.status_message =
                "Referensi ini belum memiliki lampiran PDF. Gunakan tombol 'Impor PDF' di toolbar atau lampirkan lewat tab Detail & Edit."
                    .to_string();
        }
    }

    pub(crate) fn save_current_note(&mut self) {
        let Some(rid) = self.selected_id.clone() else {
            self.status_message =
                tr(self.cfg.language, "Pilih referensi untuk menulis catatan.").to_string();
            return;
        };
        if self.note_text_input.trim().is_empty() && self.note_quote_input.trim().is_empty() {
            self.status_message =
                "Tuliskan isi catatan atau kutipan sebelum menyimpan.".to_string();
            return;
        }
        let now = now_iso8601();
        let existing = self
            .note_edit_id
            .as_ref()
            .and_then(|nid| self.notes_cache.iter().find(|n| &n.id == nid).cloned());
        let (id, created_at) = match existing {
            Some(n) => (n.id, n.created_at),
            None => (generate_id(), now.clone()),
        };
        let note = Note {
            id,
            reference_id: rid,
            page_number: if self.note_page_input > 0 {
                Some(self.note_page_input)
            } else {
                None
            },
            quoted_text: if self.note_quote_input.trim().is_empty() {
                None
            } else {
                Some(self.note_quote_input.trim().to_string())
            },
            content_md: self.note_text_input.trim().to_string(),
            color: "#F5D76E".to_string(),
            created_at,
            updated_at: now,
        };
        let res = if self.note_edit_id.is_some() {
            self.db.update_note(&note)
        } else {
            self.db.add_note(&note)
        };
        match res {
            Ok(()) => {
                self.note_edit_id = None;
                self.note_text_input.clear();
                self.note_quote_input.clear();
                self.status_message =
                    tr(self.cfg.language, "Catatan halaman disimpan.").to_string();
                self.reload_notes();
                self.refresh_library_view();
            }
            Err(e) => {
                self.status_message =
                    format!("{} {e}", tr(self.cfg.language, "Gagal menyimpan catatan:"));
            }
        }
    }

    pub(crate) fn start_edit_note(&mut self, n: &Note) {
        self.note_edit_id = Some(n.id.clone());
        self.note_page_input = n.page_number.unwrap_or(1);
        self.note_quote_input = n.quoted_text.clone().unwrap_or_default();
        self.note_text_input = n.content_md.clone();
    }

    pub(crate) fn delete_note_by_id(&mut self, note_id: &str) {
        match self.db.delete_note(note_id) {
            Ok(()) => {
                if self.note_edit_id.as_deref() == Some(note_id) {
                    self.note_edit_id = None;
                    self.note_text_input.clear();
                    self.note_quote_input.clear();
                }
                self.status_message = tr(self.cfg.language, "Catatan dihapus.").to_string();
                self.reload_notes();
            }
            Err(e) => {
                self.status_message =
                    format!("{} {e}", tr(self.cfg.language, "Gagal menghapus catatan:"))
            }
        }
    }

    pub(crate) fn open_quick_picker(&mut self) {
        self.picker_open = true;
        self.picker_cursor = 0;
        self.picker_query_key = "\u{0}".to_string();
    }

    pub(crate) fn note_quote_with_citation(
        &self,
        n: &sitasirs_core_model::Note,
    ) -> Result<String, String> {
        let reference = if let Some(r) = self
            .selected_ref
            .as_ref()
            .filter(|r| r.id == n.reference_id)
            .cloned()
        {
            r
        } else {
            match self.db.get_reference(&n.reference_id) {
                Ok(Some(r)) => r,
                Ok(None) => {
                    return Err(tr(
                        self.cfg.language,
                        "Referensi pemilik catatan tidak ditemukan di pustaka lokal.",
                    )
                    .to_string());
                }
                Err(e) => {
                    return Err(format!(
                        "{} {e}",
                        tr(self.cfg.language, "Gagal membaca referensi dari SQLite:")
                    ));
                }
            }
        };

        let quote = n
            .quoted_text
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let body = n.content_md.trim();
        let text_to_quote = match quote {
            Some(q) => q,
            None if !body.is_empty() => body,
            None => {
                return Err(tr(
                    self.cfg.language,
                    "Catatan ini belum memiliki teks kutipan maupun isi.",
                )
                .to_string());
            }
        };

        let custom_dir = self.layout.csl_styles_dir();
        let engine = sitasirs_csl_engine::CslEngine::load(
            &self.cfg.csl_style_id,
            Some(custom_dir.as_path()),
            &self.cfg.csl_locale,
        )
        .map_err(|e| {
            format!(
                "{} '{}': {e}",
                tr(self.cfg.language, "Gagal memuat gaya sitasi:"),
                self.cfg.csl_style_id
            )
        })?;

        let mut ci = sitasirs_csl_engine::CitationInput::new(&reference);
        ci.options.locator = n.page_number.map(|p| p.to_string());
        ci.options.locator_label = n.page_number.map(|_| "page".to_string());
        let formatted = engine
            .format_citation(std::slice::from_ref(&ci))
            .map_err(|e| {
                format!(
                    "{} {e}",
                    tr(self.cfg.language, "Gagal merender sitasi CSL:")
                )
            })?;
        Ok(format!("\"{text_to_quote}\" {}", formatted.plain))
    }

    pub(crate) fn refresh_picker_results(&mut self) {
        if self.picker_query_key == self.picker_query {
            return;
        }
        self.picker_query_key = self.picker_query.clone();
        let q = self.picker_query.trim();
        if q.is_empty() {
            match self.db.list_references(ListScope::All) {
                Ok(mut items) => {
                    items.truncate(300);
                    self.picker_results = items;
                }
                Err(e) => {
                    self.picker_results.clear();
                    self.status_message =
                        format!("{} {e}", tr(self.cfg.language, "Gagal memuat referensi:"));
                    self.status_message_at = std::time::Instant::now();
                }
            }
        } else {
            let via_db = self.db.search(q, 200);
            self.picker_results = match via_db {
                Ok(list) if !list.is_empty() => list,
                Ok(_) => match self.db.list_references(ListScope::All) {
                    Ok(all) => filter_references_local(&all, q),
                    Err(e) => {
                        self.status_message =
                            format!("{} {e}", tr(self.cfg.language, "Gagal memuat referensi:"));
                        self.status_message_at = std::time::Instant::now();
                        Vec::new()
                    }
                },
                Err(e) => {
                    // Galat pencarian tidak lagi disamarkan menjadi "tidak ada hasil".
                    self.status_message =
                        format!("{} {e}", tr(self.cfg.language, "Pencarian gagal:"));
                    self.status_message_at = std::time::Instant::now();
                    Vec::new()
                }
            };
        }
    }

    pub(crate) fn open_verify_for_selected(&mut self) {
        let Some(r) = self.selected_ref.clone() else {
            self.status_message =
                "Pilih referensi yang ingin diverifikasi metadata-nya.".to_string();
            return;
        };
        self.verify.left_local = r.clone();
        self.verify.right_cand = r;
        self.verify.candidates.clear();
        self.verify.cand_index = 0;
        self.verify.source_pdf = None;
        self.verify.pdf_tex = None;
        self.verify.tex_attempted = true;
        self.verify.attach_pdf_after = false;
        self.verify.is_new_item = false;
        self.verify.page_count = 0;
        self.verify.is_scanned = false;
        self.verify.open = true;
        self.verify.note = "Mengambil kandidat metadata dari sumber online...".to_string();
        self.worker.submit(WorkerJob::VerifyOnline {
            reference: self.verify.left_local.clone(),
            creds: self.lookup_creds(),
            max_http_response_mb: self.cfg.max_http_response_mb,
            http_timeout_seconds: self.cfg.http_timeout_seconds,
        });
    }

    /// Mengirim permintaan metadata ke worker **tanpa** menutup dialog (audit `U-P2-01`).
    ///
    /// Perilaku lama menghapus isian dan menutup dialog segera setelah mengirim job, sehingga
    /// kegagalan jaringan 2–30 detik kemudian hanya terlihat sebagai toast yang mudah terlewat dan
    /// pengguna harus mengetik ulang. Sekarang dialog tetap terbuka dengan status "Mencari…" dan
    /// pesan galat tampil di dalamnya; dialog baru ditutup ketika hasilnya sukses.
    pub(crate) fn submit_quick_add(&mut self) {
        let q = self.quick_add_input.trim().to_string();
        if q.is_empty() {
            let pesan = tr(self.cfg.language, "Isi DOI/PMID/ISBN/URL atau judul dulu.");
            self.quick_add_error = Some(pesan.to_string());
            self.status_message =
                tr(self.cfg.language, "Ketik DOI, PMID, ISBN, arXiv ID, atau judul di kolom 'Tambah DOI/PMID/ISBN/URL' lalu tekan Tambah.")
                    .to_string();
            return;
        }
        if self.quick_add_busy {
            return;
        }
        self.quick_add_busy = true;
        self.quick_add_error = None;
        if self.quick_add_target_col.is_none() {
            self.quick_add_target_col = self.target_collection_for_insert();
        }
        self.status_message = msgs::ambil_metadata(self.cfg.language, &q);
        self.worker.submit(WorkerJob::LookupAdd {
            query: q,
            creds: self.lookup_creds(),
            download_oa: false,
            max_pdf_mb: self.cfg.max_pdf_download_mb,
            data_root: self.data_root.clone(),
            max_http_response_mb: self.cfg.max_http_response_mb,
            http_timeout_seconds: self.cfg.http_timeout_seconds,
        });
    }

    pub(crate) fn submit_pdf_import(&mut self, path: PathBuf) {
        self.pdf_analyze_in_flight = true;
        self.status_message = msgs::analisis_pdf(self.cfg.language, &path.display().to_string());
        self.worker.submit(WorkerJob::AnalyzePdf {
            path,
            creds: self.lookup_creds(),
            max_http_response_mb: self.cfg.max_http_response_mb,
            http_timeout_seconds: self.cfg.http_timeout_seconds,
        });
    }

    pub(crate) fn load_duplicates_into_merger(&mut self) {
        match sitasirs_auditor::preview_duplicate_merges(&self.db) {
            Ok(sugs) => {
                self.merger_sugs = sugs;
                self.merger_open = true;
                if self.merger_sugs.is_empty() {
                    self.status_message =
                        "Tidak ada pasangan duplikat yang ditemukan di pustaka.".to_string();
                } else {
                    self.status_message =
                        msgs::duplikat_ditemukan(self.cfg.language, self.merger_sugs.len());
                }
            }
            Err(e) => {
                self.status_message =
                    format!("{} {e}", tr(self.cfg.language, "Gagal memindai duplikat:"));
            }
        }
    }

    pub(crate) fn save_settings_draft(&mut self) {
        let preset_changed = self.cfg.word_hotkey != self.settings_draft.word_hotkey;
        let autostart_changed =
            self.cfg.auto_start_with_windows != self.settings_draft.auto_start_with_windows;
        let keep_table = self.cfg.compact_table_view;
        let keep_left = self.cfg.show_left_panel;
        let keep_right = self.cfg.show_right_panel;
        self.cfg = self.settings_draft.clone();
        self.cfg.compact_table_view = keep_table;
        self.cfg.show_left_panel = keep_left;
        self.cfg.show_right_panel = keep_right;
        match save_config(&self.data_root, &self.cfg) {
            Ok(()) => {
                self.settings_open = false;
                self.applied_theme = None;
                self.preview_cache_key.clear();
                if preset_changed {
                    self.rebind_hotkey();
                }
                if autostart_changed {
                    // Preferensi "mulai saat Windows menyala" benar-benar didaftarkan
                    // (audit A-P3-02), bukan sekadar disimpan di config.
                    match crate::autostart::terapkan(self.cfg.auto_start_with_windows) {
                        Ok(()) => {}
                        Err(e) => {
                            sitasirs_core_model::append_log(
                                &self.data_root,
                                "WARN",
                                "autostart",
                                &e,
                            );
                            self.status_message =
                                format!("{} {e}", tr(self.cfg.language, "Autostart gagal:"));
                        }
                    }
                }
                let lang = self.cfg.language;
                self.show_toast(crate::i18n::tr(lang, "Pengaturan disimpan").to_string());
                self.trigger_auto_sync(false);
            }
            Err(e) => {
                self.status_message = format!(
                    "{} {e}",
                    tr(self.cfg.language, "Gagal menyimpan pengaturan:")
                );
            }
        }
    }

    /// Keluar sepenuhnya dari aplikasi (melewati opsi sembunyikan ke baki sistem) dengan bersih.
    pub(crate) fn request_quit(&mut self, ctx: &egui::Context) {
        self.force_quit = true;
        self.tray.remove_tray_icon();
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    /// Memunculkan kembali jendela utama bila sebelumnya disembunyikan ke baki sistem.
    pub(crate) fn restore_from_tray(&mut self, ctx: &egui::Context) {
        self.hidden_to_tray = false;
        self.tray.remove_tray_icon();
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        ctx.request_repaint();
    }

    /// Menyembunyikan jendela ke baki sistem Windows (jika ikon baki terpasang), atau jika ikon
    /// baki tidak tersedia maka jendela diminimalkan ke taskbar agar selalu bisa dipulihkan.
    pub(crate) fn hide_to_tray(&mut self, ctx: &egui::Context) {
        if self.tray.ensure_tray_icon(ctx, self.cfg.language) {
            self.hidden_to_tray = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
            ctx.request_repaint();
        } else {
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
            let msg = crate::i18n::tr(
                self.cfg.language,
                "Baki sistem tidak tersedia di perangkat ini — jendela diminimalkan.",
            );
            self.status_message = msg.to_string();
        }
    }
}

impl eframe::App for SitasiRsApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.ui_contents(ui);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.tray.shutdown();
        let _ = self.db.checkpoint_wal();
        sitasirs_core_model::append_log(&self.data_root, "INFO", "shutdown", "SitasiRS ditutup.");
    }
}
