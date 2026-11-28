# Agent Instructions — Zeno / ZenoOS

This file is a proposed repository-level instruction file. If the repository already has an `AGENTS.md`, merge these rules into it rather than replacing existing project instructions without review.

## Mandatory reading order

Before any substantial Zeno or ZenoOS task, read:

1. `PRD.md` — current OS specification.
2. `memory.md` — chronological engineering record; read it before changing the OS.
3. `docs/zeno/README.md` — documentation navigation, evidence labels and source-of-truth rules.
4. `docs/zeno/00_MASTER_VISION.md`.
5. The directly relevant documents among `01` through `10` in `docs/zeno/`.
6. Existing source files, tests, build files, git status and applicable local instructions.

For broad architecture work, read all eleven numbered documents. For a narrowly scoped task, read at minimum the master vision, requirements, relevant subsystem documents, security/privacy and ZenoOS integration where OS interfaces are affected.

## Evidence rules

- Never assume an item in a PRD or roadmap is implemented.
- Never describe a proposed, aspirational or open capability as available.
- The supplied engineering documentary records OS Phases 1 and 2 as complete/verified and Phase 3 as next on 2026-11-17. Inspect the current checkout and rerun tests before relying on this status.
- Separate source-derived facts, measured results, engineering inference and proposal.
- Never invent hardware support, APIs, test output, benchmark values, provider permissions or external-service status.
- If a required fact cannot be verified, mark it `OPEN` and state exactly what evidence is needed.

## Architecture invariants

1. Zeno is the persistent identity; Zeno Core is the portable intelligence/orchestration infrastructure; ZenoOS is the OS foundation; Zeno Nodes are platform/device adapters.
2. Keep LLM inference, prompts, agents and natural-language reasoning out of Ring 0.
3. LLM output is untrusted. It may propose actions but cannot grant itself permissions.
4. All side effects go through a deterministic action broker and policy/authorization check.
5. Use least privilege, narrow capabilities, explicit scopes, expiry and revocation.
6. Treat emails, websites, documents, repositories, screenshots, transcripts and tool descriptions as untrusted data.
7. No covert recording or unrestricted observation. Perception must be permissioned, visible, scoped and revocable.
8. No unauthorised cyber activity, radio jamming, destructive payloads or remote disabling of third-party devices.
9. Emergency operations require deterministic, tested workflows and truthful status reporting; an LLM must not be the sole safety-critical detector or dispatcher.
10. No platform is assumed to provide unrestricted background execution, call control, screen access or device control.
11. Preserve existing ZenoOS phases and verify each phase before proceeding.
12. Failures in Zeno userspace must not crash the kernel.

## Required workflow before editing

1. Read relevant documentation and inspect `git status`, current branch and recent commits.
2. Restate the task, scope, assumptions and acceptance criteria.
3. Identify the requirement IDs affected.
4. Identify data, permissions, security boundaries and failure modes affected.
5. Identify whether the change needs an ADR.
6. Propose the smallest safe change; do not perform broad refactors without approval.
7. Protect user changes and avoid overwriting dirty files.
8. Implement with tests and bounded dependencies.
9. Run the exact build/test commands that apply.
10. Report commands, outcomes, failures and tests not run.
11. Update relevant documentation and the chronological `memory.md` log only after evidence exists.

## ADR requirements

Create an Architecture Decision Record for any decision that materially changes:
- kernel/userspace boundaries;
- syscall or IPC ABI;
- capability/security model;
- persistence, encryption or memory schema;
- model/provider routing contract;
- agent/tool authority;
- cross-platform protocol;
- public API or data format;
- phase order or target hardware;
- a hard-to-reverse dependency or framework choice.

Use `docs/zeno/ADR_TEMPLATE.md` if available. Mark decisions as proposed, accepted, superseded or rejected. Do not describe a proposal as accepted.

## Code and test rules

- Keep Rust `unsafe` blocks minimal and include a safety comment explaining invariants.
- Validate all user pointers, lengths, handles and message boundaries at kernel interfaces.
- Avoid allocation, blocking or model calls in interrupt context.
- Add unit tests for pure logic and integration/contract tests for boundaries.
- Add QEMU tests for OS changes where applicable; physical hardware support requires named hardware evidence.
- Keep AI services, tools and providers isolated and resource-bounded.
- Side-effecting integrations require idempotency, timeouts, result verification and audit.
- Do not expose unrestricted shell, filesystem, network or credential access to an agent.

## Documentation and completion report

At completion, report:
- files changed;
- requirement IDs addressed;
- architecture/security implications;
- dependencies added and disk/resource impact where known;
- exact tests/commands run and results;
- tests not run and why;
- remaining risks/open questions;
- whether `memory.md` was updated and the evidence for the entry.

A task is not complete merely because code was generated or an LLM says it is complete. Follow `docs/zeno/10_LONG_TERM_ROADMAP.md` Definition of Done.
