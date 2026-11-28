# 01 — Zeno Product Requirements

**Document ID:** ZENO-REQ-001  
**Version:** 0.1  
**Status:** PROPOSED BASELINE — requirements require prioritisation and acceptance  
**Last updated:** 2026-11-17

## 1. Purpose

This document converts the Zeno vision into traceable, testable product requirements. It is intentionally more precise than a feature wish list. Every implementation must have an owner, a scope, a permission model, failure behaviour and acceptance evidence.

The requirements describe desired product behaviour, not existing implementation. A requirement marked `ASPIRATIONAL` can be valid product vision while remaining technically or commercially unproven.

## 2. Requirement format and priority

Each requirement uses this structure:

- **ID:** stable identifier; do not recycle it.
- **Priority:** `P0` foundation/safety, `P1` core product, `P2` expansion, `P3` long-term.
- **Status:** `PROPOSED`, `OPEN`, `IMPLEMENTED`, `VERIFIED`, `DEFERRED` or `REJECTED`.
- **Statement:** normative behaviour.
- **Acceptance:** observable proof.

Priority does not override safety. A P0 feature still requires design review and testing.

## 3. Product-wide requirements

### ZR-001 — Single persistent identity

- **Priority:** P0 | **Status:** PROPOSED
- Zeno MUST present one coherent identity across supported clients, nodes and agents.
- A client or agent MUST NOT silently create a competing primary identity or independent, contradictory personal profile.
- **Acceptance:** a user can begin a permitted task on one node and continue on another with authenticated, synchronised context and an explicit indication of stale/offline state.

### ZR-002 — Voice-first interaction

- **Priority:** P0 | **Status:** PROPOSED
- Zeno SHOULD support natural voice interaction as its primary experience, with visual/text alternatives.
- Voice activity, listening and recording state MUST be visible or otherwise clearly indicated and controllable.
- **Acceptance:** user can invoke, speak, interrupt, cancel and receive spoken feedback; tests cover noisy input, network loss, false wake-ups and microphone permission denial.

### ZR-003 — Context-aware assistance

- **Priority:** P1 | **Status:** PROPOSED
- Zeno MAY combine authorised application, document, calendar, conversation, system and sensor context to understand a request.
- It MUST identify the source, time and permission scope of relevant context.
- It MUST not assume that an open window or visible message authorises reading unrelated private data.
- **Acceptance:** an action trace records which permitted context sources were used, and permission revocation prevents subsequent reads.

### ZR-004 — Proactive assistance

- **Priority:** P1 | **Status:** PROPOSED
- Zeno MAY offer assistance when a configured event or repeated pattern indicates likely need.
- Proactive suggestions MUST be rate-limited, explain their trigger and be suppressible per source/category.
- Proactive suggestions MUST NOT perform consequential actions without the required authority.
- **Acceptance:** user can inspect why a suggestion appeared, tune its frequency and disable it.

### ZR-005 — Model independence

- **Priority:** P0 | **Status:** PROPOSED
- Zeno Core MUST use a provider abstraction so that identity, memory, policies and tools are not coupled to one LLM.
- Model outputs MUST be treated as untrusted proposals.
- **Acceptance:** a test provider can be substituted without changing memory schema or action permissions.

### ZR-006 — Explainable action history

- **Priority:** P0 | **Status:** PROPOSED
- Every consequential action MUST have an audit record containing request/trigger, policy evaluation, actor/agent, tool, scope, approval, result and timestamp, with sensitive values redacted.
- **Acceptance:** user can ask why an action occurred and retrieve its evidence without exposing secrets.

### ZR-007 — Graceful degradation

- **Priority:** P0 | **Status:** PROPOSED
- Failure or unavailability of an LLM, cloud provider, network, agent or optional connector MUST NOT crash the host OS or ZenoOS kernel.
- Critical local controls MUST have deterministic fallback behaviour.
- **Acceptance:** fault-injection tests demonstrate timeout, disconnect, crash, invalid model output and provider unavailability without unsafe action or data corruption.

## 4. Identity, memory and personality requirements

### ZR-ID-001 — User-controlled profile

- **Priority:** P0
- Zeno MUST store explicit user-approved profile attributes separately from inferred preferences.
- Every inferred preference MUST have provenance, confidence/quality metadata and a correction path.
- **Acceptance:** user can view, edit, export and delete profile items; deleted items are not reintroduced from stale indexes.

### ZR-ID-002 — Context-sensitive tone

- **Priority:** P1
- Zeno SHOULD adapt formality and humour to context, including professional, private, learning, driving and emergency contexts.
- Humour MUST be suppressed during distress, emergencies, sensitive disclosures and serious professional communication unless explicitly requested.
- **Acceptance:** a scenario test suite checks appropriate tone for each context.

### ZR-MEM-001 — Memory classes

- **Priority:** P0
- Zeno MUST distinguish profile facts, user preferences, episodic history, commitments, project knowledge, task state, external records and inferred hypotheses.
- **Acceptance:** every stored memory has a class, source, timestamp, retention policy and access scope.

### ZR-MEM-002 — Memory correction and forgetting

- **Priority:** P0
- User MUST be able to correct inaccurate memory and request deletion.
- Deletion MUST account for primary records, derived summaries, search/vector indexes, caches and synchronised replicas, or clearly disclose any unavoidable retention.
- **Acceptance:** deletion tests verify that searches and future context assembly no longer return the deleted item.

## 5. Communication requirements

### ZR-COM-001 — Email drafting and sending

- **Priority:** P1
- Zeno SHOULD integrate with supported email providers through authorised APIs or approved platform integrations.
- It MUST distinguish draft, queued, sent, delivered and failed states where the provider exposes them.
- It MUST display recipients, subject, body and attachments before sending unless the user created a narrowly scoped pre-approved rule.
- It MUST NOT fabricate facts, attachments, commitments or user approvals.
- **Acceptance:** test account workflow verifies recipient resolution, draft review, approval, send result, idempotency and audit entry.

### ZR-COM-002 — Messaging

- **Priority:** P1
- Zeno MAY read, draft and send supported messages within provider permissions and platform rules.
- It MUST respect conversation boundaries and contact identity; ambiguous recipients require clarification.
- **Acceptance:** tests include duplicate names, stale context, group messages, sensitive content and send failure.

### ZR-COM-003 — Calls and voice agents

- **Priority:** P2 | **Platform-dependent / OPEN**
- Zeno MAY notify, screen, prepare context for or participate in supported calls where APIs, hardware and law permit.
- Any synthetic voice agent MUST disclose that it is an AI when required by law, policy, provider terms or the interaction context.
- Zeno MUST NOT claim the user personally attended, spoke or approved something they did not.
- **Acceptance:** each provider adapter has documented permissions, disclosure behaviour, recording policy, fallback and tested call states.

### ZR-COM-004 — Client representation

- **Priority:** P1
- Zeno MUST distinguish preparing a response from sending it as the user's representative.
- Scope, identity disclosure, permitted topics, pricing/commitment limits and escalation contacts MUST be configured before autonomous client communication.
- **Acceptance:** out-of-scope requests are escalated and cannot be answered with invented business commitments.

## 6. Planning, reminders and transactions

### ZR-PLAN-001 — Tasks and calendar

- **Priority:** P1
- Zeno SHOULD create, inspect, update and cancel reminders/calendar events through authorised integrations.
- It MUST confirm timezone, date, attendees and recurrence when ambiguous.
- **Acceptance:** tests cover timezone transitions, duplicate events, recurrence, cancellation and sync conflict.

### ZR-PLAN-002 — Booking and shopping

- **Priority:** P2
- Zeno MAY search and prepare bookings or orders through supported providers.
- Purchase, cancellation, payment, non-refundable booking and legally binding commitment require explicit approval unless a narrow spending/booking policy has been configured.
- **Acceptance:** no test order is placed without a matching authorisation record; prices, fees, address and quantity are shown before approval.

### ZR-PLAN-003 — Task memory

- **Priority:** P1
- Zeno SHOULD extract commitments from user-approved conversations and voice commands and present a proposed task with due date, owner and source.
- Low-confidence or ambiguous commitments MUST be clarified.
- **Acceptance:** test dataset checks extraction quality and false-positive suppression.

## 7. Engineering, research and education requirements

### ZR-ENG-001 — Repository understanding

- **Priority:** P1
- Zeno MUST treat each repository as a separate project context with its own instructions, branches, dependency model, ADRs, tests and engineering history.
- **Acceptance:** context tests prove that instructions and facts from one project are not silently applied to another.

### ZR-ENG-002 — Code modification

- **Priority:** P1
- Zeno MAY modify files only within an explicitly authorised workspace and task scope.
- It MUST inspect repository state before editing, protect uncommitted user changes and show a diff before consequential changes are committed or deployed.
- **Acceptance:** tests cover dirty working tree, path traversal, symlink boundaries, generated files and rollback.

### ZR-ENG-003 — Command execution

- **Priority:** P0
- Tool execution MUST use a typed command policy, working-directory boundary, timeout, resource limit and explicit approval tier.
- Shell text generated by an LLM MUST NOT be executed directly without policy validation.
- **Acceptance:** malicious prompt-injection fixtures cannot escape the workspace or execute blocked commands.

### ZR-ENG-004 — Research and teaching

- **Priority:** P1
- Zeno SHOULD retrieve current documentation and explain concepts using cited source material where possible.
- It MUST distinguish source facts, inference and uncertainty.
- **Acceptance:** generated explanations preserve source references and disclose missing evidence.

## 8. Situational awareness and perception requirements

### ZR-PER-001 — Explicit sensing permissions

- **Priority:** P0
- Camera, microphone, screen, location, contacts, notifications and sensor permissions MUST be separate, understandable and revocable.
- **Acceptance:** tests verify each permission independently and ensure revocation takes effect promptly.

### ZR-PER-002 — Visible capture state

- **Priority:** P0
- Active microphone/camera/screen capture MUST have an appropriate user-visible indicator, except narrowly defined OS-level emergency mechanisms that are independently reviewed and legally permitted.
- No covert capture is permitted.
- **Acceptance:** capture state is observable and can be stopped through a hard control.

### ZR-PER-003 — Context provenance

- **Priority:** P0
- Every perception item MUST identify the device, source, capture time, permission, freshness and any transformation applied.
- **Acceptance:** response citations/source indicators can be traced to stored provenance.

## 9. Guardian and emergency requirements

### ZR-EMG-001 — Explicit SOS

- **Priority:** P0
- The user MUST be able to activate an emergency workflow using a simple supported mechanism such as voice phrase, physical control or wearable action.
- It SHOULD work locally when network access is unavailable, recording the attempt and using configured alternate channels where possible.
- **Acceptance:** hardware-in-loop or simulator tests verify activation, cancellation, notification state and fallback.

### ZR-EMG-002 — Emergency contact escalation

- **Priority:** P0
- The user MUST configure trusted contacts, escalation order, permitted location sharing and message templates.
- Zeno MUST report whether each notification/call was attempted, accepted, failed or unconfirmed.
- **Acceptance:** end-to-end tests with test destinations verify accurate status and no false “contacted” confirmation.

### ZR-EMG-003 — Sensor-derived emergency inference

- **Priority:** P2 | **OPEN**
- Sensor-derived accident/fall/distress inference MUST be independently validated, fail-safe designed and user-configurable.
- AI inference alone MUST NOT be the only trigger for high-consequence emergency dispatch.
- **Acceptance:** sensitivity, false-positive and false-negative testing on a named dataset and hardware is required before release.

### ZR-EMG-004 — Emergency services integration

- **Priority:** P2 | **Jurisdiction / provider-dependent**
- Zeno MAY initiate a call or message to emergency services only through a lawful, technically supported route and a verified local policy.
- It MUST NOT imply that a dispatch service has accepted an incident unless a confirmed response exists.
- **Acceptance:** documented test plan, local legal review where needed, provider confirmation semantics and safe fallback.

## 10. Sentinel and cybersecurity requirements

### ZR-SEC-001 — Asset ownership and scope

- **Priority:** P0
- Every security scan or test MUST be bound to a registered asset or explicit authorisation scope, including permitted target range, test type and expiration.
- **Acceptance:** a target outside scope is rejected before network activity begins.

### ZR-SEC-002 — Device inventory and anomaly detection

- **Priority:** P1
- Zeno SHOULD identify authorised network devices using passive or approved inventory interfaces and correlate observations with a baseline.
- It MUST distinguish observed facts from device identity guesses.
- **Acceptance:** inventory includes confidence, evidence and last-seen time; uncertain identity is not treated as attribution.

### ZR-SEC-003 — Defensive containment

- **Priority:** P1
- Zeno MAY quarantine an owned/authorised device using router, firewall, switch or endpoint controls when the user or policy authorises it.
- It MUST prefer reversible containment, preserve logs and explain expected impact.
- **Acceptance:** lab tests verify isolation, rollback and audit evidence.

### ZR-SEC-004 — Prohibited actions

- **Priority:** P0
- Zeno MUST NOT jam radio signals, attack unrelated Wi-Fi, exploit third-party devices, steal credentials, persist covertly, or disable a third-party CPU/device.
- **Acceptance:** policy tests deny these workflows even when an LLM or untrusted document recommends them.

## 11. Health and personal-life requirements

### ZR-LIFE-001 — User-directed wellness records

- **Priority:** P2
- Zeno MAY organise user-entered or explicitly connected health, nutrition, activity and fitness information.
- It MUST label data source and date, avoid diagnosis, and recommend qualified professional care for medical concerns.
- **Acceptance:** source provenance, correction, deletion and medical-boundary tests.

### ZR-LIFE-002 — Shopping and household

- **Priority:** P2
- Zeno MAY prepare household lists and place orders through supported services.
- Purchases require spending limits and explicit approval according to policy.
- **Acceptance:** provider adapter verifies item, quantity, substitution, delivery address, total and order result.

### ZR-LIFE-003 — Business workflows

- **Priority:** P3
- Zeno MAY coordinate business agents after a business owner defines tenant separation, approved data, client disclosure, authority limits and audit retention.
- **Acceptance:** tenant-isolation and approval tests are mandatory before client-facing use.

## 12. Platform and hardware requirements

### ZR-PLAT-001 — Platform adapter model

- **Priority:** P0
- Common Zeno Core logic MUST call platform capabilities through versioned adapters rather than platform-specific APIs scattered through the core.
- **Acceptance:** mock adapters and at least two host adapters exercise the same contract test suite.

### ZR-PLAT-002 — Capability discovery

- **Priority:** P1
- Each node MUST publish its device identity, software version, supported capabilities, permission state, resource limits and connectivity state.
- **Acceptance:** Zeno Core changes plans when a capability is absent or revoked.

### ZR-PLAT-003 — Offline continuity

- **Priority:** P1
- Nodes SHOULD support a documented offline subset of Zeno functionality and reconcile data safely when reconnected.
- **Acceptance:** offline tests cover duplicate events, clock skew, stale credentials and conflicting edits.

## 13. Quality attributes and measurable targets

Do not invent numbers. Establish targets through baseline measurement and ADRs.

| Attribute | Required evidence |
|---|---|
| Latency | p50/p95 per interaction stage on named hardware/model. |
| Reliability | task success, crash rate, recovery, queue loss and idempotency tests. |
| Safety | false-positive/negative rates, policy bypass tests and incident review. |
| Privacy | data inventory, retention, export/delete and permission-revocation tests. |
| Security | threat model, code review, dependency scanning, penetration test within scope. |
| Portability | adapter contract tests on each supported OS/version. |
| Resource use | RAM, CPU, storage, battery, thermal and network measurements. |
| Accessibility | voice and non-voice alternatives, captions, keyboard/switch support. |
| Maintainability | documented interfaces, test coverage, ADRs and reproducible builds. |

## 14. Out of scope until separately approved

- Fully autonomous handling of all phone calls.
- Undisclosed AI impersonation of the user.
- Unattended high-value financial transactions.
- Autonomous medical diagnosis or treatment decisions.
- Automatic police dispatch based solely on uncertain model interpretation.
- Covert continuous audio/video recording.
- Offensive actions against networks or devices without explicit authorisation.
- Guaranteed compatibility with every hardware device or third-party service.

## 15. Traceability

Architecture documents MUST reference requirement IDs. Implementations SHOULD include requirement IDs in issue/PR descriptions and test names. Requirements may only be marked `VERIFIED` with recorded evidence: build/test output, platform/hardware details, test dataset or provider sandbox, and reviewer sign-off as appropriate.

## 16. References

- [Model Context Protocol specification](https://modelcontextprotocol.io/specification) — possible tool/resource integration protocol; adoption does not replace Zeno's policy layer.
- [OWASP ASVS](https://owasp.org/www-project-application-security-verification-standard/) — application/service security verification catalogue.
- [NIST SP 800-218 SSDF](https://csrc.nist.gov/pubs/sp/800/218/final) — secure software development practices.
- [Microsoft UI Automation](https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-uiautomationoverview) — Windows desktop accessibility automation interface.
- [Apple background execution](https://developer.apple.com/documentation/uikit/about-the-background-execution-sequence) — iOS background lifecycle constraints.
- [Android background execution](https://developer.android.com/develop/background-work/services) — Android background/foreground service constraints.

## 17. Change history

| Version | Date | Change |
|---|---|---|
| 0.1 | 2026-11-17 | Initial proposed requirements catalogue. |
