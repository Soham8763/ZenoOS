//! Bitmap physical-frame allocator core (hardware-free).
//!
//! Two bits per 4 KiB frame, indexed from physical address 0:
//!
//! * `used`: set = in use or unavailable, clear = free.
//! * `pool`: set = the frame belongs to the allocatable pool (it was added with
//!   `add_free_range`); clear = reserved memory the allocator must never touch.
//!
//! Everything starts used and outside the pool, so anything callers never
//! mention (reserved regions, MMIO, bootloader memory, bits past the end) can
//! never be handed out. `free` only accepts a frame that is in the pool *and*
//! currently allocated, so a buggy caller cannot turn a reserved frame (kernel
//! image, framebuffer, the bitmap itself) into allocatable memory.
//!
//! This type does no I/O and holds no global state. The kernel wrapper in
//! `src/mm/frame.rs` supplies the storage, the lock and the memory map.

/// Reasons a `free` request is rejected. Rejection never changes allocator state.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum FreeError {
    /// Address is not a multiple of the frame size (used by the kernel wrapper).
    Unaligned,
    /// Frame index is beyond the end of the tracked range.
    OutOfRange,
    /// Frame is in the pool but already free.
    DoubleFree,
    /// Frame is reserved memory that was never part of the allocatable pool.
    NotManaged,
}

/// Number of `u64` words in one bitmap (`used` or `pool`) for `total_frames` frames.
pub const fn words_for(total_frames: usize) -> usize {
    (total_frames + 63) / 64
}

/// Number of `u64` words of storage `FrameBitmap::new` needs (both bitmaps).
pub const fn storage_words_for(total_frames: usize) -> usize {
    2 * words_for(total_frames)
}

pub struct FrameBitmap<'a> {
    words: &'a mut [u64], // `used` bits
    pool: &'a mut [u64],  // `pool` bits
    total: usize,
    free: usize,
    /// Word index where the next search starts; always <= the lowest free word.
    hint: usize,
}

impl<'a> FrameBitmap<'a> {
    /// Build an all-used, empty-pool bitmap over `storage`.
    /// Returns `None` if `storage` has fewer than `storage_words_for(total_frames)` words.
    pub fn new(storage: &'a mut [u64], total_frames: usize) -> Option<Self> {
        let need = words_for(total_frames);
        if storage.len() < 2 * need {
            return None;
        }
        let (words, rest) = storage.split_at_mut(need);
        let (pool, _) = rest.split_at_mut(need);
        for w in words.iter_mut() {
            *w = u64::MAX;
        }
        for w in pool.iter_mut() {
            *w = 0;
        }
        Some(Self { words, pool, total: total_frames, free: 0, hint: 0 })
    }

    pub fn total_frames(&self) -> usize {
        self.total
    }

    pub fn free_frames(&self) -> usize {
        self.free
    }

    pub fn is_free(&self, frame: usize) -> bool {
        frame < self.total && self.words[frame / 64] & (1u64 << (frame % 64)) == 0
    }

    /// True if the frame is part of the allocatable pool (free or allocated).
    pub fn is_managed(&self, frame: usize) -> bool {
        frame < self.total && self.pool[frame / 64] & (1u64 << (frame % 64)) != 0
    }

    /// Add `[first, first + count)` to the pool as free memory. Clamped to the tracked range.
    /// Frames already in the pool keep their current state (an allocated frame stays
    /// allocated). Returns how many frames became free, so overlapping or repeated
    /// calls cannot corrupt the free count.
    pub fn add_free_range(&mut self, first: usize, count: usize) -> usize {
        let end = first.saturating_add(count).min(self.total);
        let mut changed = 0;
        let mut f = first;
        while f < end {
            let (w, b) = (f / 64, 1u64 << (f % 64));
            if self.pool[w] & b == 0 {
                self.pool[w] |= b;
                self.words[w] &= !b;
                changed += 1;
                if w < self.hint {
                    self.hint = w;
                }
            }
            f += 1;
        }
        self.free += changed;
        changed
    }

    /// Permanently reserve `[first, first + count)`: remove it from the pool and mark it
    /// used, whether it was free or allocated. Reserved frames can never be allocated or
    /// freed. Returns how many frames changed from free to reserved.
    pub fn reserve_range(&mut self, first: usize, count: usize) -> usize {
        let end = first.saturating_add(count).min(self.total);
        let mut was_free = 0;
        let mut f = first;
        while f < end {
            let (w, b) = (f / 64, 1u64 << (f % 64));
            if self.pool[w] & b != 0 && self.words[w] & b == 0 {
                was_free += 1;
            }
            self.pool[w] &= !b;
            self.words[w] |= b;
            f += 1;
        }
        self.free -= was_free;
        was_free
    }

    /// Allocate the lowest-numbered free frame at or after the search hint.
    /// Returns `None` when no frame is free.
    pub fn alloc(&mut self) -> Option<usize> {
        let n = self.words.len();
        for i in 0..n {
            let w = (self.hint + i) % n;
            let word = self.words[w];
            if word != u64::MAX {
                let bit = word.trailing_ones() as usize;
                // Padding bits past `total` are always 1, so `frame < total` holds.
                let frame = w * 64 + bit;
                self.words[w] |= 1u64 << bit;
                self.free -= 1;
                self.hint = w;
                return Some(frame);
            }
        }
        None
    }

    /// Return an allocated frame to the pool.
    pub fn free(&mut self, frame: usize) -> Result<(), FreeError> {
        if frame >= self.total {
            return Err(FreeError::OutOfRange);
        }
        let (w, b) = (frame / 64, 1u64 << (frame % 64));
        if self.pool[w] & b == 0 {
            return Err(FreeError::NotManaged);
        }
        if self.words[w] & b == 0 {
            return Err(FreeError::DoubleFree);
        }
        self.words[w] &= !b;
        self.free += 1;
        if w < self.hint {
            self.hint = w;
        }
        Ok(())
    }

    /// Recount free frames from the bits (used by tests to cross-check `free_frames`).
    pub fn recount_free(&self) -> usize {
        (0..self.total).filter(|&f| self.is_free(f)).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::vec;
    use std::vec::Vec;

    fn storage(frames: usize) -> Vec<u64> {
        vec![0u64; storage_words_for(frames)]
    }

    #[test]
    fn new_bitmap_is_all_used() {
        let mut s = storage(200);
        let mut bm = FrameBitmap::new(&mut s, 200).unwrap();
        assert_eq!(bm.free_frames(), 0);
        assert_eq!(bm.total_frames(), 200);
        assert_eq!(bm.alloc(), None);
        assert!(!bm.is_free(0));
    }

    #[test]
    fn rejects_undersized_storage() {
        let mut s = vec![0u64; 3];
        assert!(FrameBitmap::new(&mut s, 65).is_none()); // needs 2 * 2 words
        assert!(FrameBitmap::new(&mut s, 64).is_some()); // needs 2 * 1 words
        let mut s = vec![0u64; 4];
        assert!(FrameBitmap::new(&mut s, 65).is_some());
    }

    #[test]
    fn alloc_returns_lowest_free_frames_in_order() {
        let mut s = storage(256);
        let mut bm = FrameBitmap::new(&mut s, 256).unwrap();
        bm.add_free_range(10, 5); // frames 10..15
        assert_eq!(bm.alloc(), Some(10));
        assert_eq!(bm.alloc(), Some(11));
        assert_eq!(bm.alloc(), Some(12));
        assert_eq!(bm.free_frames(), 2);
    }

    #[test]
    fn exhaustion_returns_none_and_state_is_intact() {
        let mut s = storage(128);
        let mut bm = FrameBitmap::new(&mut s, 128).unwrap();
        bm.add_free_range(0, 128);
        let mut got = Vec::new();
        while let Some(f) = bm.alloc() {
            got.push(f);
        }
        assert_eq!(got.len(), 128);
        assert_eq!(bm.free_frames(), 0);
        assert_eq!(bm.alloc(), None);
        assert_eq!(bm.alloc(), None);
        let mut sorted = got.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), 128, "every frame handed out exactly once");
        assert_eq!(bm.recount_free(), 0);
    }

    #[test]
    fn never_allocates_padding_bits_past_total() {
        // 70 frames -> 2 words; bits 70..127 are padding and must stay used.
        let mut s = storage(70);
        let mut bm = FrameBitmap::new(&mut s, 70).unwrap();
        bm.add_free_range(0, 1000); // over-long range is clamped
        assert_eq!(bm.free_frames(), 70);
        let mut n = 0;
        while let Some(f) = bm.alloc() {
            assert!(f < 70);
            n += 1;
        }
        assert_eq!(n, 70);
    }

    #[test]
    fn double_free_and_out_of_range_are_rejected_without_side_effects() {
        let mut s = storage(64);
        let mut bm = FrameBitmap::new(&mut s, 64).unwrap();
        bm.add_free_range(0, 64);
        let f = bm.alloc().unwrap();
        assert_eq!(bm.free(f), Ok(()));
        let before = bm.free_frames();
        assert_eq!(bm.free(f), Err(FreeError::DoubleFree));
        assert_eq!(bm.free(64), Err(FreeError::OutOfRange));
        assert_eq!(bm.free(usize::MAX), Err(FreeError::OutOfRange));
        assert_eq!(bm.free_frames(), before);
        assert_eq!(bm.recount_free(), before);
    }

    #[test]
    fn freeing_a_reserved_frame_is_rejected_and_it_stays_unallocatable() {
        // Frames outside the pool (kernel image, MMIO, the bitmap itself...) must
        // never become allocatable, even if a buggy caller "frees" them.
        let mut s = storage(64);
        let mut bm = FrameBitmap::new(&mut s, 64).unwrap();
        bm.add_free_range(8, 8);
        assert_eq!(bm.free(3), Err(FreeError::NotManaged));
        assert!(!bm.is_free(3));
        assert!(!bm.is_managed(3));
        assert_eq!(bm.free_frames(), 8);
        while bm.alloc().is_some() {}
        assert_eq!(bm.free(20), Err(FreeError::NotManaged));
        assert_eq!(bm.alloc(), None);
    }

    #[test]
    fn reserving_an_allocated_frame_makes_it_unfreeable() {
        let mut s = storage(64);
        let mut bm = FrameBitmap::new(&mut s, 64).unwrap();
        bm.add_free_range(0, 8);
        let f = bm.alloc().unwrap();
        bm.reserve_range(f, 1);
        assert_eq!(bm.free(f), Err(FreeError::NotManaged));
        assert_eq!(bm.free_frames(), 7);
        assert_eq!(bm.recount_free(), 7);
    }

    #[test]
    fn re_adding_a_range_does_not_free_allocated_frames() {
        let mut s = storage(64);
        let mut bm = FrameBitmap::new(&mut s, 64).unwrap();
        bm.add_free_range(0, 8);
        let f = bm.alloc().unwrap();
        assert_eq!(bm.add_free_range(0, 8), 0);
        assert!(!bm.is_free(f), "an allocated frame must stay allocated");
        assert_eq!(bm.free_frames(), 7);
    }

    #[test]
    fn freed_frame_is_reused_first() {
        let mut s = storage(256);
        let mut bm = FrameBitmap::new(&mut s, 256).unwrap();
        bm.add_free_range(0, 256);
        let a = bm.alloc().unwrap();
        let b = bm.alloc().unwrap();
        let c = bm.alloc().unwrap();
        assert_eq!((a, b, c), (0, 1, 2));
        bm.free(b).unwrap();
        assert_eq!(bm.alloc(), Some(1), "lowest free frame is reused");
        bm.free(a).unwrap();
        assert_eq!(bm.alloc(), Some(0));
    }

    #[test]
    fn overlapping_range_marks_do_not_corrupt_the_count() {
        let mut s = storage(128);
        let mut bm = FrameBitmap::new(&mut s, 128).unwrap();
        assert_eq!(bm.add_free_range(10, 20), 20);
        assert_eq!(bm.add_free_range(20, 20), 10); // 20..30 already free
        assert_eq!(bm.free_frames(), 30);
        assert_eq!(bm.reserve_range(15, 30), 25); // 15..45 overlaps free 10..40: 25 were free
        assert_eq!(bm.free_frames(), 5);
        assert_eq!(bm.recount_free(), 5);
        assert_eq!(bm.reserve_range(15, 30), 0);
    }

    #[test]
    fn range_marks_clamp_and_survive_overflowing_arguments() {
        let mut s = storage(64);
        let mut bm = FrameBitmap::new(&mut s, 64).unwrap();
        assert_eq!(bm.add_free_range(60, usize::MAX), 4);
        assert_eq!(bm.add_free_range(usize::MAX, 5), 0);
        assert_eq!(bm.reserve_range(usize::MAX - 1, usize::MAX), 0);
        assert_eq!(bm.free_frames(), 4);
    }

    #[test]
    fn search_hint_wraps_to_find_lower_frames() {
        let mut s = storage(256);
        let mut bm = FrameBitmap::new(&mut s, 256).unwrap();
        bm.add_free_range(200, 10);
        let hi = bm.alloc().unwrap(); // moves hint to word 3
        assert_eq!(hi, 200);
        bm.add_free_range(5, 1); // lower than hint: hint must move down
        assert_eq!(bm.alloc(), Some(5));
    }

    /// Random alloc/free/add/reserve sequences checked against a trivially correct model.
    #[test]
    fn random_operations_match_reference_model() {
        #[derive(Clone, Copy, PartialEq, Debug)]
        enum St {
            Reserved,
            Allocated,
            Free,
        }
        const N: usize = 333;
        let mut s = storage(N);
        let mut bm = FrameBitmap::new(&mut s, N).unwrap();
        let mut model = vec![St::Reserved; N];
        let mut rng: u64 = 0x9E3779B97F4A7C15;
        let mut next = || {
            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            rng
        };
        for _ in 0..20_000 {
            match next() % 5 {
                0 => {
                    let first = (next() % (N as u64 + 10)) as usize;
                    let count = (next() % 40) as usize;
                    bm.add_free_range(first, count);
                    for f in first..(first + count).min(N) {
                        if model[f] == St::Reserved {
                            model[f] = St::Free;
                        }
                    }
                }
                1 => {
                    let first = (next() % (N as u64 + 10)) as usize;
                    let count = (next() % 40) as usize;
                    bm.reserve_range(first, count);
                    for f in first..(first + count).min(N) {
                        model[f] = St::Reserved;
                    }
                }
                2 | 3 => {
                    let expected = model.iter().position(|&x| x == St::Free);
                    let got = bm.alloc();
                    assert_eq!(got, expected, "alloc must return the lowest free frame");
                    if let Some(f) = got {
                        model[f] = St::Allocated;
                    }
                }
                _ => {
                    let f = (next() % (N as u64 + 10)) as usize;
                    let res = bm.free(f);
                    if f >= N {
                        assert_eq!(res, Err(FreeError::OutOfRange));
                    } else {
                        match model[f] {
                            St::Reserved => assert_eq!(res, Err(FreeError::NotManaged)),
                            St::Free => assert_eq!(res, Err(FreeError::DoubleFree)),
                            St::Allocated => {
                                assert_eq!(res, Ok(()));
                                model[f] = St::Free;
                            }
                        }
                    }
                }
            }
            assert_eq!(bm.free_frames(), model.iter().filter(|&&x| x == St::Free).count());
        }
        assert_eq!(bm.recount_free(), bm.free_frames());
        for f in 0..N {
            assert_eq!(bm.is_free(f), model[f] == St::Free);
            assert_eq!(bm.is_managed(f), model[f] != St::Reserved);
        }
    }
}
