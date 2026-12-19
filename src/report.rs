//! Collects findings across packages and renders them as text, JSON or Markdown.

use crate::fs::Source;
use crate::manifest::{self, Package};
use crate::rules::{RuleId, Severity};
use crate::scan::{self, Costs, Finding};
use crate::Options;
use serde::Serialize;
use std::collections::BTreeMap;
use std::fmt::Write;

pub const RATTLE_COMMIT: &str = "3237c1496bb7566637d2bacf51c67d8c984d4e56";

#[derive(Serialize)]
pub struct Report {
    pub tool: String,
    pub rattle_commit: &'static str,
    pub target: String,
    pub summary: Summary,
    pub packages: Vec<PackageReport>,
    /// What each rule that fired means, keyed like `findings[].rule`.
    pub rules: BTreeMap<RuleId, RuleInfo>,
}

#[derive(Serialize)]
pub struct RuleInfo {
    pub code: &'static str,
    pub severity: Severity,
    pub title: &'static str,
    pub why: &'static str,
    pub fix: &'static str,
    pub guide: String,
    pub source: String,
}

#[derive(Serialize)]
pub struct PackageReport {
    pub name: String,
    pub edition: Option<String>,
    pub files_scanned: usize,
    pub parse_errors: Vec<String>,
    pub findings: Vec<Finding>,
    pub costs: Costs,
}

#[derive(Serialize)]
pub struct Summary {
    pub verdict: String,
    pub ready_for_rust_dialect: bool,
    pub blockers: usize,
    pub blocker_kinds: usize,
    pub behavior_changes: usize,
    pub proof_obligations: usize,
    pub files_scanned: usize,
}

/// Loads the project at the root of `src` and checks it.
pub fn run(src: &dyn Source, opts: &Options) -> Result<Report, String> {
    let packages = manifest::load(src, opts.all_targets)?;
    Ok(run_packages(src, packages, opts))
}

/// Checks packages that are already loaded, e.g. a single file.
pub fn run_packages(src: &dyn Source, packages: Vec<Package>, opts: &Options) -> Report {
    let mut reports = Vec::new();
    for p in packages {
        let mut findings = p.findings;
        let mut costs = Costs::default();
        let mut errors = Vec::new();
        let mut drops = std::collections::BTreeSet::new();
        let mut linear = std::collections::BTreeSet::new();
        let mut macros = std::collections::BTreeSet::new();
        let mut scanned = 0;
        for f in &p.sources {
            let Some(text) = src.read(f) else {
                errors.push(format!("{f}: could not be read"));
                continue;
            };
            match scan::scan_source(&text, f, opts.all_targets) {
                Ok(s) => {
                    scanned += 1;
                    findings.extend(s.findings);
                    costs.add(&s.costs);
                    drops.extend(s.drop_impls);
                    linear.extend(s.linear_names);
                    macros.extend(s.macro_names);
                }
                Err(e) => errors.push(e),
            }
        }
        costs.linear_types = linear.difference(&drops).count();
        // A derive or attribute named like a local `macro_rules!` is one Rattle can expand.
        findings.retain(|f| !f.key.as_ref().map(|k| macros.contains(k)).unwrap_or(false));
        findings.sort_by(|a, b| (a.rule, &a.file, a.line).cmp(&(b.rule, &b.file, b.line)));
        reports.push(PackageReport {
            name: p.name,
            edition: p.edition,
            files_scanned: scanned,
            parse_errors: errors,
            findings,
            costs,
        });
    }

    let all: Vec<&Finding> = reports.iter().flat_map(|r| &r.findings).collect();
    let blockers = all.iter().filter(|f| f.rule.rule().severity == Severity::Blocker).count();
    let blocker_kinds = {
        let mut k: Vec<RuleId> = all.iter().filter(|f| f.rule.rule().severity == Severity::Blocker).map(|f| f.rule).collect();
        k.dedup();
        k.len()
    };
    let behavior_changes = all.len() - blockers;
    let mut total = Costs::default();
    for r in &reports {
        total.add(&r.costs);
    }
    let files_scanned = reports.iter().map(|r| r.files_scanned).sum();
    let verdict = if blockers > 0 {
        format!("not ready: {blockers} blocker{} ({blocker_kinds} kind{})", plural(blockers), plural(blocker_kinds))
    } else {
        "ready for the Rust dialect (estimate)".to_string()
    };
    let target = match reports.as_slice() {
        [one] => one.name.clone(),
        many => format!("{} packages", many.len()),
    };
    let rules = all
        .iter()
        .map(|f| f.rule)
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .map(|id| {
            let r = id.rule();
            (id, RuleInfo { code: r.code, severity: r.severity, title: r.title, why: r.why, fix: r.fix, guide: r.guide_url(), source: r.source_url() })
        })
        .collect();
    Report {
        tool: format!("cargo-rattle-ready {}", env!("CARGO_PKG_VERSION")),
        rattle_commit: RATTLE_COMMIT,
        target,
        summary: Summary {
            verdict,
            ready_for_rust_dialect: blockers == 0,
            blockers,
            blocker_kinds,
            behavior_changes,
            proof_obligations: total.obligations(),
            files_scanned,
        },
        packages: reports,
        rules,
    }
}

fn plural(n: usize) -> &'static str {
    if n == 1 { "" } else { "s" }
}

/// Findings across all packages, grouped by rule, in rule order.
fn grouped(r: &Report) -> BTreeMap<RuleId, Vec<&Finding>> {
    let mut m: BTreeMap<RuleId, Vec<&Finding>> = BTreeMap::new();
    for p in &r.packages {
        for f in &p.findings {
            m.entry(f.rule).or_default().push(f);
        }
    }
    m
}

fn total_costs(r: &Report) -> Costs {
    let mut c = Costs::default();
    for p in &r.packages {
        c.add(&p.costs);
    }
    c
}

/// Rules whose findings read better as a list of names than as locations.
fn listed_by_name(id: RuleId) -> bool {
    matches!(id, RuleId::R011Dependency | RuleId::R106DevDependency)
}

struct Paint {
    on: bool,
}
impl Paint {
    fn c(&self, code: &str, s: &str) -> String {
        if self.on { format!("\x1b[{code}m{s}\x1b[0m") } else { s.to_string() }
    }
    fn bold(&self, s: &str) -> String { self.c("1", s) }
    fn dim(&self, s: &str) -> String { self.c("2", s) }
    fn red(&self, s: &str) -> String { self.c("1;31", s) }
    fn yellow(&self, s: &str) -> String { self.c("1;33", s) }
    fn green(&self, s: &str) -> String { self.c("1;32", s) }
    fn cyan(&self, s: &str) -> String { self.c("36", s) }
}

pub fn text(r: &Report, opts: &Options) -> String {
    let p = Paint { on: opts.color };
    let mut o = String::new();
    let s = &r.summary;
    let _ = writeln!(o, "\n{} {}", p.bold("rattle-ready"), p.dim(&format!("· {} · {} file{}", r.target, s.files_scanned, plural(s.files_scanned))));
    let head = if s.blockers > 0 {
        p.red(&format!("✗ NOT READY  {} blocker{} in {} kind{}", s.blockers, plural(s.blockers), s.blocker_kinds, plural(s.blocker_kinds)))
    } else {
        p.green("✓ READY FOR THE RUST DIALECT (estimate)")
    };
    let _ = writeln!(o, "\n  {head}{}", p.dim(&format!("  ·  {} behavior change{}", s.behavior_changes, plural(s.behavior_changes))));

    let groups = grouped(r);
    for (sev, label) in [(Severity::Blocker, "BLOCKERS"), (Severity::Behavior, "BEHAVIOR CHANGES")] {
        let rules: Vec<_> = groups.iter().filter(|(id, _)| id.rule().severity == sev).collect();
        if rules.is_empty() {
            continue;
        }
        let colored = if sev == Severity::Blocker { p.red(label) } else { p.yellow(label) };
        let _ = writeln!(o, "\n  {colored}");
        for (id, fs) in rules {
            let rule = id.rule();
            let _ = writeln!(o, "\n  {} {}  {}", p.bold(rule.code), p.bold(rule.title), p.dim(&format!("×{}", fs.len())));
            if listed_by_name(*id) {
                let names: Vec<&str> = fs.iter().map(|f| f.detail.as_str()).collect();
                let _ = writeln!(o, "       {}", wrap(&names.join(", "), 72, "       "));
            } else {
                let show = if opts.all_locations { fs.len() } else { fs.len().min(5) };
                for f in &fs[..show] {
                    let _ = writeln!(o, "       {}  {}", p.cyan(&format!("{}:{}:{}", f.file, f.line, f.column)), f.detail);
                }
                if fs.len() > show {
                    let _ = writeln!(o, "       {}", p.dim(&format!("… and {} more (--all to list)", fs.len() - show)));
                }
            }
            let _ = writeln!(o, "       {}", p.dim(&wrap(rule.why, 72, "       ")));
            let _ = writeln!(o, "       {} {}", p.dim("fix:"), wrap(rule.fix, 68, "            "));
            let _ = writeln!(o, "       {} {}", p.dim("learn:"), p.dim(&rule.guide_url()));
        }
    }

    let c = total_costs(r);
    let _ = writeln!(o, "\n  {}  {}", p.bold("IF YOU MOVED TO PLAIN RATTLE"), p.dim("(lower bounds: code inside some macros isn't counted)"));
    let _ = writeln!(o, "  In the Rust dialect these operators panic at run time instead, so none of this blocks a first port.\n");
    let _ = writeln!(o, "  {:>7}  {}", p.bold(&fmt_n(c.obligations())), p.bold("proof obligations from operators"));
    let rows = [
        (c.arithmetic, "arithmetic  + - *", "prove no overflow"),
        (c.division, "division    / %", "prove divisor ≠ 0 and no overflow"),
        (c.shifts, "shifts      << >>", "prove the shift is in range"),
        (c.indexing, "indexing    a[i]", "prove i is in bounds"),
        (c.slicing, "slicing     a[i..j]", "prove the range is in bounds"),
        (c.casts, "casts       as", "prove the value fits"),
    ];
    for (n, what, why) in rows {
        if n > 0 {
            let _ = writeln!(o, "  {:>7}    {:<22}{}", fmt_n(n), what, p.dim(why));
        }
    }
    let _ = writeln!(o);
    let _ = writeln!(o, "  {:>7}  unsafe blocks, {} unsafe fn/impl/trait  {}", fmt_n(c.unsafe_blocks), c.unsafe_items, p.dim("hand-written proofs in separation logic"));
    let _ = writeln!(o, "  {:>7}  types become linear  {}", fmt_n(c.linear_types), p.dim("need #[derive(Drop)] or must be consumed exactly once"));
    let _ = writeln!(o, "  {:>7}  functions could carry contracts", fmt_n(c.functions));

    for pk in &r.packages {
        for e in &pk.parse_errors {
            let _ = writeln!(o, "\n  {} {}", p.yellow("skipped:"), e);
        }
    }
    let _ = writeln!(o, "\n  {}", p.dim(&format!("Estimates from Rattle's docs and test suite at {}. Not affiliated with Anthropic.", &RATTLE_COMMIT[..7])));
    let _ = writeln!(o, "  {}\n", p.dim("Guide: https://github.com/Jenak26/rattle-ready"));
    o
}

pub fn markdown(r: &Report, _opts: &Options) -> String {
    let s = &r.summary;
    let mut o = String::new();
    let (msg, color) = if s.blockers > 0 {
        (format!("{}%20blocker{}", s.blockers, plural(s.blockers)), "red")
    } else {
        ("dialect%20ready".to_string(), "brightgreen")
    };
    let _ = writeln!(o, "## Rattle readiness: `{}`\n", r.target);
    let _ = writeln!(o, "[![rattle-ready](https://img.shields.io/badge/rattle--ready-{msg}-{color})](https://github.com/Jenak26/rattle-ready)\n");
    let _ = writeln!(o, "**Verdict:** {} · {} behavior change{} · {} file{} scanned\n", s.verdict, s.behavior_changes, plural(s.behavior_changes), s.files_scanned, plural(s.files_scanned));
    let groups = grouped(r);
    if !groups.is_empty() {
        let _ = writeln!(o, "| Rule | Kind | Count | First location | Learn |");
        let _ = writeln!(o, "|---|---|---|---|---|");
        for (id, fs) in &groups {
            let rule = id.rule();
            let kind = if rule.severity == Severity::Blocker { "🟥 blocker" } else { "🟨 behavior" };
            let first = if listed_by_name(*id) {
                fs.iter().map(|f| format!("`{}`", f.detail)).collect::<Vec<_>>().join(", ")
            } else {
                format!("`{}:{}` {}", fs[0].file, fs[0].line, fs[0].detail.replace('|', "\\|"))
            };
            let _ = writeln!(o, "| **{}** {} | {} | {} | {} | [guide]({}) · [source]({}) |", rule.code, rule.title, kind, fs.len(), first, rule.guide_url(), rule.source_url());
        }
        let _ = writeln!(o);
    }
    let c = total_costs(r);
    let _ = writeln!(o, "<details><summary><b>If you moved to plain Rattle: {} proof obligations</b> (lower bound)</summary>\n", fmt_n(c.obligations()));
    let _ = writeln!(o, "| What | Count | You prove |");
    let _ = writeln!(o, "|---|---|---|");
    for (n, what, why) in [
        (c.arithmetic, "`+ - *`", "no overflow"),
        (c.division, "`/ %`", "divisor ≠ 0, no overflow"),
        (c.shifts, "`<< >>`", "shift in range"),
        (c.indexing, "`a[i]`", "index in bounds"),
        (c.slicing, "`a[i..j]`", "range in bounds"),
        (c.casts, "`as`", "value fits"),
        (c.unsafe_blocks, "`unsafe { }`", "hand-written separation-logic proof"),
        (c.linear_types, "non-`Copy` types", "`#[derive(Drop)]` or consume exactly once"),
    ] {
        let _ = writeln!(o, "| {what} | {} | {why} |", fmt_n(n));
    }
    let _ = writeln!(o, "\nIn the Rust dialect these operators panic at run time instead, so none of this blocks a first port.\n</details>\n");
    let _ = writeln!(o, "<sub>Generated by [rattle-ready](https://github.com/Jenak26/rattle-ready) from Rattle's docs and tests at `{}`. Estimates, not compiler output. Not affiliated with Anthropic.</sub>", &RATTLE_COMMIT[..7]);
    o
}

fn fmt_n(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

fn wrap(text: &str, width: usize, indent: &str) -> String {
    let mut lines = vec![String::new()];
    for w in text.split_whitespace() {
        let cur = lines.last_mut().unwrap();
        if !cur.is_empty() && cur.chars().count() + 1 + w.chars().count() > width {
            lines.push(w.to_string());
        } else {
            if !cur.is_empty() {
                cur.push(' ');
            }
            cur.push_str(w);
        }
    }
    lines.join(&format!("\n{indent}"))
}
