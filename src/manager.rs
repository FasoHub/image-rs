//! Image manager, safety limits, fluent transforms, watermarking, and format encoding.

use crate::error::ImageError;
use base64::{engine::general_purpose::STANDARD, Engine as _};
use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, GenericImageView, ImageFormat, ImageReader, RgbaImage};
use std::fs::File;
use std::io::{Cursor, Read};
use std::path::Path;

/// RGBA color tuple `[R, G, B, A]`.
pub type Rgba = [u8; 4];

/// Supported image encoding formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// Portable Network Graphics.
    Png,
    /// Joint Photographic Experts Group.
    Jpeg,
    /// Graphics Interchange Format.
    Gif,
    /// Modern WebP format (pure-Rust encoder/decoder).
    WebP,
}

impl Format {
    /// Returns the MIME content type for this format.
    #[must_use]
    pub const fn media_type(self) -> &'static str {
        match self {
            Self::Png => "image/png",
            Self::Jpeg => "image/jpeg",
            Self::Gif => "image/gif",
            Self::WebP => "image/webp",
        }
    }

    fn from_image_format(fmt: ImageFormat) -> Option<Self> {
        match fmt {
            ImageFormat::Png => Some(Self::Png),
            ImageFormat::Jpeg => Some(Self::Jpeg),
            ImageFormat::Gif => Some(Self::Gif),
            ImageFormat::WebP => Some(Self::WebP),
            _ => None,
        }
    }
}

/// Anchor placement positions for watermarking / overlays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Position {
    /// Top-left corner.
    TopLeft,
    /// Top center.
    Top,
    /// Top-right corner.
    TopRight,
    /// Middle left.
    Left,
    /// Dead center.
    Center,
    /// Middle right.
    Right,
    /// Bottom-left corner.
    BottomLeft,
    /// Bottom center.
    Bottom,
    /// Bottom-right corner.
    BottomRight,
}

/// Safety limits protecting against decompression bombs and OOM attacks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// Maximum allowed compressed input bytes.
    pub max_bytes: u64,
    /// Maximum allowed image width in pixels.
    pub max_width: u32,
    /// Maximum allowed image height in pixels.
    pub max_height: u32,
    /// Maximum allowed pixel count (`width * height`).
    pub max_pixels: u64,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_bytes: 25 * 1024 * 1024,
            max_width: 10_000,
            max_height: 10_000,
            max_pixels: 40_000_000,
        }
    }
}

impl Limits {
    /// Validates `(width, height)` against configured bounds.
    pub fn validate_dimensions(self, width: u32, height: u32) -> Result<(), ImageError> {
        if width == 0 || height == 0 {
            return Err(ImageError::InvalidInput(
                "width and height must be positive".to_string(),
            ));
        }
        if self.max_width > 0 && width > self.max_width {
            return Err(ImageError::LimitExceeded(format!(
                "width {width} exceeds max {}",
                self.max_width
            )));
        }
        if self.max_height > 0 && height > self.max_height {
            return Err(ImageError::LimitExceeded(format!(
                "height {height} exceeds max {}",
                self.max_height
            )));
        }
        let pixels = u64::from(width) * u64::from(height);
        if self.max_pixels > 0 && pixels > self.max_pixels {
            return Err(ImageError::LimitExceeded(format!(
                "pixel count {pixels} exceeds max {}",
                self.max_pixels
            )));
        }
        Ok(())
    }

    fn to_decoder_limits(self) -> image::Limits {
        let mut lim = image::Limits::default();
        if self.max_width > 0 {
            lim.max_image_width = Some(self.max_width);
        }
        if self.max_height > 0 {
            lim.max_image_height = Some(self.max_height);
        }
        if self.max_pixels > 0 {
            lim.max_alloc = Some(self.max_pixels.saturating_mul(4).saturating_add(1 << 20));
        }
        lim
    }
}

/// Decodes and constructs images while enforcing [`Limits`].
#[derive(Debug, Clone, Default)]
pub struct ImageManager {
    limits: Limits,
}

impl ImageManager {
    /// Creates an `ImageManager` with explicit safety limits.
    #[must_use]
    pub const fn new(limits: Limits) -> Self {
        Self { limits }
    }

    /// Returns the manager's configured safety limits.
    #[must_use]
    pub const fn limits(&self) -> Limits {
        self.limits
    }

    /// Creates a blank RGBA canvas filled with `bg`.
    pub fn create(&self, width: u32, height: u32, bg: Rgba) -> Result<Image, ImageError> {
        self.limits.validate_dimensions(width, height)?;
        let buf = RgbaImage::from_pixel(width, height, image::Rgba(bg));
        Ok(Image {
            inner: DynamicImage::ImageRgba8(buf),
            format: Format::Png,
            limits: self.limits,
        })
    }

    /// Safely decodes an image from bytes, inspecting header dimensions before full decode.
    pub fn read(&self, data: &[u8]) -> Result<Image, ImageError> {
        if data.is_empty() {
            return Err(ImageError::InvalidInput("empty image data".to_string()));
        }
        if self.limits.max_bytes > 0 && data.len() as u64 > self.limits.max_bytes {
            return Err(ImageError::LimitExceeded(format!(
                "input size {} exceeds max {} bytes",
                data.len(),
                self.limits.max_bytes
            )));
        }

        let probe = ImageReader::new(Cursor::new(data))
            .with_guessed_format()
            .map_err(|e| ImageError::UnsupportedFormat(e.to_string()))?;
        let guessed_fmt = probe
            .format()
            .and_then(Format::from_image_format)
            .ok_or_else(|| ImageError::UnsupportedFormat("unrecognized format".to_string()))?;
        let (w, h) = probe
            .into_dimensions()
            .map_err(|e| ImageError::UnsupportedFormat(e.to_string()))?;
        self.limits.validate_dimensions(w, h)?;

        let mut reader = ImageReader::new(Cursor::new(data))
            .with_guessed_format()
            .map_err(|e| ImageError::UnsupportedFormat(e.to_string()))?;
        reader.limits(self.limits.to_decoder_limits());

        let decoded = reader
            .decode()
            .map_err(|e| ImageError::UnsupportedFormat(e.to_string()))?;

        Ok(Image {
            inner: DynamicImage::ImageRgba8(decoded.to_rgba8()),
            format: guessed_fmt,
            limits: self.limits,
        })
    }

    /// Safely reads up to `max_bytes + 1` bytes from `reader` and decodes the image.
    pub fn read_reader<R: Read>(&self, reader: R) -> Result<Image, ImageError> {
        let cap = if self.limits.max_bytes > 0 {
            self.limits.max_bytes
        } else {
            Limits::default().max_bytes
        };
        let mut buf = Vec::new();
        reader.take(cap + 1).read_to_end(&mut buf)?;
        if buf.len() as u64 > cap {
            return Err(ImageError::LimitExceeded(format!(
                "input stream exceeds max {cap} bytes"
            )));
        }
        self.read(&buf)
    }

    /// Opens and decodes an image file with bounded reading.
    pub fn read_file(&self, path: impl AsRef<Path>) -> Result<Image, ImageError> {
        let file = File::open(path)?;
        self.read_reader(file)
    }
}

/// Encoded image bytes together with format and MIME metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncodedImage {
    /// Raw encoded bytes.
    pub data: Vec<u8>,
    /// Output format.
    pub format: Format,
    /// MIME media type string.
    pub media_type: &'static str,
}

impl EncodedImage {
    /// Formats the encoded bytes as a base64 data URI (`data:image/...;base64,...`).
    #[must_use]
    pub fn to_data_uri(&self) -> String {
        format!(
            "data:{};base64,{}",
            self.media_type,
            STANDARD.encode(&self.data)
        )
    }
}

/// Mutable image supporting fluent transformations and encoding.
#[derive(Debug, Clone)]
pub struct Image {
    inner: DynamicImage,
    format: Format,
    limits: Limits,
}

impl Image {
    /// Returns image width in pixels.
    #[must_use]
    pub fn width(&self) -> u32 {
        self.inner.width()
    }

    /// Returns image height in pixels.
    #[must_use]
    pub fn height(&self) -> u32 {
        self.inner.height()
    }

    /// Returns original or last encoded format.
    #[must_use]
    pub const fn format(&self) -> Format {
        self.format
    }

    /// Returns the `[R, G, B, A]` pixel value at `(x, y)`.
    #[must_use]
    pub fn color_at(&self, x: u32, y: u32) -> Rgba {
        self.inner.get_pixel(x, y).0
    }

    /// Resizes to exact `(width, height)`.
    pub fn resize(mut self, width: u32, height: u32) -> Result<Self, ImageError> {
        self.limits.validate_dimensions(width, height)?;
        if width != self.width() || height != self.height() {
            self.inner = self.inner.resize_exact(width, height, FilterType::Triangle);
        }
        Ok(self)
    }

    /// Proportionally scales to fit `(width, height)`. Either dimension may be `None`.
    pub fn scale(self, width: Option<u32>, height: Option<u32>) -> Result<Self, ImageError> {
        let (target_w, target_h) = compute_aspect_size(self.width(), self.height(), width, height)?;
        self.resize(target_w, target_h)
    }

    /// Proportionally scales down only when exceeding `(width, height)`; never upscales.
    pub fn scale_down(self, width: Option<u32>, height: Option<u32>) -> Result<Self, ImageError> {
        let (target_w, target_h) = compute_aspect_size(self.width(), self.height(), width, height)?;
        if target_w >= self.width() && target_h >= self.height() {
            return Ok(self);
        }
        self.resize(target_w, target_h)
    }

    /// Scales and center-crops to fill `(width, height)` without distortion.
    pub fn cover(self, width: u32, height: u32) -> Result<Self, ImageError> {
        self.limits.validate_dimensions(width, height)?;
        let scale_x = f64::from(width) / f64::from(self.width());
        let scale_y = f64::from(height) / f64::from(self.height());
        let factor = scale_x.max(scale_y);

        let scaled_w = width.max((f64::from(self.width()) * factor).round() as u32);
        let scaled_h = height.max((f64::from(self.height()) * factor).round() as u32);
        let resized = self.resize(scaled_w, scaled_h)?;

        let off_x = (scaled_w - width) / 2;
        let off_y = (scaled_h - height) / 2;
        resized.crop(off_x, off_y, width, height)
    }

    /// Proportionally fits inside `(width, height)` and pads with `bg` letterbox color.
    pub fn contain(self, width: u32, height: u32, bg: Rgba) -> Result<Self, ImageError> {
        self.limits.validate_dimensions(width, height)?;
        let fitted = self.scale(Some(width), Some(height))?;
        let mut canvas = RgbaImage::from_pixel(width, height, image::Rgba(bg));
        let off_x = (width - fitted.width()) / 2;
        let off_y = (height - fitted.height()) / 2;
        let src = fitted.inner.to_rgba8();
        image::imageops::overlay(&mut canvas, &src, i64::from(off_x), i64::from(off_y));
        Ok(Self {
            inner: DynamicImage::ImageRgba8(canvas),
            format: fitted.format,
            limits: fitted.limits,
        })
    }

    /// Extracts sub-rectangle `(x, y, width, height)` with strict bounds checking.
    pub fn crop(mut self, x: u32, y: u32, width: u32, height: u32) -> Result<Self, ImageError> {
        if width == 0 || height == 0 {
            return Err(ImageError::InvalidInput(
                "crop dimensions must be positive".to_string(),
            ));
        }
        if x.saturating_add(width) > self.width() || y.saturating_add(height) > self.height() {
            return Err(ImageError::OutOfBounds(format!(
                "crop ({x},{y},{width}x{height}) exceeds image ({}x{})",
                self.width(),
                self.height()
            )));
        }
        self.inner = self.inner.crop_imm(x, y, width, height);
        Ok(self)
    }

    /// Rotates 90 degrees clockwise.
    #[must_use]
    pub fn rotate90(mut self) -> Self {
        self.inner = self.inner.rotate90();
        self
    }

    /// Rotates 180 degrees.
    #[must_use]
    pub fn rotate180(mut self) -> Self {
        self.inner = self.inner.rotate180();
        self
    }

    /// Rotates 270 degrees clockwise (90 degrees counter-clockwise).
    #[must_use]
    pub fn rotate270(mut self) -> Self {
        self.inner = self.inner.rotate270();
        self
    }

    /// Mirrors horizontally (left-to-right).
    #[must_use]
    pub fn flip_horizontal(mut self) -> Self {
        self.inner = self.inner.fliph();
        self
    }

    /// Mirrors vertically (top-to-bottom).
    #[must_use]
    pub fn flip_vertical(mut self) -> Self {
        self.inner = self.inner.flipv();
        self
    }

    /// Converts the image to grayscale while preserving RGBA pixel layout.
    #[must_use]
    pub fn grayscale(mut self) -> Self {
        self.inner = DynamicImage::ImageRgba8(self.inner.grayscale().to_rgba8());
        self
    }

    /// Inverts RGB channels while preserving alpha.
    #[must_use]
    pub fn invert(mut self) -> Self {
        self.inner.invert();
        self
    }

    /// Adjusts brightness by `delta` (`-100..=100`).
    #[must_use]
    pub fn brightness(mut self, delta: i32) -> Self {
        let clamped = delta.clamp(-100, 100);
        let shift = (f64::from(clamped) * 2.55).round() as i32;
        self.inner = self.inner.brighten(shift);
        self
    }

    /// Applies a Gaussian blur with standard deviation `sigma` (clamped to `0.0..=32.0`).
    #[must_use]
    pub fn blur(mut self, sigma: f32) -> Self {
        if sigma > 0.0 {
            self.inner = self.inner.blur(sigma.min(32.0));
        }
        self
    }

    /// Composites `overlay` (watermark/logo) onto this image at `position` with `opacity` (`0.0..=1.0`).
    #[must_use]
    pub fn place(
        mut self,
        overlay: &Self,
        position: Position,
        offset_x: i32,
        offset_y: i32,
        opacity: f32,
    ) -> Self {
        let op = f64::from(opacity.clamp(0.0, 1.0));
        let mut base = self.inner.to_rgba8();
        let src = overlay.inner.to_rgba8();
        let (bw, bh) = (base.width() as i32, base.height() as i32);
        let (ow, oh) = (src.width() as i32, src.height() as i32);
        let (base_x, base_y) = anchor_origin(bw, bh, ow, oh, position, offset_x, offset_y);

        for oy in 0..oh {
            let dy = base_y + oy;
            if dy < 0 || dy >= bh {
                continue;
            }
            for ox in 0..ow {
                let dx = base_x + ox;
                if dx < 0 || dx >= bw {
                    continue;
                }
                let sp = src.get_pixel(ox as u32, oy as u32).0;
                let sa = (f64::from(sp[3]) / 255.0) * op;
                if sa <= 0.0 {
                    continue;
                }
                let dp = base.get_pixel(dx as u32, dy as u32).0;
                let da = f64::from(dp[3]) / 255.0;
                let out_a = sa + da * (1.0 - sa);
                if out_a <= 0.0 {
                    continue;
                }
                let blend = |sc: u8, dc: u8| -> u8 {
                    let v = (f64::from(sc) * sa + f64::from(dc) * da * (1.0 - sa)) / out_a;
                    v.round().clamp(0.0, 255.0) as u8
                };
                base.put_pixel(
                    dx as u32,
                    dy as u32,
                    image::Rgba([
                        blend(sp[0], dp[0]),
                        blend(sp[1], dp[1]),
                        blend(sp[2], dp[2]),
                        (out_a * 255.0).round().clamp(0.0, 255.0) as u8,
                    ]),
                );
            }
        }
        self.inner = DynamicImage::ImageRgba8(base);
        self
    }

    /// Encodes the image to `format` (`quality` 1..=100 applies to JPEG, defaults to 85).
    pub fn encode(&mut self, format: Format, quality: u8) -> Result<EncodedImage, ImageError> {
        let mut buf = Vec::new();
        match format {
            Format::Png => {
                self.inner
                    .write_to(&mut Cursor::new(&mut buf), ImageFormat::Png)
                    .map_err(|e| ImageError::Encode(e.to_string()))?;
            }
            Format::Jpeg => {
                let q = if quality == 0 { 85 } else { quality.min(100) };
                let rgb = self.inner.to_rgb8();
                let mut encoder = JpegEncoder::new_with_quality(&mut buf, q);
                encoder
                    .encode_image(&rgb)
                    .map_err(|e| ImageError::Encode(e.to_string()))?;
            }
            Format::Gif => {
                self.inner
                    .write_to(&mut Cursor::new(&mut buf), ImageFormat::Gif)
                    .map_err(|e| ImageError::Encode(e.to_string()))?;
            }
            Format::WebP => {
                self.inner
                    .write_to(&mut Cursor::new(&mut buf), ImageFormat::WebP)
                    .map_err(|e| ImageError::Encode(e.to_string()))?;
            }
        }
        self.format = format;
        Ok(EncodedImage {
            data: buf,
            format,
            media_type: format.media_type(),
        })
    }
}

fn compute_aspect_size(
    src_w: u32,
    src_h: u32,
    width: Option<u32>,
    height: Option<u32>,
) -> Result<(u32, u32), ImageError> {
    match (width.filter(|&w| w > 0), height.filter(|&h| h > 0)) {
        (Some(w), None) => {
            let h = (f64::from(src_h) * f64::from(w) / f64::from(src_w))
                .round()
                .max(1.0) as u32;
            Ok((w, h))
        }
        (None, Some(h)) => {
            let w = (f64::from(src_w) * f64::from(h) / f64::from(src_h))
                .round()
                .max(1.0) as u32;
            Ok((w, h))
        }
        (Some(w), Some(h)) => {
            let ratio = (f64::from(w) / f64::from(src_w)).min(f64::from(h) / f64::from(src_h));
            let tw = (f64::from(src_w) * ratio).round().max(1.0) as u32;
            let th = (f64::from(src_h) * ratio).round().max(1.0) as u32;
            Ok((tw, th))
        }
        (None, None) => Err(ImageError::InvalidInput(
            "at least one of width or height must be positive".to_string(),
        )),
    }
}

const fn anchor_origin(
    bw: i32,
    bh: i32,
    ow: i32,
    oh: i32,
    pos: Position,
    off_x: i32,
    off_y: i32,
) -> (i32, i32) {
    match pos {
        Position::TopLeft => (off_x, off_y),
        Position::Top => ((bw - ow) / 2 + off_x, off_y),
        Position::TopRight => (bw - ow - off_x, off_y),
        Position::Left => (off_x, (bh - oh) / 2 + off_y),
        Position::Center => ((bw - ow) / 2 + off_x, (bh - oh) / 2 + off_y),
        Position::Right => (bw - ow - off_x, (bh - oh) / 2 + off_y),
        Position::BottomLeft => (off_x, bh - oh - off_y),
        Position::Bottom => ((bw - ow) / 2 + off_x, bh - oh - off_y),
        Position::BottomRight => (bw - ow - off_x, bh - oh - off_y),
    }
}
