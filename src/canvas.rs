use std::path::Path;

use image::{DynamicImage, ImageBuffer, Rgba, RgbaImage};

use crate::error::PainterError;

// ---------------------------------------------------------------------------
// Color
// ---------------------------------------------------------------------------

/// An RGBA color value (8 bits per channel).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const WHITE: Self = Self::new(255, 255, 255, 255);
    pub const BLACK: Self = Self::new(0, 0, 0, 255);
    pub const TRANSPARENT: Self = Self::new(0, 0, 0, 0);

    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }
}

impl From<Rgba<u8>> for Color {
    fn from(px: Rgba<u8>) -> Self {
        Self {
            r: px[0],
            g: px[1],
            b: px[2],
            a: px[3],
        }
    }
}

impl From<Color> for Rgba<u8> {
    fn from(c: Color) -> Self {
        Rgba([c.r, c.g, c.b, c.a])
    }
}

// ---------------------------------------------------------------------------
// Canvas
// ---------------------------------------------------------------------------

/// A pixel-art canvas holding an RGBA pixel buffer.
///
/// Pixels are stored in row-major order with 4 bytes per pixel (RGBA).
/// The buffer length is always `width * height * 4`.
///
/// # Future extensibility
/// - The flat `Vec<u8>` allows easy snapshotting for undo/redo.
/// - Width/height are `u32` to support any practical resolution.
/// - Additional metadata (e.g. palette mode flag) can be added later
///   without breaking the pixel storage.
#[derive(Debug, Clone)]
pub struct Canvas {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
}

impl Canvas {
    // ------------------------------------------------------------------
    // Construction
    // ------------------------------------------------------------------

    /// Create a new canvas filled with `fill_color`.
    pub fn new(width: u32, height: u32, fill_color: Color) -> Result<Self, PainterError> {
        if width == 0 || height == 0 {
            return Err(PainterError::InvalidDimensions { width, height });
        }
        let len = (width as usize) * (height as usize) * 4;
        let mut pixels = Vec::with_capacity(len);
        for _ in 0..(width as usize * height as usize) {
            pixels.extend_from_slice(&[fill_color.r, fill_color.g, fill_color.b, fill_color.a]);
        }
        Ok(Self {
            width,
            height,
            pixels,
        })
    }

    /// Load a canvas from a PNG file.
    pub fn from_png(path: &Path) -> Result<Self, PainterError> {
        let img: DynamicImage = image::open(path)?;
        let rgba: RgbaImage = img.into_rgba8();
        let (width, height) = rgba.dimensions();
        Ok(Self {
            width,
            height,
            pixels: rgba.into_raw(),
        })
    }

    /// Save the canvas to a PNG file.
    pub fn save_png(&self, path: &Path) -> Result<(), PainterError> {
        let buf: ImageBuffer<Rgba<u8>, Vec<u8>> =
            ImageBuffer::from_raw(self.width, self.height, self.pixels.clone())
                .ok_or_else(|| PainterError::Other("Failed to create image buffer".into()))?;
        buf.save(path)?;
        Ok(())
    }

    // ------------------------------------------------------------------
    // Pixel access
    // ------------------------------------------------------------------

    /// Get the color at pixel `(x, y)`.
    pub fn get_pixel(&self, x: u32, y: u32) -> Result<Color, PainterError> {
        let idx = self.pixel_index(x, y)?;
        Ok(Color {
            r: self.pixels[idx],
            g: self.pixels[idx + 1],
            b: self.pixels[idx + 2],
            a: self.pixels[idx + 3],
        })
    }

    /// Set the color at pixel `(x, y)`.
    pub fn set_pixel(&mut self, x: u32, y: u32, color: Color) -> Result<(), PainterError> {
        let idx = self.pixel_index(x, y)?;
        self.pixels[idx] = color.r;
        self.pixels[idx + 1] = color.g;
        self.pixels[idx + 2] = color.b;
        self.pixels[idx + 3] = color.a;
        Ok(())
    }

    /// Fill the entire canvas with a single color.
    pub fn fill_all(&mut self, color: Color) {
        for chunk in self.pixels.chunks_exact_mut(4) {
            chunk[0] = color.r;
            chunk[1] = color.g;
            chunk[2] = color.b;
            chunk[3] = color.a;
        }
    }

    // ------------------------------------------------------------------
    // Accessors
    // ------------------------------------------------------------------

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    /// Raw access to the pixel buffer (RGBA, row-major).
    /// Useful for snapshotting in history.
    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    /// Number of pixels.
    pub fn pixel_count(&self) -> usize {
        (self.width as usize) * (self.height as usize)
    }

    // ------------------------------------------------------------------
    // Snapshot support
    // ------------------------------------------------------------------

    /// Create a lightweight snapshot of the current canvas state.
    /// The returned `CanvasSnapshot` can be used to restore the canvas later.
    pub fn snapshot(&self) -> CanvasSnapshot {
        CanvasSnapshot {
            width: self.width,
            height: self.height,
            pixels: self.pixels.clone(),
        }
    }

    /// Restore canvas state from a snapshot.
    pub fn restore(&mut self, snap: &CanvasSnapshot) {
        self.width = snap.width;
        self.height = snap.height;
        self.pixels = snap.pixels.clone();
    }

    // ------------------------------------------------------------------
    // Internal helpers
    // ------------------------------------------------------------------

    fn pixel_index(&self, x: u32, y: u32) -> Result<usize, PainterError> {
        if x >= self.width || y >= self.height {
            return Err(PainterError::OutOfBounds {
                x,
                y,
                w: self.width,
                h: self.height,
            });
        }
        Ok(((y as usize) * (self.width as usize) + (x as usize)) * 4)
    }
}

// ---------------------------------------------------------------------------
// CanvasSnapshot
// ---------------------------------------------------------------------------

/// A serialisable snapshot of a canvas, used for undo/redo history.
#[derive(Debug, Clone)]
pub struct CanvasSnapshot {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_canvas() {
        let c = Canvas::new(10, 10, Color::TRANSPARENT).unwrap();
        assert_eq!(c.width(), 10);
        assert_eq!(c.height(), 10);
        assert_eq!(c.pixels().len(), 10 * 10 * 4);
    }

    #[test]
    fn test_create_zero_dimensions() {
        assert!(Canvas::new(0, 10, Color::WHITE).is_err());
        assert!(Canvas::new(10, 0, Color::WHITE).is_err());
    }

    #[test]
    fn test_set_get_pixel() {
        let mut c = Canvas::new(3, 3, Color::BLACK).unwrap();
        let color = Color::new(255, 128, 64, 255);
        c.set_pixel(1, 1, color).unwrap();
        assert_eq!(c.get_pixel(1, 1).unwrap(), color);
        // unchanged pixel
        assert_eq!(c.get_pixel(0, 0).unwrap(), Color::BLACK);
    }

    #[test]
    fn test_out_of_bounds() {
        let mut c = Canvas::new(5, 5, Color::BLACK).unwrap();
        assert!(c.set_pixel(5, 0, Color::WHITE).is_err());
        assert!(c.set_pixel(0, 5, Color::WHITE).is_err());
        assert!(c.get_pixel(10, 10).is_err());
    }

    #[test]
    fn test_fill_all() {
        let mut c = Canvas::new(4, 4, Color::BLACK).unwrap();
        c.fill_all(Color::WHITE);
        for y in 0..4 {
            for x in 0..4 {
                assert_eq!(c.get_pixel(x, y).unwrap(), Color::WHITE);
            }
        }
    }

    #[test]
    fn test_snapshot_roundtrip() {
        let mut c = Canvas::new(2, 2, Color::BLACK).unwrap();
        c.set_pixel(0, 0, Color::new(10, 20, 30, 40)).unwrap();

        let snap = c.snapshot();
        // modify
        c.fill_all(Color::WHITE);
        // restore
        c.restore(&snap);

        assert_eq!(c.get_pixel(0, 0).unwrap(), Color::new(10, 20, 30, 40));
        assert_eq!(c.get_pixel(1, 1).unwrap(), Color::BLACK);
    }

    #[test]
    fn test_png_roundtrip() {
        let original = Canvas::new(4, 4, Color::TRANSPARENT).unwrap();
        let mut dir = std::env::temp_dir();
        dir.push("endless_painter_test_png_roundtrip.png");

        original.save_png(&dir).unwrap();
        let loaded = Canvas::from_png(&dir).unwrap();
        std::fs::remove_file(&dir).ok();

        assert_eq!(loaded.width(), original.width());
        assert_eq!(loaded.height(), original.height());
        for y in 0..4 {
            for x in 0..4 {
                assert_eq!(
                    loaded.get_pixel(x, y).unwrap(),
                    original.get_pixel(x, y).unwrap()
                );
            }
        }
    }
}
