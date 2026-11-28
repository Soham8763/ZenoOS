# 08 — Device and Hardware Integration

**Document ID:** ZENO-DEV-008  
**Version:** 0.1  
**Status:** PROPOSED BASELINE — each adapter requires platform validation  
**Last updated:** 2026-11-17

## 1. Purpose

Zeno should have one identity across many physical devices, but it cannot assume that all devices expose the same APIs or permissions. This document defines the portable node model and the platform/hardware adapter strategy.

**Design rule:** Zeno Core owns identity, policy, memory and task orchestration. A device node exposes only the capabilities that the local operating system, hardware, provider and user actually permit.

## 2. Node model

A **Zeno Node** is a device-side runtime/connector that:
- authenticates itself to the Zeno identity;
- reports software, hardware and capability information;
- receives authorised tasks;
- exposes local interfaces through typed adapters;
- performs local processing when appropriate;
- reports task state, evidence and failures;
- enforces local permissions and resource constraints;
- can be paused, revoked or wiped according to device policy.

Node classes:

| Node class | Examples | Typical responsibility |
|---|---|---|
| Primary compute | ZenoOS machine, desktop/server | Core runtime, durable local memory, model inference and orchestration |
| Desktop companion | macOS, Windows, Linux | Voice, application context, files, development tools and local automation |
| Mobile companion | Android, iOS | Voice UI, notifications, location/SOS within supported permissions, handoff |
| Wearable | Watch, headset, dedicated button | Short commands, alerts, activity sensors and SOS trigger |
| Vehicle node | Supported vehicle API/head unit/phone bridge | Low-distraction voice, route/vehicle status and approved safety events |
| Home/edge node | Router, hub, camera, ESP32/Raspberry Pi | Smart-home control, sensors, local network inventory and automation |
| Peripheral adapter | Microphone, speaker, camera, display | Normalised hardware capability access |

## 3. Portable node architecture

```text
Platform UI / OS
      |
Native Permissions and System APIs
      |
Zeno Node Runtime
  +-- Node Identity & Pairing
  +-- Capability Discovery
  +-- Local Policy Enforcement
  +-- Platform Adapter Registry
  +-- Local Event Collector
  +-- Resource/Power Manager
  +-- Secure Sync Client
  +-- Voice/Display Components (if supported)
      |
Versioned Zeno Node Protocol
      |
Authenticated Zeno Core / trusted peer node
```

The node must remain useful when disconnected where practical. It must clearly distinguish local-only capability from capability requiring the primary node, internet or provider.

## 4. Capability manifest

Each node SHOULD publish a signed/authenticated capability manifest:

```json
{
  "node_id": "opaque-device-id",
  "node_class": "desktop|mobile|wearable|vehicle|home|edge",
  "platform": {"name": "macOS", "version": "platform-version", "arch": "arm64"},
  "zeno_node_version": "0.1.0",
  "capabilities": [
    {
      "capability_id": "audio.input.push_to_talk",
      "available": true,
      "permission_state": "granted",
      "scope": "default_microphone",
      "execution_mode": "local",
      "limitations": []
    }
  ],
  "resource_profile": {"memory_class": "low", "battery_powered": false},
  "last_attested_at": "RFC3339"
}
```

Do not include precise location, serial numbers or hardware identifiers unless needed and explicitly permitted. Capability manifests report availability; they do not grant authority. The policy engine must separately authorise each use.

## 5. Platform adapter contract

Every adapter must implement a stable interface or an equivalent contract with:
- `capability_id` and semantic version;
- `discover()` — report availability and current permission state;
- `request_permission()` — invoke platform consent flow where applicable;
- `execute(request, capability)` — perform bounded operation;
- `observe()` — subscribe to supported events;
- `cancel(operation_id)` — cancel where possible;
- `health()` — report status;
- `revoke()` — stop access and clear local credentials;
- `limits()` — expose payload, rate, background, hardware and OS limits.

The adapter MUST reject requests not covered by both platform permission and Zeno capability authority. A permission granted at the operating-system level is not equivalent to Zeno's user-delegated action policy.

## 6. Desktop platforms

### 6.1 macOS

Potential adapter areas:
- microphone/camera and location permissions through supported system APIs;
- Accessibility APIs for authorised UI context/control;
- Apple Events/Shortcuts where the target app and OS permit it;
- file access through selected folders/bookmarks or app sandbox permissions;
- notification handling through supported APIs;
- local model runtime such as Ollama as an optional inference provider;
- launch/login agents for user-approved background operation.

Constraints:
- macOS privacy permissions and app sandboxing limit access; do not assume unrestricted file, screen, microphone, automation or input monitoring.
- Some automation requires user-granted Accessibility or Automation permission and may change across OS releases.
- Prefer supported APIs over pixel/coordinate automation. UI automation is a fallback and needs resilient selectors, timeouts and visible action feedback.
- Do not store provider credentials in plain config files or shell history.

### 6.2 Windows

Potential adapter areas:
- Windows UI Automation for accessible UI trees;
- Windows notifications and supported app integrations;
- approved services and scheduled tasks;
- filesystem ACL-aware file access;
- Windows service or user-session components with separate privileges;
- native speech/audio interfaces.

Constraints:
- separate interactive user process from privileged service;
- request only required privileges;
- respect UAC and user-session boundaries;
- avoid running the AI agent as LocalSystem or administrator for convenience;
- use UI Automation patterns and stable element identifiers instead of coordinate clicks where possible.

Microsoft describes UI Automation as an accessibility framework that exposes programmatic access to UI elements for assistive technology and testing. See [Microsoft UI Automation overview](https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-uiautomationoverview).

### 6.3 Linux

Potential adapter areas:
- D-Bus for service/application communication;
- desktop portals for user-mediated file, screen, camera and other access;
- PipeWire for audio/video graph access where configured;
- systemd user services for lifecycle management;
- desktop accessibility interfaces;
- udev for device discovery with least privilege;
- namespaces, seccomp and other OS controls for sandboxing where available.

Constraints:
- Linux distributions and desktop environments vary; capability discovery and fallback are mandatory.
- Never assume that a device file or D-Bus method is safe simply because it is present.
- Prefer user-session services; privileged system daemon interfaces must be narrow and authenticated.

## 7. Mobile platforms

### 7.1 Android

Potential adapter areas:
- voice UI and user-invoked foreground audio features;
- notifications and notification actions;
- scheduled/background work through platform-supported mechanisms;
- location and sensor integrations with permission;
- selected intents/deep links and official service APIs;
- platform-supported call screening or telecom integrations where eligible and approved.

Constraints:
- Android background execution is controlled and version-dependent. Foreground services are intended for user-noticeable work and require a persistent notification; background work should use suitable platform scheduling APIs.
- Background microphone, call, notification and location access may have restrictions, special permissions, store policy and device-vendor differences.
- Do not promise arbitrary call answering, listening to other apps or unrestricted background wake-word capture.
- Always document supported Android versions and required permission declarations.

See [Android background work/services](https://developer.android.com/develop/background-work/services) and [background execution limits](https://developer.android.com/about/versions/oreo/background).

### 7.2 iOS

Potential adapter areas:
- voice interaction while the app is active;
- approved background modes and event-driven wake-ups;
- notifications and user actions;
- location and health data through supported permissioned APIs;
- Shortcuts/App Intents or provider APIs where available;
- CallKit-related integration for eligible calling experiences, subject to current API policy and implementation.

Constraints:
- iOS controls background execution and can suspend an app. A third-party assistant cannot be assumed to run continuously, capture all audio, inspect other apps, answer every cellular call or automate arbitrary UI.
- Background modes are limited to approved use cases; they are not a general-purpose always-on execution permission.
- Design an app-active, event-driven, notification and wearable-assisted experience rather than promising unrestricted background autonomy.

See [Apple's background execution sequence](https://developer.apple.com/documentation/uikit/about-the-background-execution-sequence). Re-check the current Apple documentation and App Store rules for every release target.

## 8. Voice and audio hardware

Audio capability should be abstracted into:
- input device discovery;
- push-to-talk;
- wake-word detection;
- voice activity detection;
- echo cancellation/noise handling;
- speech recognition;
- speaker/voice response;
- interruption/cancel;
- mute state and indicator.

Requirements:
- choose input/output devices explicitly when several are available;
- handle device removal while recording/playback;
- handle permission revoked mid-session;
- minimise raw audio retention;
- avoid cloud transcription unless permitted;
- distinguish the user's voice from TV/media/another speaker where feasible, but do not use speaker recognition as the only high-impact authenticator.

## 9. Camera, display and screen hardware

Visual input may be used for user-requested scene/document interpretation or supported safety contexts. Camera access must be explicit, visible and purpose-limited. Display adapters should support status, approval preview, emergency state and accessible alternatives.

For desktop context, prefer structured application/accessibility APIs and user-selected windows over unrestricted screenshots. For cameras, avoid recording by default; process frames locally where feasible and discard raw frames unless retention is explicitly required and authorised.

## 10. Home and IoT integration

Recommended integration strategy:
- use an established home automation hub as an adapter boundary where practical;
- use standard, documented local APIs/protocols supported by the selected devices;
- maintain a device registry with owner, room, capability, firmware, network identity and trust state;
- separate observation permissions from control permissions;
- require explicit control scopes for locks, alarms, garage doors, heaters and other high-impact devices;
- validate safe state, physical feedback and command acknowledgement;
- avoid exposing device admin interfaces directly to the internet.

Potential hardware families include microcontrollers, single-board computers, routers, cameras, environmental sensors, door/window sensors, speakers, displays, smart plugs and vehicle interfaces. Each integration requires a device-specific threat and safety review.

## 11. Vehicle and mobility integrations

Zeno should support low-distraction voice interactions and authorised vehicle information. Do not assume a universal vehicle API. Integrate through supported head units, mobile device services, approved telematics interfaces or hardware adapters.

Driving mode requirements:
- short spoken responses;
- minimise visual interaction;
- do not suggest reading or typing while driving;
- defer non-urgent notifications;
- route urgent safety information clearly;
- avoid direct control of steering, braking or acceleration unless a separate certified vehicle system and legal framework explicitly support it. Zeno is not an autonomous driving controller in this specification.

## 12. Security and pairing

- Pair devices through an authenticated user-mediated process.
- Show device name, platform and requested capabilities before pairing.
- Give each node its own credentials.
- Permit remote revocation and key rotation.
- Do not trust local network presence alone.
- Protect node-to-core sessions with authenticated encryption and replay prevention.
- Require re-authentication for high-risk capability grants.
- A lost/stolen mobile node should be revocable without losing the user's canonical data.

## 13. Device failure and offline semantics

Each capability must declare:
- whether it works locally or requires a remote node;
- whether it requires the internet;
- whether it is safe to queue offline;
- maximum acceptable staleness;
- whether retry is safe;
- what the user sees when unavailable.

Examples:
- A reminder may queue offline.
- Sending an email must reconcile provider state before retry.
- A location reading must show its timestamp and accuracy.
- A smart lock command must verify actuator state, not simply command acceptance.
- Emergency notification must report channel failure and use only configured fallbacks.

## 14. Compatibility matrix

Maintain a living matrix per release:

| Platform/device | Minimum version | Supported capabilities | Permission requirements | Limitations | Test hardware |
|---|---|---|---|---|---|
| macOS | OPEN | OPEN | OPEN | OPEN | OPEN |
| Windows | OPEN | OPEN | OPEN | OPEN | OPEN |
| Linux distro/DE | OPEN | OPEN | OPEN | OPEN | OPEN |
| Android | OPEN | OPEN | OPEN | OPEN | OPEN |
| iOS | OPEN | OPEN | OPEN | OPEN | OPEN |
| ZenoOS x86_64 | current project target | staged | staged | under development | QEMU + named hardware |
| IoT/vehicle/wearable | per device | per adapter | per device | per adapter | named model |

Do not say “supports Android” or “supports iOS” without naming what features, OS versions and permission states are supported.

## 15. Testing requirements

- adapter contract tests;
- permission granted/denied/revoked tests;
- app background/suspension tests;
- device unplug/reconnect;
- node loss and re-pairing;
- stale capability manifests;
- network partition and offline queue tests;
- audio device switch and noise tests;
- location denial/stale accuracy tests;
- home automation physical feedback tests;
- smart lock/door alarm fail-safe tests;
- driving distraction review;
- platform update regression tests.

## 16. Open decisions

- desktop runtime and UI frameworks;
- mobile frameworks and native integration boundaries;
- secure pairing and sync protocol;
- home automation hub and initial device family;
- voice hardware and wake-word method;
- vehicle integration path;
- minimum supported OS versions;
- whether a dedicated Zeno edge/home appliance will be developed.

## 17. References

- [Microsoft UI Automation overview](https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-uiautomationoverview).
- [Apple background execution sequence](https://developer.apple.com/documentation/uikit/about-the-background-execution-sequence).
- [Android background work/services](https://developer.android.com/develop/background-work/services).
- [Home Assistant documentation](https://www.home-assistant.io/docs/) — candidate integration ecosystem, not a required dependency.

## 18. Change history

| Version | Date | Change |
|---|---|---|
| 0.1 | 2026-11-17 | Initial node and hardware integration model. |
