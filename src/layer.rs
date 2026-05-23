//! Layer system for Endless Painter (Milestone 4).
//!
//! Provides:
//! - `Layer` struct: named raster canvas with visibility, opacity, blend mode, and mask.
//! - `BlendMode` enum: Normal, Multiply, Screen, Overlay.
//! - Compositing: flatten layers into a single RGBA canvas.
//! - `LayerSnapshot`: serialisable snapshot for undo/redo history.

use crate::canvas::{Canvas, CanvasSnapshot, Color};
use crate::error::PainterError;

// ---------------------------------------------------------------------------
// BlendMode
// ---------------------------------------------------------------------------

/// Supported layer blend modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum BlendMode {
    /// Normal alpha blending: top over base.
    Normal,
    /// Darken: per-channel min(base, top), then alpha blend.
    Darken,
    /// Multiply: base × top per-channel, then alpha blend.
    Multiply,
    /// Lighten: per-channel max(base, top), then alpha blend.
    Lighten,
    /// Screen: 1 − (1−base)×(1−top) per-channel, then alpha blend.
    Screen,
    /// Overlay: mixes Multiply (on dark tones) and Screen (on light tones).
    Overlay,
    /// Hard Light: Screen if top > 0.5, else Multiply.
    HardLight,
    /// Soft Light: softer version of Overlay.
    SoftLight,
    /// Difference: |base − top| absolute per-channel.
    Difference,
    /// Exclusion: base + top − 2×base×top.
    Exclusion,
}

impl BlendMode {
    /// Parse from string (case-insensitive).
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "normal" => Some(Self::Normal),
            "darken" => Some(Self::Darken),
            "multiply" => Some(Self::Multiply),
            "lighten" => Some(Self::Lighten),
            "screen" => Some(Self::Screen),
            "overlay" => Some(Self::Overlay),
            "hard_light" | "hardlight" => Some(Self::HardLight),
            "soft_light" | "softlight" => Some(Self::SoftLight),
            "difference" => Some(Self::Difference),
            "exclusion" => Some(Self::Exclusion),
            _ => None,
        }
    }

    /// List all supported blend mode names.
    pub fn all_names() -> &'static [&'static str] {
        &[
            "normal", "darken", "multiply", "lighten", "screen",
            "overlay", "hard_light", "soft_light", "difference", "exclusion",
        ]
    }
}

impl Default for BlendMode {
    fn default() -> Self {
        Self::Normal
    }
}

// ---------------------------------------------------------------------------
// Layer
// ---------------------------------------------------------------------------

/// A single layer in the layer stack.
///
/// Each layer owns its own `Canvas` for pixel data. The layer stack is
/// composited bottom-to-top into the session's display canvas.
#[derive(Debug, Clone)]
pub struct Layer {
    /// Human-readable name.
    pub name: String,
    /// Whether this layer contributes to the composite.
    pub visible: bool,
    /// Opacity factor 0.0 (fully transparent) .. 1.0 (fully opaque).
    pub opacity: f32,
    /// Blend mode for compositing this layer over the ones below.
    pub blend_mode: BlendMode,
    /// Pixel canvas.
    pub canvas: Canvas,
    /// Optional layer mask (same dimensions as canvas).
    pub mask: Option<Canvas>,
}

impl Layer {
    /// Create a new raster layer.
    pub fn new(name: String, width: u32, height: u32) -> Result<Self, PainterError> {
        Ok(Self {
            name,
            visible: true,
            opacity: 1.0,
            blend_mode: BlendMode::default(),
            canvas: Canvas::new(width, height, Color::TRANSPARENT)?,
            mask: None,
        })
    }

    /// Create a layer from an existing canvas.
    pub fn from_canvas(name: String, canvas: Canvas) -> Self {
        Self {
            name,
            visible: true,
            opacity: 1.0,
            blend_mode: BlendMode::default(),
            canvas,
            mask: None,
        }
    }

    pub fn width(&self) -> u32 {
        self.canvas.width()
    }
    pub fn height(&self) -> u32 {
        self.canvas.height()
    }

    /// Create a mask canvas for this layer.
    pub fn create_mask(&mut self, fill: Color) -> Result<(), PainterError> {
        let mask = Canvas::new(self.width(), self.height(), fill)?;
        self.mask = Some(mask);
        Ok(())
    }

    /// Remove the mask.
    pub fn remove_mask(&mut self) {
        self.mask = None;
    }

    /// Take a snapshot of this layer for undo/redo.
    pub fn snapshot(&self) -> LayerSnapshot {
        LayerSnapshot {
            name: self.name.clone(),
            visible: self.visible,
            opacity: self.opacity,
            blend_mode: self.blend_mode,
            canvas: self.canvas.snapshot(),
            mask: self.mask.as_ref().map(|m| m.snapshot()),
        }
    }

    /// Restore this layer from a snapshot.
    pub fn restore(&mut self, snap: &LayerSnapshot) {
        self.name = snap.name.clone();
        self.visible = snap.visible;
        self.opacity = snap.opacity.clamp(0.0, 1.0);
        self.blend_mode = snap.blend_mode;
        self.canvas.restore(&snap.canvas);
        self.mask = snap.mask.as_ref().map(|m| {
            let mut c = Canvas::new(self.width(), self.height(), Color::TRANSPARENT).unwrap();
            c.restore(m);
            c
        });
    }
}

// ---------------------------------------------------------------------------
// LayerSnapshot — for undo/redo history
// ---------------------------------------------------------------------------

/// A serialisable snapshot of a single layer.
#[derive(Debug, Clone)]
pub struct LayerSnapshot {
    pub name: String,
    pub visible: bool,
    pub opacity: f32,
    pub blend_mode: BlendMode,
    pub canvas: CanvasSnapshot,
    pub mask: Option<CanvasSnapshot>,
}

// ---------------------------------------------------------------------------
// LayersState — full layer-stack snapshot for undo/redo
// ---------------------------------------------------------------------------

/// The complete state of the layer stack at a point in time.
/// Stored in history entries so undo/redo can restore all layers.
#[derive(Debug, Clone)]
pub struct LayersState {
    pub width: u32,
    pub height: u32,
    pub layers: Vec<LayerSnapshot>,
    pub active_layer: usize,
}

impl LayersState {
    /// Capture the full layer stack from a slice of layers.
    pub fn snapshot(width: u32, height: u32, layers: &[Layer], active_layer: usize) -> Self {
        Self {
            width,
            height,
            layers: layers.iter().map(|l| l.snapshot()).collect(),
            active_layer: active_layer.min(layers.len().saturating_sub(1)),
        }
    }
}

// ---------------------------------------------------------------------------
// Compositing
// ---------------------------------------------------------------------------

/// Composite a layer stack into a single RGBA canvas.
///
/// Layers are processed from bottom (index 0) to top. Each visible layer
/// is blended over the accumulated result according to its blend mode and
/// opacity. Layer masks modulate the layer alpha before blending.
pub fn composite_layers(width: u32, height: u32, layers: &[Layer]) -> Result<Canvas, PainterError> {
    let mut bg = Canvas::new(width, height, Color::TRANSPARENT)?;

    for layer in layers {
        if !layer.visible {
            continue;
        }

        for y in 0..height {
            for x in 0..width {
                let top = layer.canvas.get_pixel(x, y)?;
                if top.a == 0 {
                    continue;
                }

                // Apply mask
                let effective_alpha = if let Some(ref mask) = layer.mask {
                    let m = mask.get_pixel(x, y).unwrap_or(Color::WHITE);
                    // Use luminance of mask pixel as alpha multiplier
                    let mask_val = (m.r as f32 * 0.299 + m.g as f32 * 0.587 + m.b as f32 * 0.114) / 255.0;
                    (top.a as f32 * layer.opacity * mask_val) as u8
                } else {
                    (top.a as f32 * layer.opacity) as u8
                };

                if effective_alpha == 0 {
                    continue;
                }

                let base = bg.get_pixel(x, y)?;
                let blended = blend_pixel(base, top, effective_alpha as f32 / 255.0, layer.blend_mode);
                bg.set_pixel(x, y, blended)?;
            }
        }
    }

    Ok(bg)
}

/// Blend `top` over `base` with effective alpha `alpha` using the given blend mode.
///
/// `alpha` is the product of layer opacity × mask × top.a, already
/// normalised to [0, 1].
fn blend_pixel(base: Color, top: Color, alpha: f32, mode: BlendMode) -> Color {
    if alpha <= 0.0 {
        return base;
    }
    if alpha >= 1.0 && mode == BlendMode::Normal {
        return top;
    }

    let alpha = alpha.clamp(0.0, 1.0);

    fn u8f(v: u8) -> f32 {
        v as f32 / 255.0
    }
    fn f8(v: f32) -> u8 {
        (v.clamp(0.0, 1.0) * 255.0).round() as u8
    }

    let br = u8f(base.r);
    let bg_ = u8f(base.g);
    let bb = u8f(base.b);

    let tr = u8f(top.r);
    let tg = u8f(top.g);
    let tb = u8f(top.b);

    // Step 1: blend colour channels using the blend mode (ignoring alpha)
    let (blend_r, blend_g, blend_b) = match mode {
        BlendMode::Normal => (tr, tg, tb),
        BlendMode::Darken => (br.min(tr), bg_.min(tg), bb.min(tb)),
        BlendMode::Multiply => (br * tr, bg_ * tg, bb * tb),
        BlendMode::Lighten => (br.max(tr), bg_.max(tg), bb.max(tb)),
        BlendMode::Screen => (
            1.0 - (1.0 - br) * (1.0 - tr),
            1.0 - (1.0 - bg_) * (1.0 - tg),
            1.0 - (1.0 - bb) * (1.0 - tb),
        ),
        BlendMode::Overlay => {
            let overlay = |b: f32, t: f32| {
                if b <= 0.5 {
                    2.0 * b * t
                } else {
                    1.0 - 2.0 * (1.0 - b) * (1.0 - t)
                }
            };
            (overlay(br, tr), overlay(bg_, tg), overlay(bb, tb))
        }
        BlendMode::HardLight => {
            let hl = |b: f32, t: f32| {
                if t <= 0.5 {
                    2.0 * b * t
                } else {
                    1.0 - 2.0 * (1.0 - b) * (1.0 - t)
                }
            };
            (hl(br, tr), hl(bg_, tg), hl(bb, tb))
        }
        BlendMode::SoftLight => {
            let sl = |b: f32, t: f32| {
                if t <= 0.5 {
                    b - (1.0 - 2.0 * t) * b * (1.0 - b)
                } else {
                    let d = if b <= 0.25 {
                        ((16.0 * b - 12.0) * b + 4.0) * b
                    } else {
                        b.sqrt()
                    };
                    b + (2.0 * t - 1.0) * (d - b)
                }
            };
            (sl(br, tr), sl(bg_, tg), sl(bb, tb))
        }
        BlendMode::Difference => ((br - tr).abs(), (bg_ - tg).abs(), (bb - tb).abs()),
        BlendMode::Exclusion => (
            br + tr - 2.0 * br * tr,
            bg_ + tg - 2.0 * bg_ * tg,
            bb + tb - 2.0 * bb * tb,
        ),
    };

    // Step 2: alpha-composite the blended colour over the base
    let base_a = u8f(base.a) * (1.0 - alpha);
    let top_a = alpha;

    let out_r = f8(blend_r * top_a + br * base_a);
    let out_g = f8(blend_g * top_a + bg_ * base_a);
    let out_b = f8(blend_b * top_a + bb * base_a);
    let out_a = f8(top_a + base_a);

    Color::new(out_r, out_g, out_b, out_a)
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn test_layer(name: &str) -> Layer {
        Layer::new(name.into(), 4, 4).unwrap()
    }

    #[test]
    fn test_layer_create() {
        let l = test_layer("test");
        assert_eq!(l.name, "test");
        assert!(l.visible);
        assert!((l.opacity - 1.0).abs() < 0.001);
        assert_eq!(l.blend_mode, BlendMode::Normal);
        assert_eq!(l.width(), 4);
        assert_eq!(l.height(), 4);
        assert!(l.mask.is_none());
    }

    #[test]
    fn test_layer_snapshot_roundtrip() {
        let mut l = test_layer("original");
        l.opacity = 0.5;
        l.blend_mode = BlendMode::Multiply;
        l.canvas.set_pixel(0, 0, Color::WHITE).unwrap();

        let snap = l.snapshot();
        // Modify
        l.name = "changed".into();
        l.opacity = 1.0;
        l.restore(&snap);

        assert_eq!(l.name, "original");
        assert!((l.opacity - 0.5).abs() < 0.001);
        assert_eq!(l.blend_mode, BlendMode::Multiply);
        assert_eq!(l.canvas.get_pixel(0, 0).unwrap(), Color::WHITE);
    }

    #[test]
    fn test_blend_normal_opaque() {
        let base = Color::new(255, 0, 0, 255);
        let top = Color::new(0, 255, 0, 255);
        let result = blend_pixel(base, top, 1.0, BlendMode::Normal);
        assert_eq!(result, Color::new(0, 255, 0, 255));
    }

    #[test]
    fn test_blend_normal_half_alpha() {
        let base = Color::new(255, 0, 0, 255);
        let top = Color::new(0, 0, 255, 255);
        let result = blend_pixel(base, top, 0.5, BlendMode::Normal);
        // 50% blue over red → purple-ish
        assert!(result.r > 80 && result.r < 170);
        assert_eq!(result.g, 0);
        assert!(result.b > 80 && result.b < 170);
    }

    #[test]
    fn test_blend_multiply() {
        // Multiply: white (255) × gray (128) → gray (≈128)
        let base = Color::new(255, 255, 255, 255);
        let top = Color::new(128, 128, 128, 255);
        let result = blend_pixel(base, top, 1.0, BlendMode::Multiply);
        assert!(result.r >= 126 && result.r <= 130);
    }

    #[test]
    fn test_blend_screen() {
        // Screen: black (0) + gray (128) → gray (≈128)
        let base = Color::new(0, 0, 0, 255);
        let top = Color::new(128, 128, 128, 255);
        let result = blend_pixel(base, top, 1.0, BlendMode::Screen);
        assert!(result.r >= 126 && result.r <= 130);
    }

    #[test]
    fn test_blend_mode_parse() {
        assert_eq!(BlendMode::from_str("normal"), Some(BlendMode::Normal));
        assert_eq!(BlendMode::from_str("MULTIPLY"), Some(BlendMode::Multiply));
        assert_eq!(BlendMode::from_str("hard_light"), Some(BlendMode::HardLight));
        assert_eq!(BlendMode::from_str("unknown"), None);
    }

    #[test]
    fn test_composite_single_layer() {
        let mut l = test_layer("bg");
        l.canvas.fill_all(Color::new(255, 0, 0, 255));
        let result = composite_layers(4, 4, &[l]).unwrap();
        assert_eq!(result.get_pixel(0, 0).unwrap(), Color::new(255, 0, 0, 255));
    }

    #[test]
    fn test_composite_two_layers() {
        let mut bg = test_layer("bg");
        bg.canvas.fill_all(Color::new(255, 0, 0, 255));
        let mut fg = test_layer("fg");
        fg.canvas.set_pixel(1, 1, Color::new(0, 0, 255, 255)).unwrap();

        let result = composite_layers(4, 4, &[bg, fg]).unwrap();
        assert_eq!(result.get_pixel(0, 0).unwrap(), Color::new(255, 0, 0, 255));
        assert_eq!(result.get_pixel(1, 1).unwrap(), Color::new(0, 0, 255, 255));
    }

    #[test]
    fn test_composite_hidden_layer() {
        let mut bg = test_layer("bg");
        bg.canvas.fill_all(Color::new(255, 0, 0, 255));
        let mut fg = test_layer("fg");
        fg.visible = false;
        fg.canvas.fill_all(Color::new(0, 255, 0, 255));

        let result = composite_layers(4, 4, &[bg, fg]).unwrap();
        assert_eq!(result.get_pixel(0, 0).unwrap(), Color::new(255, 0, 0, 255));
    }

    #[test]
    fn test_composite_opacity() {
        let mut bg = test_layer("bg");
        bg.canvas.fill_all(Color::new(0, 0, 0, 255));
        let mut fg = test_layer("fg");
        fg.opacity = 0.5;
        fg.canvas.fill_all(Color::new(255, 255, 255, 255));

        let result = composite_layers(4, 4, &[bg, fg]).unwrap();
        let px = result.get_pixel(1, 1).unwrap();
        // 50% white over black → gray
        assert!(px.r >= 100 && px.r <= 160);
        assert_eq!(px.r, px.g);
        assert_eq!(px.r, px.b);
    }

    #[test]
    fn test_layer_mask() {
        let mut bg = test_layer("bg");
        bg.canvas.fill_all(Color::new(0, 0, 0, 255));
        let mut fg = test_layer("fg");
        fg.canvas.fill_all(Color::new(255, 0, 0, 255));
        fg.create_mask(Color::BLACK).unwrap();
        // Un-mask top-left
        fg.mask.as_mut().unwrap().set_pixel(0, 0, Color::WHITE).unwrap();

        let result = composite_layers(4, 4, &[bg, fg]).unwrap();
        assert_eq!(result.get_pixel(0, 0).unwrap(), Color::new(255, 0, 0, 255));
        assert_eq!(result.get_pixel(3, 3).unwrap(), Color::BLACK);
    }

    #[test]
    fn test_layers_state_snapshot() {
        let l1 = test_layer("bg");
        let l2 = test_layer("fg");
        let layers = vec![l1, l2];
        let state = LayersState::snapshot(4, 4, &layers, 1);
        assert_eq!(state.width, 4);
        assert_eq!(state.height, 4);
        assert_eq!(state.layers.len(), 2);
        assert_eq!(state.active_layer, 1);
        assert_eq!(state.layers[0].name, "bg");
        assert_eq!(state.layers[1].name, "fg");
    }

    #[test]
    fn test_blend_darken() {
        let base = Color::new(200, 100, 50, 255);
        let top = Color::new(100, 200, 150, 255);
        let result = blend_pixel(base, top, 1.0, BlendMode::Darken);
        assert_eq!(result.r, 100);
        assert_eq!(result.g, 100);
        assert_eq!(result.b, 50);
    }

    #[test]
    fn test_blend_lighten() {
        let base = Color::new(200, 100, 50, 255);
        let top = Color::new(100, 200, 150, 255);
        let result = blend_pixel(base, top, 1.0, BlendMode::Lighten);
        assert_eq!(result.r, 200);
        assert_eq!(result.g, 200);
        assert_eq!(result.b, 150);
    }
}
