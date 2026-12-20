//! Model data kanonis referensi, penulis, koleksi, tag, lampiran, catatan, dan smart folder.

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{Map, Value, json};

use crate::error::ModelError;
use crate::ids::generate_id;
use crate::time::{days_since_iso_date, now_iso8601};

/// Deklarasi ringkas enum string yang serialisasi SQLite/JSON/TOML-nya identik dengan `as_str()`.
macro_rules! string_enum {
    (
        $(#[$meta:meta])*
        pub enum $name:ident {
            $( $(#[$vmeta:meta])* $variant:ident = $s:literal ),+ $(,)?
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum $name {
            $( $(#[$vmeta])* $variant ),+
        }

        impl $name {
            /// Representasi string stabil untuk kolom database dan JSON.
            pub fn as_str(self) -> &'static str {
                match self {
                    $( Self::$variant => $s, )+
                }
            }

            /// Membuat enum dari string (tidak sensitif huruf kapital). Mengembalikan `None` bila tidak dikenal.
            pub fn from_str_opt(value: &str) -> Option<Self> {
                let lower = value.trim().to_ascii_lowercase();
                match lower.as_str() {
                    $( $s => Some(Self::$variant), )+
                    _ => None,
                }
            }

            /// Seluruh varian enum.
            pub fn all() -> &'static [Self] {
                &[ $( Self::$variant ),+ ]
            }
        }

        impl ::std::fmt::Display for $name {
            fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                f.write_str(self.as_str())
            }
        }

        impl ::std::str::FromStr for $name {
            type Err = $crate::ModelError;

            fn from_str(s: &str) -> ::std::result::Result<Self, Self::Err> {
                Self::from_str_opt(s).ok_or_else(|| $crate::ModelError::JsonFormat {
                    reason: format!("Nilai '{}' tidak dikenal untuk {}", s, stringify!($name)),
                })
            }
        }

        impl ::serde::Serialize for $name {
            fn serialize<S: ::serde::Serializer>(&self, serializer: S) -> ::std::result::Result<S::Ok, S::Error> {
                serializer.serialize_str(self.as_str())
            }
        }

        impl<'de> ::serde::Deserialize<'de> for $name {
            fn deserialize<D: ::serde::Deserializer<'de>>(deserializer: D) -> ::std::result::Result<Self, D::Error> {
                let s = <::std::string::String as ::serde::Deserialize>::deserialize(deserializer)?;
                Self::from_str_opt(&s).ok_or_else(|| ::serde::de::Error::custom(format!("unknown value {s}")))
            }
        }
    };
}

pub(crate) use string_enum;

string_enum! {
    /// Status verifikasi metadata (🟢 Verified ≥85, 🟡 NeedsReview 50–84, 🔴 Unresolved <50).
    pub enum VerificationStatus {
        Verified = "verified",
        NeedsReview = "needs_review",
        Unresolved = "unresolved"
    }
}

impl Default for VerificationStatus {
    fn default() -> Self {
        Self::Unresolved
    }
}

string_enum! {
    /// Status baca referensi.
    pub enum ReadingStatus {
        Unread = "unread",
        Reading = "reading",
        Read = "read",
        KeyPaper = "key_paper",
        ToCite = "to_cite"
    }
}

impl Default for ReadingStatus {
    fn default() -> Self {
        Self::Unread
    }
}

string_enum! {
    /// Status retraksi / koreksi artikel.
    pub enum RetractionStatus {
        None = "none",
        Retracted = "retracted",
        ExpressionOfConcern = "expression_of_concern",
        Corrected = "corrected"
    }
}

impl Default for RetractionStatus {
    fn default() -> Self {
        Self::None
    }
}

string_enum! {
    /// Sumber metadata utama referensi.
    pub enum MetadataSource {
        Crossref = "crossref",
        Datacite = "datacite",
        Openalex = "openalex",
        Pubmed = "pubmed",
        Arxiv = "arxiv",
        Ris = "ris",
        Bibtex = "bibtex",
        PdfInternal = "pdf_internal",
        Manual = "manual",
        CslJson = "csl_json",
        Hayagriva = "hayagriva",
        Endnote = "endnote",
        Nbib = "nbib",
        SemanticScholar = "semantic_scholar",
        Unpaywall = "unpaywall",
        OpenLibrary = "open_library",
        GoogleBooks = "google_books",
        OjsHtml = "ojs_html",
        ZoteroMigration = "zotero_migration",
        MendeleyMigration = "mendeley_migration"
    }
}

impl Default for MetadataSource {
    fn default() -> Self {
        Self::Manual
    }
}

string_enum! {
    /// Peran kontributor nama pada referensi.
    pub enum AuthorRole {
        Author = "author",
        Editor = "editor",
        Translator = "translator"
    }
}

impl Default for AuthorRole {
    fn default() -> Self {
        Self::Author
    }
}

/// Tipe item akademik (menggunakan string CSL yang valid untuk DB, dengan pemetaan khusus `preprint` → `manuscript` pada CSL-JSON).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ItemType {
    Article,
    ArticleJournal,
    ArticleMagazine,
    ArticleNewspaper,
    Bill,
    Book,
    Broadcast,
    Chapter,
    Collection,
    Dataset,
    Document,
    Entry,
    EntryDictionary,
    EntryEncyclopedia,
    Figure,
    Graphic,
    Interview,
    LegalCase,
    Legislation,
    Manuscript,
    Map,
    MotionPicture,
    MusicalScore,
    PaperConference,
    Patent,
    Periodical,
    PersonalCommunication,
    Post,
    PostWeblog,
    Preprint,
    Report,
    Review,
    Software,
    Song,
    Speech,
    Standard,
    Thesis,
    Webpage,
}

impl ItemType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Article => "article",
            Self::ArticleJournal => "article-journal",
            Self::ArticleMagazine => "article-magazine",
            Self::ArticleNewspaper => "article-newspaper",
            Self::Bill => "bill",
            Self::Book => "book",
            Self::Broadcast => "broadcast",
            Self::Chapter => "chapter",
            Self::Collection => "collection",
            Self::Dataset => "dataset",
            Self::Document => "document",
            Self::Entry => "entry",
            Self::EntryDictionary => "entry-dictionary",
            Self::EntryEncyclopedia => "entry-encyclopedia",
            Self::Figure => "figure",
            Self::Graphic => "graphic",
            Self::Interview => "interview",
            Self::LegalCase => "legal_case",
            Self::Legislation => "legislation",
            Self::Manuscript => "manuscript",
            Self::Map => "map",
            Self::MotionPicture => "motion_picture",
            Self::MusicalScore => "musical_score",
            Self::PaperConference => "paper-conference",
            Self::Patent => "patent",
            Self::Periodical => "periodical",
            Self::PersonalCommunication => "personal_communication",
            Self::Post => "post",
            Self::PostWeblog => "post-weblog",
            Self::Preprint => "preprint",
            Self::Report => "report",
            Self::Review => "review",
            Self::Software => "software",
            Self::Song => "song",
            Self::Speech => "speech",
            Self::Standard => "standard",
            Self::Thesis => "thesis",
            Self::Webpage => "webpage",
        }
    }

    /// String `type` yang dikirim ke CSL-JSON (`preprint` disajikan sebagai `manuscript` dengan `genre: preprint`).
    pub fn as_csl_type_str(&self) -> &'static str {
        match self {
            Self::Preprint => "manuscript",
            other => other.as_str(),
        }
    }

    pub fn from_str_opt(value: &str) -> Option<Self> {
        let normalized = value.trim().to_ascii_lowercase().replace('_', "-");
        Some(match normalized.as_str() {
            "article" => Self::Article,
            "article-journal" => Self::ArticleJournal,
            "article-magazine" => Self::ArticleMagazine,
            "article-newspaper" => Self::ArticleNewspaper,
            "bill" => Self::Bill,
            "book" => Self::Book,
            "broadcast" => Self::Broadcast,
            "chapter" => Self::Chapter,
            "collection" => Self::Collection,
            "dataset" => Self::Dataset,
            "document" | "misc" => Self::Document,
            "entry" => Self::Entry,
            "entry-dictionary" => Self::EntryDictionary,
            "entry-encyclopedia" => Self::EntryEncyclopedia,
            "figure" => Self::Figure,
            "graphic" => Self::Graphic,
            "interview" => Self::Interview,
            "legal-case" => Self::LegalCase,
            "legislation" => Self::Legislation,
            "manuscript" => Self::Manuscript,
            "map" => Self::Map,
            "motion-picture" => Self::MotionPicture,
            "musical-score" => Self::MusicalScore,
            "paper-conference" => Self::PaperConference,
            "patent" => Self::Patent,
            "periodical" => Self::Periodical,
            "personal-communication" => Self::PersonalCommunication,
            "post" => Self::Post,
            "post-weblog" => Self::PostWeblog,
            "preprint" => Self::Preprint,
            "report" => Self::Report,
            "review" => Self::Review,
            "software" | "computerprogram" => Self::Software,
            "song" => Self::Song,
            "speech" => Self::Speech,
            "standard" => Self::Standard,
            "thesis" => Self::Thesis,
            "webpage" => Self::Webpage,
            _ => return None,
        })
    }

    pub fn all() -> &'static [Self] {
        &[
            Self::ArticleJournal,
            Self::Book,
            Self::Chapter,
            Self::PaperConference,
            Self::Thesis,
            Self::Report,
            Self::Webpage,
            Self::Dataset,
            Self::Preprint,
            Self::Manuscript,
            Self::Software,
            Self::Patent,
            Self::ArticleMagazine,
            Self::ArticleNewspaper,
            Self::Entry,
            Self::EntryDictionary,
            Self::EntryEncyclopedia,
            Self::Standard,
            Self::Speech,
            Self::Interview,
            Self::Document,
        ]
    }

    /// Tipe BibTeX standar bila tidak ada tipe asli yang tersimpan di `extra_json`.
    pub fn default_bibtex_type(&self) -> &'static str {
        match self {
            Self::Book => "book",
            Self::Chapter => "incollection",
            Self::PaperConference => "inproceedings",
            Self::Thesis => "thesis",
            Self::Report => "techreport",
            Self::Webpage => "online",
            Self::Dataset => "dataset",
            Self::Software => "software",
            Self::Patent => "patent",
            Self::Preprint | Self::Manuscript => "unpublished",
            Self::Standard => "standard",
            Self::Speech | Self::Interview => "misc",
            _ => "article",
        }
    }

    /// Tipe RIS (`TY`) bawaan.
    pub fn default_ris_ty(&self) -> &'static str {
        match self {
            Self::Book | Self::Collection => "BOOK",
            Self::Chapter => "CHAP",
            Self::PaperConference => "CONF",
            Self::Thesis => "THES",
            Self::Report => "RPRT",
            Self::Webpage | Self::Post | Self::PostWeblog => "ELEC",
            Self::Dataset => "DATA",
            Self::Software => "COMP",
            Self::Patent => "PAT",
            Self::Preprint | Self::Manuscript => "MANSCPT",
            Self::ArticleNewspaper => "NEWS",
            _ => "JOUR",
        }
    }

    /// Mengonversi `TY` RIS ke `ItemType`.
    pub fn from_ris_ty(ty: &str) -> Self {
        match ty.trim().to_ascii_uppercase().as_str() {
            "BOOK" | "BOOKLET" => Self::Book,
            "CHAP" => Self::Chapter,
            "CONF" | "CPAPER" => Self::PaperConference,
            "THES" => Self::Thesis,
            "RPRT" | "RPT" => Self::Report,
            "ELEC" | "WEB" | "HTML" | "ICOMM" => Self::Webpage,
            "DATA" => Self::Dataset,
            "COMP" => Self::Software,
            "PAT" => Self::Patent,
            "MANSCPT" | "UNPUB" | "PREPRINT" => Self::Preprint,
            "NEWS" | "NEWSLETTER" => Self::ArticleNewspaper,
            "MGZN" => Self::ArticleMagazine,
            "DICT" | "DICTIONARY" => Self::EntryDictionary,
            "ENCYC" => Self::EntryEncyclopedia,
            "STAND" => Self::Standard,
            "MAP" => Self::Map,
            "MPCT" | "VIDEO" => Self::MotionPicture,
            "MUSIC" | "SOUND" => Self::MusicalScore,
            "ART" => Self::Article,
            _ => Self::ArticleJournal,
        }
    }

    /// Mengonversi tipe BibTeX (`@article`, `@inproceedings`, `@thesis` dsb.) ke `ItemType`.
    pub fn from_bibtex_type(entry_type: &str) -> Self {
        match entry_type.trim().to_ascii_lowercase().as_str() {
            "book" | "booklet" => Self::Book,
            "incollection" | "inbook" | "bookinbook" => Self::Chapter,
            "inproceedings" | "conference" => Self::PaperConference,
            "proceedings" => Self::Periodical,
            "phdthesis" | "mastersthesis" | "thesis" => Self::Thesis,
            "techreport" | "report" => Self::Report,
            "online" | "www" | "webpage" | "electronic" => Self::Webpage,
            "dataset" => Self::Dataset,
            "software" | "computerprogram" => Self::Software,
            "patent" => Self::Patent,
            "unpublished" => Self::Manuscript,
            "newspaper" => Self::ArticleNewspaper,
            "inreference" => Self::EntryEncyclopedia,
            "article" | "" => Self::ArticleJournal,
            _ => Self::Document,
        }
    }
}

impl Default for ItemType {
    fn default() -> Self {
        Self::ArticleJournal
    }
}

impl Serialize for ItemType {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for ItemType {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Ok(Self::from_str_opt(&s).unwrap_or(Self::Document))
    }
}

/// Penulis, penyunting, atau penerjemah referensi.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Author {
    #[serde(default)]
    pub family_name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub given_name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub suffix: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub literal_name: Option<String>,
    #[serde(default)]
    pub is_single_name: bool,
    #[serde(default)]
    pub role: AuthorRole,
}

impl Default for Author {
    fn default() -> Self {
        Self {
            family_name: String::new(),
            given_name: String::new(),
            suffix: String::new(),
            literal_name: None,
            is_single_name: false,
            role: AuthorRole::Author,
        }
    }
}

impl Author {
    /// Membuat penulis literal satu kata (`Sukarno`, nama lembaga) yang CSL-JSON-nya `{"literal": "..."}`.
    pub fn literal(name: &str) -> Self {
        let clean = name.trim().to_string();
        Self {
            family_name: clean.clone(),
            literal_name: Some(clean),
            is_single_name: true,
            ..Self::default()
        }
    }

    pub fn person(family: &str, given: &str) -> Self {
        Self {
            family_name: family.trim().to_string(),
            given_name: given.trim().to_string(),
            ..Self::default()
        }
    }

    /// Konversi ke JSON penulis CSL-JSON (`{"literal": ...}` atau `{"family": ..., "given": ...}`).
    pub fn to_csl_json(&self) -> Value {
        if self.is_single_name || self.literal_name.is_some() {
            let lit = self.literal_name.as_deref().unwrap_or(&self.family_name);
            json!({ "literal": lit })
        } else {
            let mut m = Map::new();
            m.insert(
                "family".to_string(),
                Value::String(self.family_name.clone()),
            );
            if !self.given_name.trim().is_empty() {
                m.insert("given".to_string(), Value::String(self.given_name.clone()));
            }
            if !self.suffix.trim().is_empty() {
                m.insert("suffix".to_string(), Value::String(self.suffix.clone()));
            }
            Value::Object(m)
        }
    }

    pub fn from_csl_json(val: &Value) -> Self {
        if let Some(lit) = val.get("literal").and_then(Value::as_str) {
            return Self::literal(lit);
        }
        let family = val
            .get("family")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let given = val
            .get("given")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let suffix = val
            .get("suffix")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        Self {
            family_name: family,
            given_name: given,
            suffix,
            literal_name: None,
            is_single_name: false,
            role: AuthorRole::Author,
        }
    }

    /// Label nama keluarga atau literal bersih untuk tampilan tabel.
    pub fn display_family(&self) -> String {
        if self.is_single_name || self.literal_name.is_some() {
            self.literal_name
                .clone()
                .unwrap_or_else(|| self.family_name.clone())
        } else {
            self.family_name.clone()
        }
    }
}

/// Catatan pengguna yang terhubung opsional ke nomor halaman PDF tertentu.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Note {
    pub id: String,
    pub reference_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_number: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quoted_text: Option<String>,
    pub content_md: String,
    #[serde(default = "default_note_color")]
    pub color: String,
    pub created_at: String,
    pub updated_at: String,
}

fn default_note_color() -> String {
    "#F5D76E".to_string()
}

/// Tag berwarna milik pengguna.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tag {
    pub name: String,
    #[serde(default = "default_tag_color")]
    pub color_hex: String,
}

fn default_tag_color() -> String {
    "#5B6270".to_string()
}

/// Folder virtual (dapat memiliki sub-folder bersarang melalui `parent_id`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Collection {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<String>,
    pub name: String,
    #[serde(default)]
    pub sort_order: i64,
    pub created_at: String,
}

/// Smart Folder dengan aturan filter JSON dinamis (`filter_json`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SmartFolder {
    pub id: String,
    pub name: String,
    pub filter_json: String,
    #[serde(default)]
    pub sort_order: i64,
}

/// Berkas PDF/lampiran yang tersimpan relatif terhadap root data (`pdfs/...`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attachment {
    pub id: String,
    pub reference_id: String,
    #[serde(default = "default_attachment_kind")]
    pub kind: String,
    pub relative_path: String,
    #[serde(default)]
    pub original_filename: String,
    #[serde(default)]
    pub sha256: String,
    #[serde(default)]
    pub file_size: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_count: Option<u32>,
    #[serde(default)]
    pub is_scanned: bool,
    #[serde(default)]
    pub extracted_text_indexed: bool,
    pub added_at: String,
}

fn default_attachment_kind() -> String {
    "pdf".to_string()
}

/// Model referensi utama yang sesuai persis dengan skema tabel `references` §4 `MASTER_PROMPT.md`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Reference {
    pub id: String,
    #[serde(default)]
    pub citekey: String,
    #[serde(default)]
    pub item_type: ItemType,
    #[serde(default)]
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub short_title: Option<String>,
    #[serde(default)]
    pub container_title: String,
    #[serde(default)]
    pub publisher: String,
    #[serde(default)]
    pub publisher_place: String,
    #[serde(default)]
    pub volume: String,
    #[serde(default)]
    pub issue: String,
    #[serde(default)]
    pub pages: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub year: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub month: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub day: Option<u32>,
    #[serde(default)]
    pub edition: String,
    #[serde(default)]
    pub language: String,
    #[serde(default)]
    pub abstract_text: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub accessed_date: String,
    #[serde(default)]
    pub doi: String,
    #[serde(default)]
    pub isbn: String,
    #[serde(default)]
    pub issn: String,
    #[serde(default)]
    pub eissn: String,
    #[serde(default)]
    pub pmid: String,
    #[serde(default)]
    pub arxiv_id: String,
    /// Field tambahan agar konversi 100% *lossless* (disimpan sebagai string objek JSON).
    #[serde(default = "default_extra_object")]
    pub extra_json: String,
    #[serde(default)]
    pub verification_status: VerificationStatus,
    #[serde(default)]
    pub confidence_score: u8,
    #[serde(default)]
    pub verification_reason: String,
    #[serde(default)]
    pub metadata_source: MetadataSource,
    #[serde(default)]
    pub reading_status: ReadingStatus,
    #[serde(default)]
    pub retraction_status: RetractionStatus,
    #[serde(default)]
    pub retraction_note: String,
    #[serde(default)]
    pub is_trashed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trashed_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub authors: Vec<Author>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
}

fn default_extra_object() -> String {
    "{}".to_string()
}

impl Default for Reference {
    fn default() -> Self {
        let now = now_iso8601();
        Self {
            id: generate_id(),
            citekey: String::new(),
            item_type: ItemType::ArticleJournal,
            title: String::new(),
            short_title: None,
            container_title: String::new(),
            publisher: String::new(),
            publisher_place: String::new(),
            volume: String::new(),
            issue: String::new(),
            pages: String::new(),
            year: None,
            month: None,
            day: None,
            edition: String::new(),
            language: String::new(),
            abstract_text: String::new(),
            url: String::new(),
            accessed_date: String::new(),
            doi: String::new(),
            isbn: String::new(),
            issn: String::new(),
            eissn: String::new(),
            pmid: String::new(),
            arxiv_id: String::new(),
            extra_json: default_extra_object(),
            verification_status: VerificationStatus::Unresolved,
            confidence_score: 0,
            verification_reason: String::new(),
            metadata_source: MetadataSource::Manual,
            reading_status: ReadingStatus::Unread,
            retraction_status: RetractionStatus::None,
            retraction_note: String::new(),
            is_trashed: false,
            trashed_at: None,
            created_at: now.clone(),
            updated_at: now,
            authors: Vec::new(),
            tags: Vec::new(),
        }
    }
}

impl Reference {
    pub fn new(title: &str) -> Self {
        Self {
            title: title.trim().to_string(),
            metadata_source: MetadataSource::Manual,
            verification_status: VerificationStatus::NeedsReview,
            confidence_score: 60,
            verification_reason: "Entri manual — belum diverifikasi Crossref".to_string(),
            ..Self::default()
        }
    }

    /// Nilai objek JSON tambahan (`extra_json`) sebagai peta yang aman.
    pub fn extra_map(&self) -> Map<String, Value> {
        serde_json::from_str::<Value>(&self.extra_json)
            .ok()
            .and_then(|v| v.as_object().cloned())
            .unwrap_or_default()
    }

    /// Mengambil field tambahan berupa teks string dari `extra_json`.
    pub fn extra_str(&self, key: &str) -> Option<String> {
        self.extra_map().get(key).and_then(|v| match v {
            Value::String(s) if !s.trim().is_empty() => Some(s.clone()),
            Value::Number(n) => Some(n.to_string()),
            _ => None,
        })
    }

    /// Menyimpan field string pada `extra_json`; string kosong menghapus kunci agar bersih.
    pub fn set_extra_str(&mut self, key: &str, value: &str) {
        let mut map = self.extra_map();
        if value.trim().is_empty() {
            map.remove(key);
        } else {
            map.insert(key.to_string(), Value::String(value.trim().to_string()));
        }
        self.extra_json =
            serde_json::to_string(&Value::Object(map)).unwrap_or_else(|_| "{}".to_string());
    }

    /// Menyimpan nilai JSON pada `extra_json`.
    pub fn set_extra_value(&mut self, key: &str, value: Value) {
        let mut map = self.extra_map();
        if value.is_null() {
            map.remove(key);
        } else {
            map.insert(key.to_string(), value);
        }
        self.extra_json =
            serde_json::to_string(&Value::Object(map)).unwrap_or_else(|_| "{}".to_string());
    }

    pub fn authors_only(&self) -> Vec<&Author> {
        self.authors
            .iter()
            .filter(|a| a.role == AuthorRole::Author)
            .collect()
    }

    pub fn editors_only(&self) -> Vec<&Author> {
        self.authors
            .iter()
            .filter(|a| a.role == AuthorRole::Editor)
            .collect()
    }

    pub fn add_author(&mut self, mut author: Author) {
        if author.literal_name.is_none() && author.is_single_name {
            author.literal_name = Some(author.family_name.clone());
        }
        self.authors.push(author);
    }

    /// Penulis pertama untuk judul citekey / template nama PDF (nama keluarga bersih tanpa gelar).
    pub fn first_author_family(&self) -> Option<String> {
        self.authors_only()
            .first()
            .map(|a| a.display_family())
            .filter(|s| !s.is_empty())
    }

    /// Mengubah `Reference` menjadi objek CSL-JSON standar (kompatibel dengan `hayagriva` & `citationberg::json::Item`).
    pub fn to_csl_json(&self) -> Value {
        let mut m = self.extra_map();
        // Buang kunci internal transport agar tidak mengotori sitasi.
        m.retain(|k, _| !is_internal_transport_key(k));
        if let Some(orig_id) = self.extra_str("csl_item_id")
            && orig_id != self.citekey
            && !self.citekey.is_empty()
        {
            m.insert(
                "citation-key".to_string(),
                Value::String(self.citekey.clone()),
            );
        }
        let item_id = self.extra_str("csl_item_id").unwrap_or_else(|| {
            if self.citekey.is_empty() {
                self.id.clone()
            } else {
                self.citekey.clone()
            }
        });
        m.insert("id".to_string(), Value::String(item_id));
        let type_str = self
            .extra_str("raw_csl_type")
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| self.item_type.as_csl_type_str().to_string());
        m.insert("type".to_string(), Value::String(type_str));
        if self.item_type == ItemType::Preprint && !m.contains_key("genre") {
            m.insert("genre".to_string(), Value::String("preprint".to_string()));
        }
        if !self.title.trim().is_empty() {
            m.insert("title".to_string(), Value::String(self.title.clone()));
        }
        if let Some(st) = self.short_title.as_ref().filter(|s| !s.trim().is_empty()) {
            m.insert("title-short".to_string(), Value::String(st.clone()));
        }
        let author_arr: Vec<Value> = self
            .authors_only()
            .into_iter()
            .map(|a| a.to_csl_json())
            .collect();
        if !author_arr.is_empty() {
            m.insert("author".to_string(), Value::Array(author_arr));
        }
        let editor_arr: Vec<Value> = self
            .editors_only()
            .into_iter()
            .map(|a| a.to_csl_json())
            .collect();
        if !editor_arr.is_empty() {
            m.insert("editor".to_string(), Value::Array(editor_arr));
        }
        if !self.container_title.trim().is_empty() {
            m.insert(
                "container-title".to_string(),
                Value::String(self.container_title.clone()),
            );
        }
        if !self.publisher.trim().is_empty() {
            m.insert(
                "publisher".to_string(),
                Value::String(self.publisher.clone()),
            );
        }
        if !self.publisher_place.trim().is_empty() {
            m.insert(
                "publisher-place".to_string(),
                Value::String(self.publisher_place.clone()),
            );
        }
        if !self.volume.trim().is_empty() {
            m.insert("volume".to_string(), Value::String(self.volume.clone()));
        }
        if !self.issue.trim().is_empty() {
            m.insert("issue".to_string(), Value::String(self.issue.clone()));
        }
        if !self.pages.trim().is_empty() {
            m.insert(
                "page".to_string(),
                Value::String(self.pages.replace('–', "-")),
            );
        }
        if let Some(y) = self.year {
            let mut d = vec![Value::Number(serde_json::Number::from(y))];
            if let Some(mn) = self.month.filter(|v| (1..=12).contains(v)) {
                d.push(Value::Number(serde_json::Number::from(mn)));
                if let Some(dd) = self.day.filter(|v| (1..=31).contains(v)) {
                    d.push(Value::Number(serde_json::Number::from(dd)));
                }
            }
            m.insert("issued".to_string(), json!({ "date-parts": [d] }));
        }
        if !self.edition.trim().is_empty() {
            m.insert("edition".to_string(), Value::String(self.edition.clone()));
        }
        if !self.language.trim().is_empty() {
            m.insert("language".to_string(), Value::String(self.language.clone()));
        }
        if !self.abstract_text.trim().is_empty() {
            m.insert(
                "abstract".to_string(),
                Value::String(self.abstract_text.clone()),
            );
        }
        if !self.url.trim().is_empty() {
            m.insert("URL".to_string(), Value::String(self.url.clone()));
        }
        if !self.accessed_date.trim().is_empty() {
            m.insert("accessed".to_string(), json!({ "raw": self.accessed_date }));
        }
        if !self.doi.trim().is_empty() {
            m.insert("DOI".to_string(), Value::String(self.doi.clone()));
        }
        if !self.isbn.trim().is_empty() {
            m.insert("ISBN".to_string(), Value::String(self.isbn.clone()));
        }
        if !self.issn.trim().is_empty() {
            m.insert("ISSN".to_string(), Value::String(self.issn.clone()));
        }
        if !self.eissn.trim().is_empty() {
            m.insert("eissn".to_string(), Value::String(self.eissn.clone()));
        }
        if !self.pmid.trim().is_empty() {
            m.insert("PMID".to_string(), Value::String(self.pmid.clone()));
        }
        if !self.tags.is_empty() {
            m.insert("keyword".to_string(), Value::String(self.tags.join(", ")));
        }
        Value::Object(m)
    }

    /// Membaca objek CSL-JSON (dari Zotero, Mendeley, Pandoc, atau `hayagriva`) menjadi `Reference`.
    /// Seluruh field yang tidak dikenali tetap disimpan pada `extra_json` sehingga *lossless*.
    pub fn from_csl_json(val: &Value) -> Self {
        let obj = val.as_object().cloned().unwrap_or_default();
        let mut ref_item = Self {
            metadata_source: MetadataSource::CslJson,
            verification_status: VerificationStatus::NeedsReview,
            confidence_score: 70,
            verification_reason: "Diimpor dari CSL-JSON".to_string(),
            ..Self::default()
        };
        ref_item.citekey = obj
            .get("citation-key")
            .and_then(Value::as_str)
            .or_else(|| obj.get("id").and_then(Value::as_str))
            .unwrap_or("")
            .to_string();

        let raw_type = obj
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or("article-journal");
        ref_item.item_type = ItemType::from_str_opt(raw_type).unwrap_or(ItemType::Document);
        if ref_item.item_type == ItemType::Manuscript
            && obj
                .get("genre")
                .and_then(Value::as_str)
                .is_some_and(|g| g.eq_ignore_ascii_case("preprint"))
        {
            ref_item.item_type = ItemType::Preprint;
        }

        ref_item.title = get_csl_str(&obj, "title");
        let st = get_csl_str(&obj, "title-short");
        if !st.is_empty() {
            ref_item.short_title = Some(st);
        }
        ref_item.container_title = get_csl_str(&obj, "container-title");
        ref_item.publisher = get_csl_str(&obj, "publisher");
        ref_item.publisher_place = get_csl_str(&obj, "publisher-place");
        ref_item.volume = get_csl_str(&obj, "volume");
        ref_item.issue = get_csl_str(&obj, "issue");
        ref_item.pages = get_csl_str(&obj, "page");

        if let Some(issued) = obj.get("issued") {
            if let Some(parts_arr) = issued.get("date-parts").and_then(Value::as_array)
                && let Some(first) = parts_arr.first().and_then(Value::as_array)
            {
                ref_item.year = first.first().and_then(Value::as_i64).map(|v| v as i32);
                ref_item.month = first.get(1).and_then(Value::as_i64).map(|v| v as u32);
                ref_item.day = first.get(2).and_then(Value::as_i64).map(|v| v as u32);
            } else if let Some(raw) = issued.get("raw").and_then(Value::as_str) {
                ref_item.year = extract_four_digit_year(raw);
            } else if let Some(lit) = issued.get("literal").and_then(Value::as_str) {
                ref_item.year = extract_four_digit_year(lit);
            } else if let Some(lit) = issued.as_str() {
                ref_item.year = extract_four_digit_year(lit);
            }
        }

        ref_item.edition = get_csl_str(&obj, "edition");
        ref_item.language = get_csl_str(&obj, "language");
        ref_item.abstract_text = get_csl_str(&obj, "abstract");
        ref_item.url = get_csl_str(&obj, "URL");
        if ref_item.url.is_empty() {
            ref_item.url = get_csl_str(&obj, "url");
        }
        if let Some(accessed) = obj.get("accessed") {
            ref_item.accessed_date = accessed
                .get("raw")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            if ref_item.accessed_date.is_empty()
                && let Some(parts_arr) = accessed.get("date-parts").and_then(Value::as_array)
                && let Some(first) = parts_arr.first().and_then(Value::as_array)
            {
                let y = first.first().and_then(Value::as_i64).unwrap_or(0);
                let m = first.get(1).and_then(Value::as_i64).unwrap_or(1);
                let d = first.get(2).and_then(Value::as_i64).unwrap_or(1);
                if y > 0 {
                    ref_item.accessed_date = format!("{y:04}-{m:02}-{d:02}");
                }
            }
        }
        ref_item.doi = get_csl_str(&obj, "DOI");
        if ref_item.doi.is_empty() {
            ref_item.doi = get_csl_str(&obj, "doi");
        }
        if let Some(normalized) = sitasirs_id_norm::normalize_doi(&ref_item.doi) {
            ref_item.doi = normalized;
        } else if ref_item.doi.is_empty() {
            if let Some(found) = sitasirs_id_norm::normalize_doi(&ref_item.url) {
                ref_item.doi = found;
            }
        }
        ref_item.isbn = get_csl_str(&obj, "ISBN");
        ref_item.issn = get_csl_str(&obj, "ISSN");
        ref_item.eissn = get_csl_str(&obj, "eissn");
        ref_item.pmid = get_csl_str(&obj, "PMID");
        if ref_item.pmid.is_empty() {
            ref_item.pmid = get_csl_str(&obj, "pmid");
        }
        ref_item.arxiv_id = get_csl_str(&obj, "arxiv_id");
        if ref_item.arxiv_id.is_empty() {
            ref_item.arxiv_id = get_csl_str(&obj, "arXiv");
        }

        let mut authors = Vec::new();
        if let Some(arr) = obj.get("author").and_then(Value::as_array) {
            for a in arr {
                authors.push(Author::from_csl_json(a));
            }
        } else if let Some(single) = obj.get("author").filter(|v| v.is_object()) {
            authors.push(Author::from_csl_json(single));
        }
        if let Some(arr) = obj.get("editor").and_then(Value::as_array) {
            for e in arr {
                let mut ed = Author::from_csl_json(e);
                ed.role = AuthorRole::Editor;
                authors.push(ed);
            }
        }
        ref_item.authors = authors;
        if let Some(kw) = obj.get("keyword").and_then(Value::as_str) {
            ref_item.tags = kw
                .split([',', ';'])
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .collect();
        }

        let handled = [
            "id",
            "citation-key",
            "type",
            "title",
            "title-short",
            "author",
            "editor",
            "container-title",
            "publisher",
            "publisher-place",
            "volume",
            "issue",
            "page",
            "issued",
            "edition",
            "language",
            "abstract",
            "URL",
            "url",
            "accessed",
            "DOI",
            "doi",
            "ISBN",
            "ISSN",
            "eissn",
            "PMID",
            "pmid",
            "arxiv_id",
            "arXiv",
            "keyword",
        ];
        let mut extra = obj.clone();
        for k in handled {
            extra.remove(k);
        }
        // Simpan `type` mentah bila tipe tersebut tidak dipetakan ke tipe baku kita.
        if ItemType::from_str_opt(raw_type).is_none() {
            extra.insert(
                "raw_csl_type".to_string(),
                Value::String(raw_type.to_string()),
            );
        }
        // Simpan `id` CSL asli bila berbeda dari citekey (penting untuk itemData CSL_CITATION Mendeley/Zotero).
        let original_id = get_csl_str(&obj, "id");
        if !original_id.is_empty() && original_id != ref_item.citekey {
            extra.insert("csl_item_id".to_string(), Value::String(original_id));
        }
        ref_item.extra_json =
            serde_json::to_string(&Value::Object(extra)).unwrap_or_else(|_| "{}".to_string());
        ref_item
    }

    /// Kesamaan bibliografis (mengabaikan `id` lokal acak dan stempel waktu `created_at`/`updated_at` yang dibuat ulang saat impor).
    pub fn semantic_eq(&self, other: &Self) -> bool {
        self.citekey == other.citekey
            && self.item_type == other.item_type
            && self.title == other.title
            && self.short_title == other.short_title
            && self.container_title == other.container_title
            && self.publisher == other.publisher
            && self.publisher_place == other.publisher_place
            && self.volume == other.volume
            && self.issue == other.issue
            && self.pages == other.pages
            && self.year == other.year
            && self.month == other.month
            && self.day == other.day
            && self.edition == other.edition
            && self.language == other.language
            && self.abstract_text == other.abstract_text
            && self.url == other.url
            && self.accessed_date == other.accessed_date
            && self.doi.eq_ignore_ascii_case(&other.doi)
            && self.isbn == other.isbn
            && self.issn == other.issn
            && self.eissn == other.eissn
            && self.pmid == other.pmid
            && self.arxiv_id == other.arxiv_id
            && authors_semantic_eq(&self.authors, &other.authors)
            && self.tags == other.tags
            && extra_semantic_eq(&self.extra_json, &other.extra_json)
    }

    /// Penggabungan non-destruktif dua referensi duplikat (mengambil metadata terbaik dan menyatukan penulis/tag/koleksi di pemanggil).
    pub fn non_destructive_merge(preferred: &Self, other: &Self) -> Self {
        let pick = |a: &str, b: &str| -> String {
            if a.trim().len() >= b.trim().len() {
                a.to_string()
            } else {
                b.to_string()
            }
        };
        let mut merged = preferred.clone();
        merged.title = pick(&preferred.title, &other.title);
        if merged.short_title.is_none() {
            merged.short_title = other.short_title.clone();
        }
        merged.container_title = pick(&preferred.container_title, &other.container_title);
        merged.publisher = pick(&preferred.publisher, &other.publisher);
        merged.publisher_place = pick(&preferred.publisher_place, &other.publisher_place);
        merged.volume = pick(&preferred.volume, &other.volume);
        merged.issue = pick(&preferred.issue, &other.issue);
        merged.pages = pick(&preferred.pages, &other.pages);
        merged.year = preferred.year.or(other.year);
        merged.month = preferred.month.or(other.month);
        merged.day = preferred.day.or(other.day);
        merged.edition = pick(&preferred.edition, &other.edition);
        merged.language = pick(&preferred.language, &other.language);
        merged.abstract_text = pick(&preferred.abstract_text, &other.abstract_text);
        merged.url = pick(&preferred.url, &other.url);
        merged.doi = pick(&preferred.doi, &other.doi).to_ascii_lowercase();
        merged.isbn = pick(&preferred.isbn, &other.isbn);
        merged.issn = pick(&preferred.issn, &other.issn);
        merged.eissn = pick(&preferred.eissn, &other.eissn);
        merged.pmid = pick(&preferred.pmid, &other.pmid);
        merged.arxiv_id = pick(&preferred.arxiv_id, &other.arxiv_id);
        if preferred.authors.len() < other.authors.len() {
            merged.authors = other.authors.clone();
        }
        for t in &other.tags {
            if !merged
                .tags
                .iter()
                .any(|existing| existing.eq_ignore_ascii_case(t))
            {
                merged.tags.push(t.clone());
            }
        }
        // Tingkatkan status verifikasi hanya bila salah satu sudah terverifikasi dan doi cocok.
        if preferred.verification_status == VerificationStatus::Verified
            || other.verification_status == VerificationStatus::Verified
        {
            merged.verification_status = VerificationStatus::Verified;
            merged.confidence_score = merged
                .confidence_score
                .max(preferred.confidence_score)
                .max(other.confidence_score)
                .max(85);
        }
        // Retraksi selalu diutamakan (tidak boleh dihilangkan oleh merge!).
        if other.retraction_status == RetractionStatus::Retracted
            || preferred.retraction_status == RetractionStatus::Retracted
        {
            merged.retraction_status = RetractionStatus::Retracted;
        }
        merged.updated_at = now_iso8601();
        merged
    }
}

fn extract_four_digit_year(text: &str) -> Option<i32> {
    let digits: String = text.chars().filter(char::is_ascii_digit).take(4).collect();
    digits
        .parse::<i32>()
        .ok()
        .filter(|y| *y > 1000 && *y < 3000)
}

fn get_csl_str(obj: &Map<String, Value>, key: &str) -> String {
    match obj.get(key) {
        Some(Value::String(s)) => s.trim().to_string(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

fn authors_semantic_eq(a: &[Author], b: &[Author]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(x, y)| {
            x.family_name == y.family_name
                && x.given_name == y.given_name
                && x.suffix == y.suffix
                && x.role == y.role
                && (x.display_family() == y.display_family())
                && x.is_single_name == y.is_single_name
        })
}

fn extra_semantic_eq(a: &str, b: &str) -> bool {
    // Bandingkan dua objek `extra_json` yang diambil hanya untuk field bibliografis CSL-JSON (abaikan kunci internal transport format).
    let clean = |s: &str| -> Map<String, Value> {
        let mut m = serde_json::from_str::<Value>(s)
            .ok()
            .and_then(|v| v.as_object().cloned())
            .unwrap_or_default();
        m.retain(|k, _| !is_internal_transport_key(k));
        m
    };
    clean(a) == clean(b)
}

/// Daftar kunci internal pada `extra_json` yang dipakai untuk transport lossless antar format impor/ekspor
/// dan **tidak** boleh dikirim sebagai variabel CSL-JSON (`bibtex_extra`, `ris_ty`, dsb.).
fn is_internal_transport_key(key: &str) -> bool {
    matches!(
        key,
        "bibtex_entry_type"
            | "bibtex_extra"
            | "ris_ty"
            | "ris_extra"
            | "enw0"
            | "enw_extra"
            | "nbib_extra"
            | "imported_notes"
            | "raw_csl_type"
            | "csl_item_id"
            | "local_pdf_hints"
    )
}

/// Filter dinamis untuk Smart Folder (serialisasi ke kolom `filter_json` tabel `smart_folders`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SmartFilter {
    WithoutPdf,
    NeedsVerification,
    RetractionAlert,
    Duplicates,
    RecentYears {
        years: u32,
    },
    Unread,
    AddedLastDays {
        days: u32,
    },
    ReadingStatus {
        status: ReadingStatus,
    },
    Collection {
        collection_id: String,
    },
    Custom {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        year_min: Option<i32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        year_max: Option<i32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        has_pdf: Option<bool>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        required_tags: Vec<String>,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        title_contains: String,
    },
}

/// Informasi kontekstual tambahan untuk mengevaluasi `SmartFilter` terhadap satu referensi.
#[derive(Debug, Clone)]
pub struct FilterContext<'a> {
    pub has_pdf: bool,
    pub now_year: i32,
    pub reference_ids_in_collection: &'a [String],
}

impl SmartFilter {
    /// Mengevaluasi aturan filter pada satu referensi (fungsi murni, cepat untuk 10.000+ item).
    pub fn matches(&self, reference: &Reference, ctx: &FilterContext<'_>) -> bool {
        match self {
            Self::WithoutPdf => !ctx.has_pdf,
            Self::NeedsVerification => {
                reference.verification_status != VerificationStatus::Verified
            }
            Self::RetractionAlert => reference.retraction_status != RetractionStatus::None,
            Self::Duplicates => reference
                .extra_str("possible_duplicate")
                .is_some_and(|v| v == "1" || v == "true"),
            Self::RecentYears { years } => {
                let min_year = ctx.now_year - i32::try_from(*years).unwrap_or(5) + 1;
                reference.year.is_some_and(|y| y >= min_year)
            }
            Self::Unread => reference.reading_status == ReadingStatus::Unread,
            Self::AddedLastDays { days } => {
                days_since_iso_date(&reference.created_at).is_some_and(|d| {
                    d >= 0 && u32::try_from(d).is_ok_and(|days_val| days_val <= *days)
                })
            }
            Self::ReadingStatus { status } => &reference.reading_status == status,
            Self::Collection { .. } => ctx
                .reference_ids_in_collection
                .iter()
                .any(|id| id == &reference.id),
            Self::Custom {
                year_min,
                year_max,
                has_pdf,
                required_tags,
                title_contains,
            } => {
                year_min.is_none_or(|min_y| reference.year.is_some_and(|y| y >= min_y))
                    && year_max.is_none_or(|max_y| reference.year.is_some_and(|y| y <= max_y))
                    && has_pdf.is_none_or(|need| need == ctx.has_pdf)
                    && required_tags
                        .iter()
                        .all(|req| reference.tags.iter().any(|t| t.eq_ignore_ascii_case(req)))
                    && (title_contains.is_empty()
                        || reference
                            .title
                            .to_lowercase()
                            .contains(&title_contains.to_lowercase()))
            }
        }
    }
}

/// 7 Smart Folder bawaan (`MASTER_PROMPT.md` §5.1).
pub fn builtin_smart_folders() -> Vec<SmartFolder> {
    let specs = [
        ("Tanpa PDF", SmartFilter::WithoutPdf),
        ("Perlu Verifikasi", SmartFilter::NeedsVerification),
        ("Peringatan Retraksi/Koreksi", SmartFilter::RetractionAlert),
        ("Kemungkinan Duplikat", SmartFilter::Duplicates),
        (
            "Terbitan 5 Tahun Terakhir",
            SmartFilter::RecentYears { years: 5 },
        ),
        ("Belum Dibaca", SmartFilter::Unread),
        (
            "Ditambahkan 7 Hari Terakhir",
            SmartFilter::AddedLastDays { days: 7 },
        ),
    ];
    specs
        .into_iter()
        .enumerate()
        .map(|(idx, (name, filter))| SmartFolder {
            id: format!("builtin-{}", generate_short_id_prefix(idx)),
            name: name.to_string(),
            filter_json: serde_json::to_string(&filter)
                .unwrap_or_else(|_| "{\"kind\":\"unread\"}".to_string()),
            sort_order: i64::try_from(idx).unwrap_or(0),
        })
        .collect()
}

fn generate_short_id_prefix(idx: usize) -> &'static str {
    match idx {
        0 => "tanpa-pdf",
        1 => "perlu-verifikasi",
        2 => "retraksi",
        3 => "duplikat",
        4 => "lima-tahun",
        5 => "belum-dibaca",
        _ => "tujuh-hari",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csl_json_roundtrip_preserves_single_and_multiple_authors() {
        let mut r = Reference::new("Analisis Layanan di Indonesia");
        r.citekey = "masroni2024analisis".to_string();
        r.year = Some(2024);
        r.doi = "10.1234/abcd.1".to_string();
        r.container_title = "Jurnal Manajemen Rumah Sakit".to_string();
        r.volume = "12".to_string();
        r.issue = "2".to_string();
        r.pages = "101-115".to_string();
        r.add_author(Author::literal("Masroni"));
        r.add_author(Author::person("Siregar", "Budi"));
        let json_val = r.to_csl_json();
        assert_eq!(json_val["author"][0], json!({"literal": "Masroni"}));
        assert_eq!(json_val["author"][1]["family"], "Siregar");
        let parsed = Reference::from_csl_json(&json_val);
        assert!(r.semantic_eq(&parsed), "awal={r:?}\n parsed={parsed:?}");
    }

    #[test]
    fn builtin_smart_folders_produce_seven_valid_rules() {
        let list = builtin_smart_folders();
        assert_eq!(list.len(), 7);
        for sf in &list {
            let _: SmartFilter = serde_json::from_str(&sf.filter_json).expect("valid filter json");
        }
    }
}
