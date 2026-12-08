//! Local APIC initialization and periodic timer.
//!
//! Strategy:
//! 1. Remap and mask the legacy 8259 PIC (vectors 0x20–0x2F).
//! 2. Detect x2APIC support (CPUID.1:ECX[21]).
//!    - If available: enable x2APIC via IA32_APIC_BASE MSR — no MMIO needed.
//!    - Otherwise: xAPIC MMIO. The register page is mapped uncached (PCD+PWT) into the
//!      kernel's MMIO window with `mm::paging::map_mmio`; the HHDM does not cover it.
//! 3. Enable the Local APIC (Spurious Interrupt Vector Register) and put LINT0 in ExtINT
//!    (virtual-wire) mode so the legacy PIC's keyboard IRQ is still delivered.
//! 4. Calibrate the APIC timer against PIT channel 2 (~10 ms window).
//! 5. Program the APIC timer in periodic mode at ~100 Hz (vector 0x20).

use core::arch::asm;
use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

// ── Global tick counter ───────────────────────────────────────────────────────
pub static TICK_COUNT: AtomicU64 = AtomicU64::new(0);

// ── Mode flag ─────────────────────────────────────────────────────────────────
static X2APIC_MODE: AtomicBool = AtomicBool::new(false);

// ── xAPIC register offsets (from MMIO base) ──────────────────────────────────
const APIC_EOI: u32 = 0x0B0;
const APIC_SPURIOUS: u32 = 0x0F0;
const APIC_LINT0: u32 = 0x350;
const APIC_TIMER_LVT: u32 = 0x320;
const APIC_TIMER_INIT: u32 = 0x380;
const APIC_TIMER_CURRENT: u32 = 0x390;
const APIC_TIMER_DIVIDE: u32 = 0x3E0;

// ── APIC flags ────────────────────────────────────────────────────────────────
const APIC_TIMER_PERIODIC: u32 = 1 << 17;
const APIC_SPURIOUS_ENABLE: u32 = 1 << 8;
/// LVT delivery mode 111b = ExtINT, unmasked, edge-triggered (the 8259 "virtual wire").
const APIC_LVT_EXTINT: u32 = 0b111 << 8;

// ── xAPIC virtual MMIO base (used only in xAPIC fallback) ────────────────────
static APIC_VIRT_BASE: AtomicU64 = AtomicU64::new(0);
static APIC_PHYS_BASE: AtomicU64 = AtomicU64::new(0);

// ── Low-level I/O ─────────────────────────────────────────────────────────────

#[inline(always)]
unsafe fn outb(port: u16, val: u8) {
    asm!("out dx, al", in("dx") port, in("al") val, options(nomem, nostack, preserves_flags));
}

#[inline(always)]
unsafe fn inb(port: u16) -> u8 {
    let v: u8;
    asm!("in al, dx", out("al") v, in("dx") port, options(nomem, nostack, preserves_flags));
    v
}

#[inline(always)]
unsafe fn io_wait() { outb(0x80, 0); }

// ── MSR helpers ───────────────────────────────────────────────────────────────

#[inline(always)]
pub(crate) unsafe fn rdmsr(msr: u32) -> u64 {
    let lo: u32; let hi: u32;
    asm!("rdmsr", in("ecx") msr, out("eax") lo, out("edx") hi, options(nomem, nostack, preserves_flags));
    ((hi as u64) << 32) | lo as u64
}

#[inline(always)]
pub(crate) unsafe fn wrmsr(msr: u32, val: u64) {
    asm!("wrmsr", in("ecx") msr, in("eax") val as u32, in("edx") (val >> 32) as u32, options(nomem, nostack, preserves_flags));
}

use super::cpu::cpuid;

// ── Unified APIC register access ──────────────────────────────────────────────

unsafe fn apic_write(offset: u32, val: u32) {
    if X2APIC_MODE.load(Ordering::Relaxed) {
        wrmsr(0x800 + (offset >> 4), val as u64);
    } else {
        let base = APIC_VIRT_BASE.load(Ordering::Relaxed);
        core::ptr::write_volatile((base + offset as u64) as *mut u32, val);
    }
}

unsafe fn apic_read(offset: u32) -> u32 {
    if X2APIC_MODE.load(Ordering::Relaxed) {
        rdmsr(0x800 + (offset >> 4)) as u32
    } else {
        let base = APIC_VIRT_BASE.load(Ordering::Relaxed);
        core::ptr::read_volatile((base + offset as u64) as *const u32)
    }
}

unsafe fn apic_send_eoi() {
    if X2APIC_MODE.load(Ordering::Relaxed) {
        wrmsr(0x80B, 0); // x2APIC EOI MSR
    } else {
        let base = APIC_VIRT_BASE.load(Ordering::Relaxed);
        core::ptr::write_volatile((base + APIC_EOI as u64) as *mut u32, 0);
    }
}

// ── 8259 PIC: remap to 0x20–0x2F, then mask all ──────────────────────────────

unsafe fn remap_and_mask_pic() {
    outb(0x20, 0x11); io_wait(); outb(0xA0, 0x11); io_wait();
    outb(0x21, 0x20); io_wait(); outb(0xA1, 0x28); io_wait();
    outb(0x21, 4);    io_wait(); outb(0xA1, 2);    io_wait();
    outb(0x21, 0x01); io_wait(); outb(0xA1, 0x01); io_wait();
    // Mask all IRQs on master PIC EXCEPT IRQ 1 (PS/2 keyboard = bit 1 cleared)
    outb(0x21, 0xFD); io_wait();
    // Mask all IRQs on slave PIC
    outb(0xA1, 0xFF); io_wait();
}

// ── PIT channel 2 delay (~10 ms) ─────────────────────────────────────────────
// PIT runs at 1.193182 MHz; 11932 ticks ≈ 10 ms.

unsafe fn pit_delay_10ms() {
    const TICKS: u16 = 11932;
    outb(0x61, inb(0x61) & 0xFC);     // disable channel-2 gate
    outb(0x43, 0xB2);                  // channel 2, mode 0, lo/hi
    outb(0x42, (TICKS & 0xFF) as u8); io_wait();
    outb(0x42, (TICKS >> 8) as u8);   io_wait();
    outb(0x61, (inb(0x61) & 0xFE) | 0x01); // enable gate
    while inb(0x61) & 0x20 == 0 {}   // poll OUT pin (bit 5)
}

// ── Public init ───────────────────────────────────────────────────────────────

/// Initialize the Local APIC and arm the periodic timer at ~100 Hz.
/// Requires the kernel page tables (`mm::paging`) to be active: the xAPIC path maps its
/// register page through them.
pub fn init_apic() {
    unsafe {
        // 1. Silence legacy PIC
        remap_and_mask_pic();
        crate::serial_println!("[ZenoOS] Legacy 8259 PIC remapped (0x20–0x2F) and masked.");

        // 2. Probe x2APIC (CPUID leaf 1, ECX bit 21)
        let (_, _, ecx, _) = cpuid(1);
        let has_x2apic = (ecx >> 21) & 1 != 0;

        let apic_base_msr = rdmsr(0x1B);

        if has_x2apic {
            // Enable x2APIC (bit 10) + global enable (bit 11)
            wrmsr(0x1B, apic_base_msr | (1 << 10) | (1 << 11));
            X2APIC_MODE.store(true, Ordering::Relaxed);
            crate::serial_println!("[ZenoOS] x2APIC enabled (MSR-based, no MMIO).");
        } else {
            // xAPIC: needs an on-chip local APIC and an uncached mapping of its register page.
            let (_, _, _, edx) = cpuid(1);
            if edx & (1 << 9) == 0 {
                panic!("this CPU has no local APIC (CPUID.1:EDX[9] is clear)");
            }
            wrmsr(0x1B, apic_base_msr | (1 << 11));
            let phys = apic_base_msr & kcore::paging::ADDR_MASK;
            let virt = match crate::mm::paging::map_mmio(phys, 0x1000) {
                Ok(v) => v,
                Err(e) => panic!("cannot map the xAPIC register page at {:#x}: {:?}", phys, e),
            };
            APIC_PHYS_BASE.store(phys, Ordering::Relaxed);
            APIC_VIRT_BASE.store(virt, Ordering::Relaxed);
            crate::serial_println!(
                "[ZenoOS] xAPIC MMIO @ phys={:#010x}  virt={:#018x} (uncached, kernel-mapped).",
                phys, virt
            );
        }

        // 3. Enable Local APIC via Spurious Interrupt Vector Register
        apic_write(APIC_SPURIOUS, APIC_SPURIOUS_ENABLE | 0xFF);
        crate::serial_println!("[ZenoOS] Local APIC enabled.");

        // With the Local APIC enabled, the 8259's INTR line reaches the CPU only through LINT0
        // in ExtINT mode. Firmware usually leaves it so, but do not rely on that (keyboard IRQ1
        // still goes through the PIC; see debt D-14).
        apic_write(APIC_LINT0, APIC_LVT_EXTINT);
        crate::serial_println!("[ZenoOS] LINT0 set to ExtINT (virtual wire): legacy PIC interrupts stay deliverable.");

        // 4. Calibrate APIC timer (divide-by-16, count down for ~10 ms)
        apic_write(APIC_TIMER_DIVIDE, 0x3);
        apic_write(APIC_TIMER_INIT, 0xFFFF_FFFF);
        pit_delay_10ms();
        let after = apic_read(APIC_TIMER_CURRENT);
        let ticks_10ms = 0xFFFF_FFFFu32.saturating_sub(after);
        crate::serial_println!("[ZenoOS] APIC timer calibrated: {} ticks / 10 ms.", ticks_10ms);

        // 5. Arm periodic timer at ~100 Hz (every 10 ms), vector 0x20
        apic_write(APIC_TIMER_LVT, APIC_TIMER_PERIODIC | 0x20);
        apic_write(APIC_TIMER_DIVIDE, 0x3);
        apic_write(APIC_TIMER_INIT, ticks_10ms.max(1));
        crate::serial_println!("[ZenoOS] APIC timer armed: ~100 Hz, vector 0x20.");
    }
}

// ── APIC timer ISR (called from assembly stub `apic_timer_stub`) ──────────────

#[no_mangle]
pub extern "C" fn apic_timer_handler() {
    let tick = TICK_COUNT.fetch_add(1, Ordering::Relaxed) + 1;
    if tick % 100 == 0 {
        crate::serial_println!("[TICK] {} ms elapsed ({} ticks)", tick * 10, tick);
    }
    unsafe { apic_send_eoi(); }
}

/// Check the xAPIC register-page mapping after `init_apic`: it must resolve to the APIC's
/// physical page and be uncached (PCD+PWT), writable and non-executable.
/// Returns `None` in x2APIC mode (no MMIO is used).
pub fn mmio_selftest() -> Option<bool> {
    use kcore::paging::{NX, PCD, PWT, WRITABLE};
    if X2APIC_MODE.load(Ordering::Relaxed) {
        return None;
    }
    let virt = APIC_VIRT_BASE.load(Ordering::Relaxed);
    let phys = APIC_PHYS_BASE.load(Ordering::Relaxed);
    let t = crate::mm::paging::with_kernel_space(|pt| pt.translate(virt)).flatten();
    Some(match t {
        Some(t) => {
            let want = WRITABLE | NX | PCD | PWT;
            t.phys == phys && t.flags & want == want
        }
        None => false,
    })
}
