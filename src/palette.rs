use serde::{Deserialize, Serialize};

use crate::canvas::Color;

// ---------------------------------------------------------------------------
// Palette
// ---------------------------------------------------------------------------

/// A managed palette of RGBA colors, supporting indexed palette mode.
///
/// # Indexed palette mode
///
/// When the session has a palette, `set_pixel_by_index` allows setting pixels
/// using palette indices rather than raw RGBA values. This is the foundation
/// for indexed-color pixel art workflows.
///
/// # Future extensibility
/// - Import/export as common palette formats (GIMP .gpl, ASE, etc.) — Milestone 2+
/// - Palette sorting, quantization, duplicate detection — Milestone 2+
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Palette {
    pub name: String,
    pub colors: Vec<Color>,
}

impl Palette {
    /// Create a new empty palette with the given name.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            colors: Vec::new(),
        }
    }

    /// Create a palette pre-populated with common pixel-art colors.
    pub fn default_pixel_art() -> Self {
        Self {
            name: "Default Pixel Art".into(),
            colors: vec![
                Color::BLACK,                                // 0
                Color::WHITE,                                // 1
                Color::new(255, 0, 0, 255),                 // 2  red
                Color::new(0, 255, 0, 255),                 // 3  green
                Color::new(0, 0, 255, 255),                 // 4  blue
                Color::new(255, 255, 0, 255),               // 5  yellow
                Color::new(255, 0, 255, 255),               // 6  magenta
                Color::new(0, 255, 255, 255),               // 7  cyan
                Color::new(128, 128, 128, 255),             // 8  gray
                Color::new(255, 128, 0, 255),               // 9  orange
                Color::new(128, 0, 128, 255),               // 10 purple
                Color::new(139, 69, 19, 255),               // 11 brown
                Color::new(255, 192, 203, 255),             // 12 pink
                Color::new(255, 204, 153, 255),             // 13 skin
                Color::new(0, 128, 0, 255),                 // 14 dark green
                Color::new(0, 0, 128, 255),                 // 15 dark blue
            ],
        }
    }

    /// Number of colors in the palette.
    pub fn len(&self) -> usize {
        self.colors.len()
    }

    /// Returns true if the palette is empty.
    pub fn is_empty(&self) -> bool {
        self.colors.is_empty()
    }

    /// Add a color, returning its palette index.
    pub fn add_color(&mut self, color: Color) -> usize {
        self.colors.push(color);
        self.colors.len() - 1
    }

    /// Remove the color at `index`. Returns `true` on success.
    pub fn remove_color(&mut self, index: usize) -> bool {
        if index >= self.colors.len() {
            return false;
        }
        self.colors.remove(index);
        true
    }

    /// Get the color at `index`.
    pub fn get_color(&self, index: usize) -> Option<&Color> {
        self.colors.get(index)
    }

    /// Replace the color at `index`. Returns the old color if index was valid.
    pub fn set_color(&mut self, index: usize, color: Color) -> Option<Color> {
        if index >= self.colors.len() {
            return None;
        }
        Some(std::mem::replace(&mut self.colors[index], color))
    }

    /// Find the index of a color in the palette (exact match).
    pub fn find_index(&self, color: Color) -> Option<usize> {
        self.colors.iter().position(|c| *c == color)
    }

    /// All colors in insertion order.
    pub fn all_colors(&self) -> &[Color] {
        &self.colors
    }

    /// Clear all colors.
    pub fn clear(&mut self) {
        self.colors.clear();
    }
}

impl Default for Palette {
    fn default() -> Self {
        Self::new("Untitled")
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_palette_add_and_get() {
        let mut pal = Palette::new("test");
        assert!(pal.is_empty());

        let idx = pal.add_color(Color::new(255, 0, 0, 255));
        assert_eq!(idx, 0);
        assert_eq!(pal.len(), 1);
        assert_eq!(pal.get_color(0), Some(&Color::new(255, 0, 0, 255)));
    }

    #[test]
    fn test_palette_remove() {
        let mut pal = Palette::new("test");
        pal.add_color(Color::new(255, 0, 0, 255));
        pal.add_color(Color::new(0, 255, 0, 255));
        assert_eq!(pal.len(), 2);

        assert!(pal.remove_color(0));
        assert_eq!(pal.len(), 1);
        assert_eq!(pal.get_color(0), Some(&Color::new(0, 255, 0, 255)));

        assert!(!pal.remove_color(10)); // out of bounds → false
    }

    #[test]
    fn test_palette_set_color() {
        let mut pal = Palette::new("test");
        pal.add_color(Color::BLACK);
        let old = pal.set_color(0, Color::WHITE);
        assert_eq!(old, Some(Color::BLACK));
        assert_eq!(pal.get_color(0), Some(&Color::WHITE));
        assert_eq!(pal.set_color(99, Color::WHITE), None);
    }

    #[test]
    fn test_palette_find_index() {
        let mut pal = Palette::new("test");
        pal.add_color(Color::WHITE);
        pal.add_color(Color::BLACK);
        assert_eq!(pal.find_index(Color::WHITE), Some(0));
        assert_eq!(pal.find_index(Color::BLACK), Some(1));
        assert_eq!(pal.find_index(Color::TRANSPARENT), None);
    }

    #[test]
    fn test_default_pixel_art() {
        let pal = Palette::default_pixel_art();
        assert_eq!(pal.len(), 16);
        assert_eq!(pal.get_color(0), Some(&Color::BLACK));
        assert_eq!(pal.get_color(1), Some(&Color::WHITE));
    }

    #[test]
    fn test_clear() {
        let mut pal = Palette::default_pixel_art();
        pal.clear();
        assert!(pal.is_empty());
    }
}
