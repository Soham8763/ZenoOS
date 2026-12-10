//! Page-granular address arithmetic with explicit overflow handling.
//!
//! Memory-map entries come from the bootloader and must be treated as
//! untrusted: every operation that can overflow returns `Option`.

/// Size of a 4 KiB page / physical frame.
pub const PAGE_SIZE: u64 = 4096;

/// Round `addr` down to the previous multiple of `align` (`align` must be a power of two).
#[inline]
pub const fn align_down(addr: u64, align: u64) -> u64 {
    debug_assert!(align.is_power_of_two());
    addr & !(align - 1)
}

/// Round `addr` up to the next multiple of `align` (`align` must be a power of two).
/// Returns `None` if the result would overflow `u64`.
#[inline]
pub const fn align_up(addr: u64, align: u64) -> Option<u64> {
    debug_assert!(align.is_power_of_two());
    match addr.checked_add(align - 1) {
        Some(v) => Some(v & !(align - 1)),
        None => None,
    }
}

/// True if `addr` is a multiple of `align` (a power of two).
#[inline]
pub const fn is_aligned(addr: u64, align: u64) -> bool {
    debug_assert!(align.is_power_of_two());
    addr & (align - 1) == 0
}

/// Shrink the byte range `[base, base + len)` inward to whole pages.
/// Returns `(first_page_addr, page_count)`, or `None` if the range is empty,
/// overflows, or contains no whole page.
pub fn range_to_whole_pages(base: u64, len: u64) -> Option<(u64, u64)> {
    let end = base.checked_add(len)?;
    let start = align_up(base, PAGE_SIZE)?;
    let end = align_down(end, PAGE_SIZE);
    if end <= start {
        return None;
    }
    Some((start, (end - start) / PAGE_SIZE))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn align_down_rounds_to_previous_multiple() {
        assert_eq!(align_down(0, 4096), 0);
        assert_eq!(align_down(4095, 4096), 0);
        assert_eq!(align_down(4096, 4096), 4096);
        assert_eq!(align_down(8191, 4096), 4096);
    }

    #[test]
    fn align_up_rounds_to_next_multiple() {
        assert_eq!(align_up(0, 4096), Some(0));
        assert_eq!(align_up(1, 4096), Some(4096));
        assert_eq!(align_up(4096, 4096), Some(4096));
        assert_eq!(align_up(4097, 4096), Some(8192));
    }

    #[test]
    fn align_up_detects_overflow() {
        assert_eq!(align_up(u64::MAX, 4096), None);
        assert_eq!(align_up(u64::MAX - 4094, 4096), None);
        assert_eq!(align_up(u64::MAX - 4095, 4096), Some(u64::MAX - 4095));
    }

    #[test]
    fn is_aligned_checks_low_bits() {
        assert!(is_aligned(0, 4096));
        assert!(is_aligned(8192, 4096));
        assert!(!is_aligned(8193, 4096));
        assert!(is_aligned(2 * 1024 * 1024, 2 * 1024 * 1024));
    }

    #[test]
    fn whole_pages_shrinks_inward() {
        // Exactly one page.
        assert_eq!(range_to_whole_pages(0x1000, 0x1000), Some((0x1000, 1)));
        // Unaligned edges lose the partial pages at both ends.
        assert_eq!(range_to_whole_pages(0x1800, 0x3000), Some((0x2000, 2)));
        // Aligned multi-page range.
        assert_eq!(range_to_whole_pages(0x10000, 0x5000), Some((0x10000, 5)));
    }

    #[test]
    fn whole_pages_rejects_degenerate_ranges() {
        assert_eq!(range_to_whole_pages(0x1000, 0), None); // empty
        assert_eq!(range_to_whole_pages(0x1001, 0xFFE), None); // inside one page, no whole page
        assert_eq!(range_to_whole_pages(u64::MAX - 10, 100), None); // base + len overflows
        assert_eq!(range_to_whole_pages(u64::MAX - 4095, 4096), None); // end wraps to 0
    }
}
