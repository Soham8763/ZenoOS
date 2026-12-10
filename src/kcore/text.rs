//! Mapping of Unicode text to the console's 8x8 ASCII font (hardware-free).
//!
//! The framebuffer font only has printable ASCII. Kernel messages are Rust `&str` (UTF-8);
//! writing their bytes one at a time shows every multi-byte character as several blanks.
//! `console_byte` maps each *character* to exactly one glyph instead: common typography is
//! replaced by an ASCII look-alike, anything else becomes `?` so nothing disappears silently.

/// The glyph byte to draw for `c`. Newline and carriage return pass through (the console
/// handles them); tab becomes a space; other control characters become `?`.
pub fn console_byte(c: char) -> u8 {
    match c {
        '\n' => b'\n',
        '\r' => b'\r',
        '\t' => b' ',
        ' '..='~' => c as u8,
        '\u{2010}'..='\u{2015}' | '\u{2212}' => b'-', // hyphens, dashes, minus sign
        '\u{2018}' | '\u{2019}' => b'\'',
        '\u{201C}' | '\u{201D}' => b'"',
        '\u{2022}' | '\u{00B7}' => b'*',
        '\u{2026}' => b'.',
        '\u{00D7}' => b'x',
        '\u{2192}' | '\u{21D2}' | '\u{279C}' => b'>',
        '\u{2190}' | '\u{21D0}' => b'<',
        '\u{2713}' | '\u{2714}' => b'+',
        '\u{2502}' | '\u{2551}' => b'|',
        '\u{2500}' | '\u{2550}' => b'-',
        '\u{250C}' | '\u{2510}' | '\u{2514}' | '\u{2518}' | '\u{251C}' | '\u{2524}' | '\u{2554}'
        | '\u{2557}' | '\u{255A}' | '\u{255D}' | '\u{2560}' | '\u{2563}' => b'+',
        _ => b'?',
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::string::String;
    use std::vec::Vec;

    fn map(s: &str) -> String {
        s.chars().map(|c| console_byte(c) as char).collect()
    }

    #[test]
    fn printable_ascii_passes_through_unchanged() {
        let all: String = (0x20u8..=0x7e).map(|b| b as char).collect();
        assert_eq!(map(&all), all);
    }

    #[test]
    fn line_control_characters_are_preserved_or_neutralised() {
        assert_eq!(console_byte('\n'), b'\n');
        assert_eq!(console_byte('\r'), b'\r');
        assert_eq!(console_byte('\t'), b' ');
        assert_eq!(console_byte('\0'), b'?');
        assert_eq!(console_byte('\x1b'), b'?');
        assert_eq!(console_byte('\x7f'), b'?');
    }

    #[test]
    fn each_multibyte_character_becomes_exactly_one_glyph() {
        // The old byte-wise path turned an em dash into three blanks; now it is one '-'.
        let s = "#BP test passed \u{2014} IDT is live \u{2192} ok \u{2026}";
        assert_eq!(map(s), "#BP test passed - IDT is live > ok .");
        assert_eq!(s.chars().count(), map(s).len());
    }

    #[test]
    fn typography_and_box_drawing_have_ascii_lookalikes() {
        assert_eq!(map("\u{2013}\u{2014}\u{2212}"), "---");
        assert_eq!(map("\u{2018}x\u{2019} \u{201C}y\u{201D}"), "'x' \"y\"");
        assert_eq!(map("\u{2554}\u{2550}\u{2557}"), "+-+");
        assert_eq!(map("\u{2551}\u{2502}"), "||");
        assert_eq!(map("\u{2190}\u{2192}\u{2713}\u{00D7}\u{2022}"), "<>+x*");
    }

    #[test]
    fn unknown_characters_are_visible_not_dropped() {
        assert_eq!(map("\u{4F60}\u{597D}"), "??");
        assert_eq!(map("\u{1F600}"), "?");
        assert_eq!(map("caf\u{00E9}"), "caf?");
    }

    #[test]
    fn output_is_always_something_the_font_can_draw() {
        let mut bytes: Vec<u8> = Vec::new();
        for cp in 0u32..0x3000 {
            if let Some(c) = char::from_u32(cp) {
                bytes.push(console_byte(c));
            }
        }
        assert!(bytes.iter().all(|&b| b == b'\n' || b == b'\r' || (0x20..0x7f).contains(&b)));
    }
}
