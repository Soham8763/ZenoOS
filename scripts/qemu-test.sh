#!/usr/bin/env bash
# ZenoOS automated QEMU regression suite.
#
# Boots the kernel headless, captures COM1 to a log, and asserts on serial lines.
# Each case rebuilds the ISO (optionally with a selftest-* Cargo feature).
#
# Case outcomes:
#   PASS   expected result observed
#   XFAIL  a KNOWN failure occurred exactly as documented (does not fail the suite)
#   XPASS  a known failure unexpectedly passed -> fix the expectation (fails the suite)
#   FAIL   anything else (fails the suite)
#
# Usage: scripts/qemu-test.sh [case-name ...]   (default: all cases)
set -u
ONLY="${*:-}"
cd "$(dirname "$0")/.."

LOG_DIR="${TMPDIR:-/tmp}/zenoos-qemu-test"
mkdir -p "$LOG_DIR"
TIMEOUT_S=${TIMEOUT_S:-25}
RESULTS=()
FAILED=0

# Optional key injection for a case (set before case_run, cleared by case_run):
#   KEYS="z e n o"        QEMU monitor key names, sent one by one after the boot pattern appears
#   KEYS_UNTIL="[KBD] key: o"   serial line that proves the last key arrived
KEYS=""
KEYS_UNTIL=""
# Optional per-case QEMU settings (cleared by case_run):
#   NO_SERIAL=1          omit the serial device entirely (boot must survive without a UART);
#                        needs UNTIL="" so the harness waits a fixed time instead of reading the log
#   QEMU_EXTRA="..."     extra QEMU arguments
#   SCREEN_CHECK="..."   after boot, take a screendump and run scripts/screen_check.py with this mode
NO_SERIAL=0
QEMU_EXTRA=""
SCREEN_CHECK=""
SCREEN_RESULT=""

# run_qemu <cpu> <log> <wait-pattern>: boot headless, stop when pattern appears or on timeout.
# The monitor socket lives in a short temp dir (macOS limits socket paths to 104 bytes).
run_qemu() {
  local cpu=$1 log=$2 until=$3
  local mon_dir; mon_dir=$(mktemp -d /tmp/zq.XXXXXX)
  : > "$log"
  local serial_args=(-serial "file:$log")
  [ "$NO_SERIAL" = 1 ] && serial_args=()
  # shellcheck disable=SC2086
  qemu-system-x86_64 -cpu "$cpu" -cdrom zenoos.iso ${serial_args[@]+"${serial_args[@]}"} $QEMU_EXTRA \
    -display none -monitor "unix:$mon_dir/m.sock,server,nowait" -no-reboot -m 512M >/dev/null 2>&1 &
  local pid=$! waited=0
  if [ -z "$until" ]; then
    sleep 10   # no serial log to wait on
  else
    while kill -0 "$pid" 2>/dev/null && [ "$waited" -lt $((TIMEOUT_S * 2)) ]; do
      grep -qF -- "$until" "$log" 2>/dev/null && break
      sleep 0.5; waited=$((waited + 1))
    done
  fi
  if [ -n "$KEYS" ] && kill -0 "$pid" 2>/dev/null; then
    for k in $KEYS; do
      printf 'sendkey %s\n' "$k" | nc -U -w1 "$mon_dir/m.sock" >/dev/null 2>&1
      sleep 0.4
    done
    waited=0
    while kill -0 "$pid" 2>/dev/null && [ "$waited" -lt 10 ]; do
      grep -qF -- "$KEYS_UNTIL" "$log" 2>/dev/null && break
      sleep 0.5; waited=$((waited + 1))
    done
  fi
  if [ -n "$SCREEN_CHECK" ] && kill -0 "$pid" 2>/dev/null; then
    sleep 1
    printf 'screendump %s/s.ppm\n' "$mon_dir" | nc -U -w1 "$mon_dir/m.sock" >/dev/null 2>&1
    sleep 1.5
    SCREEN_RESULT=$(python3 scripts/screen_check.py "$mon_dir/s.ppm" "$SCREEN_CHECK" 2>&1 | tail -1)
  fi
  kill "$pid" 2>/dev/null; wait "$pid" 2>/dev/null
  rm -rf "$mon_dir"
}

# has <log> <fixed-string>
has() { grep -qF -- "$2" "$1"; }

# check_all <log> <string>...: echo the first missing string, return 1 if any is missing.
check_all() {
  local log=$1; shift
  for s in "$@"; do
    has "$log" "$s" || { echo "$s"; return 1; }
  done
  return 0
}

record() { RESULTS+=("$(printf '%-6s %-14s %s' "$1" "$2" "$3")"); [ "$1" = FAIL ] || [ "$1" = XPASS ] && FAILED=1; }

# case_run <name> <cpu> <features> <expect: pass|xfail> <wait-pattern> <required...> -- <forbidden...>
case_run() {
  local name=$1 cpu=$2 features=$3 expect=$4 until=$5; shift 5
  local req=() forb=() mode=req
  for a in "$@"; do
    if [ "$a" = "--" ]; then mode=forb; continue; fi
    if [ $mode = req ]; then req+=("$a"); else forb+=("$a"); fi
  done
  if [ -n "${ONLY:-}" ] && ! echo " $ONLY " | grep -q " $name "; then KEYS=""; KEYS_UNTIL=""; NO_SERIAL=0; QEMU_EXTRA=""; SCREEN_CHECK=""; return; fi

  local log="$LOG_DIR/$name.log"
  if ! make iso FEATURES="$features" >"$LOG_DIR/$name.build.log" 2>&1; then
    KEYS=""; KEYS_UNTIL=""; NO_SERIAL=0; QEMU_EXTRA=""; SCREEN_CHECK=""
    record FAIL "$name" "build failed (see $LOG_DIR/$name.build.log)"; return
  fi
  run_qemu "$cpu" "$log" "$until"
  KEYS=""; KEYS_UNTIL=""
  local screen_ok=1 screen_msg=""
  if [ -n "$SCREEN_CHECK" ] && [ "$SCREEN_RESULT" != "ok" ]; then screen_ok=0; screen_msg="screen check ($SCREEN_CHECK): ${SCREEN_RESULT:-no result}"; fi
  NO_SERIAL=0; QEMU_EXTRA=""; SCREEN_CHECK=""; SCREEN_RESULT=""

  local missing ok=1 bad=""
  [ "$screen_ok" = 0 ] && { ok=0; bad="$screen_msg"; }
  if [ ${#req[@]} -gt 0 ]; then missing=$(check_all "$log" "${req[@]}") || ok=0; fi
  for f in "${forb[@]:-}"; do
    [ -n "$f" ] && has "$log" "$f" && { ok=0; bad="forbidden line present: $f"; }
  done

  if [ "$expect" = pass ]; then
    if [ $ok = 1 ]; then record PASS "$name" "cpu=$cpu"
    else record FAIL "$name" "cpu=$cpu missing='${missing:-}' ${bad} (log: $log)"; fi
  else
    if [ $ok = 1 ]; then record XPASS "$name" "known failure no longer reproduces: update expectation"
    elif has "$log" "Vec  : 0x0e  #PF" && has "$log" "xAPIC MMIO" && check_all "$log" "${PRE_APIC[@]}" >/dev/null; then
      record XFAIL "$name" "cpu=$cpu known failure (ADR-0005): #PF in xAPIC path"
    else record FAIL "$name" "cpu=$cpu failed differently from the documented #PF (log: $log)"; fi
  fi
}

# Lines printed before the APIC is touched: must appear even in the known-failing xAPIC case.
PRE_APIC=("[ZenoOS] CPU:" "[ZenoOS] GDT loaded" "[ZenoOS] IDT loaded" "[ZenoOS] Frame allocator:"
          "[TEST] frame-alloc ... PASS" "CR3 switched to kernel-owned page tables"
          "[TEST] paging ... PASS" "[ZenoOS] Kernel heap:" "[TEST] heap ... PASS")

BOOT_COMMON=("${PRE_APIC[@]}" "Local APIC enabled" "LINT0 set to ExtINT"
             "APIC timer calibrated" "[TEST] spinlock-irq ... PASS" "[TEST] exception-regs ... PASS" "#BP self-test passed" "[TICK] 3000 ms"
             "Boot complete")
FORBID=("KERNEL EXCEPTION" "KERNEL PANIC")

# x2APIC path (QEMU -cpu max): no APIC MMIO, so the apic-mmio check is skipped.
case_run boot-max max "" pass "[TICK] 3000 ms" \
  "${BOOT_COMMON[@]}" "x2APIC enabled" "[TEST] apic-mmio ... SKIP" -- "${FORBID[@]}"

# xAPIC MMIO path (no x2APIC): the register page is mapped uncached by mm::paging::map_mmio.
# This was the documented known failure (ADR-0005) until Phase 3 step 3 fixed it.
case_run boot-qemu64 qemu64 "" pass "[TICK] 3000 ms" \
  "${BOOT_COMMON[@]}" "xAPIC MMIO" "(uncached, kernel-mapped)" "[TEST] apic-mmio ... PASS" -- "${FORBID[@]}"

# Keyboard IRQ1 still travels through the legacy 8259 (debt D-14). Inject keys through the QEMU
# monitor under both APIC modes and require every key to reach the ISR.
KEYS="z e n o"; KEYS_UNTIL="[KBD] key: o"
case_run kbd-max max "" pass "[TICK] 1000 ms" \
  "[KBD] key: z" "[KBD] key: e" "[KBD] key: n" "[KBD] key: o" -- "${FORBID[@]}"
KEYS="z e n o"; KEYS_UNTIL="[KBD] key: o"
case_run kbd-qemu64 qemu64 "" pass "[TICK] 1000 ms" \
  "[KBD] key: z" "[KBD] key: e" "[KBD] key: n" "[KBD] key: o" -- "${FORBID[@]}"

# No UART at all (like many laptops): boot must complete and put its output on the screen.
# QEMU returns 0xFF for unassigned ports, as real buses usually do; the kernel must detect the
# missing UART instead of waiting on it. (A bus that returns 0x00 cannot be reproduced here.)
NO_SERIAL=1; QEMU_EXTRA="-nodefaults -vga std"; SCREEN_CHECK="rows>=17"
case_run no-serial max "" pass "" -- "KERNEL EXCEPTION"

# Console scrolling: 120 lines through a 76-line screen must leave it full, anchored at the top
# and clear of the margins.
SCREEN_CHECK="scroll"
case_run console-scroll max selftest-console-scroll pass "[SELFTEST] console scroll done" \
  "[SELFTEST] console scroll done" -- "KERNEL EXCEPTION"

# Spurious interrupt vectors (APIC 0xFF, 8259 0x27 / 0x2F) must be survivable, and the timer
# must keep running afterwards.
case_run spurious max selftest-spurious pass "[TICK] 1000 ms" \
  "[SELFTEST] spurious vectors survived" "Boot complete" -- "KERNEL EXCEPTION"

# A CPU without NX must be refused with a clear message instead of dying on a bad wrmsr (D-15).
case_run no-nx "qemu64,-nx" "" pass "KERNEL PANIC" \
  "nx=false" "lacks the NX (no-execute) bit" -- "KERNEL EXCEPTION"

# Deliberate fatal exceptions: each must produce a formatted crash dump.
case_run exc-de max selftest-de pass "KERNEL EXCEPTION" \
  "[SELFTEST] triggering #DE" "Vec  : 0x00  #DE" "ErrC :" "RIP  :"
case_run exc-gp max selftest-gp pass "KERNEL EXCEPTION" \
  "[SELFTEST] triggering #GP" "Vec  : 0x0d  #GP"
case_run exc-pf max selftest-pf pass "KERNEL EXCEPTION" \
  "[SELFTEST] triggering #PF" "Vec  : 0x0e  #PF"
# Heap guard page: one byte past the heap -> not-present write (0x2) at exactly the heap end.
case_run exc-heap-guard max selftest-heap-guard pass "KERNEL EXCEPTION" \
  "[SELFTEST] writing one byte past the kernel heap" "Vec  : 0x0e  #PF" "ErrC : 0x0000000000000002" "CR2  : 0xffffc00000400000"

# Out of memory: controlled panic with the allocator's message, not an exception.
case_run exc-oom max selftest-oom pass "KERNEL PANIC" \
  "[SELFTEST] requesting more memory than the heap has" "memory allocation of 8388608 bytes failed" -- "KERNEL EXCEPTION"

# Kernel stack overflow: the guard page faults, the #PF frame cannot be pushed, #DF runs on IST1.
case_run exc-stack-guard max selftest-stack-guard pass "KERNEL EXCEPTION" \
  "[SELFTEST] overflowing the kernel stack" "Vec  : 0x08  #DF"

case_run exc-df max selftest-df pass "KERNEL EXCEPTION" \
  "[SELFTEST] triggering #DF" "Vec  : 0x08  #DF"

# W^X / NX enforcement by the kernel-owned page tables (error codes are architectural):
#   0x3  = protection violation on a write (P|W);  0x11 = protection violation on an instruction fetch (P|I/D).
case_run exc-wx-text max selftest-wx-text pass "KERNEL EXCEPTION" \
  "[SELFTEST] writing to kernel .text" "Vec  : 0x0e  #PF" "ErrC : 0x0000000000000003"
case_run exc-wx-rodata max selftest-wx-rodata pass "KERNEL EXCEPTION" \
  "[SELFTEST] writing to kernel .rodata" "Vec  : 0x0e  #PF" "ErrC : 0x0000000000000003"
case_run exc-nx-exec max selftest-nx-exec pass "KERNEL EXCEPTION" \
  "[SELFTEST] executing from a non-executable data page" "Vec  : 0x0e  #PF" "ErrC : 0x0000000000000011"

# Restore a plain (feature-free) ISO so `make run` after the suite is unchanged.
make iso >/dev/null 2>&1

echo
echo "=== ZenoOS QEMU test results ==="
printf '%s\n' "${RESULTS[@]}"
echo "logs: $LOG_DIR"
[ "$FAILED" = 0 ] && echo "SUITE: OK" || echo "SUITE: FAILED"
exit "$FAILED"
