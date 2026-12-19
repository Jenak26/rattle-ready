//! The browser reads projects from memory. Its reports must match the CLI's, byte for byte.

use cargo_rattle_ready::fs::Disk;
use cargo_rattle_ready::{check_files, report, Options};
use std::collections::BTreeMap;
use std::path::Path;

fn load_tree(root: &Path) -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    for e in walkdir::WalkDir::new(root).into_iter().flatten() {
        if e.file_type().is_file() {
            if let Ok(text) = std::fs::read_to_string(e.path()) {
                let rel = e.path().strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
                m.insert(rel, text);
            }
        }
    }
    m
}

fn same(dir: &str) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join(dir);
    let opts = Options { all_targets: false, all_locations: true, color: false };
    let disk = report::run(&Disk::new(&root), &opts).expect("disk run");
    let mem = check_files(load_tree(&root), false).expect("memory run");
    assert_eq!(
        serde_json::to_string_pretty(&disk).unwrap(),
        serde_json::to_string_pretty(&mem).unwrap(),
        "disk and memory reports differ for {dir}"
    );
}

#[test]
fn memory_matches_disk_for_a_crate_with_dependencies() {
    same("tests/fixtures/crate_with_deps");
}

#[test]
fn memory_matches_disk_for_this_repository() {
    same(".");
}

#[test]
fn memory_handles_a_workspace() {
    let mut files = BTreeMap::new();
    files.insert("Cargo.toml".to_string(), "[workspace]\nmembers = [\"crates/*\"]\n".to_string());
    files.insert("crates/a/Cargo.toml".to_string(), "[package]\nname = \"a\"\nedition = \"2024\"\n".to_string());
    files.insert("crates/a/src/lib.rs".to_string(), "union U { a: u8 }".to_string());
    files.insert("crates/b/Cargo.toml".to_string(), "[package]\nname = \"b\"\nedition = \"2024\"\n".to_string());
    files.insert("crates/b/src/lib.rs".to_string(), "pub fn f(x: u8) -> u8 { x + 1 }".to_string());
    files.insert("crates/b/target/debug/junk.rs".to_string(), "static mut X: u8 = 0;".to_string());
    let r = check_files(files, false).unwrap();
    assert_eq!(r.packages.len(), 2);
    assert_eq!(r.summary.blockers, 1, "only the union; target/ is skipped");
    assert_eq!(r.summary.proof_obligations, 1);
}
