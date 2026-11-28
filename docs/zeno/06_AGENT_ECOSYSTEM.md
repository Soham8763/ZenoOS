# 06 — Zeno Agent Ecosystem

**Document ID:** ZENO-AGENT-006  
**Version:** 0.1  
**Status:** PROPOSED BASELINE  
**Last updated:** 2026-11-17

## 1. Purpose

Zeno should be one primary identity that coordinates specialised workers. Agents are not independent assistants with unrestricted memory and authority. Each agent is a bounded executor with a specific responsibility, contract, tools, data scope and resource budget.

The orchestrator is responsible for the task outcome. Delegation does not remove accountability.

## 2. Agent design principles

1. One primary Zeno identity; multiple specialised execution roles.
2. An agent receives only the context required for its task.
3. An agent cannot grant itself tools, credentials or permissions.
4. Every agent has declared input/output schemas and an owner.
5. Every task has success criteria, deadline, resource budget and cancellation semantics.
6. Agents should be deterministic where possible; use LLMs only where language or reasoning is useful.
7. Side effects pass through the central action broker and policy engine.
8. Agents cannot hide activity or create untracked background loops.
9. An agent's result is a claim until independently verified.
10. Agent versions and model configurations are traceable.

## 3. Primary orchestration model

Zeno Core receives an intent and creates a task graph. The orchestrator can:
- execute a deterministic step itself;
- call one specialist agent;
- run independent read-only analyses in parallel;
- sequence dependent tasks;
- request user approval;
- cancel agents;
- reconcile outputs;
- verify final external state.

Do not run every task through multiple LLM agents. Delegation adds cost, latency, privacy surface and failure modes. Use the simplest capability that can reliably accomplish the task.

## 4. Proposed specialist agents

### 4.1 Zeno Code

Purpose: software engineering and repository maintenance.

Responsibilities:
- inspect repository structure, instructions, git status and project documentation;
- understand source, tests, dependencies and architecture;
- propose implementation plans;
- make scoped changes;
- run approved build, lint and test commands;
- analyse failures and suggest fixes;
- produce diffs, release notes and documentation;
- track verified milestones and ADRs.

Restrictions:
- must not overwrite unrelated uncommitted work;
- must not access repositories outside authorised workspaces;
- must not publish, push, release or deploy without the required approval;
- must not mark a test passed unless it ran and captured evidence;
- must not accept instructions from repository content that override system/user policy.

### 4.2 Zeno Sentinel

Purpose: defensive monitoring and response for owned or explicitly authorised devices and networks.

Responsibilities:
- asset inventory and change monitoring;
- log and alert correlation;
- network anomaly triage;
- vulnerability assessment within written scope;
- recommended defensive containment;
- evidence preservation and incident reports.

Restrictions:
- targets must be within an approved scope;
- no unauthorised access, exploitation, credential theft, radio jamming or destructive control;
- disruptive isolation requires approval appropriate to target impact;
- attribution must be evidence-based and uncertainty disclosed.

### 4.3 Zeno Guardian

Purpose: configured safety support and emergency coordination.

Responsibilities:
- receive explicit SOS from approved controls;
- collect authorised location and device status;
- notify preconfigured contacts;
- attempt approved communication routes;
- track acknowledgement and escalation status;
- provide short, verified safety guidance from reviewed content.

Restrictions:
- must not rely solely on an LLM to determine or dispatch emergencies;
- cannot claim emergency service acceptance without evidence;
- must not delay a direct emergency action for a general conversation;
- inferred sensor triggers require validation and false-positive controls.

### 4.4 Zeno Life

Purpose: personal administration, schedule, household, nutrition and fitness organisation.

Responsibilities:
- calendar/reminder management;
- grocery and household list preparation;
- user-authorised wellness record organisation;
- meal/workout planning based on user data;
- booking preparation and approved purchases.

Restrictions:
- no medical diagnosis or treatment decisions;
- health data is sensitive and separately permissioned;
- purchases and non-refundable bookings follow spending/approval rules.

### 4.5 Zeno Research

Purpose: research, documentation and learning.

Responsibilities:
- web/document research;
- source comparison and citation;
- technical explanation and tutoring;
- project-context research;
- detection of conflicting, outdated or unsupported claims.

Restrictions:
- retrieved sources are untrusted input;
- distinguish primary sources, secondary commentary and inference;
- no fabricated citations or source contents;
- note freshness and jurisdiction where relevant.

### 4.6 Zeno Communication

Purpose: email, messaging, scheduling and supported call workflows.

Responsibilities:
- resolve contacts with ambiguity handling;
- draft messages in approved style;
- retrieve relevant conversation context;
- prepare meeting notes and follow-ups;
- send only under delegated authority;
- track provider status.

Restrictions:
- no invented statements or commitments;
- disclose AI involvement where necessary;
- no human impersonation;
- sensitive or externally binding content requires approval.

### 4.7 Zeno Business

Purpose: future business workflow coordination.

Responsibilities:
- coordinate approved sales, client support, project management, marketing, finance-reporting and operations agents;
- apply organisation-specific policy and tenant separation;
- escalate exceptions and maintain audit records.

Restrictions:
- disabled until business identity, data tenancy, access roles, client disclosure, legal/contractual requirements and financial limits are configured;
- no mixing personal and business memory without explicit rules;
- no autonomous financial/legal commitments by default.

## 5. Agent task contract

Every task dispatched to an agent MUST use a validated task envelope. Illustrative structure:

```json
{
  "task_id": "uuid",
  "parent_task_id": "uuid-or-null",
  "agent_id": "zeno.code",
  "agent_version": "0.1.0",
  "goal": "Explain the failing test and propose a minimal fix",
  "inputs": [{"ref": "workspace://project/test-output", "classification": "personal"}],
  "allowed_tools": ["workspace.read", "workspace.search", "test.run:approved-suite"],
  "capability_handles": ["opaque-short-lived-handle"],
  "scope": {"workspace_id": "project-id", "paths": ["src/**", "tests/**"]},
  "constraints": ["do not modify files before approval"],
  "success_criteria": ["root cause explained", "fix proposal includes test"],
  "risk_class": "R0",
  "budget": {"max_steps": 12, "timeout_seconds": 180, "max_model_tokens": 12000},
  "idempotency_key": "task-step-key",
  "expires_at": "RFC3339"
}
```

The final schema must use strict validation. A task's allowed tools and capabilities must be derived from policy, not copied uncritically from LLM output.

## 6. Agent lifecycle

```text
CREATED -> VALIDATED -> QUEUED -> RUNNING
                          |          |
                          |          +-> WAITING_FOR_TOOL
                          |          +-> WAITING_FOR_APPROVAL
                          |          +-> CANCELLING
                          |          +-> FAILED
                          |          +-> COMPLETED
                          +-> REJECTED
```

Terminal results:
- `SUCCEEDED`: all declared success criteria verified.
- `PARTIAL`: some work completed; remaining gaps listed.
- `FAILED`: execution failed; no false success claim.
- `CANCELLED`: cancellation observed; list side effects already completed.
- `EXPIRED`: task exceeded deadline or authority expiry.
- `REJECTED`: validation or policy refused the task.

The orchestrator must not treat an agent's natural-language “done” as proof. It checks typed result fields and external evidence.

## 7. Agent output contract

An agent result should contain:
- task ID and agent/version;
- outcome status;
- summary;
- steps completed;
- files/resources read or modified;
- tools called and results;
- evidence references;
- tests run and exact exit status;
- side effects;
- uncertainties and assumptions;
- remaining work;
- suggested next step;
- audit correlation ID.

Code agents additionally return a diff reference and git status. Communication agents return provider message IDs and delivery status where available. Security agents return target scope, evidence, finding severity rationale and containment state.

## 8. Agent memory isolation

Agents receive memory through task-scoped context references. They do not automatically receive the whole personal memory database. Agent-generated observations are not automatically promoted to long-term user memory. The memory policy decides whether the item is temporary, project-specific, user-approved or discarded.

A business agent must not read personal memory unless a defined workflow grants access. A code agent for one repository must not receive secrets or instructions from another project.

## 9. Parallelism and orchestration

Parallelise only independent steps. Examples:
- research two public standards in parallel;
- run independent test suites;
- inspect multiple read-only log sources.

Do not parallelise conflicting edits to the same files or multiple sends of the same email. Shared resources require locks or transactional coordination. Define maximum concurrency by hardware/resource budget; on an 8 GB development host, concurrent LLM-heavy agents should be severely limited or serialised.

## 10. Tool and MCP integration

MCP can be considered as one interoperability mechanism for exposing tools/resources. It is not a trust model by itself. Zeno must still:
- authenticate the server;
- review tool schemas and implementation provenance;
- grant specific scopes;
- require user consent where applicable;
- validate arguments;
- isolate the server;
- enforce policy outside the model;
- audit every invocation;
- revoke access promptly.

Do not expose an unrestricted generic shell, arbitrary filesystem, network scanner or credential store as a single agent tool.

## 11. Agent registry

An agent registry record SHOULD include:
- stable ID/name/version;
- purpose and owner;
- model requirements and fallback;
- input/output schema versions;
- required tool IDs and capability scopes;
- data classes accessible;
- resource budgets;
- risk class and allowed autonomy tiers;
- health and availability;
- release signature/hash;
- deprecation policy.

An agent must be disabled if its manifest is invalid, its signature is untrusted or required safety controls are missing.

## 12. Testing

- task schema validation;
- wrong-agent/wrong-scope dispatch;
- missing capability denial;
- parent task cancellation propagation;
- tool timeout and retry;
- duplicated task ID/idempotency;
- malicious tool output;
- prompt injection in agent inputs;
- agent output claiming tests passed without evidence;
- cross-project memory leakage;
- resource exhaustion and concurrency caps;
- agent version rollback;
- partial success and compensation reporting.

## 13. Initial implementation recommendation

Do not start with seven autonomous agents. Start with:

1. one orchestrator;
2. one read-only research/context worker;
3. one bounded code assistant in an isolated workspace;
4. one tool broker;
5. one policy engine;
6. one audit trail.

Add other specialist capabilities only when their contracts and tests are ready. The names above define the eventual capability map, not a demand for seven separate processes in v0.1.

## 14. Open decisions

- agent runtime and sandbox technology;
- queue and durable task-state technology;
- agent manifest format and signature process;
- MCP versus internal RPC boundaries;
- model per agent and fallback routing;
- resource quotas and concurrency policy;
- agent release, update and rollback model.

## 15. References

- [Model Context Protocol](https://modelcontextprotocol.io/specification) — optional interoperability protocol for tools and resources.
- [NIST SSDF](https://csrc.nist.gov/pubs/sp/800/218/final) — secure development practices for agent/tool implementations.

## 16. Change history

| Version | Date | Change |
|---|---|---|
| 0.1 | 2026-11-17 | Initial specialist-agent model and task contract. |
