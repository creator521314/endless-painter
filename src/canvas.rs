use std::collections::VecDeque;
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
    // Drawing primitives (Milestone 2)
    // ------------------------------------------------------------------

    /// Flood-fill (4-connected) starting from `(x, y)`, replacing contiguous
    /// pixels of the same color with `fill_color`.
    ///
    /// Returns the number of pixels filled (0 if target == fill_color).
    pub fn flood_fill(&mut self, x: u32, y: u32, fill_color: Color) -> Result<usize, PainterError> {
        let target = self.get_pixel(x, y)?;
        if target == fill_color {
            return Ok(0);
        }

        let w = self.width as u32;
        let h = self.height as u32;
        let mut queue = VecDeque::new();
        let mut filled = 0usize;

        queue.push_back((x, y));
        self.set_pixel(x, y, fill_color)?;
        filled += 1;

        while let Some((cx, cy)) = queue.pop_front() {
            for (nx, ny) in [(cx.wrapping_sub(1), cy),
                              (cx + 1, cy),
                              (cx, cy.wrapping_sub(1)),
                              (cx, cy + 1)] {
                if nx < w && ny < h {
                    let idx = self.pixel_index(nx, ny)?;
                    if self.pixels[idx] == target.r
                        && self.pixels[idx + 1] == target.g
                        && self.pixels[idx + 2] == target.b
                        && self.pixels[idx + 3] == target.a
                    {
                        self.pixels[idx] = fill_color.r;
                        self.pixels[idx + 1] = fill_color.g;
                        self.pixels[idx + 2] = fill_color.b;
                        self.pixels[idx + 3] = fill_color.a;
                        filled += 1;
                        queue.push_back((nx, ny));
                    }
                }
            }
        }
        Ok(filled)
    }

    /// Draw a line from `(x1, y1)` to `(x2, y2)` using Bresenham's algorithm.
    /// Returns the number of pixels drawn.
    pub fn draw_line(
        &mut self,
        x1: u32, y1: u32,
        x2: u32, y2: u32,
        color: Color,
    ) -> Result<usize, PainterError> {
        // Validate endpoints
        self.pixel_index(x1, y1)?;
        self.pixel_index(x2, y2)?;

        let mut x = x1 as i32;
        let mut y = y1 as i32;
        let dx = (x2 as i32 - x1 as i32).abs();
        let dy = -(y2 as i32 - y1 as i32).abs();
        let sx = if x1 < x2 { 1i32 } else { -1i32 };
        let sy = if y1 < y2 { 1i32 } else { -1i32 };
        let mut err = dx + dy;
        let mut count = 0usize;

        loop {
            let idx = self.pixel_index(x as u32, y as u32)?;
            self.pixels[idx] = color.r;
            self.pixels[idx + 1] = color.g;
            self.pixels[idx + 2] = color.b;
            self.pixels[idx + 3] = color.a;
            count += 1;

            if x == x2 as i32 && y == y2 as i32 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                if x == x2 as i32 { break; }
                err += dy;
                x += sx;
            }
            if e2 <= dx {
                if y == y2 as i32 { break; }
                err += dx;
                y += sy;
            }
        }
        Ok(count)
    }

    /// Draw a rectangle with top-left corner `(x, y)`, width `w`, height `h`.
    ///
    /// When `filled` is `true`, fills the entire rectangle.
    /// When `filled` is `false`, draws only the 1-pixel-thick border.
    ///
    /// Returns the number of pixels drawn.
    pub fn draw_rect(
        &mut self,
        x: u32, y: u32,
        w: u32, h: u32,
        color: Color,
        filled: bool,
    ) -> Result<usize, PainterError> {
        if w == 0 || h == 0 {
            return Err(PainterError::InvalidDimensions {
                width: w,
                height: h,
            });
        }
        // Ensure the rectangle fits within canvas bounds
        if x + w > self.width || y + h > self.height {
            return Err(PainterError::OutOfBounds {
                x: x + w - 1,
                y: y + h - 1,
                w: self.width,
                h: self.height,
            });
        }

        let end_x = x + w - 1;
        let end_y = y + h - 1;

        if filled {
            let mut count = 0usize;
            for py in y..=end_y {
                let row_start = (py as usize) * (self.width as usize) + (x as usize);
                let row_end = row_start + w as usize;
                let slice = &mut self.pixels[row_start * 4..row_end * 4];
                for chunk in slice.chunks_exact_mut(4) {
                    chunk[0] = color.r;
                    chunk[1] = color.g;
                    chunk[2] = color.b;
                    chunk[3] = color.a;
                    count += 1;
                }
            }
            Ok(count)
        } else {
            // Stroke: 4 edges
            let mut count = 0usize;
            // top edge
            for px in x..=end_x {
                let idx = self.pixel_index(px, y)?;
                self.pixels[idx] = color.r;
                self.pixels[idx + 1] = color.g;
                self.pixels[idx + 2] = color.b;
                self.pixels[idx + 3] = color.a;
                count += 1;
            }
            // bottom edge
            if end_y > y {
                for px in x..=end_x {
                    let idx = self.pixel_index(px, end_y)?;
                    self.pixels[idx] = color.r;
                    self.pixels[idx + 1] = color.g;
                    self.pixels[idx + 2] = color.b;
                    self.pixels[idx + 3] = color.a;
                    count += 1;
                }
            }
            // left edge (excluding corners already drawn)
            if end_y > y + 1 {
                for py in (y + 1)..end_y {
                    let idx = self.pixel_index(x, py)?;
                    self.pixels[idx] = color.r;
                    self.pixels[idx + 1] = color.g;
                    self.pixels[idx + 2] = color.b;
                    self.pixels[idx + 3] = color.a;
                    count += 1;
                }
            }
            // right edge (excluding corners)
            if end_x > x && end_y > y + 1 {
                for py in (y + 1)..end_y {
                    let idx = self.pixel_index(end_x, py)?;
                    self.pixels[idx] = color.r;
                    self.pixels[idx + 1] = color.g;
                    self.pixels[idx + 2] = color.b;
                    self.pixels[idx + 3] = color.a;
                    count += 1;
                }
            }
            Ok(count)
        }
    }

    /// Draw a circle centered at `(cx, cy)` with radius `r`.
    ///
    /// When `filled` is `true`, fills the circle interior.
    /// When `filled` is `false`, draws only the 1-pixel-thick outline.
    ///
    /// Returns the number of pixels drawn.
    pub fn draw_circle(
        &mut self,
        cx: u32, cy: u32,
        r: u32,
        color: Color,
        filled: bool,
    ) -> Result<usize, PainterError> {
        // Validate center
        self.pixel_index(cx, cy)?;

        let w = self.width;
        let h = self.height;
        let r2 = (r as i64) * (r as i64);

        if filled {
            let mut count = 0usize;
            let min_y = if cy >= r { cy - r } else { 0 };
            let max_y = ((cy + r).min(h.saturating_sub(1)) as i64) as u32;
            let min_x = if cx >= r { cx - r } else { 0 };
            let max_x = ((cx + r).min(w.saturating_sub(1)) as i64) as u32;

            for py in min_y..=max_y {
                let dy = py as i64 - cy as i64;
                let dy2 = dy * dy;
                if dy2 > r2 {
                    continue;
                }
                let dx_limit = ((r2 - dy2) as f64).sqrt() as i64;
                let row_start = ((cx as i64 - dx_limit).max(min_x as i64)) as u32;
                let row_end = ((cx as i64 + dx_limit).min(max_x as i64)) as u32;

                for px in row_start..=row_end {
                    let idx = self.pixel_index(px, py)?;
                    self.pixels[idx] = color.r;
                    self.pixels[idx + 1] = color.g;
                    self.pixels[idx + 2] = color.b;
                    self.pixels[idx + 3] = color.a;
                    count += 1;
                }
            }
            Ok(count)
        } else {
            // Midpoint circle algorithm (8-way symmetry)
            let mut count = 0usize;
            let mut x: i32 = 0;
            let mut y: i32 = r as i32;
            let mut d: i32 = 3 - 2 * (r as i32);

            let plot = |canvas: &mut Canvas, px: i32, py: i32, c: &mut usize| {
                let ux = px as u32;
                let uy = py as u32;
                if ux < w && uy < h {
                    let idx = canvas.pixel_index(ux, uy).unwrap();
                    canvas.pixels[idx] = color.r;
                    canvas.pixels[idx + 1] = color.g;
                    canvas.pixels[idx + 2] = color.b;
                    canvas.pixels[idx + 3] = color.a;
                    *c += 1;
                }
            };

            let plot8 = |canvas: &mut Canvas, cx_: i32, cy_: i32, x_: i32, y_: i32, c: &mut usize| {
                plot(canvas, cx_ + x_, cy_ + y_, c);
                plot(canvas, cx_ - x_, cy_ + y_, c);
                plot(canvas, cx_ + x_, cy_ - y_, c);
                plot(canvas, cx_ - x_, cy_ - y_, c);
                plot(canvas, cx_ + y_, cy_ + x_, c);
                plot(canvas, cx_ - y_, cy_ + x_, c);
                plot(canvas, cx_ + y_, cy_ - x_, c);
                plot(canvas, cx_ - y_, cy_ - x_, c);
            };

            let ci = cx as i32;
            let cj = cy as i32;

            while x <= y {
                plot8(self, ci, cj, x, y, &mut count);
                if d < 0 {
                    d = d + 4 * x + 6;
                } else {
                    d = d + 4 * (x - y) + 10;
                    y -= 1;
                }
                x += 1;
            }
            Ok(count)
        }
    }

    // ------------------------------------------------------------------
    // Transforms (Milestone 3)
    // ------------------------------------------------------------------

    /// Scale the canvas to `new_w × new_h` using nearest-neighbour sampling.
    pub fn scale(&self, new_w: u32, new_h: u32) -> Result<Self, PainterError> {
        if new_w == 0 || new_h == 0 {
            return Err(PainterError::InvalidDimensions {
                width: new_w,
                height: new_h,
            });
        }
        let mut out = Canvas::new(new_w, new_h, Color::TRANSPARENT)?;
        for dst_y in 0..new_h {
            let src_y = (dst_y as f64 * self.height as f64 / new_h as f64) as u32;
            let src_y = src_y.min(self.height.saturating_sub(1));
            for dst_x in 0..new_w {
                let src_x = (dst_x as f64 * self.width as f64 / new_w as f64) as u32;
                let src_x = src_x.min(self.width.saturating_sub(1));
                let color = self.get_pixel(src_x, src_y)?;
                out.set_pixel(dst_x, dst_y, color)?;
            }
        }
        Ok(out)
    }

    /// Crop the canvas to the rectangle `(x, y, w, h)`.
    pub fn crop(&self, x: u32, y: u32, w: u32, h: u32) -> Result<Self, PainterError> {
        if w == 0 || h == 0 {
            return Err(PainterError::InvalidDimensions {
                width: w,
                height: h,
            });
        }
        if x + w > self.width || y + h > self.height {
            return Err(PainterError::OutOfBounds {
                x: x + w - 1,
                y: y + h - 1,
                w: self.width,
                h: self.height,
            });
        }
        let mut out = Canvas::new(w, h, Color::TRANSPARENT)?;
        for py in y..y + h {
            for px in x..x + w {
                let color = self.get_pixel(px, py)?;
                out.set_pixel(px - x, py - y, color)?;
            }
        }
        Ok(out)
    }

    /// Flip the canvas horizontally (mirror left↔right), in-place.
    pub fn flip_horizontal(&mut self) {
        for y in 0..self.height {
            for x in 0..self.width / 2 {
                let left_idx = self.pixel_index(x, y).unwrap();
                let right_idx = self.pixel_index(self.width - 1 - x, y).unwrap();

                // swap 4 bytes
                for k in 0..4 {
                    self.pixels.swap(left_idx + k, right_idx + k);
                }
            }
        }
    }

    /// Flip the canvas vertically (mirror top↔bottom), in-place.
    pub fn flip_vertical(&mut self) {
        for y in 0..self.height / 2 {
            for x in 0..self.width {
                let top_idx = self.pixel_index(x, y).unwrap();
                let bot_idx = self.pixel_index(x, self.height - 1 - y).unwrap();

                for k in 0..4 {
                    self.pixels.swap(top_idx + k, bot_idx + k);
                }
            }
        }
    }

    /// Rotate the canvas by `90°` clockwise. Returns a new canvas.
    pub fn rotate_90(&self) -> Result<Self, PainterError> {
        let mut out = Canvas::new(self.height, self.width, Color::TRANSPARENT)?;
        for y in 0..self.height {
            for x in 0..self.width {
                let color = self.get_pixel(x, y)?;
                // 90° CW: (x, y) → (H-1-y, x)
                out.set_pixel(self.height - 1 - y, x, color)?;
            }
        }
        Ok(out)
    }

    /// Rotate the canvas by `180°`. Returns a new canvas.
    pub fn rotate_180(&self) -> Result<Self, PainterError> {
        let mut out = Canvas::new(self.width, self.height, Color::TRANSPARENT)?;
        for y in 0..self.height {
            for x in 0..self.width {
                let color = self.get_pixel(x, y)?;
                // 180°: (x, y) → (W-1-x, H-1-y)
                out.set_pixel(self.width - 1 - x, self.height - 1 - y, color)?;
            }
        }
        Ok(out)
    }

    /// Rotate the canvas by `270°` clockwise (or `90°` CCW). Returns a new canvas.
    pub fn rotate_270(&self) -> Result<Self, PainterError> {
        let mut out = Canvas::new(self.height, self.width, Color::TRANSPARENT)?;
        for y in 0..self.height {
            for x in 0..self.width {
                let color = self.get_pixel(x, y)?;
                // 270° CW: (x, y) → (y, W-1-x)
                out.set_pixel(y, self.width - 1 - x, color)?;
            }
        }
        Ok(out)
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

    // ---- M2: drawing primitives ----

    #[test]
    fn test_flood_fill_basic() {
        let mut c = Canvas::new(5, 5, Color::BLACK).unwrap();
        // Draw a white border
        for i in 0..5 {
            c.set_pixel(i, 0, Color::WHITE).unwrap();
            c.set_pixel(i, 4, Color::WHITE).unwrap();
            c.set_pixel(0, i, Color::WHITE).unwrap();
            c.set_pixel(4, i, Color::WHITE).unwrap();
        }
        // Flood fill interior black -> red
        let count = c.flood_fill(2, 2, Color::new(255, 0, 0, 255)).unwrap();
        assert_eq!(count, 9); // 3x3 interior

        // Interior should be red
        assert_eq!(c.get_pixel(2, 2).unwrap(), Color::new(255, 0, 0, 255));
        // Border should remain white
        assert_eq!(c.get_pixel(0, 0).unwrap(), Color::WHITE);
    }

    #[test]
    fn test_flood_fill_same_color() {
        let mut c = Canvas::new(3, 3, Color::BLACK).unwrap();
        let count = c.flood_fill(1, 1, Color::BLACK).unwrap();
        assert_eq!(count, 0);
    }

    #[test]
    fn test_draw_line_horizontal() {
        let mut c = Canvas::new(5, 3, Color::TRANSPARENT).unwrap();
        let count = c.draw_line(1, 1, 4, 1, Color::BLACK).unwrap();
        assert_eq!(count, 4);
        assert_eq!(c.get_pixel(1, 1).unwrap(), Color::BLACK);
        assert_eq!(c.get_pixel(4, 1).unwrap(), Color::BLACK);
        assert_eq!(c.get_pixel(2, 0).unwrap(), Color::TRANSPARENT);
    }

    #[test]
    fn test_draw_line_diagonal() {
        let mut c = Canvas::new(5, 5, Color::TRANSPARENT).unwrap();
        let count = c.draw_line(0, 0, 4, 4, Color::BLACK).unwrap();
        assert!(count >= 5);
        // Diagonal pixels should all be black
        assert_eq!(c.get_pixel(0, 0).unwrap(), Color::BLACK);
        assert_eq!(c.get_pixel(4, 4).unwrap(), Color::BLACK);
    }

    #[test]
    fn test_draw_rect_filled() {
        let mut c = Canvas::new(10, 10, Color::TRANSPARENT).unwrap();
        let count = c.draw_rect(2, 3, 4, 3, Color::BLACK, true).unwrap();
        assert_eq!(count, 12); // 4x3
        assert_eq!(c.get_pixel(2, 3).unwrap(), Color::BLACK);
        assert_eq!(c.get_pixel(5, 5).unwrap(), Color::BLACK);
        assert_eq!(c.get_pixel(1, 3).unwrap(), Color::TRANSPARENT);
    }

    #[test]
    fn test_draw_rect_stroke() {
        let mut c = Canvas::new(10, 10, Color::TRANSPARENT).unwrap();
        let count = c.draw_rect(2, 2, 4, 4, Color::BLACK, false).unwrap();
        // 4+4+2+2 = 12 pixels (top+bottom+left+right inner)
        // Actually: top=4, bottom=4, left=2 (inner), right=2 (inner) = 12
        assert_eq!(count, 12);
        // Corner
        assert_eq!(c.get_pixel(2, 2).unwrap(), Color::BLACK);
        // Interior should be transparent
        assert_eq!(c.get_pixel(3, 3).unwrap(), Color::TRANSPARENT);
        // Outside
        assert_eq!(c.get_pixel(1, 1).unwrap(), Color::TRANSPARENT);
    }

    #[test]
    fn test_draw_rect_out_of_bounds() {
        let mut c = Canvas::new(10, 10, Color::TRANSPARENT).unwrap();
        assert!(c.draw_rect(8, 8, 3, 3, Color::BLACK, true).is_err());
    }

    #[test]
    fn test_draw_circle_filled() {
        let mut c = Canvas::new(10, 10, Color::TRANSPARENT).unwrap();
        let count = c.draw_circle(5, 5, 3, Color::BLACK, true).unwrap();
        assert!(count > 0);
        // Center should be filled
        assert_eq!(c.get_pixel(5, 5).unwrap(), Color::BLACK);
        // Far corner should be transparent
        assert_eq!(c.get_pixel(0, 0).unwrap(), Color::TRANSPARENT);
    }

    #[test]
    fn test_draw_circle_stroke() {
        let mut c = Canvas::new(10, 10, Color::TRANSPARENT).unwrap();
        let count = c.draw_circle(5, 5, 2, Color::BLACK, false).unwrap();
        assert!(count > 0);
        // Center should be transparent (stroke only)
        assert_eq!(c.get_pixel(5, 5).unwrap(), Color::TRANSPARENT);
    }

    // ---- M3: transforms ----

    #[test]
    fn test_flip_horizontal() {
        let mut c = Canvas::new(4, 2, Color::TRANSPARENT).unwrap();
        c.set_pixel(0, 0, Color::WHITE).unwrap();
        c.set_pixel(3, 0, Color::BLACK).unwrap();
        c.flip_horizontal();
        assert_eq!(c.get_pixel(3, 0).unwrap(), Color::WHITE);
        assert_eq!(c.get_pixel(0, 0).unwrap(), Color::BLACK);
    }

    #[test]
    fn test_flip_vertical() {
        let mut c = Canvas::new(2, 4, Color::TRANSPARENT).unwrap();
        c.set_pixel(0, 0, Color::WHITE).unwrap();
        c.set_pixel(0, 3, Color::BLACK).unwrap();
        c.flip_vertical();
        assert_eq!(c.get_pixel(0, 3).unwrap(), Color::WHITE);
        assert_eq!(c.get_pixel(0, 0).unwrap(), Color::BLACK);
    }

    #[test]
    fn test_rotate_90() {
        let c = {
            let mut c = Canvas::new(4, 2, Color::TRANSPARENT).unwrap();
            c.set_pixel(0, 0, Color::WHITE).unwrap();
            c
        };
        let r = c.rotate_90().unwrap();
        // 4×2 → 2×4. (0,0)→(H-1-0,0)=(1,0)
        assert_eq!(r.width(), 2);
        assert_eq!(r.height(), 4);
        assert_eq!(r.get_pixel(1, 0).unwrap(), Color::WHITE);
    }

    #[test]
    fn test_rotate_180() {
        let c = {
            let mut c = Canvas::new(4, 4, Color::TRANSPARENT).unwrap();
            c.set_pixel(0, 0, Color::WHITE).unwrap();
            c
        };
        let r = c.rotate_180().unwrap();
        assert_eq!(r.width(), 4);
        assert_eq!(r.height(), 4);
        assert_eq!(r.get_pixel(3, 3).unwrap(), Color::WHITE);
    }

    #[test]
    fn test_rotate_270() {
        let c = {
            let mut c = Canvas::new(4, 2, Color::TRANSPARENT).unwrap();
            c.set_pixel(0, 0, Color::WHITE).unwrap();
            c
        };
        let r = c.rotate_270().unwrap();
        // 4×2 → 2×4. (0,0)→(0,W-1-0)=(0,3)
        assert_eq!(r.width(), 2);
        assert_eq!(r.height(), 4);
        assert_eq!(r.get_pixel(0, 3).unwrap(), Color::WHITE);
    }

    #[test]
    fn test_crop() {
        let c = {
            let mut c = Canvas::new(6, 6, Color::WHITE).unwrap();
            c.set_pixel(2, 2, Color::BLACK).unwrap();
            c.set_pixel(5, 5, Color::BLACK).unwrap();
            c
        };
        let cropped = c.crop(1, 1, 3, 3).unwrap();
        assert_eq!(cropped.width(), 3);
        assert_eq!(cropped.height(), 3);
        // original (2,2) → cropped (1,1)
        assert_eq!(cropped.get_pixel(1, 1).unwrap(), Color::BLACK);
        // original (0,0) is outside crop
        assert_eq!(cropped.get_pixel(0, 0).unwrap(), Color::WHITE);
    }

    #[test]
    fn test_scale_nearest() {
        let c = {
            let mut c = Canvas::new(2, 2, Color::BLACK).unwrap();
            c.set_pixel(0, 0, Color::WHITE).unwrap();
            c
        };
        let s = c.scale(4, 4).unwrap();
        assert_eq!(s.width(), 4);
        assert_eq!(s.height(), 4);
        // Nearest-neighbor: (0,0) maps to top-left quadrant
        assert_eq!(s.get_pixel(0, 0).unwrap(), Color::WHITE);
        assert_eq!(s.get_pixel(0, 1).unwrap(), Color::WHITE);
        assert_eq!(s.get_pixel(1, 0).unwrap(), Color::WHITE);
        assert_eq!(s.get_pixel(1, 1).unwrap(), Color::WHITE);
        // Remaining should be black
        assert_eq!(s.get_pixel(3, 3).unwrap(), Color::BLACK);
    }
}
