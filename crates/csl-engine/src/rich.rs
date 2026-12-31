//! Representasi rich-text (`RichSpan`) hasil render CSL dan konverter ke teks polos, RTF, dan OOXML.

use serde::{Deserialize, Serialize};

/// Satu rentang teks berformat (italic, bold, underline, superscript, subscript, small caps, tautan).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct RichSpan {
    pub text: String,
    #[serde(default)]
    pub italic: bool,
    #[serde(default)]
    pub bold: bool,
    #[serde(default)]
    pub underline: bool,
    #[serde(default)]
    pub superscript: bool,
    #[serde(default)]
    pub subscript: bool,
    #[serde(default)]
    pub small_caps: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
}

impl RichSpan {
    pub fn plain(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            ..Self::default()
        }
    }

    pub fn is_plain_style(&self) -> bool {
        !self.italic
            && !self.bold
            && !self.underline
            && !self.superscript
            && !self.subscript
            && !self.small_caps
    }
}

/// Parameter format paragraf Word (`ParagraphFormat.LeftIndent` & `FirstLineIndent` dalam point,
/// `1 inch = 72 point`, sehingga hanging indent 1,27 cm = 0,5 inci = `36 pt`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParagraphFormatSpec {
    pub left_indent_pt: f32,
    pub first_line_indent_pt: f32,
    pub space_after_pt: f32,
    pub line_spacing_multiple: f32,
}

impl Default for ParagraphFormatSpec {
    fn default() -> Self {
        Self::apa()
    }
}

impl ParagraphFormatSpec {
    /// Standar APA: *hanging indent* 0,5 inci = `36 pt` (`LeftIndent = 36`, `FirstLineIndent = -36`).
    pub const fn apa() -> Self {
        Self {
            left_indent_pt: 36.0,
            first_line_indent_pt: -36.0,
            space_after_pt: 8.0,
            line_spacing_multiple: 1.0,
        }
    }

    /// Penomoran numerik IEEE/Vancouver: label `[1]` menjorok (`LeftIndent = 24`, `FirstLineIndent = -24`).
    pub const fn numeric() -> Self {
        Self {
            left_indent_pt: 24.0,
            first_line_indent_pt: -24.0,
            space_after_pt: 4.0,
            line_spacing_multiple: 1.0,
        }
    }

    /// Tanpa indent khusus (dipakai gaya Harvard/Chicago tertentu bila tidak meminta hanging indent).
    pub const fn plain() -> Self {
        Self {
            left_indent_pt: 0.0,
            first_line_indent_pt: 0.0,
            space_after_pt: 8.0,
            line_spacing_multiple: 1.0,
        }
    }
}

/// Menggabungkan seluruh teks span menjadi teks polos tanpa markup.
pub fn spans_to_plain(spans: &[RichSpan]) -> String {
    spans.iter().map(|s| s.text.as_str()).collect()
}

/// Alias yang nyaman digunakan di luar crate.
pub fn plain_text(spans: &[RichSpan]) -> String {
    spans_to_plain(spans)
}

fn rtf_escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut buf = [0_u16; 2];
    for ch in text.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '{' => out.push_str("\\{"),
            '}' => out.push_str("\\}"),
            '\n' => out.push_str("\\line "),
            '\r' => {}
            '\t' => out.push_str("\\tab "),
            c if c.is_ascii() && !c.is_control() => out.push(c),
            _ => {
                for unit in ch.encode_utf16(&mut buf) {
                    let signed = i16::from_ne_bytes(unit.to_ne_bytes());
                    out.push_str(&format!("\\u{signed}?"));
                }
            }
        }
    }
    out
}

fn twips(pt: f32) -> i32 {
    (pt * 20.0).round() as i32
}

/// Mengubah daftar span menjadi fragmen RTF (`{\rtf1 ...}` atau isi di dalam grup paragraf) lengkap
/// dengan atribut italic, bold, underline, superscript/subscript, small caps, dan hyperlink.
pub fn spans_to_rtf(spans: &[RichSpan], para: &ParagraphFormatSpec) -> String {
    let left = twips(para.left_indent_pt);
    let first = twips(para.first_line_indent_pt);
    let after = twips(para.space_after_pt);
    let sl = (para.line_spacing_multiple.max(0.5) * 240.0).round() as i32;
    let mut out = format!("\\pard\\li{left}\\fi{first}\\sa{after}\\sl{sl}\\slmult1 ");

    let span_group = |sp: &RichSpan| -> String {
        let mut g = String::from("{");
        if sp.italic {
            g.push_str("\\i ");
        }
        if sp.bold {
            g.push_str("\\b ");
        }
        if sp.underline {
            g.push_str("\\ul ");
        }
        if sp.small_caps {
            g.push_str("\\scaps ");
        }
        if sp.superscript {
            g.push_str("\\super ");
        } else if sp.subscript {
            g.push_str("\\sub ");
        }
        g.push_str(&rtf_escape(&sp.text));
        g.push('}');
        g
    };

    for sp in spans {
        if sp.text.is_empty() {
            continue;
        }
        if let Some(url) = sp.link.as_deref().map(str::trim).filter(|u| !u.is_empty()) {
            let clean_url: String = url
                .chars()
                .filter(|c| is_safe_hyperlink_char(*c))
                .collect();
            out.push_str("{\\field{\\*\\fldinst HYPERLINK \"");
            out.push_str(&clean_url);
            out.push_str("\"}{\\fldrslt ");
            out.push_str(&span_group(sp));
            out.push_str("}}");
        } else {
            out.push_str(&span_group(sp));
        }
        out.push(' ');
    }
    out.push_str("\\par ");
    out
}

/// Mengubah teks menjadi string XML escape aman untuk OOXML.
///
/// Selain `& < > "`, karakter yang **ilegal menurut XML 1.0** dibuang:
/// `#x0`–`#x8`, `#xB`, `#xC`, `#xE`–`#x1F`, serta `#xFFFE`/`#xFFFF`. Karakter kendali seperti
/// ini sering masuk lewat ekstraksi teks PDF; membiarkannya membuat Word menolak membuka
/// dokumen dengan pesan galat yang tidak membantu pengguna.
pub fn xml_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ if !is_xml10_legal_char(ch) => {}
            _ => out.push(ch),
        }
    }
    out
}

/// Apakah `c` legal menurut produksi `Char` XML 1.0 (edisi kelima).
fn is_xml10_legal_char(c: char) -> bool {
    matches!(c, '\u{9}' | '\u{A}' | '\u{D}')
        || ('\u{20}'..='\u{D7FF}').contains(&c)
        || ('\u{E000}'..='\u{FFFD}').contains(&c)
        || ('\u{10000}'..='\u{10FFFF}').contains(&c)
}

/// Karakter yang aman di dalam target field `HYPERLINK "..."` RTF.
///
/// Backslash, kurawal, dan tanda kutip akan merusak struktur kontrol RTF; spasi dan karakter
/// kendali juga dibuang karena tidak valid di dalam target field.
fn is_safe_hyperlink_char(c: char) -> bool {
    !matches!(c, '\\' | '{' | '}' | '"') && !c.is_whitespace() && !c.is_control()
}

fn ooxml_rpr(sp: &RichSpan, base_font: Option<&str>, font_size_half_points: Option<u32>) -> String {
    let mut rpr = String::from("<w:rPr>");
    if let Some(font) = base_font {
        let f = xml_escape(font);
        rpr.push_str(&format!(
            "<w:rFonts w:ascii=\"{f}\" w:hAnsi=\"{f}\" w:cs=\"{f}\"/>"
        ));
    }
    if sp.bold {
        rpr.push_str("<w:b/>");
    }
    if sp.italic {
        rpr.push_str("<w:i/>");
    }
    if sp.small_caps {
        rpr.push_str("<w:smallCaps/>");
    }
    if sp.underline || sp.link.is_some() {
        rpr.push_str("<w:u w:val=\"single\"/>");
    }
    if let Some(sz) = font_size_half_points {
        rpr.push_str(&format!("<w:sz w:val=\"{sz}\"/><w:szCs w:val=\"{sz}\"/>"));
    }
    if sp.superscript {
        rpr.push_str("<w:vertAlign w:val=\"superscript\"/>");
    } else if sp.subscript {
        rpr.push_str("<w:vertAlign w:val=\"subscript\"/>");
    }
    rpr.push_str("</w:rPr>");
    rpr
}

/// Mengubah daftar `RichSpan` menjadi potongan `<w:r>` OOXML (tanpa `<w:p>` pembungkus) untuk
/// disisipkan sebagai isi hasil field Word (`Fields.Add` dengan `Range`) atau paragraf daftar pustaka.
pub fn runs_to_ooxml(
    spans: &[RichSpan],
    font: Option<&str>,
    size_half_points: Option<u32>,
) -> String {
    let mut out = String::new();
    for sp in spans {
        if sp.text.is_empty() {
            continue;
        }
        let rpr = ooxml_rpr(sp, font, size_half_points);
        out.push_str("<w:r>");
        out.push_str(&rpr);
        if sp.text.contains('\n') {
            for (idx, part) in sp.text.split('\n').enumerate() {
                if idx > 0 {
                    out.push_str("<w:br/>");
                }
                out.push_str(&format!(
                    "<w:t xml:space=\"preserve\">{}</w:t>",
                    xml_escape(part)
                ));
            }
        } else {
            out.push_str(&format!(
                "<w:t xml:space=\"preserve\">{}</w:t>",
                xml_escape(&sp.text)
            ));
        }
        out.push_str("</w:r>");
    }
    out
}

/// Menghasilkan satu elemen `<w:p>` OOXML penuh dengan `w:pPr` indentasi (`w:left`, `w:hanging` dalam twip)
/// dan format paragraf (spasi antar-baris, jarak antar-entri), berisi seluruh run berformat.
pub fn spans_to_ooxml_paragraph(spans: &[RichSpan], para: &ParagraphFormatSpec) -> String {
    let left = twips(para.left_indent_pt).max(0);
    let hanging = (-twips(para.first_line_indent_pt)).max(0);
    let first_line = twips(para.first_line_indent_pt).max(0);
    let after = twips(para.space_after_pt).max(0);
    let line = (para.line_spacing_multiple.max(0.5) * 240.0).round() as i32;
    let ind = if hanging > 0 {
        format!("<w:ind w:left=\"{left}\" w:hanging=\"{hanging}\"/>")
    } else if first_line > 0 {
        format!("<w:ind w:left=\"{left}\" w:firstLine=\"{first_line}\"/>")
    } else if left > 0 {
        format!("<w:ind w:left=\"{left}\"/>")
    } else {
        String::new()
    };
    format!(
        "<w:p><w:pPr><w:spacing w:after=\"{after}\" w:line=\"{line}\" w:lineRule=\"auto\"/>{ind}</w:pPr>{}</w:p>",
        runs_to_ooxml(spans, None, None)
    )
}
