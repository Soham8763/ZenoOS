# Requirement Traceability Index

This index maps requirement families to their primary design documents and expected implementation areas. It is a navigation aid, not proof that an item has been implemented.

| Requirement family | IDs | Primary design document | Likely implementation boundary |
|---|---|---|---|
| Identity continuity | ZR-001, ZR-ID-* | `03_PERSONALITY_AND_IDENTITY.md` | Zeno Core profile/identity service; node sync |
| Voice interaction | ZR-002 | `04_MEMORY_AND_PERCEPTION.md`, `08_DEVICE_AND_HARDWARE_INTEGRATION.md` | voice pipeline and native audio adapters |
| Context awareness | ZR-003, ZR-PER-* | `04_MEMORY_AND_PERCEPTION.md` | perception broker and context assembler |
| Proactive assistance | ZR-004 | `02_ZENO_CORE_ARCHITECTURE.md`, `05_AUTONOMY_AND_DECISION_ENGINE.md` | event/workflow service and policy engine |
| Model portability | ZR-005 | `02_ZENO_CORE_ARCHITECTURE.md` | model gateway/router |
| Audit/explainability | ZR-006 | `02_ZENO_CORE_ARCHITECTURE.md`, `07_SECURITY_AND_PRIVACY.md` | audit service/action broker |
| Graceful degradation | ZR-007 | `02_ZENO_CORE_ARCHITECTURE.md`, `09_ZENOOS_INTEGRATION.md` | supervision, queues, process isolation |
| Memory | ZR-MEM-* | `04_MEMORY_AND_PERCEPTION.md` | memory store/index/sync |
| Communication | ZR-COM-* | `05_AUTONOMY_AND_DECISION_ENGINE.md`, `08_DEVICE_AND_HARDWARE_INTEGRATION.md` | provider adapters/action broker |
| Planning and commerce | ZR-PLAN-* | `05_AUTONOMY_AND_DECISION_ENGINE.md` | workflow service and provider adapters |
| Engineering/research | ZR-ENG-* | `06_AGENT_ECOSYSTEM.md` | Code/Research agents and sandbox |
| Emergency | ZR-EMG-* | `05_AUTONOMY_AND_DECISION_ENGINE.md`, `07_SECURITY_AND_PRIVACY.md` | Guardian, deterministic safety service, node adapters |
| Defensive cybersecurity | ZR-SEC-* | `07_SECURITY_AND_PRIVACY.md`, `06_AGENT_ECOSYSTEM.md` | Sentinel and authorised network/endpoint adapters |
| Health/home/business | ZR-LIFE-* | `01_PRODUCT_REQUIREMENTS.md`, `06_AGENT_ECOSYSTEM.md` | Life/Business agents and integrations |
| Cross-platform nodes | ZR-PLAT-* | `08_DEVICE_AND_HARDWARE_INTEGRATION.md` | native adapters and node protocol |
| OS support | — | `09_ZENOOS_INTEGRATION.md` | kernel, userspace services and capability ABI |

## Architecture Decision Records (ADRs)

| ADR | Scope & Impact | Primary Requirement IDs |
|---|---|---|
| [ADR-0001](../../architecture/decisions/0001-zeno-core-separation.md) | Zeno Core Independent Rust Project & Architecture Boundary | ZR-001, ZR-005, ZR-PLAT-001 |
| [ADR-0002](../../architecture/decisions/0002-kernel-managed-capabilities-and-packet-inject.md) | Kernel-Managed Capabilities & Deprecation of `sys_packet_inject` | ZR-006, ZR-SEC-001, ZR-SEC-004 |
| [ADR-0003](../../architecture/decisions/0003-bootstrap-userspace-via-limine-modules.md) | Bootstrap Userspace Delivery via Initramfs Modules | ZR-MEM-001, ZENO-OS-009 |
| [ADR-0004](../../architecture/decisions/0004-model-gateway-and-local-inference-budgets.md) | Model Gateway & Development Host Inference Budgets (<= 3B) | ZR-005, ZR-007 |
| [ADR-0005](../../architecture/decisions/0005-phase-3-paging-and-xapic-mapping.md) | x86_64 Virtual Memory Paging & xAPIC MMIO Mapping (with Amendments 1 and 2: hand-written heap, paging details, corrected lock order) | ZENO-OS-009, PRD Phase 3 |
| [ADR-0006](../../architecture/decisions/0006-versioned-ipc-failure-containment-and-guardian.md) | Versioned IPC ABI, Kernel Isolation & Deterministic Guardian | ZR-007, ZR-EMG-001, ZR-EMG-002 |

## Implementation tracking template

For each requirement, maintain:

| Field | Value |
|---|---|
| Requirement ID | `ZR-...` |
| Status | PROPOSED / ACCEPTED / IMPLEMENTED / VERIFIED / DEFERRED / REJECTED |
| Owner | role/person |
| Code paths | actual repository paths |
| Tests | test IDs and commands |
| Evidence | CI run, logs, hardware and reviewer |
| Open risks | remaining gaps |
| Last reviewed | date |

A requirement MUST NOT be marked VERIFIED without reproducible evidence on a named version/build and applicable platform/hardware.
