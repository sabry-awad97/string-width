use east_asian_width::east_asian_width;
use regex::Regex;
use std::sync::LazyLock;

use unicode_segmentation::UnicodeSegmentation;

use crate::options::StringWidthOptions;

mod options;

// Simplified regex patterns for zero-width and non-printing characters
static ZERO_WIDTH_CLUSTER_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    // Basic control characters, marks, common zero-width characters, and tag characters
    Regex::new(r"^[\u{0000}-\u{001F}\u{007F}-\u{009F}\u{00AD}\u{0300}-\u{036F}\u{200B}-\u{200F}\u{202A}-\u{202E}\u{2060}-\u{206F}\u{FE00}-\u{FE0F}\u{FE20}-\u{FE2F}\u{FEFF}\u{FFF9}-\u{FFFB}\u{E0000}-\u{E007F}]+$").unwrap()
});

/// Find the main character that determines the width of a grapheme cluster
fn find_main_character(segment: &str) -> Option<char> {
    // Look for the first character that's not a prepend, combining mark, or format character
    for ch in segment.chars() {
        let code = ch as u32;

        // Skip prepend characters (like U+0600)
        if matches!(code, 0x0600..=0x061F | 0x064B..=0x065F | 0x06D6..=0x06ED) {
            continue;
        }

        // Skip combining marks
        if matches!(code, 0x0300..=0x036F | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x20D0..=0x20FF | 0xFE20..=0xFE2F)
        {
            continue;
        }

        // Skip format characters and other zero-width characters
        if matches!(code, 0x00AD | 0x200B..=0x200F | 0x202A..=0x202E | 0x2060..=0x206F | 0xFEFF | 0xFFF9..=0xFFFB)
        {
            continue;
        }

        // This is likely the main character
        return Some(ch);
    }

    // If no main character found, return the first character
    segment.chars().next()
}

/// Checks if a grapheme cluster consists entirely of zero-width characters
fn is_zero_width_cluster(segment: &str) -> bool {
    ZERO_WIDTH_CLUSTER_REGEX.is_match(segment)
}

/// Dynamic emoji detection using Unicode properties
/// Checks if a grapheme cluster is an emoji that should have width 2
fn is_rgi_emoji(segment: &str) -> bool {
    let chars: Vec<char> = segment.chars().collect();
    if chars.is_empty() {
        return false;
    }

    // Handle variation selector cases
    if chars.len() >= 2 {
        let base_char = chars[0];
        let vs = chars[1] as u32;

        // VS15 (U+FE0E) forces text presentation - NOT emoji
        if vs == 0xFE0E {
            return false;
        }

        // VS16 (U+FE0F) forces emoji presentation for certain characters
        if vs == 0xFE0F {
            // Check for keycap sequences first (digit/symbol + VS16 + keycap)
            if chars.len() >= 3 && chars[2] as u32 == 0x20E3 {
                let base_code = base_char as u32;
                if matches!(base_code, 0x0030..=0x0039 | 0x002A | 0x0023) {
                    // 0-9, *, #
                    return true;
                }
                // If it has keycap but not valid base, don't treat as emoji
                return false;
            }

            // For keycap base characters (0-9, *, #), VS16 alone doesn't make them emoji
            // They need the full keycap sequence (base + VS16 + U+20E3)
            let base_code = base_char as u32;
            if matches!(base_code, 0x0030..=0x0039 | 0x002A | 0x0023) {
                return false;
            }

            // Check if base character has emoji property or is in specific ranges
            return is_emoji_with_vs16(base_char);
        }
    }

    // Check for keycap sequences without VS16
    if chars.len() >= 2 && chars[1] as u32 == 0x20E3 {
        let base_code = chars[0] as u32;
        if matches!(base_code, 0x0030..=0x0039 | 0x002A | 0x0023) {
            return true;
        }
    }

    // Regional indicators: pairs form flags (width 2), singles are width 1
    let first_char = chars[0] as u32;
    if matches!(first_char, 0x1F1E6..=0x1F1FF) {
        // Only count as emoji if it's a pair
        return chars.len() >= 2 && matches!(chars[1] as u32, 0x1F1E6..=0x1F1FF);
    }

    // Only treat as emoji if it has default emoji presentation
    // Don't use is_emoji_char() as it's too broad - includes text characters that can become emoji with VS16
    for ch in &chars {
        if has_default_emoji_presentation(*ch) {
            return true;
        }
    }

    false
}

/// Check if a character has default emoji presentation (width 2 by default)
fn has_default_emoji_presentation(ch: char) -> bool {
    let code = ch as u32;
    // Only characters in these ranges have default emoji presentation
    // Characters in other ranges (like U+2600-U+26FF) need VS16 to be emoji
    matches!(code,
        0x1F600..=0x1F64F | // Emoticons
        0x1F300..=0x1F5FF | // Misc Symbols and Pictographs
        0x1F680..=0x1F6FF | // Transport and Map Symbols
        0x1F700..=0x1F77F | // Alchemical Symbols
        0x1F780..=0x1F7FF | // Geometric Shapes Extended
        0x1F800..=0x1F8FF | // Supplemental Arrows-C
        0x1F900..=0x1F9FF | // Supplemental Symbols and Pictographs
        0x1FA00..=0x1FA6F | // Chess Symbols
        0x1FA70..=0x1FAFF   // Symbols and Pictographs Extended-A
    )
}

/// Check if a character becomes emoji when combined with VS16
fn is_emoji_with_vs16(ch: char) -> bool {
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

/// Calculates additional width from trailing Halfwidth and Fullwidth Forms
fn trailing_halfwidth_width(segment: &str, ambiguous_as_wide: bool) -> usize {
    let mut extra = 0;
    if segment.len() > 1 {
        // Skip first character, check remaining characters in segment
        for ch in segment.chars().skip(1) {
            // Check if character is in Halfwidth and Fullwidth Forms block (U+FF00-U+FFEF)
            if ('\u{FF00}'..='\u{FFEF}').contains(&ch) {
                extra += east_asian_width((ch as u32, ambiguous_as_wide)).as_usize();
            }
        }
    }
    extra
}

#[cfg(test)]
mod tests;

pub fn string_width<S>(input: S) -> usize
where
    S: StringWidthInput,
{
    input.calculate_width()
}

pub trait StringWidthInput {
    fn calculate_width(&self) -> usize;
}

impl StringWidthInput for &str {
    fn calculate_width(&self) -> usize {
        string_width_with_options(self, StringWidthOptions::default())
    }
}

impl StringWidthInput for (&str, StringWidthOptions) {
    fn calculate_width(&self) -> usize {
        string_width_with_options(self.0, self.1.clone())
    }
}

/// Main function that calculates the display width of a string
fn string_width_with_options(input: &str, options: StringWidthOptions) -> usize {
    if input.is_empty() {
        return 0;
    }

    let ambiguous_is_narrow = options.ambiguous_is_narrow;
    let count_ansi_escape_codes = options.count_ansi;

    let string = if !count_ansi_escape_codes {
        let owned_string = String::from_utf8_lossy(&strip_ansi_escapes::strip(input)).into_owned();
        std::borrow::Cow::Owned(owned_string)
    } else {
        std::borrow::Cow::Borrowed(input)
    };

    if string.is_empty() {
        return 0;
    }

    let mut width = 0;
    let ambiguous_as_wide = !ambiguous_is_narrow;

    for segment in string.graphemes(true) {
        // When counting ANSI codes, don't skip zero-width clusters for control characters
        if !count_ansi_escape_codes && is_zero_width_cluster(segment) {
            continue;
        }

        if is_rgi_emoji(segment) {
            width += 2;
            continue;
        }

        if count_ansi_escape_codes {
            // When counting ANSI, process each character in the segment directly
            for _ch in segment.chars() {
                width += 1; // All characters count as width 1 when counting ANSI
            }
        } else {
            // Find the main character that determines width
            // For prepend characters, we want to find the main character after them
            let main_char = find_main_character(segment);
            if let Some(ch) = main_char {
                let code_point = ch as u32;

                width += east_asian_width((code_point, ambiguous_as_wide)).as_usize();

                width += trailing_halfwidth_width(segment, ambiguous_as_wide);
            }
        }
    }

    width
}
