//! Pembaca dan penulis OOXML (`.docx`) berbasis `zip` (flate2 murni Rust) dan `quick-xml` (tanpa C library).

use std::io::{Cursor, Read, Write};
use std::path::Path;

use quick_xml::Reader;
use quick_xml::events::{BytesRef, Event};
use sitasirs_csl_engine::{ParagraphFormatSpec, RichSpan};
use zip::ZipArchive;
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

use crate::model::WordPortError;
use crate::{WD_FIELD_ADDIN, wrap_field_instruction};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoryKind {
    MainDocument,
    Footnotes,
    Endnotes,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ParsedDocxField {
    pub field_type: i32,
    pub code: String,
    pub result_text: String,
    pub paragraph_spans: Vec<Vec<RichSpan>>,
    pub paragraph_format: Option<ParagraphFormatSpec>,
    pub is_locked: bool,
}

impl ParsedDocxField {
    pub fn flat_result(&self) -> String {
        self.result_paragraphs_joined()
    }

    fn result_paragraphs_joined(&self) -> String {
        self.paragraph_spans
            .iter()
            .map(|p| p.iter().map(|r| r.text.as_str()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum BodyBlock {
    Paragraph(Vec<RichSpan>),
    Field(ParsedDocxField),
}

#[derive(Debug, Clone)]
pub struct StoryFieldRecord {
    pub story: StoryKind,
    pub field: ParsedDocxField,
}

#[derive(Debug, Clone)]
pub struct DocxInspection {
    pub document_name: String,
    pub blocks: Vec<BodyBlock>,
    pub fields: Vec<ParsedDocxField>,
    pub story_fields: Vec<StoryFieldRecord>,
    pub all_paragraph_texts: Vec<String>,
}

impl DocxInspection {
    pub fn main_fields(&self) -> Vec<&ParsedDocxField> {
        self.story_fields
            .iter()
            .filter(|r| r.story == StoryKind::MainDocument)
            .map(|r| &r.field)
            .collect()
    }

    pub fn plain_text(&self) -> String {
        self.all_paragraph_texts.join("\n")
    }

    pub fn is_clean(&self) -> bool {
        self.story_fields.iter().all(|r| {
            let fcode = r.field.code.trim();
            !fcode.starts_with("ADDIN")
                && !fcode.contains("CSL_CITATION")
                && !fcode.contains("CSL_BIBLIOGRAPHY")
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FieldPhase {
    Instruction,
    Result,
}

#[derive(Debug, Clone)]
struct OpenField {
    instr: String,
    result_paras: Vec<Vec<RichSpan>>,
    current_para: Vec<RichSpan>,
    para_format: Option<ParagraphFormatSpec>,
    phase: FieldPhase,
    locked: bool,
}

impl OpenField {
    fn new() -> Self {
        Self {
            instr: String::new(),
            result_paras: Vec::new(),
            current_para: Vec::new(),
            para_format: None,
            phase: FieldPhase::Instruction,
            locked: false,
        }
    }

    fn finish(mut self, forced_type: Option<i32>) -> ParsedDocxField {
        if !self.current_para.is_empty() {
            self.result_paras
                .push(std::mem::take(&mut self.current_para));
        }
        if self.result_paras.is_empty() {
            self.result_paras.push(Vec::new());
        }
        let code = self.instr.trim().to_string();
        ParsedDocxField {
            field_type: forced_type.unwrap_or(WD_FIELD_ADDIN),
            result_text: self
                .result_paras
                .iter()
                .map(|p| p.iter().map(|r| r.text.as_str()).collect::<String>())
                .collect::<Vec<_>>()
                .join("\n"),
            code,
            paragraph_spans: std::mem::take(&mut self.result_paras),
            paragraph_format: self.para_format,
            is_locked: self.locked,
        }
    }
}

fn local_tag_name(raw: &[u8]) -> String {
    let s = String::from_utf8_lossy(raw);
    s.rsplit(':').next().unwrap_or(&s).to_ascii_lowercase()
}

fn attr_value(e: &quick_xml::events::BytesStart<'_>, local_want: &str) -> Option<String> {
    for a in e.attributes().flatten() {
        if local_tag_name(a.key.as_ref()) == local_want {
            return a
                .normalized_value(quick_xml::XmlVersion::Implicit1_0)
                .ok()
                .map(|c| c.into_owned());
        }
    }
    None
}

fn resolve_ref(g: &BytesRef<'_>) -> Option<String> {
    if let Ok(Some(ch)) = g.resolve_char_ref() {
        return Some(ch.to_string());
    }
    match g.decode().unwrap_or_default().as_ref() {
        "amp" => Some("&".to_string()),
        "lt" => Some("<".to_string()),
        "gt" => Some(">".to_string()),
        "quot" => Some("\"".to_string()),
        "apos" => Some("'".to_string()),
        _ => None,
    }
}

#[derive(Debug)]
struct StoryParseOut {
    blocks: Vec<BodyBlock>,
    records: Vec<StoryFieldRecord>,
}

/// Menangani token `<w:fldChar>` (baik Start maupun Empty tag — OOXML `<w:fldChar .../>` biasanya Empty!).
fn handle_fldchar(
    ftype_lower: &str,
    lock_attr: bool,
    open_stack: &mut Vec<OpenField>,
    blocks: &mut Vec<BodyBlock>,
    records: &mut Vec<StoryFieldRecord>,
    kind: StoryKind,
    para_had_field: &mut bool,
) {
    match ftype_lower {
        "begin" => open_stack.push(OpenField::new()),
        "separate" => {
            if let Some(top) = open_stack.last_mut() {
                top.phase = FieldPhase::Result;
            }
        }
        "end" => {
            if let Some(fin) = open_stack.pop() {
                let locked = fin.locked || lock_attr;
                let pf = fin.finish(None);
                let pf = ParsedDocxField {
                    is_locked: pf.is_locked || locked,
                    ..pf
                };
                let is_outer = open_stack.is_empty();
                if let Some(parent) = open_stack.last_mut() {
                    if parent.phase == FieldPhase::Result {
                        for sp in &pf.paragraph_spans {
                            parent.current_para.extend(sp.clone());
                        }
                    }
                }
                if is_outer {
                    *para_had_field = true;
                    records.push(StoryFieldRecord {
                        story: kind,
                        field: pf.clone(),
                    });
                    blocks.push(BodyBlock::Field(pf));
                }
            }
        }
        _ => {}
    }
}

fn parse_story_blocks(xml_text: &str, kind: StoryKind) -> Result<StoryParseOut, WordPortError> {
    let mut reader = Reader::from_str(xml_text);
    reader.config_mut().trim_text(false);

    let mut blocks: Vec<BodyBlock> = Vec::new();
    let mut records: Vec<StoryFieldRecord> = Vec::new();
    let mut open_stack: Vec<OpenField> = Vec::new();

    let mut cur_para_spans: Vec<RichSpan> = Vec::new();
    let mut para_had_field = false;
    let mut in_p = false;

    let mut in_run = false;
    let mut run_italic = false;
    let mut run_bold = false;
    let mut run_underline = false;
    let mut run_sup = false;
    let mut run_sub = false;
    let mut run_small_caps = false;

    let mut in_instr_text = false;
    let mut in_t = false;
    let mut text_buf = String::new();

    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                let tag = local_tag_name(e.name().as_ref());
                match tag.as_str() {
                    "p" => {
                        in_p = true;
                        cur_para_spans.clear();
                        para_had_field = false;
                    }
                    "ind" => {
                        if let Some(top) = open_stack
                            .last_mut()
                            .filter(|t| t.phase == FieldPhase::Result)
                        {
                            let left_twips = attr_value(&e, "left")
                                .and_then(|v| v.parse::<f32>().ok())
                                .unwrap_or(0.0);
                            let hang_twips = attr_value(&e, "hanging")
                                .and_then(|v| v.parse::<f32>().ok())
                                .unwrap_or(0.0);
                            let first_twips = attr_value(&e, "firstLine")
                                .and_then(|v| v.parse::<f32>().ok())
                                .unwrap_or(0.0);
                            let first_pt = if hang_twips > 0.0 {
                                -hang_twips / 20.0
                            } else {
                                first_twips / 20.0
                            };
                            top.para_format = Some(ParagraphFormatSpec {
                                left_indent_pt: left_twips / 20.0,
                                first_line_indent_pt: first_pt,
                                ..ParagraphFormatSpec::apa()
                            });
                        }
                    }
                    "fldchar" => handle_fldchar(
                        &attr_value(&e, "fldchartype")
                            .unwrap_or_default()
                            .to_ascii_lowercase(),
                        attr_value(&e, "fldlock").is_some_and(|v| v == "true" || v == "1"),
                        &mut open_stack,
                        &mut blocks,
                        &mut records,
                        kind,
                        &mut para_had_field,
                    ),
                    "instrtext" => {
                        in_instr_text = true;
                        text_buf.clear();
                    }
                    "r" => {
                        in_run = true;
                        run_italic = false;
                        run_bold = false;
                        run_underline = false;
                        run_sup = false;
                        run_sub = false;
                        run_small_caps = false;
                    }
                    "i" if in_run => run_italic = true,
                    "b" if in_run => run_bold = true,
                    "u" if in_run => run_underline = true,
                    "smallcaps" if in_run => run_small_caps = true,
                    "vertalign" if in_run => {
                        if let Some(v) = attr_value(&e, "val") {
                            match v.to_ascii_lowercase().as_str() {
                                "superscript" => run_sup = true,
                                "subscript" => run_sub = true,
                                _ => {}
                            }
                        }
                    }
                    "t" if in_run => {
                        in_t = true;
                        text_buf.clear();
                    }
                    _ => {}
                }
            }
            Ok(Event::Empty(e)) => {
                let tag = local_tag_name(e.name().as_ref());
                if tag == "fldchar" {
                    handle_fldchar(
                        &attr_value(&e, "fldchartype")
                            .unwrap_or_default()
                            .to_ascii_lowercase(),
                        attr_value(&e, "fldlock").is_some_and(|v| v == "true" || v == "1"),
                        &mut open_stack,
                        &mut blocks,
                        &mut records,
                        kind,
                        &mut para_had_field,
                    );
                } else if tag == "ind" {
                    if let Some(top) = open_stack
                        .last_mut()
                        .filter(|t| t.phase == FieldPhase::Result)
                    {
                        let left_twips = attr_value(&e, "left")
                            .and_then(|v| v.parse::<f32>().ok())
                            .unwrap_or(0.0);
                        let hang_twips = attr_value(&e, "hanging")
                            .and_then(|v| v.parse::<f32>().ok())
                            .unwrap_or(0.0);
                        let first_pt = if hang_twips > 0.0 {
                            -hang_twips / 20.0
                        } else {
                            0.0
                        };
                        top.para_format = Some(ParagraphFormatSpec {
                            left_indent_pt: left_twips / 20.0,
                            first_line_indent_pt: first_pt,
                            ..ParagraphFormatSpec::apa()
                        });
                    }
                }
            }
            Ok(Event::Text(t)) => {
                if in_instr_text || in_t {
                    if let Ok(s) = t.decode() {
                        text_buf.push_str(&s);
                    }
                }
            }
            Ok(Event::CData(c)) => {
                if in_instr_text || in_t {
                    if let Ok(s) = c.decode() {
                        text_buf.push_str(&s);
                    }
                }
            }
            Ok(Event::GeneralRef(g)) => {
                if in_instr_text || in_t {
                    if let Some(rs) = resolve_ref(&g) {
                        text_buf.push_str(&rs);
                    }
                }
            }
            Ok(Event::End(e)) => {
                let tag = local_tag_name(e.name().as_ref());
                match tag.as_str() {
                    "instrtext" if in_instr_text => {
                        in_instr_text = false;
                        if let Some(top) = open_stack
                            .last_mut()
                            .filter(|t| t.phase == FieldPhase::Instruction)
                        {
                            top.instr.push_str(&text_buf);
                        }
                        text_buf.clear();
                    }
                    "t" if in_t => {
                        in_t = false;
                        if !text_buf.is_empty() {
                            let span = RichSpan {
                                text: std::mem::take(&mut text_buf),
                                italic: run_italic,
                                bold: run_bold,
                                underline: run_underline,
                                superscript: run_sup,
                                subscript: run_sub,
                                small_caps: run_small_caps,
                                link: None,
                            };
                            if let Some(top) = open_stack
                                .last_mut()
                                .filter(|t| t.phase == FieldPhase::Result)
                            {
                                top.current_para.push(span);
                            } else if in_p {
                                cur_para_spans.push(span);
                            }
                        }
                        text_buf.clear();
                    }
                    "r" if in_run => {
                        in_run = false;
                    }
                    "p" if in_p => {
                        in_p = false;
                        if !open_stack.is_empty() {
                            if let Some(top) = open_stack
                                .last_mut()
                                .filter(|t| t.phase == FieldPhase::Result)
                            {
                                top.result_paras.push(std::mem::take(&mut top.current_para));
                            }
                            // Paragraf milik field dikumpulkan di dalam `OpenField`; tidak diduplikasi di `blocks`.
                        } else if !para_had_field {
                            let is_non_empty =
                                cur_para_spans.iter().any(|s| !s.text.trim().is_empty());
                            if is_non_empty {
                                blocks.push(BodyBlock::Paragraph(std::mem::take(
                                    &mut cur_para_spans,
                                )));
                            }
                        }
                        cur_para_spans.clear();
                        para_had_field = false;
                    }
                    _ => {}
                }
            }
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(e) => {
                return Err(WordPortError::InvalidDocx(format!(
                    "Gagal parse XML story: {e}"
                )));
            }
        }
    }

    Ok(StoryParseOut { blocks, records })
}

fn write_zip_entry<W: Write + std::io::Seek>(
    zip: &mut ZipWriter<W>,
    name: &str,
    content: &str,
    opts: &SimpleFileOptions,
) -> Result<(), WordPortError> {
    zip.start_file(name, *opts)
        .map_err(|e| WordPortError::InvalidDocx(e.to_string()))?;
    zip.write_all(content.as_bytes())
        .map_err(|e| WordPortError::Io {
            path: name.to_string(),
            message: e.to_string(),
        })?;
    Ok(())
}

fn field_to_ooxml_fragment(pf: &ParsedDocxField) -> String {
    let mut paras_xml: Vec<String> = Vec::new();
    let code = wrap_field_instruction(&pf.code);
    let first_para = pf.paragraph_spans.first().cloned().unwrap_or_default();
    let fmt = pf
        .paragraph_format
        .unwrap_or_else(ParagraphFormatSpec::plain);
    let first_spans = sitasirs_csl_engine::runs_to_ooxml(&first_para, None, None);
    paras_xml.push(format!(
        "<w:p><w:r><w:fldChar w:fldCharType=\"begin\"/></w:r><w:r><w:instrText xml:space=\"preserve\">{}</w:instrText></w:r><w:r><w:fldChar w:fldCharType=\"separate\"/></w:r>{first_spans}</w:p>",
        sitasirs_csl_engine::xml_escape(&code)
    ));
    for rest_p in pf.paragraph_spans.iter().skip(1) {
        paras_xml.push(sitasirs_csl_engine::spans_to_ooxml_paragraph(rest_p, &fmt));
    }
    if let Some(last) = paras_xml.last_mut() {
        if let Some(stripped) = last.strip_suffix("</w:p>") {
            *last = format!("{stripped}<w:r><w:fldChar w:fldCharType=\"end\"/></w:r></w:p>");
        }
    }
    paras_xml.concat()
}

/// Menulis `.docx` (OOXML valid) dari daftar blok berurutan. `extra_paragraphs` opsional untuk paragraf penutup.
/// Menyusun paket `.docx` bersih dari blok isi dokumen.
///
/// Setiap langkah zip dipropagasikan sebagai galat dan hasilnya dibaca ulang sebagai zip sebelum
/// diserahkan ke Word, sehingga dokumen rusak tidak pernah dilaporkan sebagai sukses (audit A-P0-05).
pub fn write_clean_docx(
    blocks: &[BodyBlock],
    extra_paragraphs: &[Vec<RichSpan>],
) -> Result<Vec<u8>, WordPortError> {
    let mut doc_xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
         <w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"><w:body>",
    );
    for blk in blocks {
        match blk {
            BodyBlock::Paragraph(spans) => {
                doc_xml.push_str(&format!(
                    "<w:p>{}</w:p>",
                    sitasirs_csl_engine::runs_to_ooxml(spans, None, None)
                ));
            }
            BodyBlock::Field(pf) => {
                doc_xml.push_str(&field_to_ooxml_fragment(pf));
            }
        }
    }
    for sp in extra_paragraphs {
        doc_xml.push_str(&sitasirs_csl_engine::spans_to_ooxml_paragraph(
            sp,
            &ParagraphFormatSpec::apa(),
        ));
    }
    doc_xml.push_str("<w:sectPr/></w:body></w:document>");

    let content_types = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
        <Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">\
        <Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\
        <Default Extension=\"xml\" ContentType=\"application/xml\"/>\
        <Override PartName=\"/word/document.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml\"/>\
        </Types>";
    let rels_xml = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
        <Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
        <Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"word/document.xml\"/>\
        </Relationships>";

    let mut cursor = Cursor::new(Vec::new());
    {
        let mut zw = ZipWriter::new(&mut cursor);
        let opts =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        write_zip_entry(&mut zw, "[Content_Types].xml", content_types, &opts)?;
        write_zip_entry(&mut zw, "_rels/.rels", rels_xml, &opts)?;
        write_zip_entry(&mut zw, "word/document.xml", &doc_xml, &opts)?;
        zw.finish()
            .map_err(|e| WordPortError::InvalidDocx(format!("gagal menutup paket zip: {e}")))?;
    }
    let bytes = cursor.into_inner();

    // Verifikasi: paket harus dapat dibuka kembali dan memuat bagian dokumen utama.
    {
        let mut ar = ZipArchive::new(Cursor::new(bytes.as_slice())).map_err(|e| {
            WordPortError::InvalidDocx(format!("paket .docx hasil penulisan tidak valid: {e}"))
        })?;
        if ar.by_name("word/document.xml").is_err() {
            return Err(WordPortError::InvalidDocx(
                "paket .docx hasil penulisan tidak memuat word/document.xml".to_string(),
            ));
        }
    }
    Ok(bytes)
}

pub fn inspect_docx(path: &Path) -> Result<DocxInspection, WordPortError> {
    let bytes = std::fs::read(path).map_err(|e| WordPortError::Io {
        path: path.display().to_string(),
        message: e.to_string(),
    })?;
    let name = path
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "dokumen.docx".to_string());
    inspect_docx_bytes(&bytes, &name)
}

pub fn inspect_docx_bytes(bytes: &[u8], name: &str) -> Result<DocxInspection, WordPortError> {
    let cursor = Cursor::new(bytes.to_vec());
    let mut archive = ZipArchive::new(cursor)?;

    let mut all_fields: Vec<ParsedDocxField> = Vec::new();
    let mut story_fields: Vec<StoryFieldRecord> = Vec::new();
    let mut blocks: Vec<BodyBlock> = Vec::new();
    let mut all_texts: Vec<String> = Vec::new();

    let stories: [(&str, StoryKind); 3] = [
        ("word/document.xml", StoryKind::MainDocument),
        ("word/footnotes.xml", StoryKind::Footnotes),
        ("word/endnotes.xml", StoryKind::Endnotes),
    ];

    for (entry_name, kind) in stories {
        let Some(idx) = archive.index_for_name(entry_name) else {
            continue;
        };
        let xml_bytes = {
            let mut entry = archive.by_index(idx)?;
            let mut buf = Vec::new();
            entry.read_to_end(&mut buf).map_err(|e| WordPortError::Io {
                path: entry_name.to_string(),
                message: e.to_string(),
            })?;
            buf
        };
        let xml_str = String::from_utf8_lossy(&xml_bytes).into_owned();
        let StoryParseOut {
            blocks: sb,
            records,
        } = parse_story_blocks(&xml_str, kind)?;

        if kind == StoryKind::MainDocument {
            for blk in &sb {
                match blk {
                    BodyBlock::Paragraph(spans) => {
                        all_texts.push(spans.iter().map(|s| s.text.as_str()).collect::<String>());
                    }
                    BodyBlock::Field(f) => all_texts.push(f.flat_result()),
                }
            }
            blocks = sb;
        } else {
            for blk in &sb {
                match blk {
                    BodyBlock::Paragraph(spans) => {
                        all_texts.push(spans.iter().map(|s| s.text.as_str()).collect::<String>());
                    }
                    BodyBlock::Field(f) => all_texts.push(f.flat_result()),
                }
            }
        }

        for r in records {
            all_fields.push(r.field.clone());
            story_fields.push(r);
        }
    }

    Ok(DocxInspection {
        document_name: name.to_string(),
        blocks,
        fields: all_fields,
        story_fields,
        all_paragraph_texts: all_texts,
    })
}

/// Menulis `.docx` dari daftar paragraf `(spans, format)` tanpa field ADDIN (`MockDocument` Export Clean Copy).
pub(crate) fn write_styled_paragraphs_docx(
    paras: &[(Vec<RichSpan>, ParagraphFormatSpec)],
) -> Vec<u8> {
    let mut doc_xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
         <w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"><w:body>",
    );
    for (spans, fmt) in paras {
        if fmt.first_line_indent_pt.abs() < 0.001 && fmt.left_indent_pt.abs() < 0.001 {
            doc_xml.push_str(&format!(
                "<w:p>{}</w:p>",
                sitasirs_csl_engine::runs_to_ooxml(spans, None, None)
            ));
        } else {
            doc_xml.push_str(&sitasirs_csl_engine::spans_to_ooxml_paragraph(spans, fmt));
        }
    }
    doc_xml.push_str("<w:sectPr/></w:body></w:document>");
    build_minimal_docx_zip(&doc_xml)
}

fn build_minimal_docx_zip(doc_xml: &str) -> Vec<u8> {
    let content_types = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
        <Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">\
        <Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\
        <Default Extension=\"xml\" ContentType=\"application/xml\"/>\
        <Override PartName=\"/word/document.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml\"/>\
        </Types>";
    let rels_xml = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
        <Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
        <Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"word/document.xml\"/>\
        </Relationships>";

    let mut cursor = Cursor::new(Vec::new());
    {
        let mut zw = ZipWriter::new(&mut cursor);
        let opts =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        let _ = write_zip_entry(&mut zw, "[Content_Types].xml", content_types, &opts);
        let _ = write_zip_entry(&mut zw, "_rels/.rels", rels_xml, &opts);
        let _ = write_zip_entry(&mut zw, "word/document.xml", doc_xml, &opts);
        let _ = zw.finish();
    }
    cursor.into_inner()
}

/// Menulis `.docx` dengan field `BodyBlock::Field` utuh (untuk snapshot dengan field terpelihara).
pub(crate) fn write_mixed_blocks_docx(
    blocks: &[BodyBlock],
    para_fmts: &std::collections::HashMap<usize, ParagraphFormatSpec>,
) -> Vec<u8> {
    let mut doc_xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
         <w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"><w:body>",
    );
    for (bi, blk) in blocks.iter().enumerate() {
        match blk {
            BodyBlock::Paragraph(spans) => {
                if let Some(fmt) = para_fmts.get(&bi) {
                    doc_xml.push_str(&sitasirs_csl_engine::spans_to_ooxml_paragraph(spans, fmt));
                } else {
                    doc_xml.push_str(&format!(
                        "<w:p>{}</w:p>",
                        sitasirs_csl_engine::runs_to_ooxml(spans, None, None)
                    ));
                }
            }
            BodyBlock::Field(pf) => {
                doc_xml.push_str(&field_to_ooxml_fragment(pf));
            }
        }
    }
    doc_xml.push_str("<w:sectPr/></w:body></w:document>");
    build_minimal_docx_zip(&doc_xml)
}

// ===================== CLEAN COPY TINGKAT BERKAS `.docx` (tanpa mengubah file asli) =====================

fn run_contains_fldchar_type(chunk: &str, want: &str) -> bool {
    if !chunk.contains("fldChar") {
        return false;
    }
    let Some(p) = chunk.find("fldCharType") else {
        return false;
    };
    let rest = &chunk[p..];
    let Some(q1) = rest.find('"') else {
        return false;
    };
    let after = &rest[q1 + 1..];
    let Some(q2) = after.find('"') else {
        return false;
    };
    after.get(..q2).unwrap_or("").eq_ignore_ascii_case(want)
}

fn extract_all_instr_texts(chunk: &str) -> String {
    let mut out = String::new();
    let mut s = chunk;
    while let Some(a) = s.find("<w:instrText") {
        let after_open = &s[a..];
        let Some(gt) = after_open.find('>') else {
            break;
        };
        let rest_after_gt = &after_open[gt + 1..];
        let Some(end_rel) = rest_after_gt.find("</w:instrText>") else {
            break;
        };
        out.push_str(rest_after_gt.get(..end_rel).unwrap_or(""));
        s = rest_after_gt
            .get(end_rel + "</w:instrText>".len()..)
            .unwrap_or("");
    }
    out.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
}

fn next_run_or_fldsimple(xml: &str, from: usize) -> Option<(usize, bool)> {
    let b = xml.as_bytes();
    let mut i = from;
    while i < b.len() {
        if b.get(i) == Some(&b'<') {
            let tail = xml.get(i..).unwrap_or("");
            if tail.starts_with("<w:fldSimple") {
                let after = b.get(i + 12).copied();
                if matches!(
                    after,
                    Some(b'>') | Some(b' ') | Some(b'\t') | Some(b'\r') | Some(b'\n')
                ) {
                    return Some((i, true));
                }
            } else if tail.starts_with("<w:r") {
                let after = b.get(i + 4).copied();
                if matches!(
                    after,
                    Some(b'>') | Some(b' ') | Some(b'\t') | Some(b'\r') | Some(b'\n')
                ) {
                    return Some((i, false));
                }
            }
        }
        i += 1;
    }
    None
}

struct CleanTrack {
    in_result: bool,
    is_addin: bool,
    instr: String,
    held_xml: String,
}

fn strip_addin_fields_from_xml(xml: &str) -> (String, usize) {
    let mut out = String::with_capacity(xml.len());
    let mut stack: Vec<CleanTrack> = Vec::new();
    let mut removed_fields = 0_usize;
    let mut cursor = 0_usize;

    while let Some((start, is_simple)) = next_run_or_fldsimple(xml, cursor) {
        if start > cursor {
            out.push_str(xml.get(cursor..start).unwrap_or(""));
        }

        if is_simple {
            let Some(open_rel) = xml.get(start..).and_then(|t| t.find('>')) else {
                out.push_str(xml.get(start..).unwrap_or(""));
                cursor = xml.len();
                break;
            };
            let open_abs_end = start + open_rel + 1;
            let Some(close_rel) = xml
                .get(open_abs_end..)
                .and_then(|t| t.find("</w:fldSimple>"))
            else {
                out.push_str(xml.get(start..).unwrap_or(""));
                cursor = xml.len();
                break;
            };
            let close_abs = open_abs_end + close_rel;
            let close_end = close_abs + "</w:fldSimple>".len();
            let open_tag = xml.get(start..open_abs_end).unwrap_or("");
            let is_addin = open_tag.to_ascii_uppercase().contains("ADDIN");
            if is_addin {
                out.push_str(xml.get(open_abs_end..close_abs).unwrap_or(""));
                removed_fields += 1;
            } else {
                out.push_str(xml.get(start..close_end).unwrap_or(""));
            }
            cursor = close_end;
            continue;
        }

        let Some(close_rel) = xml.get(start..).and_then(|t| t.find("</w:r>")) else {
            out.push_str(xml.get(start..).unwrap_or(""));
            cursor = xml.len();
            break;
        };
        let end = start + close_rel + "</w:r>".len();
        let chunk = xml.get(start..end).unwrap_or("");
        cursor = end;

        if run_contains_fldchar_type(chunk, "begin") {
            stack.push(CleanTrack {
                in_result: false,
                is_addin: false,
                instr: String::new(),
                held_xml: chunk.to_string(),
            });
            continue;
        }

        if run_contains_fldchar_type(chunk, "end") {
            if let Some(done) = stack.pop() {
                if !done.is_addin {
                    out.push_str(&done.held_xml);
                    out.push_str(chunk);
                } else {
                    // field ADDIN: buang `end` run, tapi pastikan sisa `held_xml` non-field tidak tertinggal.
                    if !done.held_xml.trim().is_empty() {
                        out.push_str(&done.held_xml);
                    }
                }
            } else {
                out.push_str(chunk);
            }
            continue;
        }

        let top_is_instr = stack.last().is_some_and(|t| !t.in_result);
        if top_is_instr {
            let instr_part = extract_all_instr_texts(chunk);
            if let Some(top) = stack.last_mut() {
                if !instr_part.is_empty() {
                    top.instr.push_str(&instr_part);
                    if !top.is_addin
                        && top
                            .instr
                            .trim_start()
                            .to_ascii_uppercase()
                            .starts_with("ADDIN")
                    {
                        top.is_addin = true;
                        top.held_xml.clear();
                        removed_fields += 1;
                    }
                }
                if !top.is_addin {
                    top.held_xml.push_str(chunk);
                }
                if run_contains_fldchar_type(chunk, "separate") {
                    top.in_result = true;
                    if !top.is_addin {
                        // field non-ADDIN (PAGE/TOC/HYPERLINK): tulis seluruh bagian instruksi apa adanya.
                        out.push_str(&top.held_xml);
                    }
                    top.held_xml.clear();
                }
            }
        } else {
            // Sudah di fase hasil (atau di luar field): simpan run hasil beserta `w:rPr` (`w:i`, font, dll.)!
            out.push_str(chunk);
        }
    }

    if cursor < xml.len() {
        out.push_str(xml.get(cursor..).unwrap_or(""));
    }
    // Keamanan tambahan: bila ada field non-ADDIN yang belum sempat ditutup `separate` karena XML rusak, pulihkan buffer-nya.
    for rest in stack {
        if !rest.is_addin {
            out.push_str(&rest.held_xml);
        }
    }
    (out, removed_fields)
}

/// Membuat file `*_clean.docx` (`dest`) dari file `.docx` sumber (`input`) **tanpa mengubah satu byte pun pada `input`**.
/// Saluruh entri ZIP lain (`styles.xml`, media, footnotes, header, dll.) disalin apa adanya; hanya story XML
/// (`word/document.xml`, `word/footnotes.xml`, `word/endnotes.xml`) yang dibersihkan dari field `ADDIN` dengan
/// mempertahankan run hasil beserta format aslinya (`<w:i/>`, `<w:pPr><w:ind .../>`).
/// Mengembalikan jumlah field ADDIN yang di-*unlink*.
pub fn export_clean_docx_file(input: &Path, dest: &Path) -> Result<usize, WordPortError> {
    let bytes = std::fs::read(input).map_err(|e| WordPortError::Io {
        path: input.display().to_string(),
        message: e.to_string(),
    })?;
    let mut archive = ZipArchive::new(Cursor::new(bytes))?;

    let targets = [
        "word/document.xml",
        "word/footnotes.xml",
        "word/endnotes.xml",
    ];
    let mut cleaned_entries: std::collections::HashMap<String, Vec<u8>> =
        std::collections::HashMap::new();
    let mut total_removed = 0_usize;

    for tname in targets {
        let Some(idx) = archive.index_for_name(tname) else {
            continue;
        };
        let raw = {
            let mut entry = archive.by_index(idx)?;
            let mut buf = Vec::new();
            entry.read_to_end(&mut buf).map_err(|e| WordPortError::Io {
                path: tname.to_string(),
                message: e.to_string(),
            })?;
            buf
        };
        let text = String::from_utf8_lossy(&raw).into_owned();
        let (cleaned, n) = strip_addin_fields_from_xml(&text);
        total_removed += n;
        cleaned_entries.insert(tname.to_string(), cleaned.into_bytes());
    }

    let mut out_buf = Cursor::new(Vec::new());
    {
        let mut zw = ZipWriter::new(&mut out_buf);
        let opts =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        let n_entries = archive.len();
        for i in 0..n_entries {
            let mut entry = archive.by_index(i)?;
            let name = entry.name()?.into_owned();
            if entry.is_dir() || name.ends_with('/') {
                continue;
            }
            zw.start_file(&name, opts)
                .map_err(|e| WordPortError::InvalidDocx(e.to_string()))?;
            if let Some(repl) = cleaned_entries.get(&name) {
                zw.write_all(repl).map_err(|e| WordPortError::Io {
                    path: name.clone(),
                    message: e.to_string(),
                })?;
            } else {
                let mut buf = Vec::new();
                entry.read_to_end(&mut buf).map_err(|e| WordPortError::Io {
                    path: name.clone(),
                    message: e.to_string(),
                })?;
                zw.write_all(&buf).map_err(|e| WordPortError::Io {
                    path: name.clone(),
                    message: e.to_string(),
                })?;
            }
        }
        zw.finish()
            .map_err(|e| WordPortError::InvalidDocx(e.to_string()))?;
    }

    // Tulis atomik melalui helper `atomic_write` milik `core-model` agar tidak meninggalkan file setengah jadi.
    sitasirs_core_model::atomic_write(dest, &out_buf.into_inner()).map_err(|e| {
        WordPortError::Io {
            path: dest.display().to_string(),
            message: e.to_string(),
        }
    })?;
    Ok(total_removed)
}
