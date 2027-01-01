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

    pub(crate) fn preview_kind_label(&self) -> &'static str {
        match self.preview_kind {
            PreviewKind::Citation => "Sitasi (in-text)",
            PreviewKind::Bibliography => "Daftar Pustaka",
            PreviewKind::BibTeX => "BibTeX",
            PreviewKind::Ris => "RIS",
        }
    }

    pub(crate) fn rebuild_preview_cache(&mut self, reference: &Reference) {
        let engine_style = self.cfg.csl_style_id.clone();
        let locale = self.cfg.csl_locale.clone();
        let key = format!(
            "{}|{}|{}|{}|{}|doi_url={}|lang={:?}",
            reference.id,
            reference.updated_at,
            engine_style,
            locale,
            self.preview_kind_label(),
            self.cfg.doi_as_url,
            self.cfg.language
        );
        if self.preview_cache_key == key {
            return;
        }
        self.preview_cache_key = key;
        self.preview_layout_note.clear();
        let custom_dir = self.layout.csl_styles_dir();
        let text = match self.preview_kind {
            PreviewKind::BibTeX => preview_bibtex_for(reference),
            PreviewKind::Ris => preview_ris_for(reference),
            PreviewKind::Citation => {
                match sitasirs_csl_engine::CslEngine::load(
                    &engine_style,
                    Some(custom_dir.as_path()),
                    &locale,
                ) {
                    Ok(engine) => match engine.format_single_in_text(reference) {
                        Ok(t) => t.plain,
                        Err(e) => {
                            format!("{} {e}", tr(self.cfg.language, "Gagal memformat sitasi:"))
                        }
                    },
                    Err(e) => format!(
                        "{} '{engine_style}': {e}",
                        tr(self.cfg.language, "Gagal memuat gaya CSL:")
                    ),
                }
            }
            PreviewKind::Bibliography => {
                match sitasirs_csl_engine::CslEngine::load(
                    &engine_style,
                    Some(custom_dir.as_path()),
                    &locale,
                ) {
                    Ok(engine) => match engine.format_bibliography(std::slice::from_ref(reference))
                    {
                        Ok(b) => {
                            self.preview_layout_note = format!(
                                "{} {engine_style}. {}",
                                tr(self.cfg.language, "Gaya sitasi aktif:"),
                                tr(
                                    self.cfg.language,
                                    "Salin sitasi ke dokumen untuk mendapatkan format paragraf lengkap."
                                )
                            );
                            b.plain_text()
                        }
                        Err(e) => format!(
                            "{} {e}",
                            tr(self.cfg.language, "Gagal memformat daftar pustaka:")
                        ),
                    },
                    Err(e) => format!(
                        "{} '{engine_style}': {e}",
                        tr(self.cfg.language, "Gagal memuat gaya CSL:")
                    ),
                }
            }
        };
        self.preview_text = if matches!(
            self.preview_kind,
            PreviewKind::Citation | PreviewKind::Bibliography
        ) {
            crate::logic::format_doi_display(&text, self.cfg.doi_as_url)
        } else {
            text
        };
    }

    pub(crate) fn handle_worker_events(&mut self) {
        let mut batch = Vec::new();
        while let Ok(ev) = self.worker.rx.try_recv() {
            batch.push(ev);
        }
        for ev in batch {
            self.worker.pending = self.worker.pending.saturating_sub(1);
            match ev {
                WorkerEvent::LookupAddDone {
                    query,
                    result,
                    pdf_file,
                    oa_note,
                } => {
                    self.quick_add_busy = false;
                    match result {
                        Ok(items) if items.len() == 1 => {
                            let target_cid = self.quick_add_target_col.take();
                            let mut r = items[0].clone();
                            let existing_id = if !r.doi.trim().is_empty() {
                                self.db
                                    .list_by_exact_doi(&r.doi)
                                    .ok()
                                    .and_then(|v| v.into_iter().next().map(|x| x.id))
                            } else {
                                None
                            };
                            let final_id = if let Some(eid) = existing_id {
                                self.status_message =
                                    msgs::doi_sudah_ada(self.cfg.language, &query);
                                eid
                            } else {
                                match self.db.save_reference(&mut r) {
                                    Ok(()) => r.id.clone(),
                                    Err(e) => {
                                        self.status_message = format!(
                                            "{} {e}",
                                            tr(self.cfg.language, "Gagal menyimpan metadata:")
                                        );
                                        continue;
                                    }
                                }
                            };
                            if let Some(cid) = &target_cid {
                                if let Err(e) = self.db.add_to_collections(
                                    std::slice::from_ref(&final_id),
                                    std::slice::from_ref(cid),
                                ) {
                                    self.status_message
                                        .push_str(&msgs::gagal_masuk_koleksi_akhir(
                                            self.cfg.language,
                                            &e.to_string(),
                                        ));
                                }
                            }
                            if let Some(pf) = pdf_file {
                                if let Ok(att) = self.db.attach_pdf_from_disk(
                                    &final_id,
                                    &pf,
                                    self.cfg.pdf_subfolder_by_year,
                                    None,
                                    false,
                                ) {
                                    if self.cfg.auto_rename_pdf {
                                        if let Ok(Some(r_pdf)) = self.db.get_reference(&final_id) {
                                            if let Err(e) = self.rename_pdf_attachment(&att, &r_pdf)
                                            {
                                                self.status_message.push_str(
                                                    &msgs::gagal_renama_pdf(
                                                        self.cfg.language,
                                                        &e.to_string(),
                                                    ),
                                                );
                                            }
                                        }
                                    }
                                }
                            }
                            if !oa_note.is_empty() {
                                self.status_message.push(' ');
                                self.status_message.push_str(&oa_note);
                            }
                            self.reveal_added_item(&final_id, target_cid);
                            // Sukses = satu-satunya jalur yang menutup dialog & membersihkan isian.
                            self.quick_add_input.clear();
                            self.quick_add_error = None;
                            self.quick_add_dialog_open = false;
                        }
                        Ok(items) if !items.is_empty() => {
                            // Kandidat hasil pencarian judul: tampilkan dialog side-by-side agar user memilih.
                            self.verify.left_local = items[0].clone();
                            self.verify.right_cand = items[0].clone();
                            self.verify.candidates = items;
                            self.verify.cand_index = 0;
                            self.verify.source_pdf = pdf_file;
                            self.verify.attach_pdf_after = self.verify.source_pdf.is_some();
                            self.verify.page_count = 0;
                            self.verify.is_scanned = false;
                            self.verify.is_new_item = true;
                            self.verify.pdf_tex = None;
                            self.verify.tex_attempted = true;
                            self.verify.note = format!(
                                "{oa_note} Hasil pencarian untuk '{query}' — pilih kandidat yang tepat pada bagian kandidat online, lalu simpan."
                            );
                            self.verify.choices = crate::state::FieldChoices::all_right();
                            self.verify.open = true;
                            self.quick_add_input.clear();
                            self.quick_add_error = None;
                            self.quick_add_dialog_open = false;
                        }
                        Ok(_) => {
                            self.quick_add_target_col = None;
                            let pesan = format!(
                                "{} '{query}'.",
                                tr(self.cfg.language, "Tidak ada hasil untuk:")
                            );
                            self.quick_add_error = Some(pesan.clone());
                            self.status_message = pesan;
                        }
                        Err(msg) => {
                            self.quick_add_target_col = None;
                            let pesan = format!(
                                "{} '{query}': {msg}",
                                tr(self.cfg.language, "Pencarian gagal:")
                            );
                            self.quick_add_error = Some(pesan.clone());
                            self.status_message = pesan;
                        }
                    }
                }
                WorkerEvent::PdfAnalyzed {
                    source_path,
                    local_ref,
                    online_ref,
                    page_count,
                    is_scanned,
                    note,
                } => {
                    self.pdf_analyze_in_flight = false;
                    // Progres antrean impor PDF (audit U-P1-04); batch baru dimulai lagi saat
                    // antrean kosong sehingga strip progres tidak menggantung.
                    self.pdf_import_done += 1;
                    if self.pdf_import_queue.is_empty() {
                        self.pdf_import_done = 0;
                    }
                    self.verify.left_local = local_ref.clone();
                    self.verify.right_cand =
                        online_ref.clone().unwrap_or_else(|| local_ref.clone());
                    self.verify.candidates = online_ref.into_iter().collect();
                    self.verify.cand_index = 0;
                    self.verify.source_pdf = Some(source_path);
                    self.verify.page_count = page_count;
                    self.verify.is_scanned = is_scanned;
                    self.verify.is_new_item = true;
                    self.verify.attach_pdf_after = true;
                    self.verify.pdf_tex = None;
                    self.verify.tex_attempted = false;
                    self.verify.note = note;
                    self.verify.choices = crate::state::FieldChoices {
                        title: true,
                        authors: self.verify.right_cand.authors.len() >= local_ref.authors.len()
                            && !self.verify.right_cand.authors.is_empty(),
                        year: self.verify.right_cand.year.is_some(),
                        container: !self.verify.right_cand.container_title.trim().is_empty(),
                        volume: !self.verify.right_cand.volume.trim().is_empty(),
                        issue: !self.verify.right_cand.issue.trim().is_empty(),
                        pages: !self.verify.right_cand.pages.trim().is_empty(),
                        doi: !self.verify.right_cand.doi.trim().is_empty(),
                        publisher: !self.verify.right_cand.publisher.trim().is_empty(),
                        abstract_text: !self.verify.right_cand.abstract_text.trim().is_empty(),
                    };
                    self.verify.open = true;
                }
                WorkerEvent::VerifyCandidates {
                    reference_id,
                    candidates,
                    error,
                } => {
                    if reference_id != self.verify.left_local.id {
                        continue;
                    }
                    if !candidates.is_empty() {
                        self.verify.cand_index = 0;
                        self.verify.right_cand = candidates[0].clone();
                        self.verify.candidates = candidates;
                        let c = &self.verify.right_cand;
                        self.verify.choices = crate::state::FieldChoices {
                            title: !c.title.trim().is_empty(),
                            authors: !c.authors.is_empty(),
                            year: c.year.is_some(),
                            container: !c.container_title.trim().is_empty(),
                            volume: !c.volume.trim().is_empty(),
                            issue: !c.issue.trim().is_empty(),
                            pages: !c.pages.trim().is_empty(),
                            doi: !c.doi.trim().is_empty(),
                            publisher: !c.publisher.trim().is_empty(),
                            abstract_text: !c.abstract_text.trim().is_empty(),
                        };
                        self.verify.note = format!(
                            "Ditemukan {} kandidat online. Gunakan pemilih kandidat untuk memilih yang paling sesuai.",
                            self.verify.candidates.len()
                        );
                        self.verify.open = true;
                    } else if let Some(err) = error {
                        self.verify.note = format!(
                            "{} {err}",
                            tr(self.cfg.language, "Gagal mengambil metadata online:")
                        );
                        self.verify.open = true;
                    } else {
                        self.verify.note =
                            "Tidak ada kandidat online ditemukan untuk DOI/judul tersebut."
                                .to_string();
                        self.verify.open = true;
                    }
                }
                WorkerEvent::OaDownloaded {
                    reference_id,
                    dest_pdf,
                    result,
                } => match result {
                    Ok(msg) => match self.db.attach_pdf_from_disk(
                        &reference_id,
                        &dest_pdf,
                        self.cfg.pdf_subfolder_by_year,
                        None,
                        false,
                    ) {
                        Ok(att) => {
                            let mut extra = String::new();
                            if self.cfg.auto_rename_pdf {
                                if let Ok(Some(r_pdf)) = self.db.get_reference(&reference_id) {
                                    if let Ok(Some(a2)) = self.rename_pdf_attachment(&att, &r_pdf) {
                                        extra = format!(" Nama PDF: {}", a2.original_filename);
                                    }
                                }
                            }
                            self.show_toast(format!("{msg}{extra}"));
                            self.refresh_library_view();
                        }
                        Err(e) => {
                            self.status_message =
                                msgs::pdf_gagal_ditautkan(self.cfg.language, &e.to_string());
                        }
                    },
                    Err(e) => {
                        self.status_message = format!(
                            "{} {e}",
                            tr(self.cfg.language, "Unduh PDF Open Access gagal:")
                        );
                    }
                },
                WorkerEvent::ImportFileParsed { path, result } => match result {
                    Ok((fmt, refs)) => {
                        let cid = self.target_collection_for_insert();
                        match self.db.import_references_batch(&refs, cid.as_deref()) {
                            Ok(s) => {
                                self.tools.import_status = format!(
                                    "Impor '{}' ({}) berhasil: {} referensi baru, {} digabung dengan entri DOI yang sudah ada, {} dilewati.",
                                    path.display(),
                                    fmt.label(),
                                    s.inserted,
                                    s.merged_into_existing,
                                    s.skipped_invalid
                                );
                                self.status_message = self.tools.import_status.clone();
                                self.search_query.clear();
                                self.status_filter = StatusFilter::All;
                                self.nav = match &cid {
                                    Some(c) => {
                                        self.expand_collection_ancestors(c);
                                        self.expanded_collection_ids.insert(c.clone());
                                        NavSelection::Collection(c.clone())
                                    }
                                    None => NavSelection::All,
                                };
                                self.checked_ids.clear();
                                self.refresh_library_view();
                                let doi_set: BTreeSet<String> = refs
                                    .iter()
                                    .filter_map(|r| sitasirs_id_norm::normalize_doi(&r.doi))
                                    .collect();
                                let imported_idx: Vec<usize> = self
                                    .visible_refs
                                    .iter()
                                    .enumerate()
                                    .filter_map(|(i, r)| {
                                        let d = sitasirs_id_norm::normalize_doi(&r.doi)?;
                                        if doi_set.contains(&d) { Some(i) } else { None }
                                    })
                                    .collect();
                                if !imported_idx.is_empty() {
                                    for i in &imported_idx {
                                        if let Some(ir) = self.visible_refs.get(*i) {
                                            self.checked_ids.insert(ir.id.clone());
                                        }
                                    }
                                    if let Some(first_i) = imported_idx.first().copied() {
                                        self.sel_anchor = Some(first_i);
                                        self.pending_scroll_row = Some(first_i);
                                        let first_id =
                                            self.visible_refs.get(first_i).map(|r| r.id.clone());
                                        self.select_reference(first_id);
                                    }
                                }
                            }
                            Err(e) => {
                                self.tools.import_status = format!(
                                    "{} {e}",
                                    tr(
                                        self.cfg.language,
                                        "Gagal menyimpan hasil impor ke database:"
                                    )
                                );
                            }
                        }
                    }
                    Err(e) => {
                        self.tools.import_status = format!(
                            "{} '{}': {e}",
                            tr(self.cfg.language, "Gagal membaca file:"),
                            path.display()
                        );
                    }
                },
                WorkerEvent::SqliteMigrated { path, result } => match result {
                    Ok((refs, pdfs, label)) => {
                        let doi_by_old: std::collections::HashMap<String, String> =
                            refs.iter().map(|r| (r.id.clone(), r.doi.clone())).collect();
                        let s = self.db.import_references_batch(&refs, None);
                        let mut attached_count = 0_usize;
                        for cand in &pdfs {
                            if !cand.source_path.is_file() {
                                continue;
                            }
                            let found_id = doi_by_old
                                .get(&cand.reference_id)
                                .filter(|d| !d.trim().is_empty())
                                .and_then(|d| {
                                    self.db
                                        .list_by_exact_doi(d)
                                        .ok()
                                        .and_then(|v| v.into_iter().next().map(|r| r.id))
                                })
                                .or_else(|| {
                                    self.db
                                        .get_reference(&cand.reference_id)
                                        .ok()
                                        .flatten()
                                        .map(|r| r.id)
                                });
                            if let Some(fid) = found_id {
                                if self
                                    .db
                                    .attach_pdf_from_disk(
                                        &fid,
                                        &cand.source_path,
                                        self.cfg.pdf_subfolder_by_year,
                                        None,
                                        false,
                                    )
                                    .is_ok()
                                {
                                    attached_count += 1;
                                }
                            }
                        }
                        match s {
                            Ok(sum) => {
                                self.tools.import_status = format!(
                                    "{label} dari '{}'. Hasil simpan: {} baru, {} sudah ada, {} PDF lokal berhasil disalin ke folder pdfs/ (file sumber tidak diubah).",
                                    path.display(),
                                    sum.inserted,
                                    sum.merged_into_existing,
                                    attached_count
                                );
                                self.status_message = self.tools.import_status.clone();
                                self.nav = NavSelection::All;
                                self.checked_ids.clear();
                                self.refresh_library_view();
                            }
                            Err(e) => {
                                self.tools.import_status = format!(
                                    "{} {e}",
                                    tr(self.cfg.language, "Gagal menyimpan ke DB:")
                                );
                            }
                        }
                    }
                    Err(e) => {
                        self.tools.import_status = format!(
                            "{} {e}",
                            tr(self.cfg.language, "Gagal membaca salinan SQLite:")
                        );
                    }
                },
            }
        }
    }
    /// Mengganti nama file PDF lampiran pada disk sesuai `cfg.pdf_rename_template` dan menyimpan path
    /// relatif baru ke tabel `attachments`. Mengembalikan `Ok(Some(att_baru))` bila benar-benar dipindah,
    /// `Ok(None)` bila nama sudah sesuai / file tidak ditemukan, `Err` bila operasi gagal.
    pub(crate) fn rename_pdf_attachment(
        &mut self,
        att: &Attachment,
        reference: &Reference,
    ) -> Result<Option<Attachment>, String> {
        let disk = attachment_disk_path(&self.layout, att)
            .map_err(|e| format!("Path lampiran tidak sah: {e}"))?;
        let stem = sitasirs_pdf_pipeline::build_pdf_stem_from_template(
            &self.cfg.pdf_rename_template,
            reference,
        );
        let ideal_name = format!("{stem}.pdf");
        // PENTING: bila nama file sudah sama dengan target ideal, jangan panggil
        // `unique_pdf_target_on_disk` karena fungsi itu menghitung file lama itu sendiri sebagai bentrok (`_2`).
        if disk.file_name().map(|n| n.to_string_lossy().into_owned()) == Some(ideal_name.clone()) {
            return Ok(None);
        }
        if !disk.is_file() {
            return Ok(None);
        }
        let fallback_dir = self.layout.pdfs_dir();
        let dir = disk.parent().unwrap_or(&fallback_dir);
        let target = sitasirs_pdf_pipeline::unique_pdf_target_on_disk(dir, &stem);
        if target == disk {
            return Ok(None);
        }
        std::fs::rename(&disk, &target).map_err(|e| {
            format!(
                "Gagal mengganti nama PDF '{}' menjadi '{}': {e}",
                disk.display(),
                target.display()
            )
        })?;

        let new_name = target
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or(ideal_name);
        let mut updated = att.clone();
        let mut rel = PathBuf::from(&att.relative_path);
        rel.set_file_name(&new_name);
        updated.relative_path = rel.to_string_lossy().replace('\\', "/");
        updated.original_filename = new_name;

        if let Err(e) = self.db.save_attachment(&updated) {
            // Batalkan rename fisik bila update DB gagal supaya file di disk tetap cocok dengan SQLite.
            let _ = std::fs::rename(&target, &disk);
            return Err(format!(
                "Gagal menyimpan path lampiran PDF ke basis data: {e}"
            ));
        }

        if self
            .pdf_reader
            .pdf_path
            .as_ref()
            .is_some_and(|p| p == &disk)
        {
            self.pdf_reader.pdf_path = Some(target);
        }
        Ok(Some(updated))
    }

    pub(crate) fn rename_attachments_for(&mut self, reference: &Reference) -> (usize, Vec<String>) {
        let atts = self.db.attachments_for(&reference.id).unwrap_or_default();
        let mut renamed = 0_usize;
        let mut errors = Vec::new();
        for att in &atts {
            if !(att.kind.eq_ignore_ascii_case("pdf")
                || att.relative_path.to_ascii_lowercase().ends_with(".pdf"))
            {
                continue;
            }
            match self.rename_pdf_attachment(att, reference) {
                Ok(Some(_)) => renamed += 1,
                Ok(None) => {}
                Err(e) => errors.push(e),
            }
        }
        if renamed > 0 {
            self.refresh_library_view();
            if self.selected_id.as_deref() == Some(reference.id.as_str()) {
                self.select_reference(Some(reference.id.clone()));
            }
        }
        (renamed, errors)
    }

    pub(crate) fn reveal_in_file_manager(&mut self, path: &Path) {
        #[cfg(windows)]
        {
            let res = std::process::Command::new("explorer")
                .arg(format!("/select,{}", path.display()))
                .spawn();
            if let Err(e) = res {
                self.status_message = format!(
                    "{} {e}",
                    tr(self.cfg.language, "Gagal membuka File Explorer:")
                );
            }
        }
        #[cfg(not(windows))]
        {
            let dir = path.parent().unwrap_or(&self.data_root);
            let _ = std::process::Command::new("xdg-open").arg(dir).spawn();
        }
    }

    /// Membuka folder di berkas pengelola file OS (dipakai untuk folder gaya sitasi kustom).
    pub(crate) fn open_folder_in_file_manager(&mut self, dir: &std::path::Path) {
        let _ = std::fs::create_dir_all(dir);
        #[cfg(windows)]
        {
            if std::process::Command::new("explorer")
                .arg(dir)
                .spawn()
                .is_err()
            {
                self.status_message = crate::i18n::tr(
                    self.cfg.language,
                    "Folder tidak dapat dibuka di perangkat ini.",
                )
                .to_string();
            }
        }
        #[cfg(not(windows))]
        {
            let _ = std::process::Command::new("xdg-open").arg(dir).spawn();
        }
    }

    pub(crate) fn trigger_auto_sync(&mut self, force_manual: bool) {
        let do_bib = force_manual || self.cfg.auto_sync_bib;
        let do_yml = force_manual || self.cfg.auto_sync_yml;
        if self.sync_in_flight || (!do_bib && !do_yml) {
            if force_manual && self.sync_in_flight {
                self.status_message = tr(
                    self.cfg.language,
                    "Sinkronisasi auto-sync sedang berjalan di latar belakang — mohon tunggu.",
                )
                .to_string();
            }
            return;
        }

        let data_root = self.data_root.clone();
        let lang = self.cfg.language;
        let (tx, rx) = channel::<Result<String, String>>();
        let ctx = self.egui_ctx.clone();
        match std::thread::Builder::new()
            .name("sitasirs-auto-sync".to_string())
            .spawn(move || {
                let res = (|| -> Result<String, String> {
                    // Buka handle SQLite baru di thread ini (LibraryDb tidak boleh dibawa lintas thread).
                    let db = LibraryDb::open(&data_root).map_err(|e| {
                        format!(
                            "{} {e}",
                            tr(lang, "Gagal membuka basis data untuk auto-sync:")
                        )
                    })?;
                    let layout = DataLayout::new(&data_root);
                    let sp = sitasirs_auditor::sync_bib_and_yml(&db, &layout, do_bib, do_yml)
                        .map_err(|e| format!("{} {e}", tr(lang, "Auto-sync gagal:")))?;
                    let mut targets = Vec::new();
                    if do_bib {
                        targets.push(sp.bib_path.display().to_string());
                    }
                    if do_yml {
                        targets.push(sp.yml_path.display().to_string());
                    }
                    Ok(format!(
                        "{} {} → {}.",
                        tr(lang, "Sinkronisasi selesai (entri ditulis):"),
                        sp.exported_count,
                        targets.join(", ")
                    ))
                })();
                let _ = tx.send(res);
                ctx.request_repaint();
            }) {
            Ok(_) => {
                self.sync_in_flight = true;
                self.sync_rx = Some(rx);
                if force_manual {
                    self.tools.export_status = tr(
                        lang,
                        "Menyinkronkan references.bib & references.yml di latar belakang...",
                    )
                    .to_string();
                    self.status_message = self.tools.export_status.clone();
                }
            }
            Err(e) => {
                let msg = format!("{} {e}", tr(lang, "Gagal memulai thread auto-sync:"));
                self.tools.export_status = msg.clone();
                self.show_toast(msg);
            }
        }
    }

    pub(crate) fn poll_auto_sync(&mut self) {
        if !self.sync_in_flight {
            return;
        }
        let mut finished: Option<Result<String, String>> = None;
        if let Some(rx) = &self.sync_rx {
            match rx.try_recv() {
                Ok(res) => finished = Some(res),
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    finished = Some(Err(
                        "Thread auto-sync terputus tanpa mengirim hasil.".to_string()
                    ));
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
        }
        if let Some(res) = finished {
            self.sync_in_flight = false;
            self.sync_rx = None;
            match res {
                Ok(msg) => {
                    self.tools.export_status = msg.clone();
                    self.show_toast(msg);
                }
                Err(msg) => {
                    self.tools.export_status = msg.clone();
                    self.show_toast(msg);
                }
            }
        }
    }

    pub(crate) fn show_toast(&mut self, msg: String) {
        // Bila masih ada toast aktif, antrekan agar pesan baru tidak menghapus pesan lama
        // sebelum terbaca (audit U-P2-04). Antrean dibatasi agar tidak menumpuk tanpa batas.
        if self.toast.is_some() {
            if self.toast_queue.len() < 8 {
                self.toast_queue.push_back(msg);
            }
            return;
        }
        self.toast = Some((msg, std::time::Instant::now()));
    }

    pub(crate) fn render_toast(&mut self, ctx: &egui::Context) {
        let pal = crate::theme::palette_for(self.cfg.theme);
        let Some((msg, started)) = self.toast.clone() else {
            return;
        };
        let lang = self.cfg.language;
        let undo_tersedia = self.db.undo_depth() > 0;
        let mut undo_diminta = false;
        if started.elapsed().as_secs_f32() >= 3.0 {
            // Tampilkan pesan berikutnya di antrean (bila ada) alih-alih diam.
            self.toast = self
                .toast_queue
                .pop_front()
                .map(|next| (next, std::time::Instant::now()));
            return;
        }
        egui::Area::new(egui::Id::unique("sitasi_notification_toast"))
            .order(egui::Order::Foreground)
            .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -38.0))
            // Area interaktif hanya bila ada tombol aksi, agar toast tanpa aksi tidak
            // menghalangi klik ke status bar di bawahnya (audit U-P2-04).
            .interactable(undo_tersedia)
            .show(ctx, |ui| {
                egui::Frame::NONE
                    .fill(pal.bg_sidebar)
                    .stroke(egui::Stroke::new(1.5, pal.accent))
                    .corner_radius(6_u8)
                    .inner_margin(egui::Margin::symmetric(14, 8))
                    .show(ui, |ui| {
                        ui.set_max_width(640.0);
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(&msg)
                                        .size(12.5)
                                        .strong()
                                        .color(pal.text_main),
                                )
                                .wrap(),
                            );
                            // Aksi langsung di toast: pengguna tidak harus mencari menu Undo
                            // saat operasi destruktif baru saja terjadi (audit U-P2-04).
                            if undo_tersedia
                                && ui
                                    .add(
                                        egui::Button::new(
                                            egui::RichText::new(tr(lang, "Batalkan"))
                                                .size(12.0)
                                                .color(pal.accent),
                                        )
                                        .small(),
                                    )
                                    .clicked()
                            {
                                undo_diminta = true;
                            }
                        });
                    });
            });
        if undo_diminta {
            self.toast = None;
            self.undo_action();
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(200));
    }
}

impl SitasiRsApp {
    /// Menggambar seluruh isi jendela utama (title bar, menu, toolbar, 3 panel, dialog modal,
    /// overlay drag-and-drop, resize handle, dan toast) ke `ui` root viewport.
    ///
    /// Dipisahkan dari `eframe::App::ui` supaya test integrasi dapat menjalankan frame UI lengkap
    /// pada `egui::Context` headless (`ctx.run_ui`) tanpa membuka jendela OS maupun membuat
    /// `eframe::Frame` yang konstruktornya tidak publik.
    pub(crate) fn ui_contents(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        if self.applied_theme != Some(self.cfg.theme) {
            crate::theme::apply_theme(&ctx, self.cfg.theme);
            self.applied_theme = Some(self.cfg.theme);
        }

        if self.tray.take_quit_requested() {
            self.request_quit(&ctx);
        }
        if self.tray.poll_restored() && (self.hidden_to_tray || !self.picker_open) {
            self.restore_from_tray(&ctx);
        }
        if self
            .external_focus_flag
            .as_ref()
            .is_some_and(|f| f.swap(false, std::sync::atomic::Ordering::AcqRel))
        {
            self.restore_from_tray(&ctx);
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }

        let mut hotkey_triggered = false;
        while self.hotkey_rx.try_recv().is_ok() {
            hotkey_triggered = true;
        }
        if hotkey_triggered {
            self.restore_from_tray(&ctx);
            self.open_quick_picker();
        }
        if self.picker_open != self.picker_level_synced {
            let lvl = if self.picker_open {
                egui::WindowLevel::AlwaysOnTop
            } else {
                egui::WindowLevel::Normal
            };
            ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(lvl));
            self.picker_level_synced = self.picker_open;
            ctx.request_repaint();
        }

        // Pesan status tidak boleh bertahan selamanya: catat waktu perubahan lalu buang
        // setelah 12 detik agar status bar tidak menampilkan keadaan lama (audit U-P2-03).
        if self.status_message != self.status_message_seen {
            self.status_message_seen.clone_from(&self.status_message);
            self.status_message_at = std::time::Instant::now();
        } else if !self.status_message.is_empty()
            && self.status_message_at.elapsed().as_secs_f32() > 12.0
        {
            self.status_message.clear();
            self.status_message_seen.clear();
        }

        self.handle_worker_events();
        self.poll_auto_sync();
        if self.sync_in_flight {
            ctx.request_repaint_after(std::time::Duration::from_millis(150));
        }
        if self.filter_dirty {
            self.recompute_visible();
        }

        self.pump_pdf_import_queue();
        self.handle_keyboard_shortcuts(&ctx);

        // Pengaturan `minimize_to_tray`: saat jendela diminta ditutup (tombol X / klik tutup jendela OS),
        // batalkan penutupan aplikasi, pasang ikon baki sistem, lalu sembunyikan jendela secara nyata.
        // Bila ikon baki gagal dibuat, jendela diminimalkan ke taskbar agar aplikasi tidak pernah "hilang" tanpa kendali.
        if ctx.input(|i| i.viewport().close_requested()) {
            if self.force_quit || !self.cfg.minimize_to_tray {
                self.tray.remove_tray_icon();
            } else {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.hide_to_tray(&ctx);
            }
        }

        let pal = crate::theme::palette_for(self.cfg.theme);

        egui::Panel::top("sitasi_titlebar")
            .resizable(false)
            .exact_size(crate::widgets::TITLE_BAR_HEIGHT)
            .frame(
                egui::Frame::NONE
                    .fill(pal.bg_sidebar)
                    .stroke(egui::Stroke::new(1.0, pal.border))
                    .inner_margin(egui::Margin::symmetric(0, 0)),
            )
            .show(ui, |ui| {
                self.ui_title_bar(ui);
            });

        egui::Panel::bottom("sitasi_status_bar")
            .resizable(false)
            .exact_size(28.0)
            .frame(
                egui::Frame::NONE
                    .fill(pal.bg_sidebar)
                    .stroke(egui::Stroke::new(1.0, pal.border))
                    .inner_margin(egui::Margin::symmetric(12, 4)),
            )
            .show(ui, |ui| {
                self.ui_status_bar(ui);
            });

        egui::Panel::left("sitasi_activity_rail")
            .resizable(false)
            .exact_size(52.0)
            .frame(
                egui::Frame::NONE
                    .fill(crate::widgets::mix_color(
                        pal.bg_sidebar,
                        pal.text_main,
                        0.03,
                    ))
                    .stroke(egui::Stroke::new(1.0, pal.border))
                    .inner_margin(egui::Margin::symmetric(4, 6)),
            )
            .show(ui, |ui| {
                self.ui_activity_rail(ui);
            });

        egui::Panel::top("sitasi_main_toolbar")
            .resizable(false)
            .exact_size(44.0)
            .frame(
                egui::Frame::NONE
                    .fill(pal.bg_main)
                    .stroke(egui::Stroke::new(1.0, pal.border))
                    .inner_margin(egui::Margin::symmetric(12, 8)),
            )
            .show(ui, |ui| {
                self.ui_main_toolbar(ui);
            });

        // Strip progres hanya muncul saat ada pekerjaan panjang, sehingga tidak memakan ruang
        // ketika idle (audit U-P1-04).
        if self.ada_pekerjaan_panjang() {
            egui::Panel::top("sitasi_progress_strip")
                .resizable(false)
                .exact_size(26.0)
                .frame(
                    egui::Frame::NONE
                        .fill(pal.bg_main)
                        .stroke(egui::Stroke::new(1.0, pal.border))
                        .inner_margin(egui::Margin::symmetric(12, 3)),
                )
                .show(ui, |ui| {
                    self.ui_progress_strip(ui);
                });
        }

        let mut left_open = self.show_left_panel;
        let _ = egui::Panel::left("sitasi_left_nav")
            .default_size(238.0)
            .min_size(185.0)
            .max_size(400.0)
            .resizable(true)
            .frame(
                egui::Frame::NONE
                    .fill(pal.bg_sidebar)
                    .stroke(egui::Stroke::new(1.0, pal.border))
                    .inner_margin(egui::Margin::symmetric(8, 6)),
            )
            .show_collapsible(ui, &mut left_open, |ui| {
                self.ui_left_nav(ui);
            });
        self.show_left_panel = left_open;

        // Di bawah 1180 px (mis. 1366×768 dengan kedua panel), panel detail ditutup otomatis
        // agar tabel tengah tidak meluap tanpa jalan gulir (audit U-P2-14, opsi b+c).
        let layar_sempit = ui.available_width() + 238.0 < 1180.0;
        if self.show_right_panel && !layar_sempit {
            let mut right_open = true;
            let _ = egui::Panel::right("sitasi_right_detail")
                .default_size(368.0)
                .min_size(300.0)
                .max_size(600.0)
                .resizable(true)
                .frame(
                    egui::Frame::NONE
                        .fill(pal.bg_main)
                        .stroke(egui::Stroke::new(1.0, pal.border))
                        .inner_margin(egui::Margin::symmetric(12, 8)),
                )
                .show_collapsible(ui, &mut right_open, |ui| {
                    self.ui_right_panel(ui);
                });
            if !right_open {
                self.show_right_panel = false;
            }
        }

        egui::CentralPanel::default_margins()
            .frame(
                egui::Frame::NONE
                    .fill(pal.bg_main)
                    .inner_margin(egui::Margin::symmetric(10, 6)),
            )
            .show(ui, |ui| {
                self.ui_center_panel(ui);
            });

        // Latar modal: menangkap seluruh klik di luar dialog sehingga tabel/panel di belakangnya
        // tidak dapat berubah tanpa sengaja (audit U-P1-07).
        if self.any_modal_open() {
            let layar = ctx.viewport_rect();
            egui::Area::new(egui::Id::unique("sitasi_modal_backdrop"))
                .order(egui::Order::Middle)
                .fixed_pos(layar.min)
                .show(&ctx, |ui| {
                    let (rect, _) = ui.allocate_exact_size(layar.size(), egui::Sense::click());
                    ui.painter()
                        .rect_filled(rect, 0.0, egui::Color32::from_black_alpha(48));
                });
        }

        self.update_file_drop_overlay(&ctx);
        self.show_manual_add_window(&ctx);
        self.show_quick_picker_window(&ctx);
        self.show_pdf_reader_window(&ctx);
        self.show_verify_window(&ctx);
        self.show_merger_window(&ctx);
        self.show_tools_window(&ctx);
        self.show_settings_window(&ctx);
        self.show_quick_add_window(&ctx);
        self.show_collection_dialogs(&ctx);
        self.show_smart_folder_dialog(&ctx);
        self.show_confirm_dialogs(&ctx);
        self.show_about_and_shortcuts(&ctx);
        self.show_command_palette(&ctx);
        self.show_window_resize_handles(ui);
        self.render_toast(&ctx);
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

impl SitasiRsApp {
    /// Menerima massal referensi `NeedsReview` yang sudah memiliki DOI dan judul lengkap
    /// menjadi `Verified` (tidak menyentuh entri tanpa DOI agar status tetap jujur).
    pub(crate) fn accept_all_green_references(&mut self) {
        let candidates: Vec<_> = self
            .scope_refs
            .iter()
            .filter(|r| {
                r.verification_status == sitasirs_core_model::VerificationStatus::NeedsReview
                    && !r.doi.trim().is_empty()
                    && !r.title.trim().is_empty()
            })
            .cloned()
            .collect();
        // Satu transaksi + satu entri undo untuk seluruh penerimaan (audit A-P2-15).
        let ids: Vec<String> = candidates.iter().map(|r| r.id.clone()).collect();
        let accepted = match self
            .db
            .set_verification_status_bulk(&ids, sitasirs_core_model::VerificationStatus::Verified)
        {
            Ok(n) => n,
            Err(e) => {
                let pesan = format!("Gagal menerima verifikasi massal: {e}");
                sitasirs_core_model::append_log(&self.data_root, "ERROR", "verify", &pesan);
                self.show_toast(pesan);
                return;
            }
        };
        let msg = if accepted > 0 {
            format!("{accepted} referensi ber-DOI diterima sebagai Terverifikasi.")
        } else {
            "Tidak ada referensi Perlu Tinjau yang memiliki DOI lengkap.".to_string()
        };
        sitasirs_core_model::append_log(&self.data_root, "INFO", "verify", &msg);
        self.show_toast(msg);
        self.refresh_library_view();
    }

    /// Menangkap berkas `.pdf` terbaru dari folder Downloads pengguna lalu memasukkannya ke antrean impor.
    pub(crate) fn capture_latest_pdf_from_downloads(&mut self) {
        let lang = self.cfg.language;
        let Some(dl_dir) = sitasirs_core_model::default_downloads_dir() else {
            self.show_toast(crate::i18n::tr(lang, "Folder Downloads tidak ditemukan.").to_string());
            return;
        };
        let Some(latest) = sitasirs_core_model::find_latest_pdf_in_dir(&dl_dir) else {
            self.show_toast(
                crate::i18n::tr(lang, "Tidak ada berkas PDF di folder Downloads.").to_string(),
            );
            return;
        };
        let name = latest
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("berkas.pdf")
            .to_string();
        self.enqueue_pdf_paths(&[latest]);
        sitasirs_core_model::append_log(
            &self.data_root,
            "INFO",
            "pdf",
            &format!("PDF terbaru ditangkap dari Downloads: {name}"),
        );
        self.show_toast(format!(
            "{} {name}",
            tr(self.cfg.language, "PDF terbaru diantrekan:")
        ));
    }

    /// Memperbesar/memperkecil seluruh antarmuka (termasuk teks) dalam rentang 80%–160%.
    ///
    /// Memakai `pixels_per_point` sehingga ukuran ikon, jarak, dan teks ikut menyesuaikan —
    /// sebelumnya tidak ada cara memperbesar teks antarmuka selain zoom OS (audit U-P2-09).
    pub(crate) fn adjust_ui_zoom(&mut self, ctx: &egui::Context, delta: f32) {
        let next = (ctx.pixels_per_point() + delta).clamp(0.8, 1.6);
        ctx.set_pixels_per_point(next);
        let persen = (next * 100.0).round() as i32;
        self.show_toast(format!(
            "{} {persen}%",
            tr(self.cfg.language, "Perbesaran antarmuka:")
        ));
    }

    /// Mengembalikan perbesaran antarmuka ke 100%.
    pub(crate) fn reset_ui_zoom(&mut self, ctx: &egui::Context) {
        ctx.set_pixels_per_point(1.0);
        self.show_toast(
            tr(
                self.cfg.language,
                "Perbesaran antarmuka dikembalikan ke 100%.",
            )
            .to_string(),
        );
    }

    /// Mengantrekan pemeriksaan metadata online (maks. 10 item) untuk item terpilih atau `NeedsReview`.
    pub(crate) fn batch_lookup_selected_or_needs_review(&mut self) {
        let selected_ids: BTreeSet<String> = self.action_ids().into_iter().collect();
        let targets: Vec<_> = if !selected_ids.is_empty() {
            self.scope_refs
                .iter()
                .filter(|r| selected_ids.contains(&r.id))
                .cloned()
                .collect()
        } else {
            self.scope_refs
                .iter()
                .filter(|r| {
                    r.verification_status != sitasirs_core_model::VerificationStatus::Verified
                        && (!r.doi.trim().is_empty() || !r.title.trim().is_empty())
                })
                .cloned()
                .collect()
        };
        // Seluruh target diproses; sebelumnya hanya 10 pertama yang diantrekan tanpa penjelasan
        // (audit U-P2-08). Batas aman tetap ada agar antrean tidak meledak: `MAX_BULK_LOOKUP`.
        const MAX_BULK_LOOKUP: usize = 200;
        let total_targets = targets.len();
        let batch: Vec<_> = targets.into_iter().take(MAX_BULK_LOOKUP).collect();
        if batch.is_empty() {
            self.show_toast(
                "Tidak ada referensi yang memenuhi syarat untuk lookup massal.".to_string(),
            );
            return;
        }
        let dilewati = total_targets.saturating_sub(batch.len());
        let creds = self.lookup_creds();
        let count = batch.len();
        for item in batch {
            self.worker.submit(WorkerJob::VerifyOnline {
                reference: item,
                creds: creds.clone(),
                max_http_response_mb: self.cfg.max_http_response_mb,
                http_timeout_seconds: self.cfg.http_timeout_seconds,
            });
        }
        sitasirs_core_model::append_log(
            &self.data_root,
            "INFO",
            "lookup",
            &format!("Lookup massal dimulai untuk {count} referensi."),
        );
        if dilewati > 0 {
            self.show_toast(format!(
                "{} {count} ({} {dilewati})",
                tr(self.cfg.language, "Lookup metadata dimulai untuk:"),
                tr(self.cfg.language, "melebihi batas, dilewati:"),
            ));
        } else {
            self.show_toast(format!(
                "{} {count}",
                tr(self.cfg.language, "Lookup metadata dimulai untuk:"),
            ));
        }
    }
}
