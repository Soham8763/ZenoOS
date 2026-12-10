//! Free-list heap allocator core (hardware-free).
//!
//! Manages one contiguous region. Free blocks form an address-ordered singly linked list whose
//! nodes live inside the free blocks themselves, so the allocator needs no memory of its own.
//!
//! * Every block address and size is a multiple of `BLOCK` (16 bytes = the node size), so any
//!   leading or trailing remainder of a split is either empty or large enough to be a node.
//! * Allocation is first-fit with block splitting; honours any power-of-two alignment.
//! * `dealloc` re-inserts in address order and coalesces with both neighbours, and it validates
//!   its arguments: a pointer outside the region, a misaligned pointer, or a block overlapping
//!   memory that is already free (a double free) is rejected without touching the list.
//!
//! The caller supplies locking. `FreeListHeap` is not thread-safe by itself.

use core::ptr::{self, NonNull};

/// Granularity of every block address and size (and the size of a free-list node).
pub const BLOCK: usize = 16;

#[repr(C)]
struct Node {
    size: usize,
    next: *mut Node,
}

const _: () = assert!(core::mem::size_of::<Node>() == BLOCK);

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum HeapError {
    /// Pointer or block lies outside the managed region.
    OutOfRegion,
    /// Pointer is not aligned to `BLOCK` or the alignment is not a power of two.
    BadArgument,
    /// The block overlaps memory that is already free (double free or corruption).
    DoubleFree,
}

pub struct FreeListHeap {
    head: *mut Node,
    start: usize,
    end: usize,
    free: usize,
}

// SAFETY: the raw pointers refer to a region owned exclusively by this heap; moving the heap
// between threads is fine as long as access is serialised, which the kernel does with a lock.
unsafe impl Send for FreeListHeap {}

const fn round_up(n: usize, to: usize) -> Option<usize> {
    match n.checked_add(to - 1) {
        Some(v) => Some(v & !(to - 1)),
        None => None,
    }
}

/// Size actually reserved for a request of `size` bytes (at least one block).
fn block_size(size: usize) -> Option<usize> {
    round_up(size.max(1), BLOCK)
}

impl FreeListHeap {
    pub const fn empty() -> Self {
        Self { head: ptr::null_mut(), start: 0, end: 0, free: 0 }
    }

    /// Give the heap its region.
    ///
    /// # Safety
    /// `[start, start + size)` must be valid, writable memory that nothing else uses for the
    /// lifetime of the heap. `start` is rounded up and the end rounded down to `BLOCK`.
    pub unsafe fn init(&mut self, start: *mut u8, size: usize) {
        let s = round_up(start as usize, BLOCK).unwrap_or(usize::MAX);
        let e = (start as usize).saturating_add(size) & !(BLOCK - 1);
        if s >= e || e - s < BLOCK {
            *self = Self::empty();
            return;
        }
        let node = s as *mut Node;
        node.write(Node { size: e - s, next: ptr::null_mut() });
        self.head = node;
        self.start = s;
        self.end = e;
        self.free = e - s;
    }

    /// Total managed bytes.
    pub fn total_bytes(&self) -> usize {
        self.end - self.start
    }

    /// Bytes currently free (sum of all free blocks).
    pub fn free_bytes(&self) -> usize {
        self.free
    }

    /// Size of the largest single free block (what the biggest possible allocation could use).
    pub fn largest_free_block(&self) -> usize {
        let mut best = 0;
        let mut cur = self.head;
        while !cur.is_null() {
            // SAFETY: list nodes are valid by the heap's invariant.
            let n = unsafe { &*cur };
            best = best.max(n.size);
            cur = n.next;
        }
        best
    }

    /// Number of free blocks (1 when fully coalesced and untouched).
    pub fn free_block_count(&self) -> usize {
        let mut count = 0;
        let mut cur = self.head;
        while !cur.is_null() {
            count += 1;
            // SAFETY: as above.
            cur = unsafe { (*cur).next };
        }
        count
    }

    /// Allocate `size` bytes aligned to `align` (a power of two). `None` if no block fits.
    pub fn alloc(&mut self, size: usize, align: usize) -> Option<NonNull<u8>> {
        if !align.is_power_of_two() {
            return None;
        }
        let size = block_size(size)?;
        let align = align.max(BLOCK);

        let mut prev: *mut Node = ptr::null_mut();
        let mut cur = self.head;
        while !cur.is_null() {
            // SAFETY: `cur` is a live free-list node.
            let (node_size, next) = unsafe { ((*cur).size, (*cur).next) };
            let node_addr = cur as usize;
            if let Some(alloc_start) = round_up(node_addr, align) {
                if let Some(alloc_end) = alloc_start.checked_add(size) {
                    let node_end = node_addr + node_size;
                    if alloc_end <= node_end {
                        let front = alloc_start - node_addr; // 0 or >= BLOCK (both multiples of BLOCK)
                        let back = node_end - alloc_end; // 0 or >= BLOCK
                        // Replace `cur` by up to two remainder nodes, keeping address order.
                        let mut link_after = next;
                        if back > 0 {
                            let b = alloc_end as *mut Node;
                            // SAFETY: the remainder lies inside the block we are splitting.
                            unsafe { b.write(Node { size: back, next }) };
                            link_after = b;
                        }
                        let replacement = if front > 0 {
                            // SAFETY: `cur` stays a node, shrunk to the leading remainder.
                            unsafe {
                                (*cur).size = front;
                                (*cur).next = link_after;
                            }
                            cur
                        } else {
                            link_after
                        };
                        if prev.is_null() {
                            self.head = replacement;
                        } else {
                            // SAFETY: `prev` is a live node.
                            unsafe { (*prev).next = replacement };
                        }
                        self.free -= size;
                        return NonNull::new(alloc_start as *mut u8);
                    }
                }
            }
            prev = cur;
            cur = next;
        }
        None
    }

    /// Return a block obtained from `alloc` with the same `size` (and `align`).
    ///
    /// # Safety
    /// `ptr` must have been returned by `alloc` on this heap with this `size`, and must not be
    /// used afterwards. Violations that can be detected are reported as errors, not UB.
    pub unsafe fn dealloc(&mut self, ptr: NonNull<u8>, size: usize, align: usize) -> Result<(), HeapError> {
        if !align.is_power_of_two() {
            return Err(HeapError::BadArgument);
        }
        let addr = ptr.as_ptr() as usize;
        if addr % BLOCK != 0 {
            return Err(HeapError::BadArgument);
        }
        let size = block_size(size).ok_or(HeapError::BadArgument)?;
        let end = addr.checked_add(size).ok_or(HeapError::OutOfRegion)?;
        if addr < self.start || end > self.end {
            return Err(HeapError::OutOfRegion);
        }

        // Find the insertion point: `prev` is the last node before `addr`.
        let mut prev: *mut Node = ptr::null_mut();
        let mut next = self.head;
        while !next.is_null() && (next as usize) < addr {
            prev = next;
            next = (*next).next;
        }
        // Reject overlap with either neighbour (double free / bad pointer).
        if !prev.is_null() && (prev as usize) + (*prev).size > addr {
            return Err(HeapError::DoubleFree);
        }
        if !next.is_null() && end > next as usize {
            return Err(HeapError::DoubleFree);
        }

        // Build the new node, merging forward then backward.
        let mut node = addr as *mut Node;
        let mut node_size = size;
        let mut node_next = next;
        if !next.is_null() && end == next as usize {
            node_size += (*next).size;
            node_next = (*next).next;
        }
        if !prev.is_null() && (prev as usize) + (*prev).size == addr {
            (*prev).size += node_size;
            (*prev).next = node_next;
        } else {
            node.write(Node { size: node_size, next: node_next });
            if prev.is_null() {
                self.head = node;
            } else {
                (*prev).next = node;
            }
        }
        let _ = &mut node;
        self.free += size;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::boxed::Box;
    use std::vec::Vec;

    const REGION: usize = 64 * 1024;

    #[repr(align(4096))]
    struct Region([u8; REGION]);

    fn heap() -> (Box<Region>, FreeListHeap) {
        let mut r = Box::new(Region([0u8; REGION]));
        let mut h = FreeListHeap::empty();
        unsafe { h.init(r.0.as_mut_ptr(), REGION) };
        (r, h)
    }

    fn alloc(h: &mut FreeListHeap, size: usize, align: usize) -> NonNull<u8> {
        h.alloc(size, align).expect("allocation should succeed")
    }

    fn free(h: &mut FreeListHeap, p: NonNull<u8>, size: usize, align: usize) {
        unsafe { h.dealloc(p, size, align) }.expect("dealloc should succeed")
    }

    #[test]
    fn init_covers_the_whole_region() {
        let (_r, h) = heap();
        assert_eq!(h.total_bytes(), REGION);
        assert_eq!(h.free_bytes(), REGION);
        assert_eq!(h.largest_free_block(), REGION);
        assert_eq!(h.free_block_count(), 1);
    }

    #[test]
    fn unaligned_or_tiny_regions_are_trimmed_or_empty() {
        let mut buf = Box::new(Region([0u8; REGION]));
        let mut h = FreeListHeap::empty();
        unsafe { h.init(buf.0.as_mut_ptr().add(5), 100) };
        assert_eq!(h.total_bytes() % BLOCK, 0);
        assert!(h.total_bytes() <= 100 - 11);
        let mut h2 = FreeListHeap::empty();
        unsafe { h2.init(buf.0.as_mut_ptr(), 8) };
        assert_eq!(h2.total_bytes(), 0);
        assert!(h2.alloc(1, 1).is_none());
    }

    #[test]
    fn allocations_are_aligned_distinct_and_hold_data() {
        let (_r, mut h) = heap();
        let mut blocks = Vec::new();
        for (i, &(size, align)) in [(1, 1), (24, 8), (100, 16), (7, 64), (4096, 4096), (33, 32)].iter().enumerate() {
            let p = alloc(&mut h, size, align);
            assert_eq!(p.as_ptr() as usize % align.max(BLOCK), 0, "alignment {align}");
            unsafe { ptr::write_bytes(p.as_ptr(), 0xA0 + i as u8, size) };
            blocks.push((p, size, 0xA0 + i as u8));
        }
        for &(p, size, tag) in &blocks {
            let bytes = unsafe { core::slice::from_raw_parts(p.as_ptr(), size) };
            assert!(bytes.iter().all(|&b| b == tag), "block contents were overwritten");
        }
        let mut spans: Vec<(usize, usize)> = blocks.iter().map(|&(p, s, _)| (p.as_ptr() as usize, s)).collect();
        spans.sort();
        for w in spans.windows(2) {
            assert!(w[0].0 + w[0].1 <= w[1].0, "blocks overlap");
        }
    }

    #[test]
    fn invalid_alignment_and_zero_size_are_handled() {
        let (_r, mut h) = heap();
        assert!(h.alloc(16, 3).is_none());
        assert!(h.alloc(16, 0).is_none());
        let z = alloc(&mut h, 0, 1); // zero-size still reserves one block
        assert_eq!(h.free_bytes(), REGION - BLOCK);
        free(&mut h, z, 0, 1);
        assert_eq!(h.free_bytes(), REGION);
    }

    #[test]
    fn freeing_everything_coalesces_back_to_one_block() {
        let (_r, mut h) = heap();
        let ps: Vec<_> = (0..50).map(|i| (alloc(&mut h, 32 + i * 8, 8), 32 + i * 8)).collect();
        for &(p, s) in &ps {
            free(&mut h, p, s, 8);
        }
        assert_eq!(h.free_bytes(), REGION);
        assert_eq!(h.free_block_count(), 1, "adjacent free blocks must merge");
        assert_eq!(h.largest_free_block(), REGION);
    }

    #[test]
    fn coalescing_works_in_every_order() {
        for order in [[0, 1, 2], [2, 1, 0], [1, 0, 2], [0, 2, 1], [1, 2, 0], [2, 0, 1]] {
            let (_r, mut h) = heap();
            let a = alloc(&mut h, 256, 16);
            let b = alloc(&mut h, 256, 16);
            let c = alloc(&mut h, 256, 16);
            let ptrs = [a, b, c];
            for &i in &order {
                free(&mut h, ptrs[i], 256, 16);
            }
            assert_eq!(h.free_block_count(), 1, "order {order:?}");
            assert_eq!(h.largest_free_block(), REGION, "order {order:?}");
        }
    }

    #[test]
    fn freed_hole_is_reused_and_leaves_remainder() {
        let (_r, mut h) = heap();
        let _a = alloc(&mut h, 512, 16);
        let b = alloc(&mut h, 512, 16);
        let _c = alloc(&mut h, 512, 16);
        free(&mut h, b, 512, 16);
        let d = alloc(&mut h, 128, 16);
        assert_eq!(d.as_ptr(), b.as_ptr(), "first fit reuses the hole");
        let e = alloc(&mut h, 384, 16);
        assert_eq!(e.as_ptr() as usize, b.as_ptr() as usize + 128, "remainder of the hole is reused");
    }

    #[test]
    fn large_alignment_splits_leading_padding_into_a_free_block() {
        let (_r, mut h) = heap();
        let _pad = alloc(&mut h, 16, 16); // push the next free block off a 4 KiB boundary
        let p = alloc(&mut h, 100, 4096);
        assert_eq!(p.as_ptr() as usize % 4096, 0);
        // The padding before `p` must have stayed allocatable.
        assert!(h.free_block_count() >= 2);
        let small = alloc(&mut h, 64, 16);
        assert!((small.as_ptr() as usize) < p.as_ptr() as usize, "padding was reused");
    }

    #[test]
    fn exhaustion_returns_none_and_state_survives() {
        let (_r, mut h) = heap();
        assert!(h.alloc(REGION + 1, 16).is_none());
        assert!(h.alloc(usize::MAX, 16).is_none());
        assert!(h.alloc(usize::MAX - 8, 16).is_none());
        let big = alloc(&mut h, REGION, 16);
        assert_eq!(h.free_bytes(), 0);
        assert!(h.alloc(1, 1).is_none());
        free(&mut h, big, REGION, 16);
        assert_eq!(h.free_bytes(), REGION);
        assert_eq!(h.free_block_count(), 1);
    }

    #[test]
    fn dealloc_rejects_bad_pointers_without_changing_state() {
        let (r, mut h) = heap();
        let p = alloc(&mut h, 64, 16);
        let before = (h.free_bytes(), h.free_block_count());
        let base = r.0.as_ptr() as usize;
        unsafe {
            // Misaligned.
            let odd = NonNull::new((p.as_ptr() as usize + 1) as *mut u8).unwrap();
            assert_eq!(h.dealloc(odd, 16, 16), Err(HeapError::BadArgument));
            // Outside the region (below, above, overflowing).
            let below = NonNull::new((base - 64) as *mut u8).unwrap();
            assert_eq!(h.dealloc(below, 16, 16), Err(HeapError::OutOfRegion));
            let above = NonNull::new((base + REGION) as *mut u8).unwrap();
            assert_eq!(h.dealloc(above, 16, 16), Err(HeapError::OutOfRegion));
            assert_eq!(h.dealloc(p, usize::MAX, 16), Err(HeapError::BadArgument));
            assert_eq!(h.dealloc(p, REGION + 16, 16), Err(HeapError::OutOfRegion), "block would run past the end");
            assert_eq!(h.dealloc(p, REGION, 16), Err(HeapError::DoubleFree), "block overlaps the free memory after it");
            // Bad alignment argument.
            assert_eq!(h.dealloc(p, 64, 3), Err(HeapError::BadArgument));
        }
        assert_eq!((h.free_bytes(), h.free_block_count()), before);
        free(&mut h, p, 64, 16);
    }

    #[test]
    fn double_free_is_detected() {
        let (_r, mut h) = heap();
        let a = alloc(&mut h, 64, 16);
        let b = alloc(&mut h, 64, 16);
        let _c = alloc(&mut h, 64, 16);
        free(&mut h, a, 64, 16);
        let before = (h.free_bytes(), h.free_block_count());
        assert_eq!(unsafe { h.dealloc(a, 64, 16) }, Err(HeapError::DoubleFree));
        // A block that overlaps a free neighbour from the other side.
        free(&mut h, b, 64, 16);
        assert_eq!(unsafe { h.dealloc(b, 64, 16) }, Err(HeapError::DoubleFree));
        assert_eq!(unsafe { h.dealloc(a, 128, 16) }, Err(HeapError::DoubleFree), "spans two free blocks");
        assert_ne!(before.0, 0);
        assert_eq!(h.free_bytes(), REGION - 64);
    }

    /// Random alloc/free sequences: no overlap, contents preserved, accounting exact, and
    /// everything coalesces back at the end.
    #[test]
    fn random_operations_preserve_all_invariants() {
        let (_r, mut h) = heap();
        let mut live: Vec<(NonNull<u8>, usize, usize, u8)> = Vec::new();
        let mut rng: u64 = 0x2545F4914F6CDD1D;
        let mut next = move || {
            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            rng
        };
        let reserved = |s: usize| (s.max(1) + BLOCK - 1) / BLOCK * BLOCK;
        for step in 0..20_000u32 {
            if live.is_empty() || (next() % 100 < 55 && live.len() < 200) {
                let size = 1 + (next() % 700) as usize;
                let align = [1, 8, 16, 32, 64, 256][(next() % 6) as usize];
                if let Some(p) = h.alloc(size, align) {
                    assert_eq!(p.as_ptr() as usize % align.max(BLOCK), 0);
                    let tag = (step % 251) as u8 + 1;
                    unsafe { ptr::write_bytes(p.as_ptr(), tag, size) };
                    live.push((p, size, align, tag));
                }
            } else {
                let i = (next() as usize) % live.len();
                let (p, size, align, tag) = live.swap_remove(i);
                let bytes = unsafe { core::slice::from_raw_parts(p.as_ptr(), size) };
                assert!(bytes.iter().all(|&b| b == tag), "contents corrupted at step {step}");
                free(&mut h, p, size, align);
            }
            if step % 500 == 0 {
                let mut spans: Vec<(usize, usize)> = live.iter().map(|&(p, s, _, _)| (p.as_ptr() as usize, reserved(s))).collect();
                spans.sort();
                for w in spans.windows(2) {
                    assert!(w[0].0 + w[0].1 <= w[1].0, "live blocks overlap at step {step}");
                }
                let used: usize = live.iter().map(|&(_, s, _, _)| reserved(s)).sum();
                // Alignment padding that was split off stays in the free list, so accounting is exact.
                assert_eq!(h.free_bytes(), REGION - used, "accounting at step {step}");
            }
        }
        for (p, size, align, _) in live {
            free(&mut h, p, size, align);
        }
        assert_eq!(h.free_bytes(), REGION);
        assert_eq!(h.free_block_count(), 1);
        assert_eq!(h.largest_free_block(), REGION);
    }
}
