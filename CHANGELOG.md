# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed
- Updated documentation to reflect current API including builder pattern
- Enhanced README with comprehensive API overview and architecture section
- Improved code examples to demonstrate builder pattern usage
- Added MSRV (Minimum Supported Rust Version) information

## [0.1.0] - 2024-12-09

### Added

- Initial release of string-width library
- Accurate Unicode string width calculation for terminal applications
- Support for emoji sequences (👨‍👩‍👧‍👦, 🇺🇸, 1️⃣)
- Support for East Asian characters (你好, こんにちは, 안녕하세요)
- Support for combining marks and diacritics (é, ñ, ü)
- Support for zero-width characters (ZWJ, ZWNJ, format characters)
- Configurable ANSI escape sequence handling
- Configurable ambiguous width character treatment
- `string_width()` function for basic usage
- `DisplayWidth` trait for ergonomic API
- `StringWidthOptions` for advanced configuration with builder pattern
- `StringWidthOptionsBuilder` for fluent configuration API
- `AmbiguousWidthTreatment` enum for type-safe configuration
- Comprehensive test suite with 160+ test cases
- Performance optimizations with minimal allocations
- Modular architecture with separate modules for different concerns
- Extensive documentation and examples

### Features

- 🎯 **Accurate**: Implements Unicode Standard recommendations for character width
- 🚀 **Fast**: Optimized for performance with minimal allocations
- 🔧 **Configurable**: Handle ambiguous characters and ANSI codes as needed
- 📦 **Zero-config**: Works out of the box with sensible defaults
- 🧪 **Well-tested**: Comprehensive test suite with 160+ test cases
