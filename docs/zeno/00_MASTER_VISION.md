# 00 — Zeno Master Vision

**Document ID:** ZENO-VISION-000  
**Version:** 0.1  
**Status:** PROPOSED BASELINE — project-owner review required  
**Last updated:** 2026-11-17  
**Audience:** project owner, product engineers, OS engineers, AI engineers, security reviewers, integration developers and AI coding agents.

## 1. Executive definition

**Zeno is a persistent, voice-first, context-aware personal digital intelligence that can understand a user's goals and situation, coordinate specialised capabilities, and perform authorised tasks across devices and environments while preserving one coherent identity, memory and policy model.**

Zeno is intended to feel like a capable digital companion and executive partner: conversational, familiar, adaptive, sometimes witty, serious when required, technically capable, proactive when invited, and reliable enough to explain what it did and why. It should reduce the amount of searching, typing, application switching, remembering and routine coordination required from its user.

Zeno is not merely:

- a chat interface around a language model;
- a single LLM or a particular model vendor;
- a collection of unrelated assistants with separate memories;
- an unrestricted automation process with access to every device;
- a claim of human consciousness, emotion or perfect judgement;
- a feature that must execute every requested action regardless of permission, law, safety or platform constraints.

The product aspiration is a practical, extensible interpretation of a real-world JARVIS: a unified identity that coordinates tools, models, services and hardware. The aspiration is ambitious; each capability must still be implemented, tested and bounded individually.

## 2. Product identity and naming

| Name | Definition |
|---|---|
| **Zeno** | The user-facing digital identity: personality, continuity, memory, reasoning, planning and accountable action. |
| **Zeno Core** | The software control plane and runtime that implements Zeno's identity, policies, memory, model routing, orchestration and action coordination. |
| **ZenoOS** | The user's custom operating system, intended to provide a secure native environment and OS primitives for Zeno. |
| **Zeno Node** | A device-specific runtime or connector that gives Zeno presence on an existing OS or hardware platform. |
| **Zeno Agent** | A bounded specialist worker invoked by Zeno Core for a defined task. It is not a separate top-level identity. |
| **Zeno Sentinel** | The defensive security capability family for authorised devices, accounts and networks. |
| **Zeno Guardian** | The safety and emergency coordination capability family. |

Names are conceptual identifiers. They do not imply that the component is implemented or needs to be a separate process in the first release.

## 3. The ten product pillars

### 3.1 Identity and companionship

Zeno maintains a coherent identity and a stable communication style across sessions and devices. It learns user-approved preferences and context, remembers important commitments and relationships, adapts its tone to the setting, and can be warm, humorous or sarcastic when appropriate. It must not pretend to be a human, claim verified feelings or conceal its AI nature when disclosure is required.

### 3.2 Situational awareness

Zeno can use explicitly authorised information sources—such as active application context, selected windows, user-shared documents, calendar events, device status, voice input, sensors and approved integrations—to understand what is happening. It can correlate related context and offer timely help. Observation is visible, permissioned, minimised and revocable; covert recording or universal surveillance is not a product requirement.

### 3.3 Voice-first interaction

Speech is the primary interaction mode. A user should be able to invoke Zeno, speak naturally, interrupt, clarify and continue a conversation. Text and visual interfaces remain important for review, confirmation, accessibility, debugging and situations where speech is unsafe or impractical. Voice must not be the only control channel for critical actions.

### 3.4 Decision intelligence and autonomy

Zeno can plan and execute routine tasks within previously granted authority. It evaluates intent, information quality, uncertainty, reversibility, potential harm, user preference and policy. It requests approval when authority is absent, risk is high, intent is ambiguous or the action materially affects another person. Its confidence must be calibrated and evaluated; LLM self-reported confidence is not sufficient evidence.

### 3.5 Universal personal assistant

Zeno helps with email, messaging, calendars, reminders, search, research, bookings, shopping, files, travel, routine administration and supported calls. It uses official APIs or permitted platform interfaces where available, verifies execution outcomes and preserves a record of consequential actions.

### 3.6 Guardian and emergency support

Zeno supports user-triggered SOS, configured emergency workflows, authorised location sharing, incident context, contact escalation and approved sensor-triggered alerts. Deterministic and independently tested safety mechanisms must handle critical triggers. A probabilistic model is not the sole detector, dispatcher or source of emergency truth. Zeno must never delay a real emergency call while trying to collect unnecessary context.

### 3.7 Defensive cybersecurity

Zeno helps protect user-owned or explicitly authorised systems. It can inventory devices, identify anomalies, analyse logs and network metadata, recommend containment, and execute approved defensive controls such as firewall changes or network quarantine. Security testing must remain scoped and authorised. No unauthorised access, credential theft, destructive disruption, radio jamming or remote disabling of third-party systems is allowed.

### 3.8 Engineering and learning partner

Zeno understands project-specific repositories and engineering history, searches documentation, explains current work, generates and modifies code, runs tests and coordinates development agents. It must use repository evidence, respect project instructions, preserve changes and never claim a build or test passed without running it.

### 3.9 Personal life and business operations

Zeno can help track user-entered or connected health and fitness information, organise meals and groceries, manage household automation, and coordinate future business workflows. Health capabilities are informational and supportive, not diagnosis or emergency medical treatment. Financial, legal, healthcare and client-facing actions have stricter permission and audit requirements.

### 3.10 Universal device presence

Zeno should be accessible across ZenoOS, macOS, Windows, Linux, Android, iOS, vehicles, wearables, smart-home equipment and future hardware through platform-specific nodes and adapters. One identity and policy model should persist across devices. Device capability, background execution, permissions and availability differ by platform; no platform is assumed to permit unrestricted control.

## 4. Core product philosophy

1. **One identity, many implementations.** Device nodes and specialist agents serve one Zeno identity.
2. **Voice-first, not voice-only.** Speech is the natural default; visual and text confirmations remain available.
3. **Context before action.** Zeno should understand the relevant situation before selecting tools.
4. **Permission before power.** The system never treats model ability as user-granted authority.
5. **Local-first, not local-only.** Prefer local processing for sensitive and routine workloads; use external services only when enabled and disclosed.
6. **Modular by contract.** Capabilities are replaceable modules behind versioned interfaces.
7. **Fail safely.** Loss of a model, network, node or tool must not crash the OS or silently create unsafe actions.
8. **Evidence over assertion.** Every consequential action has an observable outcome and audit trail.
9. **User ownership.** The user can inspect, export, correct, revoke and delete data and permissions, subject to clearly explained legal or operational retention duties.
10. **No hidden magic.** Limitations, uncertainty and external dependencies are disclosed.

## 5. What “behaves like me” means

Zeno may learn and reproduce approved communication preferences and decision patterns. It does not automatically acquire authority to impersonate the user, make legal commitments, approve payments, fabricate personal experiences or misrepresent who is speaking.

The product should distinguish:

- **Style imitation:** wording, tone, formatting and level of formality based on user-approved examples.
- **Preference prediction:** estimating which option the user is likely to prefer.
- **Delegated authority:** permission to perform a specific action in a defined scope.
- **Identity representation:** claims made to other people about who authored, approved or performed an action.

Style imitation and preference prediction do not grant delegated authority or permit identity deception.

## 6. Product boundaries and non-goals

Zeno is not intended to:

- guarantee perfect understanding, judgement or availability;
- replace emergency services, medical professionals, legal professionals or financial advisers;
- secretly record people or bypass platform permission controls;
- access accounts, networks, devices or data without authorisation;
- jam or disrupt radio communications;
- disable or compromise third-party computers or devices;
- make high-impact commitments solely because an LLM predicts the user would agree;
- store every raw interaction forever by default;
- make the kernel dependent on a running LLM;
- require a single vendor, model, cloud service or device manufacturer.

## 7. System-level vision

The intended conceptual layering is:

```text
User / Environment
       |
Voice, Visual, Text, Device Events, Sensors, APIs
       |
Zeno Nodes (macOS / Windows / Linux / Android / iOS / ZenoOS / Edge)
       |
Zeno Core (Identity + Policy + Memory + Perception + Planning + Orchestration)
       |
Specialist Agents + Model Providers + Deterministic Services
       |
Authorised Tools / Applications / Hardware / External Services
```

The diagram describes responsibility, not a mandated deployment topology. A small prototype may combine components in one process. Security boundaries and interfaces should exist before services are split into microservices.

## 8. Relationship to ZenoOS

ZenoOS is an enabling platform, not a requirement for every Zeno feature to exist. Zeno Core should first be developed and tested on a supported host operating system. ZenoOS should progressively add native facilities: process isolation, memory management, scheduling, storage, networking, secure IPC, capability enforcement, device services, audio, display and power management.

**BASELINE-CONSTRAINT:** The existing ZenoOS PRD keeps AI out of Ring 0 and places the AI daemon (`zenod`) in userspace. This separation MUST be preserved unless a documented, reviewed ADR changes it. Kernel functions should be small, deterministic and independent of LLM availability.

## 9. Success criteria

Zeno is successful when a user can:

- invoke it naturally by voice and receive a contextually relevant response;
- move between devices without losing permitted task context;
- ask it to understand current work using authorised sources;
- delegate a bounded task and see what it plans to do;
- receive reliable, verifiable results rather than unsupported claims;
- trust that sensitive actions are governed by permissions and risk policy;
- inspect why an action occurred and revoke future authority;
- continue using essential local capabilities during network or model failure;
- extend Zeno with new devices or tools without rewriting its identity system.

No numerical product-quality target is approved in this document. Latency, availability, accuracy, battery, memory, privacy and task-success targets must be defined per feature and measured on named hardware and workloads.

## 10. Current project facts versus future vision

The supplied ZenoOS engineering documentary records the following as of 2026-11-17:

- Phase 1 kernel bootstrap and Limine handoff: recorded complete and verified.
- Phase 2 descriptors, exception handling, APIC timer and PS/2 keyboard IRQ work: recorded complete and verified.
- Phase 3 physical/virtual memory management and heap: marked next, not complete in the supplied snapshot.
- Phases 4–6: listed as future work in the supplied snapshot.

This documentation does not claim to have inspected the live repository or rerun its tests. Agents MUST inspect the current checkout before relying on this status.

## 11. Design questions that remain open

The following must be resolved through prototypes or ADRs:

- canonical portable implementation language and runtime for Zeno Core;
- first host platform and target hardware;
- local memory database and encryption/key-management design;
- event-bus and IPC technology per platform;
- exact model provider abstraction and local inference backends;
- voice stack, wake-word engine and supported audio hardware;
- visual-perception scope and consent interface;
- mobile platform capabilities and fallback behaviour;
- remote access topology and end-to-end authentication;
- emergency escalation providers, jurisdictions and verification rules;
- product licensing, distribution, updates and support model.

## 12. Document change history

| Version | Date | Change |
|---|---|---|
| 0.1 | 2026-11-17 | Initial consolidated vision derived from the owner's stated vision and supplied ZenoOS PRD/engineering documentary. |
