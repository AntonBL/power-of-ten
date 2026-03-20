//! File discovery: walk directories, match extensions, skip ignored paths.

use std::path::{Path, PathBuf};

use pot_core::language::Language;
use walkdir::WalkDir;

/// Directories that are always skipped during file discovery.
const IGNORED_DIRS: &[&str] = &[
    ".git",
    "node_modules",
    "target",
    "__pycache__",
    "venv",
    ".venv",
    ".mypy_cache",
    ".ruff_cache",
    "dist",
    "build",
    ".tox",
    ".eggs",
];

/// Walk `root` and collect all source files whose language we recognise.
///
/// If `lang_filter` is provided, only files matching that language name are
/// returned (case-insensitive comparison against [`Language::name`]).
pub fn discover_files(root: &Path, lang_filter: Option<&str>) -> Vec<(PathBuf, Language)> {
    let mut files = Vec::new();

    for entry in WalkDir::new(root)
        .into_iter()
        .filter_entry(|e| !is_ignored_dir(e))
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file())
    {
        let path = entry.path();
        if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            if let Some(language) = Language::from_extension(ext) {
                // Apply language filter if specified.
                if let Some(filter) = lang_filter {
                    if !language.name().eq_ignore_ascii_case(filter) {
                        continue;
                    }
                }
                files.push((path.to_path_buf(), language));
            }
        }
    }

    files
}

/// Returns `true` for directory entries whose name is in [`IGNORED_DIRS`].
fn is_ignored_dir(entry: &walkdir::DirEntry) -> bool {
    entry.file_type().is_dir()
        && IGNORED_DIRS.contains(&entry.file_name().to_str().unwrap_or(""))
}
