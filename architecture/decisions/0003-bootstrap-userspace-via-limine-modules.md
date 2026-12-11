# ADR-0003 — Bootstrap Userspace Delivery via Limine Modules and Storage Architecture

- **Status:** ACCEPTED
- **Date:** 2026-11-17
- **Decision owners/reviewers:** Project Owner & Operating System Architect
- **Requirements affected:** ZR-MEM-001, ZENO-ARCH-002, ZENO-OS-009, ZENO-ROADMAP-010
- **Related documents:** [docs/zeno/09_ZENOOS_INTEGRATION.md](../docs/zeno/09_ZENOOS_INTEGRATION.md), [docs/zeno/10_LONG_TERM_ROADMAP.md](../docs/zeno/10_LONG_TERM_ROADMAP.md), [PRD.md](../PRD.md)

## Context

OS Phase 6 requires transitioning to Ring 3 userspace and executing the initial system processes (`zenod` test client). However, the current 6-phase PRD does not specify a disk driver (AHCI, NVMe) or a filesystem.

Designing and building a crash-consistent, encrypted, journaling filesystem is a major undertaking that would stall Phase 6 userspace development if treated as an absolute prerequisite. Conversely, treating an in-memory ramdisk as the permanent storage architecture would make persistent memories, cryptographic keys, and user data impossible across reboots.

## Decision drivers

- Enable verifiable Phase 6 userspace execution without waiting for full disk driver and filesystem development.
- Establish a clear architectural separation between temporary bootstrap delivery and permanent persistent storage.
- Prevent conflating an initial read-only initramfs with the permanent file and memory persistence architecture.

## Options considered

### Option A — Wait for Full Disk Driver and Filesystem Implementation before Ring 3
- Benefits: Immediate persistent storage.
- Costs/risks: Substantially delays Ring 3 isolation, scheduler verification, and IPC testing; high complexity spike.

### Option B — Use Limine Bootloader Modules (Initramfs) as Permanent Storage
- Benefits: Zero disk driver complexity.
- Costs/risks: Changes cannot persist across reboot; cannot store user profiles, episodic memory, or cryptographic keys securely.

### Option C — Staged Delivery: Limine Modules for Phase 6 Bootstrap, Dedicated Storage in Phase 7+ (Selected)
- Benefits: Limine provides a standard `LimineModuleRequest` protocol to load arbitrary files into memory alongside the kernel. Phase 6 uses this to load initial ELF userspace test binaries. A dedicated persistent storage architecture (block drivers, filesystem, encryption) is formally scheduled for Phase 7+.
- Costs/risks: Requires maintaining the module parser until the native filesystem is available.

## Decision

1. **Approved for Phase 6 Bootstrap:** Use Limine bootloader modules (initramfs) to package and load the initial Ring 3 userspace test executables.
2. The kernel will read the module response from Limine, map the executable into an isolated Ring 3 address space, and begin execution.
3. **Initramfs is strictly an initial bootstrap mechanism.** It MUST NOT be treated as the permanent storage or memory architecture.
4. Persistent memory, encrypted user data, security keys, and durable task state are formally assigned to **OS Phase 7 (Filesystem and Persistent Storage)**.

## Consequences

### Positive
- Unblocks Phase 6 userspace and IPC validation immediately after Phase 5 networking.
- Decouples kernel process-isolation testing from storage hardware driver complexity.

### Negative / trade-offs
- Until Phase 7 is implemented, all ZenoOS state is volatile and resets upon power off.

### Security and privacy consequences
- Production credentials, persistent user memory, and private keys must NOT be deployed to ZenoOS until Phase 7 encryption and secure key storage are verified.

## Verification plan

- In Phase 6, verify that `LimineModuleRequest` successfully provides the address and length of an embedded ELF binary.
- Verify that the binary is mapped to user pages and executed in Ring 3 without requiring block storage access.



## Review note (2026-12-11)

Reviewed by Claude on the owner's delegation ("do it yourself"). This is the same agent that wrote the surrounding code, not an independent review; status stays ACCEPTED as recorded by the owner on 2026-11-17, and the owner may overrule any note below.

- Sound. No change to the decision.
- Implementation note for Phase 6: Limine module memory is reported in the memory map as a bootloader-type region; the frame allocator must keep it reserved until the ELF is copied or mapped (the current allocator only pools usable regions, so this holds by default).
- Loading an ELF needs bounds-checked header parsing: treat the module as untrusted input and fuzz/unit-test the parser in `kcore`.
