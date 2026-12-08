//! Physical frame allocator: kernel wrapper around `kcore::frame::FrameBitmap`.
//!
//! Owns the bitmap storage, the global lock, and the translation from the
//! Limine memory map. The memory map is untrusted input: every entry is
//! validated with checked arithmetic, and only `USABLE` memory is ever pooled.
//! Frames in the low 1 MiB, the kernel image, the framebuffer, ACPI regions and
//! bootloader-reclaimable memory are never handed out (bootloader-reclaimable
//! memory stays reserved until Limine's page tables are no longer in use).

use crate::limine::{MemmapEntry, LIMINE_MEMMAP_KERNEL_AND_MODULES, LIMINE_MEMMAP_USABLE};
use crate::sync::Spinlock;
use kcore::addr::{is_aligned, range_to_whole_pages, PAGE_SIZE};
use kcore::frame::{storage_words_for, FrameBitmap};

pub use kcore::frame::FreeError;

/// Frames below this physical address are never allocated (legacy/BIOS/DMA-sensitive area).
pub const LOW_MEMORY_LIMIT: u64 = 1 << 20;
/// Physical addresses at or above this are ignored (caps bitmap size at 32 MiB worst case).
pub const MAX_PHYS_ADDR: u64 = 1 << 40;

#[derive(Debug)]
pub enum InitError {
    AlreadyInitialised,
    NoUsableMemory,
    NoRegionForBitmap,
    BadHhdmOffset,
}

#[derive(Debug, Clone, Copy)]
pub struct FrameStats {
    pub total_frames: usize,
    pub free_frames: usize,
    pub bitmap_phys: u64,
    pub bitmap_bytes: usize,
}

/// Frame allocator state. Lock order: innermost (after the heap and page-table locks).
static FRAMES: Spinlock<Option<FrameBitmap<'static>>> = Spinlock::new(None);

/// The part of a memory-map entry the allocator may use, as `(first_page_address, page_count)`.
/// `None` for non-usable entries, entries whose arithmetic overflows, or entries with no
/// whole page above `LOW_MEMORY_LIMIT` and below `MAX_PHYS_ADDR`.
fn usable_window(e: &MemmapEntry) -> Option<(u64, u64)> {
    if e.entry_type != LIMINE_MEMMAP_USABLE {
        return None;
    }
    let end = e.base.checked_add(e.length)?.min(MAX_PHYS_ADDR);
    let base = e.base.max(LOW_MEMORY_LIMIT);
    if end <= base {
        return None;
    }
    range_to_whole_pages(base, end - base)
}

/// Build the allocator from the bootloader memory map. Must run once, before any
/// `alloc_frame`, with the Limine HHDM still active (the bitmap is accessed through it).
pub fn init(entries: &[&MemmapEntry], hhdm_offset: u64) -> Result<FrameStats, InitError> {
    let mut guard = FRAMES.lock();
    if guard.is_some() {
        return Err(InitError::AlreadyInitialised);
    }

    // 1. Size the bitmap by the highest usable address (not by total RAM: maps can be sparse).
    let mut highest_end = 0u64;
    for &e in entries {
        if let Some((start, pages)) = usable_window(e) {
            highest_end = highest_end.max(start + pages * PAGE_SIZE); // <= MAX_PHYS_ADDR: no overflow
        }
    }
    let total_frames = (highest_end / PAGE_SIZE) as usize;
    if total_frames == 0 {
        return Err(InitError::NoUsableMemory);
    }
    let words = storage_words_for(total_frames);
    let bitmap_bytes = words * 8;
    let bitmap_pages = ((bitmap_bytes as u64) + PAGE_SIZE - 1) / PAGE_SIZE;

    // 2. Carve the bitmap out of the first usable region large enough to hold it.
    let mut bitmap_phys = None;
    for &e in entries {
        if let Some((start, pages)) = usable_window(e) {
            if pages >= bitmap_pages {
                bitmap_phys = Some(start);
                break;
            }
        }
    }
    let bitmap_phys = bitmap_phys.ok_or(InitError::NoRegionForBitmap)?;
    let bitmap_virt = hhdm_offset.checked_add(bitmap_phys).ok_or(InitError::BadHhdmOffset)?;

    // SAFETY: `bitmap_phys..+bitmap_pages*4096` lies inside a USABLE memory-map entry, so it is
    // RAM nothing else owns. The HHDM maps all RAM, so `bitmap_virt` is a valid, writable,
    // 8-byte-aligned (page-aligned) address for `words` u64s. The region is reserved from the
    // allocator below and this slice is the only access path, kept inside `FRAMES`'s lock.
    let storage: &'static mut [u64] =
        unsafe { core::slice::from_raw_parts_mut(bitmap_virt as *mut u64, words) };
    let mut bm = FrameBitmap::new(storage, total_frames).ok_or(InitError::NoRegionForBitmap)?;

    // 3. Pool all usable memory, then reserve the bitmap's own frames.
    for &e in entries {
        if let Some((start, pages)) = usable_window(e) {
            bm.add_free_range((start / PAGE_SIZE) as usize, pages as usize);
        }
    }
    bm.reserve_range((bitmap_phys / PAGE_SIZE) as usize, bitmap_pages as usize);

    let stats = FrameStats {
        total_frames,
        free_frames: bm.free_frames(),
        bitmap_phys,
        bitmap_bytes,
    };
    *guard = Some(bm);
    Ok(stats)
}

/// Allocate one 4 KiB physical frame. Returns its physical address, or `None` when memory is
/// exhausted or the allocator is not initialised. The frame's contents are NOT zeroed.
pub fn alloc_frame() -> Option<u64> {
    let mut guard = FRAMES.lock();
    guard.as_mut()?.alloc().map(|f| f as u64 * PAGE_SIZE)
}

/// Return a frame obtained from `alloc_frame`. Rejects unaligned, out-of-range, reserved
/// (never-pooled) and already-free frames without changing any state.
pub fn free_frame(phys: u64) -> Result<(), FreeError> {
    if !is_aligned(phys, PAGE_SIZE) {
        return Err(FreeError::Unaligned);
    }
    let frame = usize::try_from(phys / PAGE_SIZE).map_err(|_| FreeError::OutOfRange)?;
    let mut guard = FRAMES.lock();
    match guard.as_mut() {
        Some(bm) => bm.free(frame),
        None => Err(FreeError::OutOfRange),
    }
}

/// True if the frame containing `phys` belongs to the allocatable pool (free or allocated).
/// Used to refuse device mappings that would alias allocatable RAM.
pub fn is_pooled(phys: u64) -> bool {
    let Ok(frame) = usize::try_from(phys / PAGE_SIZE) else { return false };
    let guard = FRAMES.lock();
    guard.as_ref().map_or(false, |bm| bm.is_managed(frame))
}

/// `(total_frames, free_frames)`, or `None` before `init`.
pub fn stats() -> Option<(usize, usize)> {
    let guard = FRAMES.lock();
    guard.as_ref().map(|bm| (bm.total_frames(), bm.free_frames()))
}

fn check(name: &str, cond: bool, all_ok: &mut bool) {
    crate::serial_println!("[TEST] frame-alloc: {} ... {}", name, if cond { "ok" } else { "FAIL" });
    *all_ok &= cond;
}

/// Boot-time self-test against the real memory map. Prints one line per check and a final
/// `[TEST] frame-alloc ... PASS|FAIL` line. Leaves the allocator exactly as it found it.
pub fn selftest(entries: &[&MemmapEntry], init_stats: &FrameStats) -> bool {
    const N: usize = 64;
    let mut ok = true;
    let (total, free_before) = match stats() {
        Some(s) => s,
        None => {
            crate::serial_println!("[TEST] frame-alloc ... FAIL (not initialised)");
            return false;
        }
    };

    let mut frames = [0u64; N];
    let mut got = 0;
    while got < N {
        match alloc_frame() {
            Some(p) => {
                frames[got] = p;
                got += 1;
            }
            None => break,
        }
    }
    check("allocate 64 frames", got == N, &mut ok);
    check("frames are 4 KiB aligned", frames[..got].iter().all(|&p| is_aligned(p, PAGE_SIZE)), &mut ok);
    check("frames are above 1 MiB", frames[..got].iter().all(|&p| p >= LOW_MEMORY_LIMIT), &mut ok);
    check(
        "frames lie inside USABLE memory",
        frames[..got].iter().all(|&p| {
            entries.iter().any(|&e| match usable_window(e) {
                Some((s, n)) => p >= s && p < s + n * PAGE_SIZE,
                None => false,
            })
        }),
        &mut ok,
    );
    let bm_end = init_stats.bitmap_phys + (init_stats.bitmap_bytes as u64 + PAGE_SIZE - 1) / PAGE_SIZE * PAGE_SIZE;
    check(
        "frames never overlap the bitmap",
        frames[..got].iter().all(|&p| p < init_stats.bitmap_phys || p >= bm_end),
        &mut ok,
    );
    let mut unique = true;
    for i in 0..got {
        for j in (i + 1)..got {
            unique &= frames[i] != frames[j];
        }
    }
    check("frames are unique", unique, &mut ok);
    check("free count dropped by 64", stats().map(|s| s.1) == Some(free_before - got), &mut ok);

    let mut all_freed = true;
    for &p in &frames[..got] {
        all_freed &= free_frame(p).is_ok();
    }
    check("free all 64 frames", all_freed, &mut ok);
    check("free count restored", stats().map(|s| s.1) == Some(free_before), &mut ok);

    if got > 0 {
        check("double free rejected", free_frame(frames[0]) == Err(FreeError::DoubleFree), &mut ok);
        check("unaligned free rejected", free_frame(frames[0] + 1) == Err(FreeError::Unaligned), &mut ok);
    }
    check(
        "out-of-range free rejected",
        free_frame(total as u64 * PAGE_SIZE) == Err(FreeError::OutOfRange),
        &mut ok,
    );
    check("freeing the bitmap itself rejected", free_frame(init_stats.bitmap_phys).is_err(), &mut ok);
    check("freeing frame 0 (low memory) rejected", free_frame(0).is_err(), &mut ok);
    let kernel_frame = entries
        .iter()
        .find(|e| e.entry_type == LIMINE_MEMMAP_KERNEL_AND_MODULES)
        .map(|e| (e.base + PAGE_SIZE - 1) & !(PAGE_SIZE - 1));
    if let Some(k) = kernel_frame {
        check("freeing a kernel-image frame rejected", free_frame(k).is_err(), &mut ok);
    }
    check("rejected frees changed nothing", stats().map(|s| s.1) == Some(free_before), &mut ok);

    let a = alloc_frame();
    let reused = match a {
        Some(a) => {
            let _ = free_frame(a);
            alloc_frame() == Some(a)
        }
        None => false,
    };
    check("freed frame is reused", reused, &mut ok);
    if let Some(a) = a {
        let _ = free_frame(a);
    }
    check("allocator state restored", stats().map(|s| s.1) == Some(free_before), &mut ok);

    crate::serial_println!("[TEST] frame-alloc ... {}", if ok { "PASS" } else { "FAIL" });
    ok
}
