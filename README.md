# Zeno Documentation Pack — v0.1

This package contains a detailed product and engineering guidebook for Zeno and its relationship to ZenoOS.

## Contents

- `AGENTS.md` — proposed repository-level instructions for AI coding agents. Merge with an existing file; do not blindly overwrite it.
- `docs/zeno/00_MASTER_VISION.md` through `10_LONG_TERM_ROADMAP.md` — the eleven requested manuals.
- `docs/zeno/README.md` — reading order, evidence labels and documentation governance.
- `docs/zeno/REQUIREMENT_TRACEABILITY.md` — requirement-to-architecture navigation.
- `docs/zeno/GLOSSARY.md` — canonical project vocabulary.
- `docs/zeno/ADR_TEMPLATE.md` — template for significant architecture decisions.

## Apply to an existing ZenoOS repository

1. Make a backup or commit the current repository state.
2. Copy the contents of this package into the root of the ZenoOS repository.
3. If `AGENTS.md` already exists, merge its rules with the supplied Zeno instructions; preserve existing project-specific instructions.
4. Preserve the existing `PRD.md` and `memory.md`. This pack supplements them; it does not replace the OS PRD or historical engineering log.
5. Ask the ZenoOS agent to read `AGENTS.md`, `PRD.md`, `memory.md`, `docs/zeno/README.md` and all relevant Zeno manuals before making changes.
6. Have the agent report current repository state and documentation conflicts before it edits source code.
7. Review and approve the proposed architecture; mark proposals as accepted only through explicit project-owner decisions and ADRs.

## Important status note

The source project documents supplied for this pack recorded ZenoOS Phase 1 and Phase 2 as complete/verified and Phase 3 as next on 2026-11-17. This package does not inspect the current live repository or rerun any builds. Check the current checkout before relying on that status.

## Scope note

The pack is a detailed initial guidebook, not a claim that Zeno's features exist today or that every technical choice is final. It deliberately separates current source facts, existing written specification, proposed architecture, aspirations and open decisions. Implementation requires platform/provider research, ADRs, security review, tests and incremental acceptance.
