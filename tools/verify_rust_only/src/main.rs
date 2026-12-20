//! Binary CLI `verify_rust_only` yang dipanggil oleh GitHub Actions (`cargo run --package verify_rust_only`).

#![deny(clippy::all)]

use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn resolve_repo_root() -> PathBuf {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if arg == "--repo-root"
            && let Some(value) = iter.next()
        {
            return PathBuf::from(value);
        }
    }
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    manifest_dir
        .ancestors()
        .nth(2)
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
}

fn main() -> ExitCode {
    let root = resolve_repo_root();
    let report = verify_rust_only::scan_repository(&root);
    let summary = verify_rust_only::format_report(&root, &report);
    if report.is_clean() {
        println!("{summary}");
        ExitCode::SUCCESS
    } else {
        eprintln!("{summary}");
        ExitCode::FAILURE
    }
}
