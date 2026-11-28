# 04 — Memory and Perception

**Document ID:** ZENO-MEM-004  
**Version:** 0.1  
**Status:** PROPOSED BASELINE  
**Last updated:** 2026-11-17

## 1. Purpose

Zeno's continuity depends on two related but distinct systems:

- **Perception:** receiving and interpreting authorised information about the current situation.
- **Memory:** retaining selected information over time so it can be retrieved, corrected, expired or deleted.

Perception is not permission to store. Memory is not proof that a stored statement is true. Every observation needs provenance, scope, freshness and retention rules.

## 2. Core principles

1. Collect the minimum information needed for the current task.
2. Prefer event-driven, user-triggered and on-device perception.
3. Never enable covert recording or hidden monitoring.
4. Separate raw observations from interpreted facts and inferences.
5. Preserve source and timestamp for every memory.
6. Do not store every conversation automatically forever.
7. Ask before persisting sensitive personal details unless a previously configured rule applies.
8. Make memory inspectable, correctable, exportable and deletable.
9. Propagate deletion to summaries, embeddings, caches and synchronised replicas.
10. Keep security credentials and secrets out of general memory and model context.

## 3. Memory taxonomy

### 3.1 Explicit profile memory

Facts or preferences the user explicitly asked Zeno to remember. Examples: preferred language, communication style or an ongoing goal. Explicit memories still need sensitivity and retention labels.

### 3.2 Semantic memory

General knowledge about the user's projects, tools, recurring workflows and stable preferences. It should be traceable to one or more sources.

### 3.3 Episodic memory

A record of a particular event or interaction: a meeting occurred, a task was completed, a user approved a booking or an incident was investigated. Episodic memory must distinguish user statements from verified external events.

### 3.4 Procedural memory

Approved “how to do this” knowledge: repeatable workflows, user-approved automation rules, project build steps and device-specific procedures. Procedures require versioning and validation; stale steps must not be blindly executed.

### 3.5 Working memory

Short-lived context for a current conversation or task. It may include open files, recent tool outputs and an in-progress plan. It expires after the task/session policy unless promoted.

### 3.6 Project memory

Repository-specific instructions, architecture, ADRs, build/test procedures, dependency information and verified milestones. Project memory MUST be isolated by repository/workspace and branch where relevant.

### 3.7 Commitment memory

Tasks, promises, deadlines, reminders and follow-ups. It must include owner, due date, source, status and whether the user confirmed it.

### 3.8 Inferred memory

A hypothesis inferred by the system. It must be labelled as inferred, have evidence and uncertainty, and never be treated as a verified fact or authority grant.

### 3.9 Restricted vault data

Credentials, recovery codes, financial account secrets, private keys, highly sensitive documents and other high-impact data belong in a dedicated secrets/vault system, not ordinary conversational memory.

## 4. Memory record model

Illustrative logical record:

```json
{
  "memory_id": "opaque-id",
  "memory_type": "explicit_profile|semantic|episodic|procedural|working|project|commitment|inferred",
  "subject": "stable-topic-or-entity-id",
  "content_ref": "encrypted-record-or-object-reference",
  "summary": "minimal-searchable-summary",
  "source": {
    "kind": "user_statement|approved_document|tool_result|system_event|inference",
    "source_id": "opaque-id",
    "node_id": "opaque-device-id"
  },
  "observed_at": "RFC3339",
  "recorded_at": "RFC3339",
  "valid_from": null,
  "valid_until": null,
  "sensitivity": "public|personal|sensitive|restricted",
  "confidence_class": "explicit|verified_external|inferred|unknown",
  "retention_policy": "policy-id",
  "access_scope": ["user-id", "project-id"],
  "status": "active|superseded|expired|deleted"
}
```

The final schema must define encryption, versioning, indexing, integrity and migrations. Do not treat the example as ready-to-use production code.

## 5. Memory lifecycle

```text
CAPTURED
  -> CLASSIFIED
  -> VALIDATED
  -> (EPHEMERAL | PENDING_USER_CONFIRMATION | STORED)
  -> INDEXED
  -> RETRIEVED_AS_CONTEXT
  -> (CORRECTED | SUPERSEDED | EXPIRED | DELETED)
```

Rules:
- A raw observation is not automatically a durable memory.
- Sensitive content may require explicit confirmation before storage.
- Inferences remain candidates until confirmed or sufficiently supported by a documented policy.
- Correction creates a traceable supersession, not silent history rewriting, unless deletion was explicitly requested and retention rules permit removal.
- Deletion must remove or invalidate derived indexes and cached copies.
- A retrieval should disclose when an item is stale, inferred or contradicted.

## 6. Retrieval and context assembly

The memory service can combine:
- exact keyword lookup;
- metadata filters (project, source, time, sensitivity, owner);
- semantic/vector retrieval;
- graph relationships;
- recent task/event history;
- structured calendar/commitment queries.

A retrieval pipeline SHOULD:

1. identify the task and minimum relevant data;
2. apply user and project scope filters before semantic search;
3. exclude expired/deleted and unauthorised records;
4. retrieve candidates;
5. rank by relevance, freshness, explicitness and source quality;
6. detect conflicts;
7. provide evidence references and uncertainty;
8. fit the context budget;
9. prevent retrieved content from becoming executable instructions.

Semantic similarity is not truth. A retrieved item may be topically relevant and still be outdated or incorrect.

## 7. Personal knowledge graph

A graph may link entities such as:
- user;
- contact;
- organisation;
- project;
- repository;
- task;
- meeting;
- document;
- device;
- location;
- event;
- preference;
- decision.

Edges require source and temporal validity. For example, `works_on`, `contact_of`, `belongs_to_project` or `mentioned_in` should not be inferred from name similarity alone.

A graph should be added only when cross-entity queries provide real value. It is not required for the first working prototype.

## 8. Perception sources and permission matrix

| Source | Typical use | Required controls |
|---|---|---|
| Microphone | Wake word, voice command, call/audio context where legal | explicit OS permission, visible state, local processing preference, recording control |
| Camera | user-requested visual understanding, selected safety sensors | explicit permission, visible capture indicator, narrow purpose, retention limit |
| Screen/window | help with current work, application context | user opt-in, selected app/window scope, pause/stop control, redact secrets |
| Keyboard/input events | accessibility shortcuts or explicit hotkeys | collect only required event, never log passwords or arbitrary keystrokes |
| Application events | crash, file change, notification or active app | per-app authorization, event minimisation, source authenticity |
| Location | route, emergency and location-aware tasks | foreground/background permission as platform allows, precision controls, retention limits |
| Calendar/contacts | planning and communication | provider scopes, account selection, data minimisation |
| Network metadata | defensive security monitoring | owned/authorised network scope, legal compliance, payload minimisation |
| Wearables/sensors | activity, fall/impact or health context | device consent, calibration, confidence and false-positive testing |
| Vehicle telemetry | driving context and incident detection | supported hardware/API, driver safety, no unsafe distraction |
| Documents/web/email | task context and research | source labelling, prompt-injection resistance, access controls |

## 9. Situational awareness model

Zeno should construct a **Situation Snapshot** for a task rather than assume it has a complete picture of the world.

Illustrative fields:

```json
{
  "snapshot_id": "opaque-id",
  "created_at": "RFC3339",
  "task_id": "opaque-id",
  "user_mode": "focus|driving|meeting|home|emergency|unknown",
  "active_apps": [],
  "selected_context_refs": [],
  "recent_events": [],
  "device_state": {},
  "location_state": {"available": false, "precision": "none"},
  "sensor_observations": [],
  "missing_context": [],
  "freshness_summary": "..."
}
```

The snapshot MUST include only authorised data. The assistant should say “I can see the terminal output you shared” rather than “I know everything happening on your computer.”

## 10. Screen and application understanding

The product may support several progressive levels:

1. **User-shared screenshot/document:** lowest ongoing access; user selects exactly what to inspect.
2. **Selected application/window:** explicit permission and visible state; read only the active task's relevant content.
3. **Application event connector:** structured app state through a supported API/accessibility framework.
4. **Session-level observation:** bounded, opt-in context stream with visible status, pauses and exclusion zones.

Do not begin with unrestricted desktop capture. Password fields, payment forms, private messages, health documents and secret stores should be redacted or excluded by default. Screen content is untrusted and may include malicious prompt instructions.

## 11. Audio and voice pipeline

Recommended logical pipeline:

```text
Microphone Permission + Capture Indicator
   -> Wake-word / Push-to-talk
   -> Voice Activity Detection
   -> Speech-to-text
   -> Intent + Context Assembly
   -> Decision / Tool Workflow
   -> Response Generation
   -> Text-to-speech
   -> Playback / User Interruption
```

Design requirements:
- local wake-word/VAD where feasible;
- distinguish wake-word detection from full recording;
- explicit mute and hardware-level mute where available;
- clear capture indicator;
- no retention of raw audio by default;
- configurable transcript retention;
- timestamp and language metadata;
- interruption and cancellation;
- noise and speaker-change handling;
- no voice identity cloning without explicit rights/consent and disclosure controls.

Speech models may mishear names, amounts, dates, addresses and negations. Confirm high-impact values before action.

## 12. Memory storage architecture

Recommended logical separation:

- **Canonical structured store:** user profile, tasks, permissions, memory metadata, event references and workflow state.
- **Encrypted content store:** larger documents, approved transcripts and attachments.
- **Search indexes:** full-text and semantic indexes derived from canonical records.
- **Optional graph layer:** relationships across projects, people, devices and events.
- **Secrets vault:** credentials and cryptographic material, separate from ordinary memory.

The first implementation may use one local database plus encrypted files; do not introduce multiple database technologies without a demonstrated need. Database choice, encryption-at-rest details and key lifecycle require an ADR.

## 13. Synchronisation and offline mode

Each node maintains a local cache and pending event queue according to its capabilities. Synchronisation must include:
- device identity and authentication;
- versioned schema;
- timestamps plus causal/version metadata where needed;
- conflict detection;
- idempotency identifiers;
- delete tombstones or equivalent deletion propagation;
- encrypted transport;
- expiry and revocation handling.

Do not resolve all conflicts using “last write wins” where that could overwrite user corrections, permissions, financial data or safety settings. Prefer conflict prompts or domain-specific merge rules.

## 14. Privacy and retention controls

The user needs controls to:
- see which sensors and connectors are active;
- inspect source records used in a response;
- pause perception;
- exclude applications, folders, contacts or locations;
- choose which categories may be remembered;
- set retention periods;
- export memory in a usable format;
- correct or delete memory;
- revoke a node or provider;
- see what data leaves the device and which provider receives it.

Raw sensor data should be discarded as early as practical. Derived summaries can still be sensitive and need the same classification discipline.

## 15. Tests and acceptance

Required test groups:
- provenance completeness;
- sensitive-data exclusion;
- false memory and conflict detection;
- stale-memory warning;
- profile correction;
- delete propagation across index/cache/replica;
- prompt injection embedded in documents, email and screenshots;
- permission revocation during active session;
- screen/audio capture indicator and mute behaviour;
- context budget and redaction;
- offline reconciliation and duplicate events;
- accidental cross-project memory contamination;
- location precision and retention policy.

## 16. Open decisions

- database, vector index and encryption design;
- data classification taxonomy and retention defaults;
- memory promotion rules;
- graph implementation threshold;
- local ASR, wake-word and TTS models;
- screen-capture strategy per OS;
- multi-user and household memory separation;
- secure sync protocol and conflict semantics.

## 17. References

- [Apple background execution sequence](https://developer.apple.com/documentation/uikit/about-the-background-execution-sequence) — app suspension and permitted background event handling.
- [Android background work](https://developer.android.com/develop/background-work/services) — visible foreground-service behaviour and background work constraints.
- [Model Context Protocol security considerations](https://modelcontextprotocol.io/specification) — treat tool servers and resource data with explicit consent and security controls.

## 18. Change history

| Version | Date | Change |
|---|---|---|
| 0.1 | 2026-11-17 | Initial memory taxonomy and perception architecture. |
