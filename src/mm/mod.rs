//! Kernel memory management (Phase 3). Hardware-free logic lives in `kcore`.
//!
//! Lock order (outermost first; never take them in another order, never from an ISR):
//!   heap lock -> frame-allocator lock -> page-table lock
//! (ADR-0005 Amendment 1, A3).

pub mod frame;
