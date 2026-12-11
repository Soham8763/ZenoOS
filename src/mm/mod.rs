//! Kernel memory management (Phase 3). Hardware-free logic lives in `kcore`.
//!
//! Lock order (outermost first; never take them in another order, never from an ISR):
//!   heap lock -> page-table lock -> frame-allocator lock
//! Page-table code allocates table frames while holding its lock, so the frame lock must
//! be the innermost. (ADR-0005 Amendment 2 corrects the order stated in Amendment 1, A3.)

pub mod frame;
pub mod heap;
pub mod paging;
pub mod stack;
