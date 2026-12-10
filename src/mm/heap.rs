//! Kernel heap (Phase 3 step 4; ADR-0005 Amendment 1, A1/A3).
//!
//! A 4 MiB region at a dedicated virtual address, backed by individually allocated frames and
//! mapped read-write, non-executable. The allocator itself is the hand-written free-list in
//! `kcore::heap` (no external crate). The pages immediately before and after the region are
//! left unmapped, so an overrun faults instead of corrupting a neighbour.
//!
//! Rules:
//! * Never allocate or free from an interrupt handler (the heap lock disables interrupts while
//!   held, but long critical sections would add interrupt latency).
//! * Lock order (outermost first): heap -> page tables -> frame allocator.
//! * Allocation failure is reported to the caller: `GlobalAlloc` returns null, collections
//!   offer `try_reserve`. An unhandled failure panics ("memory allocation of N bytes failed").

use alloc::alloc::{GlobalAlloc, Layout};
use core::ptr::{self, NonNull};

use crate::mm::{frame, paging};
use crate::sync::Spinlock;
use kcore::addr::PAGE_SIZE;
use kcore::heap::FreeListHeap;
use kcore::paging::{MapError, KERNEL_RW, NX, WRITABLE};

pub const HEAP_START: u64 = 0xffff_c000_0000_0000;
pub const HEAP_SIZE: usize = 4 * 1024 * 1024;

struct KernelHeap {
    inner: Spinlock<FreeListHeap>,
}

#[global_allocator]
static HEAP: KernelHeap = KernelHeap { inner: Spinlock::new(FreeListHeap::empty()) };

unsafe impl GlobalAlloc for KernelHeap {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        match self.inner.lock().alloc(layout.size(), layout.align()) {
            Some(p) => p.as_ptr(),
            None => ptr::null_mut(),
        }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        let Some(p) = NonNull::new(ptr) else { return };
        // SAFETY: `GlobalAlloc` guarantees `ptr` came from `alloc` with this `layout`.
        if let Err(e) = self.inner.lock().dealloc(p, layout.size(), layout.align()) {
            // Heap corruption or a double free: nothing safe can continue.
            panic!("kernel heap: invalid free of {:p} ({} bytes): {:?}", ptr, layout.size(), e);
        }
    }
}

// Fields are read through `Debug` in the boot panic message.
#[allow(dead_code)]
#[derive(Debug)]
pub enum HeapInitError {
    AlreadyInitialised,
    NoAddressSpace,
    OutOfFrames,
    Map(MapError),
}

/// Map the heap region from fresh frames and hand it to the allocator. Needs the kernel page
/// tables (`mm::paging::install`) and the frame allocator.
pub fn init() -> Result<(), HeapInitError> {
    if HEAP.inner.lock().total_bytes() != 0 {
        return Err(HeapInitError::AlreadyInitialised);
    }
    // Page-table lock, then frame lock inside `alloc_frame`: the documented order.
    paging::with_kernel_space(|pt| {
        for i in 0..(HEAP_SIZE as u64 / PAGE_SIZE) {
            let f = frame::alloc_frame().ok_or(HeapInitError::OutOfFrames)?;
            pt.map_4k(HEAP_START + i * PAGE_SIZE, f, KERNEL_RW).map_err(HeapInitError::Map)?;
        }
        Ok(())
    })
    .ok_or(HeapInitError::NoAddressSpace)??;

    // SAFETY: the region was just mapped read-write from frames nothing else owns, and it is
    // handed to the allocator exactly once (checked above).
    unsafe { HEAP.inner.lock().init(HEAP_START as *mut u8, HEAP_SIZE) };
    Ok(())
}

/// `(total_bytes, free_bytes, free_block_count)`.
pub fn stats() -> (usize, usize, usize) {
    let h = HEAP.inner.lock();
    (h.total_bytes(), h.free_bytes(), h.free_block_count())
}

fn check(name: &str, cond: bool, all_ok: &mut bool) {
    crate::serial_println!("[TEST] heap: {} ... {}", name, if cond { "ok" } else { "FAIL" });
    *all_ok &= cond;
}

/// Boot-time self-test. Leaves the heap exactly as it found it (one free block, all bytes free).
pub fn selftest() -> bool {
    use alloc::boxed::Box;
    use alloc::collections::BTreeMap;
    use alloc::string::String;
    use alloc::vec::Vec;

    let mut ok = true;
    let (total, free0, blocks0) = stats();
    check("region is 4 MiB and fully free", total == HEAP_SIZE && free0 == HEAP_SIZE && blocks0 == 1, &mut ok);

    {
        let b = Box::new(0xABCD_EF01_2345_6789u64);
        check("Box<u64>", *b == 0xABCD_EF01_2345_6789, &mut ok);
    }
    {
        let mut v: Vec<u8> = Vec::new();
        for i in 0..10_000u32 {
            v.push((i % 251) as u8);
        }
        check("Vec<u8> grows to 10000 elements", v.len() == 10_000 && v.iter().enumerate().all(|(i, &b)| b == (i % 251) as u8), &mut ok);
    }
    {
        let b: Box<[u64]> = (0..512u64).collect::<Vec<_>>().into_boxed_slice();
        check("Box<[u64]> of 512", b.len() == 512 && b.iter().sum::<u64>() == 511 * 512 / 2, &mut ok);
    }
    {
        let s = alloc::format!("zeno-{}-{:#x}", 42, 255);
        let mut long = String::new();
        for _ in 0..100 {
            long.push_str("ab");
        }
        check("String and format!", s == "zeno-42-0xff" && long.len() == 200, &mut ok);
    }
    {
        let mut m = BTreeMap::new();
        for i in 0..300u64 {
            m.insert((i * 13) % 301, i); // gcd(13, 301) = 1: 300 distinct keys
        }
        check("BTreeMap of 300 entries", m.len() == 300 && m.get(&((5 * 13) % 301)) == Some(&5), &mut ok);
    }
    {
        let layout = Layout::from_size_align(4096, 4096).unwrap();
        // SAFETY: valid non-zero layout; the block is freed with the same layout below.
        let p = unsafe { alloc::alloc::alloc(layout) };
        check("4 KiB-aligned allocation", !p.is_null() && p as usize % 4096 == 0, &mut ok);
        if !p.is_null() {
            unsafe { alloc::alloc::dealloc(p, layout) };
        }
    }
    {
        // Allocate/free churn with pseudo-random sizes; every block keeps its contents.
        let mut slots: [Option<(Vec<u8>, u8)>; 64] = [const { None }; 64];
        let mut rng: u64 = 0x2545_F491_4F6C_DD1D;
        let mut intact = true;
        for _ in 0..3000 {
            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            let slot = (rng % 64) as usize;
            if let Some((v, tag)) = slots[slot].take() {
                intact &= v.iter().all(|&b| b == tag);
            } else {
                let len = 1 + ((rng >> 8) % 4000) as usize;
                let tag = (rng >> 40) as u8 | 1;
                slots[slot] = Some((alloc::vec![tag; len], tag));
            }
        }
        for s in slots.iter_mut() {
            if let Some((v, tag)) = s.take() {
                intact &= v.iter().all(|&b| b == tag);
            }
        }
        check("3000-step alloc/free churn keeps contents intact", intact, &mut ok);
    }
    {
        // Out of memory is reported, not fatal, and the heap recovers once memory is freed.
        let mut huge: Vec<u8> = Vec::new();
        check("try_reserve beyond the heap fails", huge.try_reserve(HEAP_SIZE * 2).is_err(), &mut ok);
        let mut big: Vec<u8> = Vec::new();
        check("3 MiB reservation succeeds", big.try_reserve_exact(3 * 1024 * 1024).is_ok(), &mut ok);
        let mut second: Vec<u8> = Vec::new();
        check("second 3 MiB reservation fails (out of memory)", second.try_reserve_exact(3 * 1024 * 1024).is_err(), &mut ok);
        check("small allocation still works when nearly full", *Box::new(7u32) == 7, &mut ok);
        drop(big);
        check("memory is reusable after the failure", second.try_reserve_exact(3 * 1024 * 1024).is_ok(), &mut ok);
    }
    {
        // Guard pages: the pages just outside the region are unmapped; the region is RW + NX.
        let g = paging::with_kernel_space(|pt| {
            (
                pt.translate(HEAP_START - PAGE_SIZE),
                pt.translate(HEAP_START + HEAP_SIZE as u64),
                pt.translate(HEAP_START),
                pt.translate(HEAP_START + HEAP_SIZE as u64 - 1),
            )
        });
        check(
            "guard pages before and after are unmapped",
            matches!(g, Some((None, None, _, _))),
            &mut ok,
        );
        check(
            "heap pages are read-write and non-executable",
            matches!(g, Some((_, _, Some(a), Some(b))) if a.flags & (WRITABLE | NX) == (WRITABLE | NX) && b.flags & (WRITABLE | NX) == (WRITABLE | NX)),
            &mut ok,
        );
    }
    let (_, free1, blocks1) = stats();
    check("everything freed and coalesced back to one block", free1 == HEAP_SIZE && blocks1 == 1, &mut ok);

    crate::serial_println!("[TEST] heap ... {}", if ok { "PASS" } else { "FAIL" });
    ok
}
