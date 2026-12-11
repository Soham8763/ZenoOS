# ADR-0002 — Kernel-Managed Capabilities and Deprecation of Raw Packet Injection

- **Status:** ACCEPTED
- **Date:** 2026-11-17
- **Decision owners/reviewers:** Project Owner & Operating System Architect
- **Requirements affected:** ZR-006, ZR-SEC-001, ZR-SEC-004, ZENO-ARCH-002, ZENO-OS-009
- **Related documents:** [docs/zeno/07_SECURITY_AND_PRIVACY.md](../docs/zeno/07_SECURITY_AND_PRIVACY.md), [docs/zeno/09_ZENOOS_INTEGRATION.md](../docs/zeno/09_ZENOOS_INTEGRATION.md), [PRD.md](../PRD.md)

## Context

The legacy ZenoOS PRD (`PRD.md`, Section 3.6) proposed an ad-hoc system call: `sys_packet_inject(raw_frame)` intended for network auditing and penetration testing by the userspace AI daemon.

This proposal poses critical security and ethical vulnerabilities:
1. An un-gated raw packet injection interface exposes the host network to spoofing, packet flooding, unauthorized network reconnaissance, and radio/network disruption.
2. Section 3.7 of [00_MASTER_VISION.md](../docs/zeno/00_MASTER_VISION.md) and Section 10 of [01_PRODUCT_REQUIREMENTS.md](../docs/zeno/01_PRODUCT_REQUIREMENTS.md) strictly forbid unauthorized cyber activity, network disruption, credential theft, or destructive payloads.
3. String-based or model-generated permission tokens can be forged or hallucinated.

## Decision drivers

- Strict capability-based security model in ZenoOS.
- Absolute rejection of un-gated packet injection primitives.
- Deterministic capability handles managed entirely within Ring 0.
- Kernel auditability, resource bounding, and instantaneous revocation.

## Options considered

### Option A — Retain `sys_packet_inject(raw_frame)` as Specified in PRD
- Benefits: Simple prototype syscall for network frame testing.
- Costs/risks: Severe security hazard; potential for malware or prompt injection to abuse network interfaces; violates master safety guidelines.

### Option B — String-Based Capability Tokens Passed from Userspace
- Benefits: Human-readable permissions.
- Costs/risks: Parsing overhead in kernel; forgery and string manipulation vulnerabilities; difficult revocation.

### Option C — Kernel-Managed Opaque Capability Handles (Selected)
- Benefits: Capabilities are represented as kernel-managed integer handles or table indices mapped to validated in-kernel capability records. The kernel validates ownership, permitted interface, destination scope, rate limits, and expiration on every call.
- Costs/risks: Requires kernel capability table implementation in Phase 6.

## Decision

1. **Unrestricted `sys_packet_inject(raw_frame)` is REJECTED.** It is removed from the ZenoOS system call specification.
2. Any future raw or low-level network operations will require an explicit, kernel-managed capability handle: `CAP_NET_RAW_DIAGNOSTIC`.
3. Capabilities MUST be kernel-managed objects, not user-provided strings or model-generated tokens.
4. Every capability will include:
   - Specific bound network interface (e.g., loopback or explicitly authorized test interface).
   - Restricted destination subnet / target range.
   - Strict rate limiting and packet-per-second ceilings.
   - Non-extendable expiration timestamp and explicit revocation ID.
5. All capability invocations and rejected attempts are logged to an append-only in-kernel audit buffer.

## Consequences

### Positive
- Prevents rogue agents or compromised userspace processes from injecting unauthorized packets into external networks.
- Enforces the principle of least privilege across all system calls.
- Aligns ZenoOS with modern microkernel capability architectures (e.g., seL4).

### Negative / trade-offs
- Writing network diagnostic tools requires acquiring explicit capability handles rather than opening raw sockets immediately.

### Security and privacy consequences
- Eliminates a primary attack surface for malicious prompt injection attempting network exfiltration or disruption.

## Verification plan

- Negative tests in OS Phase 6: Verify that a Ring 3 process without `CAP_NET_RAW_DIAGNOSTIC` attempting raw transmission immediately triggers an `EPERM` or General Protection Fault.
- Scope tests: Verify that a process granted a capability for `127.0.0.1` cannot transmit to external subnets.
- Revocation tests: Verify that revoking a handle in the kernel immediately causes subsequent operations to fail.



## Review note (2026-12-11)

Reviewed by Claude on the owner's delegation ("do it yourself"). This is the same agent that wrote the surrounding code, not an independent review; status stays ACCEPTED as recorded by the owner on 2026-11-17, and the owner may overrule any note below.

- Sound. No change to the decision.
- Clarify before Phase 6: the verification plan says an unprivileged raw transmit gives "`EPERM` or a General Protection Fault". Pick one. Recommendation: return an error code (`EPERM`-style) from the syscall and audit it; a fault would kill the process for an expected, recoverable denial.
- "Non-extendable expiration timestamp" needs a monotonic kernel clock; the APIC tick counter (`TICK_COUNT`) is the current candidate but drifts and is per-boot only.
- Raw network access depends on the Phase 5 NIC driver; the capability table itself is Phase 6.


## Amendment 1 (2026-12-11)

Decided by Claude under the owner's delegation ("take the decision which is needed for the overall project"). Refines the Decision section; nothing above is reversed. The owner may overrule.

**A1. Denial is an error return, not a fault.** A syscall that lacks the required capability, or whose capability is expired, revoked or out of scope, returns a negative error code (`EPERM` for missing/revoked/expired, `EINVAL` for out-of-scope arguments) and writes an audit record. It never raises a CPU exception. The "General Protection Fault" alternative in the verification plan is removed. Reason: denial is an expected, recoverable event; killing the caller would hide it from a well-behaved process and make it hard to test.
