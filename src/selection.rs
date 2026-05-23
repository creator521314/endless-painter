//! Selection system — boolean mask overlays for limiting draw operations.
//!
//! Supports: Rect, Magic Wand (color tolerance), Lasso (polygon),
//! and set operations (union / subtract / intersect).

use std::collections::VecDeque;

use crate::canvas::Canvas;
use crate::error::PainterError;

// Import Color for test usage
#[cfg(test)]
use crate::canvas::Color;

// ---------------------------------------------------------------------------
// Selection
// ---------------------------------------------------------------------------

/// A boolean mask overlay matching the canvas dimensions.
///
/// Pixels where `mask[i] == true` are selected and will be affected by
/// draw / edit operations.  Operations that target unselected pixels are
/// silently skipped (except transforms, which ignore the selection).
#[derive(Debug, Clone)]
pub struct Selection {
    width: u32,
    height: u32,
    mask: Vec<bool>,
}

impl Selection {
    // ----------------------------------------------------------------
    // Constructors
    // ----------------------------------------------------------------

    /// Create an empty selection (nothing selected).
    pub fn new_empty(width: u32, height: u32) -> Self {
        let len = (width as usize) * (height as usize);
        Self {
            width,
            height,
            mask: vec![false; len],
        }
    }

    /// Create a selection where every pixel is selected.
    pub fn new_full(width: u32, height: u32) -> Self {
        let len = (width as usize) * (height as usize);
        Self {
            width,
            height,
            mask: vec![true; len],
        }
    }

    /// Create a rectangular selection.
    pub fn new_rect(
        width: u32,
        height: u32,
        x: u32,
        y: u32,
        w: u32,
        h: u32,
    ) -> Result<Self, PainterError> {
        let mut sel = Self::new_empty(width, height);
        if x + w > width || y + h > height || w == 0 || h == 0 {
            return Err(PainterError::OutOfBounds {
                x: if x + w > width { x + w - 1 } else { x },
                y: if y + h > height { y + h - 1 } else { y },
                w: width,
                h: height,
            });
        }
        for py in y..y + h {
            for px in x..x + w {
                sel.set(px, py, true);
            }
        }
        Ok(sel)
    }

    /// Magic-wand selection: BFS from `(start_x, start_y)`, includes all pixels
    /// whose color is within `tolerance` of the start pixel's color.
    ///
    /// Tolerance is the max per-channel absolute difference.
    pub fn magic_wand(
        width: u32,
        height: u32,
        start_x: u32,
        start_y: u32,
        tolerance: u8,
        canvas: &Canvas,
    ) -> Result<Self, PainterError> {
        let start_color = canvas.get_pixel(start_x, start_y)?;
        let mut sel = Self::new_empty(width, height);
        let mut queue = VecDeque::new();
        let mut visited = vec![false; (width as usize) * (height as usize)];

        let idx = |x: u32, y: u32| -> usize { (y as usize) * (width as usize) + (x as usize) };

        queue.push_back((start_x, start_y));
        visited[idx(start_x, start_y)] = true;
        sel.set(start_x, start_y, true);

        let in_tolerance = |a: u8, b: u8| -> bool {
            let da = if a > b { a - b } else { b - a };
            da <= tolerance
        };

        while let Some((cx, cy)) = queue.pop_front() {
            for (nx, ny) in [
                (cx.wrapping_sub(1), cy),
                (cx + 1, cy),
                (cx, cy.wrapping_sub(1)),
                (cx, cy + 1),
            ] {
                if nx < width && ny < height {
                    let vi = idx(nx, ny);
                    if !visited[vi] {
                        visited[vi] = true;
                        // Need to check pixel color (via canvas)
                        if let Ok(pixel) = canvas.get_pixel(nx, ny) {
                            if in_tolerance(pixel.r, start_color.r)
                                && in_tolerance(pixel.g, start_color.g)
                                && in_tolerance(pixel.b, start_color.b)
                                && in_tolerance(pixel.a, start_color.a)
                            {
                                sel.set(nx, ny, true);
                                queue.push_back((nx, ny));
                            }
                        }
                    }
                }
            }
        }

        Ok(sel)
    }

    /// Lasso (polygon) selection using an even-odd ray-casting algorithm.
    ///
    /// `points` is a closed polygon. The last edge from points[last]→points[0]
    /// is automatically closed.
    pub fn new_lasso(
        width: u32,
        height: u32,
        points: &[(u32, u32)],
    ) -> Self {
        if points.len() < 3 {
            // Degenerate polygon — return empty
            return Self::new_empty(width, height);
        }

        // Convert to i32 for easier math
        let pts: Vec<(i32, i32)> = points.iter().map(|&(x, y)| (x as i32, y as i32)).collect();
        let n = pts.len();
        let mut sel = Self::new_empty(width, height);

        for y in 0..height as i32 {
            for x in 0..width as i32 {
                if point_in_polygon(x, y, &pts, n) {
                    sel.set(x as u32, y as u32, true);
                }
            }
        }

        sel
    }

    // ----------------------------------------------------------------
    // Pixel-level queries
    // ----------------------------------------------------------------

    /// Check whether `(x, y)` is selected.
    pub fn is_selected(&self, x: u32, y: u32) -> bool {
        if x >= self.width || y >= self.height {
            return false;
        }
        self.mask[(y as usize) * (self.width as usize) + (x as usize)]
    }

    /// Set the selection state of `(x, y)`.
    fn set(&mut self, x: u32, y: u32, val: bool) {
        if x < self.width && y < self.height {
            self.mask[(y as usize) * (self.width as usize) + (x as usize)] = val;
        }
    }

    /// Number of selected pixels.
    pub fn len(&self) -> usize {
        self.mask.iter().filter(|&&v| v).count()
    }

    /// Whether no pixel is selected.
    pub fn is_empty(&self) -> bool {
        self.mask.iter().all(|&v| !v)
    }

    // ----------------------------------------------------------------
    // Whole-selection operations
    // ----------------------------------------------------------------

    /// Select all pixels.
    pub fn select_all(&mut self) {
        self.mask.fill(true);
    }

    /// Deselect all pixels.
    pub fn deselect_all(&mut self) {
        self.mask.fill(false);
    }

    /// Invert the selection.
    pub fn invert(&mut self) {
        for v in &mut self.mask {
            *v = !*v;
        }
    }

    // ----------------------------------------------------------------
    // Set operations (modify `self` in-place)
    // ----------------------------------------------------------------

    /// Add the pixels from `other` (union).
    pub fn union(&mut self, other: &Selection) {
        let len = self.mask.len().min(other.mask.len());
        for i in 0..len {
            self.mask[i] = self.mask[i] || other.mask[i];
        }
    }

    /// Remove the pixels in `other` from `self` (subtract).
    pub fn subtract(&mut self, other: &Selection) {
        let len = self.mask.len().min(other.mask.len());
        for i in 0..len {
            self.mask[i] = self.mask[i] && !other.mask[i];
        }
    }

    /// Keep only the pixels that are in both `self` and `other` (intersect).
    pub fn intersect(&mut self, other: &Selection) {
        let len = self.mask.len().min(other.mask.len());
        for i in 0..len {
            self.mask[i] = self.mask[i] && other.mask[i];
        }
    }

    // ----------------------------------------------------------------
    // Transforms that keep the selection in sync with canvas
    // ----------------------------------------------------------------

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    /// Create a flipped-horizontal version (mirror left↔right).
    pub fn flipped_h(&self) -> Self {
        let mut out = Self::new_empty(self.width, self.height);
        for y in 0..self.height {
            for x in 0..self.width {
                if self.is_selected(x, y) {
                    out.set(self.width - 1 - x, y, true);
                }
            }
        }
        out
    }

    /// Create a flipped-vertical version (mirror top↔bottom).
    pub fn flipped_v(&self) -> Self {
        let mut out = Self::new_empty(self.width, self.height);
        for y in 0..self.height {
            for x in 0..self.width {
                if self.is_selected(x, y) {
                    out.set(x, self.height - 1 - y, true);
                }
            }
        }
        out
    }
}

// ---------------------------------------------------------------------------
// Even-odd ray-casting for polygon point-inclusion test
// ---------------------------------------------------------------------------

fn point_in_polygon(px: i32, py: i32, pts: &[(i32, i32)], n: usize) -> bool {
    let mut inside = false;
    let mut j = n - 1;
    for i in 0..n {
        let (xi, yi) = pts[i];
        let (xj, yj) = pts[j];

        // Check if the ray to the right intersects the edge
        let intersect = ((yi > py) != (yj > py))
            && (px < (xj - xi) * (py - yi) / (yj - yi) + xi);

        if intersect {
            inside = !inside;
        }
        j = i;
    }
    inside
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty_selection() {
        let sel = Selection::new_empty(4, 4);
        assert!(sel.is_empty());
        assert_eq!(sel.len(), 0);
        for y in 0..4 {
            for x in 0..4 {
                assert!(!sel.is_selected(x, y));
            }
        }
    }

    #[test]
    fn test_full_selection() {
        let sel = Selection::new_full(4, 4);
        assert!(!sel.is_empty());
        assert_eq!(sel.len(), 16);
    }

    #[test]
    fn test_rect_selection() {
        let sel = Selection::new_rect(10, 10, 2, 3, 4, 2).unwrap();
        assert_eq!(sel.len(), 8);
        assert!(sel.is_selected(2, 3));
        assert!(sel.is_selected(5, 4));
        assert!(!sel.is_selected(1, 3));
        assert!(!sel.is_selected(2, 5));
    }

    #[test]
    fn test_rect_out_of_bounds() {
        assert!(Selection::new_rect(5, 5, 3, 3, 3, 3).is_err());
    }

    #[test]
    fn test_invert() {
        let mut sel = Selection::new_empty(3, 3);
        sel.set(1, 1, true);
        assert_eq!(sel.len(), 1);
        sel.invert();
        assert_eq!(sel.len(), 8);
        assert!(!sel.is_selected(1, 1));
        assert!(sel.is_selected(0, 0));
    }

    #[test]
    fn test_select_all_deselect() {
        let mut sel = Selection::new_empty(3, 3);
        sel.select_all();
        assert_eq!(sel.len(), 9);
        sel.deselect_all();
        assert_eq!(sel.len(), 0);
    }

    #[test]
    fn test_union() {
        let mut a = Selection::new_empty(4, 4);
        a.set(0, 0, true);
        a.set(1, 1, true);
        let mut b = Selection::new_empty(4, 4);
        b.set(1, 1, true);
        b.set(2, 2, true);

        a.union(&b);
        assert!(a.is_selected(0, 0));
        assert!(a.is_selected(1, 1));
        assert!(a.is_selected(2, 2));
        assert!(!a.is_selected(3, 3));
        assert_eq!(a.len(), 3);
    }

    #[test]
    fn test_subtract() {
        let mut a = Selection::new_empty(4, 4);
        a.set(0, 0, true);
        a.set(1, 1, true);
        a.set(2, 2, true);
        let mut b = Selection::new_empty(4, 4);
        b.set(1, 1, true);

        a.subtract(&b);
        assert!(a.is_selected(0, 0));
        assert!(!a.is_selected(1, 1));
        assert!(a.is_selected(2, 2));
        assert_eq!(a.len(), 2);
    }

    #[test]
    fn test_intersect() {
        let mut a = Selection::new_empty(4, 4);
        a.set(0, 0, true);
        a.set(1, 1, true);
        a.set(2, 2, true);
        let mut b = Selection::new_empty(4, 4);
        b.set(1, 1, true);
        b.set(2, 2, true);
        b.set(3, 3, true);

        a.intersect(&b);
        assert!(!a.is_selected(0, 0));
        assert!(a.is_selected(1, 1));
        assert!(a.is_selected(2, 2));
        assert!(!a.is_selected(3, 3));
        assert_eq!(a.len(), 2);
    }

    #[test]
    fn test_magic_wand_basic() {
        let mut c = Canvas::new(5, 5, Color::BLACK).unwrap();
        // White square in the middle
        for y in 1..4 {
            for x in 1..4 {
                c.set_pixel(x, y, Color::WHITE).unwrap();
            }
        }

        let sel = Selection::magic_wand(5, 5, 2, 2, 0, &c).unwrap();
        // Should select the 3x3 white square
        assert_eq!(sel.len(), 9);
        assert!(sel.is_selected(2, 2));
        assert!(!sel.is_selected(0, 0));
    }

    #[test]
    fn test_magic_wand_tolerance() {
        let mut c = Canvas::new(4, 4, Color::BLACK).unwrap();
        // Pixels that differ slightly from black
        c.set_pixel(1, 1, Color::new(5, 0, 0, 255)).unwrap();
        c.set_pixel(2, 2, Color::new(10, 0, 0, 255)).unwrap();
        c.set_pixel(0, 0, Color::WHITE).unwrap();

        // tolerance=5 should include the 5-red pixel
        let sel = Selection::magic_wand(4, 4, 0, 0, 5, &c).unwrap();
        // start at (0,0)=WHITE, so only WHITE is selected with tolerance 5 against WHITE
        // Since WHITE is isolated by BLACK, only (0,0) will be selected
        assert_eq!(sel.len(), 1);
        assert!(sel.is_selected(0, 0));

        // tolerance=255 from black corner should select all non-white black+dark
        let sel = Selection::magic_wand(4, 4, 0, 1, 10, &c).unwrap();
        // Start at black pixel, tolerance 10 means all black and near-black pixels
        // (0,0) is white → not in tolerance 10 from black
        assert!(!sel.is_selected(0, 0));
        assert!(sel.is_selected(1, 1)); // slight red but still close
        assert!(sel.is_selected(2, 2)); // slight red but still close
    }

    #[test]
    fn test_lasso_triangle() {
        // Triangle
        let pts = [(2u32, 1u32), (1, 5), (5, 5)];
        let sel = Selection::new_lasso(8, 8, &pts);
        assert!(sel.is_selected(2, 3)); // inside
        assert!(sel.is_selected(3, 4)); // inside
        assert!(!sel.is_selected(0, 0)); // outside
        assert!(!sel.is_selected(6, 1)); // outside right
    }

    #[test]
    fn test_lasso_degenerate() {
        let sel = Selection::new_lasso(4, 4, &[(0, 0), (1, 1)]);
        assert!(sel.is_empty());
    }

    #[test]
    fn test_flip_h() {
        let mut sel = Selection::new_empty(4, 4);
        sel.set(0, 0, true);
        sel.set(1, 1, true);
        let flipped = sel.flipped_h();
        assert!(flipped.is_selected(3, 0));
        assert!(flipped.is_selected(2, 1));
        assert!(!flipped.is_selected(0, 0));
    }

    #[test]
    fn test_flip_v() {
        let mut sel = Selection::new_empty(4, 4);
        sel.set(0, 0, true);
        sel.set(1, 1, true);
        let flipped = sel.flipped_v();
        assert!(flipped.is_selected(0, 3));
        assert!(flipped.is_selected(1, 2));
        assert!(!flipped.is_selected(0, 0));
    }
}
