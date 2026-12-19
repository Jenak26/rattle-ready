//! cargo rattle-ready: is your Rust ready for Rattle?

mod manifest;
mod report;
mod rules;
mod scan;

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

pub struct Options {
    pub path: PathBuf,
    pub format: Format,
    pub all_targets: bool,
    pub all_locations: bool,
    pub color: bool,
}

#[derive(PartialEq, Eq)]
pub enum Format {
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
    let mut opts = Options {
        path: PathBuf::from("."),
        format: Format::Text,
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
            "--json" => opts.format = Format::Json,
            "--markdown" | "--md" => opts.format = Format::Markdown,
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
                opts.path = PathBuf::from(s);
                path_set = true;
            }
        }
    }

    match report::run(&opts) {
        Ok(r) => {
            let out = match opts.format {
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
