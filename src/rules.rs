//! Every rule the checker applies, with the Rattle source it comes from.
//!
//! Rules are derived from Rattle's documentation and from the error messages its
//! own test suite checks, at commit 3237c14. Nothing here runs the Rattle compiler.

use serde::Serialize;

const RATTLE: &str = "https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56";
const GUIDE: &str = "https://github.com/Jenak26/rattle-ready/tree/main";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    /// The Rust dialect will refuse this code (or the project's setup).
    Blocker,
    /// It compiles in the Rust dialect, but behaves differently or weakens the result.
    Behavior,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub enum RuleId {
    R001Union,
    R002StaticMut,
    R003Repr,
    R004InlineAsm,
    R005ArchIntrinsics,
    R006IncludeBytes,
    R007ProcMacroCrate,
    R008ExternalDerive,
    R009AttributeMacro,
    R010BuildScript,
    R011Dependency,
    R012ExternAbi,
    R013ExternStatic,
    R014ImplForDyn,
    R015SpawnProcess,
    R101CatchUnwind,
    R102OldEdition,
    R103EnvMacro,
    R104TargetFeature,
    R105ForeignCode,
    R106DevDependency,
}

pub struct Rule {
    pub code: &'static str,
    pub severity: Severity,
    pub title: &'static str,
    pub why: &'static str,
    pub fix: &'static str,
    pub source: &'static str,
    pub guide: &'static str,
}

impl RuleId {
    pub fn rule(self) -> Rule {
        use RuleId::*;
        use Severity::*;
        let (code, severity, title, why, fix, source, guide) = match self {
            R001Union => (
                "R001", Blocker, "`union` is not supported",
                "Rattle's compiler rejects every union: \"unions aren't supported yet\".",
                "Replace the union with an enum, or move it behind foreign code.",
                "rattle/tests/errors/missing/unions.stderr", "02-rust-to-rattle",
            ),
            R002StaticMut => (
                "R002", Blocker, "`static mut` is not supported",
                "Rattle's guide lists `static mut` as missing from the language.",
                "Use an atomic, a `Mutex` or a cell in a plain `static`.",
                "rattle/docs/GUIDE.md", "02-rust-to-rattle",
            ),
            R003Repr => (
                "R003", Blocker, "unsupported `repr`",
                "Only a struct's `C`, `transparent` or `align`, or an enum's integer type of up to 64 bits, are supported. `repr(packed)` and `repr(C)` on enums are listed as missing.",
                "Drop the attribute, or keep the layout-sensitive part in foreign code.",
                "rattle/tests/errors/dialect/alignments.stderr", "02-rust-to-rattle",
            ),
            R004InlineAsm => (
                "R004", Blocker, "`asm!` is not supported",
                "Rattle has no `asm!`. Its replacement is an `asm fn`, which is verified against its contract.",
                "Rewrite the block as an `asm fn` in a `.rt` file.",
                "rattle/docs/GUIDE.md", "02-rust-to-rattle",
            ),
            R005ArchIntrinsics => (
                "R005", Blocker, "`core::arch` / `std::arch` is not supported",
                "Rattle's guide lists `core::arch` as missing. Its `Simd<T, N>` type is the supported way to use vector lanes.",
                "Use `Simd<T, N>`, or move the intrinsics to foreign code.",
                "rattle/docs/GUIDE.md", "02-rust-to-rattle",
            ),
            R006IncludeBytes => (
                "R006", Blocker, "`include_bytes!` is not supported",
                "Rattle's guide lists `include_bytes!` as missing.",
                "Embed the data as a byte-array constant, or read it at run time.",
                "rattle/docs/GUIDE.md", "02-rust-to-rattle",
            ),
            R007ProcMacroCrate => (
                "R007", Blocker, "procedural-macro crate",
                "Rattle has no procedural macros.",
                "There is no direct port. `macro_rules!` macros are supported.",
                "rattle/docs/GUIDE.md", "02-rust-to-rattle",
            ),
            R008ExternalDerive => (
                "R008", Blocker, "derive needs a procedural macro",
                "Rattle derives only `Clone`, `Copy`, `Debug`, `Default`, `Eq`, `Hash`, `Ord`, `PartialEq`, `PartialOrd` and `Drop`. Any other derive comes from a procedural macro, which Rattle doesn't have.",
                "Write the impl by hand.",
                "rattle/docs/GUIDE.md", "02-rust-to-rattle",
            ),
            R009AttributeMacro => (
                "R009", Blocker, "attribute looks like a procedural macro",
                "This attribute is not one that Rust or Rattle defines, so it most likely comes from a procedural-macro crate. Rattle has no procedural macros. (Heuristic: check it.)",
                "Expand the macro by hand, e.g. replace `#[tokio::main]` with an explicit runtime.",
                "rattle/docs/GUIDE.md", "02-rust-to-rattle",
            ),
            R010BuildScript => (
                "R010", Blocker, "build script",
                "Rattle's guide lists build scripts as missing. Builds are driven by Bazel rules.",
                "Generate the files ahead of time and commit them, or use a Bazel rule.",
                "rattle/docs/GUIDE.md", "07-build-it",
            ),
            R011Dependency => (
                "R011", Blocker, "external dependency",
                "Rattle has no package manager and assumes a monorepo set up with Bazel. Each crates.io or git dependency would have to be vendored and itself pass this check.",
                "Vendor the crate and run rattle-ready on it, or remove the dependency.",
                "README.md", "07-build-it",
            ),
            R012ExternAbi => (
                "R012", Blocker, "unsupported ABI",
                "Only the \"C\", \"Rattle\" and \"Rust\" ABIs are supported, and an `extern fn` that you define must use \"C\".",
                "Use `extern \"C\"`.",
                "rattle/tests/errors/foreign/blocks.stderr", "05-trust-chain",
            ),
            R013ExternStatic => (
                "R013", Blocker, "`static` in an `extern` block",
                "Rattle's compiler rejects it: \"not supported yet: statics in `extern` blocks\".",
                "Expose the value through a foreign function instead.",
                "rattle/tests/errors/foreign/blocks.stderr", "05-trust-chain",
            ),
            R014ImplForDyn => (
                "R014", Blocker, "trait implemented for a `dyn` type",
                "Rattle's compiler rejects it: \"an impl of a trait for a `dyn`; write it for a pointer, such as `&dyn A` or `Box<dyn A>`\". In Rattle, `dyn Trait` is not a type.",
                "Implement the trait for `&dyn A` or `Box<dyn A>`.",
                "rattle/tests/errors/missing/unsized_headers.stderr", "02-rust-to-rattle",
            ),
            R015SpawnProcess => (
                "R015", Blocker, "starts a process",
                "Rattle's standard library can't start a process.",
                "Move process handling out of the Rattle part of the program.",
                "rattle/docs/GUIDE.md", "02-rust-to-rattle",
            ),
            R101CatchUnwind => (
                "R101", Behavior, "relies on unwinding",
                "In Rattle a panic aborts the process with SIGILL. There is no unwinding, so `catch_unwind` never catches anything and no destructors run.",
                "Return errors instead of catching panics.",
                "rattle/docs/GUIDE.md", "02-rust-to-rattle",
            ),
            R102OldEdition => (
                "R102", Behavior, "edition older than 2024",
                "A `.rs` file gets 2024's rules unless the Bazel rule names an older `crate_edition`. Otherwise temporaries can be dropped at a different time, so a lock guard can be released earlier than you expect.",
                "Set `crate_edition` in the Bazel rule to match Cargo.toml.",
                "rattle/tests/dialect/README.md", "02-rust-to-rattle",
            ),
            R103EnvMacro => (
                "R103", Behavior, "reads the build environment",
                "`env!` and `option_env!` read only what the Bazel rule's `crate_env` gives, never the compiler's environment.",
                "List each variable in the rule's `crate_env`.",
                "rattle/tests/dialect/README.md", "07-build-it",
            ),
            R104TargetFeature => (
                "R104", Behavior, "depends on CPU features",
                "The target fixes every `cfg` condition, and no `target_feature` holds. Code behind `cfg(target_feature = ..)` or runtime feature detection may be left out or never taken.",
                "Use `Simd<T, N>` without feature detection.",
                "rattle/tests/dialect/README.md", "02-rust-to-rattle",
            ),
            R105ForeignCode => (
                "R105", Behavior, "calls foreign code",
                "Each foreign function's contract becomes an axiom, and one false axiom voids every guarantee, including memory safety. Such programs are verified only down to MIR.",
                "Keep FFI minimal and review each axiom that a verified build prints.",
                "rattle/docs/THREAT_MODEL.md", "05-trust-chain",
            ),
            R106DevDependency => (
                "R106", Behavior, "optional or dev-only dependency",
                "It's needed only by some features, tests or benches. Those would need the crate vendored, like any other dependency.",
                "Vendor it, or leave those features and tests out of the Rattle build.",
                "README.md", "07-build-it",
            ),
        };
        Rule { code, severity, title, why, fix, source, guide }
    }
}

impl Rule {
    pub fn source_url(&self) -> String {
        format!("{RATTLE}/{}", self.source)
    }
    pub fn guide_url(&self) -> String {
        format!("{GUIDE}/{}", self.guide)
    }
}

/// Derives that Rattle implements itself.
pub const SUPPORTED_DERIVES: &[&str] = &[
    "Clone", "Copy", "Debug", "Default", "Eq", "Hash", "Ord", "PartialEq", "PartialOrd", "Drop",
];

/// Attributes that Rust or Rattle define, so they are not procedural macros.
pub const BUILTIN_ATTRIBUTES: &[&str] = &[
    "allow", "warn", "deny", "forbid", "expect", "cfg", "cfg_attr", "derive", "test", "ignore",
    "should_panic", "bench", "inline", "cold", "track_caller", "must_use", "deprecated", "doc",
    "path", "repr", "non_exhaustive", "macro_export", "macro_use", "automatically_derived",
    "no_mangle", "export_name", "link_section", "link", "link_name", "used", "no_std",
    "no_implicit_prelude", "no_main", "recursion_limit", "type_length_limit", "crate_type",
    "crate_name", "global_allocator", "panic_handler", "target_feature", "feature",
    "windows_subsystem", "unsafe", "instruction_set", "debugger_visualizer", "collapse_debuginfo",
    "naked", "unstable", "stable", "rustc_const_unstable", "derive_where", "test_case",
    "proc_macro", "proc_macro_derive", "proc_macro_attribute",
    // Rattle's own marks.
    "total", "partial", "never_panics", "unconfined", "dialect", "targets",
];

/// Attribute namespaces used by tools, not by procedural macros.
pub const TOOL_NAMESPACES: &[&str] = &["rustfmt", "clippy", "diagnostic", "rust", "rattle"];
