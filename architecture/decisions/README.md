# Architecture Decision Records (ADRs)

This directory contains records of significant architectural and design decisions made for Zeno and ZenoOS.

## Structure
ADR files follow the format:
- `NNNN-<decision-title>.md`

## Registered Decisions

| ADR | Title | Status | Date |
|---|---|---|---|
| [ADR-0001](0001-zeno-core-separation.md) | Separation of Zeno Core and ZenoOS Kernel Architecture | ACCEPTED | 2026-11-17 |
| [ADR-0002](0002-kernel-managed-capabilities-and-packet-inject.md) | Kernel-Managed Capabilities and Deprecation of Raw Packet Injection | ACCEPTED | 2026-11-17 |
| [ADR-0003](0003-bootstrap-userspace-via-limine-modules.md) | Bootstrap Userspace Delivery via Limine Modules and Storage Architecture | ACCEPTED | 2026-11-17 |
| [ADR-0004](0004-model-gateway-and-local-inference-budgets.md) | Model Gateway Architecture and Development Resource Budgets | ACCEPTED | 2026-11-17 |
| [ADR-0005](0005-phase-3-paging-and-xapic-mapping.md) | x86_64 Virtual Memory Paging Design and xAPIC MMIO Mapping for Phase 3 | ACCEPTED | 2026-11-17 |
| [ADR-0006](0006-versioned-ipc-failure-containment-and-guardian.md) | Versioned IPC Contracts, Failure Isolation, and Deterministic Emergency Workflows | ACCEPTED | 2026-11-17 |
