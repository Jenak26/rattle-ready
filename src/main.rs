//! cargo rattle-ready: is your Rust ready for Rattle?

use cargo_rattle_ready::fs::Disk;
use cargo_rattle_ready::manifest::Package;
use cargo_rattle_ready::{report, Options};
use std::path::PathBuf;
use std::process::ExitCode;

const HELP: &str = "\
cargo rattle-ready: is your Rust ready for Rattle?

Finds what stands between a Rust project and Anthropic's Rattle language:
blockers that Rattle's Rust dialect refuses, behavior that changes, and the
proof obligations that plain Rattle would ask for. It reads your sources; it
does not run the Rattle compiler, so its results are estimates.

USAGE:
    cargo rattle-ready [PATH] [OPTIONS]

PATH:
    A Cargo project or workspace folder, a Cargo.toml, or a single .rs file.
    Defaults to the current folder.

OPTIONS:
    --json           Print the full report as JSON
    --markdown       Print a Markdown report (for issues, PRs and READMEs)
    --all-targets    Also scan tests/, benches/ and examples/ (and #[cfg(test)] code)
    --all            Show every location instead of the first five per rule
    --no-color       Disable colors (also honors NO_COLOR)
    -h, --help       Show this help
    -V, --version    Show the version

EXIT CODES:
    0  no blockers found
    1  blockers found
    2  the project could not be read

Rules come from Rattle at commit 3237c14. Not affiliated with Anthropic.
https://github.com/Jenak26/rattle-ready
";

#[derive(PartialEq, Eq)]
enum Format {
    Text,
    Json,
    Markdown,
}

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    // `cargo rattle-ready` runs `cargo-rattle-ready rattle-ready ...`.
    if args.first().map(|a| a == "rattle-ready").unwrap_or(false) {
        args.remove(0);
    }
    use std::io::IsTerminal;
    let mut path = PathBuf::from(".");
    let mut format = Format::Text;
    let mut opts = Options {
        all_targets: false,
        all_locations: false,
        color: std::io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none(),
    };
    let mut path_set = false;
    for a in args {
        match a.as_str() {
            "-h" | "--help" => {
                print!("{HELP}");
                return ExitCode::SUCCESS;
            }
            "-V" | "--version" => {
                println!("cargo-rattle-ready {}", env!("CARGO_PKG_VERSION"));
                return ExitCode::SUCCESS;
            }
            "--json" => format = Format::Json,
            "--markdown" | "--md" => format = Format::Markdown,
            "--all-targets" => opts.all_targets = true,
            "--all" => opts.all_locations = true,
            "--no-color" => opts.color = false,
            s if s.starts_with('-') => {
                eprintln!("error: unknown option `{s}`\n\n{HELP}");
                return ExitCode::from(2);
            }
            s => {
                if path_set {
                    eprintln!("error: only one PATH can be given");
                    return ExitCode::from(2);
                }
                path = PathBuf::from(s);
                path_set = true;
            }
        }
    }

    if format != Format::Text {
        opts.color = false;
    }
    match check(&path, &opts) {
        Ok(r) => {
            let out = match format {
                Format::Json => serde_json::to_string_pretty(&r).unwrap() + "\n",
                Format::Markdown => report::markdown(&r, &opts),
                Format::Text => report::text(&r, &opts),
            };
            print!("{out}");
            if r.summary.blockers > 0 {
                ExitCode::from(1)
            } else {
                ExitCode::SUCCESS
            }
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(2)
        }
    }
}

/// A project folder, a Cargo.toml, or a single source file.
fn check(path: &std::path::Path, opts: &Options) -> Result<report::Report, String> {
    let shown = path.display().to_string();
    if path.is_file() {
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let parent = path.parent().filter(|p| !p.as_os_str().is_empty()).map(|p| p.to_path_buf()).unwrap_or_else(|| PathBuf::from("."));
        if name == "Cargo.toml" {
            return report::run(&Disk::new(parent), opts).map_err(|e| format!("{shown}: {e}"));
        }
        if name.ends_with(".rs") || name.ends_with(".rt") {
            let stem = name.trim_end_matches(".rs").trim_end_matches(".rt").to_string();
            let pkg = Package { name: stem, edition: None, sources: vec![name], findings: vec![] };
            return Ok(report::run_packages(&Disk::new(parent), vec![pkg], opts));
        }
        return Err(format!("{shown}: expected a Rust project folder, a Cargo.toml or a .rs file"));
    }
    if !path.is_dir() {
        return Err(format!("{shown}: no such file or folder"));
    }
    report::run(&Disk::new(path), opts).map_err(|e| format!("{shown}: {e}"))
}
