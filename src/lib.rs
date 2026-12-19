//! rattle-ready: is your Rust ready for Rattle?
//!
//! The same code runs in the `cargo rattle-ready` CLI (reading from disk) and in the
//! browser through WebAssembly (reading files fetched from GitHub or picked by the user).

pub mod fs;
pub mod manifest;
pub mod report;
pub mod rules;
pub mod scan;

#[cfg(target_arch = "wasm32")]
mod web;

use std::collections::BTreeMap;

pub struct Options {
    /// Also scan tests/, benches/, examples/ and `#[cfg(test)]` code.
    pub all_targets: bool,
    /// List every location instead of the first five per rule.
    pub all_locations: bool,
    /// Use ANSI colors in the text report.
    pub color: bool,
}

/// Checks a project held in memory: a map from `/`-separated relative path to file text.
pub fn check_files(files: BTreeMap<String, String>, all_targets: bool) -> Result<report::Report, String> {
    let src = fs::Memory::new(files);
    let opts = Options { all_targets, all_locations: true, color: false };
    report::run(&src, &opts)
}
