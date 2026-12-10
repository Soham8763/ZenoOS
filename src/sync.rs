//! Minimal Interrupt-Safe Spinlock for Bare-Metal No_Std
//!
//! `lock()` saves RFLAGS.IF and executes `cli` *before* spinning, and dropping
//! the guard restores IF to its saved value (so nested locks and callers that
//! already run with interrupts off are handled correctly). This prevents the
//! single-core deadlock where an ISR spins on a lock held by the code it
//! interrupted. Lock order is documented where locks are defined; the heap,
//! frame allocator and page-table locks must never be taken from an ISR.

use core::arch::asm;

use core::cell::UnsafeCell;
use core::ops::{Deref, DerefMut};
use core::sync::atomic::{AtomicBool, Ordering};

pub struct Spinlock<T> {
    lock: AtomicBool,
    data: UnsafeCell<T>,
}

unsafe impl<T: Send> Sync for Spinlock<T> {}
unsafe impl<T: Send> Send for Spinlock<T> {}

impl<T> Spinlock<T> {
    pub const fn new(data: T) -> Self {
        Self {
            lock: AtomicBool::new(false),
            data: UnsafeCell::new(data),
        }
    }

    /// Like `lock`, but returns `None` instead of spinning if the lock is held. Used by the
    /// panic and exception paths, which must never deadlock on a lock the interrupted code owns.
    pub fn try_lock(&self) -> Option<SpinlockGuard<'_, T>> {
        let irq_was_enabled = save_and_disable_interrupts();
        if self.lock.swap(true, Ordering::Acquire) {
            if irq_was_enabled {
                // SAFETY: restores the interrupt state that existed on entry.
                unsafe { asm!("sti", options(nomem, nostack)) };
            }
            None
        } else {
            Some(SpinlockGuard { lock: self, irq_was_enabled })
        }
    }

    pub fn lock(&self) -> SpinlockGuard<'_, T> {
        // Disable interrupts first so an ISR cannot run while we hold (or wait for) the lock.
        let irq_was_enabled = save_and_disable_interrupts();
        while self.lock.swap(true, Ordering::Acquire) {
            while self.lock.load(Ordering::Relaxed) {
                core::hint::spin_loop();
            }
        }
        SpinlockGuard { lock: self, irq_was_enabled }
    }
}

pub struct SpinlockGuard<'a, T> {
    lock: &'a Spinlock<T>,
    irq_was_enabled: bool,
}

/// Returns true if interrupts (RFLAGS.IF) are currently enabled.
pub fn interrupts_enabled() -> bool {
    let flags: u64;
    // SAFETY: pushfq/pop only reads RFLAGS through the stack; no other state changes.
    unsafe { asm!("pushfq", "pop {}", out(reg) flags, options(preserves_flags)) };
    flags & (1 << 9) != 0
}

/// Disables interrupts and returns whether they were enabled beforehand.
fn save_and_disable_interrupts() -> bool {
    let was_enabled = interrupts_enabled();
    // SAFETY: `cli` only clears IF. Callers restore it via `SpinlockGuard::drop`.
    unsafe { asm!("cli", options(nomem, nostack)) };
    was_enabled
}

/// Boot-time self-test (run with interrupts enabled): the lock must disable
/// interrupts while held, nested locks must not re-enable them early, and the
/// original state must be restored afterwards.
pub fn selftest() -> bool {
    let a = Spinlock::new(0u8);
    let b = Spinlock::new(0u8);
    let before = interrupts_enabled();
    let (during_outer, during_after_inner, after_inner_drop_still_off);
    {
        let _ga = a.lock();
        during_outer = !interrupts_enabled();
        {
            let _gb = b.lock();
            during_after_inner = !interrupts_enabled();
        }
        after_inner_drop_still_off = !interrupts_enabled();
    }
    let after = interrupts_enabled();
    before && during_outer && during_after_inner && after_inner_drop_still_off && after
}

impl<'a, T> Deref for SpinlockGuard<'a, T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        unsafe { &*self.lock.data.get() }
    }
}

impl<'a, T> DerefMut for SpinlockGuard<'a, T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        unsafe { &mut *self.lock.data.get() }
    }
}

impl<'a, T> Drop for SpinlockGuard<'a, T> {
    fn drop(&mut self) {
        self.lock.lock.store(false, Ordering::Release);
        if self.irq_was_enabled {
            // SAFETY: restores the interrupt state that existed when the lock was taken.
            unsafe { asm!("sti", options(nomem, nostack)) };
        }
    }
}
