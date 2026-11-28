# ADR-0005 — x86_64 Virtual Memory Paging Design and xAPIC MMIO Mapping for Phase 3

- **Status:** ACCEPTED
- **Date:** 2026-11-17
- **Decision owners/reviewers:** Project Owner & Operating System Architect
- **Requirements affected:** ZENO-OS-009, ZENO-ROADMAP-010, PRD Phase 3
- **Related documents:** [docs/zeno/09_ZENOOS_INTEGRATION.md](../docs/zeno/09_ZENOOS_INTEGRATION.md), [PRD.md](../PRD.md), [memory.md](../memory.md)

## Context

During Phase 2 implementation, attempting to access the legacy xAPIC MMIO base at physical address `0xFEE00000` via the Higher-Half Direct Map (`HHDM_OFFSET + 0xFEE00000`) caused a Page Fault (`#PF`) with error code `0x2` (write to non-present page). This occurred because Limine's default HHDM only identity-maps physical RAM entries reported in the bootloader memory map; memory-mapped I/O (MMIO) registers residing in hardware space above usable RAM are left unmapped.

While x2APIC was successfully enabled via MSRs to bypass MMIO for QEMU with `-cpu max`, real physical hardware (especially older laptops targeted in `PRD.md`) often lacks x2APIC support and requires legacy xAPIC MMIO.

Furthermore, ZenoOS cannot rely on Limine's bootloader page tables permanently. The kernel must take ownership of its own 4-level page tables (PML4, PDPT, PD, PT) to enforce No-Execute (NX), Write-Protect (WP), guard pages, dynamic kernel heap mappings, and eventually isolated Ring 3 address spaces.

## Decision drivers

- Eliminate the QEMU `-cpu max` dependency by making legacy xAPIC MMIO functional on all x86_64 CPUs.
- Transition from Limine bootloader page tables to active, kernel-owned page tables.
- Establish robust physical frame allocation and dynamic kernel heap allocation (`alloc`).
- Maintain zero external dependencies (`#![no_std]`).

## Options considered

### Option A — Rely Exclusively on x2APIC via MSR
- Benefits: Simple register access, no MMIO page mapping.
- Costs/risks: Incompatible with CPUs prior to ~2010 (e.g., Core 2 Duo, older Atoms) that lack x2APIC; prevents running on some repurposed hardware.

### Option B — Transition to Kernel-Owned Page Tables with Explicit Device MMIO Mapping (Selected)
- Benefits:
  1. The Physical Frame Allocator (bitmap) tracks all physical memory.
  2. The Virtual Memory Manager builds a new 4-level page table structure rooted in a kernel PML4.
  3. The kernel maps physical RAM via HHDM with proper permissions (NX on data, Read-Only on `.rodata`, Write-Protect on code).
  4. Explicitly maps physical page `0xFEE00000` (APIC base) with Cache-Disable (`PCD`) and Write-Through (`PWT`) flags.
  5. The kernel swaps CR3 to its own page tables, taking full ownership of virtual memory.
  6. Enables a 4 MB kernel heap allocator via Rust's `GlobalAlloc`.
- Costs/risks: Requires careful page table manipulation in pure Rust assembly.

## Decision

1. **Phase 3 Scope Approved:** Implement the Physical Frame Allocator, 4-Level Page Table Manager, and Kernel Heap Allocator.
2. The Virtual Memory Manager MUST explicitly map the physical APIC base (discovered via MSR `0x1B`, default `0xFEE00000`) into the kernel's virtual address space with device-memory flags (Cache-Disable).
3. The APIC subsystem in `src/arch/x86_64/apic.rs` will be updated to use this mapped virtual address, enabling seamless fallback on CPUs without x2APIC.
4. The kernel will construct its own PML4 page table and switch CR3 from Limine's bootloader page table to ZenoOS-managed page tables.
5. The kernel heap will be initialized to 4 MB, providing dynamic memory allocation (`Vec`, `String`, `Box`, `BTreeMap`).

## Consequences

### Positive
- Full hardware compatibility for both x2APIC and xAPIC systems without QEMU `-cpu max` flags.
- Kernel takes total control of memory protection (W^X / NX enforcement).
- Unlocks the `alloc` crate for complex OS data structures, scheduling queues, and network buffers.

### Negative / trade-offs
- Page table construction requires careful synchronization and cache invalidation (`invlpg`).

## Verification plan

- QEMU boot test using standard `-cpu qemu64` (without x2APIC flag): verify xAPIC MMIO succeeds without `#PF`.
- Memory allocation test: dynamically allocate and verify `Vec<u8>`, `Box<[u64]>`, and `String`.
- Memory boundary test: verify that writing to a non-present virtual page reliably triggers a formatted `#PF` crash dump.


---

## Amendment 1 — 2026-11-28 (project owner approved; original text above is unchanged)

**Status of this amendment:** ACCEPTED by the project owner on 2026-11-28 (heap choice and the recommendation to amend). It refines the Decision section; it does not reverse it.

**Review evidence.** The Context claim was reproduced on 2026-11-28: booting the Phase 2 ISO with QEMU `-cpu qemu64` takes `#PF` (error code `0x2`) at the first xAPIC register write through `0xffff8000fee00000`. It is tracked as the documented known failure `boot-qemu64` in `scripts/qemu-test.sh` (reported `XFAIL`).

### A1. Kernel heap: hand-written, no external crate
The heap is an in-tree free-list allocator with block coalescing behind `core::alloc::GlobalAlloc`, protected by the interrupt-safe `Spinlock`. `linked_list_allocator` and other heap crates are **not** used. This keeps the zero-dependency rule and removes a hard-to-reverse dependency choice. The heap MUST NOT be called from interrupt context.

### A2. Paging details the original decision left implicit
1. Before switching CR3, the kernel MUST ensure `EFER.NXE` (so NX bits take effect) and `CR0.WP` (so the kernel honours read-only pages) are set, and MUST NOT rely on Limine having set them.
2. The kernel image's physical load address is obtained with Limine's executable-address request (to be added to `src/limine.rs`).
3. Mappings: HHDM with 2 MiB pages; the kernel image per section with 4 KiB pages (`.text` R+X, `.rodata` R+NX, `.data`/`.bss` RW+NX); the framebuffer; the APIC page (PCD+PWT, uncached). The current kernel stack MUST be covered by the new tables before CR3 is loaded.
4. Every mapped range is logged to serial before the switch to make a triple fault diagnosable.
5. Limine bootloader-reclaimable memory MUST NOT be freed until the kernel has stopped using Limine's page tables and structures.
6. The physical frame allocator is a bitmap sized by the highest usable physical address (not total RAM), uses checked arithmetic on all memory-map entries, and reserves the kernel, framebuffer, bootloader-reclaimable regions and the low 1 MiB.

### A3. Lock order and out-of-memory behaviour
- Lock order (outermost first): heap lock, then frame-allocator lock, then page-table lock. Code must not acquire them in any other order.
- Allocation failure is reported to the caller (`None` / null from `GlobalAlloc`, `try_reserve` for collections). It must never corrupt allocator state. An unhandled failure through the default alloc-error path panics; the panic handler prints and halts.

### A4. Extended verification plan (adds to the original)
All checks run through `scripts/qemu-test.sh`:
- `boot-qemu64` MUST change from `XFAIL` to `PASS` (xAPIC path works; ticks observed) while `boot-max` stays `PASS`.
- Frame allocator: allocate/free/reuse, double-free rejected, alignment, exhaustion returns `None`, free-count consistent.
- W^X: a write to `.text` and an instruction fetch from a data page each produce a formatted fault dump.
- Heap: `Box`, `Vec<u8>`, `Box<[u64]>`, `String`, `BTreeMap`; allocate/free/coalesce stress with no leak; out-of-memory handled via `try_reserve`.
- Regression: the `exc-de`, `exc-gp`, `exc-pf` and `exc-df` cases still pass after the CR3 switch.
- A smoke boot on named physical hardware is required before claiming hardware support (debt item D-01 in `memory.md`).

### A5. Wording correction
"Requires careful page table manipulation in pure Rust assembly" should read: requires careful page-table manipulation in Rust, with minimal `unsafe` and a safety comment on every `unsafe` block.
