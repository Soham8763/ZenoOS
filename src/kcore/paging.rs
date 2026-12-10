//! x86_64 4-level page-table logic (hardware-free).
//!
//! `PageTables` walks and edits tables through the `PhysMem` trait, so the same
//! code runs in the kernel (frames from the frame allocator, accessed through
//! the HHDM) and in host unit tests (a fake physical memory). It never touches
//! CR3 or the TLB itself; `PhysMem::invalidate` is the hook for `invlpg`.
//!
//! Policy enforced here, not left to callers:
//! * **W^X:** a leaf may not be both writable and executable (`NX` clear).
//! * Only 4 KiB and 2 MiB leaves exist (no 1 GiB pages).
//! * Addresses must be canonical and aligned for the page size; physical
//!   addresses must fit the architectural 52-bit limit.
//! * Intermediate tables are created permissive (`PRESENT | WRITABLE`, executable);
//!   the leaf alone decides permissions. Empty intermediate tables are never freed.

use crate::addr::{align_down, is_aligned, PAGE_SIZE};

pub const HUGE_PAGE_SIZE: u64 = 2 * 1024 * 1024;
pub const ENTRIES: usize = 512;

/// Bits 12..=51 of an entry hold the physical address.
pub const ADDR_MASK: u64 = 0x000F_FFFF_FFFF_F000;

pub const PRESENT: u64 = 1 << 0;
pub const WRITABLE: u64 = 1 << 1;
pub const USER: u64 = 1 << 2;
pub const PWT: u64 = 1 << 3; // write-through
pub const PCD: u64 = 1 << 4; // cache disable
pub const ACCESSED: u64 = 1 << 5;
pub const DIRTY: u64 = 1 << 6;
pub const HUGE: u64 = 1 << 7;
pub const GLOBAL: u64 = 1 << 8;
pub const NX: u64 = 1 << 63;

/// Flag bits a caller may request for a leaf. `PRESENT` and `HUGE` are set by the mapper.
const ALLOWED_LEAF_FLAGS: u64 = WRITABLE | USER | PWT | PCD | GLOBAL | NX;

/// Ready-made leaf permission sets (all non-executable unless named `RX`).
pub const KERNEL_RX: u64 = 0; // read + execute
pub const KERNEL_RO: u64 = NX; // read-only data
pub const KERNEL_RW: u64 = WRITABLE | NX; // read-write data
pub const KERNEL_MMIO: u64 = WRITABLE | NX | PCD | PWT; // uncached device memory

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum PageSize {
    Size4K,
    Size2M,
}

impl PageSize {
    pub const fn bytes(self) -> u64 {
        match self {
            PageSize::Size4K => PAGE_SIZE,
            PageSize::Size2M => HUGE_PAGE_SIZE,
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum MapError {
    NotCanonical,
    Unaligned,
    /// Physical address does not fit in 52 bits.
    BadPhysical,
    /// Requested flags include bits the mapper owns or does not support.
    BadFlags,
    /// Leaf would be writable and executable.
    WxViolation,
    AlreadyMapped,
    NotMapped,
    /// A 2 MiB mapping and a 4 KiB mapping would overlap.
    HugeConflict,
    OutOfFrames,
}

/// Result of a successful `translate`.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct Translation {
    /// Physical address corresponding to the queried virtual address (page offset included).
    pub phys: u64,
    /// Leaf entry flag bits (everything except the address), including `NX`.
    pub flags: u64,
    pub size: PageSize,
}

/// Physical memory access used by the page-table walker.
pub trait PhysMem {
    /// Allocate a zero-filled, 4 KiB-aligned frame for use as a page table.
    fn alloc_table(&mut self) -> Option<u64>;
    /// Pointer to the 512 entries of the table stored in frame `phys`.
    ///
    /// # Safety
    /// `phys` must be a table frame previously returned by `alloc_table` (or the root),
    /// and the returned pointer must only be used for reading/writing 512 `u64` entries.
    unsafe fn table(&self, phys: u64) -> *mut u64;
    /// Called after a leaf mapping changed (map/unmap/protect); the kernel executes `invlpg`.
    fn invalidate(&mut self, _virt: u64) {}
}

pub const fn is_canonical(virt: u64) -> bool {
    let top = virt >> 47; // bits 63..47 must all equal bit 47
    top == 0 || top == 0x1_FFFF
}

/// Table indices for `virt`: `[PML4, PDPT, PD, PT]`.
pub const fn indices(virt: u64) -> [usize; 4] {
    [
        ((virt >> 39) & 0x1FF) as usize,
        ((virt >> 30) & 0x1FF) as usize,
        ((virt >> 21) & 0x1FF) as usize,
        ((virt >> 12) & 0x1FF) as usize,
    ]
}

pub struct PageTables<M: PhysMem> {
    mem: M,
    root: u64,
}

impl<M: PhysMem> PageTables<M> {
    /// Create an empty address space (one zeroed PML4). `None` if no frame is available.
    pub fn new(mut mem: M) -> Option<Self> {
        let root = mem.alloc_table()?;
        Some(Self { mem, root })
    }

    /// Physical address of the PML4 (the value to load into CR3).
    pub fn root(&self) -> u64 {
        self.root
    }

    pub fn mem(&self) -> &M {
        &self.mem
    }

    pub fn mem_mut(&mut self) -> &mut M {
        &mut self.mem
    }

    fn entry_ptr(&self, table: u64, idx: usize) -> *mut u64 {
        debug_assert!(idx < ENTRIES);
        // SAFETY: `table` is the root or a frame we linked in; idx < 512 stays inside the table.
        unsafe { self.mem.table(table).add(idx) }
    }

    fn read(&self, table: u64, idx: usize) -> u64 {
        // SAFETY: see `entry_ptr`.
        unsafe { self.entry_ptr(table, idx).read_volatile() }
    }

    fn write(&mut self, table: u64, idx: usize, value: u64) {
        // SAFETY: see `entry_ptr`.
        unsafe { self.entry_ptr(table, idx).write_volatile(value) }
    }

    /// Follow (or create) the next-level table at `table[idx]`.
    fn next_or_create(&mut self, table: u64, idx: usize) -> Result<u64, MapError> {
        let e = self.read(table, idx);
        if e & PRESENT == 0 {
            let t = self.mem.alloc_table().ok_or(MapError::OutOfFrames)?;
            self.write(table, idx, t | PRESENT | WRITABLE);
            Ok(t)
        } else if e & HUGE != 0 {
            Err(MapError::HugeConflict)
        } else {
            Ok(e & ADDR_MASK)
        }
    }

    /// Follow the next-level table without creating it.
    fn next(&self, table: u64, idx: usize) -> Result<Option<u64>, MapError> {
        let e = self.read(table, idx);
        if e & PRESENT == 0 {
            Ok(None)
        } else if e & HUGE != 0 {
            Err(MapError::HugeConflict)
        } else {
            Ok(Some(e & ADDR_MASK))
        }
    }

    fn check_leaf(virt: u64, phys: u64, flags: u64, size: PageSize) -> Result<(), MapError> {
        if !is_canonical(virt) {
            return Err(MapError::NotCanonical);
        }
        let bytes = size.bytes();
        if !is_aligned(virt, bytes) || !is_aligned(phys, bytes) {
            return Err(MapError::Unaligned);
        }
        if phys & !ADDR_MASK != 0 {
            return Err(MapError::BadPhysical);
        }
        Self::check_flags(flags)
    }

    fn check_flags(flags: u64) -> Result<(), MapError> {
        if flags & !ALLOWED_LEAF_FLAGS != 0 {
            return Err(MapError::BadFlags);
        }
        if flags & WRITABLE != 0 && flags & NX == 0 {
            return Err(MapError::WxViolation);
        }
        Ok(())
    }

    /// Map one 4 KiB page.
    pub fn map_4k(&mut self, virt: u64, phys: u64, flags: u64) -> Result<(), MapError> {
        Self::check_leaf(virt, phys, flags, PageSize::Size4K)?;
        let [i4, i3, i2, i1] = indices(virt);
        let pdpt = self.next_or_create(self.root, i4)?;
        let pd = self.next_or_create(pdpt, i3)?;
        let pt = self.next_or_create(pd, i2)?;
        if self.read(pt, i1) & PRESENT != 0 {
            return Err(MapError::AlreadyMapped);
        }
        self.write(pt, i1, phys | flags | PRESENT);
        self.mem.invalidate(virt);
        Ok(())
    }

    /// Map one 2 MiB page. Fails with `HugeConflict` if the region already has a page table.
    pub fn map_2m(&mut self, virt: u64, phys: u64, flags: u64) -> Result<(), MapError> {
        Self::check_leaf(virt, phys, flags, PageSize::Size2M)?;
        let [i4, i3, i2, _] = indices(virt);
        let pdpt = self.next_or_create(self.root, i4)?;
        let pd = self.next_or_create(pdpt, i3)?;
        let e = self.read(pd, i2);
        if e & PRESENT != 0 {
            return Err(if e & HUGE != 0 { MapError::AlreadyMapped } else { MapError::HugeConflict });
        }
        self.write(pd, i2, phys | flags | HUGE | PRESENT);
        self.mem.invalidate(virt);
        Ok(())
    }

    /// Locate the leaf entry for `virt`: `(table, index, size)`.
    /// A 4 KiB address inside a 2 MiB mapping yields the 2 MiB leaf.
    fn find_leaf(&self, virt: u64) -> Result<Option<(u64, usize, PageSize)>, MapError> {
        if !is_canonical(virt) {
            return Err(MapError::NotCanonical);
        }
        let [i4, i3, i2, i1] = indices(virt);
        let Some(pdpt) = self.next(self.root, i4)? else { return Ok(None) };
        let Some(pd) = self.next(pdpt, i3)? else { return Ok(None) };
        let e = self.read(pd, i2);
        if e & PRESENT == 0 {
            return Ok(None);
        }
        if e & HUGE != 0 {
            return Ok(Some((pd, i2, PageSize::Size2M)));
        }
        let pt = e & ADDR_MASK;
        if self.read(pt, i1) & PRESENT == 0 {
            return Ok(None);
        }
        Ok(Some((pt, i1, PageSize::Size4K)))
    }

    /// Leaf for an operation that must name the mapping's exact base address.
    fn find_exact(&self, virt: u64) -> Result<(u64, usize, PageSize), MapError> {
        match self.find_leaf(virt) {
            Err(MapError::HugeConflict) => Err(MapError::NotMapped), // 1 GiB entries are never created
            Err(e) => Err(e),
            Ok(None) => Err(MapError::NotMapped),
            Ok(Some((t, i, size))) => {
                if !is_aligned(virt, size.bytes()) {
                    // Inside a larger mapping but not at its base.
                    return Err(if size == PageSize::Size2M { MapError::HugeConflict } else { MapError::Unaligned });
                }
                Ok((t, i, size))
            }
        }
    }

    /// Remove the mapping whose base address is exactly `virt`. Returns its physical base and size.
    pub fn unmap(&mut self, virt: u64) -> Result<(u64, PageSize), MapError> {
        let (t, i, size) = self.find_exact(virt)?;
        let e = self.read(t, i);
        self.write(t, i, 0);
        self.mem.invalidate(virt);
        Ok((e & ADDR_MASK, size))
    }

    /// Change the permission flags of the mapping whose base address is exactly `virt`.
    pub fn protect(&mut self, virt: u64, flags: u64) -> Result<(), MapError> {
        Self::check_flags(flags)?;
        let (t, i, size) = self.find_exact(virt)?;
        let e = self.read(t, i);
        let keep = (e & ADDR_MASK) | PRESENT | if size == PageSize::Size2M { HUGE } else { 0 };
        self.write(t, i, keep | flags);
        self.mem.invalidate(virt);
        Ok(())
    }

    /// Resolve any canonical virtual address to its physical address and leaf flags.
    pub fn translate(&self, virt: u64) -> Option<Translation> {
        let (t, i, size) = self.find_leaf(virt).ok().flatten()?;
        let e = self.read(t, i);
        let offset = virt & (size.bytes() - 1);
        Some(Translation { phys: (e & ADDR_MASK) + offset, flags: e & !ADDR_MASK & !HUGE_FLAG_FOR_VIEW, size })
    }

    /// Map `[virt, virt+len)` to `[phys, phys+len)` using 2 MiB pages wherever both
    /// addresses are 2 MiB-aligned and at least 2 MiB remain, 4 KiB pages otherwise.
    /// `virt`, `phys` and `len` must be 4 KiB-aligned. On error, pages mapped so far stay mapped.
    pub fn map_range(&mut self, virt: u64, phys: u64, len: u64, flags: u64) -> Result<(), MapError> {
        if !is_aligned(virt, PAGE_SIZE) || !is_aligned(phys, PAGE_SIZE) || !is_aligned(len, PAGE_SIZE) {
            return Err(MapError::Unaligned);
        }
        virt.checked_add(len).ok_or(MapError::NotCanonical)?;
        phys.checked_add(len).ok_or(MapError::BadPhysical)?;
        let mut off = 0u64;
        while off < len {
            let (v, p) = (virt + off, phys + off);
            if len - off >= HUGE_PAGE_SIZE && is_aligned(v, HUGE_PAGE_SIZE) && is_aligned(p, HUGE_PAGE_SIZE) {
                self.map_2m(v, p, flags)?;
                off += HUGE_PAGE_SIZE;
            } else {
                self.map_4k(v, p, flags)?;
                off += PAGE_SIZE;
            }
        }
        Ok(())
    }
}

/// `HUGE` is a structural bit, not a permission; hide it from `Translation::flags`.
const HUGE_FLAG_FOR_VIEW: u64 = HUGE;

/// Convenience used by tests and the kernel: first 2 MiB boundary at or below `addr`.
pub const fn huge_base(addr: u64) -> u64 {
    align_down(addr, HUGE_PAGE_SIZE)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::boxed::Box;
    use std::collections::{HashMap, HashSet};
    use std::vec::Vec;

    /// Fake physical memory: table frames live in leaked boxes; "physical address" = index * 4096.
    struct FakeMem {
        frames: Vec<*mut [u64; ENTRIES]>,
        limit: usize,
        invalidated: Vec<u64>,
    }

    impl FakeMem {
        fn new(limit: usize) -> Self {
            Self { frames: Vec::new(), limit, invalidated: Vec::new() }
        }
    }

    impl PhysMem for FakeMem {
        fn alloc_table(&mut self) -> Option<u64> {
            if self.frames.len() >= self.limit {
                return None;
            }
            self.frames.push(Box::into_raw(Box::new([0u64; ENTRIES])));
            Some(self.frames.len() as u64 * 4096)
        }
        unsafe fn table(&self, phys: u64) -> *mut u64 {
            self.frames[(phys / 4096) as usize - 1] as *mut u64
        }
        fn invalidate(&mut self, virt: u64) {
            self.invalidated.push(virt);
        }
    }

    impl Drop for FakeMem {
        fn drop(&mut self) {
            for &f in &self.frames {
                // SAFETY: each pointer came from Box::into_raw above and is freed exactly once.
                unsafe { drop(Box::from_raw(f)) };
            }
        }
    }

    fn pt() -> PageTables<FakeMem> {
        PageTables::new(FakeMem::new(10_000)).unwrap()
    }

    const KBASE: u64 = 0xffff_ffff_8000_0000;

    #[test]
    fn canonical_addresses() {
        assert!(is_canonical(0));
        assert!(is_canonical(0x0000_7fff_ffff_ffff));
        assert!(!is_canonical(0x0000_8000_0000_0000));
        assert!(!is_canonical(0xffff_7fff_ffff_ffff));
        assert!(is_canonical(0xffff_8000_0000_0000));
        assert!(is_canonical(u64::MAX));
    }

    #[test]
    fn index_extraction() {
        assert_eq!(indices(0), [0, 0, 0, 0]);
        assert_eq!(indices(KBASE), [511, 510, 0, 0]);
        assert_eq!(indices(0xffff_8000_0000_0000), [256, 0, 0, 0]);
        assert_eq!(indices((1 << 39) | (2 << 30) | (3 << 21) | (4 << 12)), [1, 2, 3, 4]);
    }

    #[test]
    fn map_and_translate_4k_with_offset() {
        let mut p = pt();
        p.map_4k(KBASE, 0x20_0000, KERNEL_RX).unwrap();
        let t = p.translate(KBASE + 0x123).unwrap();
        assert_eq!(t.phys, 0x20_0123);
        assert_eq!(t.size, PageSize::Size4K);
        assert_eq!(t.flags & NX, 0);
        assert_eq!(t.flags & WRITABLE, 0);
        assert_eq!(p.translate(KBASE + 0x1000), None);
        assert_eq!(p.translate(0x1000), None);
    }

    #[test]
    fn map_and_translate_2m() {
        let mut p = pt();
        p.map_2m(0xffff_8000_0000_0000, 0x4000_0000, KERNEL_RW).unwrap();
        let t = p.translate(0xffff_8000_0000_0000 + 0x1f_ffff).unwrap();
        assert_eq!(t.phys, 0x4000_0000 + 0x1f_ffff);
        assert_eq!(t.size, PageSize::Size2M);
        assert_ne!(t.flags & WRITABLE, 0);
        assert_ne!(t.flags & NX, 0);
        assert_eq!(t.flags & HUGE, 0, "HUGE is structural and hidden from flags");
    }

    #[test]
    fn wx_is_rejected_everywhere() {
        let mut p = pt();
        assert_eq!(p.map_4k(KBASE, 0x1000, WRITABLE), Err(MapError::WxViolation));
        assert_eq!(p.map_2m(0x20_0000, 0x20_0000, WRITABLE), Err(MapError::WxViolation));
        p.map_4k(KBASE, 0x1000, KERNEL_RX).unwrap();
        assert_eq!(p.protect(KBASE, WRITABLE), Err(MapError::WxViolation));
        assert_eq!(p.protect(KBASE, KERNEL_RW), Ok(()), "RX -> RW+NX is allowed");
        assert_eq!(p.translate(KBASE).unwrap().flags & NX, NX);
        assert_eq!(p.map_range(0x10_0000, 0x10_0000, 0x3000, WRITABLE), Err(MapError::WxViolation));
    }

    #[test]
    fn invalid_arguments_are_rejected_without_side_effects() {
        let mut p = pt();
        let frames_before = p.mem().frames.len();
        assert_eq!(p.map_4k(0x0000_8000_0000_0000, 0x1000, KERNEL_RO), Err(MapError::NotCanonical));
        assert_eq!(p.map_4k(0x1001, 0x1000, KERNEL_RO), Err(MapError::Unaligned));
        assert_eq!(p.map_4k(0x1000, 0x1001, KERNEL_RO), Err(MapError::Unaligned));
        assert_eq!(p.map_2m(0x1000, 0x20_0000, KERNEL_RO), Err(MapError::Unaligned));
        assert_eq!(p.map_2m(0x20_0000, 0x1000, KERNEL_RO), Err(MapError::Unaligned));
        assert_eq!(p.map_4k(0x1000, 1 << 52, KERNEL_RO), Err(MapError::BadPhysical));
        assert_eq!(p.map_4k(0x1000, 0x1000, PRESENT | NX), Err(MapError::BadFlags));
        assert_eq!(p.map_4k(0x1000, 0x1000, HUGE | NX), Err(MapError::BadFlags));
        assert_eq!(p.map_4k(0x1000, 0x1000, NX | (1 << 20)), Err(MapError::BadFlags));
        assert_eq!(p.mem().frames.len(), frames_before, "validation happens before any allocation");
        assert_eq!(p.translate(0x1000), None);
    }

    #[test]
    fn double_map_and_overlap_conflicts() {
        let mut p = pt();
        p.map_4k(0x20_0000, 0x1000, KERNEL_RO).unwrap();
        assert_eq!(p.map_4k(0x20_0000, 0x2000, KERNEL_RO), Err(MapError::AlreadyMapped));
        assert_eq!(p.translate(0x20_0000).unwrap().phys, 0x1000, "original mapping untouched");
        // A 2 MiB mapping over a region that already has a page table is refused.
        assert_eq!(p.map_2m(0x20_0000, 0x40_0000, KERNEL_RO), Err(MapError::HugeConflict));
        // And a 4 KiB page inside an existing 2 MiB mapping is refused.
        p.map_2m(0x40_0000, 0x80_0000, KERNEL_RO).unwrap();
        assert_eq!(p.map_4k(0x40_1000, 0x1000, KERNEL_RO), Err(MapError::HugeConflict));
        assert_eq!(p.map_2m(0x40_0000, 0x80_0000, KERNEL_RO), Err(MapError::AlreadyMapped));
    }

    #[test]
    fn unmap_returns_the_frame_and_clears_the_mapping() {
        let mut p = pt();
        p.map_4k(0x1000, 0x7000, KERNEL_RW).unwrap();
        p.map_2m(0x40_0000, 0x80_0000, KERNEL_RW).unwrap();
        assert_eq!(p.unmap(0x1000), Ok((0x7000, PageSize::Size4K)));
        assert_eq!(p.translate(0x1000), None);
        assert_eq!(p.unmap(0x1000), Err(MapError::NotMapped));
        assert_eq!(p.unmap(0x40_1000), Err(MapError::HugeConflict), "not the base of the 2 MiB page");
        assert_eq!(p.unmap(0x40_0000), Ok((0x80_0000, PageSize::Size2M)));
        assert_eq!(p.translate(0x40_0000), None);
        assert_eq!(p.unmap(0x7fff_0000_0000), Err(MapError::NotMapped));
        assert_eq!(p.unmap(0x0000_8000_0000_0000), Err(MapError::NotCanonical));
    }

    #[test]
    fn protect_changes_only_permissions() {
        let mut p = pt();
        p.map_4k(0x1000, 0x7000, KERNEL_RW).unwrap();
        p.protect(0x1000, KERNEL_RO).unwrap();
        let t = p.translate(0x1000).unwrap();
        assert_eq!(t.phys, 0x7000);
        assert_eq!(t.flags & WRITABLE, 0);
        p.map_2m(0x40_0000, 0x80_0000, KERNEL_RW).unwrap();
        p.protect(0x40_0000, KERNEL_RO).unwrap();
        let t = p.translate(0x40_0000).unwrap();
        assert_eq!((t.phys, t.size), (0x80_0000, PageSize::Size2M));
        assert_eq!(t.flags & WRITABLE, 0);
        assert_eq!(p.protect(0x2000, KERNEL_RO), Err(MapError::NotMapped));
        assert_eq!(p.protect(0x40_1000, KERNEL_RO), Err(MapError::HugeConflict));
    }

    #[test]
    fn mmio_flags_are_preserved() {
        let mut p = pt();
        p.map_4k(0xffff_ffff_fee0_0000, 0xfee0_0000, KERNEL_MMIO).unwrap();
        let f = p.translate(0xffff_ffff_fee0_0000).unwrap().flags;
        assert_ne!(f & PCD, 0);
        assert_ne!(f & PWT, 0);
        assert_ne!(f & NX, 0);
    }

    #[test]
    fn invalidate_is_called_for_every_change() {
        let mut p = pt();
        p.map_4k(0x1000, 0x7000, KERNEL_RW).unwrap();
        p.protect(0x1000, KERNEL_RO).unwrap();
        p.unmap(0x1000).unwrap();
        assert_eq!(p.mem().invalidated, [0x1000, 0x1000, 0x1000]);
        let _ = p.map_4k(0x1000, 0x7000, WRITABLE); // rejected: must not invalidate
        assert_eq!(p.mem().invalidated.len(), 3);
    }

    #[test]
    fn out_of_frames_leaves_no_partial_mapping() {
        // root + pdpt + pd = 3 frames; the page table needs a 4th.
        let mut p = PageTables::new(FakeMem::new(3)).unwrap();
        assert_eq!(p.map_4k(0x1000, 0x7000, KERNEL_RW), Err(MapError::OutOfFrames));
        assert_eq!(p.translate(0x1000), None);
        // The allocator recovering lets the same call succeed afterwards.
        p.mem_mut().limit = 100;
        assert_eq!(p.map_4k(0x1000, 0x7000, KERNEL_RW), Ok(()));
        assert_eq!(p.translate(0x1000).unwrap().phys, 0x7000);
        assert!(PageTables::new(FakeMem::new(0)).is_none());
    }

    #[test]
    fn map_range_chooses_page_sizes() {
        let mut p = pt();
        // 4 MiB + 8 KiB starting 8 KiB below a 2 MiB boundary, identity-style offset.
        let virt = 0xffff_8000_0000_0000 + 0x20_0000 - 0x2000;
        let phys = 0x40_0000 - 0x2000;
        let len = 0x2000 + 0x40_0000 + 0x2000;
        p.map_range(virt, phys, len, KERNEL_RW).unwrap();
        for off in (0..len).step_by(0x1000) {
            let t = p.translate(virt + off).unwrap();
            assert_eq!(t.phys, phys + off);
        }
        assert_eq!(p.translate(virt - 0x1000), None);
        assert_eq!(p.translate(virt + len), None);
        assert_eq!(p.translate(virt).unwrap().size, PageSize::Size4K);
        assert_eq!(p.translate(virt + 0x2000).unwrap().size, PageSize::Size2M);
        assert_eq!(p.translate(virt + 0x2000 + 0x20_0000).unwrap().size, PageSize::Size2M);
        assert_eq!(p.translate(virt + len - 0x1000).unwrap().size, PageSize::Size4K);
        assert_eq!(p.map_range(1, 0, 0x1000, KERNEL_RW), Err(MapError::Unaligned));
        assert_eq!(p.map_range(0x1000, 0x1000, 0x1001, KERNEL_RW), Err(MapError::Unaligned));
        assert_eq!(p.map_range(u64::MAX - 0xfff, 0, 0x2000, KERNEL_RW), Err(MapError::NotCanonical));
    }

    #[test]
    fn map_range_misaligned_physical_never_uses_huge_pages() {
        let mut p = pt();
        // virt is 2 MiB-aligned but phys is not -> must fall back to 4 KiB pages.
        p.map_range(0x40_0000, 0x10_1000, 0x20_0000, KERNEL_RO).unwrap();
        assert_eq!(p.translate(0x40_0000).unwrap().size, PageSize::Size4K);
        assert_eq!(p.translate(0x40_0000 + 0x1f_f000).unwrap().phys, 0x10_1000 + 0x1f_f000);
    }

    /// Random operations checked against a simple model of "which mappings exist".
    #[test]
    fn random_operations_match_reference_model() {
        #[derive(Clone, Copy, PartialEq, Debug)]
        struct M {
            phys: u64,
            flags: u64,
            size: PageSize,
        }
        let mut p = pt();
        let mut model: HashMap<u64, M> = HashMap::new();
        let mut has_pt: HashSet<u64> = HashSet::new(); // 2 MiB regions that own a page table
        let base = 0xffff_8000_0000_0000u64;
        let mut rng: u64 = 0xD1B54A32D192ED03;
        let mut next = move || {
            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            rng
        };
        let perms = [KERNEL_RX, KERNEL_RO, KERNEL_RW];
        // Model helpers.
        let huge_at = |model: &HashMap<u64, M>, v: u64| model.get(&huge_base(v)).filter(|m| m.size == PageSize::Size2M).copied();

        for _ in 0..30_000 {
            // Small virtual window (8 MiB) so 2 MiB and 4 KiB mappings collide often.
            let page = next() % 2048;
            let v4 = base + page * 4096;
            let v2 = huge_base(v4);
            let phys = (next() % 1000) * 0x20_0000;
            let flags = perms[(next() % 3) as usize];
            match next() % 5 {
                0 => {
                    let got = p.map_4k(v4, phys, flags);
                    let exp = if huge_at(&model, v4).is_some() {
                        Err(MapError::HugeConflict)
                    } else if model.contains_key(&v4) {
                        Err(MapError::AlreadyMapped)
                    } else {
                        Ok(())
                    };
                    assert_eq!(got, exp, "map_4k {v4:#x}");
                    if got.is_ok() {
                        model.insert(v4, M { phys, flags, size: PageSize::Size4K });
                        has_pt.insert(v2);
                    }
                }
                1 => {
                    let got = p.map_2m(v2, phys, flags);
                    let exp = if has_pt.contains(&v2) {
                        Err(MapError::HugeConflict)
                    } else if model.contains_key(&v2) {
                        Err(MapError::AlreadyMapped)
                    } else {
                        Ok(())
                    };
                    assert_eq!(got, exp, "map_2m {v2:#x}");
                    if got.is_ok() {
                        model.insert(v2, M { phys, flags, size: PageSize::Size2M });
                    }
                }
                2 => {
                    let got = p.unmap(v4);
                    let exp = if let Some(h) = huge_at(&model, v4) {
                        if v4 == v2 { Ok((h.phys, PageSize::Size2M)) } else { Err(MapError::HugeConflict) }
                    } else if let Some(m) = model.get(&v4) {
                        Ok((m.phys, PageSize::Size4K))
                    } else {
                        Err(MapError::NotMapped)
                    };
                    assert_eq!(got, exp, "unmap {v4:#x}");
                    if got.is_ok() {
                        model.remove(&v4);
                    }
                }
                3 => {
                    let got = p.protect(v4, flags);
                    let exp = if huge_at(&model, v4).is_some() {
                        if v4 == v2 { Ok(()) } else { Err(MapError::HugeConflict) }
                    } else if model.contains_key(&v4) {
                        Ok(())
                    } else {
                        Err(MapError::NotMapped)
                    };
                    assert_eq!(got, exp, "protect {v4:#x}");
                    if got.is_ok() {
                        model.get_mut(&v4).unwrap().flags = flags;
                    }
                }
                _ => {
                    let off = next() % 4096;
                    let got = p.translate(v4 + off);
                    let exp = if let Some(h) = huge_at(&model, v4) {
                        Some((h.phys + (v4 - v2) + off, h.flags, PageSize::Size2M))
                    } else {
                        model.get(&v4).map(|m| (m.phys + off, m.flags, PageSize::Size4K))
                    };
                    assert_eq!(got.map(|t| (t.phys, t.flags & (WRITABLE | NX), t.size)),
                               exp.map(|(ph, fl, sz)| (ph, fl & (WRITABLE | NX), sz)), "translate {v4:#x}");
                }
            }
        }
    }
}
