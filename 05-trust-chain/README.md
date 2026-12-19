# 05 · The trust chain

> **Goal of this chapter:** know exactly what a verified Rattle build guarantees, what you still have to trust, and where Anthropic says the known holes are.

## The guarantee

Assuming the trusted base is correct, **every run** of a verified executable:

1. has **no undefined behavior**, for any input and any thread schedule
2. meets `main`'s contract, including never panicking if the contract says so
3. **terminates** if `main` is total, no thread is starved and Linux answers the runtime's calls

And what it does **not** promise:

- that it won't run out of stack, heap or threads (a stack overflow at any call is allowed, so a program that overflows immediately "satisfies" any contract)
- anything about time, memory usage or side channels
- anything about what ends up on disk (IO contracts describe **system calls**)
- anything at all for builds made without proofs (`--unproved`)

## Proven vs trusted

```mermaid
flowchart LR
    subgraph TRUSTED["🟧 TRUSTED (assumed correct)"]
        direction TB
        FE["Front end<br/>source → MIR, reading contracts"]
        ANTT["AnTT kernel, elaborator, cache<br/><i>no person has read the kernel line by line</i>"]
        DEF["Definitions: MIR semantics,<br/>program logic, theorem statements,<br/>std library contracts"]
        MODEL["x86 + Linux model<br/><i>tested, not proven</i>"]
        BIN["the rattle executable itself,<br/>its bootstrap, AnTT + musl it links"]
        BUILD["Bazel, build rules, caches, SHA-256"]
        DRV["Driver: invokes AnTT,<br/>writes the executable"]
        FE ~~~ ANTT ~~~ DEF ~~~ MODEL
        BIN ~~~ BUILD ~~~ DRV
    end
    subgraph SAFE["🟩 NOT TRUSTED"]
        direction TB
        BE["PROVEN · Backend: MIR → x86 bytes<br/>preserves the program's meaning"]
        BC["CHECKED · Borrow checker<br/>(AnTT checks its output)"]
        PG["CHECKED · Proof generator<br/>(AnTT checks its output)"]
        BE ~~~ BC ~~~ PG
    end
    style TRUSTED fill:#451a03,color:#fff
    style SAFE fill:#052e16,color:#fff
```

Two things here are often misread:

- **The borrow checker is not trusted.** If it makes a mistake, AnTT rejects the resulting proof. That's the point of checking outputs instead of trusting tools.
- **The backend's *source* is verified, but the binary you run is not.** `rattle` statically links AnTT and musl and is built without checking proofs. To avoid trusting it to check its own backend, Anthropic **rechecks** those proofs with AnTT alone.

## Where the proof stops

```mermaid
flowchart LR
    S["Rattle source"] -->|"🟧 front end"| M["MIR"]
    M -->|"🟩 verified backend"| X["x86 bytes"]
    X -->|"🟧 model"| R["real CPU + kernel"]
    style M fill:#065f46,color:#fff
    style X fill:#065f46,color:#fff
```

The proofs are about **MIR**, so a front-end bug means you verified **the wrong program**. The threat model says the front end **silently miscompiles some programs**, for example by picking a different method than you'd expect, and those programs can still verify, because the proof describes the MIR the front end produced.

At the other end, the machine assumptions include: an x86-64-v3 processor the model covers, a kernel that behaves as Linux 6.18 intends, no debugger attached, the program never opening its own memory via `/proc`, and file descriptors 0, 1 and 2 open at startup. **Nothing checks these at runtime.**

## Foreign code voids everything

Each foreign function's contract becomes an **axiom**, and **one false axiom voids every guarantee, including memory safety**. Programs with foreign code are verified only down to MIR. A verified build prints all axioms and writes them to `NAME.verdict.axioms`. Read them.

## Known holes (from Anthropic's own list)

| Hole | In one line |
|---|---|
| Stale AnTT caches | AnTT has accepted false statements because of stale files. Anthropic used an earlier fault like this to verify a false contract by hand. |
| Custom axioms in AnTT | An axiom whose parts AnTT infers can change meaning with build order. They verified a false contract this way, **including under Bazel**. |
| Editing during a build | Save a file mid-verification and the result may describe the old text |
| Misleading contracts | A contract can say less than it appears to, e.g. `Some LIMIT` in a pattern binds a **new variable** and matches any `Some` |
| Unlinked libraries | A library that builds can still have a false contract. Rely on contracts only from a verified program. |

## How it's been tested

Anthropic compared the front end against an independent compiler, fuzzed the backend against the MIR interpreter, and had AI agents attack and audit most of the `rattle/` folder. The audit (which didn't cover AnTT or the machine model) found **no miscompilations in the verified backend** for programs without foreign code, but **dozens of bugs** in the front end, foreign-code support and contracts. In their words, you should expect more.

> [!TIP]
> This is the strongest argument for the design: the **verified** part survived the audit, and the bugs clustered in the **trusted** parts. That's what you'd predict if verification works.

---

**Next:** [06 · Spec bugs vs proof bugs](../06-spec-vs-proof/)

<sub>Sources: [docs/THREAT_MODEL.md](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md), [README.md](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/README.md), [rattle/README.md](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md)</sub>
