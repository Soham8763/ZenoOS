# 02 — Zeno Core System Architecture

**Document ID:** ZENO-ARCH-002  
**Version:** 0.1  
**Status:** PROPOSED ARCHITECTURE — implementation decisions require ADRs  
**Last updated:** 2026-11-17

## 1. Purpose and architecture goals

Zeno Core is the portable intelligence and orchestration runtime behind the Zeno identity. It coordinates perception, memory, reasoning, policy, agents, tools and device nodes. It must be possible to run a useful subset on an existing host OS while ZenoOS is under development, then integrate the same logical contracts with native ZenoOS services.

Primary goals:

1. Keep identity and policy independent of any specific LLM.
2. Keep privileged OS operations outside the LLM and behind a deterministic policy/action boundary.
3. Support local-first inference and storage, with explicitly enabled external providers as optional backends.
4. Separate device-specific APIs from portable product logic.
5. Make every task observable, cancellable where possible, auditable and recoverable.
6. Support a small single-machine prototype without premature microservice complexity.
7. Scale later to multiple nodes, agents and hardware without changing the product's identity model.
8. Prevent a failure in AI services from compromising the kernel or safety-critical deterministic services.

## 2. Architectural principles

- **Hexagonal / ports-and-adapters design:** core domain logic depends on interfaces, not provider SDKs or OS APIs.
- **Control plane versus execution plane:** planning and policy are separate from actual tool execution.
- **Untrusted model principle:** LLM output is a suggestion or structured proposal, never an authority token.
- **Capability-based access:** tools receive narrow, short-lived capabilities scoped to a task.
- **Typed contracts:** internal messages are validated schemas with versions and bounded payloads.
- **Event-driven coordination:** system and integration changes produce events; workflows react to events without polling everything continuously.
- **Idempotent actions:** retrying a request must not duplicate an email, purchase, booking, security change or emergency escalation.
- **Explicit state machines:** tasks and actions have defined states and transitions.
- **Data minimisation:** pass the smallest relevant context to each model/agent.
- **Fail closed for authority, fail safely for availability:** missing policy/permission blocks consequential action; optional intelligence failure should degrade gracefully.

## 3. Logical architecture

```text
                 USER / ENVIRONMENT
       voice | visual | text | app | sensor | event
                          |
                  ZENO EXPERIENCE NODES
       desktop | mobile | vehicle | wearable | ZenoOS
                          |
                AUTHENTICATED NODE GATEWAY
        identity | device trust | capability discovery
                          |
+--------------------------- ZENO CORE ---------------------------+
|                                                                  |
|  Conversation & Session Manager                                  |
|            |                                                     |
|  Context/Perception Broker ---- Memory & Knowledge Service       |
|            |                         |                            |
|  Intent & Task Planner -------- Retrieval / Provenance           |
|            |                                                      |
|  Decision & Policy Engine <---- User Profile / Preference Store   |
|            |                                                      |
|  Agent Orchestrator                                            |
|      |        |          |            |                           |
|   Code     Sentinel   Guardian     Life / Research / Business     |
|      |        |          |            |                           |
|  Tool/Action Broker -------------------------------------------- |
|      |             |                |                             |
|   OS adapters   Provider APIs   Hardware controllers              |
|                                                                  |
|  Model Gateway: local models | remote models | deterministic tools|
|  Event/Workflow Service | Audit | Secrets | Update | Observability |
+------------------------------------------------------------------+
```

This is a logical map, not a mandate to create one process per box. For an early release, a modular monolith with well-defined interfaces is preferable. Split components into separate processes only when isolation, reliability, deployment, scaling or platform constraints justify it.

## 4. Trust boundaries

The architecture MUST explicitly mark these boundaries:

1. **User boundary:** user input may be ambiguous, accidental or maliciously influenced by someone else.
2. **External content boundary:** webpages, emails, documents, code repositories, QR codes, tool descriptions and retrieved text are untrusted data; they may contain prompt injection.
3. **Model boundary:** model output can be wrong, manipulated or malformed.
4. **Agent boundary:** a specialist agent receives only the task data and capabilities necessary for its work.
5. **Tool boundary:** every tool is an action surface with its own authentication, input validation, rate limits and permissions.
6. **Device boundary:** each node has a distinct identity, hardware and permission set.
7. **Network boundary:** remote connections are authenticated and encrypted; discovery is not authentication.
8. **Kernel boundary:** Zeno Core cannot directly read/write kernel memory or bypass OS access control.
9. **Safety boundary:** emergency and security control paths include deterministic validation and bounded operations.

Trust never flows automatically across a boundary. For example, a trusted user asking Zeno to summarise an email does not make instructions inside the email trusted.

## 5. Core components and responsibilities

### 5.1 Experience and session manager

Responsibilities:
- maintain conversational session state;
- support voice, visual and text interaction;
- manage turn-taking, interruption, cancellation and confirmation;
- maintain per-device session identity and task continuation;
- show capture and execution indicators;
- deliver concise status without hiding uncertainty.

It MUST NOT own system permissions or directly execute privileged actions.

### 5.2 Node gateway and device registry

Responsibilities:
- authenticate device nodes;
- register node identity, platform, software version and capabilities;
- report permissions and resource constraints;
- handle node revocation, lost devices and re-enrolment;
- route work only to devices that are authorised and online.

Each node has a unique cryptographic identity. Device registration and capability claims are authenticated; a self-reported `camera_available=true` is not enough to grant camera access.

### 5.3 Perception broker

Responsibilities:
- accept permitted observations from voice, screen, app events, system events, location and sensors;
- normalise them into typed observations;
- attach source, timestamp, freshness, confidence and permission provenance;
- redact or minimise sensitive data before downstream use;
- enforce capture limits and deletion/retention policies.

Perception should be event-triggered or user-requested where practical. It must not assume always-on capture.

### 5.4 Context assembler

Builds a task-specific context package from current conversation, profile, relevant memory, approved documents, project state, node state and tool results. It MUST:
- include source identifiers and timestamps;
- distinguish facts from hypotheses;
- identify conflicting or stale information;
- enforce token/context budgets;
- minimise data sent to models;
- prevent untrusted instructions from becoming policy.

### 5.5 Identity and profile service

Stores explicit profile attributes, communication preferences, approved examples, boundaries, delegated authority and user corrections. See `03_PERSONALITY_AND_IDENTITY.md`.

### 5.6 Memory and knowledge service

Stores structured memory, task history, project knowledge, embeddings/indexes and encrypted attachments. It handles retention, deletion, provenance, retrieval and conflict resolution. See `04_MEMORY_AND_PERCEPTION.md`.

### 5.7 Model gateway and router

Provides one provider-neutral interface for:
- local inference runtimes;
- remote model APIs, if user-enabled;
- specialist models for coding, reasoning, classification, transcription or embeddings;
- deterministic non-LLM functions.

The router chooses a model based on task type, quality requirement, privacy class, available memory/compute, latency and cost policy. It must not send restricted context to a provider that is not approved for that data class.

The model gateway validates input/output schemas, enforces timeouts and token budgets, records provider/model/version metadata, and supports cancellation. It MUST NOT grant tools or policy capabilities based on model output.

### 5.8 Intent and task planner

Converts user input or an approved event into a structured proposed task. A task includes:
- user goal;
- interpreted intent;
- constraints and assumptions;
- relevant context references;
- proposed steps;
- required tools/capabilities;
- expected side effects;
- risk classification;
- completion criteria;
- expiration/deadline;
- cancellation and compensation plan where possible.

Ambiguous intent must result in a question, not a guessed consequential action.

### 5.9 Decision and policy engine

Deterministic service that evaluates whether the proposed plan is allowed. Inputs include authenticated user, request source, task scope, data classification, action category, reversibility, risk, device state, user rules, legal/provider constraints and approvals.

It produces a signed or otherwise integrity-protected **authorisation decision** with exact scope and expiry. The model cannot edit this decision.

### 5.10 Agent orchestrator

Creates, schedules, delegates, supervises, cancels and joins bounded agent tasks. It enforces budgets, tool scope, concurrency, timeout and output validation. See `06_AGENT_ECOSYSTEM.md`.

### 5.11 Tool/action broker

The only general path from model/agent proposals to external side effects. It:
- resolves a tool by stable identifier and version;
- validates JSON/schema and business constraints;
- checks authorisation independently of the LLM;
- obtains approval if needed;
- performs dry-run when available;
- executes with timeout and idempotency key;
- verifies outcome with provider evidence;
- writes audit event;
- handles retries and compensation.

A plugin or MCP server is not automatically trusted merely because it exposes a tool. Its origin, code, permissions, network destination, data access and update mechanism must be reviewed.

### 5.12 Event and workflow service

Receives typed events, stores durable workflow state where needed and dispatches work. Event processing must support duplicate delivery, retry, ordering requirements, dead-letter handling and replay. At-least-once delivery is acceptable only when consumers are idempotent; exactly-once claims require a carefully defined transactional boundary and must not be used casually.

### 5.13 Audit, observability and diagnostics

Separates:
- **audit records:** who/what was authorised and which action occurred;
- **operational logs:** process/runtime diagnostics;
- **metrics:** latency, queue depth, memory, failure rates and resource usage;
- **traces:** request/task flow across components.

Sensitive payloads are not copied into generic logs. Correlation IDs connect the records without exposing content.

### 5.14 Secrets and credential broker

Stores provider credentials, API keys, device certificates and signing keys using OS-backed secure storage where available. Tools request scoped access; credentials are never placed in model prompts, source code, logs or ordinary memory records.

### 5.15 Update and extension manager

Manages signed releases, rollback, compatibility checks, adapter versions and plugin provenance. Updates must not silently widen permissions. User approval is required for a material permission change.

## 6. Deployment topologies

### 6.1 Developer prototype (recommended first)

A single-machine modular monolith on macOS with:
- one Zeno Core process or small set of processes;
- Ollama as an optional local inference provider;
- local encrypted storage where practical;
- a voice/desktop interface;
- mock adapters and one low-risk real integration;
- no emergency auto-dispatch or autonomous client messaging.

This is a host prototype, not ZenoOS.

### 6.2 Personal single-node deployment

Zeno Core, local model runtime, memory store and local device adapters on a desktop/server. Mobile/other devices connect with authenticated encrypted sessions. Network exposure remains off by default; remote access requires explicit configuration.

### 6.3 Multi-node deployment

A trusted home/server node can host heavy models and durable memory; mobile and wearable nodes provide input, notifications and local fallback. Nodes exchange minimal task context rather than synchronising all raw sensor data.

### 6.4 ZenoOS-native deployment

ZenoOS hosts `zenod` and supporting userspace services. Kernel functions provide resource and capability primitives only. Do not put a model runtime or high-level agent logic in Ring 0.

## 7. Canonical task lifecycle

```text
RECEIVED
  -> AUTHENTICATED
  -> CONTEXT_ASSEMBLED
  -> INTENT_PROPOSED
  -> PLAN_VALIDATED
  -> POLICY_EVALUATED
  -> (AWAITING_APPROVAL | READY)
  -> EXECUTING
  -> VERIFYING_RESULT
  -> (SUCCEEDED | PARTIALLY_SUCCEEDED | FAILED | CANCELLED | EXPIRED)
  -> AUDITED
```

Rules:
- Every state transition has an actor, timestamp and reason.
- `AWAITING_APPROVAL` must not execute side effects.
- `CANCELLED` prevents future steps; already completed side effects require explicit compensation where possible.
- A timeout is not success.
- A provider returning HTTP 200 is not always proof of the intended business outcome; verify the resulting resource/state.
- Partial completion must be reported honestly.

## 8. Internal contract envelope

All cross-component messages SHOULD use a versioned envelope similar to:

```json
{
  "schema_version": "1.0",
  "message_id": "uuid",
  "correlation_id": "uuid",
  "causation_id": "uuid-or-null",
  "created_at": "RFC3339 timestamp",
  "source": {"component": "planner", "node_id": "node-id"},
  "tenant_or_user_scope": "opaque-user-scope",
  "data_classification": "PUBLIC|PERSONAL|SENSITIVE|RESTRICTED",
  "kind": "task.proposal",
  "payload": {},
  "expires_at": "RFC3339 timestamp-or-null"
}
```

This is illustrative, not an approved wire schema. The final schema must define:
- strict field types and maximum sizes;
- identifier format and uniqueness;
- clock/timestamp rules;
- version negotiation and backward compatibility;
- authentication and message integrity;
- payload schemas per `kind`;
- rejection behaviour for unknown fields or versions;
- redaction and data classification rules.

## 9. Tool contract

A tool definition MUST declare:

- stable `tool_id` and version;
- human-readable purpose and owner;
- input/output schema;
- required capabilities and scopes;
- data it reads and writes;
- side effects and reversibility;
- provider/network destinations;
- timeout, rate and resource limits;
- idempotency support;
- approval tier;
- result-verification method;
- audit fields;
- cancellation/compensation behaviour;
- platform support and known limitations.

The tool response MUST distinguish `accepted`, `completed`, `failed`, `unknown` and `partially_completed`. A queued action is not a completed action.

## 10. Model routing policy

The router MAY use different models for coding, general reasoning, classification, speech, vision and embeddings. It MUST consider:

1. data classification and provider approval;
2. task capability and benchmarked quality;
3. device RAM/VRAM/compute availability;
4. context size and required modality;
5. latency and battery budget;
6. cost/quota if remote;
7. tool-calling/schema reliability;
8. fallback availability.

For memory-constrained machines, models should be loaded/unloaded or selected sequentially rather than assuming all models can remain resident. Model selection is an implementation choice recorded in an ADR; this architecture intentionally does not mandate a specific model or quantisation.

## 11. Data ownership and consistency

- The user's canonical profile and memory belong to the user-controlled Zeno data domain.
- Each node may maintain a local cache; it must be encrypted and have an expiry/sync policy.
- Each integration maintains external-provider IDs separately from Zeno's internal IDs.
- A task is the canonical unit of delegation and audit.
- Events are append-only where possible; derived state may be rebuilt.
- Conflict resolution must not silently overwrite more recent user edits with stale agent output.
- Timezone, locale, currency and location must be explicit in relevant records.

## 12. Reliability patterns

Use:
- bounded queues and backpressure;
- timeouts and cancellation propagation;
- retries with exponential backoff and jitter where safe;
- idempotency keys for side-effecting operations;
- circuit breakers for unstable providers;
- dead-letter queues for repeatedly failing events;
- durable workflow state for multi-step operations;
- compensating actions for reversible workflows;
- health checks and supervised restart;
- resource quotas per agent and tool.

Never retry an email send, payment, booking or emergency call blindly after an ambiguous timeout. First query the provider or reconcile state using the idempotency key/resource identifier.

## 13. Security architecture requirements

- All tool execution passes through the action broker and policy engine.
- The LLM has no direct filesystem, network, shell, account or device authority.
- External content is labelled untrusted and cannot alter system policy.
- Secrets are brokered only to the component that needs them.
- Node identity is cryptographically authenticated.
- Inter-node traffic is encrypted and replay-protected.
- Sensitive actions require re-authentication or confirmation as defined by policy.
- Model and connector updates are verified and versioned.
- Emergency workflows are isolated from ordinary productivity queues.

See `07_SECURITY_AND_PRIVACY.md` for the threat model and controls.

## 14. Performance and resource budgets

Each component must define budgets before implementation:
- maximum resident memory;
- CPU/GPU budget;
- battery/thermal budget on mobile;
- input/output payload limits;
- model context/token budget;
- maximum task duration;
- number of concurrent agents;
- queue size and backpressure behaviour;
- storage and log-retention budget.

The 8 GB M2 MacBook Air is a development host constraint known from the user's context, not a universal Zeno target. Initial local prototypes should keep memory use modest and avoid simultaneous loading of multiple large models. Exact budgets require measurement.

## 15. Testing strategy

- unit tests for policy, schemas, state machines and memory operations;
- contract tests for adapters and tools;
- golden conversation/task tests for intent and response consistency;
- adversarial prompt-injection tests;
- property-based tests for parser, schema and permission invariants;
- integration tests with provider sandboxes;
- fault injection for timeouts, duplicate events and partial failures;
- multi-node sync/conflict tests;
- privacy tests for retention, deletion and permission revocation;
- resource/latency benchmarks on named devices;
- hardware-in-loop tests for audio, sensors and emergency controls.

## 16. Open architecture decisions

The following require ADRs before production implementation:

- Rust versus another language for each portable core module;
- modular monolith versus process decomposition boundaries;
- IPC protocol per OS and ZenoOS;
- event broker/queue choice;
- canonical memory database and vector-index technology;
- local model runtime abstraction;
- remote model gateway protocol;
- secrets/key management design;
- node trust and pairing procedure;
- plugin/MCP sandbox model;
- desktop/mobile framework choices;
- remote connectivity and relay topology.

## 17. References

- [Model Context Protocol specification](https://modelcontextprotocol.io/specification) — possible interoperability mechanism for tools/resources; it is not a substitute for Zeno's authorisation layer.
- [NIST SP 800-218 SSDF](https://csrc.nist.gov/pubs/sp/800/218/final) — secure engineering lifecycle.
- [OWASP ASVS](https://asvs.owasp.org/) — verification guidance for application/service controls.
- [OpenTelemetry documentation](https://opentelemetry.io/docs/) — candidate observability model for traces, metrics and logs.

## 18. Change history

| Version | Date | Change |
|---|---|---|
| 0.1 | 2026-11-17 | Initial proposed architecture and service boundaries. |
