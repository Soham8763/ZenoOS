//! `kcore`: hardware-free kernel logic.
//!
//! Everything here is pure computation (no port I/O, no MSRs, no globals), so it
//! compiles for the bare-metal kernel *and* for the host, where `make unit-test`
//! runs its unit tests in milliseconds without booting QEMU. Hardware-touching
//! code stays in the kernel binary and is covered by `scripts/qemu-test.sh`.
#![no_std]

#[cfg(test)]
extern crate std;

pub mod addr;
pub mod cpuid;
pub mod frame;
pub mod heap;
pub mod paging;
pub mod text;
