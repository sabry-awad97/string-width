/// Emoji detection and classification for string width calculation
///
/// This module handles the complex logic of determining whether
/// a grapheme cluster represents an emoji that should be displayed
/// with width 2.
use crate::unicode_constants::{emoji_ranges, keycap, regional_indicators, variation_selectors};

/// Determines if a grapheme cluster represents an emoji that should be displayed with width 2.
///
/// This function implements the Unicode Standard recommendations for emoji presentation,
/// handling various edge cases:
///
/// - Variation Selector sequences (VS15 for text, VS16 for emoji)
/// - Keycap sequences (digit/symbol + VS16 + U+20E3)
/// - Regional Indicator pairs (flag sequences)
/// - Characters with default emoji presentation
///
/// # Examples
///
/// ```
/// use string_width::string_width;
///
/// assert_eq!(string_width("😀"), 2);  // Default emoji presentation
/// assert_eq!(string_width("1️⃣"), 2);   // Keycap sequence
/// assert_eq!(string_width("🇺🇸"), 2);   // Flag (regional indicator pair)
/// assert_eq!(string_width("©️"), 2);    // Copyright with VS16
/// assert_eq!(string_width("©︎"), 1);   // Copyright with VS15 (text)
/// ```
pub fn is_rgi_emoji(segment: &str) -> bool {
    let chars: Vec<char> = segment.chars().collect();
    if chars.is_empty() {
        return false;
    }

    // Handle variation selector sequences
    if let Some(result) = handle_variation_selector_sequences(&chars) {
        return result;
    }

    // Handle keycap sequences
    if is_keycap_sequence(&chars) {
        return true;
    }

    // Handle regional indicator pairs (flags)
    if is_regional_indicator_pair(&chars) {
        return true;
    }

    // Check for default emoji presentation
    has_default_emoji_presentation_any(&chars)
}

/// Handle variation selector sequences (VS15/VS16)
fn handle_variation_selector_sequences(chars: &[char]) -> Option<bool> {
    if chars.len() < 2 {
        return None;
    }

    let vs = chars[1] as u32;
    match vs {
        variation_selectors::TEXT_PRESENTATION => Some(false),
        variation_selectors::EMOJI_PRESENTATION => Some(handle_emoji_presentation_sequence(chars)),
        _ => None,
    }
}

/// Handle emoji presentation sequences (VS16)
fn handle_emoji_presentation_sequence(chars: &[char]) -> bool {
    // Check for keycap sequences with VS16
    if is_keycap_sequence_with_vs16(chars) {
        return true;
    }

    let base_code = chars[0] as u32;

    // For keycap base characters (0-9, *, #), VS16 alone doesn't make them emoji
    // They need the full keycap sequence (base + VS16 + U+20E3)
    if is_keycap_base_character(base_code) {
        return false;
    }

    // If we have a sequence that looks like "base + VS16 + keycap" but the base
    // is not a valid keycap base, treat the entire sequence as non-emoji
    if chars.len() >= 3 && chars[2] as u32 == keycap::COMBINING_ENCLOSING {
        return false;
    }

    // Check if base character becomes emoji with VS16
    is_emoji_with_vs16(chars[0])
}

/// Check if this is a keycap sequence (with or without VS16)
fn is_keycap_sequence(chars: &[char]) -> bool {
    // Check for full keycap sequence: base + VS16 + keycap
    if is_keycap_sequence_with_vs16(chars) {
        return true;
    }

    // Check for keycap sequence without VS16: base + keycap
    if chars.len() >= 2 && chars[1] as u32 == keycap::COMBINING_ENCLOSING {
        let base_code = chars[0] as u32;
        return is_keycap_base_character(base_code);
    }

    false
}

/// Check if this is a keycap sequence with VS16
fn is_keycap_sequence_with_vs16(chars: &[char]) -> bool {
    if chars.len() >= 3
        && chars[1] as u32 == variation_selectors::EMOJI_PRESENTATION
        && chars[2] as u32 == keycap::COMBINING_ENCLOSING
    {
        let base_code = chars[0] as u32;
        return is_keycap_base_character(base_code);
    }
    false
}

/// Check if a character is a valid keycap base (0-9, *, #)
fn is_keycap_base_character(code: u32) -> bool {
    matches!(
        code,
        keycap::DIGIT_ZERO..=keycap::DIGIT_NINE | keycap::ASTERISK | keycap::NUMBER_SIGN
    )
}

/// Check if this is a regional indicator pair (flag)
fn is_regional_indicator_pair(chars: &[char]) -> bool {
    let first_char = chars[0] as u32;
    if (regional_indicators::START..=regional_indicators::END).contains(&first_char) {
        // Only count as emoji if it's a pair
        return chars.len() >= 2 && {
            let second_char = chars[1] as u32;
            (regional_indicators::START..=regional_indicators::END).contains(&second_char)
        };
    }
    false
}

/// Check if any character in the sequence has default emoji presentation
fn has_default_emoji_presentation_any(chars: &[char]) -> bool {
    chars.iter().any(|&ch| has_default_emoji_presentation(ch))
}

/// Check if a character has default emoji presentation (width 2 by default)
///
/// Only characters in specific Unicode blocks have default emoji presentation.
/// Characters in other ranges (like U+2600-U+26FF) need VS16 to be emoji.
pub fn has_default_emoji_presentation(ch: char) -> bool {
    let code = ch as u32;
    emoji_ranges::EMOTICONS.contains(&code)
        || emoji_ranges::MISC_SYMBOLS_PICTOGRAPHS.contains(&code)
        || emoji_ranges::TRANSPORT_MAP.contains(&code)
        || emoji_ranges::ALCHEMICAL.contains(&code)
        || emoji_ranges::GEOMETRIC_EXTENDED.contains(&code)
        || emoji_ranges::SUPPLEMENTAL_ARROWS_C.contains(&code)
        || emoji_ranges::SUPPLEMENTAL_SYMBOLS.contains(&code)
        || emoji_ranges::CHESS.contains(&code)
        || emoji_ranges::SYMBOLS_EXTENDED_A.contains(&code)
}

/// Check if a character becomes emoji when combined with VS16
///
/// These are characters that don't have default emoji presentation
/// but can be displayed as emoji when followed by VS16.
pub fn is_emoji_with_vs16(ch: char) -> bool {
    let code = ch as u32;
    matches!(code,
        0x00A9 | 0x00AE | // Copyright, registered
        0x203C | 0x2049 | // Double exclamation, exclamation question
        0x2122 | 0x2139 | // Trademark, information
        0x2194..=0x2199 | // Arrows
        0x21A9..=0x21AA | // Return arrows
        0x231A..=0x231B | // Watch, hourglass
        0x2328 | // Keyboard
        0x23CF | // Eject
        0x23E9..=0x23F3 | // Media controls
        0x25FD..=0x25FE | // Squares
        0x2600..=0x2601 | // Sun, cloud
        0x260E | // Phone
        0x2611 | // Ballot box with check
        0x2614..=0x2615 | // Umbrella, coffee
        0x2618 | // Shamrock
        0x261D | // Pointing finger
        0x2620 | // Skull and crossbones
        0x2622..=0x2623 | // Radioactive, biohazard
        0x2626 | // Orthodox cross
        0x262A | // Star and crescent
        0x262E..=0x262F | // Peace, yin yang
        0x2638..=0x263A | // Wheel of dharma, smiling face
        0x2640 | 0x2642 | // Female, male
        0x2648..=0x2653 | // Zodiac
        0x2660 | 0x2663 | 0x2665..=0x2666 | // Card suits
        0x2668 | // Hot springs
        0x267B | // Recycling
        0x267F | // Wheelchair
        0x2692..=0x2697 | // Hammer, alembic, etc
        0x2699 | // Gear
        0x269B..=0x269C | // Atom, fleur-de-lis
        0x26A0..=0x26A1 | // Warning, zap
        0x26AA..=0x26AB | // Circles
        0x26B0..=0x26B1 | // Coffin, funeral urn
        0x26BD..=0x26BE | // Soccer, baseball
        0x26C4..=0x26C5 | // Snowman, sun
        0x26C8 | // Thunder cloud
        0x26CE..=0x26CF | // Ophiuchus, pick
        0x26D1 | // Helmet
        0x26D3..=0x26D4 | // Chains, no entry
        0x26E9..=0x26EA | // Shinto shrine, church
        0x26F0..=0x26F5 | // Mountain, sailboat
        0x26F7..=0x26FA | // Skier, tent
        0x26FD | // Fuel pump
        0x2702 | // Scissors
        0x2705 | // Check mark
        0x2708..=0x270D | // Airplane, pencil
        0x270F | // Pencil
        0x2712 | // Black nib
        0x2714 | // Check mark
        0x2716 | // Heavy multiplication x
        0x271D | // Latin cross
        0x2721 | // Star of David
        0x2728 | // Sparkles
        0x2733..=0x2734 | // Eight-spoked asterisk
        0x2744 | // Snowflake
        0x2747 | // Sparkle
        0x274C | // Cross mark
        0x274E | // Cross mark
        0x2753..=0x2755 | // Question marks
        0x2757 | // Exclamation
        0x2763..=0x2764 | // Hearts
        0x2795..=0x2797 | // Plus/minus
        0x27A1 | // Right arrow
        0x27B0 | // Curly loop
        0x27BF | // Double curly loop
        0x2934..=0x2935 | // Curved arrows
        0x2B05..=0x2B07 | // Arrows
        0x2B1B..=0x2B1C | // Squares
        0x2B50 | // Star
        0x2B55 | // Circle
        0x3030 | // Wavy dash
        0x303D | // Part alternation mark
        0x3297 | // Congratulations
        0x3299 // Secret
    )
}
