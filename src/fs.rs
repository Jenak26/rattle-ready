//! Where the checker reads a project from: the disk (CLI) or memory (browser).
//!
//! Paths are `/`-separated and relative to the project root; `""` is the root.

use std::collections::BTreeMap;

pub trait Source {
    fn read(&self, path: &str) -> Option<String>;
    fn is_file(&self, path: &str) -> bool;
    /// Every `.rs` and `.rt` file under `dir`, skipping `target/` and hidden folders.
    fn rust_files(&self, dir: &str) -> Vec<String>;
    /// Folders matching a workspace `members` pattern that hold a `Cargo.toml`.
    fn member_dirs(&self, pattern: &str) -> Vec<String>;
}

pub fn join(a: &str, b: &str) -> String {
    let b = b.trim_start_matches("./");
    if a.is_empty() { b.to_string() } else { format!("{}/{}", a.trim_end_matches('/'), b) }
}

fn is_source_file(p: &str) -> bool {
    p.ends_with(".rs") || p.ends_with(".rt")
}

fn skipped_dir(segment: &str) -> bool {
    segment == "target" || segment.starts_with('.')
}

/// A project held in memory, e.g. files fetched from GitHub in the browser.
pub struct Memory {
    files: BTreeMap<String, String>,
}

impl Memory {
    pub fn new(files: BTreeMap<String, String>) -> Self {
        // Normalize: no leading "./" or "/".
        let files = files
            .into_iter()
            .map(|(k, v)| (k.trim_start_matches("./").trim_start_matches('/').to_string(), v))
            .collect();
        Memory { files }
    }
}

impl Source for Memory {
    fn read(&self, path: &str) -> Option<String> {
        self.files.get(path).cloned()
    }
    fn is_file(&self, path: &str) -> bool {
        self.files.contains_key(path)
    }
    fn rust_files(&self, dir: &str) -> Vec<String> {
        let prefix = if dir.is_empty() { String::new() } else { format!("{}/", dir.trim_end_matches('/')) };
        self.files
            .keys()
            .filter(|k| k.starts_with(&prefix) && is_source_file(k))
            .filter(|k| {
                let rest = &k[prefix.len()..];
                let mut segs: Vec<&str> = rest.split('/').collect();
                segs.pop();
                !segs.iter().any(|s| skipped_dir(s))
            })
            .cloned()
            .collect()
    }
    fn member_dirs(&self, pattern: &str) -> Vec<String> {
        let Ok(pat) = glob::Pattern::new(pattern.trim_start_matches("./").trim_end_matches('/')) else {
            return vec![];
        };
        self.files
            .keys()
            .filter_map(|k| k.strip_suffix("/Cargo.toml"))
            .filter(|d| pat.matches(d))
            .map(|d| d.to_string())
            .collect()
    }
}

/// A project on disk.
#[cfg(not(target_arch = "wasm32"))]
pub struct Disk {
    root: std::path::PathBuf,
}

#[cfg(not(target_arch = "wasm32"))]
impl Disk {
    pub fn new(root: impl Into<std::path::PathBuf>) -> Self {
        Disk { root: root.into() }
    }
    fn abs(&self, path: &str) -> std::path::PathBuf {
        if path.is_empty() { self.root.clone() } else { self.root.join(path) }
    }
    fn rel(&self, p: &std::path::Path) -> String {
        p.strip_prefix(&self.root).unwrap_or(p).to_string_lossy().replace('\\', "/")
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Source for Disk {
    fn read(&self, path: &str) -> Option<String> {
        std::fs::read_to_string(self.abs(path)).ok()
    }
    fn is_file(&self, path: &str) -> bool {
        self.abs(path).is_file()
    }
    fn rust_files(&self, dir: &str) -> Vec<String> {
        let d = self.abs(dir);
        if !d.is_dir() {
            return vec![];
        }
        walkdir::WalkDir::new(&d)
            .into_iter()
            .filter_entry(|e| !(e.file_type().is_dir() && e.depth() > 0 && skipped_dir(&e.file_name().to_string_lossy())))
            .filter_map(|e| e.ok())
            // `Path::is_file` follows symlinks, so a symlinked source file still counts.
            .filter(|e| !e.file_type().is_dir() && e.path().is_file())
            .map(|e| self.rel(e.path()))
            .filter(|p| is_source_file(p))
            .collect()
    }
    fn member_dirs(&self, pattern: &str) -> Vec<String> {
        let full = self.abs(pattern.trim_end_matches('/')).to_string_lossy().into_owned();
        let Ok(paths) = glob::glob(&full) else { return vec![] };
        paths
            .flatten()
            .filter(|p| p.join("Cargo.toml").is_file())
            .map(|p| self.rel(&p))
            .collect()
    }
}
