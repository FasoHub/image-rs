//! Error types returned by `fasohub-image`.

use thiserror::Error;

/// Errors returned by image decoding, transformation, and encoding operations.
#[derive(Debug, Error)]
pub enum ImageError {
    /// Caller supplied invalid parameters.
    #[error("image: invalid input: {0}")]
    InvalidInput(String),

    /// Image format is unsupported or corrupted.
    #[error("image: unsupported or invalid image format: {0}")]
    UnsupportedFormat(String),

    /// Input size, dimensions, or pixel count exceeded configured safety limits.
    #[error("image: safety limit exceeded: {0}")]
    LimitExceeded(String),

    /// Crop rectangle falls outside the image boundaries.
    #[error("image: crop region out of bounds: {0}")]
    OutOfBounds(String),

    /// I/O error while reading a file or stream.
    #[error("image: I/O error: {0}")]
    Io(#[from] std::io::Error),

    /// Underlying encoder error.
    #[error("image: encode error: {0}")]
    Encode(String),
}
