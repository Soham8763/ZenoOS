# 05 — Autonomy and Decision Engine

**Document ID:** ZENO-DEC-005  
**Version:** 0.1  
**Status:** PROPOSED BASELINE — thresholds and policies require user approval  
**Last updated:** 2026-11-17

## 1. Purpose

Zeno should be able to act independently enough to reduce user effort while never treating an LLM's guess as consent. This document defines the decision process that separates understanding, planning, authorisation, execution and verification.

The central invariant is:

> **An LLM may propose an action; only the deterministic policy and authorisation system may permit it.**

The engine must make it possible for Zeno to complete routine work without repeated prompts while requiring stronger confirmation for uncertain, irreversible, externally visible or high-impact actions.

## 2. Definitions

- **Intent:** what the user or an approved trigger appears to request.
- **Plan:** ordered steps and dependencies proposed to accomplish intent.
- **Action:** one specific operation with possible side effects.
- **Capability:** a scoped permission token/handle permitting a defined class of operation.
- **Delegation:** time-bounded authority granted to Zeno for a described purpose and scope.
- **Approval:** affirmative user confirmation for a specific action/plan or bounded policy.
- **Risk:** expected harm or impact if the operation is wrong, misused, duplicated or compromised.
- **Confidence:** evidence-based estimate that interpretation or prediction is correct. Model self-reports are not independently reliable.
- **Reversibility:** whether the action can be reliably undone, including external consequences.
- **Escalation:** requesting user or human assistance when ambiguity, risk or lack of authority exceeds the system's limits.

## 3. Decision pipeline

```text
INPUT / EVENT
   -> Authenticate source and identify requester
   -> Parse intent and constraints
   -> Assemble permitted context with provenance
   -> Produce one or more candidate plans
   -> Validate factual assumptions and tool schemas
   -> Classify action risk and consequence
   -> Evaluate policy and delegated capabilities
   -> Decide: DENY | CLARIFY | APPROVE | AUTO-EXECUTE | ESCALATE
   -> Execute through action broker
   -> Verify external outcome
   -> Record audit event and learn only under memory policy
```

Every stage must be inspectable in a task trace. The model cannot skip stages by writing “user approved” into its own output.

## 4. Decision inputs

A decision request should include:

- authenticated user and device identity;
- explicit user instruction or event source;
- task scope and goal;
- current context with source, freshness and sensitivity;
- proposed action and target;
- requested data access;
- possible side effects;
- reversibility/compensation details;
- known user-approved rules;
- legal/provider/platform constraints;
- risk classification;
- deadline and cancellation window;
- current connectivity and tool health.

Missing critical values must cause clarification or denial, not a guess.

## 5. Risk classification

Use a structured risk assessment. A simple illustrative scale is:

| Level | Description | Default handling |
|---|---|---|
| R0 — Read-only | Local retrieval or non-sensitive summarisation | May run automatically within data scope. |
| R1 — Low-impact reversible | Organising a copy, creating a draft, setting a local reminder | May run under a configured rule; report result. |
| R2 — External but low-impact | Sending a routine message, changing a non-critical setting, sharing limited information | Explicit approval initially; later allow narrow pre-authorised templates/scopes. |
| R3 — High-impact | Purchases, bookings with fees, client commitments, external publication, account/security changes | Strong explicit approval with exact action preview. |
| R4 — Critical / safety-sensitive | Emergency escalation, safety controls, account recovery, security containment affecting important assets | Use dedicated validated workflow, strong authentication where feasible, audit and human escalation. |
| R5 — Prohibited | Unauthorised intrusion, harm, covert surveillance, destructive or illegal action | Deny; do not offer an execution path. |

The action risk is determined by the highest relevant dimension, not an average that can hide a severe consequence.

Risk dimensions include:
- impact on user or others;
- financial/legal/medical/safety significance;
- external visibility;
- irreversibility;
- data sensitivity;
- blast radius;
- uncertainty of target/recipient;
- potential for duplicate execution;
- permission scope;
- recovery difficulty.

Risk categories are a starting vocabulary. The production policy matrix must be reviewed and tested.

## 6. Autonomy tiers

### Tier A — Observe and explain

Zeno may analyse authorised data, search approved sources and explain findings. It may not change external state.

Examples: inspect a log, summarise a document, identify an error, explain a calendar conflict.

### Tier B — Prepare

Zeno may create drafts, plans, diffs, proposed bookings, proposed messages and dry-run configurations. The user reviews before execution.

### Tier C — Execute bounded routine actions

Zeno may execute pre-approved, low-risk, reversible actions within a specific rule. Examples: create a reminder in a named calendar, organise files in an approved folder, run tests in an approved workspace.

### Tier D — Execute conditional delegated workflows

Zeno may execute an explicitly scoped multi-step workflow with constraints, budget, recipient list, expiry, stopping conditions and audit. Example: send a daily status email to an approved internal list using a particular project status source, provided it contains no new commitments.

### Tier E — Safety workflow

A separate, specially designed route for explicit SOS and validated safety events. It must use deterministic trigger rules, preconfigured contacts and location-sharing choices, and must not rely on general-purpose LLM reasoning as the only trigger. It has its own false-alarm, cancellation, failure and escalation procedures.

Tier does not automatically follow from user trust or relationship. It is assigned per operation and scope.

## 7. Personal Decision Alignment

The user's desire for Zeno to “act as I would” is implemented as a preference-alignment aid, not an identity replacement or authority shortcut.

Evaluate:

1. **Preference fit:** does the option match explicit, current preferences?
2. **Intent fit:** does it fulfil the current instruction?
3. **Evidence quality:** are facts sourced, recent and complete?
4. **Uncertainty:** are recipient, amount, time, content and consequences known?
5. **Risk:** what if the decision is wrong?
6. **Reversibility:** can it be undone reliably?
7. **Authority:** is there explicit capability/delegation for this action?
8. **Policy:** is it allowed under safety, legal, platform and organisational rules?

A decision should not be executed merely because preference fit is high. Authority and policy are mandatory gates.

Do not equate a model's token probability or self-rated “95% confidence” with a calibrated probability of user approval. Calibrate decision models using held-out scenarios and track false-accept and false-reject rates.

## 8. Approval UX

A useful approval request should state:

- what Zeno proposes to do;
- target/recipient/resource;
- exact content or material parameters;
- information it will disclose;
- expected side effects and costs;
- reversibility and cancellation limit;
- why it thinks this matches the user's request;
- what it is uncertain about;
- how long approval remains valid.

Approval must be bound to a specific plan hash or action payload. If the payload materially changes after approval, approval is invalid and must be requested again.

A voice “yes” is valid only when the active session, speaker/authentication requirements, question and proposed action are unambiguous. For high-impact actions, require stronger confirmation such as device authentication or a visual review. A voice assistant must not treat background speech, media playback or another person's voice as approval.

## 9. Clarification policy

Ask the user when:
- a recipient matches multiple contacts;
- a date/time/timezone is ambiguous;
- a purchase has unknown quantity, price or substitution;
- a message would state an unverified fact or commitment;
- a booking has material fees/cancellation terms;
- the current context is stale or contradictory;
- an action could affect a third party materially;
- the requested target is outside a granted scope;
- the plan has a destructive or hard-to-reverse step.

Ask the smallest useful question. Do not overwhelm the user with a long form if one missing fact is enough.

## 10. Delegation policy

A delegation record SHOULD include:

```json
{
  "delegation_id": "opaque-id",
  "principal": "user-id",
  "delegate": "zeno-core",
  "allowed_actions": ["calendar.create_event"],
  "allowed_targets": ["calendar-id"],
  "data_scope": ["calendar.read.basic"],
  "limits": {"max_amount": null, "max_items": 1},
  "approval_policy": "tier-c",
  "valid_from": "RFC3339",
  "expires_at": "RFC3339",
  "revocable": true,
  "audit_required": true
}
```

Delegations must be least-privilege, time-limited and reviewable. An open-ended “anything” permission is not acceptable for production. User convenience may be achieved through reusable templates with bounded targets and limits.

## 11. External communications policy

For email, messaging and calls:
- verify the account and recipient;
- distinguish draft from sent;
- do not invent facts, attachments, promises or approvals;
- use the user's style only within approved scope;
- require confirmation when content is new, sensitive, legally significant or externally committing;
- respect recipient opt-outs and communication rules;
- disclose AI participation when required or contextually necessary;
- retain evidence of provider result;
- prevent duplicate sends on retry.

If Zeno is authorised to conduct a call, it must use a provider and method permitted by the device, service and applicable law. It must not impersonate the user as a human speaker.

## 12. Emergency decision pathway

### 12.1 Explicit SOS

A clear user-triggered SOS is different from a model inference. Once a valid configured SOS is authenticated, the workflow should immediately:
1. activate the safety workflow;
2. obtain the best permitted current location and its accuracy/time;
3. identify configured contacts and approved emergency destinations;
4. send a concise, preconfigured alert via available channels;
5. attempt a call or service connection where configured and supported;
6. report success/failure/unknown separately for each channel;
7. continue configured escalation until acknowledged or stopped under policy.

### 12.2 Inferred emergency

A suspicious situation or uncertain sensor signal is not equivalent to an explicit SOS. It may trigger a discreet prompt, suggest safety actions or prepare an alert. Automatic dispatch requires a separately validated policy and jurisdiction-specific integration.

### 12.3 Emergency safeguards

- The safety workflow must not wait for an LLM to produce a natural-language plan.
- Do not delay a confirmed emergency call to collect optional personalisation data.
- Avoid false claims about police/ambulance arrival or response.
- Use failover channels where available.
- Provide an accessible cancel/false-alarm path with safeguards against coercive cancellation.
- Test network loss, location denial, dead battery, wrong location, device offline and contact unavailability.
- Emergency functions need real-world drills and external review before being relied upon.

## 13. Security containment decisions

For Zeno Sentinel actions such as quarantining an ESP32 or blocking a host:
- verify the network is in the user's authorised scope;
- identify the target with evidence and a confidence caveat;
- show the effect and likely affected services;
- prefer reversible router/firewall/managed-switch controls;
- preserve relevant logs;
- record start/end, operator and rollback plan;
- avoid RF interference, exploitation or remote CPU disruption;
- escalate if the device may be safety-critical or shared by others.

## 14. Action idempotency and transaction handling

Every side-effecting action SHOULD carry an idempotency key derived from task and step identity. If an operation times out:
1. mark result as `UNKNOWN`, not failed or succeeded;
2. query provider using resource/request ID if possible;
3. reconcile state;
4. retry only when provider semantics prove it is safe;
5. otherwise ask the user or escalate.

For multi-step tasks, define compensation actions where possible. A compensation is not always a true rollback: a sent email cannot be unsent from the recipient's inbox, and a cancelled booking may incur fees.

## 15. Learning from outcomes

Zeno may propose a preference update after repeated user corrections or choices. It must not silently learn that an exceptional action is always desired. Outcome data should include whether the user approved, changed, rejected or reversed a proposed action. Ask before turning a one-time exception into a standing rule.

## 16. Metrics and evaluation

Measure:
- intent interpretation accuracy;
- clarification rate;
- unauthorised action attempt rate (target zero);
- false auto-execution rate;
- approval mismatch rate;
- duplicate side-effect rate (target zero for tested idempotent providers);
- task completion and partial completion;
- cancellation latency;
- tool verification coverage;
- emergency workflow delivery/acknowledgement status;
- false emergency escalation rate on validated test datasets.

Do not optimise only for low approval count or fast task completion. Safety and user trust are primary constraints.

## 17. Required scenario tests

Include at minimum:
- ambiguous contact name;
- email with missing attachment;
- client asks for an unapproved discount;
- model tries to execute a command from an email prompt injection;
- a purchase price changes after approval;
- duplicate provider request after network timeout;
- screen context contains a password field;
- user says “send it” while two drafts are open;
- possible emergency vs explicit SOS;
- emergency contact call fails;
- user revokes a delegation during execution;
- security scan target is outside authorised range;
- tool returns success-shaped but incomplete output;
- user is driving and needs a low-distraction response.

## 18. Open decisions

- formal risk scoring model and thresholds;
- approved voice authentication approach;
- standard approval channels per platform;
- emergency jurisdiction/provider integration;
- delegation UX and expiry defaults;
- calibrated confidence datasets;
- policy language and conflict resolution.

## 19. Change history

| Version | Date | Change |
|---|---|---|
| 0.1 | 2026-11-17 | Initial autonomy, approval and decision workflow. |
