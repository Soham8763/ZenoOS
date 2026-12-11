# ADR-0001 — Separation of Zeno Core and ZenoOS Kernel Architecture

- **Status:** ACCEPTED
- **Date:** 2026-11-17
- **Decision owners/reviewers:** Project Owner & AI System Architect
- **Requirements affected:** ZR-001, ZR-005, ZR-PLAT-001, ZENO-ARCH-002, ZENO-OS-009
- **Related documents:** [docs/zeno/00_MASTER_VISION.md](../docs/zeno/00_MASTER_VISION.md), [docs/zeno/02_ZENO_CORE_ARCHITECTURE.md](../docs/zeno/02_ZENO_CORE_ARCHITECTURE.md), [docs/zeno/09_ZENOOS_INTEGRATION.md](../docs/zeno/09_ZENOOS_INTEGRATION.md)

## Context

Zeno is defined as a persistent, voice-first digital intelligence across multiple platforms. ZenoOS is a bare-metal, 64-bit `#![no_std]` operating system targeting x86_64.

Coupling the development of high-level AI orchestration, conversation management, model routing, and multi-platform adapters directly into the ZenoOS kernel repository or build tree introduces severe architectural and delivery bottlenecks:

1. The kernel operates in a `#![no_std]` environment without standard library features (`std::net`, threading, asynchronous runtimes, dynamic linkers).
2. Zeno must run on host operating systems (macOS, Linux, Windows, Android, iOS) long before ZenoOS matures into a general-purpose desktop/server environment.
3. Prematurely creating multiple Git repositories or placeholder crates before the architecture and OS primitives stabilize creates organizational friction and premature fragmentation.

## Decision drivers

- Strict enforcement of the invariant: **No AI inference, natural-language reasoning, or prompt processing inside Ring 0**.
- Enabling rapid development of Zeno's intelligence on host platforms (macOS first).
- Ensuring ZenoOS develops as a robust, memory-safe operating system focused on foundational primitives.
- "No Hadbadi" engineering philosophy: Avoid premature repository creation while maintaining clean modular boundaries.

## Options considered

### Option A — Monolithic Kernel/Userspace In-Tree Implementation

- Benefits: Single Git repository, unified build scripts.
- Costs/risks: Couples `no_std` kernel toolchain to complex userspace dependencies; risks leaking unvalidated AI logic into kernel code; delays testing Zeno on macOS.
- Operational impact: Blurs Ring 0 and Ring 3 boundaries.

### Option B — Immediate Multi-Repo Fragmentation (`ZenoOS`, `ZenoCore`, `ZenoShared`)

- Benefits: Total isolation of codebases from day one.
- Costs/risks: High maintenance overhead of synchronizing contracts, managing multiple unproven repos, and creating empty placeholder crates prematurely.

### Option C — Independent Architecture with Coordinated Two-Track Execution (Selected)

- Benefits: Zeno Core is architected as an independent, portable Rust project. Core logic relies on pure domain interfaces and adapters. Initial shared protocol schemas are designed within Zeno Core documentation before extracting external crates. ZenoOS focuses strictly on completing OS phases (Phase 3 next).
- Costs/risks: Requires discipline to maintain stable interface specifications between tracks.

## Decision

1. **Zeno Core will be engineered in Rust** as an independent, portable software project, separate from the ZenoOS kernel crate and its `#![no_std]` compilation target.
2. When code implementation for Zeno Core begins, it will reside in a dedicated repository (`ZenoCore`).
3. **No empty repositories or placeholder directories will be created immediately.** Zeno Core will be designed through formal specifications while ZenoOS completes its OS phases.
4. Zeno Core's domain and orchestration layers must remain completely platform-independent, interacting with host operating systems exclusively through versioned platform adapters.
5. Shared protocol definitions will initially be designed within Zeno Core before extracting any standalone `ZenoShared` repository.

## Consequences

### Positive

- Kernel developers and AI engineers can work with appropriate toolchains (`no_std` on bare metal vs. `std`/async on host OS).
- Zeno intelligence can be tested, exercised, and iterated on macOS with full audio and local LLM tools immediately.
- Kernel panic paths remain 100% deterministic and unaffected by AI runtime failures.

### Negative / trade-offs

- Requires maintaining explicit serialization and message ABI specifications for the future day when `zenod` executes on ZenoOS.

### Security and privacy consequences

- Guarantees kernel memory cannot be directly accessed or corrupted by model hallucinations or runtime panics in Zeno Core.

## Verification plan

- Verify that `ZenoOS` builds with zero dependencies on `ZenoCore` or LLM libraries.
- Contract test suites for Zeno Core platform adapters on macOS and Linux.
- Formal ABI validation before `zenod` deployment on ZenoOS in OS Phase 6.


## Review note (2026-12-11)

Reviewed by Claude on the owner's delegation ("do it yourself"). This is the same agent that wrote the surrounding code, not an independent review; status stays ACCEPTED as recorded by the owner on 2026-11-17, and the owner may overrule any note below.

- Sound. No change to the decision.
- Stale wording: Option C says "Phase 3 next"; Phase 3 is now implemented (see `memory.md`). Historical text left as written.
- Verification item "ZenoOS builds with zero dependencies on ZenoCore or LLM libraries" holds today (only `limine`-protocol code and `kcore`); worth a CI check later.
