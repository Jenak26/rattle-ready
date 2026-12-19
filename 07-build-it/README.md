# 07 · Build it yourself

> **Goal of this chapter:** know exactly what hardware and time you need, and how to get it without owning a workstation.

## Two very different requirements

There are no prebuilt releases (as of commit `3237c14`), so someone has to **bootstrap the compiler once**. That's the expensive step. After that, using it is far lighter.

| Step | RAM | Time | Disk | Also needs |
|---|---|---|---|---|
| **Bootstrap the compiler** (once) | **32 GiB** | **4 to 6 h on 12 cores** | — | rustup, Bash ≥ 4.4, coreutils ≥ 8.31, network, `../x86-model` |
| Rebuild after editing the compiler | 32 GiB | ~45 min | — | an existing `build/rattle` |
| **Use Rattle** (write and verify programs) | **16 GiB** | first build ~5 min on 12 cores | ~10 GB | x86-64 Linux with AVX2, gcc, Bazelisk as `bazel`, network |
| Full test suite | 32 GiB | ~90 + 45 min on 12 cores | 100 GB | a sandbox (tests run unverified programs) |

```mermaid
flowchart LR
    A["cargo builds AnTT"] --> B["AnTT builds<br/>first compiler"]
    B --> C["compiler rebuilds itself<br/>4 more times"]
    C --> D{"last two builds<br/>byte-identical?"}
    D -->|yes| E["build/rattle ✔"]
```

> [!WARNING]
> Per the official README, a healthy bootstrap **can be silent for an hour**. Don't kill it.

## Bootstrap commands (from the official README)

```bash
git clone --depth 1 https://github.com/anthropics/rattle.git
cd rattle/rattle
(cd ../antt && rustup target add x86_64-unknown-linux-musl)
./bootstrap.sh
# result: build/rattle
```

Then, from `rattle/rattle`:

```bash
echo hello | bazel run //tests/programs/cat     # prove a program that copies its input, then run it
bazel test //tests/runner/stack:stack_test      # run a crate's #[test] functions
```

Use `tmux` so a dropped SSH connection doesn't kill a multi-hour build:

```bash
tmux new -s build
./bootstrap.sh 2>&1 | tee bootstrap.log
# detach: Ctrl+b then d   ·   reattach: tmux attach -t build
```

## Getting a 32 GiB machine for free (students)

| Option | RAM | Cost | Catch |
|---|---|---|---|
| **Azure for Students** | E4s_v5: 4 vCPU, 32 GiB | from the free $100 credit, no card | student vCPU quotas are low, so on 4 cores expect well over the 12-core figure (roughly 3× slower). Exactly 32 GiB, so add a swap file for headroom. **Delete the VM afterwards.** |
| GitHub Codespaces | max 16 GB on many personal accounts | free quota | big enough to *use* Rattle with a prebuilt compiler, too small to bootstrap one |
| Your university's lab or HPC cluster | varies | free | ask: many CS departments have 32 to 64 GB machines |

Adding 16 GiB of swap on Ubuntu (headroom only, the build will slow down if it uses it):

```bash
sudo fallocate -l 16G /swapfile && sudo chmod 600 /swapfile
sudo mkswap /swapfile && sudo swapon /swapfile
free -h
```

> [!TIP]
> **Cheapest path (untested by us):** bootstrap once on a rented 32 GiB VM, then copy the whole checkout, including `build/`, to a 16 GiB x86-64 Linux machine with AVX2 for day-to-day use. The README lists only 16 GiB for *using* Rattle, and the `rattle` binary statically links musl. If you try this, please open an issue with the result.

## Safety notes from the README

- Don't share AnTT's or Bazel's cache with people or jobs you don't trust. A check doesn't defend against hostile build files or forged caches.
- After changing or moving anything in a library, delete old checked files and caches and rebuild (see the stale-cache hole in [05](../05-trust-chain/)).
- Don't edit files while a verification is running.

---

**Back to:** [README](../README.md)

<sub>Sources: [rattle/README.md](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md), [README.md](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/README.md), [docs/THREAT_MODEL.md](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)</sub>
