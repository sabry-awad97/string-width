#[derive(Debug, Clone)]
pub struct StringWidthOptions {
    pub count_ansi: bool,
    pub ambiguous_is_narrow: bool,
}

impl Default for StringWidthOptions {
    fn default() -> Self {
        Self {
            count_ansi: false,
            ambiguous_is_narrow: true,
        }
    }
}

impl StringWidthOptions {
    /// Creates a new builder for StringWidthOptions
    pub fn builder() -> StringWidthOptionsBuilder {
        StringWidthOptionsBuilder::default()
    }
}

/// Builder for StringWidthOptions following the builder pattern
#[derive(Debug, Clone, Default)]
pub struct StringWidthOptionsBuilder {
    count_ansi: bool,
    ambiguous_is_narrow: bool,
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

    /// Sets whether ambiguous width characters should be treated as narrow
    pub fn ambiguous_is_narrow(mut self, ambiguous_is_narrow: bool) -> Self {
        self.ambiguous_is_narrow = ambiguous_is_narrow;
        self
    }

    /// Builds the final StringWidthOptions instance
    pub fn build(self) -> StringWidthOptions {
        StringWidthOptions {
            count_ansi: self.count_ansi,
            ambiguous_is_narrow: self.ambiguous_is_narrow,
        }
    }
}
