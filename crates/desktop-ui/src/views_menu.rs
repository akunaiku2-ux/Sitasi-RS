//! Menu bar atas (7 menu berisi aksi aplikasi nyata), toolbar utama dengan ikon vektor,
//! status bar tetap di bagian bawah, serta pemroses pintasan keyboard global.

use egui::{Align, Key, KeyboardShortcut, Layout, Modifiers, RichText, Sense, Vec2};
use sitasirs_core_model::{ReadingStatus, Theme};
use sitasirs_formats::ReferenceFormat;

use crate::app::SitasiRsApp;
use crate::icons::IconKind;
use crate::state::{NavSelection, RightTab, ToolsTab};
use crate::theme::palette_for;
use crate::widgets::{ellipsize_text, icon_tool_button, label_tool_button, menu_item};

pub(crate) const EXPORT_FORMATS: [ReferenceFormat; 6] = [
    ReferenceFormat::Bibtex,
    ReferenceFormat::Ris,
    ReferenceFormat::EndNoteTagged,
    ReferenceFormat::Nbib,
    ReferenceFormat::CslJson,
    ReferenceFormat::HayagrivaYaml,
];

impl SitasiRsApp {
    pub(crate) fn any_modal_open(&self) -> bool {
        self.manual_add_open
            || self.quick_add_dialog_open
            || self.picker_open
            || self.verify.open
            || self.merger_open
            || self.tools.open
            || self.settings_open
            || self.pdf_reader.open
            || self.new_collection_dialog_open
            || self.rename_collection_open
            || self.delete_collection_confirm.is_some()
            || self.empty_trash_confirm_open
            || self.about_open
            || self.shortcuts_open
            || !self.confirm_perm_delete_ids.is_empty()
    }

    pub(crate) fn ui_menu_bar(&mut self, ui: &mut egui::Ui) {
        let pal = palette_for(self.cfg.theme);
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button("File", |ui| self.menu_file(ui, &pal));
            ui.menu_button("Edit", |ui| self.menu_edit(ui, &pal));
            ui.menu_button("Tampilan", |ui| self.menu_view(ui, &pal));
            ui.menu_button("Koleksi", |ui| self.menu_collection(ui, &pal));
            ui.menu_button("Word", |ui| self.menu_word(ui, &pal));
            ui.menu_button("Tools", |ui| self.menu_tools(ui, &pal));
            ui.menu_button("Bantuan", |ui| self.menu_help(ui, &pal));

            let avail = ui.available_width();
            if avail > 190.0 {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if icon_tool_button(
                        ui,
                        &pal,
                        IconKind::Settings,
                        "Pengaturan SitasiRS",
                        true,
                        false,
                    )
                    .clicked()
                    {
                        self.open_settings_modal();
                    }
                    ui.add_space(4.0);
                    let style_txt = format!("Gaya: {}", short_style_label(&self.cfg.csl_style_id));
                    ui.label(
                        RichText::new(style_txt)
                            .size(12.0)
                            .color(pal.text_secondary),
                    )
                    .on_hover_text(format!(
                        "Gaya sitasi aktif: {}. Klik menu Tampilan > Gaya Sitasi untuk mengganti.",
                        self.cfg.csl_style_id
                    ));
                });
            }
        });
    }

    fn menu_file(&mut self, ui: &mut egui::Ui, pal: &crate::theme::AppPalette) {
        if menu_item(
            ui,
            pal,
            Some(IconKind::Globe),
            "Tambah via DOI / PMID / Judul…",
            "Ctrl+Shift+A",
            true,
        ) {
            self.open_quick_add_modal(None);
        }
        if menu_item(
            ui,
            pal,
            Some(IconKind::Plus),
            "Tambah Item Manual…",
            "Ctrl+Shift+M",
            true,
        ) {
            self.open_manual_add_window();
        }
        ui.separator();
        if menu_item(ui, pal, Some(IconKind::FilePdf), "Impor PDF…", "", true) {
            self.open_import_pdf_picker();
        }
        if menu_item(
            ui,
            pal,
            Some(IconKind::Import),
            "Impor Referensi (BibTeX, RIS, dll.)…",
            "",
            true,
        ) {
            self.open_import_reference_picker();
        }
        ui.menu_button("Impor dari Zotero / Mendeley (.sqlite)…", |ui| {
            if menu_item(
                ui,
                pal,
                Some(IconKind::Database),
                "Buka Impor & Migrasi",
                "",
                true,
            ) {
                self.open_tools_tab(ToolsTab::ImportMigrate);
            }
        });
        ui.separator();

        let ids = self.action_ids();
        let has_sel = !ids.is_empty();
        ui.menu_button("Ekspor Referensi Terpilih", |ui| {
            ui.set_min_width(220.0);
            for fmt in EXPORT_FORMATS {
                if menu_item(
                    ui,
                    pal,
                    Some(IconKind::Export),
                    fmt.label(),
                    fmt.extension(),
                    has_sel,
                ) {
                    self.export_ids_to_file(&ids, fmt);
                }
            }
        });
        ui.menu_button("Ekspor Hasil Tampilan Saat Ini", |ui| {
            ui.set_min_width(220.0);
            for fmt in EXPORT_FORMATS {
                if menu_item(
                    ui,
                    pal,
                    Some(IconKind::Export),
                    fmt.label(),
                    fmt.extension(),
                    true,
                ) {
                    self.export_filtered_to_file(fmt);
                }
            }
        });
        ui.menu_button("Ekspor Seluruh Pustaka", |ui| {
            ui.set_min_width(220.0);
            for fmt in EXPORT_FORMATS {
                if menu_item(
                    ui,
                    pal,
                    Some(IconKind::Export),
                    fmt.label(),
                    fmt.extension(),
                    true,
                ) {
                    self.export_all_library_to_file(fmt);
                }
            }
        });
        if menu_item(
            ui,
            pal,
            Some(IconKind::Export),
            "Ekspor & Sinkronisasi BibTeX / YAML…",
            "",
            true,
        ) {
            self.open_tools_tab(ToolsTab::ExportLibrary);
        }
        ui.separator();
        if menu_item(
            ui,
            pal,
            Some(IconKind::Database),
            "Cadangkan Pustaka (JSON)…",
            "",
            true,
        ) {
            self.export_backup_json();
        }
        if menu_item(
            ui,
            pal,
            Some(IconKind::Refresh),
            "Pulihkan Cadangan (Gabungkan)…",
            "",
            true,
        ) {
            self.restore_backup_from_picker();
        }
        ui.separator();
        if menu_item(ui, pal, Some(IconKind::Settings), "Pengaturan…", "", true) {
            self.open_settings_modal();
        }
        if menu_item(ui, pal, Some(IconKind::Close), "Keluar", "Alt+F4", true) {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    fn menu_edit(&mut self, ui: &mut egui::Ui, pal: &crate::theme::AppPalette) {
        let can_undo = self.db.can_undo();
        let can_redo = self.db.can_redo();
        if menu_item(
            ui,
            pal,
            Some(IconKind::Undo),
            "Urungkan (Undo)",
            "Ctrl+Z",
            can_undo,
        ) {
            self.undo_action();
        }
        if menu_item(
            ui,
            pal,
            Some(IconKind::Redo),
            "Ulangi (Redo)",
            "Ctrl+Y",
            can_redo,
        ) {
            self.redo_action();
        }
        ui.separator();
        let ids = self.action_ids();
        let has_sel = !ids.is_empty();
        if menu_item(
            ui,
            pal,
            Some(IconKind::Quote),
            "Salin Sitasi ke Clipboard",
            "Ctrl+Shift+C",
            has_sel,
        ) {
            self.copy_citation_to_clipboard(ui.ctx());
        }
        if menu_item(
            ui,
            pal,
            Some(IconKind::Copy),
            "Salin DOI ke Clipboard",
            "",
            has_sel,
        ) {
            self.copy_doi_list_to_clipboard(ui.ctx());
        }
        if menu_item(
            ui,
            pal,
            Some(IconKind::OpenExternal),
            "Buka DOI / URL di Browser",
            "",
            has_sel,
        ) {
            self.open_selected_doi_in_browser(ui.ctx());
        }
        ui.separator();
        if menu_item(
            ui,
            pal,
            Some(IconKind::Pen),
            "Edit Metadata (Detail & Edit)",
            "Enter",
            self.selected_ref.is_some(),
        ) {
            self.show_right_panel = true;
            self.right_tab = RightTab::Details;
        }
        if menu_item(
            ui,
            pal,
            Some(IconKind::ShieldAlert),
            "Verifikasi Metadata Online…",
            "",
            has_sel,
        ) {
            self.open_verify_for_ids(&ids);
        }
        ui.separator();

        ui.menu_button("Status Baca", |ui| {
            ui.set_min_width(210.0);
            for (rs, icon) in [
                (ReadingStatus::Unread, IconKind::Inbox),
                (ReadingStatus::Reading, IconKind::Book),
                (ReadingStatus::Read, IconKind::CheckList),
                (ReadingStatus::KeyPaper, IconKind::Star),
                (ReadingStatus::ToCite, IconKind::Note),
            ] {
                let label = crate::state::reading_status_label(rs);
                if menu_item(ui, pal, Some(icon), label, "", has_sel) {
                    self.set_items_reading_status(&ids, rs);
                }
            }
        });

        ui.menu_button("Tandai Status Retraksi", |ui| {
            ui.set_min_width(250.0);
            let retract_opts: [(sitasirs_core_model::RetractionStatus, &str); 4] = [
                (
                    sitasirs_core_model::RetractionStatus::Retracted,
                    "Retraksi (Retracted)",
                ),
                (
                    sitasirs_core_model::RetractionStatus::ExpressionOfConcern,
                    "Pernyataan Kekhawatiran",
                ),
                (
                    sitasirs_core_model::RetractionStatus::Corrected,
                    "Koreksi (Corrected)",
                ),
                (
                    sitasirs_core_model::RetractionStatus::None,
                    "Normal (Bersihkan tanda retraksi)",
                ),
            ];
            for (st, lbl) in retract_opts {
                if menu_item(ui, pal, Some(IconKind::ShieldAlert), lbl, "", has_sel) {
                    self.set_items_retraction_status(&ids, st, "Ditandai manual oleh pengguna");
                }
            }
        });

        ui.menu_button("Tambahkan ke Koleksi", |ui| {
            ui.set_min_width(220.0);
            if self.collections.is_empty() {
                ui.label(RichText::new("Belum ada koleksi. Buat di sidebar kiri.").size(12.0));
            }
            for col in self.collections.clone() {
                if menu_item(ui, pal, Some(IconKind::Folder), &col.name, "", has_sel) {
                    self.add_ids_to_collection(&ids, &col.id);
                }
            }
            ui.separator();
            if menu_item(
                ui,
                pal,
                Some(IconKind::FolderPlus),
                "Koleksi Baru…",
                "",
                has_sel,
            ) {
                self.open_new_collection_dialog(None);
            }
        });

        ui.separator();
        if matches!(self.nav, NavSelection::Trash) {
            if menu_item(
                ui,
                pal,
                Some(IconKind::Undo),
                "Pulihkan dari Sampah",
                "",
                has_sel,
            ) {
                self.restore_ids_from_trash(&ids);
            }
            if menu_item(
                ui,
                pal,
                Some(IconKind::Trash),
                "Hapus Permanen Item Terpilih…",
                "Delete",
                has_sel,
            ) {
                self.confirm_perm_delete_ids = ids.clone();
            }
        } else if menu_item(
            ui,
            pal,
            Some(IconKind::Trash),
            "Pindahkan ke Sampah",
            "Delete",
            has_sel,
        ) {
            self.move_ids_to_trash(&ids);
        }
    }

    fn menu_view(&mut self, ui: &mut egui::Ui, pal: &crate::theme::AppPalette) {
        if menu_item(
            ui,
            pal,
            Some(IconKind::PanelLeft),
            if self.show_left_panel {
                "Sembunyikan Panel Kiri"
            } else {
                "Tampilkan Panel Kiri"
            },
            "",
            true,
        ) {
            self.show_left_panel = !self.show_left_panel;
        }
        if menu_item(
            ui,
            pal,
            Some(IconKind::PanelRight),
            if self.show_right_panel {
                "Sembunyikan Panel Kanan"
            } else {
                "Tampilkan Panel Kanan"
            },
            "",
            true,
        ) {
            self.show_right_panel = !self.show_right_panel;
        }
        ui.separator();
        ui.menu_button("Tema Warna", |ui| {
            ui.set_min_width(200.0);
            for (theme, label, icon) in [
                (Theme::Light, "Terang (Light)", IconKind::Sun),
                (Theme::Dark, "Gelap (Dark)", IconKind::Moon),
                (Theme::Sepia, "Sepia", IconKind::Contrast),
            ] {
                let active = self.cfg.theme == theme;
                let lbl = if active {
                    format!("{label} (aktif)")
                } else {
                    label.to_string()
                };
                if menu_item(ui, pal, Some(icon), &lbl, "", true) {
                    self.set_theme(theme);
                }
            }
        });

        let styles = self.available_styles.clone();
        ui.menu_button("Gaya Sitasi (CSL)", |ui| {
            ui.set_min_width(260.0);
            for (id, label) in &styles {
                let active = self.cfg.csl_style_id == *id;
                if menu_item(
                    ui,
                    pal,
                    if active { Some(IconKind::Check) } else { None },
                    label,
                    "",
                    true,
                ) {
                    self.set_csl_style_id(id);
                }
            }
            ui.separator();
            ui.label(
                RichText::new("Folder gaya tambahan:")
                    .size(11.0)
                    .color(pal.text_secondary),
            );
            let custom_dir = self.layout.csl_styles_dir().display().to_string();
            ui.add(
                egui::Label::new(
                    RichText::new(custom_dir)
                        .size(10.5)
                        .color(pal.text_secondary),
                )
                .wrap(),
            );
        });

        ui.separator();
        ui.menu_button("Pratinjau Kanan", |ui| {
            ui.set_min_width(210.0);
            for (k, lbl) in [
                (crate::state::PreviewKind::Citation, "Sitasi (in-text)"),
                (crate::state::PreviewKind::Bibliography, "Daftar Pustaka"),
                (crate::state::PreviewKind::BibTeX, "BibTeX"),
                (crate::state::PreviewKind::Ris, "RIS"),
            ] {
                let active = self.preview_kind == k;
                if menu_item(
                    ui,
                    pal,
                    if active { Some(IconKind::Check) } else { None },
                    lbl,
                    "",
                    true,
                ) {
                    self.preview_kind = k;
                    self.preview_cache_key.clear();
                    self.show_right_panel = true;
                    self.right_tab = RightTab::Preview;
                }
            }
        });
        if menu_item(
            ui,
            pal,
            Some(IconKind::Refresh),
            "Segarkan Pustaka",
            "F5",
            true,
        ) {
            self.refresh_library_view();
        }
        if menu_item(
            ui,
            pal,
            Some(IconKind::Filter),
            "Reset Semua Filter Pencarian",
            "",
            self.has_active_filters(),
        ) {
            self.reset_filters();
        }
    }

    fn menu_collection(&mut self, ui: &mut egui::Ui, pal: &crate::theme::AppPalette) {
        if menu_item(
            ui,
            pal,
            Some(IconKind::FolderPlus),
            "Koleksi Baru…",
            "",
            true,
        ) {
            self.open_new_collection_dialog(None);
        }
        let active_col = match &self.nav {
            NavSelection::Collection(cid) => Some(cid.clone()),
            _ => None,
        };
        if menu_item(
            ui,
            pal,
            Some(IconKind::FolderPlus),
            "Subkoleksi di Koleksi Aktif…",
            "",
            active_col.is_some(),
        ) {
            self.open_new_collection_dialog(active_col.clone());
        }
        ui.separator();

        if menu_item(
            ui,
            pal,
            Some(IconKind::Library),
            "Semua Referensi",
            "",
            true,
        ) {
            self.navigate_to(NavSelection::All);
        }
        if menu_item(
            ui,
            pal,
            Some(IconKind::Inbox),
            "Belum Dikoleksikan",
            "",
            true,
        ) {
            self.navigate_to(NavSelection::Unfiled);
        }
        if menu_item(
            ui,
            pal,
            Some(IconKind::Clock),
            "Terakhir Ditambahkan",
            "",
            true,
        ) {
            self.navigate_to(NavSelection::Recent);
        }
        if menu_item(
            ui,
            pal,
            Some(IconKind::ShieldAlert),
            "Retraksi & Peringatan",
            "",
            true,
        ) {
            self.navigate_to(NavSelection::Retractions);
        }
        if menu_item(ui, pal, Some(IconKind::Trash), "Sampah", "", true) {
            self.navigate_to(NavSelection::Trash);
        }
        ui.separator();

        let ids = self.action_ids();
        if let Some(cid) = active_col {
            let cname = self
                .collections
                .iter()
                .find(|c| c.id == cid)
                .map(|c| c.name.clone())
                .unwrap_or_default();
            if menu_item(
                ui,
                pal,
                Some(IconKind::Inbox),
                "Keluarkan Terpilih dari Koleksi Aktif",
                "",
                !ids.is_empty(),
            ) {
                self.remove_ids_from_collection(&ids, &cid);
            }
            if menu_item(
                ui,
                pal,
                Some(IconKind::Pen),
                &format!("Ganti Nama '{cname}'…"),
                "",
                true,
            ) {
                self.rename_collection_id = Some(cid.clone());
                self.rename_collection_input = cname.clone();
                self.rename_collection_open = true;
            }
            if menu_item(
                ui,
                pal,
                Some(IconKind::Trash),
                &format!("Hapus Koleksi '{cname}'…"),
                "",
                true,
            ) {
                self.delete_collection_confirm = Some((cid.clone(), cname));
            }
        } else {
            let _ = menu_item(
                ui,
                pal,
                Some(IconKind::Inbox),
                "Keluarkan Terpilih dari Koleksi Aktif",
                "",
                false,
            );
            let _ = menu_item(
                ui,
                pal,
                Some(IconKind::Pen),
                "Ganti Nama Koleksi…",
                "",
                false,
            );
            let _ = menu_item(
                ui,
                pal,
                Some(IconKind::Trash),
                "Hapus Koleksi Aktif…",
                "",
                false,
            );
        }
        ui.separator();
        if menu_item(
            ui,
            pal,
            Some(IconKind::Trash),
            "Kosongkan Sampah…",
            "",
            self.trash_count > 0,
        ) {
            self.empty_trash_confirm_open = true;
        }
    }

    fn menu_word(&mut self, ui: &mut egui::Ui, pal: &crate::theme::AppPalette) {
        ui.label(
            RichText::new(&self.hotkey_info)
                .size(11.5)
                .color(pal.text_secondary),
        );
        ui.separator();
        if menu_item(
            ui,
            pal,
            Some(IconKind::Quote),
            "Buka Quick Citation Picker",
            "",
            true,
        ) {
            self.open_quick_picker();
        }
        let ids = self.action_ids();
        if menu_item(
            ui,
            pal,
            Some(IconKind::Word),
            "Sisipkan Referensi Terpilih ke Word",
            "",
            !ids.is_empty(),
        ) {
            self.insert_selected_into_word();
        }
        if menu_item(
            ui,
            pal,
            Some(IconKind::Refresh),
            "Perbarui Sitasi & Daftar Pustaka di Word",
            "",
            true,
        ) {
            self.refresh_word_bibliography();
        }
        ui.separator();
        if menu_item(
            ui,
            pal,
            Some(IconKind::FileText),
            "Audit Dokumen .docx…",
            "",
            true,
        ) {
            self.open_tools_tab(ToolsTab::AuditDocx);
        }
        if menu_item(
            ui,
            pal,
            Some(IconKind::Pen),
            "Clean Copy (Hilangkan Field CSL)…",
            "",
            true,
        ) {
            self.open_tools_tab(ToolsTab::CleanCopy);
        }
        if menu_item(
            ui,
            pal,
            Some(IconKind::Book),
            "Traveling Library…",
            "",
            true,
        ) {
            self.open_tools_tab(ToolsTab::TravelingLibrary);
        }
        ui.label(
            RichText::new("Operasi Word berjalan melalui Word Bridge asli (1 UndoRecord).")
                .size(10.5)
                .color(pal.text_secondary),
        );
    }

    fn menu_tools(&mut self, ui: &mut egui::Ui, pal: &crate::theme::AppPalette) {
        let ids = self.action_ids();
        if menu_item(
            ui,
            pal,
            Some(IconKind::ShieldAlert),
            "Verifikasi Metadata Terpilih…",
            "",
            !ids.is_empty(),
        ) {
            self.open_verify_for_ids(&ids);
        }
        if menu_item(
            ui,
            pal,
            Some(IconKind::Copy),
            "Pindai & Gabungkan Duplikat…",
            "",
            true,
        ) {
            self.load_duplicates_into_merger();
        }
        ui.separator();
        if menu_item(
            ui,
            pal,
            Some(IconKind::Import),
            "Impor & Migrasi (BibTeX, RIS, Zotero)…",
            "",
            true,
        ) {
            self.open_tools_tab(ToolsTab::ImportMigrate);
        }
        if menu_item(
            ui,
            pal,
            Some(IconKind::Export),
            "Ekspor Pustaka & Sinkronisasi…",
            "",
            true,
        ) {
            self.open_tools_tab(ToolsTab::ExportLibrary);
        }
        if menu_item(
            ui,
            pal,
            Some(IconKind::FilePdf),
            "Audit Dokumen .docx…",
            "",
            true,
        ) {
            self.open_tools_tab(ToolsTab::AuditDocx);
        }
        if menu_item(ui, pal, Some(IconKind::Pen), "Clean Copy…", "", true) {
            self.open_tools_tab(ToolsTab::CleanCopy);
        }
        if menu_item(
            ui,
            pal,
            Some(IconKind::Book),
            "Traveling Library…",
            "",
            true,
        ) {
            self.open_tools_tab(ToolsTab::TravelingLibrary);
        }
        if menu_item(
            ui,
            pal,
            Some(IconKind::ShieldAlert),
            "Basis Data Retraksi…",
            "",
            true,
        ) {
            self.open_tools_tab(ToolsTab::Retractions);
        }
        ui.separator();
        if menu_item(ui, pal, Some(IconKind::Settings), "Pengaturan…", "", true) {
            self.open_settings_modal();
        }
    }

    fn menu_help(&mut self, ui: &mut egui::Ui, pal: &crate::theme::AppPalette) {
        if menu_item(
            ui,
            pal,
            Some(IconKind::Keyboard),
            "Pintasan Keyboard…",
            "",
            true,
        ) {
            self.shortcuts_open = true;
        }
        ui.separator();
        ui.label(
            RichText::new("Tips: seret file .pdf, .bib, atau .ris langsung ke jendela.")
                .size(11.5)
                .color(pal.text_secondary),
        );
        ui.label(
            RichText::new("Ikon 100% vektor asli Rust — tanpa CDN/emoji.")
                .size(11.5)
                .color(pal.text_secondary),
        );
        ui.separator();
        if menu_item(ui, pal, Some(IconKind::Info), "Tentang SitasiRS…", "", true) {
            self.about_open = true;
        }
    }

    pub(crate) fn ui_main_toolbar(&mut self, ui: &mut egui::Ui) {
        let pal = palette_for(self.cfg.theme);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;

            if icon_tool_button(
                ui,
                &pal,
                IconKind::Search,
                "Fokus ke pencarian referensi (Ctrl+F)",
                true,
                false,
            )
            .clicked()
            {
                self.focus_search_requested = true;
            }
            if icon_tool_button(
                ui,
                &pal,
                IconKind::PanelLeft,
                if self.show_left_panel {
                    "Sembunyikan Sidebar Kiri"
                } else {
                    "Tampilkan Sidebar Kiri"
                },
                true,
                self.show_left_panel,
            )
            .clicked()
            {
                self.show_left_panel = !self.show_left_panel;
            }

            ui.add_space(2.0);
            if label_tool_button(ui, &pal, IconKind::Globe, "Quick Add", true, true)
                .on_hover_text(
                    "Tambah referensi dari DOI, PMID, URL DOI, atau judul artikel (Ctrl+Shift+A)",
                )
                .clicked()
            {
                self.open_quick_add_modal(None);
            }
            if label_tool_button(ui, &pal, IconKind::Plus, "Manual", true, false)
                .on_hover_text(
                    "Tambah referensi secara manual lewat formulir lengkap (Ctrl+Shift+M)",
                )
                .clicked()
            {
                self.open_manual_add_window();
            }

            ui.separator();

            if icon_tool_button(
                ui,
                &pal,
                IconKind::FilePdf,
                "Impor file PDF (bisa multi-file atau seret ke sini)",
                true,
                false,
            )
            .clicked()
            {
                self.open_import_pdf_picker();
            }
            if icon_tool_button(
                ui,
                &pal,
                IconKind::Import,
                "Impor BibTeX / RIS / EndNote / CSL-JSON",
                true,
                false,
            )
            .clicked()
            {
                self.open_import_reference_picker();
            }

            ui.separator();

            let ids = self.action_ids();
            let has_sel = !ids.is_empty();
            if icon_tool_button(
                ui,
                &pal,
                IconKind::Word,
                "Sisipkan referensi terpilih ke Microsoft Word",
                has_sel,
                true,
            )
            .clicked()
            {
                self.insert_selected_into_word();
            }
            if icon_tool_button(
                ui,
                &pal,
                IconKind::Quote,
                "Buka Quick Citation Picker (pilih sitasi lalu sisip ke Word)",
                true,
                false,
            )
            .clicked()
            {
                self.open_quick_picker();
            }
            if icon_tool_button(
                ui,
                &pal,
                IconKind::Copy,
                "Salin sitasi ke clipboard (Ctrl+Shift+C)",
                has_sel,
                false,
            )
            .clicked()
            {
                self.copy_citation_to_clipboard(ui.ctx());
            }
            if icon_tool_button(
                ui,
                &pal,
                IconKind::Export,
                "Ekspor referensi terpilih sebagai BibTeX…",
                has_sel,
                false,
            )
            .clicked()
            {
                self.export_ids_to_file(&ids, ReferenceFormat::Bibtex);
            }
            if icon_tool_button(
                ui,
                &pal,
                IconKind::ShieldAlert,
                "Verifikasi metadata referensi terpilih secara online",
                has_sel,
                false,
            )
            .clicked()
            {
                self.open_verify_for_ids(&ids);
            }

            ui.separator();

            if icon_tool_button(
                ui,
                &pal,
                IconKind::Refresh,
                "Refresh daftar pustaka & hitung ulang (F5)",
                true,
                false,
            )
            .clicked()
            {
                self.refresh_library_view();
            }
            if icon_tool_button(
                ui,
                &pal,
                IconKind::Database,
                "Pindai & gabungkan referensi duplikat",
                true,
                false,
            )
            .clicked()
            {
                self.load_duplicates_into_merger();
            }

            let avail = ui.available_width();
            if avail > 190.0 {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if icon_tool_button(
                        ui,
                        &pal,
                        IconKind::PanelRight,
                        if self.show_right_panel {
                            "Sembunyikan Panel Detail Kanan"
                        } else {
                            "Tampilkan Panel Detail Kanan"
                        },
                        true,
                        self.show_right_panel,
                    )
                    .clicked()
                    {
                        self.show_right_panel = !self.show_right_panel;
                    }
                    if icon_tool_button(
                        ui,
                        &pal,
                        IconKind::Settings,
                        "Pengaturan & Kredensial API",
                        true,
                        false,
                    )
                    .clicked()
                    {
                        self.open_settings_modal();
                    }
                    if has_sel && ui.available_width() > 80.0 {
                        ui.label(
                            RichText::new(format!("{} dipilih", self.checked_ids.len().max(1)))
                                .size(12.0)
                                .color(pal.accent),
                        );
                    }
                });
            }
        });
    }

    pub(crate) fn ui_status_bar(&mut self, ui: &mut egui::Ui) {
        let pal = palette_for(self.cfg.theme);
        let w = ui.available_width().max(60.0);
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 20.0), Sense::hover());
        let cy = rect.center().y;

        let busy = self.worker.pending > 0 || self.pdf_analyze_in_flight;
        let dot_color = if busy { pal.needs_review } else { pal.verified };
        ui.painter()
            .circle_filled(egui::Pos2::new(rect.left() + 8.0, cy), 3.5, dot_color);

        let ver_str = concat!("v", env!("CARGO_PKG_VERSION"));
        let right_txt = format!(
            "{} dari {} item  •  {}  •  SitasiRS {}",
            self.visible_refs.len(),
            self.scope_refs.len(),
            self.current_nav_title(),
            ver_str
        );
        let rfont = egui::FontId::proportional(11.5);
        let rg = ui
            .painter()
            .layout_no_wrap(right_txt, rfont.clone(), pal.text_secondary);
        let right_w = rg.size().x;

        let status_max_w = (w - right_w - 36.0).max(40.0);
        let sfont = egui::FontId::proportional(11.5);
        let smsg = ellipsize_text(ui.painter(), &self.status_message, &sfont, status_max_w);
        let sg = ui.painter().layout_no_wrap(smsg, sfont, pal.text_main);
        ui.painter().galley(
            egui::Pos2::new(rect.left() + 17.0, cy - sg.size().y * 0.5),
            sg,
            pal.text_main,
        );

        if right_w + 24.0 < w {
            ui.painter().galley(
                egui::Pos2::new(rect.right() - 8.0 - rg.size().x, cy - rg.size().y * 0.5),
                rg,
                pal.text_secondary,
            );
        }
        resp.on_hover_text(&self.status_message);
    }

    pub(crate) fn handle_keyboard_shortcuts(&mut self, ctx: &egui::Context) {
        let consume = |sc: KeyboardShortcut| -> bool { ctx.input_mut(|i| i.consume_shortcut(&sc)) };

        let sc_quick_add = KeyboardShortcut::new(Modifiers::COMMAND | Modifiers::SHIFT, Key::A);
        let sc_manual = KeyboardShortcut::new(Modifiers::COMMAND | Modifiers::SHIFT, Key::M);
        let sc_search = KeyboardShortcut::new(Modifiers::COMMAND, Key::F);
        let sc_copy_cit = KeyboardShortcut::new(Modifiers::COMMAND | Modifiers::SHIFT, Key::C);
        let sc_undo = KeyboardShortcut::new(Modifiers::COMMAND, Key::Z);
        let sc_redo = KeyboardShortcut::new(Modifiers::COMMAND, Key::Y);
        let sc_redo2 = KeyboardShortcut::new(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z);

        if consume(sc_search) {
            self.focus_search_requested = true;
        }
        if !self.any_modal_open() {
            if consume(sc_quick_add) {
                self.open_quick_add_modal(None);
            }
            if consume(sc_manual) {
                self.open_manual_add_window();
            }
            if consume(sc_copy_cit) {
                self.copy_citation_to_clipboard(ctx);
            }
            if !ctx.text_edit_focused() {
                if consume(sc_undo) {
                    self.undo_action();
                }
                if consume(sc_redo) || consume(sc_redo2) {
                    self.redo_action();
                }
                if ctx.input(|i| i.key_pressed(Key::F5)) {
                    self.refresh_library_view();
                }
                if ctx.input(|i| i.key_pressed(Key::ArrowDown)) {
                    self.step_selection(ctx, 1);
                } else if ctx.input(|i| i.key_pressed(Key::ArrowUp)) {
                    self.step_selection(ctx, -1);
                }
                if ctx.input(|i| i.key_pressed(Key::Enter)) && self.selected_ref.is_some() {
                    self.show_right_panel = true;
                    self.right_tab = RightTab::Details;
                }
                if ctx.input(|i| i.key_pressed(Key::Delete)) {
                    let ids = self.action_ids();
                    if matches!(self.nav, NavSelection::Trash) {
                        self.confirm_perm_delete_ids = ids;
                    } else {
                        self.move_ids_to_trash(&ids);
                    }
                }
            }
        }

        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            if self.shortcuts_open {
                self.shortcuts_open = false;
            } else if self.about_open {
                self.about_open = false;
            } else if !self.any_modal_open() && !self.search_query.is_empty() {
                self.reset_filters();
            }
        }
    }

    fn step_selection(&mut self, ctx: &egui::Context, delta: isize) {
        if self.visible_refs.is_empty() {
            return;
        }
        let cur = self
            .selected_id
            .as_ref()
            .and_then(|id| self.visible_refs.iter().position(|r| &r.id == id))
            .unwrap_or(0);
        let n = self.visible_refs.len() as isize;
        let next = (cur as isize + delta).clamp(0, n - 1) as usize;
        let id = self.visible_refs[next].id.clone();
        self.checked_ids.clear();
        self.checked_ids.insert(id.clone());
        self.sel_anchor = Some(next);
        self.select_reference(Some(id));
        self.pending_scroll_row = Some(next);
        ctx.request_repaint();
    }
}

fn short_style_label(id: &str) -> String {
    id.trim_end_matches(".csl").to_string()
}
