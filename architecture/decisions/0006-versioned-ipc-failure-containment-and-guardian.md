# ADR-0006 — Versioned IPC Contracts, Failure Isolation, and Deterministic Emergency Workflows

- **Status:** ACCEPTED
- **Date:** 2026-11-17
- **Decision owners/reviewers:** Project Owner & Systems Architect
- **Requirements affected:** ZR-007, ZR-EMG-001, ZR-EMG-002, ZENO-ARCH-002, ZENO-OS-009
- **Related documents:** [docs/zeno/02_ZENO_CORE_ARCHITECTURE.md](../docs/zeno/02_ZENO_CORE_ARCHITECTURE.md), [docs/zeno/05_AUTONOMY_AND_DECISION_ENGINE.md](../docs/zeno/05_AUTONOMY_AND_DECISION_ENGINE.md), [docs/zeno/09_ZENOOS_INTEGRATION.md](../docs/zeno/09_ZENOOS_INTEGRATION.md)

## Context

The audit identified critical operational risks regarding userspace integration and emergency handling:
1. **Failure Propagation:** If the userspace AI daemon (`zenod`) or an agent panics, leaks memory, or halts, it must never cause a kernel panic or crash the operating system.
2. **ABI Fragility:** IPC messages exchanged between ZenoOS services, `zenod`, and device adapters require strict versioning and schema validation to prevent unaligned memory reads or protocol deserialization bugs.
3. **Emergency Determinism:** Emergency SOS triggers (Guardian) must not depend on probabilistic LLM reasoning loops or network cloud latency. A failing model must not block or delay emergency notifications.

## Decision drivers

- Zero-crash kernel guarantee from userspace faults.
- Reliable, backward-compatible IPC ABI for microkernel-style services.
- Deterministic, life-safety-grade emergency escalation paths.

## Options considered

### Option A — Ad-Hoc Socket Strings & LLM-Driven Emergency Dispatch
- Costs/risks: Protocol mismatches cause silent crashes; LLM hallucinations or timeouts delay or fail life-critical emergency dispatches.

### Option B — Strongly Typed Versioned Envelopes & Deterministic Guardian Pipelines (Selected)
- Benefits:
  1. **Kernel Fault Isolation:** Userspace processes are isolated by hardware page tables (Ring 3). Any fault (segfault, GPF, divide by zero) in `zenod` is caught by the kernel exception handler, terminating or restarting the daemon without affecting kernel stability.
  2. **Versioned Typed IPC:** All inter-process and inter-service communications use structured, versioned message envelopes with strict length limits, capability tags, and correlation IDs.
  3. **Deterministic Emergency Workflows:** Zeno Guardian SOS triggers operate via deterministic state machines using local sensor/button thresholds, pre-configured contact escalation lists, and direct communication adapters. LLM inference is strictly an optional post-trigger enricher, never the primary detector or gatekeeper.

## Decision

1. **Kernel Failure Isolation:** The kernel scheduler and exception dispatcher will treat userspace crashes as isolated process termination events. No Ring 3 panic can propagate into Ring 0.
2. **Versioned IPC ABI:** The IPC system call layer will enforce typed, version-tagged message headers, fixed maximum message payloads, and kernel-checked buffer boundaries.
3. **Independent Emergency Path:** Emergency SOS workflows (Zeno Guardian) will be implemented as high-priority, deterministic routines independent of LLM availability or cloud connectivity.

## Consequences

### Positive
- System remains running even if external AI models fail, hang, or output invalid data.
- Life-safety workflows remain fast, deterministic, and verifiable.

### Negative / trade-offs
- Requires maintaining explicit message versioning logic in userspace IPC libraries.

## Verification plan

- Fault-injection tests in OS Phase 6: Deliberately trigger a crash in a Ring 3 process and verify the kernel continues executing unaffected.
- Emergency drill tests in Zeno Core: Simulate network and LLM offline states; verify SOS dispatch activates deterministically.

