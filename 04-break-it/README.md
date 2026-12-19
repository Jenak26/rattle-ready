# 04 · Break it

> **Goal of this chapter:** see what Rattle actually says when you get something wrong.

> [!NOTE]
> **Where this output comes from.** Rattle's repo checks in the exact compiler output for its failing tests: 375 `.stderr` files, compared on every test run. Everything in Part A is copied **verbatim** from those files, so this is the real compiler talking, not a reconstruction. Part B shows the phrases Anthropic's prover tests assert appear in the printed goals.

---

## Part A · Real compiler errors

### A1 · You can't just leak a linear value

Types are linear unless they implement `Drop` (see [02](../02-rust-to-rattle/#types-are-linear-by-default)). Every escape hatch Rust offers for "just forget about it" is closed:

```rust
struct Linear(u8);

fn boxed(it: Linear) { let _ = Box::leak(Box::new(it)); }
fn raw(it: Linear) { let _ = Box::into_raw(Box::new(it)); }
fn listed(all: Vec<Linear>) { let _ = all.leak(); }
fn parts(all: Vec<Linear>) { let _ = all.into_parts(); }
```

```text
error: `Linear` doesn't implement `Drop`
 --> leaks.rt:6:32
  |
6 | fn boxed(it: Linear) { let _ = Box::leak(Box::new(it)); }
  |                                ^^^^^^^^^^^^^^^^^^^^^^^

error: `Linear` doesn't implement `Drop`
 --> leaks.rt:7:30
  |
7 | fn raw(it: Linear) { let _ = Box::into_raw(Box::new(it)); }
  |                              ^^^^^^^^^^^^^^^^^^^^^^^^^^^

error: `Linear` doesn't implement `Drop`
 --> leaks.rt:8:43
  |
8 | fn listed(all: Vec<Linear>) { let _ = all.leak(); }
  |                                           ^^^^

error: this needs an `unsafe` block
 --> leaks.rt:9:38
  |
9 | fn parts(all: Vec<Linear>) { let _ = all.into_parts(); }
  |                                      ^^^^^^^^^^^^^^^^

found 4 errors
```

**Why it matters:** in Rust, `Box::leak` is safe. In Rattle a linear value is a promise that someone will consume it exactly once, so leaking it is a type error. Splitting a `Vec` into raw parts needs `unsafe`, which means a hand-written proof.

<sub>[source](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/tests/programs/linear/leaks.rt) · [expected output](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/tests/programs/linear/leaks.stderr)</sub>

---

### A2 · Closing stdout is `unsafe`

```rust
use std::os::linux;

fn closes_or_replaces() {
    linux::close(1);
    linux::dup2(2, 1);
    linux::dup3(2, 1, 0);
}

fn only_adds() {
    linux::dup(1);      // ← no error here
}
```

```text
error: this needs an `unsafe` block
 --> descriptors.rt:7:5
  |
7 |     linux::close(1);
  |     ^^^^^^^^^^^^^^^

error: this needs an `unsafe` block
 --> descriptors.rt:8:5
  |
8 |     linux::dup2(2, 1);
  |     ^^^^^^^^^^^^^^^^^

error: this needs an `unsafe` block
 --> descriptors.rt:9:5
  |
9 |     linux::dup3(2, 1, 0);
  |     ^^^^^^^^^^^^^^^^^^^^

found 3 errors
```

**Why it matters:** look at what *didn't* error. `dup` only **adds** a file descriptor, so it's safe. `close`, `dup2` and `dup3` can **close or replace** an existing one. Our reading: the threat model assumes that file descriptors 0, 1 and 2 are open at startup, and the runtime relies on its descriptors, so taking one away is the kind of thing that has to be justified in a proof.

<sub>[source](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/tests/errors/operations/descriptors.rt) · [expected output](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/tests/errors/operations/descriptors.stderr)</sub>

---

### A3 · `.rs` files can't carry contracts

```rust
// in a file named rs_contracts.rs
fn with_a_clause(a: u8) -> u8 requires { a < 9 } { a }

struct Fielded { ghost kept: { ℕ } }
```

```text
error: a `.rs` file can't have a contract or ghost code; rename it to `.rt` and add `#![dialect(Rust)]`
 --> rs_contracts.rs:6:31
  |
6 | fn with_a_clause(a: u8) -> u8 requires { a < 9 } { a }
  |                               ^^^^^^^^^^^^^^^^^^

error: a `.rs` file can't have a contract or ghost code; rename it to `.rt` and add `#![dialect(Rust)]`
 --> rs_contracts.rs:8:18
  |
8 | struct Fielded { ghost kept: { ℕ } }
  |                  ^^^^^^^^^^^^^^^^^
```

<sub>First 2 of the file's 10 errors shown. The rest repeat the same message for ghost members, closures, `prove!` and other clauses.</sub>

**Why it matters:** `.rs` is the on-ramp (plain Rust, safety proof for free). The moment you want to promise something, you move to `.rt`. The error tells you exactly how.

<sub>[source](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/tests/errors/dialect/rs_contracts.rs) · [expected output](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/tests/errors/dialect/rs_contracts.stderr)</sub>

---

### A4 · A type that is `Copy` only at `'static`

```rust
/// It is `Copy` at `'static`, and linear at any other lifetime.
struct Lent<'a>(&'a u8);

impl Clone for Lent<'static> { fn clone(&self) -> Self { *self } }
impl Copy for Lent<'static> {}

fn lent_a_local() {
    let local = 1;
    let _lent = Lent(&local);
}
```

```text
error: a borrowed value doesn't live long enough
  --> lent.rt:18:1
   |
18 | }
   | ^
note: the borrow is at lent.rt:17:22
   |
17 |     let _lent = Lent(&local);
   |                      ^^^^^^

found 1 error
```

**Why it matters:** `Lent` doesn't implement `Drop`, so the only way `_lent` may go out of scope at `}` is by being `Copy`, and that's only true when the borrow is `'static`. The compiler therefore asks `&local` to live forever, and the error lands on the closing brace. Rust would accept this code.

<sub>[source](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/tests/programs/linear/lent.rt) · [expected output](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/tests/programs/linear/lent.stderr)</sub>

---

## Part B · When a proof can't be closed

These come from [`tests/prover/printing.sh`](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/tests/prover/printing.sh), which feeds small programs to the prover and **checks that each listed phrase appears** in the printed goals. You see exact phrases, not the full printout. The full printout needs a local build (see [07](../07-build-it/)).

### B1 · A false promise, one goal per branch

```rust
fn f(a: bool, b: bool, c: bool) -> u8
    ensures { result ≡ 2 }                  // ← a lie: it returns 0 or 1
{
    if a && b && c { 0 } else { 1 }
}
```

The printed goal must contain:

```text
| inl way
| inr (inl way)
| inr (inr way)
as in the way before, through if-a
```

**What you're seeing:** `a && b && c` short-circuits into three paths through the code. The prover splits the goal into one case per path (`inl` = left, `inr` = right, nested) and shares facts between them ("as in the way before"). No proof exists, because no path returns 2.

```mermaid
flowchart TD
    A{"a?"} -->|false| W1["→ returns 1"]
    A -->|true| B{"b?"}
    B -->|false| W2["→ returns 1"]
    B -->|true| C{"c?"}
    C -->|false| W3["→ returns 1"]
    C -->|true| W4["→ returns 0"]
    W1 & W2 & W3 & W4 --> X["goal: result ≡ 2<br/>❌ unprovable on every path"]
    style X fill:#7f1d1d,color:#fff
```

### B2 · `usize` might be 32 bits

```rust
fn f(a: u32) -> usize { a as usize + 1 }
```

The printed goal must contain:

```text
a `usize` may have 32 bits here
```

**What you're seeing:** if `usize` were 32 bits, `u32::MAX as usize + 1` would overflow. Unless the crate says `#![targets("x86_64-linux")]`, Rattle won't assume a 64-bit `usize`.

### B3 · A write that breaks an invariant

```rust
struct Pair { a: u8, b: u8, ghost ordered: { a ≤ b }, ghost small: { b < 9 } }
enum Step { Up { by: u8, ghost rises: { 0 < by } }, Down { by: u8, ghost gentle: { by < 3 } } }

fn f(pair: &mut Pair) { pair.a = 5 }      // is a ≤ b still true? unknown
fn g() -> Step { Step::Down { by: 3 } }    // by < 3 is false
```

The printed goals must contain:

```text
the invariant of `Pair` is ⟦ordered : a ≤ b; small : b < 9⟧
the invariant of `Step` is ⟦gentle : by < 3⟧
```

**What you're seeing:** writing to `pair.a` means re-proving the whole invariant of `Pair`. Building `Step::Down` checks only **that variant's** ghost field (`gentle`), not `rises` from `Up`. And `3 < 3` is false, so `g` can never be proven.

---

## Try it yourself (needs a build)

Once you have a compiler ([07](../07-build-it/)), take any example above, fix it, and confirm the build becomes silent. Then break a *correct* program: change `max`'s body to `if x < y { x } else { y }` and watch its `returns` goal fail.

---

**Next:** [05 · The trust chain](../05-trust-chain/)
