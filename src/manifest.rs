//! Reads Cargo.toml: workspace members, dependencies, build scripts and editions.

use crate::rules::RuleId;
use crate::scan::Finding;
use std::path::{Path, PathBuf};
use toml::Value;

pub struct Package {
    pub name: String,
    pub edition: Option<String>,
    pub sources: Vec<PathBuf>,
    pub findings: Vec<Finding>,
}

/// Loads the package or workspace at `input`, or a single `.rs` file.
pub fn load(input: &Path, all_targets: bool) -> Result<Vec<Package>, String> {
    if input.is_file() {
        if input.extension().map(|e| e == "rs" || e == "rt").unwrap_or(false) {
            let name = input.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
            return Ok(vec![Package { name, edition: None, sources: vec![input.to_path_buf()], findings: vec![] }]);
        }
        if input.file_name().map(|n| n == "Cargo.toml").unwrap_or(false) {
            return load(input.parent().unwrap_or(Path::new(".")), all_targets);
        }
        return Err(format!("{}: expected a Rust project folder, a Cargo.toml or a .rs file", input.display()));
    }
    let manifest_path = input.join("Cargo.toml");
    if !manifest_path.exists() {
        // A plain folder of sources.
        let sources = rust_files(input);
        if sources.is_empty() {
            return Err(format!("{}: no Cargo.toml and no .rs files found", input.display()));
        }
        let name = input.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| ".".into());
        return Ok(vec![Package { name, edition: None, sources, findings: vec![] }]);
    }
    let text = std::fs::read_to_string(&manifest_path).map_err(|e| format!("{}: {e}", manifest_path.display()))?;
    let root: Value = toml::from_str(&text).map_err(|e| format!("{}: {e}", manifest_path.display()))?;
    let ws = root.get("workspace");

    let mut packages = Vec::new();
    if root.get("package").is_some() {
        packages.push(package(input, input, &text, &root, ws, all_targets));
    }
    if let Some(members) = ws.and_then(|w| w.get("members")).and_then(|m| m.as_array()) {
        let excluded: Vec<PathBuf> = ws
            .and_then(|w| w.get("exclude"))
            .and_then(|e| e.as_array())
            .map(|a| a.iter().filter_map(|v| v.as_str()).map(|s| input.join(s)).collect())
            .unwrap_or_default();
        for pattern in members.iter().filter_map(|m| m.as_str()) {
            let full = input.join(pattern).to_string_lossy().into_owned();
            let Ok(paths) = glob::glob(&full) else { continue };
            for dir in paths.flatten() {
                if dir == input || excluded.iter().any(|x| dir.starts_with(x)) {
                    continue;
                }
                let m = dir.join("Cargo.toml");
                let Ok(t) = std::fs::read_to_string(&m) else { continue };
                let Ok(v) = toml::from_str::<Value>(&t) else { continue };
                if v.get("package").is_some() {
                    packages.push(package(input, &dir, &t, &v, ws, all_targets));
                }
            }
        }
    }
    if packages.is_empty() {
        return Err(format!("{}: no packages found", manifest_path.display()));
    }
    Ok(packages)
}

fn package(root: &Path, dir: &Path, text: &str, v: &Value, ws: Option<&Value>, all_targets: bool) -> Package {
    let pkg = v.get("package").unwrap();
    let name = pkg.get("name").and_then(|n| n.as_str()).unwrap_or("?").to_string();
    let manifest = rel(root, &dir.join("Cargo.toml"));
    let mut findings = Vec::new();
    let mut add = |rule: RuleId, needle: &str, detail: String| {
        findings.push(Finding { rule, file: manifest.clone(), line: line_of(text, needle), column: 1, detail, key: None });
    };

    // Edition: Cargo's default is 2015.
    let edition = match pkg.get("edition") {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Table(t)) if t.get("workspace").and_then(|w| w.as_bool()) == Some(true) => ws
            .and_then(|w| w.get("package"))
            .and_then(|p| p.get("edition"))
            .and_then(|e| e.as_str())
            .unwrap_or("2015")
            .to_string(),
        _ => "2015".to_string(),
    };
    if edition.as_str() < "2024" {
        add(RuleId::R102OldEdition, "edition", format!("edition = \"{edition}\""));
    }

    // Build script.
    let build = match pkg.get("build") {
        Some(Value::String(s)) => Some(s.clone()),
        Some(Value::Boolean(false)) => None,
        _ if dir.join("build.rs").exists() => Some("build.rs".to_string()),
        _ => None,
    };
    if let Some(b) = build {
        add(RuleId::R010BuildScript, "build", b);
    }

    // Procedural-macro crate.
    let proc_macro = v
        .get("lib")
        .and_then(|l| l.get("proc-macro").or_else(|| l.get("proc_macro")))
        .and_then(|p| p.as_bool())
        .unwrap_or(false);
    if proc_macro {
        add(RuleId::R007ProcMacroCrate, "proc-macro", "[lib] proc-macro = true".to_string());
    }

    // Dependencies, including target-specific ones.
    let mut tables: Vec<(&str, &Value)> = Vec::new();
    for key in ["dependencies", "build-dependencies", "dev-dependencies"] {
        if let Some(t) = v.get(key) {
            tables.push((key, t));
        }
    }
    if let Some(targets) = v.get("target").and_then(|t| t.as_table()) {
        for (cfg, t) in targets {
            // Rattle only targets x86-64 Linux, so dependencies for other platforms never build.
            if other_platform(cfg) {
                continue;
            }
            for key in ["dependencies", "build-dependencies", "dev-dependencies"] {
                if let Some(d) = t.get(key) {
                    tables.push((key, d));
                }
            }
        }
    }
    let ws_deps = ws.and_then(|w| w.get("dependencies"));
    for (kind, table) in tables {
        let Some(table) = table.as_table() else { continue };
        for (dep, spec) in table {
            if is_local(spec, ws_deps.and_then(|d| d.get(dep))) {
                continue;
            }
            let optional = spec.get("optional").and_then(|o| o.as_bool()) == Some(true);
            let (rule, label) = match kind {
                "dev-dependencies" => (RuleId::R106DevDependency, format!("{dep} (dev)")),
                _ if optional => (RuleId::R106DevDependency, format!("{dep} (optional)")),
                "build-dependencies" => (RuleId::R011Dependency, format!("{dep} (build)")),
                _ => (RuleId::R011Dependency, dep.clone()),
            };
            add(rule, dep, label);
        }
    }

    // Sources.
    let mut sources = rust_files(&dir.join("src"));
    for key in ["lib", "bin"] {
        let entries: Vec<&Value> = match v.get(key) {
            Some(Value::Array(a)) => a.iter().collect(),
            Some(t @ Value::Table(_)) => vec![t],
            _ => vec![],
        };
        for e in entries {
            if let Some(p) = e.get("path").and_then(|p| p.as_str()) {
                let p = dir.join(p);
                if p.is_file() && !sources.contains(&p) {
                    sources.push(p);
                }
            }
        }
    }
    if all_targets {
        for extra in ["tests", "benches", "examples"] {
            sources.extend(rust_files(&dir.join(extra)));
        }
    }
    sources.sort();
    sources.dedup();
    Package { name, edition: Some(edition), sources, findings }
}

/// A `[target.'cfg(..)'.dependencies]` key that can't match x86-64 Linux. Conservative:
/// anything with `not(`, `any(` or `unix`/`linux`/`x86_64` is kept.
fn other_platform(cfg: &str) -> bool {
    let c = cfg.to_ascii_lowercase();
    if ["not(", "any(", "unix", "linux", "x86_64", "gnu", "musl"].iter().any(|k| c.contains(k)) {
        return false;
    }
    ["windows", "macos", "ios", "android", "wasm", "aarch64", "arm", "freebsd", "netbsd", "openbsd", "solaris", "illumos", "redox", "fuchsia", "hermit", "wasi", "apple", "msvc"]
        .iter()
        .any(|k| c.contains(k))
}

/// A dependency that lives in the same repository, given by `path`.
fn is_local(spec: &Value, ws_spec: Option<&Value>) -> bool {
    match spec {
        Value::Table(t) => {
            if t.contains_key("path") {
                return true;
            }
            if t.get("workspace").and_then(|w| w.as_bool()) == Some(true) {
                return matches!(ws_spec, Some(Value::Table(w)) if w.contains_key("path"));
            }
            false
        }
        _ => false,
    }
}

pub fn rust_files(dir: &Path) -> Vec<PathBuf> {
    if !dir.is_dir() {
        return vec![];
    }
    walkdir::WalkDir::new(dir)
        .into_iter()
        .filter_entry(|e| {
            let n = e.file_name().to_string_lossy();
            !(e.file_type().is_dir() && (n == "target" || n.starts_with('.')))
        })
        .filter_map(|e| e.ok())
        // `Path::is_file` follows symlinks, so a symlinked source file still counts.
        .filter(|e| !e.file_type().is_dir() && e.path().is_file())
        .map(|e| e.into_path())
        .filter(|p| p.extension().map(|x| x == "rs" || x == "rt").unwrap_or(false))
        .collect()
}

pub fn rel(root: &Path, p: &Path) -> String {
    p.strip_prefix(root).unwrap_or(p).to_string_lossy().replace('\\', "/")
}

fn line_of(text: &str, needle: &str) -> usize {
    text.lines()
        .position(|l| {
            let t = l.trim_start();
            t.starts_with(needle) || t.starts_with(&format!("\"{needle}\""))
        })
        .map(|i| i + 1)
        .unwrap_or(1)
}
