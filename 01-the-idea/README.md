# 01 · The idea

> **Goal of this chapter:** understand four words: **spec**, **contract**, **goal** and **proof**. Everything else in Rattle builds on them.

## Tests vs proofs

A test checks **some** inputs. A proof covers **all** of them.

```mermaid
flowchart TB
    subgraph T["Testing"]
        t1["max(3, 7) == 7 ✔"]
        t2["max(9, 2) == 9 ✔"]
        t3["max(0, 0) == 0 ✔"]
        t4["... 65,533 other u8 pairs<br/>never tried"]
    end
    subgraph V["Verification"]
        v1["for EVERY x, y in u8:<br/>max(x, y) == larger(x, y)"]
        v2["AnTT checks the proof once,<br/>covering all 65,536 pairs"]
        v1 --> v2
    end
    style t4 fill:#7f1d1d,color:#fff
    style v2 fill:#065f46,color:#fff
```

For `u8` you *could* test every input. For a `Vec`, a parser or a compressor you can't. That's where proofs pay off.

## The four words

| Word | Plain meaning | Where it lives in a Rattle crate |
|---|---|---|
| **Spec** | Math definitions that describe what "correct" means | `specs/*.antt` |
| **Contract** | A promise on a function: what it needs (`requires`) and what it guarantees (`ensures`) | next to the function, in `src/*.rt` |
| **Goal** | A fact the compiler can't see by itself and needs you to prove | printed by the build |
| **Proof** | Your answer to each goal, checked by AnTT | `proofs/*.antt` |

## How they fit together

```mermaid
sequenceDiagram
    participant You
    participant Compiler as Rattle compiler
    participant AnTT
    You->>Compiler: code + contract (ensures result ≡ larger x y)
    Compiler->>Compiler: handles memory reasoning itself
    Compiler-->>You: "1 open goal: returns" (+ what is known at that point)
    You->>AnTT: proof in proofs/Lib.antt
    AnTT-->>Compiler: proof checks ✔
    Compiler-->>You: build passes silently
```

Two details from the official guide that surprise people:

1. **A passing build prints nothing about proofs.** The only exception is axioms, which it always lists.
2. **You don't have to finish proofs in one go.** Write `?` anywhere in a proof and the build prints what's still needed there, similar to a typed hole.

## Why a proof assistant at all?

Contracts are written in **AnTT**, a dependent type theory. "Dependent" means types can mention values:

```
index < length self.now
```

That line is a *type* (a proposition), and a proof of it is a *value* of that type. This is the Curry-Howard idea: **propositions are types and proofs are programs**. You don't need the theory to follow this guide. Just remember:

> Proving a function = filling in a struct whose fields are the goals.

That sentence is close to the official guide's wording, and chapter [03](../03-contracts/) shows it literally.

## Why Anthropic built this

The README's stated motivation is that formal verification is a critical technology for writing correct, secure software **when LLMs write most code**. The idea is that a checker doesn't need to trust whoever wrote the proof. The threat model says Rattle is designed so you can trust a program **without reading its proofs, even if their author is careless or looking for a shortcut**. Proofs can't contain holes or add their own axioms.

You still have to read the **contracts and specs**. That's the human's job, and chapter [06](../06-spec-vs-proof/) shows why it matters.

---

**Next:** [02 · Rust → Rattle](../02-rust-to-rattle/)

<sub>Sources: [README.md](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/README.md), [docs/GUIDE.md](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/GUIDE.md), [docs/THREAT_MODEL.md](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)</sub>
