/// Character classification utilities for string width calculation
///
/// This module provides functions to classify Unicode characters
/// into various categories needed for width calculation.
use crate::unicode_constants::{combining_marks, format_chars, halfwidth_fullwidth, prepend_chars};

/// Information about a character for width calculation
#[derive(Debug, Clone)]
pub struct CharacterInfo {
    pub code_point: u32,
    pub is_combining: bool,
    pub is_format: bool,
    pub is_prepend: bool,
}

impl CharacterInfo {
    /// Create a new CharacterInfo with all classifications computed
    pub fn new(ch: char) -> Self {
        let code_point = ch as u32;
        Self {
            code_point,
            is_combining: Self::is_combining_mark(code_point),
            is_format: Self::is_format_character(code_point),
            is_prepend: Self::is_prepend_character(code_point),
        }
    }

    /// Check if a code point is a combining mark
    fn is_combining_mark(code: u32) -> bool {
        combining_marks::DIACRITICAL.contains(&code)
            || combining_marks::DIACRITICAL_EXTENDED.contains(&code)
            || combining_marks::DIACRITICAL_SUPPLEMENT.contains(&code)
            || combining_marks::DIACRITICAL_SYMBOLS.contains(&code)
            || combining_marks::HALF_MARKS.contains(&code)
    }

    /// Check if a code point is a format character
    fn is_format_character(code: u32) -> bool {
        matches!(code,
            format_chars::SOFT_HYPHEN |
            format_chars::ZERO_WIDTH_SPACE..=format_chars::RIGHT_TO_LEFT_MARK |
            0x202A..=0x202E | // Bidirectional formatting
            0x2060..=0x206F | // Various format characters
            format_chars::ZERO_WIDTH_NO_BREAK_SPACE |
            0xFFF9..=0xFFFB   // Interlinear annotation characters
        )
    }

    /// Check if a code point is a prepend character
    fn is_prepend_character(code: u32) -> bool {
        prepend_chars::ARABIC_PREPEND.contains(&code)
            || prepend_chars::ARABIC_DIACRITICS.contains(&code)
            || prepend_chars::ARABIC_SUPPLEMENT.contains(&code)
    }
}

/// Check if a character is in the Halfwidth and Fullwidth Forms block
pub fn is_halfwidth_fullwidth(ch: char) -> bool {
    halfwidth_fullwidth::BLOCK.contains(&(ch as u32))
}

/// Find the main character that determines the width of a grapheme cluster
///
/// This function looks for the first character that's not a prepend,
/// combining mark, or format character.
pub fn find_main_character_optimized(segment: &str) -> Option<CharacterInfo> {
    segment
        .chars()
        .map(CharacterInfo::new)
        .find(|info| !info.is_prepend && !info.is_combining && !info.is_format)
        .or_else(|| segment.chars().map(CharacterInfo::new).next())
}
