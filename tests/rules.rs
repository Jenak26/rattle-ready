//! Runs the built binary on fixtures and checks exactly which rules fire.

use std::collections::BTreeSet;
use std::process::Command;

fn run(path: &str) -> (i32, serde_json::Value) {
    let out = Command::new(env!("CARGO_BIN_EXE_cargo-rattle-ready"))
        .arg(format!("{}/tests/fixtures/{path}", env!("CARGO_MANIFEST_DIR")))
        .arg("--json")
        .output()
        .expect("binary runs");
    let json = serde_json::from_slice(&out.stdout).expect("valid JSON");
    (out.status.code().unwrap_or(-1), json)
}

fn codes(v: &serde_json::Value) -> BTreeSet<String> {
    v["packages"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|p| p["findings"].as_array().unwrap().clone())
        .map(|f| f["rule"].as_str().unwrap()[..4].to_string())
        .collect()
}

fn set(xs: &[&str]) -> BTreeSet<String> {
    xs.iter().map(|s| s.to_string()).collect()
}

#[test]
fn every_source_blocker_fires() {
    let (code, v) = run("blockers/main.rs");
    assert_eq!(code, 1, "blockers exit with 1");
    assert_eq!(
        codes(&v),
        set(&["R001", "R002", "R003", "R004", "R005", "R006", "R008", "R009", "R012", "R013", "R014", "R015", "R105"])
    );
}

#[test]
fn behavior_changes_are_not_blockers() {
    let (code, v) = run("behavior/main.rs");
    assert_eq!(code, 0);
    assert_eq!(v["summary"]["blockers"], 0);
    assert_eq!(codes(&v), set(&["R101", "R103", "R104", "R105"]));
}

#[test]
fn clean_rust_has_no_findings_and_correct_costs() {
    let (code, v) = run("clean/main.rs");
    assert_eq!(code, 0);
    assert!(codes(&v).is_empty(), "unexpected: {:?}", codes(&v));
    let c = &v["packages"][0]["costs"];
    assert_eq!(c["arithmetic"], 2);
    assert_eq!(c["division"], 1);
    assert_eq!(c["indexing"], 1);
    assert_eq!(c["slicing"], 1);
    assert_eq!(c["casts"], 1);
    assert_eq!(c["unsafe_blocks"], 0);
    // Shape is linear; Inventory has a Drop impl; Point and Pixel are Copy.
    assert_eq!(c["linear_types"], 1);
}

#[test]
fn manifest_rules() {
    let (code, v) = run("crate_with_deps");
    assert_eq!(code, 1);
    assert_eq!(codes(&v), set(&["R010", "R011", "R102", "R106"]));
    let deps: BTreeSet<String> = v["packages"][0]["findings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|f| f["rule"] == "R011Dependency")
        .map(|f| f["detail"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(deps, set(&["rand", "serde"]), "path dependencies are local");
}

#[test]
fn macro_rules_derives_and_cfg_code_are_accepted() {
    let (code, v) = run("macro_derives/main.rs");
    assert_eq!(code, 0);
    assert!(codes(&v).is_empty(), "unexpected: {:?}", codes(&v));
}
