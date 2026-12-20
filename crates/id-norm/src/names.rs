//! Pembersih gelar akademik pada nama penulis dan struktur nama orang.
//!
//! **Peringatan domain (MASTER_PROMPT.md §5.4):** fungsi di modul ini dirancang khusus untuk string
//! **nama orang/penulis** dan tidak boleh dijalankan pada judul artikel/buku.

use serde_json::{Value, json};

/// Struktur nama person yang siap dikonversi ke entri CSL-JSON (`family`/`given` atau `literal`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PersonName {
    pub family_name: String,
    pub given_name: String,
    pub suffix: String,
    /// Bila `Some`, nama ini diperlakukan sebagai nama tunggal/organisasi literal tanpa koma maupun inisial.
    pub literal_name: Option<String>,
    pub is_single_name: bool,
}

impl PersonName {
    /// Mengubah ke representasi penulis CSL-JSON (`{"literal": ...}` untuk satu kata/nama tunggal).
    pub fn to_csl_json(&self) -> Value {
        if self.is_single_name || self.literal_name.is_some() {
            let lit = self
                .literal_name
                .as_deref()
                .unwrap_or(self.family_name.as_str());
            json!({ "literal": lit })
        } else {
            let mut obj = serde_json::Map::new();
            obj.insert(
                "family".to_string(),
                Value::String(self.family_name.clone()),
            );
            if !self.given_name.trim().is_empty() {
                obj.insert("given".to_string(), Value::String(self.given_name.clone()));
            }
            if !self.suffix.trim().is_empty() {
                obj.insert("suffix".to_string(), Value::String(self.suffix.clone()));
            }
            Value::Object(obj)
        }
    }

    /// Menghasilkan nama belakang untuk pembuat citekey.
    pub fn family_for_citekey(&self) -> &str {
        if self.family_name.is_empty() {
            self.literal_name.as_deref().unwrap_or("")
        } else {
            self.family_name.as_str()
        }
    }
}

/// Pasangan nama penulis yang sudah dibersihkan dari gelar, ditambah daftar gelar yang dihapus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CleanedAuthor {
    pub cleaned: String,
    pub person: PersonName,
    pub removed_titles: Vec<String>,
}

/// Gelar di depan nama (harus muncul sebagai token awal).
const PREFIX_TITLES: &[&str] = &["prof", "dr", "drs", "dra", "ir", "h", "hj", "ns", "apt"];

/// Singkatan gelar lengkap (huruf kecil, seluruh tanda titik dihapus).
/// Kunci dengan panjang minimal 2 sehingga inisial nama biasa seperti `"M."` (`"m"`) atau `"B."` (`"b"`)
/// TIDAK pernah terhapus sebagai gelar.
const KNOWN_DEGREES: &[&str] = &[
    // Sarjana Indonesia
    "st",
    "skom",
    "ssi",
    "spd",
    "se",
    "sh",
    "ssos",
    "sked",
    "skep",
    "sfarm",
    "spsi",
    "sag",
    "shum",
    "sars",
    "sdes",
    "sstat",
    "smat",
    "sfis",
    "skim",
    "sbio",
    "sgeol",
    "skel",
    "sgz",
    "sikm",
    "sfil",
    "sth",
    "spdi",
    "ssosi",
    "sagi",
    "sip",
    "sgizi",
    "sbis",
    "spol",
    "ssosiol",
    "sep",
    "sm",
    "shb",
    "strkes",
    "strkeb",
    "strrad",
    "sstk",
    "ss",
    "sak",
    "si",
    "sik",
    "skf",
    "sks",
    "sp",
    "stt",
    "stn",
    // Magister
    "mt",
    "mkom",
    "msi",
    "msc",
    "mpd",
    "mm",
    "mkes",
    "mhum",
    "mph",
    "mphil",
    "mba",
    "ms",
    "ma",
    "meng",
    "mengsc",
    "mstat",
    "mak",
    "me",
    "mth",
    "mkep",
    "mkeb",
    "mfarm",
    "mip",
    "mpharm",
    "mmed",
    "mmsp",
    "mgs",
    "menv",
    "mibm",
    "mc",
    "mcms",
    "mcs",
    "mcs",
    "mis",
    "mits",
    "msis",
    "md",
    "med",
    "mpa",
    "mpp",
    "mcrp",
    "mp",
    "mkm",
    "mkes",
    "mpkk",
    "mws",
    "mchl",
    "mthb",
    // Doktor & internasional
    "phd",
    "dphil",
    "edd",
    "psyd",
    "pharmd",
    "msc",
    "llb",
    "llm",
    "jd",
    "md",
    "dvm",
    "mbbs",
    "do",
    "bs",
    "ba",
    "bsc",
    "beng",
    "btech",
    "bpharm",
    "bed",
    "bfa",
    "bmus",
    "bmed",
    "bnurs",
    "bns",
    "bhsc",
    "bscn",
    "bcomm",
    "bcom",
    "bac",
    "bcan",
    "bpa",
    "bsw",
    // Spesialis kedokteran Indonesia
    "sppd",
    "spog",
    "spa",
    "spjp",
    "spb",
    "spkj",
    "sprad",
    "sps",
    "sptht",
    "spak",
    "spkk",
    "spgk",
    "spkfr",
    "spkn",
    "spand",
    "spdlp",
    "spkl",
    "spond",
    "sprm",
    "spum",
    "spkn",
    "spesialis",
];

fn compact_degree_key(token: &str) -> String {
    token
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect::<String>()
        .to_ascii_lowercase()
}

fn is_exact_degree_token(token: &str) -> bool {
    let compact = compact_degree_key(token);
    compact.len() >= 2 && KNOWN_DEGREES.contains(&compact.as_str())
}

fn is_suffix_name_part(token: &str) -> bool {
    matches!(
        token.to_ascii_lowercase().as_str(),
        "jr" | "jr." | "sr" | "sr." | "ii" | "iii" | "iv"
    )
}

fn segment_is_all_degrees(segment: &str) -> bool {
    let tokens: Vec<&str> = segment
        .split_whitespace()
        .filter(|w| !w.is_empty() && *w != "&")
        .collect();
    if tokens.is_empty() {
        return false;
    }
    let mut i = 0_usize;
    while i < tokens.len() {
        if is_exact_degree_token(tokens[i]) {
            i += 1;
        } else if i + 1 < tokens.len()
            && is_exact_degree_token(&format!("{}{}", tokens[i], tokens[i + 1]))
        {
            i += 2;
        } else {
            return false;
        }
    }
    true
}

/// Membersihkan gelar depan dan belakang dari satu string **nama penulis** (bukan judul).
pub fn strip_degrees(raw_author: &str) -> (String, Vec<String>) {
    let normalized = raw_author
        .replace(['\u{00A0}', '\u{202F}'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let mut removed = Vec::new();
    if normalized.is_empty() {
        return (String::new(), removed);
    }

    let segments: Vec<&str> = normalized
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    if segments.is_empty() {
        return (String::new(), removed);
    }

    // Pertahankan segmen pertama sebagai bagian nama; segmen setelah koma hanya dibuang bila murni gelar
    // (contoh `"Budi Santoso, S.T., M.Kom."`) dan tidak dibuang bila itu bagian nama kedua (`"Santoso, Budi"`).
    let mut name_part = segments[0].to_string();
    for seg in &segments[1..] {
        if segment_is_all_degrees(seg) {
            removed.push((*seg).to_string());
        } else if !name_part.ends_with(' ') {
            // Nama dengan koma non-gelar jarang untuk non-BibTeX; pertahankan kata pertama saja kecuali nama belakang saja.
            if seg.len() < 25
                && name_part.split_whitespace().count() == 1
                && !name_part.contains('.')
            {
                // Misal "Santoso, Budi" — gabung natural "Budi Santoso" bila belum ada spasi dan bukan gelar.
                name_part = format!("{} {}", seg.trim(), name_part);
            }
        }
    }

    let mut tokens: Vec<String> = name_part.split_whitespace().map(str::to_string).collect();

    // Keluarkan gelar di belakang satu per satu (atau pasangan dua token seperti `M.` + `Si.`).
    loop {
        let mut changed = false;
        while let Some(last) = tokens.last() {
            if is_exact_degree_token(last) {
                removed.push(tokens.remove(tokens.len() - 1));
                changed = true;
            } else if tokens.len() >= 2 {
                let n = tokens.len();
                let pair = format!("{}{}", tokens[n - 2], tokens[n - 1]);
                if is_exact_degree_token(&pair) {
                    let second = tokens.pop().unwrap_or_default();
                    let first = tokens.pop().unwrap_or_default();
                    removed.push(format!("{first} {second}"));
                    changed = true;
                } else {
                    break;
                }
            } else {
                break;
            }
        }
        if !changed {
            break;
        }
    }

    // Keluarkan gelar kehormatan di depan (hanya token huruf kecil yang persis cocok tanpa berarti nama depan umum).
    while let Some(first) = tokens.first() {
        let key = compact_degree_key(first);
        // `"H."` atau `"H"` sebagai gelar Haji pada awal string dengan 2+ kata dihapus,
        // kecuali string memang hanya satu kata tunggal bernama `"Ir"` (tidak mungkin).
        if PREFIX_TITLES.contains(&key.as_str()) {
            removed.push(tokens.remove(0));
        } else {
            break;
        }
    }

    (tokens.join(" "), removed)
}

fn looks_like_particle(word: &str) -> bool {
    matches!(
        word.to_ascii_lowercase().as_str(),
        "van"
            | "von"
            | "de"
            | "del"
            | "della"
            | "di"
            | "da"
            | "dos"
            | "das"
            | "la"
            | "le"
            | "du"
            | "zu"
            | "zum"
            | "bin"
            | "binti"
            | "ibn"
            | "al"
            | "der"
            | "den"
            | "ten"
            | "ter"
    )
}

/// Mengurai satu string nama bebas menjadi `PersonName`.
pub fn parse_person(raw: &str) -> PersonName {
    let (cleaned, _) = strip_degrees(raw);
    if cleaned.is_empty() {
        return PersonName {
            family_name: String::new(),
            given_name: String::new(),
            suffix: String::new(),
            literal_name: Some(raw.trim().to_string()).filter(|s| !s.is_empty()),
            is_single_name: true,
        };
    }
    let words: Vec<&str> = cleaned.split_whitespace().collect();
    if words.len() == 1 {
        let w = words[0].to_string();
        return PersonName {
            family_name: w.clone(),
            given_name: String::new(),
            suffix: String::new(),
            literal_name: Some(w),
            is_single_name: true,
        };
    }

    let mut suffix = String::new();
    let mut end_idx = words.len();
    if words.len() > 2 && is_suffix_name_part(words[words.len() - 1]) {
        suffix = words[words.len() - 1].to_string();
        end_idx -= 1;
    }
    let core = &words[..end_idx];

    let mut fam_start = core.len() - 1;
    while fam_start > 0 && looks_like_particle(core[fam_start - 1]) {
        fam_start -= 1;
    }
    PersonName {
        given_name: core[..fam_start].join(" "),
        family_name: core[fam_start..].join(" "),
        suffix,
        literal_name: None,
        is_single_name: false,
    }
}

/// Membersihkan gelar dan membangun `PersonName` siap simpan database.
pub fn clean_author_name(raw: &str) -> CleanedAuthor {
    let (cleaned, removed_titles) = strip_degrees(raw);
    let person = parse_person(&cleaned);
    CleanedAuthor {
        cleaned,
        person,
        removed_titles,
    }
}

/// Membalik (`Swap`) nama depan dan belakang satu klik.
pub fn swap_person_parts(person: &PersonName) -> PersonName {
    if person.is_single_name || person.literal_name.is_some() {
        return PersonName {
            family_name: person.family_name.clone(),
            given_name: String::new(),
            suffix: person.suffix.clone(),
            literal_name: None,
            is_single_name: false,
        };
    }
    PersonName {
        family_name: person.given_name.clone(),
        given_name: person.family_name.clone(),
        suffix: person.suffix.clone(),
        literal_name: None,
        is_single_name: false,
    }
}

/// Mengurai entri penulis BibTeX (`First Last`, `Last, First`, atau korporat berkurawal `{{BRIN}}`).
fn outer_braces_wrap_all(s: &str) -> bool {
    let mut depth = 0_i32;
    let total_chars = s.chars().count();
    for (i, c) in s.chars().enumerate() {
        if c == '{' {
            depth += 1;
        } else if c == '}' {
            depth -= 1;
            if depth == 0 && i + 1 != total_chars {
                return false;
            }
            if depth < 0 {
                return false;
            }
        }
    }
    depth == 0
}

pub fn parse_bibtex_author(raw: &str) -> PersonName {
    let trimmed = raw.trim();
    if trimmed.starts_with('{') && trimmed.ends_with('}') && outer_braces_wrap_all(trimmed) {
        let inner_unbraced: String = trimmed[1..trimmed.len() - 1]
            .chars()
            .filter(|c| *c != '{' && *c != '}')
            .collect();
        let inner = inner_unbraced.trim().to_string();
        if !inner.is_empty() {
            return PersonName {
                family_name: inner.clone(),
                given_name: String::new(),
                suffix: String::new(),
                literal_name: Some(inner),
                is_single_name: true,
            };
        }
    }
    let without_braces: String = trimmed.chars().filter(|c| *c != '{' && *c != '}').collect();
    let (de_gelar, _) = strip_degrees(&without_braces);
    if let Some((family, given)) = de_gelar.split_once(',') {
        let family = family.trim().to_string();
        let given = given.trim().to_string();
        if given.is_empty() {
            return PersonName {
                literal_name: Some(family.clone()),
                family_name: family,
                given_name: String::new(),
                suffix: String::new(),
                is_single_name: true,
            };
        }
        return PersonName {
            family_name: family,
            given_name: given,
            suffix: String::new(),
            literal_name: None,
            is_single_name: false,
        };
    }
    parse_person(&de_gelar)
}

/// Membagi daftar penulis BibTeX berdasarkan kata `and` di luar kurung kurawal.
pub fn split_bibtex_authors(field: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut depth = 0_i32;
    let mut start = 0_usize;
    let bytes = field.as_bytes();
    let mut i = 0_usize;
    while i < bytes.len() {
        match bytes[i] {
            b'{' => {
                depth += 1;
                i += 1;
                continue;
            }
            b'}' => {
                depth -= 1;
                i += 1;
                continue;
            }
            _ => {}
        }
        if depth == 0
            && (bytes[i] == b'a' || bytes[i] == b'A')
            && i + 3 <= bytes.len()
            && field[i..i + 3].eq_ignore_ascii_case("and")
        {
            let before_ok = i == 0 || bytes[i - 1].is_ascii_whitespace() || bytes[i - 1] == b'}';
            let after_ok =
                i + 3 == bytes.len() || bytes[i + 3].is_ascii_whitespace() || bytes[i + 3] == b'{';
            if before_ok && after_ok {
                let left = field[start..i].trim().to_string();
                if !left.is_empty() {
                    parts.push(left);
                }
                i += 3;
                start = i;
                continue;
            }
        }
        i += 1;
    }
    let tail = field[start.min(field.len())..].trim();
    if !tail.is_empty() {
        parts.push(tail.to_string());
    }
    parts
}

/// Membagi daftar penulis teks biasa berdasarkan `;`, ` and `, atau ` dan `.
pub fn split_plain_authors(field: &str) -> Vec<String> {
    let mut result = Vec::new();
    for chunk in field.split(';') {
        let lower = chunk.to_lowercase();
        let markers = [" and ", " dan "];
        let mut last = 0_usize;
        let mut search_pos = 0_usize;
        while search_pos < chunk.len() {
            let mut next_match: Option<(usize, usize)> = None;
            for m in markers {
                if let Some(p) = lower[search_pos..].find(m) {
                    let abs = search_pos + p;
                    if next_match.is_none_or(|(prev_abs, _)| abs < prev_abs) {
                        next_match = Some((abs, m.len()));
                    }
                }
            }
            if let Some((abs, len)) = next_match {
                let seg = chunk[last..abs].trim();
                if !seg.is_empty() {
                    result.push(seg.to_string());
                }
                last = abs + len;
                search_pos = last;
            } else {
                break;
            }
        }
        let seg = chunk[last..].trim();
        if !seg.is_empty() {
            result.push(seg.to_string());
        }
    }
    result
}

/// Mengubah `PersonName` menjadi string rapi untuk tampilan tabel (`Family, Given` atau nama literal).
pub fn display_person(person: &PersonName) -> String {
    if person.is_single_name || person.literal_name.is_some() {
        person
            .literal_name
            .clone()
            .unwrap_or_else(|| person.family_name.clone())
    } else if person.given_name.is_empty() {
        person.family_name.clone()
    } else {
        format!("{}, {}", person.family_name, person.given_name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indonesian_degrees_are_stripped_without_touching_names() {
        let c = clean_author_name("Prof. Dr. H. Budi Santoso, S.T., M.Kom., Ph.D.");
        assert_eq!(c.cleaned, "Budi Santoso", "removed={:?}", c.removed_titles);
        assert_eq!(c.person.given_name, "Budi");
        assert_eq!(c.person.family_name, "Santoso");
        assert!(!c.removed_titles.is_empty());

        let d = clean_author_name("Drs. Masroni, S.Sos., M.Si.");
        assert_eq!(d.cleaned, "Masroni");
        assert!(
            d.person.is_single_name,
            "Sukarno/Masroni satu kata tetap nama literal"
        );
        assert_eq!(d.person.to_csl_json(), json!({"literal": "Masroni"}));

        let e = clean_author_name("Ir. Hj. Siti Aminah, M.Pd., M.Sc.");
        assert_eq!(e.cleaned, "Siti Aminah");
        assert_eq!(e.person.family_name, "Aminah");
        assert_eq!(e.person.given_name, "Siti");

        let f = clean_author_name("Apt. Ns. Dewi Lestari, S.Kep., S.Farm., M.Kes.");
        assert_eq!(f.cleaned, "Dewi Lestari");

        // Inisial nama depan Indonesia M. Tidak boleh dihapus sebagai gelar!
        let m = clean_author_name("M. Rafiq Fauzi");
        assert_eq!(m.cleaned, "M. Rafiq Fauzi", "{:?}", m.removed_titles);
        assert_eq!(m.person.family_name, "Fauzi");

        // Contoh dari MASTER_PROMPT: Sp.PD
        let sp = clean_author_name("Dr. Andi Pratama, Sp.PD");
        assert_eq!(sp.cleaned, "Andi Pratama", "{:?}", sp.removed_titles);
    }

    #[test]
    fn javanese_and_western_names_and_swap() {
        let sukarno = clean_author_name("Sukarno");
        assert_eq!(sukarno.person.to_csl_json(), json!({"literal": "Sukarno"}));

        let s = clean_author_name("Sukarno Sastro");
        let swapped = swap_person_parts(&s.person);
        assert_eq!(swapped.family_name, "Sukarno");
        assert_eq!(swapped.given_name, "Sastro");

        let western = parse_person("Ludwig van Beethoven");
        assert_eq!(western.family_name, "van Beethoven");
        assert_eq!(western.given_name, "Ludwig");
    }

    #[test]
    fn bibtex_authors_with_braces_and_and_split() {
        let parts = split_bibtex_authors(
            "{Badan Riset dan Inovasi Nasional} and Sutanto, Bagus and Lie, Ming Tze",
        );
        assert_eq!(parts.len(), 3);
        let first = parse_bibtex_author(&parts[0]);
        assert_eq!(
            first.to_csl_json(),
            json!({"literal": "Badan Riset dan Inovasi Nasional"})
        );
        let second = parse_bibtex_author(&parts[1]);
        assert_eq!(second.family_name, "Sutanto");
        assert_eq!(second.given_name, "Bagus");
    }

    #[test]
    fn split_plain_authors_handles_and_dan_semicolon() {
        let v = split_plain_authors("Budi Santoso; Siti Aminah dan Rina Marlina");
        assert_eq!(v.len(), 3, "{v:?}");
    }
}
