/// Unicode constants for string width calculation
///
/// This module contains all the Unicode code points and ranges used
/// throughout the string width calculation library.
///
/// Variation selector constants
pub mod variation_selectors {
    /// Text presentation selector (U+FE0E)
    pub const TEXT_PRESENTATION: u32 = 0xFE0E;
    /// Emoji presentation selector (U+FE0F)
    pub const EMOJI_PRESENTATION: u32 = 0xFE0F;
}

/// Keycap sequence constants
pub mod keycap {
    /// Combining enclosing keycap (U+20E3)
    pub const COMBINING_ENCLOSING: u32 = 0x20E3;
    /// Digit zero (U+0030)
    pub const DIGIT_ZERO: u32 = 0x0030;
    /// Digit nine (U+0039)
    pub const DIGIT_NINE: u32 = 0x0039;
    /// Asterisk (U+002A)
    pub const ASTERISK: u32 = 0x002A;
    /// Number sign (U+0023)
    pub const NUMBER_SIGN: u32 = 0x0023;
}

/// Regional indicator constants
pub mod regional_indicators {
    /// Start of regional indicator range (U+1F1E6)
    pub const START: u32 = 0x1F1E6;
    /// End of regional indicator range (U+1F1FF)
    pub const END: u32 = 0x1F1FF;
}

/// Unicode ranges for characters with default emoji presentation
pub mod emoji_ranges {
    use std::ops::RangeInclusive;

    /// Emoticons block (U+1F600-U+1F64F)
    pub const EMOTICONS: RangeInclusive<u32> = 0x1F600..=0x1F64F;
    /// Miscellaneous Symbols and Pictographs (U+1F300-U+1F5FF)
    pub const MISC_SYMBOLS_PICTOGRAPHS: RangeInclusive<u32> = 0x1F300..=0x1F5FF;
    /// Transport and Map Symbols (U+1F680-U+1F6FF)
    pub const TRANSPORT_MAP: RangeInclusive<u32> = 0x1F680..=0x1F6FF;
    /// Alchemical Symbols (U+1F700-U+1F77F)
    pub const ALCHEMICAL: RangeInclusive<u32> = 0x1F700..=0x1F77F;
    /// Geometric Shapes Extended (U+1F780-U+1F7FF)
    pub const GEOMETRIC_EXTENDED: RangeInclusive<u32> = 0x1F780..=0x1F7FF;
    /// Supplemental Arrows-C (U+1F800-U+1F8FF)
    pub const SUPPLEMENTAL_ARROWS_C: RangeInclusive<u32> = 0x1F800..=0x1F8FF;
    /// Supplemental Symbols and Pictographs (U+1F900-U+1F9FF)
    pub const SUPPLEMENTAL_SYMBOLS: RangeInclusive<u32> = 0x1F900..=0x1F9FF;
    /// Chess Symbols (U+1FA00-U+1FA6F)
    pub const CHESS: RangeInclusive<u32> = 0x1FA00..=0x1FA6F;
    /// Symbols and Pictographs Extended-A (U+1FA70-U+1FAFF)
    pub const SYMBOLS_EXTENDED_A: RangeInclusive<u32> = 0x1FA70..=0x1FAFF;
}

/// Unicode ranges for combining marks
pub mod combining_marks {
    use std::ops::RangeInclusive;

    /// Combining Diacritical Marks (U+0300-U+036F)
    pub const DIACRITICAL: RangeInclusive<u32> = 0x0300..=0x036F;
    /// Combining Diacritical Marks Extended (U+1AB0-U+1AFF)
    pub const DIACRITICAL_EXTENDED: RangeInclusive<u32> = 0x1AB0..=0x1AFF;
    /// Combining Diacritical Marks Supplement (U+1DC0-U+1DFF)
    pub const DIACRITICAL_SUPPLEMENT: RangeInclusive<u32> = 0x1DC0..=0x1DFF;
    /// Combining Diacritical Marks for Symbols (U+20D0-U+20FF)
    pub const DIACRITICAL_SYMBOLS: RangeInclusive<u32> = 0x20D0..=0x20FF;
    /// Combining Half Marks (U+FE20-U+FE2F)
    pub const HALF_MARKS: RangeInclusive<u32> = 0xFE20..=0xFE2F;
}

/// Unicode ranges for prepend characters
pub mod prepend_chars {
    use std::ops::RangeInclusive;

    /// Arabic prepend characters (U+0600-U+061F)
    pub const ARABIC_PREPEND: RangeInclusive<u32> = 0x0600..=0x061F;
    /// Arabic diacritics (U+064B-U+065F)
    pub const ARABIC_DIACRITICS: RangeInclusive<u32> = 0x064B..=0x065F;
    /// Arabic supplement prepend (U+06D6-U+06ED)
    pub const ARABIC_SUPPLEMENT: RangeInclusive<u32> = 0x06D6..=0x06ED;
}

/// Format and control character constants
pub mod format_chars {
    /// Soft hyphen (U+00AD)
    pub const SOFT_HYPHEN: u32 = 0x00AD;
    /// Zero width space (U+200B)
    pub const ZERO_WIDTH_SPACE: u32 = 0x200B;

    /// Right-to-left mark (U+200F)
    pub const RIGHT_TO_LEFT_MARK: u32 = 0x200F;
    /// Zero width no-break space (U+FEFF)
    pub const ZERO_WIDTH_NO_BREAK_SPACE: u32 = 0xFEFF;
}

/// Halfwidth and Fullwidth Forms block
pub mod halfwidth_fullwidth {
    use std::ops::RangeInclusive;

    /// Halfwidth and Fullwidth Forms block (U+FF00-U+FFEF)
    pub const BLOCK: RangeInclusive<u32> = 0xFF00..=0xFFEF;
}
