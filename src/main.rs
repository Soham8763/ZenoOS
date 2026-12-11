#![no_std]
#![no_main]

extern crate alloc;

mod arch;
mod font;
mod limine;
mod mm;
mod serial;
mod sync;
mod writer;

use core::arch::asm;
use core::fmt::Write;
use core::panic::PanicInfo;
use core::sync::atomic::{AtomicU64, Ordering};
use limine::*;
use serial::SerialPort;
use sync::Spinlock;
use writer::FramebufferConsole;

/// HHDM offset stored early in _start so APIC (and future modules) can read it.
pub static HHDM_OFFSET: AtomicU64 = AtomicU64::new(0);

// Limine protocol markers and requests
#[used]
#[link_section = ".requests_start_marker"]
static START_MARKER: RequestsStartMarker = RequestsStartMarker::new();

#[used]
#[link_section = ".requests"]
static BASE_REVISION: BaseRevision = BaseRevision::new(3);

#[used]
#[link_section = ".requests"]
static FRAMEBUFFER_REQUEST: FramebufferRequest = FramebufferRequest::new();

#[used]
#[link_section = ".requests"]
static HHDM_REQUEST: HhdmRequest = HhdmRequest::new();

#[used]
#[link_section = ".requests"]
static MEMMAP_REQUEST: MemmapRequest = MemmapRequest::new();

#[used]
#[link_section = ".requests"]
static EXECUTABLE_ADDRESS_REQUEST: ExecutableAddressRequest = ExecutableAddressRequest::new();

#[used]
#[link_section = ".requests_end_marker"]
static END_MARKER: RequestsEndMarker = RequestsEndMarker::new();

static CONSOLE: Spinlock<FramebufferConsole> = Spinlock::new(FramebufferConsole::empty());

#[macro_export]
macro_rules! kprint {
    ($($arg:tt)*) => {
        $crate::print_fmt(format_args!($($arg)*))
    };
}

#[macro_export]
macro_rules! kprintln {
    () => ($crate::kprint!("\n"));
    ($($arg:tt)*) => {{
        $crate::print_fmt(format_args!($($arg)*));
        $crate::kprint!("\n");
    }};
}

/// Like `kprintln!`, but for the panic and exception paths: serial always, the screen only if the
/// console lock is free. Those paths can run while the interrupted code holds the console lock,
/// and waiting for it would deadlock the machine instead of reporting the failure.
#[macro_export]
macro_rules! kprintln_nowait {
    ($($arg:tt)*) => {{
        $crate::print_fmt_nowait(format_args!($($arg)*));
        $crate::print_fmt_nowait(format_args!("\n"));
    }};
}

pub fn print_fmt_nowait(args: core::fmt::Arguments) {
    serial::_print(args);
    if let Some(mut console) = CONSOLE.try_lock() {
        let _ = console.write_fmt(args);
    }
}

pub fn print_fmt(args: core::fmt::Arguments) {
    serial::_print(args);
    let mut console = CONSOLE.lock();
    let _ = console.write_fmt(args);
}

#[no_mangle]
pub extern "C" fn _start() -> ! {
    SerialPort::init();
    serial_println!("[ZenoOS] Serial port initialized successfully.");

    // Check Limine base revision handshake
    if !BASE_REVISION.is_supported() {
        serial_println!(
            "[ZenoOS WARN] Base revision handshake returned {}. Proceeding with detected requests...",
            BASE_REVISION.revision
        );
    } else {
        serial_println!("[ZenoOS] Limine protocol handshake confirmed (Base Revision 3).");
    }

    // Initialize Framebuffer Console if available
    let mut fb_width = 0;
    let mut fb_height = 0;
    let mut fb_bpp = 0;

    if let Some(fb_response) = FRAMEBUFFER_REQUEST.response() {
        let fbs = fb_response.framebuffers();
        if let Some(&fb) = fbs.first() {
            {
                let mut console = CONSOLE.lock();
                console.init(fb);
            }
            fb_width = fb.width;
            fb_height = fb.height;
            fb_bpp = fb.bpp;
            serial_println!(
                "[ZenoOS] Framebuffer acquired: {}x{} @ {} bpp",
                fb.width,
                fb.height,
                fb.bpp
            );
        }
    }

    if !SerialPort::is_present() {
        kprintln!("[ZenoOS] No serial port detected: output goes to the screen only.");
    }

    // Print welcome banner
    kprintln!("============================================================");
    kprintln!("                 ZENO-OS :: BARE-METAL KERNEL                ");
    kprintln!("         64-Bit Modular OS Core (Rust no_std / Limine)      ");
    kprintln!("============================================================");
    kprintln!();

    if fb_width > 0 {
        kprintln!("[+] Display:  {}x{} ({} bpp linear framebuffer)", fb_width, fb_height, fb_bpp);
    } else {
        kprintln!("[-] Display:  No linear framebuffer provided (headless mode)");
    }

    // Inspect HHDM (Higher Half Direct Map)
    if let Some(hhdm) = HHDM_REQUEST.response() {
        kprintln!("[+] HHDM:     Direct physical mapping at offset {:#018x}", hhdm.offset);
    } else {
        kprintln!("[-] HHDM:     Not provided by bootloader");
    }

    // Inspect Memory Map
    if let Some(memmap) = MEMMAP_REQUEST.response() {
        let entries = memmap.entries();
        let mut total_usable_bytes: u64 = 0;
        let mut ram_backed_bytes: u64 = 0;

        for &entry in entries {
            // RAM-backed types only. Reserved ranges and device memory (e.g. the PCI hole or a
            // 64-bit MMIO window) are address space, not RAM: counting them reported 12 GB on a
            // 512 MiB VM.
            match entry.entry_type {
                LIMINE_MEMMAP_USABLE => {
                    total_usable_bytes += entry.length;
                    ram_backed_bytes += entry.length;
                }
                LIMINE_MEMMAP_BOOTLOADER_RECLAIMABLE
                | LIMINE_MEMMAP_KERNEL_AND_MODULES
                | LIMINE_MEMMAP_ACPI_RECLAIMABLE
                | LIMINE_MEMMAP_ACPI_NVS => ram_backed_bytes += entry.length,
                _ => {}
            }
        }

        kprintln!(
            "[+] Memory:   {} MiB usable, {} MiB RAM-backed in total ({} map entries)",
            total_usable_bytes / (1024 * 1024),
            ram_backed_bytes / (1024 * 1024),
            entries.len()
        );
    } else {
        kprintln!("[-] Memory:   Memory map not provided by bootloader");
    }

    kprintln!();
    kprintln!("[*] System State: 64-bit Long Mode active. Initialising Phase 2 hardware...");
    kprintln!("============================================================");

    // ── Phase 2: Hardware & Interrupt Subsystem ──────────────────────────────

    // Store HHDM offset globally so the APIC module can access it.
    if let Some(hhdm) = HHDM_REQUEST.response() {
        HHDM_OFFSET.store(hhdm.offset, Ordering::Relaxed);
    }

    // 1. Load the Global Descriptor Table (GDT) + TSS.
    arch::x86_64::gdt::init_gdt();

    // 2. Load the Interrupt Descriptor Table (IDT).
    arch::x86_64::idt::init_idt();

    // 2b. Identify the CPU. Printed so a hardware test log records exactly what booted.
    let cpu = arch::x86_64::cpu::identify();
    serial_println!(
        "[ZenoOS] CPU: {} | {} | apic={} x2apic={} nx={}",
        cpu.vendor(),
        cpu.brand(),
        cpu.features.apic,
        cpu.features.x2apic,
        cpu.features.nx
    );
    kprintln!("[+] CPU:      {} ({})", cpu.brand(), cpu.vendor());

    // 3. Phase 3 step 1: physical frame allocator (bitmap built from the Limine memory map).
    let hhdm_offset = HHDM_OFFSET.load(Ordering::Relaxed);
    if hhdm_offset == 0 {
        panic!("HHDM offset missing: cannot initialise the frame allocator");
    }
    let memmap = MEMMAP_REQUEST.response().expect("memory map missing: cannot initialise the frame allocator");
    let frame_stats = match mm::frame::init(memmap.entries(), hhdm_offset) {
        Ok(s) => s,
        Err(e) => panic!("frame allocator init failed: {:?}", e),
    };
    serial_println!(
        "[ZenoOS] Frame allocator: {} frames tracked ({} MiB), {} free ({} MiB), bitmap {} KiB @ phys {:#x}.",
        frame_stats.total_frames,
        frame_stats.total_frames * 4096 / (1024 * 1024),
        frame_stats.free_frames,
        frame_stats.free_frames * 4096 / (1024 * 1024),
        frame_stats.bitmap_bytes / 1024,
        frame_stats.bitmap_phys
    );
    kprintln!(
        "[+] Frames:   {} MiB free of {} MiB tracked",
        frame_stats.free_frames * 4096 / (1024 * 1024),
        frame_stats.total_frames * 4096 / (1024 * 1024)
    );
    mm::frame::selftest(memmap.entries(), &frame_stats);

    // 4. Phase 3 step 2: replace Limine's page tables with kernel-owned, W^X tables.
    //    The tables use the NX bit, which is reserved-and-faulting without EFER.NXE, and
    //    EFER.NXE cannot be set on a CPU without NX: refuse early with a clear message.
    if !cpu.features.nx {
        panic!("this CPU lacks the NX (no-execute) bit; ZenoOS requires it for W^X page tables");
    }
    let exe = EXECUTABLE_ADDRESS_REQUEST
        .response()
        .expect("executable address missing: cannot build kernel page tables");
    serial_println!(
        "[ZenoOS] Kernel image: phys {:#x}, virt {:#x}.",
        exe.physical_base,
        exe.virtual_base
    );
    let (tables, build_stats) =
        match mm::paging::build(memmap.entries(), hhdm_offset, exe.physical_base, exe.virtual_base) {
            Ok(t) => t,
            Err(e) => panic!("kernel page-table build failed: {:?}", e),
        };
    let fb_addr = FRAMEBUFFER_REQUEST
        .response()
        .and_then(|r| r.framebuffers().first().map(|fb| fb.address as u64));
    let memmap_resp_addr = memmap as *const _ as u64;
    if !mm::paging::preflight(&tables, hhdm_offset, exe.physical_base, exe.virtual_base, fb_addr, memmap_resp_addr) {
        panic!("page-table preflight failed: refusing to switch CR3");
    }
    let root = tables.root();
    serial_println!(
        "[ZenoOS] Page tables built: {} MiB via HHDM, kernel text {} KiB RX / rodata {} KiB R / data {} KiB RW.",
        build_stats.hhdm_bytes / (1024 * 1024),
        build_stats.text_bytes / 1024,
        build_stats.rodata_bytes / 1024,
        build_stats.data_bytes / 1024
    );
    // SAFETY: `preflight` just proved the new tables map this code, the stack, kernel data,
    // the Limine responses and the framebuffer; interrupts are still disabled.
    unsafe { mm::paging::activate(root) };
    mm::paging::install(tables);
    serial_println!("[ZenoOS] CR3 switched to kernel-owned page tables (root {:#x}); NX and WP enforced.", root);
    kprintln!("[+] Paging:   kernel-owned page tables active (W^X)");
    mm::paging::selftest(hhdm_offset, root);

    // 4b. Phase 3 step 4: kernel heap (needs the page tables and frame allocator above).
    if let Err(e) = mm::heap::init() {
        panic!("kernel heap init failed: {:?}", e);
    }
    serial_println!(
        "[ZenoOS] Kernel heap: {} KiB at {:#x} (free-list, coalescing, guard pages).",
        mm::heap::HEAP_SIZE / 1024,
        mm::heap::HEAP_START
    );
    kprintln!("[+] Heap:     {} MiB kernel heap active", mm::heap::HEAP_SIZE / (1024 * 1024));
    mm::heap::selftest();

    // 4c. Debt D-18: leave Limine's unguarded stack for a kernel-owned one with guard pages.
    if let Err(e) = mm::stack::init() {
        panic!("kernel stack init failed: {:?}", e);
    }
    mm::stack::selftest();
    serial_println!(
        "[ZenoOS] Kernel stack: {} KiB at {:#x} (guard pages below and above). Switching.",
        mm::stack::STACK_SIZE / 1024,
        mm::stack::STACK_START
    );
    mm::stack::run_on_new_stack(boot_on_kernel_stack)
}

/// Second half of boot, running on the guarded kernel stack.
extern "C" fn boot_on_kernel_stack() -> ! {
    serial_println!("[ZenoOS] Now running on the guarded kernel stack.");

    // 5. Initialize the Local APIC (masks PIC, enables APIC, programs timer).
    arch::x86_64::apic::init_apic();
    match arch::x86_64::apic::mmio_selftest() {
        Some(true) => serial_println!("[TEST] apic-mmio ... PASS"),
        Some(false) => serial_println!("[TEST] apic-mmio ... FAIL"),
        None => serial_println!("[TEST] apic-mmio ... SKIP (x2APIC mode: no MMIO)"),
    }

    // 6. Enable hardware interrupts.  From this point on the CPU will service
    //    the APIC timer and PS/2 keyboard IRQs.
    unsafe { asm!("sti", options(nomem, nostack)) };
    serial_println!("[ZenoOS] Hardware interrupts ENABLED.  Phase 2 active.");

    // Spinlocks must disable interrupts while held (see src/sync.rs).
    if sync::selftest() {
        serial_println!("[TEST] spinlock-irq ... PASS");
    } else {
        serial_println!("[TEST] spinlock-irq ... FAIL");
    }
    kprintln!("[+] Phase 2: GDT/IDT/APIC active.  Interrupts ENABLED.");

    // ── #BP must preserve every caller-saved register ────────────────────────
    // Recoverable exceptions return with `iretq`, so the stub must save and restore the
    // registers the handler (Rust code) is allowed to clobber. Load distinct values, take a
    // breakpoint, and require every value back.
    {
        let (i0, i1, i2, i3, i4, i5, i6, i7, i8) = (
            0x1111_0000_1111_0001u64, 0x2222_0000_2222_0002u64, 0x3333_0000_3333_0003u64,
            0x4444_0000_4444_0004u64, 0x5555_0000_5555_0005u64, 0x6666_0000_6666_0006u64,
            0x7777_0000_7777_0007u64, 0x8888_0000_8888_0008u64, 0x9999_0000_9999_0009u64,
        );
        let (o0, o1, o2, o3, o4, o5, o6, o7, o8): (u64, u64, u64, u64, u64, u64, u64, u64, u64);
        // SAFETY: `int3` is handled by our non-fatal #BP path and returns to the next instruction.
        unsafe {
            asm!(
                "int3",
                inout("rax") i0 => o0, inout("rcx") i1 => o1, inout("rdx") i2 => o2,
                inout("rsi") i3 => o3, inout("rdi") i4 => o4, inout("r8") i5 => o5,
                inout("r9") i6 => o6, inout("r10") i7 => o7, inout("r11") i8 => o8,
                options(nomem, nostack),
            );
        }
        let preserved = (o0, o1, o2, o3, o4, o5, o6, o7, o8) == (i0, i1, i2, i3, i4, i5, i6, i7, i8);
        serial_println!("[TEST] exception-regs ... {}", if preserved { "PASS" } else { "FAIL" });
    }

    // ── Trigger a software breakpoint to verify IDT ──────────────────────────
    // The #BP handler will print a message and return cleanly.
    unsafe { asm!("int3", options(nomem, nostack)) };
    kprintln!("[+] #BP test passed — IDT is live.");
    serial_println!("[ZenoOS] #BP self-test passed.");

    #[cfg(feature = "selftest-stack-guard")]
    {
        serial_println!("[SELFTEST] overflowing the kernel stack");
        let _ = mm::stack::overflow(0);
    }

    run_exception_selftest();

    serial_println!("[ZenoOS] Boot complete. Entering idle loop.");
    hcf();
}

/// Deliberately triggers one fatal CPU exception when the kernel is built with
/// a `selftest-*` feature. Each fatal exception halts the system, so each test
/// needs its own boot; `scripts/qemu-test.sh` builds and checks one per feature.
/// With no feature enabled this function compiles to nothing.
#[inline(never)]
fn run_exception_selftest() {
    // #DE: divide by zero.
    #[cfg(feature = "selftest-de")]
    unsafe {
        serial_println!("[SELFTEST] triggering #DE");
        // SAFETY: intentionally faults; the #DE handler prints a dump and halts.
        asm!("div {z:e}", z = in(reg) 0u32,
             inout("eax") 1u32 => _, inout("edx") 0u32 => _,
             options(nomem, nostack));
    }

    // #GP: load a segment selector beyond the GDT limit.
    #[cfg(feature = "selftest-gp")]
    unsafe {
        serial_println!("[SELFTEST] triggering #GP");
        // SAFETY: intentionally faults; selector 0x7ff8 is outside the 7-entry GDT.
        asm!("mov ds, {s:x}", s = in(reg) 0x7ff8u16, options(nomem, nostack));
    }

    // #PF: write to an unmapped canonical lower-half address.
    #[cfg(feature = "selftest-pf")]
    unsafe {
        serial_println!("[SELFTEST] triggering #PF");
        // SAFETY: intentionally faults; this address is not mapped by Limine.
        core::ptr::write_volatile(0x0000_1000_0000_0000 as *mut u8, 0);
    }

    // Console scrolling: print far more lines than the screen holds. The harness takes a
    // screendump afterwards and checks the screen is full, anchored at the top and within margins.
    #[cfg(feature = "selftest-console-scroll")]
    {
        for i in 0..120 {
            kprintln!("scroll test line {:03} - the quick brown fox jumps over the lazy dog", i);
        }
        serial_println!("[SELFTEST] console scroll done");
    }

    // Spurious-interrupt vectors must be survivable: raise each one in software.
    #[cfg(feature = "selftest-spurious")]
    unsafe {
        serial_println!("[SELFTEST] raising spurious vectors 0x27, 0x2f and 0xff");
        // SAFETY: each vector has a handler that returns with `iretq`.
        asm!("int 0x27", "int 0x2f", "int 0xff", options(nomem));
        serial_println!("[SELFTEST] spurious vectors survived");
    }

    // W^X: write to kernel code (read-only + CR0.WP) must fault with error code 0x3 (P|W).
    #[cfg(feature = "selftest-wx-text")]
    unsafe {
        serial_println!("[SELFTEST] writing to kernel .text");
        // SAFETY: intentionally faults; .text is mapped R+X.
        core::ptr::write_volatile(run_exception_selftest as usize as *mut u8, 0x90);
    }

    // W^X: write to .rodata must fault with error code 0x3.
    #[cfg(feature = "selftest-wx-rodata")]
    unsafe {
        serial_println!("[SELFTEST] writing to kernel .rodata");
        // SAFETY: intentionally faults; .rodata is mapped read-only.
        core::ptr::write_volatile(core::ptr::addr_of!(mm::paging::RODATA_PROBE) as *mut u8, 0);
    }

    // NX: executing from a data page must fault with error code 0x11 (P|I/D).
    #[cfg(feature = "selftest-nx-exec")]
    unsafe {
        serial_println!("[SELFTEST] executing from a non-executable data page");
        // SAFETY: intentionally faults; .data is mapped RW+NX so the instruction fetch must trap.
        let f: extern "C" fn() = core::mem::transmute(core::ptr::addr_of!(mm::paging::DATA_PROBE));
        f();
    }

    // Heap guard page: writing one byte past the heap must fault (not present, write = 0x2).
    #[cfg(feature = "selftest-heap-guard")]
    unsafe {
        serial_println!("[SELFTEST] writing one byte past the kernel heap");
        // SAFETY: intentionally faults; the page after the heap is deliberately unmapped.
        core::ptr::write_volatile((mm::heap::HEAP_START + mm::heap::HEAP_SIZE as u64) as *mut u8, 0);
    }

    // Out of memory: an allocation the heap cannot satisfy must end in a controlled panic with
    // the allocator's message, not an exception or corruption.
    #[cfg(feature = "selftest-oom")]
    {
        serial_println!("[SELFTEST] requesting more memory than the heap has");
        let v: alloc::vec::Vec<u8> = alloc::vec::Vec::with_capacity(mm::heap::HEAP_SIZE * 2);
        core::hint::black_box(&v);
    }

    // #DF: point RSP at unmapped memory and raise #BP. The CPU cannot push the
    // #BP frame (#PF), cannot push the #PF frame either, and escalates to #DF,
    // which must run on the dedicated IST1 stack to be reported at all.
    #[cfg(feature = "selftest-df")]
    unsafe {
        serial_println!("[SELFTEST] triggering #DF via bad stack");
        // SAFETY: intentionally destroys the stack; the #DF handler uses IST1 and halts.
        asm!("mov rsp, {sp}", "int3", sp = in(reg) 0x0000_1000_0000_0000u64,
             options(noreturn));
    }
}

#[inline(always)]
pub fn hcf() -> ! {
    loop {
        unsafe {
            asm!("hlt", options(nomem, nostack, preserves_flags));
        }
    }
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    // `kprintln_nowait!` prints to serial once and to the screen if the console is free.
    kprintln_nowait!("\n[KERNEL PANIC] {}", info);

    // A panic must never re-run initialisation: print and halt.
    hcf();
}
