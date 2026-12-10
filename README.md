<div align="center">

# ZENO

### A persistent digital intelligence, and the operating system being built to run it.

*One identity. One memory. Every device. Always accountable.*

![Language](https://img.shields.io/badge/language-Rust-b7410e)
![no_std](https://img.shields.io/badge/kernel-no__std-informational)
![Arch](https://img.shields.io/badge/arch-x86__64-blue)
![Bootloader](https://img.shields.io/badge/boot-Limine-8a2be2)
![Dependencies](https://img.shields.io/badge/kernel%20dependencies-0-brightgreen)
![Status](https://img.shields.io/badge/status-early%20development-orange)

</div>

---

## Meet Zeno

Zeno is a personal AI built to be a **character, not a chatbox**: a single, continuous presence that knows how you work, remembers what matters, speaks like a colleague, and gets things done on your behalf. It is conversational and voice-first. It is dry-witted when the moment allows and serious when it doesn't. It coordinates tools, models and devices behind one stable identity, so you talk to Zeno and not to a pile of separate assistants.

What makes Zeno different is not how capable it is. It is **how it is governed.**

> An AI that can act on your behalf is only as trustworthy as the system that limits it.

Most assistants bolt an AI onto an operating system that was never designed to contain one. Zeno takes the opposite approach: the AI and the OS are designed together, and every action Zeno takes passes through deterministic, auditable, revocable permission checks that the AI itself cannot override.

## The idea in four lines

1. **Zeno proposes. Policy decides.** Model output is treated as untrusted. A language model can ask for an action; it can never grant itself the authority to take it.
2. **Permission before power.** Narrow capabilities, explicit scopes, expiry and revocation. Nothing is ambient.
3. **Nothing hidden.** Every consequential action leaves an audit trail. Perception is visible, scoped and revocable. There is no covert recording and no silent surveillance.
4. **The kernel never depends on the AI.** No inference, no prompts and no natural-language reasoning run in Ring 0. If Zeno crashes, the machine does not.

## What Zeno is meant to do

These are the product goals. See [Status](#status) for what exists today.

| Pillar | Intent |
|---|---|
| **Identity & companionship** | A stable personality and continuous memory across sessions and devices, with a user-approved tone and no pretending to be human. |
| **Situational awareness** | Context drawn only from sources you explicitly authorise (a selected window, a calendar, a shared document), never universal surveillance. |
| **Voice-first interaction** | Speak naturally, interrupt, clarify. Text and visual confirmation always remain for anything that matters. |
| **Decision intelligence** | Plans and executes routine work within granted authority, and asks when risk is high, intent is ambiguous or another person is affected. |
| **Personal assistant** | Email, calendar, research, bookings and files through official APIs, with results verified and logged. |
| **Guardian** | User-triggered SOS and trusted-contact escalation, handled by deterministic, tested workflows. An LLM is never the sole detector or dispatcher in an emergency. |
| **Sentinel** | Defensive security for systems you own or are authorised to test: inventory, anomaly analysis, reversible containment. No unauthorised access, ever. |
| **Engineering partner** | Understands your repositories, runs tests, never claims a build passed without running it. |
| **Universal presence** | One identity across ZenoOS, macOS, Windows, Linux, Android, iOS and future hardware, with honest handling of what each platform allows. |

## Architecture

```
            You (voice · text · devices · sensors)
                          │
        ┌─────────────────▼─────────────────┐
        │   Zeno Nodes  — platform adapters │   macOS · Windows · Linux · Android · iOS · ZenoOS
        └─────────────────┬─────────────────┘
        ┌─────────────────▼─────────────────┐
        │   Zeno Core — portable brain      │   identity · memory · planning · model routing
        │                                   │
        │   Policy engine + Action broker   │   deterministic · outside the model's control
        └─────────────────┬─────────────────┘
                          │  capability-checked, audited
        ┌─────────────────▼─────────────────┐
        │  Specialist agents · Tools · APIs │   least privilege · bounded · supervised
        └───────────────────────────────────┘

        ┌───────────────────────────────────┐
        │  ZenoOS (Ring 3): zenod + services│
        ├───────────────────────────────────┤
        │  ZenoOS (Ring 0): small, deterministic Rust kernel, no AI │
        └───────────────────────────────────┘
```

| Name | Role |
|---|---|
| **Zeno** | The user-facing identity: personality, memory, judgement, accountability. |
| **Zeno Core** | The portable runtime that implements identity, policy, memory and orchestration. |
| **ZenoOS** | A from-scratch operating system giving Zeno a secure native home. |
| **Zeno Nodes** | Adapters that give Zeno presence on existing operating systems and devices. |
| **Zeno Agents** | Bounded specialists (code, research, security, life admin) that serve the one identity. |

Zeno Core is developed on a normal host OS first, so product logic is not blocked on kernel progress. ZenoOS grows in parallel and meets it through versioned contracts.

## ZenoOS

ZenoOS is a **64-bit x86_64 operating system written from scratch in Rust (`#![no_std]`)**, booted by the [Limine](https://github.com/limine-bootloader/limine) protocol on UEFI and BIOS. The goal is a minimal, memory-safe foundation whose security boundaries are real, so that an autonomous agent can run on it without being trusted.

- **Memory-safe by construction.** `unsafe` is kept minimal and documented with safety invariants.
- **Zero external kernel dependencies.** The Limine protocol bindings, serial driver, framebuffer console and spinlocks are all in-tree.
- **Capability-based security.** System calls take kernel-managed, unforgeable handles, not user-supplied permission strings.
- **Failure containment.** A userspace Zeno crash must never take down the kernel.
- **Disciplined by phase.** Every phase has a verification gate that must pass before the next begins.

### Roadmap

| Phase | Scope | State |
|---|---|---|
| 1 | Limine boot, framebuffer console, serial logging | ✅ Complete, verified in QEMU |
| 2 | GDT/TSS, IDT with all 32 exceptions, APIC timer, keyboard IRQ | ✅ Complete, verified in QEMU |
| 3 | Physical frame allocator, kernel-owned paging (W^X), kernel heap | ✅ Implemented, passing QEMU gates (hardware test and formal sign-off pending) |
| 4 | Preemptive multitasking, synchronisation | 🔜 Next |
| 5 | PCI, NIC drivers, TCP/IP (`smoltcp`) | Planned |
| 6 | Ring 3, capabilities, IPC, first `zenod` | Planned |
| 7+ | Persistent encrypted storage, services, device and audio stack | Proposed |

The full sequencing, including the parallel Zeno Core track, is in the [long-term roadmap](docs/zeno/10_LONG_TERM_ROADMAP.md).

## Status

**Early development. Honesty first:**

- ZenoOS Phases 1 and 2 are implemented and verified in QEMU. **Phase 3 (memory management) is implemented and passing its QEMU gates as of 2026-12-10**: a frame allocator, kernel-owned page tables with W^X and NX, and a guarded 4 MiB heap. A formal review of Phases 1-3 is under way. The kernel is roughly 5,100 lines of Rust, about 40% of it hardware-free logic together with its host unit tests (58 passing), plus a 17-case automated QEMU regression suite.
- **Zeno Core, the agents, voice, memory and every user-facing Zeno capability described above are specified, not built.** They are requirements and design, not features.
- Targets such as sub-50 ms boot are goals to be measured, not claims.
- **Nothing has been validated on physical hardware yet.** All evidence comes from QEMU; a first boot on a real laptop is planned.

This project distinguishes verified facts, written specification, proposals and open questions, and does not blur them. See the [documentation guide](docs/zeno/README.md) for the evidence vocabulary.

## Principles

- **Evidence over assertion.** A feature is done when it has tests and recorded results, not when it demos well.
- **Least privilege everywhere.** For tools, agents, drivers and processes alike.
- **Fail safely.** Losing a model, the network or a node must never produce an unsafe action.
- **User ownership.** You can inspect, export, correct, revoke and delete.
- **Defensive only.** No unauthorised access, jamming, destructive payloads or disabling of third-party devices.

## Documentation

| Document | What it covers |
|---|---|
| [`PRD.md`](PRD.md) | The ZenoOS specification and phase plan |
| [`memory.md`](memory.md) | The chronological engineering log |
| [Vision](docs/zeno/00_MASTER_VISION.md) | What Zeno is, is not, and why |
| [Requirements](docs/zeno/01_PRODUCT_REQUIREMENTS.md) | Testable requirement catalogue |
| [Core architecture](docs/zeno/02_ZENO_CORE_ARCHITECTURE.md) | Services, data flow, contracts |
| [Identity](docs/zeno/03_PERSONALITY_AND_IDENTITY.md) | Personality and continuity |
| [Memory & perception](docs/zeno/04_MEMORY_AND_PERCEPTION.md) | What Zeno remembers and senses |
| [Autonomy](docs/zeno/05_AUTONOMY_AND_DECISION_ENGINE.md) | Risk, approvals, emergency rules |
| [Agents](docs/zeno/06_AGENT_ECOSYSTEM.md) | Specialist agent model |
| [Security & privacy](docs/zeno/07_SECURITY_AND_PRIVACY.md) | Threat model and controls |
| [Devices](docs/zeno/08_DEVICE_AND_HARDWARE_INTEGRATION.md) | Cross-platform strategy |
| [ZenoOS integration](docs/zeno/09_ZENOOS_INTEGRATION.md) | Kernel/userspace contract |
| [Roadmap](docs/zeno/10_LONG_TERM_ROADMAP.md) | Stages, gates, definition of done |
| [ADRs](architecture/decisions/) | Recorded architecture decisions |
| [`AGENTS.md`](AGENTS.md) | Rules for AI coding agents working in this repo |

## Getting started

Installation and build instructions are coming soon.

## Contributing

Contribution guidelines are coming soon. Until then, read [`AGENTS.md`](AGENTS.md) and the [documentation guide](docs/zeno/README.md); the same evidence, ADR and testing rules apply to humans.

## License

License to be decided.

---

<div align="center">

*Named for Zeno's paradox: every step covers half the remaining distance. Keep stepping.*

</div>
