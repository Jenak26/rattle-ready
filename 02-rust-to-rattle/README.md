# 02 · Rust → Rattle

> **Goal of this chapter:** if you know Rust, learn exactly where Rattle differs. The ownership model (one owner, `&` for many readers, `&mut` for one writer) is the same. The differences are below.

## Two dialects, one compiler

```mermaid
flowchart LR
    RS[".rs file<br/>or #![dialect(Rust)]"] -->|"desugared<br/>(trusted)"| R["plain Rattle"]
    RT[".rt file<br/>plain Rattle"] --> R
    R --> M["MIR → proofs → verified backend"]
    style RS fill:#b45309,color:#fff
    style RT fill:#7c3aed,color:#fff
```

| | **Rust dialect** | **Plain Rattle** |
|---|---|---|
| Overflow, bad index, divide by zero | panics at runtime (Rust-like) | **compile-time proof obligation**, no runtime check |
| Contracts and ghost code | not allowed in `.rs` files | yes |
| Dropping values | every type drops implicitly | types are **linear** unless they implement `Drop` |
| What you get for free | a memory-safety proof, no contracts needed | memory safety **plus** whatever your contracts state |
| Floats | may be NaN | arithmetic must be proven not to produce NaN |

**Start here:** take an ordinary Rust program, put `#![dialect(Rust)]` at the top, and Rattle proves it memory safe with zero proof effort. The repo has 26 such programs in [`tests/first_programs/`](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/tests/first_programs) (a bank, Game of Life, a maze solver, an RPN calculator...). Each one's only edit is that first line.

> [!IMPORTANT]
> "Memory safe" is all the Rust dialect gives you. Six of those 26 programs still **end in a panic**, and their verdicts are valid. A verdict with no contract says the program is safe, not that it does anything useful.

## Operators become proof obligations

In plain Rattle nothing is checked at runtime. Each operator instead adds a goal you must prove:

| You write | You must prove |
|---|---|
| `a + b`, `a - b`, `a * b`, `-a` | it doesn't overflow |
| `a / b`, `a % b` | `b ≠ 0` and the quotient doesn't overflow |
| `a << n`, `a >> n` | `0 ≤ n < bits(a)` |
| `a[i]` | `i` is in bounds |
| `&a[i..j]` | the range is in bounds (and on char boundaries for strings) |
| `n as u8` | the number fits |
| `f32`/`f64` arithmetic | the result isn't NaN |

Want wrapping? Use `wrapping_add` and friends, as in Rust.

```mermaid
flowchart LR
    subgraph Rust
        r1["a[i]"] --> r2{"i < len?<br/>(runtime)"}
        r2 -->|no| r3["panic"]
        r2 -->|yes| r4["read"]
    end
    subgraph Rattle
        q1["a[i]"] --> q2["goal: i < len<br/>(compile time)"]
        q2 --> q4["read, no check"]
    end
    style r3 fill:#7f1d1d,color:#fff
    style q2 fill:#7c3aed,color:#fff
```

## Types are linear by default

This is the biggest change for Rust developers.

| Kind | Going out of scope | Copying |
|---|---|---|
| **Linear** (default) | **compile error**: must be consumed exactly once | no |
| `Drop` (Rust's normal behaviour) | dropped, destructor may run | no |
| `Copy` | fine | yes, via `memcpy` |

```rust
#[derive(Drop)]   // opt back into Rust-like behaviour
struct Pause {
    is_over: bool,
}
```

Generic code is linear too: a function that drops a `T` needs a `T: Drop` bound. You can consume a linear value with a pattern that names all of its fields. Chapter [04](../04-break-it/) shows the real errors you get when you leak one.

> Linearity doesn't rule out leaks completely. Safe code can still park a value in a static or an `Rc` cycle.

## Everything else that changes

| Topic | Rust | Rattle |
|---|---|---|
| Panics | unwind (by default) | **abort** with `SIGILL`, no destructors run |
| Stack overflow | aborts with a "stack overflow" message | silently killed with `SIGTRAP` |
| Generics | always monomorphized | monomorphization is *optional*: one compiled copy may receive sizes at runtime (like Swift). Verified once for all types. |
| `str`, `[T]`, `dyn Trait` | unsized types | **not types**: `&[T]`, `Box<dyn Trait>` are two-word library structs |
| `Mutex` | may deadlock | plain one may too, but `Mutex<T, Leveled>` + a proof rules deadlock out |
| `lock()` / `join()` | return `Result` | no `unwrap()` needed |
| Pinning | library `Pin<&mut T>` | language-level `&pin mut T` |
| Trait impls | one per type | **named impls**, e.g. `impl Ord for Point as ByX` |
| Hand-written `PartialEq`/`Ord` | trusted to be lawful | must **prove** it's lawful (e.g. transitive) |
| Closures | no contracts | have contracts: calling an `F: Fn(u8)` means proving its `requires` |
| `unsafe` | you promise | you **prove** (separation logic, by hand) |
| Inline assembly | `asm!` | `asm fn`, verified against its contract |

## What's missing (as of this commit)

No `static mut`, `union`, `repr(packed)`, `asm!`, `core::arch`, `include_bytes!`, procedural macros, build scripts or package manager. The standard library is proven **safe** in nearly every module, but most of it has no **functional** contracts yet. FFI contracts are taken as axioms.

---

**Next:** [03 · Contracts, line by line](../03-contracts/)

<sub>Sources: [docs/GUIDE.md](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/GUIDE.md), [tests/dialect/README.md](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/tests/dialect/README.md), [tests/first_programs/README.md](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/tests/first_programs/README.md)</sub>
