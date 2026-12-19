<div align="center">

<img src="assets/banner.svg" alt="rattle-ready" width="100%">

# rattle-ready

**Is your Rust ready for Rattle?**

A checker that tells you what stands between your Rust project and Anthropic's verified language,<br/>plus a visual guide to Rattle for people who have never touched a proof assistant.

![unofficial](https://img.shields.io/badge/status-unofficial-informational)
![rattle](https://img.shields.io/badge/rattle-research%20preview-orange)
![pinned](https://img.shields.io/badge/pinned%20to-3237c14-lightgrey)
![license](https://img.shields.io/badge/license-Apache--2.0-blue)

</div>

> [!NOTE]
> This is an independent project. It is not affiliated with or endorsed by Anthropic. Every code sample and compiler message here comes from [`anthropics/rattle`](https://github.com/anthropics/rattle) at commit [`3237c14`](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56) and links back to its source.

## The checker · `rattle-ready`

> [!IMPORTANT]
> **In development.** The checker is being built now. This section describes what it will do.

Point it at a Rust project and get one report:

| Section | What it finds |
|---|---|
| **Blockers** | Features Rattle doesn't support yet: `static mut`, `union`, `repr(packed)`, `asm!`, `include_bytes!`, procedural macros, `build.rs`, and every crates.io dependency (Rattle has no package manager) |
| **Rust-dialect changes** | Code that compiles but behaves differently, e.g. panics abort instead of unwinding |
| **Plain-Rattle cost** | Every operator that becomes a proof obligation, every type that needs `#[derive(Drop)]`, every `unsafe` block that needs a hand-written proof |
| **Verdict** | One line, e.g. `3 blockers · 412 proof obligations` |

Its rules come from Rattle's documentation and are tested against Rattle's own test programs. Each finding links to the guide chapter below that explains it.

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
flowchart LR
    A["your .rt source<br/>+ contracts"] -->|front end<br/><b>TRUSTED</b>| B["MIR<br/>(formal semantics)"]
    B --> C["proof obligations<br/>('goals')"]
    P["your proofs/<br/>(AnTT)"] --> D
    C --> D{"AnTT<br/>checks proofs"}
    D -->|all goals closed| E["verified backend<br/><b>PROVEN</b> to preserve meaning"]
    E --> F["x86-64 Linux<br/>executable bytes"]
    F -.->|"model of x86 + Linux<br/><b>TESTED, not proven</b>"| G["real CPU + kernel"]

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
