# Zeno Glossary

This glossary defines terms as used by this project. If an implementation uses a different meaning, document the difference rather than silently redefining the term.

| Term | Definition |
|---|---|
| **Action** | A specific operation that can change an external or local system state. |
| **Action broker** | The controlled execution boundary that validates tools, permissions, arguments, side effects and results. |
| **Agent** | A bounded specialist worker assigned a task by Zeno Core. |
| **Approval** | An authenticated affirmative confirmation for a specific action or scoped delegation. |
| **Audit event** | A tamper-resistant or integrity-protected record of a security- or authority-relevant event. |
| **Capability** | An unforgeable or integrity-protected token/handle authorising a narrow operation on a resource. |
| **Context** | The minimum relevant information assembled for a particular request or task, with provenance. |
| **Delegation** | A scoped, time-limited grant of authority to Zeno for specified operations. |
| **Device node / Zeno Node** | A platform-specific runtime/adapter that connects a device to Zeno. |
| **Event** | A typed record that something occurred, such as an app crash or task transition. |
| **Inference** | A conclusion or hypothesis derived from data; not automatically a verified fact. |
| **Memory** | Information retained under a defined type, provenance, scope and retention policy. |
| **Model gateway** | Provider-neutral interface to LLM, speech, embedding or other model runtimes. |
| **Node identity** | Cryptographically authenticated identity for one enrolled device/runtime. |
| **Perception** | Collection and interpretation of permitted observations. |
| **Policy engine** | Deterministic service that evaluates permissions, risk and rules before actions. |
| **Principal** | The authenticated user, service or agent requesting an operation. |
| **Provenance** | The origin, timestamp, transformations and trust level of a data item. |
| **Situation Snapshot** | A time-bounded structured view of authorised context used for a specific task. |
| **Tool** | A callable integration or function that reads data or performs an action. |
| **Zeno** | The persistent user-facing digital identity. |
| **Zeno Core** | The intelligence, orchestration, memory and policy runtime. |
| **ZenoOS** | The custom operating system intended to provide a native secure environment for Zeno. |

## Distinctions that matter

- **Model ≠ Zeno:** models are replaceable inference components.
- **Agent ≠ Zeno:** agents perform bounded tasks under Zeno's orchestration.
- **Context ≠ memory:** context is assembled for a task; memory is retained.
- **Observation ≠ fact:** a sensor or model interpretation may be wrong.
- **Preference ≠ permission:** knowing what a user likes does not grant authority.
- **Tool availability ≠ authorisation:** a callable tool must still pass policy.
- **Request accepted ≠ task completed:** verify the resulting state.
- **Kernel capability ≠ natural-language instruction:** kernel authority is controlled by validated handles and policy, not text.
