/// How to treat ambiguous width characters
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AmbiguousWidthTreatment {
    /// Treat ambiguous characters as narrow (width 1)
    Narrow,
    /// Treat ambiguous characters as wide (width 2)
    Wide,
}

impl Default for AmbiguousWidthTreatment {
    fn default() -> Self {
        Self::Narrow
    }
}

#[derive(Debug, Clone, Default)]
pub struct StringWidthOptions {
    pub count_ansi: bool,
    pub ambiguous_width: AmbiguousWidthTreatment,
}

impl StringWidthOptions {
    /// Creates a new builder for StringWidthOptions
    pub fn builder() -> StringWidthOptionsBuilder {
        StringWidthOptionsBuilder::default()
    }
}

/// Builder for StringWidthOptions following the builder pattern
///
/// Provides a fluent API for configuring string width calculation options.
///
/// # Examples
///
/// ```rust
/// use string_width::{StringWidthOptions, AmbiguousWidthTreatment};
///
/// // Basic usage
/// let options = StringWidthOptions::builder()
///     .count_ansi(true)
///     .ambiguous_as_wide()
///     .build();
///
/// // All options
/// let options = StringWidthOptions::builder()
///     .count_ansi(false)
///     .ambiguous_width(AmbiguousWidthTreatment::Narrow)
///     .build();
/// ```
#[derive(Debug, Clone, Default)]
pub struct StringWidthOptionsBuilder {
    count_ansi: bool,
    ambiguous_width: AmbiguousWidthTreatment,
}

impl StringWidthOptionsBuilder {
    /// Creates a new builder with default values
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets whether to count ANSI escape sequences in width calculation
    pub fn count_ansi(mut self, count_ansi: bool) -> Self {
        self.count_ansi = count_ansi;
        self
    }

    /// Sets how ambiguous width characters should be treated
    pub fn ambiguous_width(mut self, ambiguous_width: AmbiguousWidthTreatment) -> Self {
        self.ambiguous_width = ambiguous_width;
        self
    }

    /// Sets ambiguous width characters to be treated as narrow (convenience method)
    pub fn ambiguous_as_narrow(mut self) -> Self {
        self.ambiguous_width = AmbiguousWidthTreatment::Narrow;
        self
    }

    /// Sets ambiguous width characters to be treated as wide (convenience method)
    pub fn ambiguous_as_wide(mut self) -> Self {
        self.ambiguous_width = AmbiguousWidthTreatment::Wide;
        self
    }

    /// Builds the final StringWidthOptions instance
    pub fn build(self) -> StringWidthOptions {
        StringWidthOptions {
            count_ansi: self.count_ansi,
            ambiguous_width: self.ambiguous_width,
        }
    }
}
