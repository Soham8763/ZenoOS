# 09 — ZenoOS Integration Specification

**Document ID:** ZENO-OS-009  
**Version:** 0.1  
**Status:** PROPOSED TARGET ARCHITECTURE; current OS facts are source-derived  
**Last updated:** 2026-11-17

## 1. Purpose

This document describes how Zeno Core should integrate with ZenoOS without compromising the kernel's stability, security or deterministic behaviour. It supplements—not replaces—the current `PRD.md` and `memory.md`.

## 2. Existing ZenoOS baseline from supplied project documents

The supplied PRD and engineering documentary establish the following project context:

- ZenoOS is designed as a 64-bit x86_64 operating system written in Rust with `#![no_std]` in kernel space.
- The boot path uses Limine and targets long mode with a higher-half direct map and memory map information.
- The kernel architecture includes GDT/TSS, IDT/exception handling, APIC timing and interrupt-safe synchronisation.
- The PRD describes future memory management, multitasking, PCI/network drivers, `smoltcp`, userspace and capability-gated IPC.
- The engineering documentary records Phase 1 and Phase 2 as complete and verified on 2026-11-17, and marks Phase 3 as next.
- The PRD explicitly places the AI daemon in userspace, not kernel space.

These are claims in the supplied documentation, not a fresh audit of the current checkout. The implementation agent MUST inspect source and rerun tests before changing status.

## 3. Non-negotiable boundary

**Zeno Core and every LLM/agent must execute outside Ring 0.**

The kernel should provide small, deterministic primitives: memory, scheduling, process isolation, IPC, device access mediation, networking primitives and audit support. The kernel must not:
- load prompts or run LLM inference;
- parse arbitrary model output;
- make natural-language policy decisions;
- hold provider credentials;
- perform autonomous email, booking or emergency reasoning;
- contain third-party agent plugins;
- execute code proposed by an LLM.

A crash or resource exhaustion in `zenod` must not crash the kernel. A kernel panic must not trigger an LLM-based kernel recovery attempt.

## 4. Target userspace topology

The final process/service design is not yet approved. A possible staged topology is:

```text
Ring 3 — Userspace
+-------------------------------------------------------------+
| Zeno Experience (voice / shell / UI)                        |
|        |                                                    |
| Zeno Runtime / zenod                                        |
|  - identity and session                                     |
|  - context, memory client and planner                       |
|  - policy client and agent orchestrator                     |
|        |                                                    |
| Zeno Action Broker (separate privilege-limited service)      |
|        |                                                    |
| Capability Manager / Secrets Service / Audit Service        |
|        |                                                    |
| Device Services: audio, display, network, storage, sensors   |
+--------------------------|----------------------------------+
                           |
                 Validated IPC / syscalls
                           |
Ring 0 — Kernel
+-------------------------------------------------------------+
| process/thread | virtual memory | scheduler | IPC primitives |
| capability enforcement | drivers | interrupt/timer | network |
+-------------------------------------------------------------+
```

Some responsibilities may eventually be kernel primitives and others userspace services. This diagram is a proposed separation of concerns; detailed privilege mapping must be documented in ADRs.

## 5. OS capabilities required by Zeno

### 5.1 Memory management

Zeno userspace needs isolated virtual address spaces, mapped memory, page fault handling, allocation, process memory accounting and controlled shared-memory regions where required. The kernel should support memory limits and safe rejection of allocation failure.

The existing Phase 3 deliverables include a physical frame allocator, virtual paging manager and kernel heap. These are foundational prerequisites; they do not alone provide a complete userspace memory manager.

Required later design work:
- per-process address space and page-table ownership;
- user/kernel permission separation;
- NX and write-protect enforcement;
- safe user-copy validation for syscall parameters;
- memory map/unmap and process teardown;
- guard pages and stack limits;
- shared memory with access-control metadata;
- per-process and system memory accounting;
- out-of-memory policy and recovery.

### 5.2 Process and thread management

Zeno requires supervised userspace services, not just kernel tasks. Design:
- process creation/loading and ELF validation;
- separate Ring 3 execution contexts;
- thread creation and scheduling;
- process handles and resource tables;
- process exit/termination and zombie/reap semantics;
- wait/notification primitives;
- signals or equivalent controlled event notification;
- service supervision/restart policy;
- resource quotas and priority controls.

The existing Phase 4 plan covers TCB/context switching and round-robin scheduling. A production OS will need clear process/user-space loading, isolation and supervision semantics beyond a task counter demo.

### 5.3 Syscall and IPC design

The PRD lists example calls `sys_net_listen(port)`, `sys_audit_log(event)` and `sys_packet_inject(raw_frame)`. These are existing-spec ideas, not verified implementations or final syscall ABI.

Do not implement a broad syscall surface solely because it appears in the PRD. First define an ABI review process. Prefer a small syscall set and userspace service APIs. Complex policy and protocol handling should remain in userspace.

IPC requirements:
- message or channel endpoints with explicit ownership;
- kernel-validated buffer lengths and pointers;
- caller identity and capability checks;
- bounded queues and backpressure;
- blocking/non-blocking semantics;
- timeouts and cancellation;
- process-death notification;
- message-size limits;
- versioned userspace protocol above the low-level kernel primitive;
- audit for sensitive privileged operations.

### 5.4 Capability security

A capability represents authority to access a specific object/operation. The kernel or trusted capability manager must validate the capability rather than accepting a permission claim from `zenod`.

Potential capability classes:
- `PROCESS_SPAWN` for approved program paths/identities;
- `IPC_CONNECT` for named service endpoints;
- `NET_BIND` for approved ports/interfaces;
- `NET_CONNECT` for approved destinations;
- `NET_RAW_CAPTURE` for authorised diagnostic capture;
- `NET_RAW_SEND` only for narrowly scoped, explicitly authorised diagnostics;
- `FILE_READ` / `FILE_WRITE` for specific objects/directories;
- `DEVICE_AUDIO_IN` / `DEVICE_AUDIO_OUT`;
- `DEVICE_SENSOR_READ`;
- `DEVICE_CONTROL` for a specific device/action;
- `AUDIT_APPEND` for append-only audit events.

These names are illustrative. Each capability needs an object model, issuer, lifetime, scope, delegation rules, revocation semantics and tests. A raw packet injection capability must never be a generic route to attack another network; authorisation must specify interfaces, destination scope, packet purpose, rate and environment.

### 5.5 Networking

Zeno will require:
- loopback/local IPC or equivalent for same-machine services;
- TCP/UDP/IP support as appropriate;
- DNS and time synchronisation through trusted services;
- TLS or other reviewed secure transport in userspace;
- firewall/policy enforcement;
- connection and traffic accounting;
- interface and link state events;
- secure remote node communication.

The existing PRD proposes `smoltcp` in `#![no_std]` mode and identifies e1000/RTL8139 targets. Those are design intentions, not evidence that the hardware drivers or stack have been implemented. Driver availability on real hardware must be tested; a virtual NIC success does not prove laptop compatibility.

### 5.6 Filesystem and persistent storage

Zeno requires durable storage for identity/profile references, event logs, memory indexes, task state and updates. The current PRD does not define a filesystem implementation. This is an OPEN prerequisite.

Before Zeno can store sensitive information natively, design:
- filesystem and mount model;
- user/process ownership and access checks;
- file handles and permission semantics;
- crash-consistent writes/journaling or another integrity strategy;
- encryption and key management;
- quota and cleanup;
- atomic replace and transaction semantics;
- backup/export/restore;
- secure deletion limitations.

Do not place production credentials or personal memory in an unprotected temporary filesystem.

### 5.7 Device and driver model

Zeno requires device services for audio, display, keyboard, camera, network, storage, USB, Bluetooth, sensors and possibly vehicle/home peripherals. A driver must expose a typed device-service interface and not hand a raw hardware pointer to an LLM process.

Drivers run with high privilege and require code review, test coverage, buffer bounds, DMA isolation where supported, interrupt safety and failure handling. Prefer a userspace driver model where feasible and supported by the architecture.

### 5.8 Time, events and power

Zeno needs monotonic time for task deadlines and timers, wall-clock time for calendars, timezone database handling in userspace, event subscriptions and power-state notifications. Do not confuse monotonic time with user-facing local time.

The APIC timer work in Phase 2 is a foundation, not a complete timekeeping service. Timing precision, clock source, drift, sleep/resume and multi-core support require later work.

## 6. ZenoOS-to-Zeno userspace contract

ZenoOS should expose stable, versioned service APIs rather than exposing every kernel operation directly to the agent.

Recommended service families:

| Service | Purpose | Privilege model |
|---|---|---|
| Process Service | spawn/inspect/stop approved user processes | privileged broker; scoped handles |
| Memory Service | map memory, shared buffers and report quotas | kernel-checked per-process |
| IPC Service | connect/send/receive on named endpoints | capability checked |
| Filesystem Service | read/write approved paths/objects | per-process ACL/capability |
| Network Service | socket creation, interface status, firewall policy | scoped network capabilities |
| Device Service | enumerate and operate devices | per-device, per-operation capability |
| Audio Service | microphone/speaker streams | explicit user permission + process scope |
| Event Service | subscribe to approved OS events | per-event-type subscription |
| Audit Service | append security/action events | append-only restricted interface |
| Update Service | verify and install signed components | privileged, separate approval flow |

The exact IPC transport is OPEN. Do not design a large permanent ABI before process isolation and basic IPC are verified.

## 7. `zenod` service requirements

`zenod` is the proposed Zeno userspace daemon named in the existing PRD. Its first responsibilities should be deliberately small:
- start as a supervised unprivileged process;
- identify its runtime and protocol version;
- connect to a minimal authenticated local IPC endpoint;
- receive a harmless test event;
- produce a structured response;
- write a bounded audit event through an authorised interface;
- shut down/restart without kernel failure.

Only later add model provider access, voice, memory and action orchestration. If inference runs on another machine, `zenod` is a client/runtime component and must authenticate the remote inference endpoint; it must not assume that local LLM weights fit in ZenoOS hardware.

## 8. Host prototype versus native ZenoOS runtime

Build Zeno Core on macOS/other host OS first to validate product logic. Preserve the same logical interfaces so that the native ZenoOS node can implement them later.

Host adapters may use OS-specific APIs. They must not leak those APIs into portable domain logic. Use mock implementations to test Zeno Core before ZenoOS has a filesystem, audio driver or broad network support.

## 9. Current roadmap dependency mapping

### Phase 3 — memory subsystem

Current supplied status: next phase. Complete and verify existing deliverables before proceeding. Zeno relevance:
- stable allocator is prerequisite to more complex kernel structures;
- paging and permissions prepare process isolation;
- allocator failure semantics need to be explicit.

### Phase 4 — multitasking

Zeno relevance:
- run isolated userspace services;
- define process/thread lifecycle;
- add synchronisation and IPC primitives;
- avoid running AI in interrupt context;
- scheduler must support blocking I/O and service responsiveness.

### Phase 5 — PCI, drivers and networking

Zeno relevance:
- device inventory and network events;
- socket APIs and loopback;
- hardware-specific test matrix;
- no assumption that a network stack means secure remote access is complete.

### Phase 6 — userspace, capabilities and Zeno interface

Zeno relevance:
- Ring 3 transition;
- executable loading and process isolation;
- capability model;
- local IPC and service supervision;
- first minimal `zenod` integration.

### Proposed future OS phases

These are recommendations and require project-owner approval:
- **Phase 7:** filesystem, block storage, persistence and crash consistency.
- **Phase 8:** user/session model, permissions and service manager.
- **Phase 9:** stable device-service framework; audio input/output and display services.
- **Phase 10:** secure update, key management, audit and remote-node infrastructure.
- **Phase 11:** desktop/interaction shell and application model.
- **Phase 12:** embedded/ARM64/RISC-V architecture exploration if required.

The sequence may change after dependency analysis. Do not assume all proposed phases are approved.

## 10. Reliability and security requirements

- AI process crash must not panic the kernel.
- Invalid syscall pointers/lengths must be rejected safely.
- A userspace service cannot forge another process's identity.
- Capability revocation must invalidate future operations.
- User memory copy must be validated and isolated.
- Network and device buffers must have bounds and ownership rules.
- DMA must be designed with hardware isolation and cache/ownership semantics in mind.
- Privileged service failure must be visible and recoverable.
- Kernel audit path must be bounded and must not block critical interrupt handling indefinitely.

## 11. Verification gates

For each phase:
- unit tests for allocators, page tables and state machines;
- QEMU tests with captured serial output;
- fault injection for invalid address, OOM and process failure;
- privilege-boundary tests proving user mode cannot read/write kernel memory;
- IPC tests for invalid handles, queue exhaustion and peer exit;
- network tests for malformed packets and interface failure;
- real hardware tests on named machines before claiming support;
- regression tests for all prior phases.

The engineering documentary says QEMU verification is required before marking work complete. Preserve that practice. A QEMU pass is necessary for emulator-targeted behaviour but not sufficient to claim broad physical hardware compatibility.

## 12. Important non-functional target caveats

The existing PRD lists a boot target below 50 ms, kernel memory below 16 MB, ISO below 15 MB and build cache below 300 MB. Treat these as targets to define and measure, not proven properties. Define measurement start/end, hardware/emulator configuration, build profile and what memory/storage is counted. A tiny bootable kernel binary does not by itself prove total system boot time or memory footprint.

## 13. Open decisions

- exact syscall ABI and calling convention;
- process loader/ELF and userspace runtime;
- user identity and permission model;
- IPC transport and object/capability handles;
- filesystem and storage subsystem;
- device-service architecture;
- secure boot/image verification;
- audio/display driver priority;
- multi-core/SMP roadmap;
- architecture expansion beyond x86_64;
- whether `sys_packet_inject` remains in the PRD and under what narrow test-lab constraints.

## 14. Change history

| Version | Date | Change |
|---|---|---|
| 0.1 | 2026-11-17 | Initial ZenoOS integration contract and dependency mapping. |
