# 03 · Contracts, line by line

> **Goal of this chapter:** read one real verified crate end to end, covering its code, spec and proof, and understand every symbol.

We use `max` from [`tests/programs/separate/a`](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/tests/programs/separate/a), the same example the official guide uses.

## The crate's layout

```
a/
├── BUILD.bazel        rattle_library(name = "a")
├── src/lib.rt         code + contracts
├── specs/Lib.antt     what "correct" means (math)
└── proofs/Lib.antt    why the code meets it
```

To trust a crate you only read `src/` contracts, `specs/` and `BUILD.bazel`. AnTT checks `proofs/` for you.

## Step 1 · The code and its contract

```rust
#[inline]
#[total]                                   // ① never panics, always terminates
pub fn max(x: u8, y: u8) -> u8
    ensures { result ≡ specs.larger x y }  // ② the promise
{
    if x < y { y } else { x }              // ③ ordinary code
}
```

| Mark | Meaning |
|---|---|
| ① `#[total]` | doesn't panic, and terminates if no thread is starved. Total code does no IO. |
| ② `ensures { ... }` | an **AnTT proposition**. It never runs. `result` is the return value. |
| `≡` | equality |
| `specs.larger x y` | AnTT applies functions without parentheses: this is `specs::larger(x, y)` |
| ③ | nothing special: the proof deals with it |

Inside a clause, a `u8` is a **natural number** (`ℕ`) and a `Vec` is a **list**. Clauses describe math values, not bits.

## Step 2 · The spec

```haskell
from Prim.Native.Nat use ℕ
from native.Bool use ltb
from std.Bool use cond

abbrev pub larger : ℕ → ℕ → ℕ
larger x y = cond (ltb x y) y x
```

```mermaid
flowchart LR
    s1["larger : ℕ → ℕ → ℕ"] --> s2["takes two naturals,<br/>returns one"]
    s3["cond (ltb x y) y x"] --> s4["if x < y { y } else { x }"]
    s5["abbrev"] --> s6["proofs may see through<br/>the name to its definition"]
```

Note the spec looks almost identical to the code. That's normal for a tiny function. For something like the verified zlib decompressor in `examples/`, a simple statement of what the output should be and a fast, optimized implementation look nothing alike. The gap between the two is what the proof bridges.

## Step 3 · The goals

The compiler does all the memory reasoning itself and leaves **one goal** for `max`: show that the return value satisfies `ensures`. It generates a record type `needs.max-needs` with one field per goal. Here that's just `returns`.

```mermaid
flowchart TB
    F["fn max"] --> G["needs.max-needs"]
    G --> R["field: returns<br/>'result ≡ larger x y'"]
    R --> K["known facts you can use:<br/>known.if-x-y.branch<br/>(which way the if went)"]
```

## Step 4 · The proof

```haskell
from RattleGenerated.Prelude use ThisTarget
mod proofs ⦃this_target : ThisTarget⦄ where      -- boilerplate

use Rattle.a.crate.needs as needs                -- 'a' = crate name
from std.Logic use inl, inr

pub max {𝓁} : needs.max-needs {𝓁}
max = record {
  returns = λ known.                             -- closure over known facts
    elim known.if-x-y.branch [                   -- like `match` on the if
      inl way ↦ grind_qf                         -- branch 1: x < y
    | inr way ↦ grind_qf                         -- branch 2: x ≥ y
    ]
}
```

| Piece | Rust analogy |
|---|---|
| `record { returns = ... }` | filling in a struct, one field per goal |
| `λ known. ...` | a closure `\|known\| ...` |
| `elim ... [ inl ↦ ... \| inr ↦ ... ]` | `match` with two arms (`inl`/`inr` = left/right of an "or") |
| `grind_qf` | a **tactic**: searches for the proof using equalities and arithmetic |
| `{𝓁}` | a level parameter that every proof passes along (boilerplate) |

**The punchline:** in each branch the fact is trivial (if `x < y` then `y` is the larger one), and `grind_qf` finds it automatically. Most proofs for safe code look like this: split on branches, call a tactic.

> [!TIP]
> You can set a **default tactic** in `proofs/Lib.antt` that tries every goal you haven't proven by hand:
> ```haskell
> pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic
> ```

## References: `.now`, `.old`, `.new`

Contracts need to talk about change:

| Reference | In a clause |
|---|---|
| `x: &T` | `x.now`, the value it points to |
| `x: &mut T` | `x.old` before the call, `x.new` when the borrow ends |

```rust
pub fn push(&mut self, value: T)
    ensures { self.new ≡ self.old ++ [ value ] }   // new list = old list + [value]
```

## Invariants: facts that live inside a type

```rust
#[derive(Drop)]
pub struct Even {
    n: u8,
    ghost even: { n % 2 ≡ 0 },   // exists only in proofs, costs 0 bytes
}
```

Any code that **creates or modifies** an `Even` must prove `n % 2 ≡ 0`. Any code that **has** one may assume it. Chapter [04](../04-break-it/) shows the error when a write breaks an invariant.

## Every contract clause at a glance

| Syntax | Meaning |
|---|---|
| *(no contract)* | no undefined behavior, no IO except through arguments or a static. May panic or loop forever. |
| `requires { P }` | every verified caller must prove `P`. **Not checked at runtime.** |
| `ensures { Q }` | `Q` holds if the function returns |
| `#[never_panics]` | doesn't panic |
| `#[total]` | doesn't panic **and** terminates (so no IO) |
| `#[unconfined]` | may exit and do any IO (`println!`) |
| `prove! { P }` | inside a body: state a fact once, later goals use it as `known.prove` |

Contracts can describe IO too. In [`tests/programs/cat`](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/tests/programs/cat/src/main.rt), the clauses talk about `io.log`, the record of system calls the program makes, and about how it exits:

```rust
#[never_panics]
fn main() -> u8
    always io { specs.Own specs.Copying io.log }
    ensures io { specs.Exits result (specs.all_calls io.log) }
```

## Symbol cheat sheet

| Symbol | Read as |
|---|---|
| `≡` | equals |
| `×` | and |
| `⊎` | or |
| `→` | implies / function type |
| `λ x. e` | closure `\|x\| e` |
| `ℕ` / `ℤ` | natural numbers / integers |
| `⊥` / `⊤` | false / true |
| `++` | list append |

Full list in the [Glossary](../GLOSSARY.md).

---

**Next:** [04 · Break it](../04-break-it/)

<sub>Sources: [tests/programs/separate/a](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/tests/programs/separate/a), [docs/GUIDE.md](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/GUIDE.md), [tests/programs/cat](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/tests/programs/cat/src/main.rt)</sub>
