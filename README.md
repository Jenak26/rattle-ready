<div align="center">

<img src="assets/banner.svg" alt="rattle-ready" width="100%">

# rattle-ready

**Is your Rust ready for Rattle?**

A checker that tells you what stands between your Rust project and Anthropic's verified language,<br/>plus a visual guide to Rattle for people who have never touched a proof assistant.

[![CI](https://github.com/Jenak26/rattle-ready/actions/workflows/ci.yml/badge.svg)](https://github.com/Jenak26/rattle-ready/actions/workflows/ci.yml)
![unofficial](https://img.shields.io/badge/status-unofficial-informational)
![rattle](https://img.shields.io/badge/rattle-research%20preview-orange)
![pinned](https://img.shields.io/badge/pinned%20to-3237c14-lightgrey)
![license](https://img.shields.io/badge/license-Apache--2.0-blue)

</div>

> [!NOTE]
> This is an independent project. It is not affiliated with or endorsed by Anthropic. Every code sample and compiler message here comes from [`anthropics/rattle`](https://github.com/anthropics/rattle) at commit [`3237c14`](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56) and links back to its source.

## The checker · `cargo rattle-ready`

Point it at any Rust project. It reads your code and `Cargo.toml` and tells you what Rattle would refuse, what would behave differently, and how much proof work plain Rattle would ask for. It needs no Rattle install and no 32 GiB machine.

**Try it in your browser: [jenak26.github.io/rattle-ready](https://jenak26.github.io/rattle-ready/)**. Paste a GitHub repo, pick a folder, or paste code. It's the same Rust checker compiled to WebAssembly, and your code never leaves your machine.

Or install the CLI:

```bash
cargo install --git https://github.com/Jenak26/rattle-ready
cd your-rust-project
cargo rattle-ready
```

```text
rattle-ready · memchr · 45 files

  ✗ NOT READY  16 blockers in 2 kinds  ·  21 behavior changes

  BLOCKERS

  R001 `union` is not supported  ×2
       src/memmem/searcher.rs:245:1  union SearcherKind
       src/memmem/searcher.rs:756:1  union PrefilterKind
       Rattle's compiler rejects every union: "unions aren't supported yet".
       fix: Replace the union with an enum, or move it behind foreign code.
       learn: https://github.com/Jenak26/rattle-ready/tree/main/02-rust-to-rattle

  R005 `core::arch` / `std::arch` is not supported  ×14
       src/arch/x86_64/avx2/memchr.rs:23:26  core::arch::x86_64::__m128i
       … and 13 more (--all to list)
       fix: Use `Simd<T, N>`, or move the intrinsics to foreign code.

  IF YOU MOVED TO PLAIN RATTLE  (lower bounds)
      279  proof obligations from operators
      165    arithmetic  + - *     prove no overflow
       47    indexing    a[i]      prove i is in bounds
       ...
      112  unsafe blocks, 207 unsafe fn/impl/trait  hand-written proofs in separation logic
```

| Option | Does |
|---|---|
| `PATH` | a project, a workspace, a `Cargo.toml` or a single `.rs` file (default: `.`) |
| `--markdown` | a report for an issue, a PR or your README, with a badge |
| `--json` | everything, for scripts |
| `--all-targets` | also scan `tests/`, `benches/`, `examples/` and `#[cfg(test)]` code |
| `--all` | list every location, not the first five per rule |

Exit code `0` means no blockers, `1` means blockers, `2` means the project couldn't be read, so it drops straight into CI.

### What it checks

Every rule cites the Rattle file it comes from: the guide, or an error message that Rattle's own test suite checks.

| Rule | Kind | Finds | Source |
|---|---|---|---|
| R001 | 🟥 blocker | `union` | [compiler output](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/tests/errors/missing/unions.stderr) |
| R002 | 🟥 blocker | `static mut` | [guide](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/GUIDE.md#what-is-missing) |
| R003 | 🟥 blocker | `repr(packed)`, `repr(C)` on enums, a bad `align` or `transparent` | [compiler output](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/tests/errors/dialect/alignments.stderr) |
| R004 | 🟥 blocker | `asm!`, `global_asm!` | [guide](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/GUIDE.md#what-is-missing) |
| R005 | 🟥 blocker | `core::arch` / `std::arch` | [guide](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/GUIDE.md#what-is-missing) |
| R006 | 🟥 blocker | `include_bytes!` | [guide](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/GUIDE.md#what-is-missing) |
| R007 | 🟥 blocker | a procedural-macro crate | [guide](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/GUIDE.md#what-is-missing) |
| R008 | 🟥 blocker | a derive other than Rattle's ten built-ins (e.g. `Serialize`) | [guide](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/GUIDE.md#what-is-missing) |
| R009 | 🟥 blocker | an attribute that looks like a procedural macro (e.g. `#[tokio::main]`) | heuristic |
| R010 | 🟥 blocker | a build script | [guide](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/GUIDE.md#what-is-missing) |
| R011 | 🟥 blocker | each crates.io or git dependency (no package manager) | [README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/README.md) |
| R012 | 🟥 blocker | an ABI other than `"C"`, `"Rust"`, `"Rattle"` | [compiler output](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/tests/errors/foreign/blocks.stderr) |
| R013 | 🟥 blocker | a `static` in an `extern` block | [compiler output](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/tests/errors/foreign/blocks.stderr) |
| R014 | 🟥 blocker | `impl Trait for dyn Other` | [compiler output](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/tests/errors/missing/unsized_headers.stderr) |
| R015 | 🟥 blocker | starting a process (`std::process::Command`) | [guide](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/GUIDE.md#what-is-missing) |
| R101 | 🟨 behavior | `catch_unwind`: panics abort, nothing unwinds | [guide](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/GUIDE.md#panics-abort) |
| R102 | 🟨 behavior | an edition before 2024 | [dialect](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/tests/dialect/README.md#older-editions) |
| R103 | 🟨 behavior | `env!`, `option_env!` | [dialect](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/tests/dialect/README.md#conditions) |
| R104 | 🟨 behavior | `target_feature` and runtime CPU detection | [dialect](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/tests/dialect/README.md#conditions) |
| R105 | 🟨 behavior | foreign code (its contracts become axioms) | [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md#with-foreign-code) |
| R106 | 🟨 behavior | optional and dev-only dependencies | [README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/README.md) |

It also counts what plain Rattle (outside the Rust dialect) would ask of you: every `+ - * / % << >>`, `a[i]`, `a[i..j]` and `as` becomes a proof obligation, every `unsafe` block needs a hand-written proof, and every non-`Copy` type without a `Drop` impl becomes linear ([why](02-rust-to-rattle/)).

### How accurate is it?

Tested against Rattle's own test suite at commit `3237c14`:

| Test | Result |
|---|---|
| Rattle's 26 [beginner programs](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/tests/first_programs) (all compile in the Rust dialect) | **26 / 26 report no blockers** |
| Every `.rs` file in Rattle's tests and library that is meant to compile | **0 false blockers in 256 files** (2 more use Rattle-only syntax and are skipped) |
| Rattle's failing fixtures for unions, `dyn` impls, ABIs and `repr` | **every compiler error caught**, e.g. 4 of 4 in `alignments.rs`, 2 of 2 in `reprs.rs` |
| `cargo test` fixtures, one per rule | 5 / 5 groups pass |

**What it can't see.** It reads syntax, not types, and doesn't run the Rattle compiler, so treat its output as an estimate:

- Rattle's compiler has dozens of narrower "not supported yet" cases around generics, associated types and `dyn`. Those need type information, so they aren't checked.
- Obligation counts are lower bounds: code inside most macro calls isn't parsed. Float arithmetic is counted with integer arithmetic.
- R009 is a heuristic. An unknown attribute is *probably* a procedural macro.

### How far is popular Rust from Rattle?

Run on December 19, 2026, on each crate's own sources (not its dependencies):

| Crate | Blockers | Why | Plain-Rattle obligations | `unsafe` blocks |
|---|---|---|---|---|
| glob 0.3.4 | **0** | — | 70 | 0 |
| unicode-ident 1.0.27 | **0** | — | 32 | 2 |
| itoa 1.0.19 | **0** | — | 125 | 9 |
| walkdir 2.5.1 | 1 | dependency: same-file | 3 | 0 |
| syn 2.0.119 | 2 | dependencies: proc-macro2, unicode-ident | 197 | 29 |
| indexmap 2.15.0 | 2 | dependencies: equivalent, hashbrown | 108 | 12 |
| serde 1.0.230 | 3 | build script, dependency, `impl Display for dyn Expected` | 77 | 2 |
| hashbrown 0.17.2 | 4 | `core::arch` SIMD | 109 | 304 |
| serde_json 1.0.157 | 6 | build script, 5 dependencies | 485 | 12 |
| memchr 2.8.4 | 16 | 2 unions, 14 `core::arch` uses | 279 | 112 |

The pattern: small, dependency-free crates are already in reach of the Rust dialect. What blocks the big ones is mostly **packaging** (no package manager, build scripts), then **SIMD** (`core::arch`). Dependencies are what blocks the most crates, which is why Rattle's README lists toolchain and package management among its open questions.

### Use it in CI or a README

```bash
cargo rattle-ready --markdown >> $GITHUB_STEP_SUMMARY   # report in the Actions summary
```

`--markdown` starts with a badge you can paste into your README: [![rattle-ready](https://img.shields.io/badge/rattle--ready-dialect%20ready-brightgreen)](https://github.com/Jenak26/rattle-ready)

---

## The guide · Rattle in 60 seconds

- **What it is:** a Rust-like systems language where the compiler asks for a *proof* anywhere it can't show your code is safe. You can use the same machinery to prove your code is *correct*.
- **What it proves:** no undefined behavior, for any input and any thread schedule, plus whatever your contracts say. The proofs reach down to the **x86 bytes** of the executable, not just the source.
- **Who checks the proofs:** AnTT, a proof assistant (think Agda or Lean) that ships in the same repo.
- **Why now:** Anthropic's bet is that when LLMs write most code, you want a checker that does not care who wrote the proof, only whether it is valid.

```rust
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }          // every caller must PROVE this
    ensures  { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }  // no bounds check at runtime
}
```

Rust checks `index` at runtime and panics. Rattle removes the check entirely, and instead **refuses to compile any caller that can't prove the index is in bounds**.

---

## The whole pipeline in one picture

```mermaid
flowchart TB
    A["your .rt source + contracts"] -->|"front end · TRUSTED"| B["MIR, with formal semantics"]
    B --> C["proof obligations (goals)"]
    P["your proofs/ in AnTT"] --> D
    C --> D{"AnTT checks the proofs"}
    D -->|"all goals closed"| E["verified backend · PROVEN to preserve meaning"]
    E --> F["x86-64 Linux executable bytes"]
    F -.->|"x86 + Linux model · TESTED, not proven"| G["real CPU + kernel"]

    style A fill:#1f2937,color:#fff
    style B fill:#1f2937,color:#fff
    style D fill:#7c3aed,color:#fff
    style E fill:#059669,color:#fff
    style F fill:#059669,color:#fff
    style G fill:#b45309,color:#fff
```

Green is proven. Orange is assumed. Chapter [05](05-trust-chain/) explains every box.

---

## Learning path

| # | Chapter | You'll understand | Time |
|---|---|---|---|
| 01 | [The idea](01-the-idea/) | What "verified" means, and what a spec, proof and goal are | 10 min |
| 02 | [Rust → Rattle](02-rust-to-rattle/) | Every place Rattle behaves differently from Rust, side by side | 15 min |
| 03 | [Contracts, line by line](03-contracts/) | One real function, its spec and its proof, fully annotated | 20 min |
| 04 | [Break it](04-break-it/) | What the compiler actually says when you get it wrong | 15 min |
| 05 | [The trust chain](05-trust-chain/) | What is proven, what is trusted, and the known holes | 15 min |
| 06 | [Spec bugs vs proof bugs](06-spec-vs-proof/) | Why a "verified parser with bugs" doesn't mean verification failed | 10 min |
| 07 | [Build it yourself](07-build-it/) | Hardware, time and the free ways to get a 32 GiB machine | 5 min |
| | [Glossary](GLOSSARY.md) | `ℕ`, `≡`, `⊎`, `λ`, ghost, tactic, MIR, linear types... | reference |

---

## Five things people get wrong

| Claim you'll see online | What's actually true |
|---|---|
| "Verified means bug-free." | Verified means the code matches its **spec**. A wrong spec gives a verified wrong program. See [06](06-spec-vs-proof/). |
| "A verified program can't crash." | It can still run out of stack or heap. The backend's theorem allows a stack overflow at any call. |
| "Rattle will replace Rust." | It's a research preview marked **not maintained** and **not accepting contributions**, and Anthropic says not to use it in production. |
| "Everything is proven." | The front end (source → MIR), AnTT's kernel, the `rattle` binary itself and the x86/Linux model are **trusted**. See [05](05-trust-chain/). |
| "You have to write proofs for everything." | Ordinary Rust in the Rust dialect gets a memory-safety proof with **no contracts and no handwritten proofs**. See [02](02-rust-to-rattle/). |

---

## Key facts

| | |
|---|---|
| Released | Dec 17, 2026, as a single "initial release" commit |
| License | Apache-2.0 |
| Target | x86-64 Linux only (AVX2, no glibc) |
| To use it | 16 GiB RAM, ~10 GB disk, Bazelisk, gcc |
| To build the compiler | 32 GiB RAM, 4 to 6 hours on 12 cores (no prebuilt releases) |
| Repo parts | `rattle/` (language), `antt/` (proof assistant), `x86-model/` (formal x86 + Linux model) |

---

## Contributing

Spotted a mistake? Please open an issue with a link to the Rattle source that contradicts it. Being correct matters more here than being complete.

## Credits

Rattle, AnTT and every quoted code sample and compiler message are © 2026 Anthropic PBC, under Apache-2.0. See [NOTICE](NOTICE). Diagrams and explanations are original to this repo.
