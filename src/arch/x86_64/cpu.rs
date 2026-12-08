//! CPU identification. Executes `cpuid`; decoding lives in `kcore::cpuid` (host-tested).
//! The result is printed at boot so a hardware test log records exactly which CPU ran.

use core::arch::asm;
use kcore::cpuid::{brand_string, clean_string, decode_features, vendor_string, Features};

/// Execute CPUID for `leaf` (sub-leaf 0). Returns `(eax, ebx, ecx, edx)`.
pub fn cpuid(leaf: u32) -> (u32, u32, u32, u32) {
    let eax: u32;
    let ebx: u32;
    let ecx: u32;
    let edx: u32;
    // SAFETY: CPUID has no side effects beyond clobbering the listed registers. RBX is
    // reserved by LLVM, so it is saved and restored by hand around the instruction.
    unsafe {
        asm!(
            "mov {tmp:r}, rbx",
            "cpuid",
            "mov {ebx:e}, ebx",
            "mov rbx, {tmp:r}",
            inout("eax") leaf => eax,
            inout("ecx") 0u32 => ecx,
            out("edx") edx,
            ebx = out(reg) ebx,
            tmp = out(reg) _,
            options(nomem, nostack, preserves_flags),
        );
    }
    (eax, ebx, ecx, edx)
}

pub struct CpuInfo {
    vendor: ([u8; 48], usize),
    brand: ([u8; 48], usize),
    pub features: Features,
}

impl CpuInfo {
    pub fn vendor(&self) -> &str {
        core::str::from_utf8(&self.vendor.0[..self.vendor.1]).unwrap_or("?")
    }

    pub fn brand(&self) -> &str {
        core::str::from_utf8(&self.brand.0[..self.brand.1]).unwrap_or("?")
    }
}

/// Query vendor, brand string and the features ZenoOS depends on.
pub fn identify() -> CpuInfo {
    let (_, vb, vc, vd) = cpuid(0);
    let vendor = clean_string(&vendor_string(vb, vc, vd));

    let (_, _, ecx1, edx1) = cpuid(1);
    let (max_ext, _, _, _) = cpuid(0x8000_0000);
    let ext1_edx = if max_ext >= 0x8000_0001 { cpuid(0x8000_0001).3 } else { 0 };
    let features = decode_features(edx1, ecx1, max_ext, ext1_edx);

    let brand = if max_ext >= 0x8000_0004 {
        let l = |leaf| {
            let (a, b, c, d) = cpuid(leaf);
            [a, b, c, d]
        };
        clean_string(&brand_string([l(0x8000_0002), l(0x8000_0003), l(0x8000_0004)]))
    } else {
        ([0u8; 48], 0)
    };
    CpuInfo { vendor, brand, features }
}
