//! FasoHub Laravel Rust port of `intervention/image`.
//!
//! Provides decompression-bomb protected image decoding, fluent resizing/cropping/geometry/
//! filtering/watermarking transforms, and pure-Rust PNG, JPEG, GIF, and WebP encoding.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod error;
pub mod manager;

pub use error::ImageError;
pub use manager::{EncodedImage, Format, Image, ImageManager, Limits, Position, Rgba};

/// Current crate version.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Metadata describing this FasoHub package and its Laravel PHP reference.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageInfo {
    /// Crate name on crates.io.
    pub name: &'static str,
    /// Current semantic version.
    pub version: &'static str,
    /// Original Laravel PHP package being ported.
    pub php_reference: &'static str,
    /// Target Laravel runtime.
    pub target: &'static str,
}

/// Returns static metadata for `fasohub-image`.
#[must_use]
pub const fn info() -> PackageInfo {
    PackageInfo {
        name: "fasohub-image",
        version: VERSION,
        php_reference: "intervention/image",
        target: "laravel-rust",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_expected_package_metadata() {
        let meta = info();
        assert_eq!(meta.name, "fasohub-image");
        assert_eq!(meta.php_reference, "intervention/image");
        assert_eq!(meta.target, "laravel-rust");
        assert_eq!(meta.version, VERSION);
    }
}
