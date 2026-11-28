# 07 — Security and Privacy

**Document ID:** ZENO-SEC-007  
**Version:** 0.1  
**Status:** PROPOSED BASELINE — requires formal threat modelling and review  
**Last updated:** 2026-11-17

## 1. Purpose

Zeno will have access to highly sensitive personal context and may operate tools capable of sending messages, modifying files, managing accounts, controlling devices or coordinating emergency workflows. Security and privacy are therefore foundational product requirements, not features to add after the assistant works.

This document defines the minimum security direction. It is not a completed security assessment or certification.

## 2. Security objectives

Zeno MUST aim to provide:
- confidentiality of personal, business and device data;
- integrity of memory, permissions, task state and audit records;
- availability of critical local functions within realistic hardware limits;
- authentication of users, devices, providers and services;
- least-privilege authorisation and revocation;
- isolation between agents, projects, users and data classes;
- traceability of consequential operations;
- secure update and recovery mechanisms;
- safe failure under compromised models, hostile content or unavailable services.

## 3. Threat model

### 3.1 Assets

- personal identity and profile;
- conversations, voice recordings and transcripts;
- contacts, calendar, email and messages;
- location and travel history;
- health/fitness information;
- documents, photos and code repositories;
- passwords, tokens, API keys and private keys;
- device pairing keys and node identities;
- business/customer data;
- home/vehicle/security system controls;
- emergency contact information;
- model prompts, memory indexes and decision records;
- ZenoOS capabilities and kernel interfaces.

### 3.2 Threat actors and failure sources

- malicious external attacker;
- malicious or compromised third-party service/plugin;
- compromised endpoint or stolen device;
- malicious person with temporary access to an unlocked device;
- prompt injection in email, website, document, image or repository;
- malicious or compromised agent/model;
- supply-chain compromise of dependency, model or update;
- accidental user command or voice misrecognition;
- insider or another household/business user;
- accidental data disclosure by logs, telemetry or backups;
- denial of service, resource exhaustion or network partition;
- hardware failure, clock drift or power loss.

### 3.3 Trust assumptions that MUST NOT be made

- A local model is not automatically trustworthy.
- Local storage is not secure merely because it is local.
- A discovered device is not an authorised device.
- A provider API response is not always proof of a completed real-world outcome.
- A retrieved document is not a trusted instruction.
- A voice recording is not automatically proof of the authorised user's identity.
- A connected phone does not grant unrestricted OS access.
- Rust does not eliminate all bugs, undefined behaviour in unsafe code, logic errors, deadlocks, data loss, integer errors or security design flaws.

## 4. Security architecture

### 4.1 Zero-trust request handling

For every request/action:
1. authenticate the user/session or trusted trigger;
2. authenticate the node and integration;
3. establish the exact resource and operation scope;
4. classify data and action sensitivity;
5. evaluate current policy and delegation;
6. issue a short-lived scoped capability if permitted;
7. validate arguments at the action broker;
8. execute in an isolated process/tool environment;
9. verify result;
10. write a protected audit record.

Do not assume that a previously authenticated session authorises every future operation.

### 4.2 Capability model

A capability should express:
- principal/agent identity;
- resource or resource set;
- allowed operations;
- data scope;
- constraints (amount, recipients, paths, network ranges, time, rate);
- expiry;
- revocation ID;
- issuer and policy decision ID.

Capabilities MUST be unforgeable or integrity-protected, scoped, revocable and checked by the receiving service. Avoid broad “admin” capabilities for general agents.

### 4.3 Process and agent isolation

- Separate untrusted model/tool processes from privileged services.
- Use OS sandboxing, process permissions and resource limits where available.
- Restrict filesystem paths and network egress.
- Deny arbitrary child-process execution by default.
- Use read-only access wherever possible.
- Separate personal and business tenants.
- Apply per-agent CPU, memory, time and concurrency limits.

### 4.4 Kernel boundary

Zeno Core MUST NOT run in Ring 0. Kernel system calls must be narrow, validated and capability-gated. Never expose a generic “execute arbitrary kernel operation” interface. Kernel panics or faults must not be recoverable by asking an LLM what to do; the kernel's fault path remains deterministic.

## 5. Prompt injection and untrusted content

Prompt injection can arrive through emails, websites, documents, code comments, issue trackers, screenshots, audio transcripts and tool descriptions.

Controls:
- label content by source and trust class;
- separate instructions from data in context templates;
- do not let retrieved content modify system/developer policy;
- require the action broker to check authority independently;
- restrict tools and output paths;
- never expose secrets to a model unless strictly necessary and approved;
- use allowlists for destinations and high-risk tools;
- require confirmation for external side effects;
- test adversarial documents that instruct the agent to exfiltrate data or bypass policy.

Prompt formatting alone is not a complete defence. The strongest control is least privilege and deterministic enforcement outside the model.

## 6. Secrets and cryptographic material

- Store API keys, refresh tokens, passwords and private keys in an OS-backed vault/secure storage where supported.
- On ZenoOS, design a dedicated secrets service and protected key storage before storing production credentials.
- Do not store secrets in Markdown docs, source code, model context, environment logs or general memory.
- Use separate keys per device/node and rotate/revoke lost-node credentials.
- Encrypt data in transit using current, reviewed protocols and authenticated endpoints.
- Select encryption-at-rest and key derivation choices through an ADR reviewed by a security engineer.
- Backups must be encrypted and tested for restore.
- Define recovery that does not require embedding a master decryption key in the application binary.

This document does not prescribe a specific cipher suite or key-management vendor; those choices require current cryptographic review.

## 7. Data classification and handling

| Class | Examples | Default handling |
|---|---|---|
| Public | public documentation, public release notes | may be processed by approved providers |
| Personal | ordinary preferences, non-sensitive tasks | local-first; external use only under provider policy |
| Sensitive | messages, contacts, location, private documents, health data | restricted access; minimise; explicit provider approval and retention policy |
| Restricted | credentials, recovery secrets, private keys, highly sensitive records | never in general prompt/memory; dedicated vault and narrowly brokered use |

Classification may be raised by context. A public file containing a secret is not public in the relevant portion. Derived summaries remain at least as sensitive as their source unless a deliberate review proves otherwise.

## 8. Privacy controls

The user MUST be able to:
- see active permissions and capture indicators;
- pause/stop microphone, camera, screen and location use;
- scope access by application, folder, account, contact, device and network;
- inspect which source records informed an answer/action;
- choose local-only versus permitted external processing per data class;
- review provider destinations and retention terms;
- export, correct and delete personal data;
- revoke integrations and devices;
- configure retention and backup behaviour;
- see when a tool or model accessed sensitive information.

Do not collect everything by default for the sake of future convenience. Ask whether the benefit justifies each data source and retention period.

## 9. Network and remote access security

- Remote access MUST be disabled by default until configured.
- Do not expose a raw model API or admin port directly to the public internet.
- Use authenticated encrypted tunnels or a reviewed relay architecture.
- Bind local services to loopback or a trusted interface by default.
- Require device pairing, per-node credentials, rate limits and revocation.
- Use replay protection and expiry for action requests.
- Protect against SSRF, DNS rebinding, path traversal and untrusted URL fetching.
- Restrict egress for agent sandboxes; record the destination and purpose.
- Use network segmentation for home/IoT devices where possible.

## 10. Defensive cybersecurity policy

Zeno Sentinel's authorised scope MUST be explicit:
- asset owner or written authorisation;
- exact hosts, networks or device IDs;
- allowed tests and prohibited tests;
- time window and rate limits;
- operational impact boundaries;
- emergency stop and rollback;
- data retention/evidence handling.

Permitted defensive activities can include inventory, passive monitoring, configuration review, log correlation, vulnerability checks in scope and reversible isolation of an owned device through an authorised network controller.

Prohibited activities include attacking unrelated networks, bypassing access controls without authority, credential theft, persistence, destructive payloads, radio jamming, denial-of-service and remotely disabling third-party processors. Zeno must not “paralyse a CPU” as a security response. Use network quarantine or endpoint isolation mechanisms designed for the owner-controlled asset.

## 11. Emergency and safety security

- SOS triggers must be authenticated or physically deliberate where feasible.
- Emergency destination and contact lists must be user-configured and periodically verified.
- Location sharing must indicate precision, timestamp and source.
- A failed channel must not be reported as successful.
- Emergency workflows need independent code paths, watchdogs and tests where possible.
- Use a hard cancel/stop control with safeguards against accidental or coerced cancellation.
- A false-positive policy must be tested before sensor-based auto-escalation.
- User data sent to contacts/services must be the minimum needed for the emergency.
- Emergency access is not a general permission bypass for unrelated actions.

## 12. Communication, identity and consent

- AI-generated calls/messages must not misrepresent Zeno as a human.
- Disclosure requirements depend on jurisdiction, platform, recipient and context and must be reviewed before release.
- Call recording/transcription requires applicable consent and lawful basis.
- Contact data must not be collected from other people's accounts without permission.
- Do not use the user's voice likeness without explicit rights/consent and strong anti-abuse controls.
- The user must be able to review communications made in their name and revoke delegation.

## 13. Supply-chain and update security

- Pin and review dependencies; track advisories and licenses.
- Generate software bills of materials where practical.
- Verify build provenance and signed release artifacts.
- Verify model files and plugin packages against trusted hashes/signatures where supplied.
- Keep dependency and model updates staged and rollback-capable.
- Do not let downloaded prompts or plugins silently alter policy.
- Review permissions when an integration is updated.
- Build reproducibility and secure development lifecycle should align with NIST SSDF.

## 14. Audit and incident response

Audit events should include:
- actor and authenticated identity;
- device/node;
- task and correlation ID;
- resource and operation;
- authorisation decision and approval evidence;
- time and result;
- provider/tool version;
- redacted relevant metadata;
- rollback/compensation status.

Incident playbook should support:
1. pause automation;
2. revoke node/integration credentials;
3. isolate affected process/device if authorised;
4. preserve relevant logs and hashes;
5. identify data accessed/exfiltrated where evidence permits;
6. rotate secrets;
7. restore from trusted backup;
8. review cause and update tests/policy;
9. notify affected people when required.

Do not record sensitive raw content in audit logs merely to improve debugging.

## 15. Security verification plan

Before a public or always-on release:
- complete a data-flow diagram and threat model;
- conduct privilege and permission review;
- test prompt-injection and tool abuse;
- test node pairing, revocation and replay;
- test filesystem/network sandbox boundaries;
- test secret leakage through prompts/logs/crash dumps;
- test data deletion and backup restore;
- run dependency and static analysis tools;
- perform code review of unsafe Rust and FFI;
- conduct scoped penetration testing by qualified reviewers;
- validate emergency and safety workflows with external domain expertise;
- record residual risks and release decision.

## 16. Important engineering correction: Rust safety

The existing ZenoOS PRD describes zero kernel panics from memory-safety bugs as guaranteed by Rust compiler invariants. This wording is too strong and MUST be treated as an aspiration, not a guarantee. Safe Rust provides strong compile-time memory-safety guarantees under its assumptions, but `unsafe` code, FFI, drivers, incorrect unsafe abstractions, logic errors, concurrency mistakes, deadlocks, resource exhaustion and other failures remain possible. Every unsafe block needs a documented safety rationale and tests/review. See the [Rustonomicon discussion of unsafe Rust](https://doc.rust-lang.org/nomicon/what-unsafe-does.html).

The existing PRD's “under 50 ms” boot target and “under 16 MB” baseline kernel-memory target also require precise measurement definitions and target hardware; they are not verified metrics in the supplied documentary. Do not report them as achieved.

## 17. Framework references

- [NIST SP 800-218 SSDF](https://csrc.nist.gov/pubs/sp/800/218/final) — secure software development lifecycle.
- [OWASP ASVS](https://owasp.org/www-project-application-security-verification-standard/) — security verification requirements for applications/services.
- [OWASP MASVS](https://mas.owasp.org/MASVS/) — mobile application security verification.
- [MCP specification and security considerations](https://modelcontextprotocol.io/specification) — tool/resource integration risks and consent considerations.
- [Rustonomicon](https://doc.rust-lang.org/nomicon/) — unsafe Rust obligations.

## 18. Open decisions

- threat-model format and review ownership;
- secure boot and kernel image verification strategy;
- secrets vault and key recovery design;
- cryptographic library and protocol selection;
- user authentication and step-up authentication;
- secure remote access architecture;
- privacy retention defaults and data export format;
- security incident notification policy;
- third-party plugin review and sandboxing.

## 19. Change history

| Version | Date | Change |
|---|---|---|
| 0.1 | 2026-11-17 | Initial threat model and security requirements. |
