# 10 — Zeno Long-Term Roadmap

**Document ID:** ZENO-ROADMAP-010  
**Version:** 0.1  
**Status:** PROPOSED SEQUENCING — not an approved delivery commitment  
**Last updated:** 2026-11-17

## 1. Purpose

This roadmap turns the Zeno vision into staged, verifiable increments. It is not a promise of dates or a claim that the listed work is implemented. Each phase must have entry criteria, deliverables, exit tests, security review and a recorded decision before the next dependent phase begins.

## 2. Roadmap strategy

Run two coordinated tracks:

- **Track A — ZenoOS:** continue the existing Rust bare-metal operating-system phases.
- **Track B — Zeno Core:** build portable intelligence and product capabilities on an existing host OS while ZenoOS is under construction.

They meet through versioned contracts. Zeno Core should not wait for the kernel to finish; ZenoOS should not be rushed to host capabilities it cannot safely support.

## 3. Current baseline from supplied engineering documentary

As recorded in `memory.md` dated 2026-11-17:

- Phase 0 architecture pivot and setup: recorded complete.
- Phase 1 Limine/x86_64 kernel bootstrap: recorded complete and verified.
- Phase 2 GDT/TSS, IDT, exception handling, APIC/x2APIC timer and keyboard IRQ work: recorded complete and verified.
- Phase 3 physical frame allocator, virtual-memory manager and kernel heap: marked UP NEXT.
- Phases 4–6: not marked complete in the supplied snapshot.

**Status update, 2026-12-10 (from `memory.md` Entries 12-17):** Phase 3 is implemented (bitmap frame allocator, kernel-owned W^X page tables, xAPIC MMIO mapping, 4 MiB guarded heap) and passes its QEMU gates, including a 17-case regression suite. It has not been run on physical hardware and awaits formal sign-off after a review of Phases 1-3. Phase 4 has not started.

This is documentary status, not a fresh checkout audit. Before work begins, inspect `git status`, branch, latest commit, source, Makefile and tests. If repository state differs, record the discrepancy instead of overwriting it.

## 4. Track A — ZenoOS roadmap

### OS Phase 3 — Physical and virtual memory

**Entry criteria:** Phase 2 tests pass in the current checkout; memory-map and HHDM assumptions are reviewed; allocator invariants are documented.

**Deliverables (existing plan):**
- bitmap physical frame allocator based on Limine memory map;
- virtual memory/page-table manager using HHDM;
- kernel heap allocator enabling required `alloc` types.

**Additional requirements:**
- reserve bootloader/kernel/stack/framebuffer/MMIO regions correctly;
- handle alignment, overflow and invalid map entries;
- define allocator ownership and lock ordering;
- enforce page permissions and NX/WRITABLE semantics;
- define out-of-memory behaviour;
- add allocator and page-table tests.

**Exit gate:** deterministic allocator tests, mapping/unmapping tests, permission tests, allocation stress and OOM tests pass in QEMU; no unverified claims about process isolation yet.

### OS Phase 4 — Multitasking and synchronization

**Deliverables (existing plan):** TCB, context switcher, preemptive round-robin scheduler and synchronisation primitives.

**Additional design work:** process versus thread semantics, user/kernel transition, timer interrupt safety, blocking/wakeup, resource reclamation, priority and starvation behaviour, cancellation and deadlock avoidance.

**Exit gate:** multiple tasks make progress, context is preserved, timer/preemption tests pass, lock-order invariants are documented, task exit/reclamation tests pass, and faulting task does not corrupt others.

### OS Phase 5 — PCI, drivers and networking

**Deliverables (existing plan):** PCI enumeration, e1000/RTL8139 targets, NIC descriptor queues, `smoltcp` and HTTP/echo server.

**Additional design work:** DMA memory ownership, interrupt moderation, malformed packet handling, interface lifecycle, network permissions, socket API, loopback, timeouts and isolation.

**Exit gate:** QEMU network tests and named physical hardware tests; ping/curl results recorded; network stack failure does not compromise kernel; target-device compatibility is explicitly listed.

### OS Phase 6 — Userspace, capabilities and first Zeno interface

**Deliverables (existing plan):** Ring 3 transition, capability security, IPC and local LLM/agent interface.

**Recommended scope for first milestone:**
- load and execute one simple Ring 3 test program;
- establish process address-space isolation;
- define minimal authenticated IPC endpoint;
- introduce a capability object/handle model;
- run `zenod` as a normal unprivileged process;
- send a structured test request to a host-side Zeno Core or mock service;
- write a bounded audit event;
- prove daemon crash/restart does not crash kernel.

**Exit gate:** privilege tests, IPC authentication and permission denial tests, process supervision test, protocol compatibility test and QEMU regression suite pass. Do not claim local LLM inference runs in ZenoOS unless the model runtime is separately implemented and tested on target hardware.

### Proposed OS Phase 7+ — storage, services and device experience

These are proposals, not part of the currently supplied six-phase plan.

- **7 — Persistent storage:** block device, filesystem, mount/permission model, crash consistency, quota and backup/restore.
- **8 — User/session and service management:** user identities, service startup, supervised services, logs and update manager.
- **9 — Device services:** audio, display, USB/Bluetooth and sensor abstraction.
- **10 — Security infrastructure:** key store, secure boot/image verification, signed update, capability revocation and protected audit.
- **11 — Interaction shell:** native ZenoOS shell/desktop, application model, notifications and accessibility.
- **12 — Portability exploration:** ARM64/RISC-V or other targets only after architecture-specific demand and HAL review.

## 5. Track B — Zeno Core roadmap

### Core Stage 0 — Requirements and repository governance

Deliverables:
- this documentation pack reviewed and versioned;
- `AGENTS.md` tells agents how to read and update project knowledge;
- ADR template and requirement traceability;
- threat model and data classification;
- scope/authority policy draft.

Exit gate: project owner approves the core vocabulary, boundaries and initial target platform.

### Core Stage 1 — Portable foundation

Deliverables:
- minimal Zeno Core application on macOS or selected host OS;
- provider-neutral model interface;
- local model adapter (Ollama is a possible first development adapter, not a permanent dependency);
- structured conversation/session state;
- local profile store;
- basic voice or push-to-talk proof of concept;
- mock tool/action broker;
- audit events.

Exit gate: a voice/text request can be processed locally, produce structured output, use no privileged tool by default and recover from model failure.

### Core Stage 2 — Memory and identity

Deliverables:
- explicit profile and preference records;
- working, episodic and project memory classes;
- provenance-aware retrieval;
- correction, export and deletion;
- prompt-injection-safe context assembly;
- persona modes and regression tests.

Exit gate: memory provenance, correction/deletion and cross-project isolation tests pass.

### Core Stage 3 — Safe actions and first integrations

Deliverables:
- tool registry and action broker;
- deterministic policy engine;
- capability/delegation schema;
- read-only file/project adapter;
- approved workspace code tool in a sandbox;
- one low-risk calendar or reminder integration;
- preview/approval and execution verification.

Exit gate: unapproved side effects are blocked; duplicate requests do not duplicate actions in tested integrations; audit can explain every tool call.

### Core Stage 4 — Voice-first situational assistance

Deliverables:
- wake-word or push-to-talk mode;
- VAD, ASR and TTS pipeline;
- visible listening state and hard mute;
- active-window/selected-context adapter;
- context snapshot and source provenance;
- proactive suggestions with rate limit and opt-out.

Exit gate: privacy and permission tests pass; no hidden capture; screen content prompt-injection tests pass; low-resource performance measured on target host.

### Core Stage 5 — Engineering and research agents

Deliverables:
- Zeno Code with repository-scoped tools;
- Zeno Research with citations/source quality;
- task graph and agent registry;
- cancellation, deadlines, budgets and evidence reports;
- git diff protection and tests.

Exit gate: code agent cannot escape workspace, overwrite unrelated changes or claim tests passed without evidence; research agent does not fabricate sources.

### Core Stage 6 — Personal communication and productivity

Deliverables:
- email provider adapter;
- contacts and calendar integration;
- draft/approval/send states;
- reminder extraction and follow-up suggestions;
- idempotency and provider reconciliation.

Exit gate: provider sandbox and real test-account validation; recipient disambiguation; send audit; user-controlled delegation.

### Core Stage 7 — Sentinel and home/edge integration

Deliverables:
- device inventory for an owned lab network;
- read-only monitoring and alert correlation;
- a defensive router/firewall quarantine adapter;
- device identity confidence and rollback;
- home-automation integration in a test environment.

Exit gate: scope enforcement prevents out-of-scope scans; containment is reversible and tested; no disruptive/unauthorised actions.

### Core Stage 8 — Guardian and emergency readiness

Deliverables:
- explicit SOS activation;
- trusted-contact configuration;
- location provenance and precision;
- multi-channel alert status;
- cancellation and false-alarm workflow;
- local/offline behaviour;
- external safety/legal review for jurisdiction-specific integrations.

Exit gate: drills and fault injection across network, device, location and contact failures; no false claims of dispatch; release gate signed by owner and appropriate reviewers.

### Core Stage 9 — Mobile and multi-node continuity

Deliverables:
- authenticated node pairing;
- mobile voice and notification client;
- sync protocol and conflict resolution;
- node revocation and lost-device recovery;
- per-platform capability manifest.

Exit gate: supported platform/version matrix and background limitations documented and tested. Do not claim feature parity where OS permissions differ.

### Core Stage 10 — Business and advanced operations

Deliverables:
- business tenant and role model;
- client-facing communication policy;
- specialist workflow agents;
- finance/reporting read-only integrations first;
- approval, data segregation and compliance controls.

Exit gate: business/security/legal review and tenant-isolation tests before handling real customer data or client commitments.

## 6. Dependency graph

```text
Documentation + threat model
          |
          v
Portable Core + policy + audit
          |
          v
Identity + memory + model gateway
          |
          v
Tool broker + safe read-only tools
          |
          +------> Voice/perception
          |
          +------> Engineering/research agents
          |
          +------> Calendar/email integrations
          |
          +------> Sentinel lab integration
          |
          +------> Guardian (separate safety gate)
          |
          +------> Mobile/multi-node
          |
          +------> Business operations

ZenoOS: Phase 3 -> Phase 4 -> Phase 5 -> Phase 6
                                   |
                                   v
                       ZenoOS-native node/runtime
```

This is a suggested dependency order, not a strict serial schedule. Read-only research and documentation work may run in parallel. High-risk integrations wait for policy/security foundations.

## 7. Definition of Done

A feature is not done because a model demo appears to work. Its DoD includes:
- requirement ID and scope;
- design and interfaces documented;
- explicit permissions and threat review;
- success and failure states defined;
- unit/integration/contract tests;
- failure and cancellation behaviour;
- logs/audit without sensitive leakage;
- resource measurements on target hardware;
- documentation and user-facing limitations;
- rollback/deactivation procedure;
- evidence attached to change/engineering log;
- owner/reviewer acceptance where required.

## 8. Release maturity levels

| Level | Meaning |
|---|---|
| L0 — Concept | Documented idea; no implementation claim. |
| L1 — Prototype | Demonstration in controlled environment; not relied upon. |
| L2 — Tested alpha | Tests on named hardware/providers; known limitations recorded. |
| L3 — Personal beta | User-controlled real use with restricted permissions and rollback. |
| L4 — Stable personal | Operational monitoring, backup, security review and recovery tested. |
| L5 — Distributed product | Multi-user, update, support, privacy, compliance and supply-chain processes in place. |

Emergency, security-containment, financial and business-facing functions need stronger evidence than ordinary productivity features.

## 9. Risk register starter

| Risk | Consequence | Mitigation / gate |
|---|---|---|
| Oversized scope | Project stalls; incomplete subsystems | staged MVP, requirement IDs and release gates |
| LLM hallucination | wrong actions or false claims | policy broker, evidence verification, approval |
| Prompt injection | data theft or tool misuse | untrusted-content boundaries, least privilege |
| Excessive device permissions | privacy compromise | per-source consent, indicators, revocation |
| Mobile OS restrictions | always-on features unavailable | capability matrix and graceful fallback |
| Model memory pressure | poor performance/crashes | sequential model loading, budgets, benchmarks |
| Network/provider outage | task failure | offline subset, retries, truthful status |
| Emergency false positive | unnecessary dispatch/harm | deterministic triggers, validation, human review |
| Unauthorized cyber action | harm/legal exposure | explicit asset scope, policy deny list, audit |
| Kernel privilege bug | OS compromise | narrow ABI, review, tests, isolation |
| Data loss/corruption | memory/identity loss | backups, integrity, restore tests |
| Vendor/API change | adapter failure | versioned adapters, contract tests, fallback |

## 10. Review cadence

- Review active milestone requirements before implementation.
- Review security/privacy implications for every new sensor, integration or tool.
- Review roadmap quarterly or after major architecture change.
- Update implementation status only with test evidence.
- Keep aspirational goals in the vision even when a capability is deferred, but clearly distinguish them from deliverable releases.

## 11. Change history

| Version | Date | Change |
|---|---|---|
| 0.1 | 2026-11-17 | Initial two-track roadmap and maturity gates. |
