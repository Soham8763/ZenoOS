//! Kernel boot stack with guard pages (debt D-18).
//!
//! Limine's stack is small, lives in bootloader memory and has no guard: an overflow would
//! silently corrupt whatever lies below it. Once the page tables and frame allocator exist,
//! `run_on_new_stack` maps a stack of fresh frames at a dedicated virtual address and moves
//! onto it. The pages directly below and above the stack stay unmapped, so an overflow takes
//! a page fault. Because the fault handler cannot push its frame on the same bad stack, the
//! CPU escalates to #DF, which runs on the dedicated IST1 stack and reports it.

use core::arch::asm;

use crate::mm::{frame, paging};
use kcore::addr::PAGE_SIZE;
use kcore::paging::{MapError, KERNEL_RW};

pub const STACK_START: u64 = 0xffff_d000_0000_0000;
pub const STACK_SIZE: u64 = 64 * 1024;
pub const STACK_TOP: u64 = STACK_START + STACK_SIZE;

// Fields are read through `Debug` in the boot panic message.
#[allow(dead_code)]
#[derive(Debug)]
pub enum StackInitError {
    NoAddressSpace,
    OutOfFrames,
    Map(MapError),
}

/// Map the stack region. Needs the kernel page tables and the frame allocator.
pub fn init() -> Result<(), StackInitError> {
    paging::with_kernel_space(|pt| {
        for i in 0..(STACK_SIZE / PAGE_SIZE) {
            let f = frame::alloc_frame().ok_or(StackInitError::OutOfFrames)?;
            pt.map_4k(STACK_START + i * PAGE_SIZE, f, KERNEL_RW).map_err(StackInitError::Map)?;
        }
        Ok(())
    })
    .ok_or(StackInitError::NoAddressSpace)?
}

/// Check that the guard pages on both sides really are unmapped and the stack itself is
/// mapped writable and non-executable.
pub fn selftest() -> bool {
    use kcore::paging::{NX, WRITABLE};
    let (below, first, last, above) = paging::with_kernel_space(|pt| {
        (
            pt.translate(STACK_START - PAGE_SIZE),
            pt.translate(STACK_START),
            pt.translate(STACK_TOP - PAGE_SIZE),
            pt.translate(STACK_TOP),
        )
    })
    .unwrap_or((None, None, None, None));
    let mapped_ok = |t: Option<kcore::paging::Translation>| {
        t.map_or(false, |t| t.flags & (WRITABLE | NX) == (WRITABLE | NX))
    };
    let ok = below.is_none() && above.is_none() && mapped_ok(first) && mapped_ok(last);
    crate::serial_println!("[TEST] kernel-stack-guard ... {}", if ok { "PASS" } else { "FAIL" });
    ok
}

/// Switch to the guarded stack and call `entry`, which never returns. The old stack is
/// abandoned: callers must not need anything that lives on it afterwards.
pub fn run_on_new_stack(entry: extern "C" fn() -> !) -> ! {
    // SAFETY: `init` mapped STACK_START..STACK_TOP read-write; STACK_TOP is 16-byte aligned,
    // so after `call` pushes the return address the callee sees the ABI-required alignment.
    // `entry` is `-> !`, so the `ud2` is never reached.
    unsafe {
        asm!(
            "mov rsp, {top}",
            "xor ebp, ebp",
            "call {entry}",
            "ud2",
            top = in(reg) STACK_TOP,
            entry = in(reg) entry,
            options(noreturn),
        );
    }
}

/// Recurse until the guard page is hit (selftest-stack-guard).
#[cfg(feature = "selftest-stack-guard")]
#[inline(never)]
#[allow(unconditional_recursion)]
pub fn overflow(depth: u64) -> u64 {
    let pad = [depth as u8; 512];
    core::hint::black_box(&pad);
    overflow(depth + 1) + pad[0] as u64
}
