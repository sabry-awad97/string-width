/// Main width calculation logic
///
/// This module contains the core string width calculation functionality,
/// bringing together emoji detection, character classification, and
/// East Asian width handling.
use east_asian_width::east_asian_width;
use regex::Regex;
use std::sync::OnceLock;
use unicode_segmentation::UnicodeSegmentation;

use crate::character_classification::{find_main_character_optimized, is_halfwidth_fullwidth};
use crate::emoji::is_rgi_emoji;
use crate::options::{AmbiguousWidthTreatment, StringWidthOptions};

/// Improved regex for zero-width and non-printing characters with error handling
static ZERO_WIDTH_CLUSTER_REGEX: OnceLock<Result<Regex, regex::Error>> = OnceLock::new();

fn get_zero_width_regex() -> &'static Result<Regex, regex::Error> {
    ZERO_WIDTH_CLUSTER_REGEX.get_or_init(|| {
        Regex::new(
            r"^[\u{0000}-\u{001F}\u{007F}-\u{009F}\u{00AD}\u{0300}-\u{036F}\u{200B}-\u{200F}\u{202A}-\u{202E}\u{2060}-\u{206F}\u{FE00}-\u{FE0F}\u{FE20}-\u{FE2F}\u{FEFF}\u{FFF9}-\u{FFFB}\u{E0000}-\u{E007F}]+$",
        )
    })
}

/// Checks if a grapheme cluster consists entirely of zero-width characters
///
/// Uses a compiled regex with graceful error handling to avoid panics.
fn is_zero_width_cluster(segment: &str) -> bool {
    get_zero_width_regex()
        .as_ref()
        .map(|regex| regex.is_match(segment))
        .unwrap_or(false) // Fallback to conservative behavior
}

/// Calculates additional width from trailing Halfwidth and Fullwidth Forms
///
/// This function processes characters after the first character in a grapheme
/// cluster to account for additional width from combining characters in the
/// Halfwidth and Fullwidth Forms block.
fn trailing_halfwidth_width(segment: &str, ambiguous_as_wide: bool) -> usize {
    let mut extra = 0;
    if segment.len() > 1 {
        // Skip first character, check remaining characters in segment
        for ch in segment.chars().skip(1) {
            if is_halfwidth_fullwidth(ch) {
                extra += east_asian_width((ch as u32, ambiguous_as_wide)).as_usize();
            }
        }
    }
    extra
}

/// Main function that calculates the display width of a string
///
/// This is the core width calculation function that processes a string
/// grapheme by grapheme, handling:
/// - ANSI escape sequences (optionally)
/// - Zero-width character clusters
/// - Emoji sequences
/// - East Asian character widths
/// - Combining characters and modifiers
pub fn string_width_with_options(input: &str, options: StringWidthOptions) -> usize {
    if input.is_empty() {
        return 0;
    }

    let ambiguous_as_wide = options.ambiguous_width == AmbiguousWidthTreatment::Wide;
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
            // When counting ANSI, still respect East Asian width for visible characters
            // but count control characters as width 1
            for ch in segment.chars() {
                let code_point = ch as u32;
                if code_point < 0x20 || (0x7F..=0x9F).contains(&code_point) {
                    // Control characters count as width 1
                    width += 1;
                } else {
                    // Visible characters use East Asian width rules
                    width += east_asian_width((code_point, ambiguous_as_wide)).as_usize();
                }
            }
        } else {
            // Find the main character that determines width using optimized function
            let main_char_info = find_main_character_optimized(segment);
            if let Some(info) = main_char_info {
                width += east_asian_width((info.code_point, ambiguous_as_wide)).as_usize();
                width += trailing_halfwidth_width(segment, ambiguous_as_wide);
            }
        }
    }

    width
}

/// Trait for types that can have their display width calculated
///
/// This trait provides a clean API for calculating string width
/// with better naming than the original StringWidthInput.
pub trait DisplayWidth {
    /// Calculate the display width using default options
    fn display_width(&self) -> usize;

    /// Calculate the display width with custom options
    fn display_width_with_options(&self, options: StringWidthOptions) -> usize;
}

impl DisplayWidth for str {
    fn display_width(&self) -> usize {
        string_width_with_options(self, StringWidthOptions::default())
    }

    fn display_width_with_options(&self, options: StringWidthOptions) -> usize {
        string_width_with_options(self, options)
    }
}

impl DisplayWidth for String {
    fn display_width(&self) -> usize {
        self.as_str().display_width()
    }

    fn display_width_with_options(&self, options: StringWidthOptions) -> usize {
        self.as_str().display_width_with_options(options)
    }
}

/// Legacy trait for backward compatibility
///
/// This maintains the original API while the new DisplayWidth trait
/// provides a cleaner interface.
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

/// Main public function for calculating string width
///
/// This function maintains backward compatibility with the original API
/// while internally using the improved implementation.
pub fn string_width<S>(input: S) -> usize
where
    S: StringWidthInput,
{
    input.calculate_width()
}
