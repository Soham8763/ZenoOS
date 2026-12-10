//! Kernel-owned page tables (Phase 3 step 2; ADR-0005 Amendment 1, A2).
//!
//! Replaces Limine's page tables with tables we build and control:
//! * the HHDM (physical RAM at `hhdm + phys`) for USABLE, bootloader-reclaimable,
//!   framebuffer and ACPI memory, read-write and non-executable, 2 MiB pages where aligned;
//! * the kernel image at its higher-half address, per section: `.text` R+X,
//!   `.rodata` R+NX, `.data`/`.bss` RW+NX (W^X is enforced by `kcore::paging`).
//!
//! The kernel image is deliberately NOT mapped through the HHDM, so there is no
//! writable alias of `.text`. (Phase 6 will map initramfs modules explicitly.)
//! Reserved/MMIO memory is not mapped until a driver asks for it (step 3: APIC page).
//!
//! Switching CR3 with something unmapped would triple-fault silently, so every address
//! the kernel depends on is resolved in the NEW tables by `preflight` first; the switch
//! happens only if all probes pass.
//!
//! Lock order (outermost first): heap -> page tables -> frame allocator. Never from an ISR.

use core::arch::asm;
use core::sync::atomic::{AtomicU64, Ordering};

use crate::arch::x86_64::apic::{rdmsr, wrmsr};
use crate::limine::{
    MemmapEntry, LIMINE_MEMMAP_ACPI_NVS, LIMINE_MEMMAP_ACPI_RECLAIMABLE,
    LIMINE_MEMMAP_BOOTLOADER_RECLAIMABLE, LIMINE_MEMMAP_FRAMEBUFFER, LIMINE_MEMMAP_KERNEL_AND_MODULES,
    LIMINE_MEMMAP_USABLE,
};
use crate::mm::frame::{self, MAX_PHYS_ADDR};
use crate::sync::Spinlock;
use kcore::addr::{align_down, align_up, PAGE_SIZE};
use kcore::paging::{
    MapError, PageSize, PageTables, PhysMem, KERNEL_MMIO, KERNEL_RO, KERNEL_RW, KERNEL_RX,
    NX, PCD, PWT, WRITABLE,
};

const IA32_EFER: u32 = 0xC000_0080;
const EFER_NXE: u64 = 1 << 11;
const CR0_WP: u64 = 1 << 16;

extern "C" {
    static __kernel_start: u8;
    static __text_start: u8;
    static __text_end: u8;
    static __rodata_start: u8;
    static __rodata_end: u8;
    static __data_start: u8;
    static __data_end: u8;
}

// Probes with a known section so tests and preflight can check per-section permissions.
// `RODATA_PROBE` lands in .rodata, `DATA_PROBE` in .data (non-zero init), `BSS_PROBE` in .bss.
pub static RODATA_PROBE: [u8; 8] = *b"ZENO-RO\0";
pub static DATA_PROBE: AtomicU64 = AtomicU64::new(0x5A45_4E4F);
pub static BSS_PROBE: AtomicU64 = AtomicU64::new(0);

// Fields are read through `Debug` in the boot panic message.
#[allow(dead_code)]
#[derive(Debug)]
pub enum BuildError {
    OutOfFrames,
    Map(MapError),
    /// Limine's reported kernel virtual base does not match the linker script.
    KernelBaseMismatch { reported: u64, linked: u64 },
    /// The kernel image is not inside a KERNEL_AND_MODULES memory-map entry.
    KernelNotInMemmap,
    BadHhdmOffset,
}

impl From<MapError> for BuildError {
    fn from(e: MapError) -> Self {
        BuildError::Map(e)
    }
}

/// Page-table memory backed by the frame allocator and accessed through the HHDM.
pub struct KernelMem {
    hhdm: u64,
}

impl PhysMem for KernelMem {
    fn alloc_table(&mut self) -> Option<u64> {
        let phys = frame::alloc_frame()?;
        // SAFETY: `phys` is a frame we exclusively own (just allocated from USABLE memory);
        // the HHDM maps all USABLE RAM (in Limine's tables now, in ours after the switch).
        unsafe { core::ptr::write_bytes((self.hhdm + phys) as *mut u8, 0, PAGE_SIZE as usize) };
        Some(phys)
    }

    unsafe fn table(&self, phys: u64) -> *mut u64 {
        (self.hhdm + phys) as *mut u64
    }

    fn invalidate(&mut self, virt: u64) {
        // SAFETY: `invlpg` only drops a TLB entry; it has no other effect.
        unsafe { asm!("invlpg [{}]", in(reg) virt, options(nostack, preserves_flags)) };
    }
}

/// Lock order: after the heap lock, before the frame-allocator lock (taken inside map calls).
static KERNEL_SPACE: Spinlock<Option<PageTables<KernelMem>>> = Spinlock::new(None);

#[derive(Debug, Clone, Copy, Default)]
pub struct BuildStats {
    pub hhdm_bytes: u64,
    pub text_bytes: u64,
    pub rodata_bytes: u64,
    pub data_bytes: u64,
}

fn sym(s: &u8) -> u64 {
    s as *const u8 as u64
}

/// Memory types mapped through the HHDM.
fn hhdm_mapped(entry_type: u64) -> bool {
    matches!(
        entry_type,
        LIMINE_MEMMAP_USABLE
            | LIMINE_MEMMAP_BOOTLOADER_RECLAIMABLE
            | LIMINE_MEMMAP_FRAMEBUFFER
            | LIMINE_MEMMAP_ACPI_RECLAIMABLE
            | LIMINE_MEMMAP_ACPI_NVS
    )
}

/// Build (but do not activate) the kernel address space.
pub fn build(
    entries: &[&MemmapEntry],
    hhdm: u64,
    kernel_phys: u64,
    kernel_virt: u64,
) -> Result<(PageTables<KernelMem>, BuildStats), BuildError> {
    let mut pt = PageTables::new(KernelMem { hhdm }).ok_or(BuildError::OutOfFrames)?;
    let mut stats = BuildStats::default();

    // 1. HHDM. Entries are sorted and non-overlapping per the Limine spec; outward page
    //    alignment of odd-sized entries can touch a neighbour, so never re-map below `done`.
    let mut done = 0u64;
    for &e in entries {
        if !hhdm_mapped(e.entry_type) {
            continue;
        }
        let Some(end) = e.base.checked_add(e.length) else { continue };
        let start = align_down(e.base, PAGE_SIZE).max(done);
        let Some(end) = align_up(end.min(MAX_PHYS_ADDR), PAGE_SIZE) else { continue };
        if end <= start {
            continue;
        }
        let virt = hhdm.checked_add(start).ok_or(BuildError::BadHhdmOffset)?;
        pt.map_range(virt, start, end - start, KERNEL_RW)?;
        stats.hhdm_bytes += end - start;
        done = end;
        crate::serial_println!("[MAP] hhdm   {:#018x}..{:#018x} -> phys {:#010x} RW+NX (type {})",
            virt, virt + (end - start), start, e.entry_type);
    }

    // 2. Kernel image, per section.
    let linked_base = sym(unsafe { &__kernel_start });
    if kernel_virt != linked_base {
        return Err(BuildError::KernelBaseMismatch { reported: kernel_virt, linked: linked_base });
    }
    let kernel_len = sym(unsafe { &__data_end }) - linked_base;
    let kernel_entry = entries.iter().find(|e| {
        e.entry_type == LIMINE_MEMMAP_KERNEL_AND_MODULES
            && e.base <= kernel_phys
            && e.base.checked_add(e.length).map_or(false, |end| kernel_phys + kernel_len <= end)
    });
    let Some(kernel_entry) = kernel_entry else {
        return Err(BuildError::KernelNotInMemmap);
    };
    // The bootloader loaded the whole ELF image; anything it reserved beyond what the linker
    // symbols cover is either boot modules or a stray section we would leave unmapped (the
    // latter caused a real #PF on an orphan `.got`). Report the difference.
    let extent = kernel_entry.base + kernel_entry.length - kernel_phys;
    if extent != kernel_len {
        crate::serial_println!(
            "[MAP] WARN kernel memmap entry extends {} bytes beyond the mapped image (modules or an unmapped section)",
            extent as i64 - kernel_len as i64
        );
    } else {
        crate::serial_println!("[MAP] kernel image extent matches the bootloader memory-map entry ({} KiB)", kernel_len / 1024);
    }
    let sections: [(&str, u64, u64, u64); 3] = [
        ("text  ", sym(unsafe { &__text_start }), sym(unsafe { &__text_end }), KERNEL_RX),
        ("rodata", sym(unsafe { &__rodata_start }), sym(unsafe { &__rodata_end }), KERNEL_RO),
        ("data  ", sym(unsafe { &__data_start }), sym(unsafe { &__data_end }), KERNEL_RW),
    ];
    for (i, (name, start, end, flags)) in sections.iter().enumerate() {
        let phys = kernel_phys + (start - linked_base);
        pt.map_range(*start, phys, end - start, *flags)?;
        match i {
            0 => stats.text_bytes = end - start,
            1 => stats.rodata_bytes = end - start,
            _ => stats.data_bytes = end - start,
        }
        crate::serial_println!("[MAP] kernel {} {:#018x}..{:#018x} -> phys {:#010x} {}",
            name, start, end, phys,
            match i { 0 => "R+X", 1 => "R+NX", _ => "RW+NX" });
    }
    Ok((pt, stats))
}

struct Probe {
    name: &'static str,
    virt: u64,
    /// Expected physical address of `virt`.
    phys: u64,
    writable: bool,
    executable: bool,
}

/// Resolve every address the kernel depends on in the NEW tables, without switching to them.
/// Returns true only if every probe maps to the expected physical address with the expected
/// permissions. Prints one line per probe.
pub fn preflight(
    pt: &PageTables<KernelMem>,
    hhdm: u64,
    kernel_phys: u64,
    kernel_virt: u64,
    framebuffer: Option<u64>,
    memmap_response: u64,
) -> bool {
    let rsp: u64;
    // SAFETY: reads RSP only.
    unsafe { asm!("mov {}, rsp", out(reg) rsp, options(nomem, nostack, preserves_flags)) };
    let k = |v: u64| kernel_phys + (v - kernel_virt);

    let text_probe = preflight as *const () as u64;
    let ro_probe = core::ptr::addr_of!(RODATA_PROBE) as u64;
    let data_probe = core::ptr::addr_of!(DATA_PROBE) as u64;
    let bss_probe = core::ptr::addr_of!(BSS_PROBE) as u64;

    let mut probes = [
        Probe { name: "code (this function)", virt: text_probe, phys: k(text_probe), writable: false, executable: true },
        Probe { name: ".rodata", virt: ro_probe, phys: k(ro_probe), writable: false, executable: false },
        Probe { name: ".data", virt: data_probe, phys: k(data_probe), writable: true, executable: false },
        Probe { name: ".bss", virt: bss_probe, phys: k(bss_probe), writable: true, executable: false },
        Probe { name: "current stack", virt: rsp, phys: rsp.wrapping_sub(hhdm), writable: true, executable: false },
        Probe { name: "limine memmap response", virt: memmap_response, phys: memmap_response.wrapping_sub(hhdm), writable: true, executable: false },
        Probe { name: "framebuffer", virt: 0, phys: 0, writable: true, executable: false },
    ];
    let probe_count = if let Some(fb) = framebuffer {
        probes[6].virt = fb;
        probes[6].phys = fb.wrapping_sub(hhdm);
        7
    } else {
        6
    };

    let mut ok = true;
    for p in &probes[..probe_count] {
        let good = match pt.translate(p.virt) {
            Some(t) => {
                t.phys == p.phys
                    && (t.flags & WRITABLE != 0) == p.writable
                    && (t.flags & NX == 0) == p.executable
            }
            None => false,
        };
        crate::serial_println!("[PREFLIGHT] {:<24} {:#018x} {}", p.name, p.virt, if good { "ok" } else { "FAIL" });
        ok &= good;
    }
    ok
}

/// Enable NX and write-protect, then load `root_phys` into CR3.
///
/// # Safety
/// `root_phys` must be the root of a table set in which everything the kernel will touch
/// next (code, stack, data, HHDM memory in use) is mapped; call `preflight` first.
/// Must run with interrupts disabled or with handlers/IDT/GDT already covered by the tables.
pub unsafe fn activate(root_phys: u64) {
    // NX bits in our entries are reserved (-> #PF) unless EFER.NXE is set.
    let efer = rdmsr(IA32_EFER);
    if efer & EFER_NXE == 0 {
        wrmsr(IA32_EFER, efer | EFER_NXE);
    }
    // Without CR0.WP the kernel could write to read-only pages.
    let cr0: u64;
    asm!("mov {}, cr0", out(reg) cr0, options(nomem, nostack, preserves_flags));
    asm!("mov cr0, {}", in(reg) cr0 | CR0_WP, options(nomem, nostack, preserves_flags));
    asm!("mov cr3, {}", in(reg) root_phys, options(nostack, preserves_flags));
}

pub fn read_cr3() -> u64 {
    let v: u64;
    // SAFETY: reads CR3 only.
    unsafe { asm!("mov {}, cr3", out(reg) v, options(nomem, nostack, preserves_flags)) };
    v
}

/// Store the active address space so later steps (APIC page, heap) can edit it.
pub fn install(pt: PageTables<KernelMem>) {
    *KERNEL_SPACE.lock() = Some(pt);
}

/// Run `f` with the kernel address space locked (lock order: heap -> page tables -> frames).
pub fn with_kernel_space<R>(f: impl FnOnce(&mut PageTables<KernelMem>) -> R) -> Option<R> {
    let mut guard = KERNEL_SPACE.lock();
    guard.as_mut().map(f)
}

/// Virtual window for device (MMIO) mappings: 1 TiB starting here, handed out by a bump pointer.
/// Mappings are permanent (no unmap/reuse yet); that is enough for the APIC and early drivers.
const MMIO_BASE: u64 = 0xffff_e000_0000_0000;
const MMIO_SIZE: u64 = 1 << 40;
static MMIO_NEXT: AtomicU64 = AtomicU64::new(MMIO_BASE);

#[derive(Debug, PartialEq, Eq)]
pub enum MmioError {
    /// `install` has not run yet (the kernel address space does not exist).
    NoAddressSpace,
    /// The range includes allocatable RAM; an uncached alias of it would be a bug.
    IsRam,
    /// Zero-length, overflowing, or beyond the 52-bit physical address limit.
    BadRange,
    /// The MMIO window is full.
    Exhausted,
    Map(MapError),
}

/// Map `[phys, phys + len)` of device memory uncached (PCD+PWT), read-write, non-executable
/// into the kernel MMIO window. Returns the virtual address corresponding to `phys` (the
/// in-page offset is preserved). Refuses any range that overlaps allocatable RAM.
pub fn map_mmio(phys: u64, len: u64) -> Result<u64, MmioError> {
    if len == 0 {
        return Err(MmioError::BadRange);
    }
    let start = align_down(phys, PAGE_SIZE);
    let end = phys
        .checked_add(len)
        .and_then(|e| align_up(e, PAGE_SIZE))
        .ok_or(MmioError::BadRange)?;
    // Physical addresses are at most 52 bits wide.
    if (end - 1) >> 52 != 0 {
        return Err(MmioError::BadRange);
    }
    let mut p = start;
    while p < end {
        if frame::is_pooled(p) {
            return Err(MmioError::IsRam);
        }
        p += PAGE_SIZE;
    }
    let size = end - start;
    let virt = MMIO_NEXT.fetch_add(size, Ordering::Relaxed);
    if virt.checked_add(size).map_or(true, |e| e > MMIO_BASE + MMIO_SIZE) {
        return Err(MmioError::Exhausted);
    }
    with_kernel_space(|pt| pt.map_range(virt, start, size, KERNEL_MMIO))
        .ok_or(MmioError::NoAddressSpace)?
        .map_err(MmioError::Map)?;
    Ok(virt + (phys - start))
}

fn check(name: &str, cond: bool, all_ok: &mut bool) {
    crate::serial_println!("[TEST] paging: {} ... {}", name, if cond { "ok" } else { "FAIL" });
    *all_ok &= cond;
}

/// Live self-test after the CR3 switch, using a scratch virtual page that nothing else uses.
pub fn selftest(hhdm: u64, root_phys: u64) -> bool {
    use core::sync::atomic::Ordering;
    const SCRATCH: u64 = 0xffff_d000_0000_0000;
    let mut ok = true;

    check("CR3 holds the kernel-owned root", read_cr3() & !0xFFF == root_phys, &mut ok);
    check("EFER.NXE is set", unsafe { rdmsr(IA32_EFER) } & EFER_NXE != 0, &mut ok);
    let cr0: u64;
    // SAFETY: reads CR0 only.
    unsafe { asm!("mov {}, cr0", out(reg) cr0, options(nomem, nostack, preserves_flags)) };
    check("CR0.WP is set", cr0 & CR0_WP != 0, &mut ok);

    // Statics in each section are readable/writable as their permissions say.
    BSS_PROBE.store(0xB55, Ordering::Relaxed);
    DATA_PROBE.store(0xDA7A, Ordering::Relaxed);
    check(
        ".data/.bss writable after switch",
        BSS_PROBE.load(Ordering::Relaxed) == 0xB55 && DATA_PROBE.load(Ordering::Relaxed) == 0xDA7A,
        &mut ok,
    );
    check(".rodata readable after switch", RODATA_PROBE[0] == b'Z', &mut ok);

    let frame = frame::alloc_frame();
    check("scratch frame allocated", frame.is_some(), &mut ok);
    if let Some(f) = frame {
        // Through the HHDM alias.
        // SAFETY: `f` is an exclusively owned USABLE frame; the HHDM maps it RW in our tables.
        let alias = (hhdm + f) as *mut u64;
        unsafe { alias.write_volatile(0xC0FF_EE00_DEAD_BEEF) };
        check("HHDM alias read/write", unsafe { alias.read_volatile() } == 0xC0FF_EE00_DEAD_BEEF, &mut ok);

        let mapped = with_kernel_space(|pt| {
            let r = pt.map_4k(SCRATCH, f, KERNEL_RW);
            let wx = pt.map_4k(SCRATCH + PAGE_SIZE, f, WRITABLE); // executable+writable: must be refused
            let dup = pt.map_4k(SCRATCH, f, KERNEL_RW);
            (r, wx, dup)
        });
        check("map scratch page", matches!(mapped, Some((Ok(()), _, _))), &mut ok);
        check("W^X mapping refused", matches!(mapped, Some((_, Err(MapError::WxViolation), _))), &mut ok);
        check("duplicate mapping refused", matches!(mapped, Some((_, _, Err(MapError::AlreadyMapped)))), &mut ok);

        // SAFETY: SCRATCH was just mapped RW to frame `f`.
        let via_scratch = unsafe { (SCRATCH as *const u64).read_volatile() };
        check("scratch alias sees the same frame", via_scratch == 0xC0FF_EE00_DEAD_BEEF, &mut ok);
        unsafe { (SCRATCH as *mut u64).write_volatile(0x1234_5678) };
        check("write via scratch visible via HHDM", unsafe { alias.read_volatile() } == 0x1234_5678, &mut ok);

        let prot = with_kernel_space(|pt| {
            let p = pt.protect(SCRATCH, KERNEL_RO);
            let t = pt.translate(SCRATCH);
            (p, t)
        });
        check(
            "protect -> read-only",
            matches!(prot, Some((Ok(()), Some(t))) if t.flags & WRITABLE == 0 && t.flags & NX != 0 && t.phys == f),
            &mut ok,
        );
        let un = with_kernel_space(|pt| {
            let u = pt.unmap(SCRATCH);
            (u, pt.translate(SCRATCH))
        });
        check("unmap returns the frame", matches!(un, Some((Ok((p, PageSize::Size4K)), None)) if p == f), &mut ok);
        check("frame freed", frame::free_frame(f).is_ok(), &mut ok);
    }

    // Device mappings: uncached, refuse RAM, reject bad ranges. 0xFEE00000 is the architectural
    // default APIC page: not RAM on any x86_64 machine, so it is a safe non-RAM probe.
    let apic_alias = map_mmio(0xFEE0_0123, 8);
    check("map_mmio keeps the in-page offset", matches!(apic_alias, Ok(v) if v & 0xFFF == 0x123 && v >= MMIO_BASE), &mut ok);
    if let Ok(v) = apic_alias {
        let t = with_kernel_space(|pt| pt.translate(v)).flatten();
        let want = WRITABLE | NX | PCD | PWT;
        check(
            "map_mmio is uncached, writable, non-executable",
            matches!(t, Some(t) if t.phys == 0xFEE0_0123 && t.flags & want == want),
            &mut ok,
        );
    }
    if let Some(f) = frame::alloc_frame() {
        check("map_mmio refuses allocatable RAM", map_mmio(f, 4096) == Err(MmioError::IsRam), &mut ok);
        let _ = frame::free_frame(f);
    }
    check("map_mmio rejects zero length", map_mmio(0xFEE0_0000, 0) == Err(MmioError::BadRange), &mut ok);
    check("map_mmio rejects overflowing range", map_mmio(u64::MAX - 10, 100) == Err(MmioError::BadRange), &mut ok);
    check("map_mmio rejects beyond 52-bit physical", map_mmio(1 << 52, 4096) == Err(MmioError::BadRange), &mut ok);

    crate::serial_println!("[TEST] paging ... {}", if ok { "PASS" } else { "FAIL" });
    ok
}
