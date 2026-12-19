# Glossary

Plain-English definitions, in alphabetical order. Symbols are at the bottom.

| Term | Meaning |
|---|---|
| **Affine type** | A value that may be used at most once and may be dropped. Rust's normal types; `Drop` types in Rattle. |
| **AnTT** | The proof assistant that ships with Rattle. Contracts, specs and proofs are written in it. Implements predicative Cartesian cubical type theory, inspired by (Cubical) Agda and cooltt. |
| **Axiom** | A fact assumed without proof. Off by default; a crate can opt into excluded middle and choice. Every axiom is printed when you verify. |
| **Bootstrap** | Building the compiler from nothing: AnTT builds a first compiler, which rebuilds itself until two builds match byte for byte. |
| **Contract** | `requires`/`ensures` and marks like `#[total]` on a function: what it needs and what it promises. |
| **Curry-Howard** | The idea that propositions are types and proofs are programs. Why a proof can be "a value of a record type". |
| **Dependent type** | A type that mentions a value, e.g. "a number less than `length v`". |
| **Dialect (Rust)** | `#![dialect(Rust)]` or a `.rs` file: Rust-like behaviour (runtime checks, implicit drops), no contracts allowed. Desugars to plain Rattle. |
| **elim** | AnTT's `match`: one arm per case. |
| **Front end** | The part of the compiler that turns source into MIR. **Trusted**, not verified. |
| **Ghost** | Code or fields that exist only in proofs and never run, e.g. `ghost even: { n % 2 ≡ 0 }`. |
| **Goal** | A fact the compiler needs you to prove. The build prints each open one with what's known at that point. |
| **Invariant (type)** | A fact verified code keeps true for every value of a type. Stated with ghost fields. |
| **Invariant (loop)** | A fact true on every iteration. Goes in `proofs/Invariants.antt`. |
| **Linear type** | Rattle's default: a value must be consumed exactly once, so letting it go out of scope is an error. |
| **Measure** | A number that decreases on every iteration or recursive call, used to prove termination. |
| **MIR** | Mid-level IR, the compiler's intermediate representation. Has formal semantics, and all proofs are about it. |
| **Model (type)** | The mathematical value that stands for a type in contracts, e.g. a `Vec` is seen as a list. |
| **Model (machine)** | The formal description of x86 and Linux. Tested against real systems, not proven to match them. |
| **Proof obligation** | Same as goal. |
| **Separation logic** | The logic used for hand-written proofs about raw pointers and `unsafe` code. Builds on Iris and RustBelt. |
| **Spec** | Math definitions in `specs/` that contracts use as their vocabulary. |
| **Tactic** | A command that searches for a proof automatically, e.g. `grind_qf` (equalities and arithmetic) or `auto`. |
| **Total** | Doesn't panic and terminates (if no thread is starved). Total code does no IO. |
| **Trusted base** | Everything you must assume is correct for a verified result to mean anything. See [05](05-trust-chain/). |
| **Unconfined** | Allowed to exit and do any IO. Needed for `println!`. |
| **Verdict** | The result of verifying a program, including any axioms it relies on. |

## Symbols

| Symbol | Read as | Rust-ish |
|---|---|---|
| `≡` | is equal to | `==` (as a proposition) |
| `×` | and | `&&` |
| `⊎` | or | `\|\|` |
| `→` | implies, or function type | `fn(A) -> B` |
| `λ x. e` | function of `x` | `\|x\| e` |
| `↦` | maps to (in `elim` arms) | `=>` |
| `ℕ` | natural numbers 0, 1, 2... | unbounded `u*` |
| `ℤ` | integers | unbounded `i*` |
| `⊥` | false, impossible | `!` |
| `⊤` | true, trivial | `()` |
| `++` | list append | `[a, b].concat()` |
| `inl` / `inr` | left / right case of an "or" | `Either::Left` / `Right` |
| `⦃ ⦄` | instance argument (filled in automatically) | trait bound |
| `{𝓁}` | level parameter | boilerplate |
| `?` | unfinished proof hole: the build tells you what goes here | `todo!()` |
| `x.now` | value behind `&x` | `*x` |
| `x.old` / `x.new` | value behind `&mut x` before / after | — |

<sub>Sources: [docs/GUIDE.md](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/GUIDE.md), [antt/README.md](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/antt/README.md), [README.md](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/README.md)</sub>
