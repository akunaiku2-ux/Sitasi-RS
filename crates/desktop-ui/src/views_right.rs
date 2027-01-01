//! Panel kanan inspektor bergaya editorial "Naskah":
//! - Tab Preview: kartu kutipan beraksen kiri untuk sitasi/daftar pustaka read-only (Label selectable),
//!   aksi Salin, Verifikasi, Buka/Unduh PDF, koleksi anggota + Keluarkan + ComboBox khusus non-anggota, dan Tag.
//! - Tab Notes: catatan per halaman dengan kutipan & sitasi otomatis, tersusun dalam kartu rapi.
//! - Tab Details: formulir metadata terstruktur yang responsif dan lampiran PDF.

use std::path::PathBuf;

use egui::{Align, Frame, Label, Layout, Pos2, Rect, RichText, Sense, Stroke, Ui, Vec2};
use sitasirs_core_model::{RetractionStatus, UiLanguage};

use crate::app::SitasiRsApp;
use crate::file_picker::{pick_file, supports_native_dialog};
use crate::i18n::tr;
use crate::icons::{IconKind, icon_for_item_type, paint_icon, paint_status_dot};
use crate::logic::parse_hex_color;
use crate::state::{EditForm, NavSelection, PICKABLE_ITEM_TYPES, PreviewKind, RightTab};
use crate::theme::{AppPalette, palette_for, verification_color, verification_status_label};
use crate::widgets::{label_tool_button, mix_color, primary_button, secondary_button, tab_button};
use crate::worker::WorkerJob;

pub(crate) fn form_label(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).size(12.0).strong());
}

pub(crate) fn form_field(ui: &mut Ui, label: &str, val: &mut String) {
    form_label(ui, label);
    ui.add(egui::TextEdit::singleline(val).desired_width(ui.available_width()));
}

pub(crate) fn render_edit_form_fields(
    ui: &mut Ui,
    form: &mut EditForm,
    id_salt: &str,
    lang: UiLanguage,
) {
    form_label(ui, tr(lang, "Judul"));
    ui.add(
        egui::TextEdit::multiline(&mut form.title)
            .desired_rows(3)
            .desired_width(ui.available_width()),
    );

    form_label(ui, tr(lang, "Penulis"));
    ui.add(
        egui::TextEdit::multiline(&mut form.authors_text)
            .desired_rows(3)
            .desired_width(ui.available_width()),
    );
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(tr(
                lang,
                "Satu nama penulis per baris (contoh: Mukhlis, A.).",
            ))
            .size(11.0)
            .color(ui.visuals().weak_text_color()),
        );
        if ui
            .small_button(tr(lang, "Tukar Nama"))
            .on_hover_text(tr(
                lang,
                "Balik urutan nama depan dan belakang setiap baris penulis.",
            ))
            .clicked()
        {
            form.authors_text = swap_authors_text(&form.authors_text);
        }
    });

    form_label(ui, tr(lang, "Jenis Referensi"));
    egui::ComboBox::from_id_salt(format!("{id_salt}_item_type"))
        .width(ui.available_width().max(120.0))
        .selected_text(form.item_type.as_str())
        .show_ui(ui, |ui| {
            ui.set_min_width(180.0);
            for it in PICKABLE_ITEM_TYPES {
                ui.selectable_value(&mut form.item_type, *it, it.as_str());
            }
        });

    ui.columns(2, |cols| {
        form_field(&mut cols[0], tr(lang, "Tahun"), &mut form.year_text);
        form_field(&mut cols[1], tr(lang, "Volume"), &mut form.volume);
    });
    ui.columns(2, |cols| {
        form_field(&mut cols[0], "Nomor (Issue)", &mut form.issue);
        form_field(&mut cols[1], tr(lang, "Halaman"), &mut form.pages);
    });

    form_field(
        ui,
        tr(lang, "Jurnal / Buku / Konferensi"),
        &mut form.container_title,
    );
    form_field(ui, tr(lang, "Penerbit"), &mut form.publisher);
    form_field(ui, "DOI", &mut form.doi);
    form_field(ui, tr(lang, "URL"), &mut form.url);
    form_field(ui, tr(lang, "ISBN"), &mut form.isbn);
    form_field(ui, tr(lang, "Citekey"), &mut form.citekey);
    form_field(ui, tr(lang, "Bahasa (mis. id / en)"), &mut form.language);
    form_field(
        ui,
        tr(lang, "Tag (pisahkan dengan koma)"),
        &mut form.tags_text,
    );

    form_label(ui, tr(lang, "Abstrak"));
    ui.add(
        egui::TextEdit::multiline(&mut form.abstract_text)
            .desired_rows(4)
            .desired_width(ui.available_width()),
    );
}

fn card_frame(pal: &AppPalette) -> Frame {
    Frame::NONE
        .fill(pal.bg_sidebar)
        .stroke(Stroke::new(1.0, pal.border))
        .corner_radius(6_u8)
        .inner_margin(egui::Margin::same(12))
}

fn section_title(ui: &mut Ui, text: &str, pal: &AppPalette) {
    ui.add_space(12.0);
    ui.label(RichText::new(text).size(13.0).strong().color(pal.text_main));
    ui.separator();
    ui.add_space(4.0);
}

impl SitasiRsApp {
    pub(crate) fn ui_right_panel(&mut self, ui: &mut Ui) {
        let lang = self.cfg.language;
        let pal = palette_for(self.cfg.theme);

        let Some(r) = self.selected_ref.clone() else {
            let h = ui.available_height().max(160.0);
            ui.allocate_ui_with_layout(
                Vec2::new(ui.available_width(), h),
                Layout::top_down(Align::Center),
                |ui| {
                    ui.add_space((h * 0.2).min(80.0));
                    let (irect, _) =
                        ui.allocate_exact_size(Vec2::new(40.0, 40.0), Sense::hover());
                    paint_icon(ui.painter(), irect, IconKind::FileText, pal.text_secondary);
                    ui.label(
                        RichText::new(tr(lang, "Tidak ada referensi terpilih."))
                            .size(14.0)
                            .strong()
                            .color(pal.text_main),
                    );
                    ui.add_space(6.0);
                    ui.add(
                        Label::new(
                            RichText::new(tr(
                                lang,
                                "Pilih salah satu referensi pada tabel di tengah untuk melihat pratinjau sitasi, menulis catatan per halaman PDF, atau mengedit metadata.",
                            ))
                            .size(12.0)
                            .color(pal.text_secondary),
                        )
                        .wrap()
                        .sense(Sense::hover()),
                    );
                    ui.add_space(14.0);
                    if label_tool_button(
                        ui,
                        &pal,
                        IconKind::Globe,
                        tr(lang, "Quick Add"),
                        true,
                        true,
                    )
                    .clicked()
                    {
                        self.open_quick_add_modal(None);
                    }
                    ui.add_space(6.0);
                    if label_tool_button(
                        ui,
                        &pal,
                        IconKind::Plus,
                        tr(lang, "Tambah Manual"),
                        true,
                        false,
                    )
                    .clicked()
                    {
                        self.open_manual_add_window();
                    }
                },
            );
            return;
        };

        // Header judul & status tetap di atas panel kanan (tinggi adaptif terukur ~66 px, tidak menimpa tab).
        let retracted = r.retraction_status != RetractionStatus::None;
        card_frame(&pal).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                paint_status_dot(ui, verification_color(&pal, &r), 4.5);
                let st = if retracted {
                    tr(lang, "Retraksi")
                } else {
                    tr(lang, verification_status_label(&r))
                };
                ui.label(RichText::new(st).size(11.5).strong().color(if retracted {
                    pal.unresolved
                } else {
                    pal.text_main
                }));
                let (it_rect, _) = ui.allocate_exact_size(Vec2::new(18.0, 18.0), Sense::hover());
                paint_icon(
                    ui.painter(),
                    Rect::from_center_size(
                        Pos2::new(it_rect.center().x, it_rect.center().y),
                        Vec2::new(14.0, 14.0),
                    ),
                    icon_for_item_type(&r.item_type),
                    pal.accent,
                );
                ui.colored_label(
                    pal.text_secondary,
                    crate::widgets::item_type_display_label(&r.item_type, lang),
                );
            });
            let title_short: String = {
                let trimmed: String = r.title.chars().take(150).collect();
                if r.title.chars().count() > 150 {
                    format!("{trimmed}…")
                } else {
                    trimmed
                }
            };
            ui.add(
                Label::new(RichText::new(title_short).size(13.0).color(pal.text_main))
                    .wrap()
                    .sense(Sense::hover()),
            )
            .on_hover_text(&r.title);
        });
        ui.add_space(4.0);

        // Bar navigasi tab
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            if tab_button(
                ui,
                &pal,
                tr(lang, "Pratinjau"),
                self.right_tab == RightTab::Preview,
            ) {
                self.right_tab = RightTab::Preview;
            }
            if tab_button(
                ui,
                &pal,
                tr(lang, "Catatan"),
                self.right_tab == RightTab::Notes,
            ) {
                self.right_tab = RightTab::Notes;
            }
            if tab_button(
                ui,
                &pal,
                tr(lang, "Detail & Edit"),
                self.right_tab == RightTab::Details,
            ) {
                self.right_tab = RightTab::Details;
            }
        });
        ui.separator();

        match self.right_tab {
            RightTab::Preview => self.right_preview_tab(ui, &pal, &r),
            RightTab::Notes => self.right_notes_tab(ui, &pal, lang, &r),
            RightTab::Details => self.right_details_tab(ui, &pal, lang, &r),
        }
    }

    fn right_preview_tab(
        &mut self,
        ui: &mut Ui,
        pal: &AppPalette,
        r: &sitasirs_core_model::Reference,
    ) {
        let lang = self.cfg.language;
        if r.retraction_status != RetractionStatus::None {
            Frame::NONE
                .fill(pal.bg_main)
                .stroke(Stroke::new(1.5, pal.unresolved))
                .corner_radius(4_u8)
                .inner_margin(egui::Margin::same(6))
                .show(ui, |ui| {
                    ui.add(
                        Label::new(
                            RichText::new(format!(
                                "{} {}",
                                tr(lang, "PERINGATAN RETRAKSI:"),
                                if r.retraction_note.trim().is_empty() {
                                    tr(
                                        lang,
                                        "Artikel ini memiliki status retraksi/pernyataan kekhawatiran.",
                                    )
                                } else {
                                    r.retraction_note.as_str()
                                }
                            ))
                            .size(11.5)
                            .strong()
                            .color(pal.unresolved),
                        )
                        .wrap()
                        .sense(Sense::hover()),
                    );
                });
            ui.add_space(4.0);
        }

        egui::ScrollArea::vertical()
            .id_salt("right_preview_main_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 8.0;

                self.rebuild_preview_cache(r);

                ui.horizontal(|ui| {
                    egui::ComboBox::from_id_salt("preview_kind_cb")
                        .width(172.0)
                        .truncate()
                        .selected_text(RichText::new(tr(lang, self.preview_kind_label())).size(12.0))
                        .show_ui(ui, |ui| {
                            for (k, lbl) in [
                                (PreviewKind::Citation, "Sitasi (in-text)"),
                                (PreviewKind::Bibliography, "Daftar Pustaka"),
                                (PreviewKind::BibTeX, "BibTeX"),
                                (PreviewKind::Ris, "RIS"),
                            ] {
                                ui.selectable_value(&mut self.preview_kind, k, tr(lang, lbl));
                            }
                        });
                    if secondary_button(ui, pal, tr(lang, "Salin"), true).clicked() {
                        let txt_to_copy = self.preview_text.clone();
                        ui.ctx().copy_text(txt_to_copy);
                        self.show_toast(tr(lang, "Teks pratinjau disalin ke papan klip.").to_string());
                    }
                });

                let prev_kind = self.preview_kind;
                let body_rt = if matches!(prev_kind, PreviewKind::BibTeX | PreviewKind::Ris) {
                    RichText::new(&self.preview_text)
                        .monospace()
                        .size(11.0)
                        .color(pal.text_main)
                } else {
                    RichText::new(&self.preview_text)
                        .size(12.8)
                        .color(pal.text_main)
                };
                let q_resp = Frame::NONE
                    .fill(mix_color(pal.bg_main, pal.accent, 0.045))
                    .stroke(Stroke::new(1.0, mix_color(pal.border, pal.accent, 0.22)))
                    .corner_radius(7_u8)
                    .inner_margin(egui::Margin {
                        left: 14,
                        right: 11,
                        top: 10,
                        bottom: 10,
                    })
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.add(
                            Label::new(body_rt)
                                .wrap()
                                .selectable(true)
                                .sense(Sense::click_and_drag()),
                        );
                    });
                let qr = q_resp.response.rect;
                ui.painter().rect_filled(
                    Rect::from_min_max(
                        Pos2::new(qr.left() + 1.0, qr.top() + 7.0),
                        Pos2::new(qr.left() + 4.5, qr.bottom() - 7.0),
                    ),
                    2.0,
                    pal.accent,
                );
                if !self.preview_layout_note.is_empty() {
                    ui.label(
                        RichText::new(&self.preview_layout_note)
                            .size(11.0)
                            .color(pal.text_secondary),
                    );
                }

                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                    if label_tool_button(ui, pal, IconKind::Pen, tr(lang, "Edit Metadata"), true, true)
                        .clicked()
                    {
                        self.right_tab = RightTab::Details;
                    }
                    let has_pdf = self.pdf_ref_ids.contains(&r.id);
                    if label_tool_button(
                        ui,
                        pal,
                        IconKind::FilePdf,
                        tr(lang, "Buka PDF"),
                        has_pdf,
                        false,
                    )
                    .on_hover_text(tr(
                        lang,
                        if has_pdf {
                            "Buka lampiran PDF referensi ini di pembaca PDF SitasiRS"
                        } else {
                            "Referensi ini belum punya lampiran PDF. Lampirkan PDF dari tab Detail & Edit atau unduh Open Access."
                        },
                    ))
                    .clicked()
                    {
                        self.open_pdf_for_selected();
                    }
                });

                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
                    if label_tool_button(ui, pal, IconKind::ShieldAlert, tr(lang, "Verifikasi Metadata…"), true, false)
                        .on_hover_text(tr(lang, "Bandingkan metadata referensi ini dengan katalog online"))
                        .clicked()
                    {
                        self.open_verify_for_selected();
                    }
                    let has_url = !r.doi.trim().is_empty() || !r.url.trim().is_empty();
                    if label_tool_button(ui, pal, IconKind::Link, tr(lang, "Buka Artikel"), has_url, false)
                        .on_hover_text(tr(
                            lang,
                            "Membuka DOI atau URL artikel di peramban default",
                        ))
                        .clicked()
                    {
                        self.open_selected_doi_in_browser(ui.ctx());
                    }
                });

                if secondary_button(ui, pal, tr(lang, "Unduh PDF Open Access"), true)
                    .on_hover_text(tr(
                        lang,
                        "Mencari PDF akses terbuka resmi melalui Unpaywall dan OpenAlex",
                    ))
                    .clicked()
                {
                    if r.doi.trim().is_empty() {
                        self.show_toast(
                            tr(
                                lang,
                                "Referensi ini belum memiliki DOI — isi DOI di Detail & Edit agar pencarian PDF Open Access dapat berjalan.",
                            )
                            .to_string(),
                        );
                    } else {
                        let dir = self.layout.cache_dir().join("oa_download");
                        let _ = std::fs::create_dir_all(&dir);
                        let stem = if r.citekey.trim().is_empty() {
                            "oa".to_string()
                        } else {
                            sitasirs_pdf_pipeline::sanitize_windows_stem(&r.citekey)
                        };
                        let dest_pdf = dir.join(format!("{stem}.pdf"));
                        self.status_message =
                            "Mencari & mengunduh PDF Open Access legal (Unpaywall → OpenAlex → halaman artikel) di latar belakang..."
                                .to_string();
                        self.worker.submit(WorkerJob::DownloadOa {
                            reference: r.clone(),
                            creds: self.lookup_creds(),
                            max_pdf_mb: self.cfg.max_pdf_download_mb,
                            dest_pdf,
                            max_http_response_mb: self.cfg.max_http_response_mb,
                            http_timeout_seconds: self.cfg.http_timeout_seconds,
                        });
                    }
                }

                // Bagian Koleksi: hanya anggota ditampilkan sebagai chip/baris dengan aksi Keluarkan,
                // ditambah satu ComboBox yang hanya menawarkan koleksi non-anggota!
                section_title(ui, tr(lang, "Koleksi"), pal);
                let member_ids = self.db.reference_collection_ids(&r.id).unwrap_or_default();
                let mut members: Vec<_> = self
                    .collections
                    .iter()
                    .filter(|c| member_ids.contains(&c.id))
                    .cloned()
                    .collect();
                members.sort_by_key(|c| c.name.to_lowercase());

                if members.is_empty() {
                    ui.label(
                        RichText::new(tr(lang, "Belum masuk ke koleksi mana pun."))
                            .size(11.5)
                            .color(pal.text_secondary),
                    );
                }

                let mut remove_cid: Option<String> = None;
                let mut open_cid: Option<String> = None;
                for col in &members {
                    Frame::NONE
                        .fill(pal.bg_sidebar)
                        .stroke(Stroke::new(1.0, pal.border))
                        .corner_radius(4_u8)
                        .inner_margin(egui::Margin::symmetric(6, 3))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                let (fr, _) = ui.allocate_exact_size(Vec2::new(16.0, 18.0), Sense::hover());
                                paint_icon(ui.painter(), fr.shrink(1.0), IconKind::Folder, pal.accent);
                                let lw = (ui.available_width() - 72.0).max(30.0);
                                let lbl_resp = ui.add_sized(
                                    Vec2::new(lw, 20.0),
                                    Label::new(
                                        RichText::new(&col.name).size(12.0).color(pal.text_main),
                                    )
                                    .truncate()
                                    .sense(Sense::click()),
                                );
                                if lbl_resp
                                    .on_hover_text(format!(
                                        "{} '{}'",
                                        tr(lang, "Buka koleksi di tengah:"),
                                        col.name
                                    ))
                                    .clicked()
                                {
                                    open_cid = Some(col.id.clone());
                                }
                                if ui
                                    .small_button(tr(lang, "Keluarkan"))
                                    .on_hover_text(tr(
                                        lang,
                                        "Keluarkan referensi dari koleksi ini. Item tetap ada di Semua Referensi.",
                                    ))
                                    .clicked()
                                {
                                    remove_cid = Some(col.id.clone());
                                }
                            });
                        });
                    ui.add_space(2.0);
                }
                if let Some(cid) = remove_cid {
                    self.remove_ids_from_collection(std::slice::from_ref(&r.id), &cid);
                }
                if let Some(cid) = open_cid {
                    self.navigate_to(NavSelection::Collection(cid));
                }

                let non_members: Vec<(String, String)> = self
                    .collections
                    .iter()
                    .filter(|c| !member_ids.contains(&c.id))
                    .map(|c| (c.id.clone(), c.name.clone()))
                    .collect();
                let mut add_pick: Option<(String, String)> = None;
                egui::ComboBox::from_id_salt(format!("right_add_col_{}", r.id))
                    .width(ui.available_width().clamp(120.0, 320.0))
                    .selected_text(
                        RichText::new(tr(
                            lang,
                            if non_members.is_empty() {
                                "Sudah di semua koleksi"
                            } else {
                                "+ Tambah ke koleksi…"
                            },
                        ))
                        .size(12.0),
                    )
                    .show_ui(ui, |ui| {
                        ui.set_min_width(200.0);
                        for (cid, cname) in &non_members {
                            if ui.button(cname).clicked() {
                                add_pick = Some((cid.clone(), cname.clone()));
                                ui.close();
                            }
                        }
                    });
                if let Some((cid, cname)) = add_pick {
                    self.add_ids_to_collection(std::slice::from_ref(&r.id), &cid);
                    self.status_message = format!(
                        "{} '{cname}'.",
                        tr(lang, "Referensi ditambahkan ke koleksi")
                    );
                    // Pastikan kita tidak mengganti nav saat menambah dari panel kanan:
                    self.recompute_visible();
                }

                // Bagian Tag
                section_title(ui, "Tag", pal);
                if r.tags.is_empty() {
                    ui.label(
                        RichText::new(tr(lang, "Belum ada tag pada referensi ini."))
                            .size(11.5)
                            .color(pal.text_secondary),
                    );
                }
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                    for tag in &r.tags {
                        let hex_col = self
                            .tags
                            .iter()
                            .find(|(n, _, _)| n.eq_ignore_ascii_case(tag))
                            .and_then(|(_, hx, _)| parse_hex_color(hx));
                        let dot_col = hex_col.unwrap_or(pal.accent);
                        let btn = egui::Button::new(
                            RichText::new(tag).size(11.5).color(pal.text_main),
                        )
                        .fill(pal.bg_sidebar)
                        .stroke(Stroke::new(1.0, dot_col));
                        if ui
                            .add(btn)
                            .on_hover_text(format!(
                                "{} '{tag}'",
                                tr(lang, "Klik untuk membuka tag")
                            ))
                            .clicked()
                        {
                            self.navigate_to(NavSelection::Tag(tag.clone()));
                        }
                    }
                });
                if ui.small_button(tr(lang, "Ubah daftar Tag…")).clicked() {
                    self.right_tab = RightTab::Details;
                }
            });
    }

    fn right_notes_tab(
        &mut self,
        ui: &mut Ui,
        pal: &AppPalette,
        lang: UiLanguage,
        _r: &sitasirs_core_model::Reference,
    ) {
        egui::ScrollArea::vertical()
            .id_salt("right_notes_main_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 8.0;
                let w = ui.available_width();

                section_title(
                    ui,
                    tr(
                        lang,
                        if self.note_edit_id.is_some() {
                            "Ubah Catatan"
                        } else {
                            "Catatan Baru"
                        },
                    ),
                    pal,
                );

                // Baris nomor halaman (ringkas satu baris, mudah dipahami).
                form_label(ui, tr(lang, "Halaman PDF"));
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    ui.add(egui::DragValue::new(&mut self.note_page_input).range(0..=1_000_000));
                    ui.label(
                        RichText::new(tr(lang, "Isi 0 bila tanpa nomor halaman"))
                            .size(11.0)
                            .color(pal.text_secondary),
                    );
                });
                if self.pdf_reader.open {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        if ui.small_button(tr(lang, "Pakai halaman PDF aktif")).clicked() {
                            self.note_page_input = self.pdf_reader.current_page_1;
                        }
                        ui.label(
                            RichText::new(format!(
                                "{} {}",
                                tr(lang, "Halaman terbuka:"),
                                self.pdf_reader.current_page_1
                            ))
                            .size(11.0)
                            .color(pal.text_secondary),
                        );
                    });
                }

                ui.add_space(4.0);
                form_label(ui, tr(lang, "Kutipan dari teks PDF (opsional)"));
                ui.add(
                    egui::TextEdit::multiline(&mut self.note_quote_input)
                        .desired_rows(2)
                        .desired_width(w.max(80.0)),
                );

                ui.add_space(4.0);
                form_label(ui, tr(lang, "Catatan Anda"));
                ui.add(
                    egui::TextEdit::multiline(&mut self.note_text_input)
                        .desired_rows(3)
                        .desired_width(w.max(80.0)),
                );

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    ui.spacing_mut().interact_size.y = 30.0;
                    let lbl = if self.note_edit_id.is_some() {
                        tr(lang, "Simpan Edit Catatan")
                    } else {
                        tr(lang, "Simpan Catatan")
                    };
                    if primary_button(ui, pal, lbl, true).clicked() {
                        self.save_current_note();
                    }
                    if self.note_edit_id.is_some()
                        && secondary_button(ui, pal, tr(lang, "Batal"), true).clicked()
                    {
                        self.note_edit_id = None;
                        self.note_text_input.clear();
                        self.note_quote_input.clear();
                    }
                });

                section_title(ui, tr(lang, "Catatan Tersimpan"), pal);

                let notes = self.notes_cache.clone();
                let mut del_id: Option<String> = None;
                let mut copy_note = None;
                let mut edit_note = None;
                if notes.is_empty() {
                    ui.label(
                        RichText::new(tr(
                            lang,
                            "Belum ada catatan. Catatan yang Anda tulis dapat dicari dari kotak pencarian pustaka.",
                        ))
                        .size(11.0)
                        .color(pal.text_secondary),
                    );
                }
                for n in &notes {
                    card_frame(pal).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.spacing_mut().item_spacing.y = 8.0;
                        let p_lbl = n
                            .page_number
                            .map(|p| format!("{} {p}", tr(lang, "Halaman")))
                            .unwrap_or_else(|| tr(lang, "Umum (tanpa halaman)").to_string());
                        ui.label(RichText::new(p_lbl).size(11.5).strong().color(pal.accent));
                        if let Some(q) = &n.quoted_text {
                            if !q.trim().is_empty() {
                                ui.add(
                                    Label::new(
                                        RichText::new(format!("\"{q}\""))
                                            .size(12.0)
                                            .italics()
                                            .color(pal.text_secondary),
                                    )
                                    .wrap()
                                    .sense(Sense::hover()),
                                );
                            }
                        }
                        ui.add(
                            Label::new(RichText::new(&n.content_md).size(12.5).color(pal.text_main))
                                .wrap()
                                .sense(Sense::hover()),
                        );
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            if note_action_btn(ui, pal, tr(lang, "Salin"), false)
                                .on_hover_text(tr(
                                    lang,
                                    "Salin kutipan beserta sitasinya ke papan klip",
                                ))
                                .clicked()
                            {
                                copy_note = Some(n.clone());
                            }
                            if note_action_btn(ui, pal, tr(lang, "Edit"), false).clicked() {
                                edit_note = Some(n.clone());
                            }
                            if note_action_btn(ui, pal, tr(lang, "Hapus"), true).clicked() {
                                del_id = Some(n.id.clone());
                            }
                        });
                    });
                    ui.add_space(8.0);
                }
                if let Some(cn) = copy_note {
                    match self.note_quote_with_citation(&cn) {
                        Ok(text) => {
                            ui.ctx().copy_text(text.clone());
                            self.show_toast(tr(lang, "Kutipan dan sitasi disalin.").to_string());
                        }
                        Err(e) => self.status_message = e,
                    }
                }
                if let Some(en) = edit_note {
                    self.start_edit_note(&en);
                }
                if let Some(id) = del_id {
                    self.delete_note_by_id(&id);
                }
            });
    }

    fn right_details_tab(
        &mut self,
        ui: &mut Ui,
        pal: &AppPalette,
        lang: UiLanguage,
        r: &sitasirs_core_model::Reference,
    ) {
        let sel_id_now = self.selected_id.clone();
        if self.edit_form_for != sel_id_now {
            self.edit_form = EditForm::from_reference(r);
            self.edit_form_for = sel_id_now;
        }

        // Bar tombol aksi tetap (sticky) di luar area scroll: sisakan ruang tetap 58 px di bagian bawah.
        let scroll_h = (ui.available_height() - 58.0).max(120.0);
        egui::ScrollArea::vertical()
            .id_salt("right_details_main_scroll")
            .max_height(scroll_h)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                ui.label(
                    RichText::new(tr(
                        lang,
                        "Perubahan metadata disimpan ke pustaka lokal Anda.",
                    ))
                    .size(11.0)
                    .color(pal.text_secondary),
                );
                ui.add_space(4.0);

                egui::CollapsingHeader::new(tr(lang, "Informasi Utama"))
                    .id_salt(("details_grp_main", r.id.clone()))
                    .default_open(true)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.spacing_mut().item_spacing.y = 6.0;
                        form_label(ui, tr(lang, "Judul"));
                        ui.add(
                            egui::TextEdit::multiline(&mut self.edit_form.title)
                                .desired_rows(3)
                                .desired_width(ui.available_width()),
                        );
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            if ui
                                .small_button(tr(lang, "Sentence case"))
                                .on_hover_text(tr(
                                    lang,
                                    "Ubah judul ke huruf kalimat (nama diri & akronim terlindungi).",
                                ))
                                .clicked()
                            {
                                self.edit_form.title =
                                    sitasirs_id_norm::to_sentence_case(&self.edit_form.title);
                            }
                            if ui
                                .small_button(tr(lang, "Title Case"))
                                .on_hover_text(tr(
                                    lang,
                                    "Ubah judul ke huruf kapital awal kata.",
                                ))
                                .clicked()
                            {
                                self.edit_form.title =
                                    sitasirs_id_norm::to_title_case(&self.edit_form.title);
                            }
                        });

                        form_label(ui, tr(lang, "Penulis"));
                        ui.add(
                            egui::TextEdit::multiline(&mut self.edit_form.authors_text)
                                .desired_rows(3)
                                .desired_width(ui.available_width()),
                        );
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(tr(
                                    lang,
                                    "Satu penulis per baris (contoh: Mukhlis, A.).",
                                ))
                                .size(11.0)
                                .color(pal.text_secondary),
                            );
                            if ui
                                .small_button(tr(lang, "Tukar Nama"))
                                .on_hover_text(tr(
                                    lang,
                                    "Balik urutan nama depan dan belakang setiap baris penulis.",
                                ))
                                .clicked()
                            {
                                self.edit_form.authors_text =
                                    swap_authors_text(&self.edit_form.authors_text);
                            }
                        });

                        form_label(ui, tr(lang, "Jenis Referensi"));
                        egui::ComboBox::from_id_salt(("details_item_type", r.id.clone()))
                            .width(ui.available_width().max(120.0))
                            .selected_text(self.edit_form.item_type.as_str())
                            .show_ui(ui, |ui| {
                                ui.set_min_width(180.0);
                                for it in PICKABLE_ITEM_TYPES {
                                    ui.selectable_value(
                                        &mut self.edit_form.item_type,
                                        *it,
                                        it.as_str(),
                                    );
                                }
                            });
                    });
                ui.add_space(4.0);

                egui::CollapsingHeader::new(tr(lang, "Detail Publikasi"))
                    .id_salt(("details_grp_pub", r.id.clone()))
                    .default_open(true)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.spacing_mut().item_spacing.y = 6.0;
                        ui.columns(2, |cols| {
                            form_field(&mut cols[0], tr(lang, "Tahun"), &mut self.edit_form.year_text);
                            form_field(&mut cols[1], tr(lang, "Volume"), &mut self.edit_form.volume);
                        });
                        ui.columns(2, |cols| {
                            form_field(
                                &mut cols[0],
                                tr(lang, "Nomor (Issue)"),
                                &mut self.edit_form.issue,
                            );
                            form_field(
                                &mut cols[1],
                                tr(lang, "Halaman"),
                                &mut self.edit_form.pages,
                            );
                        });
                        form_field(
                            ui,
                            tr(lang, "Jurnal / Buku / Konferensi"),
                            &mut self.edit_form.container_title,
                        );
                        form_field(ui, tr(lang, "Penerbit"), &mut self.edit_form.publisher);
                        form_field(
                            ui,
                            tr(lang, "Bahasa (id / en)"),
                            &mut self.edit_form.language,
                        );
                    });
                ui.add_space(4.0);

                egui::CollapsingHeader::new(tr(lang, "Pengidentifikasi, Tag & Abstrak"))
                    .id_salt(("details_grp_ids", r.id.clone()))
                    .default_open(true)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.spacing_mut().item_spacing.y = 6.0;
                        form_field(ui, "DOI", &mut self.edit_form.doi);
                        form_field(ui, tr(lang, "URL"), &mut self.edit_form.url);
                        form_field(ui, tr(lang, "ISBN"), &mut self.edit_form.isbn);
                        form_field(ui, tr(lang, "Citekey"), &mut self.edit_form.citekey);
                        form_field(
                            ui,
                            tr(lang, "Tag (pisahkan dengan koma)"),
                            &mut self.edit_form.tags_text,
                        );
                        form_label(ui, tr(lang, "Abstrak"));
                        ui.add(
                            egui::TextEdit::multiline(&mut self.edit_form.abstract_text)
                                .desired_rows(4)
                                .desired_width(ui.available_width()),
                        );
                    });
                ui.add_space(4.0);

                egui::CollapsingHeader::new(tr(lang, "Berkas & Lampiran PDF"))
                    .id_salt(("details_grp_pdf", r.id.clone()))
                    .default_open(true)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.spacing_mut().item_spacing.y = 6.0;

                        let atts = self.db.attachments_for(&r.id).unwrap_or_default();
                        if atts.is_empty() {
                            ui.label(
                                RichText::new(tr(lang, "Belum ada PDF yang terlampir."))
                                    .size(11.0)
                                    .color(pal.text_secondary),
                            );
                        } else {
                            for att in &atts {
                                card_frame(pal).show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.spacing_mut().item_spacing.y = 6.0;
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 8.0;
                                        let (fr, _) = ui.allocate_exact_size(
                                            Vec2::new(18.0, 18.0),
                                            Sense::hover(),
                                        );
                                        paint_icon(
                                            ui.painter(),
                                            Rect::from_center_size(
                                                fr.center(),
                                                Vec2::new(14.0, 14.0),
                                            ),
                                            IconKind::FilePdf,
                                            pal.accent,
                                        );
                                        ui.add(
                                            Label::new(
                                                RichText::new(&att.original_filename)
                                                    .size(11.5)
                                                    .color(pal.text_main),
                                            )
                                            .truncate()
                                            .sense(Sense::hover()),
                                        );
                                    });
                                    let size_kb = att.file_size as f64 / 1024.0;
                                    ui.label(
                                        RichText::new(format!("{size_kb:.1} KB"))
                                            .size(11.0)
                                            .color(pal.text_secondary),
                                    )
                                    .on_hover_text(&att.original_filename);
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 6.0;
                                        if note_action_btn(ui, pal, tr(lang, "Buka PDF"), false)
                                            .on_hover_text(tr(lang, "Buka lampiran PDF referensi ini di pembaca PDF SitasiRS"))
                                            .clicked()
                                        {
                                            self.open_pdf_for_selected();
                                        }
                                        if note_action_btn(ui, pal, tr(lang, "Ubah Nama"), false)
                                            .on_hover_text(tr(
                                                lang,
                                                "Ubah nama file PDF sesuai pola nama file yang dipilih",
                                            ))
                                            .clicked()
                                        {
                                            let att_for_msg = att.clone();
                                            match self.rename_pdf_attachment(&att_for_msg, r) {
                                                Ok(Some(updated)) => {
                                                    self.show_toast(format!(
                                                        "{} '{}'.",
                                                        tr(lang, "Nama PDF diubah menjadi"),
                                                        updated.original_filename
                                                    ));
                                                    self.refresh_library_view();
                                                }
                                                Ok(None) => {
                                                    self.status_message = tr(
                                                        lang,
                                                        "Nama file PDF sudah sesuai pola nama yang dipilih.",
                                                    )
                                                    .to_string();
                                                }
                                                Err(e) => {
                                                    self.status_message = e;
                                                }
                                            }
                                        }
                                        if note_action_btn(ui, pal, tr(lang, "Di Folder"), false)
                                            .on_hover_text(tr(lang, "Tampilkan file PDF di folder penyimpanan"))
                                            .clicked()
                                        {
                                            if let Ok(disk_p) =
                                                sitasirs_storage::attachment_disk_path(
                                                    &self.layout,
                                                    att,
                                                )
                                            {
                                                self.reveal_in_file_manager(&disk_p);
                                            }
                                        }
                                    });
                                });
                                ui.add_space(8.0);
                            }
                        }

                        form_label(ui, tr(lang, "Lampirkan PDF baru"));
                        ui.add(
                            egui::TextEdit::singleline(&mut self.attach_pdf_path_input)
                                .hint_text(tr(lang, "Lokasi file PDF dari komputer…"))
                                .desired_width(ui.available_width()),
                        );
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            ui.spacing_mut().interact_size.y = 30.0;
                            if primary_button(ui, pal, tr(lang, "Lampirkan PDF"), true).clicked() {
                                if self.attach_pdf_path_input.trim().is_empty() {
                                    self.status_message = tr(
                                        lang,
                                        "Isi lokasi file PDF terlebih dahulu atau klik Telusuri.",
                                    )
                                    .to_string();
                                } else {
                                    let p =
                                        PathBuf::from(self.attach_pdf_path_input.trim());
                                    self.attach_pdf_to_selected(&p);
                                    self.refresh_sidebar();
                                }
                            }
                            if supports_native_dialog()
                                && secondary_button(ui, pal, tr(lang, "Telusuri…"), true).clicked()
                            {
                                if let Some(p) = pick_file("Pilih PDF", "PDF", &["pdf"]) {
                                    self.attach_pdf_path_input = p.display().to_string();
                                }
                            }
                            if secondary_button(ui, pal, tr(lang, "Dari Downloads"), true).clicked() {
                                if let Some(dl) = sitasirs_core_model::default_downloads_dir() {
                                    if let Some(latest) =
                                        sitasirs_core_model::find_latest_pdf_in_dir(&dl)
                                    {
                                        self.attach_pdf_path_input = latest.display().to_string();
                                        self.show_toast(format!(
                                            "PDF terbaru dipilih: {}",
                                            latest
                                                .file_name()
                                                .and_then(|n| n.to_str())
                                                .unwrap_or("berkas.pdf")
                                        ));
                                    } else {
                                        self.show_toast(
                                            tr(lang, "Tidak ada berkas PDF di folder Downloads.")
                                                .to_string(),
                                        );
                                    }
                                } else {
                                    self.show_toast(
                                        tr(lang, "Folder Downloads tidak ditemukan.").to_string(),
                                    );
                                }
                            }
                        });
                    });
            });

        // Bar tombol sticky di luar `ScrollArea` — selalu terlihat tanpa ikut tergulir:
        ui.separator();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            ui.spacing_mut().interact_size.y = 30.0;
            if primary_button(ui, pal, tr(lang, "Simpan Perubahan"), true).clicked() {
                self.save_edit_form_for_selected();
                self.preview_cache_key.clear();
            }
            if secondary_button(ui, pal, tr(lang, "Batalkan Perubahan"), true).clicked() {
                self.edit_form = EditForm::from_reference(r);
                self.status_message =
                    tr(lang, "Formulir dikembalikan ke metadata tersimpan.").to_string();
            }
        });
    }
}

fn note_action_btn(
    ui: &mut Ui,
    pal: &AppPalette,
    label: &str,
    _subtle_warn: bool,
) -> egui::Response {
    let font = egui::FontId::proportional(11.5);
    let tw = ui
        .painter()
        .layout_no_wrap(label.to_string(), font.clone(), pal.text_main)
        .size()
        .x;
    let w = (tw + 20.0).max(48.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 26.0), Sense::click());
    let bg = if resp.hovered() {
        pal.row_hover
    } else {
        pal.bg_main
    };
    ui.painter().rect_filled(rect, 4_u8, bg);
    ui.painter().rect_stroke(
        rect,
        4_u8,
        Stroke::new(1.0, pal.border),
        egui::StrokeKind::Inside,
    );
    let lg = ui
        .painter()
        .layout_no_wrap(label.to_string(), font, pal.text_main);
    ui.painter().galley(
        Pos2::new(
            rect.center().x - lg.size().x * 0.5,
            rect.center().y - lg.size().y * 0.5,
        ),
        lg,
        pal.text_main,
    );
    resp
}

/// Membalik urutan nama depan dan belakang setiap baris penulis menggunakan `sitasirs_id_norm::swap_person_parts`.
fn swap_authors_text(raw: &str) -> String {
    let mut lines_out = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let parsed = sitasirs_id_norm::parse_bibtex_author(trimmed);
        let swapped = sitasirs_id_norm::swap_person_parts(&parsed);
        let fam = swapped.family_name.trim();
        let giv = swapped.given_name.trim();
        let formatted = if !giv.is_empty() && !fam.is_empty() {
            format!("{fam}, {giv}")
        } else if !fam.is_empty() {
            fam.to_string()
        } else {
            giv.to_string()
        };
        if !formatted.is_empty() {
            lines_out.push(formatted);
        }
    }
    lines_out.join("\n")
}
