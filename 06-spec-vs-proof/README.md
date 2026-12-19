# 06 · Spec bugs vs proof bugs

> **Goal of this chapter:** understand the single most important limit of formal verification, using the bugs found in Rattle within a day of its release.

## What happened

A day after release, compiler developer **Modestas Valauskas** ([modulovalue](https://modulovalue.com/blog/bugs-in-a-verified-parser/)) published three bugs in Rattle's verified parser. Each came with a nearly identical program, a few tokens different, that *is* accepted. As summarized in [a secondary write-up](https://dev.to/shakeelahmed/anthropics-verified-rattle-parser-has-3-bugs-and-the-proof-still-holds-here-is-why-2gb7):

| # | Rejected (valid code) | Accepted (near-identical) | Root cause |
|---|---|---|---|
| 1 | an attribute such as `#[allow(unreachable_patterns)]` before a match arm `'a'` | the same attribute before `1` | the check for stray tokens after the attribute refuses string, char and byte literals |
| 2 | `trait Shown: spec {}` | `trait Shown: spec + Sized {}` | `spec` opens a contract clause, so the parser stops at that word followed by `{` |
| 3 | a target clause after `impl Trait` bounds | — | `for` starts both a higher-ranked bound (`for<'a> ...`) and a target clause, and the parser always reads it as a bound |

**All three reject valid code. None accepts invalid code.** Nothing unsound gets through.

## So was the proof wrong?

No. Rattle's own [`compiler/syntax/README.md`](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/compiler/syntax/README.md) says the parser "is proved to agree with the grammar in `specs/Grammar.antt`". In plain words:

> *The parser does what the grammar spec says.*

That's still true. (The same README is careful about scope too: some things, such as which error gets reported, are only tested, not proved.) The **spec** is wrong in three places: it describes a language slightly different from what its authors meant.

```mermaid
flowchart LR
    I["💭 What the authors<br/>MEANT"] -.->|"❌ human gap<br/>(not checkable)"| S["📜 What the spec<br/>SAYS"]
    S ==>|"✅ proof<br/>(machine-checked)"| C["⚙️ What the code<br/>DOES"]
    style I fill:#7c2d12,color:#fff
    style S fill:#1e3a8a,color:#fff
    style C fill:#065f46,color:#fff
```

A proof closes the gap between **spec and code**. Nothing machine-checkable closes the gap between **intent and spec**. Only a human reading the spec can.

## Why this matters for Rattle specifically

Rattle's pitch is that you can trust a program **without reading its proofs**. The flip side is in the same document: **you still need to review the contracts and specifications.** The threat model even lists *misleading contracts* as a known hole:

```rust
// looks like "matches Some(LIMIT)"
// actually binds a NEW variable called LIMIT and matches ANY Some
Some LIMIT
```

So in a world where LLMs write the code *and* the proofs, the human's job shrinks to reading specs, but that job never reaches zero.

## A useful mental model

| Bug lives in... | Who catches it | Example |
|---|---|---|
| the **code** | the proof checker, automatically | `max` returning the smaller value: the `returns` goal fails |
| the **proof** | the proof checker, automatically | a proof that skips a branch: AnTT rejects it |
| the **spec** | **only humans** (or tests against intent) | the 3 parser bugs above |
| the **trusted base** | audits, fuzzing, differential testing | front-end miscompilations ([05](../05-trust-chain/)) |

## The direction of failure matters

Notice that the parser bugs all fail **closed**: they reject good programs, which is annoying. A spec bug that failed **open** (accepting bad programs) would be dangerous. The bugs found so far are the annoying kind. That's a property of these particular bugs, not a guarantee about future ones.

---

**Next:** [07 · Build it yourself](../07-build-it/)

<sub>Sources: [modulovalue.com · Bugs in a verified parser](https://modulovalue.com/blog/bugs-in-a-verified-parser/) (primary), [dev.to write-up](https://dev.to/shakeelahmed/anthropics-verified-rattle-parser-has-3-bugs-and-the-proof-still-holds-here-is-why-2gb7) (secondary), [docs/THREAT_MODEL.md](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)</sub>
