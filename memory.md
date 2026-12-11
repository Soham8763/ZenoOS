# ZenoOS - Master Engineering Documentary & Living Context Anchor

> **Instructions for AI Agents:**
> Read this file first before taking any action. This document is a living chronological documentary and architectural memory of **ZenoOS**.
> Whenever any feature, bug fix, or milestone is completed, append a new documentary log entry with the exact date, time, phase number, and technical details.

---

## 1. Project Identity & Architectural Manifesto

* **Project Name:** ZenoOS
* **Core Philosophy:** Ultra-lightweight, memory-safe, future-proof, 64-bit operating system engineered from bare metal in **Rust (`#![no_std]`)**.
* **Target Deployment:** Runs directly on bare-metal x86_64 hardware (initially a repurposed laptop acting as a headless/network-accessible server) with long-term architecture designed for embedded security hardware, smart appliances, and tablets.
* **Boot Architecture:** Modern **Limine Boot Protocol v6+** supporting both UEFI (64-bit) and legacy BIOS.
* **Security & Concurrency:** Compile-time memory safety, strict lock hierarchies, interrupt-safe spinlocks (zero runtime deadlock detection overhead).
* **AI Architecture:** Autonomous AI daemon ("Jarvis") operating in **Userspace (Ring 3)** over structured capability-gated IPC channels (never in kernel space).
* **Storage Constraint:** Tailored Cargo profile (`debug = 1`, `incremental = false`) keeping total build cache strictly under **300 MB** (**measured 2026-12-08:** `target/` 6.6 MB including host unit-test builds; release kernel ELF 112 KB unstripped; `zenoos.iso` 4.2 MB; ~3,800 lines of Rust of which ~1,200 are host-testable `kcore`). *The Phase 1 figures originally recorded here (13 KB / < 100 KB) are superseded.*

---

## 2. Chronological Engineering Documentary & Logbook

### 📅 Entry 1: 2026-11-04 01:30 IST — Project Audit & Legacy Analysis
* **Phase:** Phase 0 (Pre-study & Codebase Audit)
* **Starting State:** 
  * Repository had 3 commits: `printing hello world`, `first commit`, and `Reading from a memory`.
  * Implemented an experimental 16-bit x86 Real-Mode bootloader (`src/bootloader/boot.asm`) and stub kernel (`src/kernel/main.asm`) following the Nanobyte tutorial.
  * Executed via BIOS interrupt `int 13h` reading 512-byte sectors from a 1.44MB FAT12 floppy disk image.
* **Findings & Architectural Dead-End:**
  * 16-bit Real Mode addresses a maximum of 1 MB of RAM (640 KB conventional memory), making it physically incapable of running modern workloads, network stacks, or local AI/LLM models.
  * Modern laptop hardware uses 64-bit UEFI firmware; 16-bit floppy BIOS code cannot boot on real modern machines without legacy CSM (which is now omitted in modern chipsets).
  * 100% assembly codebase is tightly locked to legacy x86 and cannot be ported to ARM64 or RISC-V devices.
* **The "Larp" Concept:**
  * Coined the project lore around **"Zeno's Bootloader Paradox"** (Achilles and the Tortoise): an OS that computes 1980s magnetic cylinder-head-sector track geometry where each cluster hop halves the remaining distance to userspace.

---

### 📅 Entry 2: 2026-11-04 02:20 - 03:20 IST — Architectural Pivot & Specification
* **Phase:** Phase 0 (Requirements & Blueprint Formulation)
* **Vision Stated:** Universal base for laptops, tablets, smart devices, ethical security penetration testing, and integration with a local Ollama LLM.
* **Strategic Decisions Approved:**
  1. **Pivot to Rust (`#![no_std]`):** Guarantees memory safety and eliminates ~70% of historical kernel CVEs (buffer overflows, use-after-free, dangling pointers).
  2. **Adopt Limine Bootloader:** Discard custom 16-bit floppy bootloader. Limine drops the kernel directly into 64-bit Long Mode with Higher-Half Direct Map (HHDM), linear framebuffer, and memory map on both UEFI and BIOS.
  3. **Userspace AI Daemon Architecture:** Keep the kernel microscopic and deterministic. Run the AI agent in Ring 3 as a system daemon communicating via capability syscalls.
* **Deliverables Created:**
  * [`PRD.md`](file:///Users/soham/Desktop/Developer/Code/ZenoOS/PRD.md): 6-phase engineering specification with strict verification checkpoints ("No Hadbadi").
  * [`memory.md`](file:///Users/soham/Desktop/Developer/Code/ZenoOS/memory.md): Master context anchor for token conservation across AI sessions.

---

### 📅 Entry 3: 2026-11-04 03:30 - 03:45 IST — macOS Host Development Setup
* **Phase:** Phase 1 Setup (Toolchain & Cross-Compilation)
* **Environment:** macOS (Apple Silicon aarch64 host targeting `x86_64-unknown-none`).
* **Hurdle Encountered:**
  * Running the official `rustup` installer failed with `Permission denied (os error 13)` on `/Users/soham/.bash_profile`.
* **Root Cause & Fix:**
  * `/Users/soham/.bash_profile` was owned by `root` from an earlier `sudo` command.
  * Resolved by restoring file ownership: `sudo chown $(whoami) ~/.bash_profile`.
* **Toolchain Successfully Installed:**
  * Rust Compiler & Cargo (`cargo 1.99.1`, `rustc 1.99.1`).
  * Target `x86_64-unknown-none` and component `llvm-tools-preview`.
  * Verified QEMU (`qemu-system-x86_64 10.0.0`) and `xorriso 1.5.8`.

---

### 📅 Entry 4: 2026-11-04 03:48 - 03:52 IST — Phase 1 Codebase Construction
* **Phase:** Phase 1 (64-Bit Kernel Bootstrap)
* **Actions Taken:**
  * Archived legacy 16-bit assembly files into [`legacy/`](file:///Users/soham/Desktop/Developer/Code/ZenoOS/legacy).
  * Configured `.cargo/config.toml` targeting `x86_64-unknown-none` with kernel code model.
  * Configured `Cargo.toml` with low-disk-space optimizations (`debug = 1`, `incremental = false`).
  * Implemented [`linker.ld`](file:///Users/soham/Desktop/Developer/Code/ZenoOS/linker.ld): Higher-half 64-bit ELF linker script at `0xffffffff80000000`.
  * Implemented [`src/limine.rs`](file:///Users/soham/Desktop/Developer/Code/ZenoOS/src/limine.rs): Standalone Limine boot protocol request/response structures in pure Rust with **zero external crate dependencies**.
  * Implemented [`src/serial.rs`](file:///Users/soham/Desktop/Developer/Code/ZenoOS/src/serial.rs): 16550 UART serial driver (`COM1: 0x3F8`) streaming logs to host terminal.
  * Implemented [`src/font.rs`](file:///Users/soham/Desktop/Developer/Code/ZenoOS/src/font.rs) & [`src/writer.rs`](file:///Users/soham/Desktop/Developer/Code/ZenoOS/src/writer.rs): 32-bit linear framebuffer console renderer with embedded 8x8 font.
  * Implemented [`src/sync.rs`](file:///Users/soham/Desktop/Developer/Code/ZenoOS/src/sync.rs): Interrupt-safe atomic `Spinlock<T>`.
  * Implemented [`src/main.rs`](file:///Users/soham/Desktop/Developer/Code/ZenoOS/src/main.rs): `_start()` kernel entry point and panic handler.
  * Implemented [`Makefile`](file:///Users/soham/Desktop/Developer/Code/ZenoOS/Makefile): Automated ISO build using `xorriso` and `limine bios-install`.
* **Build Metric:** Compiled kernel binary size: **13 KB**; `target/` cache: **84 KB**.

---

### 📅 Entry 5: 2026-11-04 03:55 - 04:10 IST — Debugging the Bootloader Handshake
* **Phase:** Phase 1 Verification & Hardening
* **Symptom:**
  * First QEMU test halted with `[ZenoOS FATAL] Limine base revision unsupported!` and showed a blank/black screen.
* **Deep-Dive Investigation & Root Causes:**
  1. **Compiler Constant Folding:** Because `static BASE_REVISION = BaseRevision::new(3)` was a standard Rust static, `rustc` saw `revision = 3` at compile-time and constant-folded `BASE_REVISION.is_supported()` directly into `false`. When Limine wrote `0` into that memory at runtime, the CPU never re-read the updated memory value.
  2. **Uncached Request Responses:** `FRAMEBUFFER_REQUEST.response`, `HHDM_REQUEST.response`, and `MEMMAP_REQUEST.response` suffered the same constant-folding, causing the kernel to treat them as `None`.
  3. **Print Macro Clashing:** `serial_println!` and `kprintln!` were wrapping arguments inside nested `format_args!`, causing parameter register clobbering.
  4. **Linker Section Bounding:** The request markers and `.requests` section required explicit alignment and preservation directives in `linker.ld` so Limine could locate them between `requests_start_marker` and `requests_end_marker`.
* **Engineered Fixes:**
  * Implemented `core::ptr::read_volatile` across all Limine accessor methods (`is_supported()`, `response()`, `entries()`, `framebuffers()`).
  * Updated request UUID magic numbers to strictly adhere to the Limine v8/v12 specification.
  * Rewrote `serial_println!` and `kprintln!` to avoid nested `format_args!` calls.
  * Bound request sections in `linker.ld` using `ALIGN(8)` and `KEEP()`.

---

### 📅 Entry 6: 2026-11-04 04:10 - 04:20 IST — Phase 1 Fully Verified & Operational
* **Phase:** Phase 1 Sign-Off
* **Test Command:** `make run`
* **Verified Runtime Output:**
  ```text
  [ZenoOS] Serial port initialized successfully.
  [ZenoOS] Limine protocol handshake confirmed (Base Revision 3).
  [ZenoOS] Framebuffer acquired: 1280x800 @ 32 bpp
  ============================================================
                   ZENO-OS :: BARE-METAL KERNEL                
           64-Bit Modular OS Core (Rust no_std / Limine)      
  ============================================================

  [+] Display:  1280x800 (32 bpp linear framebuffer)
  [+] HHDM:     Direct physical mapping at offset 0xffff800000000000
  [+] Memory:   510 MB usable RAM (out of 12803 MB total physical RAM, 14 entries)

  [*] System State: 64-bit Long Mode active. Halting CPU idle loop.
  ============================================================
  ```
* **Milestone Achievements:**
  * Limine boot menu displays cleanly with 3-second countdown timer (`timeout: 3` in `limine.conf`).
  * Seamless transition from bootloader to kernel.
  * Linear Framebuffer pixel rendering working at **1280x800 @ 32 bpp**.
  * Higher-Half Direct Map (HHDM) mapped to `0xffff800000000000`.
  * Physical memory mapped: **510 MB usable RAM** discovered.
  * CPU placed in low-power idle sleep (`hlt`) with 0% runaway host CPU utilization.
* **Phase 1 Status:** **100% COMPLETE & VERIFIED.**

---

### 📅 Entry 7: 2026-11-17 00:35 IST — Phase 2 Fully Implemented, Tested & Verified
* **Phase:** Phase 2 (Core Hardware & Interrupt Subsystem)
* **Components Built:**
  1. `src/arch/x86_64/gdt.rs`: 64-bit Global Descriptor Table with Kernel Code/Data, User Code/Data segments, 16-byte TSS descriptor loaded via `ltr`, and dedicated 4 KiB IST1 stack for double-fault (`#DF`) isolation.
  2. `src/arch/x86_64/idt.rs`: 256-entry Interrupt Descriptor Table loaded via `lidt`. Assembly ISR stubs for all 32 x86 CPU exceptions with uniform stack frame reconstruction and formatted crash dump formatting. Non-fatal `#BP` (`int3`) handler. PS/2 keyboard IRQ (vector `0x21`) handler with Scancode Set 1 decoding.
  3. `src/arch/x86_64/apic.rs`: Legacy 8259 PIC remapped (0x20–0x2F) and masked (leaving keyboard IRQ1 unmasked). CPUID detection and enablement of MSR-based `x2APIC` mode (eliminating unmapped MMIO page faults). APIC periodic timer calibrated via PIT channel 2 running at ~100 Hz (10 ms ticks).
  4. `src/main.rs`: Boot sequence integration with global HHDM tracking, hardware interrupt enablement (`sti`), and live `#BP` self-test.
* **Test Command:** `make run` (QEMU with `-cpu max`)
* **Verified Runtime Output:**
  ```text
  [ZenoOS] GDT loaded (7 entries, TSS installed, IST1 ready).
  [ZenoOS] IDT loaded (256 entries, all 32 CPU exceptions covered).
  [ZenoOS] Legacy 8259 PIC remapped (0x20–0x2F) and masked.
  [ZenoOS] x2APIC enabled (MSR-based, no MMIO).
  [ZenoOS] Local APIC enabled.
  [ZenoOS] APIC timer calibrated: 627500 ticks / 10 ms.
  [ZenoOS] APIC timer armed: ~100 Hz, vector 0x20.
  [ZenoOS] Hardware interrupts ENABLED.  Phase 2 active.
  [+] Phase 2: GDT/IDT/APIC active.  Interrupts ENABLED.
  [ZenoOS] #BP Breakpoint @ RIP=0xffffffff80002fef — continuing.
  [#BP] Breakpoint @ 0xffffffff80002fef — continuing.
  [+] #BP test passed — IDT is live.
  [ZenoOS] #BP self-test passed.
  [TICK] 1000 ms elapsed (100 ticks)
  [TICK] 2000 ms elapsed (200 ticks)
  [TICK] 3000 ms elapsed (300 ticks)
  [TICK] 4000 ms elapsed (400 ticks)
  ```
* **Git Operations:**
  - Dedicated branch `phase-2` created.
  - 4 atomic commits created and pushed to GitHub remote `origin/phase-2`.
  - Merged cleanly into `main` via fast-forward and pushed to `origin/main`.
* **Phase 2 Status:** **100% COMPLETE & VERIFIED.**

---

### 📅 Entry 8: 2026-11-28 — Zeno Documentation Pack, ADRs 0001–0006 & Phase 2 Re-verification
* **Phase:** Housekeeping between Phase 2 and Phase 3 (no kernel source changes).
* **Phase 2 re-verification (current checkout, `main` @ `2e26cb3`):**
  * Commands: `make iso`, then `qemu-system-x86_64 -cpu max -cdrom zenoos.iso -serial file:<log> -display none -m 512M` (headless, killed after 12 s; `make run` itself opens a GUI window and never exits).
  * Result: serial log matched Entry 7 — GDT (7 entries, TSS, IST1), IDT (256 entries), PIC remap/mask, x2APIC enabled, APIC timer calibrated at 627500 ticks/10 ms, `#BP` self-test passed, `[TICK]` lines through 10000 ms (1000 ticks). No faults.
  * Scope limit: QEMU with `-cpu max` only. xAPIC (MMIO) path and real hardware are **not** verified (see ADR-0005).
* **Documentation pack added (`docs/zeno/`, v0.1, status PROPOSED BASELINE):**
  * `00_MASTER_VISION` … `10_LONG_TERM_ROADMAP` (eleven manuals), plus `README.md` (reading order, evidence labels), `GLOSSARY.md`, `REQUIREMENT_TRACEABILITY.md`, `ADR_TEMPLATE.md`.
  * Defines Zeno / Zeno Core / ZenoOS / Zeno Nodes, a two-track roadmap (Track A: ZenoOS phases; Track B: Zeno Core stages), and a Definition of Done. These are specifications/proposals, **not** implemented features.
  * Root `AGENTS.md` (mandatory reading order, evidence rules, architecture invariants, ADR rules) and root `README.md` added.
* **ADRs added (`architecture/decisions/`), each recorded with Status: ACCEPTED in its file:**
  * 0001 Zeno Core separation (independent Rust project/boundary).
  * 0002 Kernel-managed capabilities; `sys_packet_inject` deprecated in favour of scoped `CAP_NET_RAW_DIAGNOSTIC`.
  * 0003 Bootstrap userspace via Limine modules (initramfs).
  * 0004 Model gateway and dev-host inference budgets (<= 3B).
  * 0005 Phase 3 kernel-owned paging and xAPIC MMIO mapping (APIC page 0xFEE00000, PCD/PWT). Records that MMIO access via the Limine HHDM page-faulted in Phase 2 (#PF err 0x2); x2APIC was used to avoid it.
  * 0006 Versioned IPC ABI, kernel isolation, deterministic Guardian.
* **`PRD.md` updated** to reference ADR-0002/0003/0006: capability-gated syscalls, `sys_packet_inject` deprecated, `zenod` unprivileged/privilege-bounded, Phase 6 initramfs delivery, proposed Phase 7 (storage).
* **Open items carried forward:** ADR acceptance should be confirmed by the project owner; heap allocator choice (hand-written vs `linked_list_allocator`) is undecided and the latter would break the zero-dependency rule; Phase 3 not started.

---

### 📅 Entry 9: 2026-11-28 — Pre-Phase-3 Hardening (branch `phase-3`, later renamed `fix/boot-hardening-and-qemu-tests`; merged as PR #3)
* **Phase:** Between Phase 2 and Phase 3. No Phase 3 functionality added.
* **Findings from the pre-Phase-3 audit:**
  1. `src/main.rs` `#[panic_handler]` contained a pasted copy of the Phase 2 init sequence (GDT, IDT, APIC, `sti`, `int3`). A panic would have re-initialised the interrupt hardware instead of halting.
  2. ADR-0005's claim reproduced: booting with `-cpu qemu64` (no x2APIC) takes `#PF` (error `0x2`) at the first xAPIC register write via the HHDM address `0xffff8000fee00000`. Phase 2's "verified" status therefore holds **only for `-cpu max` (x2APIC)**.
  3. The PRD's Phase 2 gate said page faults "recover cleanly"; the implementation (and ADR-0005) halts with a crash dump.
  4. Only `#BP` had ever been triggered deliberately; the fatal-exception handlers and the `#DF`/IST1 path were untested.
* **Changes:**
  * Panic handler now prints and halts only. Boot banner no longer claims "Halting CPU idle loop" before Phase 2 init; a `[ZenoOS] Boot complete.` line was added.
  * Added Cargo features `selftest-de|gp|pf|df` (no dependencies) and `run_exception_selftest()` in `main.rs`, which triggers one fatal exception per boot when a feature is enabled; compiles to nothing otherwise.
  * Added `scripts/qemu-test.sh` and `make test`: headless QEMU, serial-log assertions, outcomes PASS / XFAIL / XPASS / FAIL. `Makefile` accepts `FEATURES=...`.
  * PRD Phase 2 verification gate reworded to match implemented behaviour.
* **Evidence (`./scripts/qemu-test.sh`, 2026-11-28):**
  ```text
  PASS   boot-max       cpu=max
  XFAIL  boot-qemu64    cpu=qemu64 known failure (ADR-0005): #PF in xAPIC path
  PASS   exc-de         cpu=max      (Vec 0x00 #DE crash dump)
  PASS   exc-gp         cpu=max      (Vec 0x0d #GP crash dump)
  PASS   exc-pf         cpu=max      (Vec 0x0e #PF crash dump)
  PASS   exc-df         cpu=max      (Vec 0x08 #DF dump; RSP=0x0000100000000000 unmapped, handler still ran => IST1 in use)
  SUITE: OK
  ```
* **Known failure carried into Phase 3:** `boot-qemu64` is expected to flip to PASS when the APIC page is mapped (Phase 3 step 3). The suite reports XPASS (a failure) if it passes unexpectedly, forcing the expectation to be updated.
* **Documentation discrepancies noted, history not rewritten:** Entry 6 says `timeout: 3` in `limine.conf`, but the file currently has `timeout: 0`. Phase 1 size metrics in Section 1 (13 KB kernel, <100 KB cache) are stale; the current release kernel ELF is ~83 KB (unstripped, `strip = false`).
* **Not done:** "Jarvis" naming in this file and the PRD was left as is.

---

### 📅 Entry 10: 2026-11-28 — ADR-0005 Review & Phase 3 Design Decisions
* **Phase:** Pre-Phase-3 (documentation only; no kernel code changed).
* **Decisions by the project owner:**
  1. ADR-0005 accepted with **Amendment 1** (appended to the ADR; original text unchanged). It adds `EFER.NXE`/`CR0.WP` handling, the Limine executable-address request, the mapping plan (2 MiB HHDM, per-section W^X kernel, framebuffer, uncached APIC page), lock order, OOM behaviour, an extended verification plan and a wording fix.
  2. **Kernel heap is hand-written** (in-tree free-list with coalescing). No `linked_list_allocator`; no new dependency.
  3. First hardware target candidate: the owner's old HP Pavilion (4 GB RAM), to be tested when they are next at home. Model, CPU and firmware mode are **not yet recorded**. The development machine (Apple M2, arm64) cannot run ZenoOS.
* **Evidence:** ADR-0005's context claim reproduced on 2026-11-28 (`-cpu qemu64` gives `#PF` err `0x2` in the xAPIC path; see Entry 9 and the `boot-qemu64` XFAIL).
* **Debt register:** D-06 -> PARTIAL (0005 done); D-01 candidate hardware recorded.
* **Next:** Phase 3 on a new, descriptively named branch (`feat/memory-management`), starting with the frame allocator.

---

### 📅 Entry 11: 2026-12-08 — Last Pre-Phase-3 Setup (branch `feat/memory-management`)
* **Phase:** Pre-Phase-3 housekeeping. PR #3 (hardening + ADR-0005 Amendment 1) was merged to `main` as `62ce48b` before this work.
* **Changes:**
  * Compiler warnings 10 -> 0. Six `static_mut_refs` lints in `gdt.rs`/`idt.rs` fixed with `core::ptr::addr_of!` (no reference to a `static mut` is created; behaviour unchanged). Four unused constants (`USER_CODE_SEL`, `USER_DATA_SEL`, `FLAG_GRAN`, `GATE_TRAP`) kept with `#[allow(dead_code)]` and a reason.
  * New in-package library crate `kcore` (`src/kcore/`, `#![no_std]`, no dependencies) for hardware-free logic. Seeded with `addr.rs`: `align_up` (overflow-checked), `align_down`, `is_aligned`, `range_to_whole_pages`, which the frame allocator needs for untrusted memory-map entries.
  * `make unit-test` runs the `kcore` tests on the host (`cargo test --lib --target <host>`). `Cargo.toml` gained a `[lib]` section; `main.rs` is untouched.
* **Evidence (2026-12-08):**
  * `cargo build --release`: 0 warnings.
  * `make unit-test`: 6 passed, 0 failed (aarch64-apple-darwin host).
  * `./scripts/qemu-test.sh`: boot-max PASS, boot-qemu64 XFAIL (known), exc-de/gp/pf/df PASS, `SUITE: OK` (run after the warning fixes and again after adding the lib crate).
  * `target/` size 2.5 MB.
* **Debt register:** D-09 -> PARTIAL (harness done). Open before Phase 3: nothing blocking. D-01 (hardware boot) waits for the HP Pavilion; D-06 for ADRs 0001-0004 and 0006 is due before Phase 4.
* **Next:** Phase 3 step 1, the frame allocator (`src/mm/frame.rs`), with logic in `kcore` where it is hardware-free.

---

### 📅 Entry 12: 2026-12-08 — Phase 3 Step 1: Physical Frame Allocator (branch `feat/memory-management`)
* **Phase:** 3, step 1 of 4 (frame allocator). Steps 2-4 (kernel-owned paging + CR3 switch, xAPIC mapping, heap) are NOT started.
* **Requirement/ADR:** PRD Phase 3; ADR-0005 Amendment 1 (A2.6, A3, A4).
* **Found and fixed first:** `Spinlock` documented as interrupt-safe but never executed `cli` (see D-02). `lock()` now saves RFLAGS.IF and disables interrupts before spinning; the guard restores it (nested locks handled). Boot self-test `[TEST] spinlock-irq` is asserted by the suite.
* **Built:**
  * `src/kcore/frame.rs`: hardware-free `FrameBitmap` with **two bits per frame** (`used` + `pool`). Everything starts used and outside the pool; only `add_free_range` pools memory; `free` accepts only a pooled, currently-allocated frame (else `NotManaged` / `DoubleFree` / `OutOfRange`; `Unaligned` is checked by the wrapper). Lowest-free-first allocation with a search hint; range operations clamp and return exact change counts so overlapping memory-map entries cannot corrupt the free count.
  * **Design correction from testing:** the first version used one bit per frame, so a buggy caller could `free` a reserved frame (kernel image, MMIO, the bitmap) and make it allocatable. A host unit test (`freeing_a_never_free_frame...`) failed on exactly that; the `pool` bit was added. This is a refinement of ADR-0005 A2.6's "bitmap"; no ADR change needed.
  * `src/mm/frame.rs`: kernel wrapper. Sizes the bitmap by the highest usable address (capped at 1 TiB), places it in the first usable region >= 1 MiB that fits, accesses it through the Limine HHDM, reserves its own frames, and pools only `USABLE` entries (clamped to >= 1 MiB, shrunk to whole pages, checked arithmetic). Kernel image, framebuffer, ACPI and bootloader-reclaimable memory are never pooled. API: `init`, `alloc_frame` (not zeroed), `free_frame`, `stats`, `selftest`. Lock order documented in `src/mm/mod.rs`: heap -> frames -> page tables; not usable from ISRs.
  * `main.rs`: init runs after the IDT and before the APIC, so the allocator is exercised even in the known-failing xAPIC boot.
* **Evidence (2026-12-08):**
  * `make unit-test`: 20 passed, 0 failed (14 new frame tests incl. exhaustion, double free, padding bits, overflow arguments, reserved-frame protection, and a 20,000-step random-operation test against a reference model).
  * `./scripts/qemu-test.sh`: boot-max PASS, boot-qemu64 XFAIL (now additionally requires the frame allocator lines to have appeared before the xAPIC `#PF`), exc-de/gp/pf/df PASS, `SUITE: OK`.
  * Serial: `Frame allocator: 130929 frames tracked (511 MiB), 130624 free (510 MiB), bitmap 31 KiB @ phys 0x100000`, followed by 18 `[TEST] frame-alloc:` checks ending `PASS` (alignment, > 1 MiB, inside USABLE memory, no bitmap overlap, uniqueness, free-count accounting, double/unaligned/out-of-range/bitmap/frame-0/kernel-image frees rejected, reuse, state restored).
  * `cargo build --release`: 0 warnings.
* **Not verified:** behaviour on a machine with a sparse or >4 GiB memory map (QEMU 512 MiB only); real hardware (D-01); allocation under interrupt load.
* **Next:** step 2: kernel-owned page tables (needs the Limine executable-address request), W^X, `EFER.NXE`/`CR0.WP`, CR3 switch.

---

### 📅 Entry 13: 2026-12-08 — Phase 3 Step 2: Kernel-Owned Page Tables & W^X (branch `feat/memory-management`)
* **Phase:** 3, step 2 of 4. Steps 3 (xAPIC mapping) and 4 (heap) are NOT started.
* **ADR:** ADR-0005 Amendment 1 (A2) implemented; **Amendment 2** added (lock order corrected to heap -> page tables -> frames; kernel image not aliased in the HHDM; whole-image coverage check).
* **Built:**
  * `src/kcore/paging.rs` (hardware-free): `PageTables<M: PhysMem>` with `map_4k`, `map_2m`, `map_range` (2 MiB where both addresses are aligned), `unmap`, `protect`, `translate`. Enforces canonical + alignment + 52-bit physical checks, an allow-list of leaf flags, and **W^X at map and protect time**. Intermediate tables are permissive; leaves decide permissions; empty tables are never freed. Host-tested against a fake physical memory.
  * `src/mm/paging.rs`: builds the tables (HHDM for USABLE/bootloader-reclaimable/framebuffer/ACPI as RW+NX, kernel image per section: text R+X, rodata R+NX, data/bss RW+NX), runs a **pre-flight** that resolves code, `.rodata`, `.data`, `.bss`, the live stack, the Limine memmap response and the framebuffer in the NEW tables before switching, then sets `EFER.NXE` and `CR0.WP` and loads CR3. Every mapped range is logged as `[MAP]`.
  * `src/limine.rs`: Executable Address request; `linker.ld`: page-aligned section symbols.
  * Page-fault dumps now print `CR2`.
  * Boot order: frame allocator -> page tables + CR3 switch -> APIC -> `sti`.
* **Bug found by running it:** first boot after the switch took a `#PF` (CR2 `0xffffffff80010008`, just past `__data_end`). Cause: an orphan 16-byte `.got` section after `.bss`; the compiler turned `write_bytes` into an indirect `memset` call through it. Pre-flight did not catch it because it probes specific addresses. Fix: `.got` folded into `.data` in `linker.ld`, plus a boot-time comparison of the mapped image size with the bootloader's `KERNEL_AND_MODULES` entry (`kernel image extent matches the bootloader memory-map entry (68 KiB)`). Both are recorded in ADR-0005 Amendment 2 (B3).
* **Evidence (2026-12-08):**
  * `make unit-test`: 35 passed, 0 failed (15 new paging tests incl. W^X rejection, huge/4K conflicts, out-of-frames atomicity, and a 30,000-step random run against a reference model).
  * `./scripts/qemu-test.sh`: boot-max PASS; boot-qemu64 XFAIL (now faults at `CR2 = 0xffff8000fee000f0`, the APIC spurious register in an unmapped page, after CR3 switch and `[TEST] paging ... PASS`); exc-de/gp/pf/df PASS; **exc-wx-text PASS (ErrC 0x3, CR2 inside .text)**; **exc-wx-rodata PASS (ErrC 0x3, CR2 inside .rodata)**; **exc-nx-exec PASS (ErrC 0x11, RIP == CR2 inside .data)**; `SUITE: OK`.
  * Serial: 8 HHDM ranges, kernel text 44 KiB / rodata 12 KiB / data 12 KiB mapped, 7 `[PREFLIGHT]` probes `ok`, `CR3 switched ... (root 0x108000); NX and WP enforced`, 16 `[TEST] paging` checks `PASS`.
  * `cargo build --release`: 0 warnings.
* **Not verified:** real hardware (D-01); machines with sparse/large (> 4 GiB) memory maps; 1 GiB pages (never created); behaviour with `EFER.NXE` unsupported (all x86_64 CPUs here have it; not checked via CPUID); framebuffer is mapped plain write-back, not write-combining (performance only).
* **Known limits:** Limine's bootloader-reclaimable memory (its old page tables, stack, responses) stays mapped and reserved; reclaiming it is deferred. The kernel still runs on Limine's stack.
* **Next:** step 3: map the APIC page uncached (PCD+PWT) and use it in `apic.rs`; `boot-qemu64` must flip from XFAIL to PASS.

---

### 📅 Entry 14: 2026-12-08 — Audit of Phases 1-3 so far; documentation brought up to date
* **Phase:** Documentation and verification only. No source files changed in this entry.
* **Method:** compared the claims in `PRD.md` and this log against the source; inspected ELF sections, git state and file sizes; booted QEMU headless and captured the framebuffer with the monitor's `screendump` (the first visual check of the display in any phase) and injected keystrokes with `sendkey`.
* **Verified for the first time (QEMU `-cpu max`, 2026-12-08):**
  * The framebuffer console renders correctly **after** the CR3 switch: banner, `[+] Frames:`, `[+] Paging: kernel-owned page tables active (W^X)` and the `#BP` lines are visible at 1280x800.
  * PS/2 keyboard: injected keys `z e n o` arrive through the ISR (`[KBD] key: ...`) with no exceptions, running on the new page tables.
* **Findings, now tracked as D-14 to D-20 in Section 3b:**
  1. Keyboard IRQ goes through the legacy PIC; no I/O APIC code exists, contrary to PRD 3.3 (risk on real hardware).
  2. `EFER.NXE` is enabled without a CPUID check (risk on old CPUs).
  3. Boot banner reports "12803 MB total physical RAM" on a 512 MiB VM because it sums reserved/MMIO ranges; non-ASCII characters render as blanks; the framebuffer scroll path is unexercised.
  4. Frame allocator cannot allocate contiguous/DMA-constrained memory (needed in Phase 5).
  5. The kernel still uses Limine's boot stack (no guard page).
  6. Framebuffer is write-back mapped; no CPUID probing for PAT/SMEP/SMAP/PCID.
  7. No git tags for verified phases.
* **Earlier claims to read with qualification (history not rewritten):** Entry 6's "510 MB usable RAM (out of 12803 MB total physical RAM)" overstates total RAM (finding 3); Entry 7's "legacy 8259 PIC masked" holds except IRQ1; Phase 2 "verified" holds for x2APIC under `-cpu max` only until Phase 3 step 3; the Phase 1 size metrics are superseded by Section 1.
* **Documentation updated:** Section 1 metrics, Section 3 tracker (Phase 2 PIC/keyboard notes, Phase 3 in progress), Section 3b (D-14 to D-20), new Section 3c (project-level open items), Section 4 (directory tree), Entry 9 title note.
* **Current evidence baseline:** `make unit-test` 35 passed; `./scripts/qemu-test.sh` 9 cases (boot-max PASS, boot-qemu64 XFAIL, exc-de/gp/pf/df PASS, exc-wx-text/wx-rodata/nx-exec PASS); `cargo build --release` 0 warnings.
* **Next:** Phase 3 step 3: map the APIC page uncached and fix the xAPIC path (`boot-qemu64` must flip XFAIL -> PASS).

---

### 📅 Entry 15: 2026-12-08 — Phase 3 Step 3: xAPIC MMIO Mapping; CPU Identification; NX Check (branch `feat/memory-management`)
* **Phase:** 3, step 3 of 4 (step 4, the heap, is NOT started). Also pays debt D-15 and the minimum of D-14.
* **ADR:** ADR-0005 Amendment 1 (A2, A4): the xAPIC page is mapped uncached and `boot-qemu64` flipped from XFAIL to PASS as required.
* **Built:**
  * `mm::paging::map_mmio(phys, len)`: maps device memory uncached (PCD+PWT), RW, NX into a dedicated 1 TiB MMIO window (`0xffffe00000000000`, bump-allocated, permanent mappings). Preserves the in-page offset; refuses ranges that overlap allocatable RAM (`mm::frame::is_pooled`), zero-length, overflowing and beyond-52-bit ranges. Generic, so Phase 5 NIC BARs can reuse it.
  * `apic.rs`: the xAPIC path now checks CPUID for an on-chip APIC, masks the APIC base with the 52-bit address mask, maps the page with `map_mmio`, and verifies it (`[TEST] apic-mmio`). The HHDM-based address that caused the Phase 2 `#PF` is gone. `init_apic` no longer takes an HHDM argument.
  * LINT0 is set to ExtINT (virtual wire) after the APIC is enabled, so the legacy 8259's keyboard IRQ stays deliverable on real chipsets (debt D-14, partial).
  * `arch/x86_64/cpu.rs` + `kcore/cpuid.rs`: CPU vendor, brand string and apic/x2apic/nx flags, printed at boot (`[ZenoOS] CPU: ...`) so a hardware log records exactly what booted. The old private `cpuid` helper in `apic.rs` was removed in favour of this one.
  * Boot refuses a CPU without NX with a clear panic message before any NX page table is built (D-15).
* **Bug found by the new self-test:** the first `map_mmio` rejected every valid range as `BadRange` because the 52-bit check used `!ADDR_MASK` (which includes the low 12 bits). Fixed to `(end - 1) >> 52`. Caught before anything depended on it.
* **`scripts/qemu-test.sh`:** `boot-qemu64` is now a plain PASS (it required "xAPIC MMIO", "(uncached, kernel-mapped)" and `[TEST] apic-mmio ... PASS`); `boot-max` requires `[TEST] apic-mmio ... SKIP`; new `kbd-max` / `kbd-qemu64` inject keys through the QEMU monitor and require every key to reach the ISR; new `no-nx` boots `-cpu qemu64,-nx` and requires the refusal message. The monitor socket lives in a short temp directory (macOS 104-byte socket path limit).
* **Evidence (2026-12-08):**
  * `make unit-test`: 40 passed, 0 failed (5 new `kcore::cpuid` tests).
  * `./scripts/qemu-test.sh`: 12 cases, all PASS: boot-max, boot-qemu64, kbd-max, kbd-qemu64, no-nx, exc-de, exc-gp, exc-pf, exc-df, exc-wx-text, exc-wx-rodata, exc-nx-exec; `SUITE: OK`.
  * Serial under `-cpu qemu64`: `xAPIC MMIO @ phys=0xfee00000 virt=0xffffe00000001000 (uncached, kernel-mapped)`, `LINT0 set to ExtINT`, `APIC timer calibrated: 628000 ticks / 10 ms`, `[TEST] apic-mmio ... PASS`, ticks through 3000 ms.
  * `cargo build --release`: 0 warnings.
* **Not verified:** real hardware (D-01). Whether setting LINT0 helps real chipsets cannot be shown in QEMU, whose virtual wire works regardless. The `-cpu qemu64` model is AMD-flavoured; Intel xAPIC-only parts are untested. Behaviour when firmware leaves the APIC base MSR at a non-default address is untested (the code uses the MSR value, not a constant).
* **Next:** step 4: hand-written kernel heap (4 MiB, `GlobalAlloc`, free-list with coalescing), then the Phase 3 review requested by the owner (everything from the start through Phase 3), then the D-16 console fixes before the hardware test.

---

### 📅 Entry 16: 2026-12-10 — Phase 3 Step 4: Kernel Heap (branch `feat/kernel-heap`, stacked on `feat/memory-management`)
* **Phase:** 3, step 4 of 4. **All four Phase 3 steps are now implemented.** Formal sign-off is deliberately held until the full review of Phases 1-3 that the owner asked for. No `phase-3-verified` tag has been created.
* **ADR:** ADR-0005 Amendment 1 (A1 hand-written heap, A3 lock order as corrected by Amendment 2).
* **Built:**
  * `src/kcore/heap.rs` (hardware-free): `FreeListHeap`, an address-ordered intrusive free list (nodes live inside free blocks, 16-byte granularity). First-fit with block splitting, any power-of-two alignment (leading padding stays allocatable), coalescing with both neighbours, and a validating `dealloc` that rejects out-of-region, misaligned and overlapping (double-free) blocks without touching the list.
  * `src/mm/heap.rs`: 4 MiB region at `0xffffc00000000000`, each page backed by a separately allocated frame and mapped RW+NX through the kernel page tables; `#[global_allocator]` behind the interrupt-disabling spinlock; the pages immediately before and after the region are unmapped guard pages. `GlobalAlloc::alloc` returns null on exhaustion (callers can use `try_reserve`); an unhandled failure panics with the allocator's message; an invalid free panics with the pointer and error.
  * `main.rs`: `extern crate alloc`; the heap initialises right after the paging self-test and runs `[TEST] heap` (16 checks).
  * Cargo features `selftest-heap-guard` and `selftest-oom`.
* **Design points:** lock order heap -> page tables -> frames (Amendment 2); the heap is never used from an ISR; no external dependency was added.
* **Evidence (2026-12-10):**
  * `make unit-test`: 52 passed, 0 failed (12 new heap tests incl. all six free-order coalescing cases, alignment splitting, exhaustion, double-free/bad-pointer rejection with no state change, and a 20,000-step random alloc/free run that checks content integrity, non-overlap and exact byte accounting).
  * `./scripts/qemu-test.sh`: 14 cases, all PASS (boot-max, boot-qemu64, kbd-max, kbd-qemu64, no-nx, exc-de/gp/pf, exc-heap-guard, exc-oom, exc-df, exc-wx-text, exc-wx-rodata, exc-nx-exec); `SUITE: OK`.
  * Serial: `Kernel heap: 4096 KiB at 0xffffc00000000000`; 16 `[TEST] heap:` checks `ok` covering `Box<u64>`, `Vec<u8>` to 10,000 elements, `Box<[u64]>`, `String`/`format!`, a 300-entry `BTreeMap`, 4 KiB-aligned allocation, a 3,000-step churn, `try_reserve` failure beyond the heap, a 3 MiB reservation succeeding then a second one failing then succeeding after the first is freed, guard pages unmapped, pages RW+NX, and everything coalescing back to one free block.
  * `exc-heap-guard`: writing one byte past the heap faults, `ErrC 0x2`, `CR2 = 0xffffc00000400000` (exactly the heap end). `exc-oom`: `memory allocation of 8388608 bytes failed` as a controlled panic with no exception dump.
  * `cargo build --release`: 0 warnings.
* **PRD Phase 3 gate check:** "Allocating dynamic structures (`Vec<u8>`, `Box<[u64]>`, `String`) works without panics" is met in QEMU; "out-of-memory states are gracefully trapped" is met (recoverable via `try_reserve`; unhandled OOM is a controlled panic). ADR-0005 A4 items met: boot-qemu64 PASS, frame allocator, W^X, heap, regression of exc-* cases. **Not met:** the smoke boot on named physical hardware (D-01).
* **Not verified:** real hardware; heap behaviour under interrupt load (nothing allocates from ISRs by design); heap size is fixed (no growth).
* **Debt:** D-04 and D-09 PAID. Still due before Phase 4 starts: D-02 (ISR logging ring buffer), D-03 (per-CPU-ready scheduler state, a design rule), D-06 (owner review of ADRs 0002, 0003, 0006), D-18 (kernel stack with guard page). Before the hardware test: D-14 remainder, D-16.
* **Next:** (1) owner-requested review of everything from the start through Phase 3; (2) D-16 console fixes; (3) pay the Phase 4 pre-requisites above; (4) Phase 4 design (ADR for process/thread model, TCB and context switch).

---

### 📅 Entry 17: 2026-12-10 — Review of Phases 1-3 (code, tests, docs); findings fixed (branch `fix/review-findings-and-console`)
* **Phase:** Review requested by the owner before Phase 4. Scope: every source file, the linker script, the Makefile and test harness, `PRD.md`, `AGENTS.md`, the ADRs and this log, checked against each other and against running behaviour.
* **Method:** read the code with the question "what happens on real hardware and on the second fault"; compared claims to behaviour; wrote a failing test before each fix where possible; confirmed display behaviour with QEMU `screendump`.
* **Findings fixed (all with evidence below):**
  1. `exception_stub` clobbered all caller-saved registers and never restored them (D-22). New test `[TEST] exception-regs` **failed on the old code**, passes now.
  2. Timer and keyboard interrupt stubs called Rust with RSP misaligned by 8 (D-22).
  3. No IDT entries for spurious interrupts (APIC `0xFF`, 8259 `0x27`, `0x2F`): the first one on real hardware would have halted the machine (D-14). Handlers added; QEMU case `spurious`.
  4. Serial driver could hang forever without a UART (D-21). Presence detection + bounded wait; QEMU case `no-serial`.
  5. Panic and exception handlers printed through the console lock (deadlock risk) and the panic handler printed twice on serial (D-02, D-16). New `kprintln_nowait!` and `Spinlock::try_lock`.
  6. Console: UTF-8 bytes shown as blanks; scroll path never exercised (D-16). `kcore::text` + char-wise writer; QEMU case `console-scroll` (plus manual screenshot review: after 120 lines, lines 045-119 fill the screen, top-anchored, inside the margins).
  7. Boot banner reported 12803 MB "total physical RAM" on a 512 MiB VM (D-16). Now RAM-backed types only.
  8. Stale statements in README, `docs/zeno/10_LONG_TERM_ROADMAP.md` and `REQUIREMENT_TRACEABILITY.md` updated.
* **Reviewed and found sound (evidence in earlier entries):** frame allocator (two-bit pool design, host-tested incl. a random reference model), page-table logic and W^X enforcement, CR3 switch pre-flight, `map_mmio`, heap allocator and its guard pages, GDT/TSS/IST1 `#DF` path, the spinlock after its fix, the Limine request cross-checks.
* **Not fixed, deliberately (see Section 3b):** I/O APIC and ACPI MADT parsing (D-14 remainder); ISR log ring buffer (D-02); kernel stack with guard page (D-18); contiguous DMA frames (D-17); write-combining framebuffer (D-19). None blocks the hardware smoke test, except that the keyboard may not work on real chipsets (D-14).
* **Limits of this review:** one reviewer (the same agent that wrote most of the code), QEMU only, no real hardware, no formal verification. A fresh pair of human eyes and the HP g6 boot would catch classes of problems this could not. LINT0/ExtINT behaviour and a missing UART whose port reads `0x00` cannot be reproduced in QEMU.
* **Evidence (2026-12-10):** `cargo build --release` 0 warnings; `make unit-test` 58 passed; `./scripts/qemu-test.sh` 17/17 PASS: boot-max, boot-qemu64, kbd-max, kbd-qemu64, no-serial, console-scroll, spurious, no-nx, exc-de, exc-gp, exc-pf, exc-heap-guard, exc-oom, exc-df, exc-wx-text, exc-wx-rodata, exc-nx-exec; `SUITE: OK`. Kernel ELF 184 KB (unstripped), ISO 4.3 MiB, ~5,100 lines of Rust (~1,900 in `kcore`).
* **Phase 3 status:** implemented and passing every QEMU gate; formal sign-off (and a `phase-3-verified` tag) still waits for the owner's decision and the hardware smoke test (D-01).
* **Next:** (1) owner reviews ADRs 0001-0004 and 0006 (D-06); (2) Phase 4 prerequisites: D-02 ring buffer, D-03 design rule, D-18 kernel stack; (3) Phase 4 ADR (process/thread model); (4) hardware smoke test when the HP g6 is available.

---

### 📅 Entry 19: 2026-12-11 — ADR amendments from the review (delegated decisions)
* ADR-0002 A1: capability denial returns an error code (`EPERM`/`EINVAL`) plus an audit record; never a fault. ADR-0006 A1: Guardian is a separate minimal Ring 3 service, not kernel and not `zenod`. ADR-0006 A2: exception policy by saved CS (RPL 0 halt, RPL 3 terminate process); Phase 6 deliverable with fault-injection tests. Decided by Claude under the owner's delegation; owner may overrule. Docs only: no code changed, no tests run.

### 📅 Entry 18: 2026-12-11 — ADR review (D-06) and kernel stack guard (D-18) (branch `feat/kernel-stack-guard`)
* **ADR review:** the owner delegated the review of ADRs 0001-0004 and 0006 to Claude. Review notes were appended to each ADR (commit on `fix/review-findings-and-console`). No decision reversed. Open points: 0002 denial should be an error code, not a fault; 0006 does not say where Guardian runs (recommended: separate Ring 3 service) and the exception policy for Ring 3 faults is not yet implemented. Not an independent review.
* **D-18:** boot now moves onto a kernel-owned 64 KiB stack with unmapped guard pages (`src/mm/stack.rs`). `exc-stack-guard` proves an overflow is reported as #DF (RSP in the guard page) instead of corrupting memory.
* **Evidence:** `cargo build --release` 0 warnings; `make unit-test` 58 passed; `./scripts/qemu-test.sh` 18/18 PASS, SUITE: OK.
* **Hardware work deferred:** the HP g6 is about a week away; D-01/D-14 wait.
* **Remaining before Phase 4:** D-02 (ISR log ring buffer), D-03 (scheduler state design rule), then a Phase 4 ADR.
* **Not verified:** real hardware; stack depth needs under load (64 KiB is a guess, no measurement).

## 3. Phase-Wise Progress Tracker

- [x] **Phase 0: Pre-study & Architectural Pivot** *(Completed: 2026-11-04)*
  - [x] Evaluated initial 16-bit real-mode FAT12 assembly bootloader.
  - [x] Approved pivot to 64-bit Rust (`no_std`) + Limine bootloader.
  - [x] Formulated PRD and Master Memory context.

- [x] **Phase 1: 64-bit Kernel Bootstrap & Limine Integration** *(Completed: 2026-11-04)*
  - [x] Initialize Cargo project with `x86_64-unknown-none` target and low-storage profile.
  - [x] Configure pure `no_std` `limine` protocol requests (Base Revision, Framebuffer, HHDM, Memmap).
  - [x] Implement `_start()` kernel entry point in Rust (`src/main.rs`).
  - [x] Implement UART 16550 Serial logging (`src/serial.rs`) and Framebuffer console writer (`src/writer.rs`, `src/font.rs`).
  - [x] Implement interrupt-safe `Spinlock<T>` (`src/sync.rs`).
  - [x] Create automated build script (`Makefile`) producing a hybrid UEFI/BIOS ISO.
  - [x] Verified full boot in QEMU: 1280x800 @ 32bpp framebuffer, HHDM mapping, and memory map enumeration.

- [x] **Phase 2: Core Hardware & Interrupt Subsystem** *(Completed: 2026-11-17)*
  - [x] Global Descriptor Table (GDT) & Task State Segment (TSS) for double fault stack isolation.
  - [x] Interrupt Descriptor Table (IDT) for all 32 x86 CPU exceptions.
  - [x] Exception handlers with formatted crash dumps (Divide by Zero, Page Fault, GPF).
  - [x] Remap and mask the legacy 8259 PIC **except IRQ1 (keyboard), which still goes through the PIC** (see D-14); initialize Local APIC (x2APIC; the xAPIC MMIO path was broken until Phase 3 step 3, 2026-12-08, Entry 15).
  - [x] APIC Timer calibration for periodic system ticks (~100 Hz).
  - [x] PS/2 Keyboard interrupt driver for interactive console typing. *(Verified 2026-12-08 under QEMU `-cpu max` by injecting keys through the monitor: `[KBD] key: z e n o`, no exceptions. Not verified on real hardware.)*

- [ ] **Phase 3: Physical & Virtual Memory Management** *(IMPLEMENTATION COMPLETE 2026-12-10, all four steps; formal sign-off waits for the owner-requested full review of Phases 1-3; branch `feat/kernel-heap`)*
  - [x] Physical Frame Allocator (Bitmap Allocator from Limine memory map). *(2026-12-08, Entry 12)*
  - [x] Virtual Memory Paging manager using Limine HHDM. *(kernel-owned page tables + W^X, 2026-12-08, Entry 13)*
  - [x] Kernel Heap Allocator enabling `alloc` (`Box`, `Vec`, `String`, `BTreeMap`). *(Hand-written free-list, no crate, 2026-12-10, Entry 16.)*

- [ ] **Phase 4: Preemptive Multitasking & Context Switching**
  - [ ] Process/Thread control block (TCB).
  - [ ] Assembly context switcher (`switch_context`).
  - [ ] Preemptive Round-Robin scheduler driven by APIC timer.
  - [ ] Synchronization primitives (Mutexes, Channels).

- [ ] **Phase 5: PCI Enumeration, Drivers & Networking**
  - [ ] PCI Bus scanner to identify Ethernet NIC (Intel e1000 / Realtek RTL8139).
  - [ ] Network card driver with DMA descriptor rings.
  - [ ] Integration of `smoltcp` in `#![no_std]` mode.
  - [ ] Embedded HTTP / Echo server listening on LAN.

- [ ] **Phase 6: Userspace, Capabilities & Jarvis Daemon Interface**
  - [ ] User mode transition (Ring 3) via `syscall` / `sysret`.
  - [ ] Capability-based security model.
  - [ ] IPC socket for privileged system services.
  - [ ] Interface to local Ollama / LLM agent.

---

## 3b. Technical Debt Register & Checkpoints

*Created 2026-11-28 (Entry 9). Cost estimates are engineering judgement, not measurements. An item is only marked `PAID` with evidence (test output or hardware log) recorded in a log entry. Review this table at the start and end of every phase; a phase must not start while an item whose **Due** is that phase is `OPEN`, unless the project owner records a deferral.*

| ID | Debt | Cost if deferred | Due (must be paid before) | Planned fix | Status |
|---|---|---|---|---|---|
| D-01 | **No physical-hardware testing.** All evidence is QEMU. APIC/PIT behaviour, framebuffer-only debug output (laptops rarely have COM1) and the RTL8111 NIC (Phase 5) are unvalidated. | **High.** A first boot after several phases can fail in many independent ways at once. | Smoke boot after **Phase 3**; NIC validation in **Phase 5** | Boot the ISO on one named laptop; record model, CPU, firmware mode (UEFI/BIOS) and result in `memory.md`. **Candidate:** owner's old HP Pavilion **g6 series** (4 GB RAM; roughly 2011-2013, Intel Core 2nd/3rd gen or AMD A/E-series variants; product number, CPU and BIOS/UEFI mode not yet recorded; the boot log now prints the CPU line, so the first hardware test records it automatically); available when the owner is next at home. **2026-12-11:** owner confirmed the laptop is about a week away; all hardware-dependent work (D-01 smoke boot, D-14 keyboard check, recording product number/CPU/BIOS mode) is deferred until then and is not blocking software work. The development Mac is arm64 and cannot be a target. | OPEN |
| D-02 | **ISR logging.** `apic_timer_handler` prints to serial from interrupt context (1/s). **2026-12-08 finding:** the `Spinlock` did NOT disable interrupts (PRD 3.4 and this log claimed it did); fixed in `9384670` with a boot self-test. Serial output takes no lock, so the timer ISR cannot deadlock today; the exception handlers print via `kprintln!` (console lock), so a fault while the console lock is held would still deadlock. | **High** once a preemptive scheduler exists: deadlock or jitter if a task holds the serial lock when the timer fires. | **Phase 4** start | Lock-free ring-buffer log written by ISRs, drained from the idle loop. **2026-12-10 (partial):** the exception and panic paths no longer take the console lock blockingly (`kprintln_nowait!`, `Spinlock::try_lock`), so a fault while the console lock is held can no longer deadlock. The lock-free ISR log ring buffer is still due at Phase 4 start. | PARTIAL (deadlock paths fixed; ring buffer open) |
| D-03 | **Single-core design.** BSP only; APIC timer calibrated once against the PIT; no per-CPU data. | **Medium-High.** Global "current task" style state is costly to untangle later. | Design rule in **Phase 4** (no SMP bring-up required) | Keep scheduler/current-task state behind an accessor that can become per-CPU. | OPEN |
| D-04 | **~~No kernel-owned memory protection~~ PAID 2026-12-08 (Phase 3 steps 1-4).** Kernel-owned W^X page tables, NX, write-protect, xAPIC mapping and a guarded heap are in place. Evidence: Entries 12-16; QEMU cases boot-qemu64, exc-wx-text, exc-wx-rodata, exc-nx-exec, exc-heap-guard, exc-oom. Real hardware still unverified (D-01). | - | - | - | PAID |
| D-05 | **Hand-written Limine bindings**, unaudited vs spec; handshake continues with a warning if base revision is unsupported. New requests are needed (kernel address, modules, RSDP, maybe SMP). | **Medium.** Subtle ABI mistakes are hard to diagnose (Phase 1's constant-folding bug was this class). | Each new request, when added | Check each struct against the Limine spec; use volatile reads; add a boot assertion per request. Executable-address request added 2026-12-08 and cross-checked at boot (virtual base equals the linker's, image fits the memory-map entry). | OPEN (ongoing) |
| D-06 | **ADRs 0001-0006 unreviewed.** Marked ACCEPTED but drafted during the documentation audit; owner confirmation outstanding. 0002 (capabilities) and 0003 (initramfs) are hard to reverse. | **Medium**, asymmetric: cheap to review now, costly to rework after Phase 6. | 0005 before **Phase 3**; 0002/0003/0006 before **Phase 4** | Project owner reviews each ADR; record the decision and date in the ADR and here. **ADR-0005 reviewed 2026-11-28: accepted with Amendment 1.** 0001-0004 and 0006 still pending. **2026-12-11:** owner delegated the review to Claude; review notes appended to each ADR (no decision reversed; open points: 0002 error-vs-fault on denial, 0006 where Guardian runs and Ring 3 vs Ring 0 exception policy). Not an independent review; the owner may still overrule. | PAID-DELEGATED (owner may re-review) |
| D-07 | **Fatal faults always halt.** Correct for kernel faults; a Ring 3 fault must kill only the process (ADR-0006). | **Medium**, planned work. | **Phase 6** | Per-process fault handling in the exception path once Ring 3 exists. | OPEN (planned) |
| D-08 | **Panic handler prints only the message.** PRD §2.1 promises stack traces and register state; exception dumps have registers but no backtrace. | **Low.** A few hours; value rises with Phase 4 debugging. | First hard-to-debug panic, or **Phase 4** | `-C force-frame-pointers`, frame-pointer stack walker, register dump in the panic path. | OPEN |
| D-09 | **No host-side unit tests**; only in-QEMU checks. | **Low-Medium.** Pure-logic bugs (bitmap, free list) take longer to find by booting. | **Phase 3** (design for it) | Keep allocator/bitmap logic hardware-free so it can be unit-tested on the host. **Harness in place 2026-12-08** (`src/kcore` lib crate, `make unit-test`, 6 tests passing); allocator/bitmap tests land with Phase 3 step 1. **All Phase 3 pure logic now has host tests:** frame allocator (14), page tables (15), heap (12), CPUID decoding (5), addresses (6); 52 total. | PAID |
| D-10 | **Unmeasured targets** (boot < 50 ms, kernel RAM < 16 MB, ISO < 15 MB, build cache < 300 MB). | **Low** engineering cost; credibility risk if cited. | Before any public performance claim | Define measurement method and hardware, then measure. | OPEN |
| D-11 | **No licence.** README says "to be decided". | **Low** technically; relicensing is painful once outside contributions exist. | Before accepting any external contribution / first release | Project owner chooses a licence. | OPEN |
| D-12 | **PS/2 keyboard only** (Scancode Set 1). No USB HID. | **Low** for the headless-server target. | Only if the target machine lacks PS/2 emulation | Defer; USB stack is a separate large effort. | ACCEPTED RISK |
| D-13 | **Stale documentation facts:** Entry 6 `timeout: 3` vs `limine.conf` `timeout: 0`; Section 1 size metrics (13 KB / <100 KB) vs ~78 KB kernel ELF today; "Jarvis" naming in PRD and this file. | **Low.** | Next docs pass | Correct in a dated note; do not rewrite history. | OPEN |
| D-14 | **Keyboard uses the legacy 8259 PIC** (IRQ1 left unmasked, EOI sent to the PIC); there is no I/O APIC code. PRD 3.3 says hardware IRQs are routed through the I/O APIC and Local APIC. With the Local APIC enabled, real chipsets may not deliver 8259 interrupts (needs LINT0 in ExtINT mode or I/O APIC redirection); QEMU's virtual wire hides this. | **Medium-High on real hardware:** possibly no keyboard on the first hardware test; Phase 5 NIC interrupts need real routing anyway. | Acknowledge at the **D-01 hardware test**; I/O APIC by **Phase 5** | Parse ACPI MADT, program the I/O APIC redirection entry for IRQ1, drop the PIC dependency; at minimum unmask LINT0 as ExtINT before the first hardware test. **2026-12-08 (partial):** LINT0 is now set to ExtINT (virtual wire) after the APIC is enabled, and keyboard injection is tested under both APIC modes in QEMU (`kbd-max`, `kbd-qemu64`). QEMU's virtual wire works with or without that write, so whether it fixes real chipsets is **unverified**. Still missing: I/O APIC support and ACPI MADT parsing. **2026-12-10:** spurious interrupts (APIC `0xFF`, 8259 `0x27`/`0x2F`) now have handlers; before this, the first spurious interrupt on real hardware would have halted the machine. Tested with `spurious`. | PARTIAL (LINT0 + spurious done; I/O APIC open) |
| D-15 | **~~No CPUID check before enabling `EFER.NXE`~~ PAID 2026-12-08.** `arch::x86_64::cpu::identify()` decodes CPUID (host-tested in `kcore::cpuid`); boot now panics with a clear message if the CPU lacks NX, before building any NX page tables. Evidence: QEMU case `no-nx` (`-cpu qemu64,-nx`) passes: `nx=false`, `this CPU lacks the NX (no-execute) bit; ZenoOS requires it for W^X page tables`, no exception dump. | - | - | - | PAID |
| D-16 | **~~Boot banner and console inaccuracies~~ PAID 2026-12-10.** RAM is now reported as RAM-backed types only (`510 MiB usable, 511 MiB RAM-backed`); the console draws one glyph per *character* via `kcore::text::console_byte` (6 host tests) so em dashes and arrows no longer vanish; scrolling is tested (`console-scroll`: 120 lines, screendump check, and a visual check of the screenshot); panic messages print once on serial. | - | - | - | PAID |
| D-17 | **No contiguous or DMA-constrained frame allocation.** PRD 3.2 requires contiguous physical memory for NIC DMA; `FrameBitmap` hands out single frames only. | **Medium** | **Phase 5** | Add `alloc_contiguous(count, align, max_addr)` to `kcore::frame` with host tests. | OPEN |
| D-18 | **Kernel still runs on Limine's boot stack** (in bootloader-reclaimable memory, ~1 MiB of it in QEMU, kept mapped and reserved); no guard page. | **Medium** (stack overflow corrupts memory silently). | **Phase 4** (per-task stacks) | Allocate a kernel stack with an unmapped guard page and switch to it; reclaim bootloader memory once Limine data is no longer needed. | **PAID 2026-12-11:** `src/mm/stack.rs` maps a 64 KiB stack of fresh frames at `0xffffd00000000000` with unmapped guard pages on both sides; boot switches to it after the heap (`boot_on_kernel_stack`). Evidence: `[TEST] kernel-stack-guard` PASS; new QEMU case `exc-stack-guard` (recursion overflow -> #DF on IST1). 18/18 QEMU cases, 58 unit tests, 0 warnings. |
| D-19 | **Framebuffer mapped write-back, not write-combining** (no PAT setup); no CPUID probing for PAT/PGE/SMEP/SMAP/PCID. | **Low** (speed, hardening). | Later; SMEP/SMAP by **Phase 6** | Program PAT and map the framebuffer WC; probe and enable SMEP/SMAP when Ring 3 exists. | OPEN |
| D-20 | **No git tags for verified phases;** only `phase-0/1/2` branches exist. | **Low** | Next verified phase | Tag verified commits (`phase-1-verified`, `phase-2-verified`, then Phase 3). | OPEN |
| D-21 | **Serial driver could hang the kernel on a machine without a UART.** `write_byte` waited forever for the transmitter; many laptops (the HP g6 likely) have no COM1, and a bus that returns `0x00` for that port would have hung the first message. | **High on laptops** (kernel hang before any output). | **PAID 2026-12-10** | Scratch-register presence test, serial disabled if absent, bounded wait, an on-screen notice. QEMU case `no-serial` (`-nodefaults`, no UART) passes; a bus returning `0x00` cannot be reproduced in QEMU. | PAID (QEMU only) |
| D-22 | **Interrupt stubs.** `exception_stub` clobbered every caller-saved register (`pop rdi` before saving anything) and never restored them on return; the timer/keyboard stubs called Rust with RSP misaligned by 8. | **Medium** (silent register corruption on `#BP`; ABI violation, latent because SSE is disabled). | **PAID 2026-12-10** | Stubs rewritten: save/restore all caller-saved registers, realign the stack. New boot test `[TEST] exception-regs` failed on the old code and passes now. | PAID |

**Paid so far (see Entries 9, 11 and 17):** panic handler re-ran init code; PRD Phase 2 gate wording; no automated test; `make run` only used `-cpu max`; fatal-exception handlers and `#DF`/IST1 untested; misleading boot banner; 10 compiler warnings (incl. 6 `static_mut_refs` soundness lints).

---

## 3c. Project-Level Open Items (not kernel code)

*As of 2026-12-08. These are repository/process items that are easy to forget; none block Phase 3.*

| Item | State |
|---|---|
| Licence (D-11) | Undecided; README says "to be decided". Needed before outside contributions or a release. |
| Build/install instructions and CI | README says "coming soon". A CI job should run `make unit-test` and `make test` (needs Limine assets and QEMU on the runner). |
| README status section | Stale: says ~1,700 lines and Phase 3 next. Refresh when Phase 3 completes. |
| GitHub About text and topics | A 347-character description and topic list were proposed on 2026-11-28; application to the repository is not confirmed. |
| ADR review (D-06) | 0005 reviewed and amended (Amendments 1 and 2). 0001-0004 and 0006 still need owner review (before Phase 4). |
| First hardware target (D-01) | Owner's old HP Pavilion g6 series (4 GB RAM); the owner does not have it with them. Still to record: product number, CPU, firmware mode (UEFI/BIOS) and Secure Boot state. D-15 is paid; D-14 (keyboard routing, I/O APIC) and D-16 (banner/console) should be addressed first. |
| Phase 3 PRs | Owner raised the PR for `feat/memory-management` (steps 1-3) on 2026-12-10; GitHub could not merge it at the time (platform issues). `feat/kernel-heap` (step 4) is stacked on it and merges cleanly afterwards because earlier PRs were merge commits. |
| Empty documentation directories | `docs/zeno/decisions/` and `docs/zeno/diagrams/` exist locally but are empty and untracked (git ignores empty directories); nothing references them. |

---

## 4. Current Directory Structure
*Updated 2026-12-08. Keep this in sync when files are added.*
```text
ZenoOS/
├── .cargo/
│   └── config.toml          # Target: x86_64-unknown-none + kernel code model + linker args
├── architecture/
│   └── decisions/           # ADRs 0001-0006 (0005 has Amendments 1 and 2) + README
├── docs/
│   └── zeno/                # Zeno documentation pack: 00-10 manuals, README, GLOSSARY,
│                            #   REQUIREMENT_TRACEABILITY, ADR_TEMPLATE
├── legacy/                  # Archived 16-bit FAT12 assembly bootloader
├── scripts/
│   ├── qemu-test.sh         # Headless QEMU regression suite (17 cases), `make test`
│   └── screen_check.py      # Counts text lines in a QEMU screendump (scroll / no-serial checks)
├── src/
│   ├── arch/
│   │   ├── mod.rs
│   │   └── x86_64/
│   │       ├── mod.rs
│   │       ├── apic.rs      # Local APIC/x2APIC, xAPIC via map_mmio, LINT0 ExtINT, PIC remap, PIT calibration, MSR helpers
│   │       ├── cpu.rs       # CPUID wrapper and CPU identification (vendor, brand, apic/x2apic/nx)
│   │       ├── gdt.rs       # 64-bit GDT, TSS, IST1 double-fault stack
│   │       └── idt.rs       # 256-entry IDT, exception stubs + crash dump (with CR2), keyboard IRQ
│   ├── kcore/               # Hardware-free, host-testable library crate `kcore` (`make unit-test`)
│   │   ├── lib.rs
│   │   ├── addr.rs          # Overflow-checked page-address arithmetic
│   │   ├── cpuid.rs         # CPUID feature/vendor/brand decoding
│   │   ├── frame.rs         # Two-bit (used + pool) bitmap frame allocator core
│   │   ├── heap.rs          # Free-list heap allocator core (split, coalesce, double-free detection)
│   │   ├── paging.rs        # 4-level page-table logic, W^X enforced at map time
│   │   └── text.rs          # Unicode -> console glyph mapping (one glyph per character)
│   ├── mm/                  # Kernel memory management (Phase 3)
│   │   ├── mod.rs           # Lock order: heap -> page tables -> frames
│   │   ├── frame.rs         # Frame allocator wrapper: memmap parsing, lock, boot self-test
│   │   ├── heap.rs          # Kernel heap: 4 MiB guarded region, #[global_allocator], boot self-test
│   │   └── paging.rs        # Kernel page tables: build, pre-flight, CR3 switch, map_mmio, live self-test
│   ├── font.rs              # Embedded 8x8 ASCII glyph bitmap font
│   ├── limine.rs            # Pure Rust Limine protocol definitions (incl. executable address)
│   ├── main.rs              # Kernel entry (_start), boot order, panic handler, selftest-* features
│   ├── serial.rs            # 16550 UART serial driver (COM1: 0x3F8)
│   ├── sync.rs              # Spinlock<T> that disables interrupts while held (+ self-test)
│   └── writer.rs            # Framebuffer console writer
├── AGENTS.md                # Instructions and invariants for AI coding agents
├── Cargo.toml               # [lib] kcore, selftest-* features, low-storage profile; no dependencies
├── Makefile                 # build / iso / run / test / unit-test; FEATURES=... passthrough
├── PRD.md                   # Product requirements and OS phase plan
├── README.md                # Public project overview
├── limine.conf              # Bootloader configuration
├── linker.ld                # Higher-half linker script with section symbols; .got inside .data
└── memory.md                # Living documentary and context anchor (this file)
```

---

## 5. Instructions for Future AI Agents
1. **Never guess past architectural decisions** — Refer to the logbook above.
2. **Never add external dependencies without checking storage impact** — Keep build artifacts minimal.
3. **Always verify code via QEMU before marking any step complete.**
4. **Append a new timestamped log entry to Section 2 whenever you complete a task or phase.**
5. **Check Section 3b (Technical Debt Register) before starting a phase.** Do not start a phase while an item due at that phase is `OPEN` without a recorded owner deferral. Mark an item `PAID` only with evidence, and update the register when you add debt.
6. **Run `make unit-test` (host) and `make test` (`scripts/qemu-test.sh`, QEMU) before and after OS changes.**
7. **Keep Section 4 (directory tree) and Section 3c (project-level open items) current.** Headless serial tests do not prove the display works: capture the framebuffer (QEMU monitor `screendump`) when console output changes. `XFAIL` is a documented known failure; `XPASS` or `FAIL` fails the suite.
