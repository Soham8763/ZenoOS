//! CPUID result decoding (hardware-free). The kernel executes `cpuid`; this module only
//! interprets the raw register values so the logic can be unit-tested on the host.

/// CPU features ZenoOS cares about during early boot.
#[derive(Debug, PartialEq, Eq, Clone, Copy, Default)]
pub struct Features {
    /// Local APIC present (CPUID.1:EDX[9]).
    pub apic: bool,
    /// x2APIC supported (CPUID.1:ECX[21]).
    pub x2apic: bool,
    /// No-execute page protection (CPUID.80000001h:EDX[20]); needs the extended leaf to exist.
    pub nx: bool,
}

/// Decode features from raw CPUID values.
/// * `leaf1_edx` / `leaf1_ecx`: results of leaf 1.
/// * `max_ext_leaf`: EAX of leaf `0x8000_0000` (the highest supported extended leaf).
/// * `ext1_edx`: EDX of leaf `0x8000_0001` (ignored if that leaf is unsupported).
pub fn decode_features(leaf1_edx: u32, leaf1_ecx: u32, max_ext_leaf: u32, ext1_edx: u32) -> Features {
    let ext1_valid = max_ext_leaf >= 0x8000_0001;
    Features {
        apic: leaf1_edx & (1 << 9) != 0,
        x2apic: leaf1_ecx & (1 << 21) != 0,
        nx: ext1_valid && ext1_edx & (1 << 20) != 0,
    }
}

/// The 12-byte vendor string from leaf 0. Register order is EBX, EDX, ECX.
pub fn vendor_string(ebx: u32, ecx: u32, edx: u32) -> [u8; 12] {
    let mut out = [0u8; 12];
    out[0..4].copy_from_slice(&ebx.to_le_bytes());
    out[4..8].copy_from_slice(&edx.to_le_bytes());
    out[8..12].copy_from_slice(&ecx.to_le_bytes());
    out
}

/// The 48-byte processor brand string from leaves `0x8000_0002..=0x8000_0004`
/// (each returns EAX, EBX, ECX, EDX in order).
pub fn brand_string(leaves: [[u32; 4]; 3]) -> [u8; 48] {
    let mut out = [0u8; 48];
    for (i, regs) in leaves.iter().enumerate() {
        for (j, r) in regs.iter().enumerate() {
            let at = i * 16 + j * 4;
            out[at..at + 4].copy_from_slice(&r.to_le_bytes());
        }
    }
    out
}

/// Printable form of a CPUID string: stops at the first NUL, drops non-printable bytes, and
/// trims leading and trailing spaces (brand strings are right-aligned with padding). Returns
/// the cleaned bytes and their length inside a fixed buffer.
pub fn clean_string(raw: &[u8]) -> ([u8; 48], usize) {
    let mut buf = [0u8; 48];
    let mut n = 0;
    for &b in raw.iter().take_while(|&&b| b != 0) {
        if (0x20..0x7f).contains(&b) && n < buf.len() {
            buf[n] = b;
            n += 1;
        }
    }
    let mut start = 0;
    while start < n && buf[start] == b' ' {
        start += 1;
    }
    while n > start && buf[n - 1] == b' ' {
        n -= 1;
    }
    let mut out = [0u8; 48];
    out[..n - start].copy_from_slice(&buf[start..n]);
    (out, n - start)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(s: &([u8; 48], usize)) -> &str {
        core::str::from_utf8(&s.0[..s.1]).unwrap()
    }

    #[test]
    fn decodes_each_feature_bit_independently() {
        let none = decode_features(0, 0, 0x8000_0008, 0);
        assert_eq!(none, Features { apic: false, x2apic: false, nx: false });
        assert!(decode_features(1 << 9, 0, 0, 0).apic);
        assert!(decode_features(0, 1 << 21, 0, 0).x2apic);
        assert!(decode_features(0, 0, 0x8000_0001, 1 << 20).nx);
        // Neighbouring bits must not leak into other features.
        let f = decode_features(1 << 8 | 1 << 10, 1 << 20 | 1 << 22, 0x8000_0001, 1 << 19 | 1 << 21);
        assert_eq!(f, Features::default());
    }

    #[test]
    fn nx_requires_the_extended_leaf_to_exist() {
        // EDX bit 20 set in a leaf the CPU does not implement is garbage and must be ignored.
        assert!(!decode_features(0, 0, 0x8000_0000, 1 << 20).nx);
        assert!(!decode_features(0, 0, 0, 1 << 20).nx);
        assert!(decode_features(0, 0, 0x8000_0001, 1 << 20).nx);
        assert!(decode_features(0, 0, 0xFFFF_FFFF, 1 << 20).nx);
    }

    #[test]
    fn vendor_string_uses_ebx_edx_ecx_order() {
        // "GenuineIntel": EBX="Genu", EDX="ineI", ECX="ntel".
        let v = vendor_string(u32::from_le_bytes(*b"Genu"), u32::from_le_bytes(*b"ntel"), u32::from_le_bytes(*b"ineI"));
        assert_eq!(&v, b"GenuineIntel");
        // "AuthenticAMD": EBX="Auth", EDX="enti", ECX="cAMD".
        let v = vendor_string(u32::from_le_bytes(*b"Auth"), u32::from_le_bytes(*b"cAMD"), u32::from_le_bytes(*b"enti"));
        assert_eq!(&v, b"AuthenticAMD");
    }

    #[test]
    fn brand_string_assembles_three_leaves_in_order() {
        let s = b"Intel(R) Core(TM) i3-2310M CPU @ 2.10GHz\0\0\0\0\0\0\0\0";
        assert_eq!(s.len(), 48);
        let mut leaves = [[0u32; 4]; 3];
        for i in 0..3 {
            for j in 0..4 {
                let at = i * 16 + j * 4;
                leaves[i][j] = u32::from_le_bytes([s[at], s[at + 1], s[at + 2], s[at + 3]]);
            }
        }
        let raw = brand_string(leaves);
        assert_eq!(&raw[..], &s[..]);
        assert_eq!(text(&clean_string(&raw)), "Intel(R) Core(TM) i3-2310M CPU @ 2.10GHz");
    }

    #[test]
    fn clean_string_trims_padding_and_drops_junk() {
        assert_eq!(text(&clean_string(b"   AMD A6-3420M   \0garbage")), "AMD A6-3420M");
        assert_eq!(text(&clean_string(b"ab\x01\xffcd")), "abcd");
        assert_eq!(text(&clean_string(b"\0abc")), "");
        assert_eq!(text(&clean_string(b"      ")), "");
        assert_eq!(text(&clean_string(b"")), "");
        let long = [b'x'; 100];
        assert_eq!(clean_string(&long).1, 48, "output is capped at the buffer size");
    }
}
