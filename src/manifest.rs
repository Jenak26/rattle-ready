//! Reads Cargo.toml: workspace members, dependencies, build scripts and editions.

use crate::fs::{join, Source};
use crate::rules::RuleId;
use crate::scan::Finding;
use toml::Value;

pub struct Package {
    pub name: String,
    pub edition: Option<String>,
    /// Source files, relative to the project root.
    pub sources: Vec<String>,
    pub findings: Vec<Finding>,
}

/// Loads the package or workspace at the root of `src`.
pub fn load(src: &dyn Source, all_targets: bool) -> Result<Vec<Package>, String> {
    let Some(text) = src.read("Cargo.toml") else {
        // A plain folder of sources.
        let sources = src.rust_files("");
        if sources.is_empty() {
            return Err("no Cargo.toml and no .rs files found".to_string());
        }
        return Ok(vec![Package { name: "sources".into(), edition: None, sources, findings: vec![] }]);
    };
    let root: Value = toml::from_str(&text).map_err(|e| format!("Cargo.toml: {e}"))?;
    let ws = root.get("workspace");

    let mut packages = Vec::new();
    if root.get("package").is_some() {
        packages.push(package(src, "", &text, &root, ws, all_targets));
    }
    if let Some(members) = ws.and_then(|w| w.get("members")).and_then(|m| m.as_array()) {
        let excluded: Vec<String> = ws
            .and_then(|w| w.get("exclude"))
            .and_then(|e| e.as_array())
            .map(|a| a.iter().filter_map(|v| v.as_str()).map(|s| s.trim_start_matches("./").trim_end_matches('/').to_string()).collect())
            .unwrap_or_default();
        let mut seen = std::collections::BTreeSet::new();
        for pattern in members.iter().filter_map(|m| m.as_str()) {
            for dir in src.member_dirs(pattern) {
                if dir.is_empty() || excluded.iter().any(|x| dir == *x || dir.starts_with(&format!("{x}/"))) || !seen.insert(dir.clone()) {
                    continue;
                }
                let Some(t) = src.read(&join(&dir, "Cargo.toml")) else { continue };
                let Ok(v) = toml::from_str::<Value>(&t) else { continue };
                if v.get("package").is_some() {
                    packages.push(package(src, &dir, &t, &v, ws, all_targets));
                }
            }
        }
    }
    if packages.is_empty() {
        return Err("Cargo.toml: no packages found".to_string());
    }
    Ok(packages)
}

fn package(src: &dyn Source, dir: &str, text: &str, v: &Value, ws: Option<&Value>, all_targets: bool) -> Package {
    let pkg = v.get("package").unwrap();
    let name = pkg.get("name").and_then(|n| n.as_str()).unwrap_or("?").to_string();
    let manifest = join(dir, "Cargo.toml");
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
        _ if src.is_file(&join(dir, "build.rs")) => Some("build.rs".to_string()),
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
    let mut sources = src.rust_files(&join(dir, "src"));
    for key in ["lib", "bin"] {
        let entries: Vec<&Value> = match v.get(key) {
            Some(Value::Array(a)) => a.iter().collect(),
            Some(t @ Value::Table(_)) => vec![t],
            _ => vec![],
        };
        for e in entries {
            if let Some(p) = e.get("path").and_then(|p| p.as_str()) {
                let p = join(dir, p);
                if src.is_file(&p) && !sources.contains(&p) {
                    sources.push(p);
                }
            }
        }
    }
    if all_targets {
        for extra in ["tests", "benches", "examples"] {
            sources.extend(src.rust_files(&join(dir, extra)));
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

fn line_of(text: &str, needle: &str) -> usize {
    text.lines()
        .position(|l| {
            let t = l.trim_start();
            t.starts_with(needle) || t.starts_with(&format!("\"{needle}\""))
        })
        .map(|i| i + 1)
        .unwrap_or(1)
}
