//! `sitasirs-core-model` — tipe kanonis, kontrak mode portabel, konfigurasi lokal, dan utilitas aman.

mod atomic;
mod config;
mod error;
mod ids;
mod item;
mod logger;
mod paths;
pub mod secret;
mod single_instance;
mod time;

pub use atomic::{atomic_write, atomic_write_text};
pub use config::{AppConfig, HotkeyPreset, Theme, UiLanguage, load_config, save_config};
pub use error::ModelError;
pub use ids::{generate_id, generate_short_id};
pub use item::{
    Attachment, Author, AuthorRole, Collection, FilterContext, ItemType, MetadataSource, Note,
    ReadingStatus, Reference, RetractionStatus, SmartFilter, SmartFolder, Tag, VerificationStatus,
    builtin_smart_folders,
};
pub use logger::{
    MAX_LOG_FILE_BYTES, append_log, append_log_with_limit, log_file_path, redact_secrets,
};
pub use paths::{
    DataDirSource, DataLayout, DataRootDecision, default_downloads_dir, find_latest_pdf_in_dir,
    normalize_relative_pdf_path, resolve_data_root,
};
pub use secret::{baca_secret, proteksi_tersedia, simpan_secret};
pub use single_instance::{InstanceDecision, SingleInstanceGuard};
pub use time::{
    civil_from_days, current_utc_year, days_from_civil, days_since_iso_date,
    iso8601_from_unix_seconds, now_iso8601, unix_seconds_now,
};
