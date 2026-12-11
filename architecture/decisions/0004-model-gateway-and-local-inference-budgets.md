# ADR-0004 — Model Gateway Architecture and Development Resource Budgets

- **Status:** ACCEPTED
- **Date:** 2026-11-17
- **Decision owners/reviewers:** Project Owner & AI System Architect
- **Requirements affected:** ZR-005, ZR-007, ZENO-ARCH-002, ZENO-ROADMAP-010
- **Related documents:** [docs/zeno/02_ZENO_CORE_ARCHITECTURE.md](../docs/zeno/02_ZENO_CORE_ARCHITECTURE.md), [docs/zeno/05_AUTONOMY_AND_DECISION_ENGINE.md](../docs/zeno/05_AUTONOMY_AND_DECISION_ENGINE.md)

## Context

Zeno Core relies on language, vision, and speech models for intent parsing, contextual understanding, and candidate plan formulation.

The primary development hardware is an Apple Silicon M2 MacBook Air with **8 GB of unified memory**. Running general-purpose 7B+ parameter models locally (which consume 4.5–6.0 GB RAM when quantized) while running development IDEs, Cargo compilation, QEMU emulators, and host services induces severe memory pressure and OS swap thrashing.

However, artificial hard-coded model limitations in Zeno Core would compromise the long-term vision of a capable intelligence capable of utilizing larger local models on high-memory hardware and authorized remote cloud APIs.

## Decision drivers

- Practical feasibility of local AI development on the 8 GB M2 MacBook Air host.
- Architectural decoupling of Zeno Core from any specific model size, vendor, or runtime.
- Ensuring memory constraints on development machines do not permanently cap Zeno's reasoning capabilities.

## Options considered

### Option A — Hardcode Compact Model Support Only (<= 3B Parameters)
- Benefits: Guarantees low memory footprint everywhere.
- Costs/risks: Permanently cripples reasoning, coding, and multi-step orchestration quality; violates model independence.

### Option B — Require High-End Local Hardware (32 GB+ RAM / Dedicated GPU)
- Benefits: Unlocks large models immediately.
- Costs/risks: Prevents local development on the project owner's current primary machine.

### Option C — Provider-Neutral Model Gateway with Staged Development Budgets (Selected)
- Benefits:
  1. The **Model Gateway** is engineered with a strict provider-neutral trait interface supporting local runtimes (Ollama, llama.cpp, MLX) and remote inference APIs (OpenAI-compatible, Anthropic, Gemini).
  2. For development on the 8 GB M2 host, local model testing is budgeted to compact models (<= 3B parameters, e.g., Llama-3.2-1B/3B, Qwen-2.5-Coder-1.5B).
  3. The router allows dynamic delegation to authorized remote providers or primary server nodes for heavy tasks without modifying core logic.
- Costs/risks: Requires managing model capability profiles and schema-following fidelity across model sizes.

## Decision

1. **Development Host Constraint Approved:** Local inference during development on the M2 8 GB machine will target compact models of approximately 3B parameters or below.
2. **No Permanent Core Limitation:** This constraint is strictly an initial development and deployment profile; it MUST NOT become a permanent architectural limit in Zeno Core.
3. The **Model Gateway** will be fully provider-independent, routing requests based on task type, data classification, available memory, and user-configured backends.
4. On memory-constrained devices, models must be loaded sequentially or executed via remote compute nodes rather than attempting simultaneous resident model swarms.

## Consequences

### Positive
- Enables responsive, crash-free local development and testing on the M2 MacBook Air.
- Zeno Core can scale seamlessly to high-end workstations, server nodes, or cloud APIs without architectural rewrites.

### Negative / trade-offs
- Compact 1B–3B models have lower instruction-following precision; the context assembler and parser must use strict JSON schema validation.

## Verification plan

- Measure resident memory of Zeno Core on macOS under active local inference to ensure total process footprint remains below 3.5 GB.
- Contract tests verifying that switching from a local Ollama 3B model to a remote endpoint requires zero changes to memory, policy, or action broker logic.



## Review note (2026-12-11)

Reviewed by Claude on the owner's delegation ("do it yourself"). This is the same agent that wrote the surrounding code, not an independent review; status stays ACCEPTED as recorded by the owner on 2026-11-17, and the owner may overrule any note below.

- Sound. No kernel impact; applies to Zeno Core on the host only.
- The 3.5 GB resident-memory target is a measurable gate but has not been measured (no Zeno Core code exists yet).
