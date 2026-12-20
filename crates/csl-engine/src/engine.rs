//! Mesin render CSL dengan `hayagriva::BibliographyDriver` dan konversi `ElemChildren` → `RichSpan`.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use hayagriva::citationberg::taxonomy::Locator;
use hayagriva::citationberg::{
    FontStyle, FontVariant, FontWeight, IndependentStyle, Locale, LocaleCode, LocaleFile,
    TextDecoration, VerticalAlign,
};
use hayagriva::{
    BibliographyDriver, BibliographyRequest, CitationItem, CitationRequest, CitePurpose, ElemChild,
    ElemChildren, LocatorPayload, SpecificLocator,
};
use sitasirs_core_model::Reference;
use sitasirs_formats::reference_to_hayagriva_entries;

use crate::rich::{ParagraphFormatSpec, RichSpan, spans_to_plain};
use crate::{BUNDLED_STYLE_SPECS, CslError, LOCALE_EN_XML, LOCALE_ID_XML};

/// Opsi tambahan untuk satu item sitasi (`locator`, *suppress author*, atau bentuk naratif).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CitationOptions {
    /// Nomor halaman / bab (mis. `"12–15"` atau `"Bab 3"`), diubah menjadi `Locator` CSL.
    pub locator: Option<String>,
    /// Jenis locator (`"page"` default, atau `"chapter"`, `"section"`, `"paragraph"`, `"verse"`).
    pub locator_label: Option<String>,
    /// Teks pengantar (`"Lihat juga "`), ditempatkan setelah kurawal/kurung pembuka gaya.
    pub prefix: Option<String>,
    /// Teks penutup (`", penekanan ditambahkan"`), ditempatkan sebelum kurung penutup gaya.
    pub suffix: Option<String>,
    /// Pengguna menulis nama penulis sendiri → sitasi menampilkan tahun (`(2024)`).
    pub suppress_author: bool,
    /// Bentuk naratif `Masroni dkk. (2024)` (via `CitePurpose::Prose` Hayagriva).
    pub narrative: bool,
}

/// Satu item masukan untuk `CslEngine::format_citation`.
#[derive(Debug, Clone)]
pub struct CitationInput {
    pub reference: Reference,
    pub options: CitationOptions,
}

impl CitationInput {
    pub fn new(reference: &Reference) -> Self {
        Self {
            reference: reference.clone(),
            options: CitationOptions::default(),
        }
    }
}

/// Teks terformat CSL (teks polos siap salin dan `RichSpan` lengkap dengan *italic*/*bold*).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FormattedText {
    pub plain: String,
    pub spans: Vec<RichSpan>,
}

/// Satu butir daftar pustaka yang sudah diformat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderedBibliographyItem {
    pub reference_id: String,
    pub key: String,
    pub plain: String,
    pub spans: Vec<RichSpan>,
}

/// Hasil lengkap render daftar pustaka CSL, beserta parameter indentasi/paragraf yang diminta gaya.
#[derive(Debug, Clone, PartialEq)]
pub struct BibliographyRender {
    pub style_id: String,
    pub hanging_indent: bool,
    pub line_spacing_multiple: f32,
    pub paragraph_format: ParagraphFormatSpec,
    pub items: Vec<RenderedBibliographyItem>,
}

impl BibliographyRender {
    pub fn plain_text(&self) -> String {
        self.items
            .iter()
            .map(|i| i.plain.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn to_rtf(&self) -> String {
        let mut body = String::new();
        for item in &self.items {
            body.push_str(&crate::rich::spans_to_rtf(
                &item.spans,
                &self.paragraph_format,
            ));
        }
        format!("{{\\rtf1\\ansi\\deff0 {body}}}")
    }

    pub fn to_ooxml_paragraphs(&self) -> Vec<String> {
        self.items
            .iter()
            .map(|item| crate::rich::spans_to_ooxml_paragraph(&item.spans, &self.paragraph_format))
            .collect()
    }
}

/// Pembungkus gaya CSL yang sudah di-parse (`IndependentStyle`) bersama locale `id-ID` dan `en-US`.
#[derive(Debug, Clone)]
pub struct CslEngine {
    style_id: String,
    xml_source: String,
    style: IndependentStyle,
    locale_tag: String,
    locales: Vec<Locale>,
}

fn validate_locale_tag(tag: &str) -> Result<String, CslError> {
    let t = tag.trim().replace('_', "-");
    let t = match t.to_ascii_lowercase().as_str() {
        "id" | "id-id" => "id-ID".to_string(),
        "en" | "en-us" => "en-US".to_string(),
        _ => t,
    };
    if t.is_empty()
        || t.chars().count() > 35
        || !t.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
    {
        return Err(CslError::InvalidLocale {
            message: format!("kode locale '{tag}' tidak valid"),
        });
    }
    Ok(t)
}

fn load_builtin_locales() -> Vec<Locale> {
    let mut out = Vec::new();
    if let Ok(id_file) = LocaleFile::from_xml(LOCALE_ID_XML) {
        out.push(Locale::from(id_file));
    }
    if let Ok(en_file) = LocaleFile::from_xml(LOCALE_EN_XML) {
        out.push(Locale::from(en_file));
    }
    out
}

fn builtin_xml_by_id(id: &str) -> Option<(&'static str, &'static str)> {
    let clean = id
        .trim()
        .trim_end_matches(".csl")
        .trim_end_matches(".CSL")
        .to_string();
    BUNDLED_STYLE_SPECS
        .iter()
        .find(|(bid, _, _)| *bid == clean)
        .map(|(bid, _, xml)| (*bid, *xml))
}

fn clean_style_id(id: &str) -> String {
    id.chars()
        .filter(|c| *c != '/' && *c != '\\')
        .collect::<String>()
        .trim()
        .trim_end_matches(".csl")
        .to_string()
}

impl CslEngine {
    /// Memuat gaya dari gaya bawaan atau folder `.csl` kustom (`custom_dir`, mis. `<data>/csl_styles`).
    pub fn load(
        style_id: &str,
        custom_dir: Option<&Path>,
        locale_tag: &str,
    ) -> Result<Self, CslError> {
        let clean_id = clean_style_id(style_id);
        let mut searched = custom_dir
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("csl_styles"));

        if !clean_id.is_empty() && !clean_id.contains("..") {
            if let Some(dir) = custom_dir {
                let candidate = dir.join(format!("{clean_id}.csl"));
                if candidate.is_file() {
                    let xml = std::fs::read_to_string(&candidate).map_err(|e| CslError::Io {
                        path: candidate.clone(),
                        message: e.to_string(),
                    })?;
                    return Self::from_xml(&clean_id, &xml, locale_tag);
                }
            }
        }

        if let Some((bid, xml)) = builtin_xml_by_id(style_id) {
            return Self::from_xml(bid, xml, locale_tag);
        }
        if let Some(parent_dir) = custom_dir {
            searched = parent_dir.to_path_buf();
        }
        Err(CslError::StyleNotFound {
            id: style_id.to_string(),
            searched,
        })
    }

    /// Parse langsung XML CSL 1.0.2 independen dari string.
    pub fn from_xml(style_id: &str, xml: &str, locale_tag: &str) -> Result<Self, CslError> {
        let lt = validate_locale_tag(locale_tag)?;
        let style = IndependentStyle::from_xml(xml).map_err(|e| CslError::InvalidStyle {
            message: e.to_string(),
        })?;
        Ok(Self {
            style_id: style_id.to_string(),
            xml_source: xml.to_string(),
            style,
            locale_tag: lt,
            locales: load_builtin_locales(),
        })
    }

    pub fn style_id(&self) -> &str {
        &self.style_id
    }

    pub fn locale_tag(&self) -> &str {
        &self.locale_tag
    }

    pub fn style_title(&self) -> String {
        BUNDLED_STYLE_SPECS
            .iter()
            .find(|(id, _, _)| *id == self.style_id)
            .map(|(_, label, _)| (*label).to_string())
            .unwrap_or_else(|| self.style_id.clone())
    }

    /// Mengembalikan salinan engine dengan kode locale berbeda (`"id-ID"` atau `"en-US"`).
    pub fn with_locale(&self, locale_tag: &str) -> Result<Self, CslError> {
        Self::from_xml(&self.style_id, &self.xml_source, locale_tag)
    }

    fn locale_option(&self) -> Option<LocaleCode> {
        Some(LocaleCode(self.locale_tag.clone()))
    }

    fn is_numeric_style(&self) -> bool {
        let pref = self.style.citation.layout.prefix.as_deref().unwrap_or("");
        if pref.contains('[') {
            return true;
        }
        matches!(
            self.style_id.as_str(),
            "ieee" | "nlm-citation-sequence" | "nlm-citation-sequence-brackets"
        )
    }

    /// Memformat SATU sitasi (satu atau banyak referensi digabung sesuai gaya, mis.
    /// `(Masroni dkk., 2024; Siregar, 2024)` atau `[1, 2]`).
    pub fn format_citation(&self, items: &[CitationInput]) -> Result<FormattedText, CslError> {
        self.format_citation_with_note(items, None)
    }

    /// Memformat beberapa sitasi di dalam satu sesi dokumen (`BibliographyDriver` bersama) sehingga
    /// penomoran IEEE/Vancouver `[1], [2], ...` mengikuti **urutan kemunculan pertama** di dokumen dan
    /// disambiguasi `2024a`/`2024b` konsisten. Urutan `Vec` hasil sama dengan urutan `groups`.
    pub fn format_citations_in_order(
        &self,
        groups: &[Vec<CitationInput>],
        note_numbers: &[Option<usize>],
    ) -> Result<Vec<FormattedText>, CslError> {
        if groups.is_empty() {
            return Ok(Vec::new());
        }
        let all_refs: Vec<Reference> = groups
            .iter()
            .flat_map(|g| g.iter().map(|it| it.reference.clone()))
            .collect();
        let all_entries = reference_to_hayagriva_entries(&all_refs);
        // Indeks awal tiap grup di `all_entries` (flat_map menjaga urutan persis).
        let mut offsets: Vec<usize> = Vec::with_capacity(groups.len());
        let mut cursor = 0_usize;
        for g in groups {
            offsets.push(cursor);
            cursor += g.len();
        }

        let mut all_locator_strings: Vec<Option<String>> = Vec::new();
        for g in groups {
            for it in g {
                all_locator_strings.push(
                    it.options
                        .locator
                        .as_deref()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(str::to_string),
                );
            }
        }

        let mut driver = BibliographyDriver::new();
        for (gi, g) in groups.iter().enumerate() {
            let off = offsets[gi];
            let mut req_items = Vec::with_capacity(g.len());
            for (ii, input) in g.iter().enumerate() {
                let loc_str = all_locator_strings.get(off + ii).and_then(Option::as_deref);
                let locator = loc_str.map(|s| {
                    let kind = locator_kind(input.options.locator_label.as_deref(), s);
                    SpecificLocator(kind, LocatorPayload::Str(s))
                });
                let purpose = if input.options.narrative {
                    Some(CitePurpose::Prose)
                } else {
                    None
                };
                req_items.push(CitationItem::new(
                    &all_entries[off + ii],
                    locator,
                    None,
                    false,
                    purpose,
                ));
            }
            let note_num = note_numbers.get(gi).copied().flatten();
            let req = CitationRequest::new(
                req_items,
                &self.style,
                self.locale_option(),
                &self.locales,
                note_num,
            );
            driver.citation(req);
        }

        let rendered = driver.finish(BibliographyRequest::new(
            &self.style,
            self.locale_option(),
            &self.locales,
        ));

        let mut out = Vec::with_capacity(groups.len());
        for (gi, g) in groups.iter().enumerate() {
            let mut ft = rendered
                .citations
                .get(gi)
                .map(|rc| elem_children_to_formatted(&rc.citation))
                .unwrap_or_default();
            if let Some(first) = g.first() {
                ft.spans = apply_text_affixes(
                    ft.spans,
                    first.options.prefix.as_deref().unwrap_or(""),
                    first.options.suffix.as_deref().unwrap_or(""),
                );
                ft.plain = spans_to_plain(&ft.spans);
            }
            out.push(ft);
        }
        Ok(out)
    }

    pub fn format_citation_with_note(
        &self,
        items: &[CitationInput],
        note_number: Option<usize>,
    ) -> Result<FormattedText, CslError> {
        if items.is_empty() {
            return Ok(FormattedText::default());
        }

        let all_suppress = items.iter().all(|it| it.options.suppress_author);
        if all_suppress && !self.is_numeric_style() {
            // Pengguna menulis `Masroni dkk.` lalu field menampilkan `(2024)` (tahun disambiguasi bila ada).
            let refs: Vec<Reference> = items.iter().map(|it| it.reference.clone()).collect();
            let entries = reference_to_hayagriva_entries(&refs);
            let mut parts: Vec<Vec<RichSpan>> = Vec::new();
            for entry in &entries {
                let ci = CitationItem::new(entry, None, None, false, Some(CitePurpose::Year));
                let req = CitationRequest::new(
                    vec![ci],
                    &self.style,
                    self.locale_option(),
                    &self.locales,
                    None,
                );
                let elems = hayagriva::standalone_citation(req);
                parts.push(elem_children_to_formatted(&elems).spans);
            }
            let mut inner = Vec::new();
            for (i, p) in parts.into_iter().enumerate() {
                if i > 0 {
                    inner.push(RichSpan::plain("; "));
                }
                inner.extend(p);
            }
            let prefix = self.style.citation.layout.prefix.as_deref().unwrap_or("(");
            let suffix = self.style.citation.layout.suffix.as_deref().unwrap_or(")");
            let mut spans = Vec::new();
            if !prefix.is_empty() {
                spans.push(RichSpan::plain(prefix.to_string()));
            }
            spans.extend(inner);
            if !suffix.is_empty() {
                spans.push(RichSpan::plain(suffix.to_string()));
            }
            let first_opts = &items[0].options;
            spans = apply_text_affixes(
                spans,
                first_opts.prefix.as_deref().unwrap_or(""),
                first_opts.suffix.as_deref().unwrap_or(""),
            );
            let plain = spans_to_plain(&spans);
            return Ok(FormattedText { plain, spans });
        }

        let list: Vec<Vec<CitationInput>> = vec![items.to_vec()];
        let notes = vec![note_number];
        let mut res = self.format_citations_in_order(&list, &notes)?;
        Ok(res.pop().unwrap_or_default())
    }

    pub fn format_single_in_text(&self, r: &Reference) -> Result<FormattedText, CslError> {
        self.format_citation(&[CitationInput::new(r)])
    }

    pub fn format_narrative(&self, r: &Reference) -> Result<FormattedText, CslError> {
        let mut input = CitationInput::new(r);
        input.options.narrative = true;
        self.format_citation(&[input])
    }

    /// Menyusun daftar pustaka terurut (urutan kemunculan pertama untuk IEEE/Vancouver, abjad A–Z +
    /// disambiguasi `2024a`/`2024b` untuk APA/Harvard/Chicago — ditangani otomatis oleh `hayagriva`).
    pub fn format_bibliography(&self, refs: &[Reference]) -> Result<BibliographyRender, CslError> {
        let entries = reference_to_hayagriva_entries(refs);
        let mut key_to_ref_id: HashMap<String, String> = HashMap::new();
        for (i, e) in entries.iter().enumerate() {
            let rid = refs
                .get(i)
                .map(|r| r.id.clone())
                .unwrap_or_else(|| e.key().to_string());
            key_to_ref_id.insert(e.key().to_string(), rid);
        }

        let mut driver = BibliographyDriver::new();
        for entry in &entries {
            let ci = CitationItem::with_entry(entry);
            let req = CitationRequest::new(
                vec![ci],
                &self.style,
                self.locale_option(),
                &self.locales,
                None,
            );
            driver.citation(req);
        }

        let rendered = driver.finish(BibliographyRequest::new(
            &self.style,
            self.locale_option(),
            &self.locales,
        ));
        let bib = rendered
            .bibliography
            .ok_or_else(|| CslError::NoBibliography(self.style_id.clone()))?;

        let mut items: Vec<RenderedBibliographyItem> = Vec::with_capacity(bib.items.len());
        for bi in &bib.items {
            let mut spans: Vec<RichSpan> = Vec::new();
            if let Some(ff) = &bi.first_field {
                elem_child_to_spans(ff, &mut spans);
                let cur_plain = spans_to_plain(&spans);
                if !cur_plain.is_empty() && !cur_plain.ends_with(char::is_whitespace) {
                    spans.push(RichSpan::plain(" "));
                }
            }
            elem_children_to_spans(&bi.content, &mut spans);
            let plain = spans_to_plain(&spans);
            let reference_id = key_to_ref_id
                .get(&bi.key)
                .cloned()
                .unwrap_or_else(|| bi.key.clone());
            items.push(RenderedBibliographyItem {
                reference_id,
                key: bi.key.clone(),
                plain,
                spans,
            });
        }

        let line_spacing_multiple = f32::from(bib.line_spacing.get().max(240)) / 240.0;
        let space_after_pt = (f32::from(bib.entry_spacing.max(0)) * 12.0).clamp(0.0, 24.0);
        let numeric = self.is_numeric_style()
            || items
                .first()
                .is_some_and(|it| it.plain.trim_start().starts_with('['));
        let mut paragraph_format = if bib.hanging_indent {
            if numeric {
                ParagraphFormatSpec::numeric()
            } else {
                ParagraphFormatSpec::apa()
            }
        } else {
            ParagraphFormatSpec::plain()
        };
        paragraph_format.space_after_pt = space_after_pt;
        paragraph_format.line_spacing_multiple = line_spacing_multiple.max(0.5);

        Ok(BibliographyRender {
            style_id: self.style_id.clone(),
            hanging_indent: bib.hanging_indent,
            line_spacing_multiple: paragraph_format.line_spacing_multiple,
            paragraph_format,
            items,
        })
    }
}

fn locator_kind(label: Option<&str>, text: &str) -> Locator {
    let l = label.unwrap_or("").trim().to_ascii_lowercase();
    let s = text.trim().to_ascii_lowercase();
    match l.as_str() {
        "chapter" => Locator::Chapter,
        "section" => Locator::Section,
        "paragraph" => Locator::Paragraph,
        "line" => Locator::Line,
        "verse" => Locator::Verse,
        "volume" => Locator::Volume,
        "page" => Locator::Page,
        _ => {
            if s.starts_with("bab ") || s.starts_with("ch.") || s.starts_with("chapter ") {
                Locator::Chapter
            } else {
                Locator::Page
            }
        }
    }
}

fn formatted_from(t: &hayagriva::Formatted, link: Option<String>) -> RichSpan {
    let f = &t.formatting;
    RichSpan {
        text: t.text.clone(),
        italic: f.font_style == FontStyle::Italic,
        bold: f.font_weight == FontWeight::Bold,
        underline: f.text_decoration == TextDecoration::Underline,
        superscript: f.vertical_align == VerticalAlign::Sup,
        subscript: f.vertical_align == VerticalAlign::Sub,
        small_caps: f.font_variant == FontVariant::SmallCaps,
        link,
    }
}

fn elem_child_to_spans(c: &ElemChild, out: &mut Vec<RichSpan>) {
    match c {
        ElemChild::Text(t) => out.push(formatted_from(t, None)),
        ElemChild::Elem(e) => elem_children_to_spans(&e.children, out),
        ElemChild::Link { text, url } => out.push(formatted_from(text, Some(url.clone()))),
        ElemChild::Markup(m) => {
            if !m.is_empty() {
                out.push(RichSpan::plain(m.clone()));
            }
        }
        ElemChild::Transparent { .. } => {}
    }
}

fn elem_children_to_spans(children: &ElemChildren, out: &mut Vec<RichSpan>) {
    for c in &children.0 {
        elem_child_to_spans(c, out);
    }
}

fn elem_children_to_formatted(children: &ElemChildren) -> FormattedText {
    let mut spans = Vec::new();
    elem_children_to_spans(children, &mut spans);
    let plain = spans_to_plain(&spans);
    FormattedText { plain, spans }
}

fn apply_text_affixes(spans: Vec<RichSpan>, prefix: &str, suffix: &str) -> Vec<RichSpan> {
    if prefix.trim().is_empty() && suffix.trim().is_empty() {
        return spans;
    }
    let mut out: Vec<RichSpan> = Vec::with_capacity(spans.len() + 4);
    let mut prefix_done = prefix.trim().is_empty();
    for sp in &spans {
        if !prefix_done {
            if let Some(first_ch) = sp.text.chars().next().filter(|c| *c == '(' || *c == '[') {
                let rest = sp.text.strip_prefix(first_ch).unwrap_or("");
                let mut open_sp = sp.clone();
                open_sp.text = first_ch.to_string();
                out.push(open_sp);
                out.push(RichSpan::plain(prefix.to_string()));
                if !rest.is_empty() {
                    let mut rest_sp = sp.clone();
                    rest_sp.text = rest.to_string();
                    out.push(rest_sp);
                }
                prefix_done = true;
                continue;
            }
            out.push(RichSpan::plain(prefix.to_string()));
            prefix_done = true;
        }
        out.push(sp.clone());
    }
    if !prefix_done {
        out.push(RichSpan::plain(prefix.to_string()));
    }

    if !suffix.trim().is_empty() {
        let mut found: Option<usize> = None;
        for (idx, sp) in out.iter().enumerate().rev() {
            let t = sp.text.trim_end();
            if t.is_empty() {
                continue;
            }
            if t.ends_with(')') || t.ends_with(']') {
                found = Some(idx);
            }
            break;
        }
        if let Some(idx) = found {
            let trimmed_end = out[idx].text.trim_end().to_string();
            if let Some(close) = trimmed_end.chars().last() {
                let head = out[idx].text.trim_end().strip_suffix(close).unwrap_or("");
                let sp = out[idx].clone();
                let mut pieces: Vec<RichSpan> = Vec::new();
                if !head.is_empty() {
                    let mut h = sp.clone();
                    h.text = head.to_string();
                    pieces.push(h);
                }
                pieces.push(RichSpan::plain(suffix.to_string()));
                let mut csp = sp;
                csp.text = close.to_string();
                pieces.push(csp);
                out.splice(idx..=idx, pieces);
            }
        } else {
            out.push(RichSpan::plain(suffix.to_string()));
        }
    }
    out
}
