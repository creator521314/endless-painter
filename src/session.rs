use std::collections::HashMap;
use std::collections::VecDeque;
use std::time::Instant;

use crate::canvas::{Canvas, Color};
use crate::error::PainterError;
use crate::history::History;
use crate::layer::{self, BlendMode, Layer, LayersState};
use crate::palette::Palette;
use crate::selection::Selection;

// ---------------------------------------------------------------------------
// Session
// ---------------------------------------------------------------------------

/// An editing session holding a canvas (always the composited result),
/// history, palette, selection, layers, and metadata.
///
/// All mutating operations on the canvas should go through the `Session`
/// so that history snapshots are automatically recorded.
///
/// # Layer model (Milestone 4)
/// - `layers` is the ordered layer stack (index 0 = bottom).
/// - `active_layer` is the index into `layers` that drawing targets.
/// - `canvas` is always the composited (flattened) view of all visible layers.
/// - Drawing on the active layer → recomposite → history records composite.
///
/// # Future extensibility
/// - `frames: Vec<Frame>` — added in Milestone 5
#[derive(Debug, Clone)]
pub struct Session {
    pub id: String,
    /// Always the composited (flattened) view of all visible layers.
    pub canvas: Canvas,
    pub history: History,
    pub palette: Palette,
    pub selection: Option<Selection>,
    /// Layer stack (index 0 = bottom).
    pub layers: Vec<Layer>,
    /// Index of the active layer in `layers`.
    pub active_layer: usize,
    pub dirty: bool,
    created_at: Instant,
    last_modified: Instant,
}

impl Session {
    /// Create a new session with a canvas of the given dimensions.
    /// Automatically creates one default raster layer.
    pub fn new(id: String, width: u32, height: u32, bg_color: Color) -> Result<Self, PainterError> {
        let canvas = Canvas::new(width, height, bg_color)?;

        // Create the initial "Background" layer
        let bg_layer = {
            let mut l = Layer::new("Background".into(), width, height)?;
            l.canvas = Canvas::new(width, height, bg_color)?;
            l
        };

        let mut history = History::default();

        // Record initial state with layer info
        let layers_state = LayersState::snapshot(width, height, &[bg_layer.clone()], 0);
        history.record_initial_with_layers(
            format!("create canvas {width}x{height}"),
            &canvas,
            layers_state,
        );

        Ok(Self {
            id,
            canvas,
            history,
            palette: Palette::default(),
            selection: None,
            layers: vec![bg_layer],
            active_layer: 0,
            dirty: false,
            created_at: Instant::now(),
            last_modified: Instant::now(),
        })
    }

    /// Create a session from an existing canvas (e.g. loaded from a file).
    /// The canvas becomes the initial layer.
    pub fn from_canvas(id: String, canvas: Canvas) -> Self {
        let w = canvas.width();
        let h = canvas.height();
        let bg_layer = Layer::from_canvas("Background".into(), canvas.clone());

        let mut history = History::default();
        let layers_state = LayersState::snapshot(w, h, &[bg_layer.clone()], 0);
        history.record_initial_with_layers("load image", &canvas, layers_state);

        Self {
            id,
            canvas,
            history,
            palette: Palette::default(),
            selection: None,
            layers: vec![bg_layer],
            active_layer: 0,
            dirty: false,
            created_at: Instant::now(),
            last_modified: Instant::now(),
        }
    }

    // ------------------------------------------------------------------
    // Compositing & layer helpers
    // ------------------------------------------------------------------

    /// Regenerate `self.canvas` by compositing all visible layers.
    fn recomposite(&mut self) -> Result<(), PainterError> {
        let w = self.layers.first().map(|l| l.width()).unwrap_or(1);
        let h = self.layers.first().map(|l| l.height()).unwrap_or(1);
        self.canvas = layer::composite_layers(w, h, &self.layers)?;
        Ok(())
    }

    /// Record the current state (composite + layers) in history.
    fn record_state(&mut self, desc: impl Into<String>) {
        let w = self.canvas.width();
        let h = self.canvas.height();
        let layers_state = LayersState::snapshot(w, h, &self.layers, self.active_layer);
        self.history
            .record_with_layers(desc, &self.canvas, layers_state);
    }

    /// Returns `true` if there is no active selection OR the pixel is selected.
    fn is_editable(&self, x: u32, y: u32) -> bool {
        match &self.selection {
            None => true,
            Some(sel) => sel.is_selected(x, y),
        }
    }

    // ------------------------------------------------------------------
    // Pixel operations (with history)
    // ------------------------------------------------------------------

    /// Set a pixel color, recording the new state for undo.
    ///
    /// When a selection is active, pixels outside the selection are silently skipped.
    pub fn set_pixel(&mut self, x: u32, y: u32, color: Color) -> Result<(), PainterError> {
        // Validate bounds first against composite
        self.canvas.get_pixel(x, y)?;
        // Check selection
        if !self.is_editable(x, y) {
            return Ok(()); // silently skip unselected pixels
        }
        // Write to active layer
        self.layers[self.active_layer].canvas.set_pixel(x, y, color)?;
        self.recomposite()?;
        self.record_state(format!("set pixel ({x}, {y})"));
        self.mark_modified();
        Ok(())
    }

    /// Get a pixel color from the composite (read-only, no history).
    pub fn get_pixel(&self, x: u32, y: u32) -> Result<Color, PainterError> {
        self.canvas.get_pixel(x, y)
    }

    /// Set a pixel using a palette index.
    pub fn set_pixel_by_index(&mut self, x: u32, y: u32, palette_index: usize) -> Result<(), PainterError> {
        let color = self.palette
            .get_color(palette_index)
            .copied()
            .ok_or_else(|| PainterError::Other(format!("Palette index out of range: {palette_index}")))?;
        self.set_pixel(x, y, color)
    }

    // ------------------------------------------------------------------
    // Drawing primitives (Milestone 2 — with history, selection-aware, layer-aware)
    // ------------------------------------------------------------------

    /// Flood-fill (4-connected), constrained to the active selection if any.
    /// Returns the number of pixels filled.
    pub fn flood_fill(&mut self, x: u32, y: u32, fill_color: Color) -> Result<usize, PainterError> {
        let target = self.canvas.get_pixel(x, y)?;
        if target == fill_color { return Ok(0); }
        if !self.is_editable(x, y) { return Ok(0); }

        let w = self.canvas.width();
        let h = self.canvas.height();
        let has_selection = self.selection.is_some();
        let sel_clone = self.selection.clone();

        let count = {
            let layer = &mut self.layers[self.active_layer].canvas;
            if has_selection {
                let sel = sel_clone.as_ref().unwrap();
                let mut queue = VecDeque::new();
                let mut visited = vec![false; (w as usize) * (h as usize)];
                let idx = |px: u32, py: u32| -> usize {
                    (py as usize) * (w as usize) + (px as usize)
                };
                queue.push_back((x, y));
                visited[idx(x, y)] = true;
                layer.set_pixel(x, y, fill_color)?;
                let mut count = 1usize;

                while let Some((cx, cy)) = queue.pop_front() {
                    for (nx, ny) in [
                        (cx.wrapping_sub(1), cy), (cx + 1, cy),
                        (cx, cy.wrapping_sub(1)), (cx, cy + 1),
                    ] {
                        if nx < w && ny < h {
                            let vi = idx(nx, ny);
                            if !visited[vi] && sel.is_selected(nx, ny) {
                                visited[vi] = true;
                                if let Ok(px) = layer.get_pixel(nx, ny) {
                                    if px == target {
                                        layer.set_pixel(nx, ny, fill_color)?;
                                        count += 1;
                                        queue.push_back((nx, ny));
                                    }
                                }
                            }
                        }
                    }
                }
                count
            } else {
                layer.flood_fill(x, y, fill_color)?
            }
        };

        if count > 0 {
            self.recomposite()?;
            self.record_state(format!("flood fill ({x},{y}) — {count} px"));
            self.mark_modified();
        }
        Ok(count)
    }

    /// Draw a line (Bresenham). Returns the number of pixels drawn.
    pub fn draw_line(
        &mut self, x1: u32, y1: u32, x2: u32, y2: u32, color: Color,
    ) -> Result<usize, PainterError> {
        let has_selection = self.selection.is_some();
        let sel_clone = self.selection.clone();

        let count = {
            let layer = &mut self.layers[self.active_layer].canvas;
            if has_selection {
                let sel = sel_clone.as_ref().unwrap();
                layer.get_pixel(x1, y1)?;
                layer.get_pixel(x2, y2)?;

                let mut x = x1 as i32;
                let mut y = y1 as i32;
                let dx = (x2 as i32 - x1 as i32).abs();
                let dy = -(y2 as i32 - y1 as i32).abs();
                let sx = if x1 < x2 { 1i32 } else { -1i32 };
                let sy = if y1 < y2 { 1i32 } else { -1i32 };
                let mut err = dx + dy;
                let mut c = 0usize;

                loop {
                    if sel.is_selected(x as u32, y as u32) {
                        layer.set_pixel(x as u32, y as u32, color)?;
                        c += 1;
                    }
                    if x == x2 as i32 && y == y2 as i32 { break; }
                    let e2 = 2 * err;
                    if e2 >= dy {
                        if x == x2 as i32 { break; }
                        err += dy; x += sx;
                    }
                    if e2 <= dx {
                        if y == y2 as i32 { break; }
                        err += dx; y += sy;
                    }
                }
                c
            } else {
                layer.draw_line(x1, y1, x2, y2, color)?
            }
        };

        if count > 0 {
            self.recomposite()?;
            self.record_state(format!("draw line ({x1},{y1})→({x2},{y2})"));
            self.mark_modified();
        }
        Ok(count)
    }

    /// Draw a rectangle. Returns the number of pixels drawn.
    pub fn draw_rect(
        &mut self, x: u32, y: u32, w: u32, h: u32, color: Color, filled: bool,
    ) -> Result<usize, PainterError> {
        let mode = if filled { "filled" } else { "stroke" };
        let has_selection = self.selection.is_some();
        let sel_clone = self.selection.clone();

        let count = {
            let layer = &mut self.layers[self.active_layer].canvas;
            if has_selection {
                let sel = sel_clone.as_ref().unwrap();
                if w == 0 || h == 0 {
                    return Err(PainterError::InvalidDimensions { width: w, height: h });
                }
                let cw = layer.width();
                let ch = layer.height();
                if x + w > cw || y + h > ch {
                    return Err(PainterError::OutOfBounds { x: x + w - 1, y: y + h - 1, w: cw, h: ch });
                }
                let end_x = x + w - 1;
                let end_y = y + h - 1;
                let mut c = 0usize;

                if filled {
                    for py in y..=end_y {
                        for px in x..=end_x {
                            if sel.is_selected(px, py) {
                                layer.set_pixel(px, py, color)?;
                                c += 1;
                            }
                        }
                    }
                } else {
                    for px in x..=end_x {
                        if sel.is_selected(px, y) { layer.set_pixel(px, y, color)?; c += 1; }
                    }
                    if end_y > y {
                        for px in x..=end_x {
                            if sel.is_selected(px, end_y) { layer.set_pixel(px, end_y, color)?; c += 1; }
                        }
                    }
                    if end_y > y + 1 {
                        for py in (y + 1)..end_y {
                            if sel.is_selected(x, py) { layer.set_pixel(x, py, color)?; c += 1; }
                            if end_x > x && sel.is_selected(end_x, py) { layer.set_pixel(end_x, py, color)?; c += 1; }
                        }
                    }
                }
                c
            } else {
                layer.draw_rect(x, y, w, h, color, filled)?
            }
        };

        if count > 0 {
            self.recomposite()?;
            self.record_state(format!("draw rect ({x},{y}) {w}×{h} [{mode}]"));
            self.mark_modified();
        }
        Ok(count)
    }

    /// Draw a circle. Returns the number of pixels drawn.
    pub fn draw_circle(
        &mut self, cx: u32, cy: u32, r: u32, color: Color, filled: bool,
    ) -> Result<usize, PainterError> {
        let mode = if filled { "filled" } else { "stroke" };
        let has_selection = self.selection.is_some();
        let sel_clone = self.selection.clone();

        let count = {
            let layer = &mut self.layers[self.active_layer].canvas;
            if has_selection {
                let sel = sel_clone.as_ref().unwrap();
                layer.get_pixel(cx, cy)?;

                let w = layer.width();
                let h = layer.height();
                let r2 = (r as i64) * (r as i64);
                let mut c = 0usize;

                if filled {
                    let min_y = if cy >= r { cy - r } else { 0 };
                    let max_y = ((cy + r).min(h.saturating_sub(1)) as i64) as u32;
                    let min_x = if cx >= r { cx - r } else { 0 };
                    let max_x = ((cx + r).min(w.saturating_sub(1)) as i64) as u32;

                    for py in min_y..=max_y {
                        let dy = py as i64 - cy as i64;
                        let dy2 = dy * dy;
                        if dy2 > r2 { continue; }
                        let dx_limit = ((r2 - dy2) as f64).sqrt() as i64;
                        let row_start = ((cx as i64 - dx_limit).max(min_x as i64)) as u32;
                        let row_end = ((cx as i64 + dx_limit).min(max_x as i64)) as u32;

                        for px in row_start..=row_end {
                            if sel.is_selected(px, py) {
                                layer.set_pixel(px, py, color)?;
                                c += 1;
                            }
                        }
                    }
                } else {
                    let mut x: i32 = 0;
                    let mut y: i32 = r as i32;
                    let mut d: i32 = 3 - 2 * (r as i32);
                    let ci = cx as i32;
                    let cj = cy as i32;

                    while x <= y {
                        for &(dx, dy) in &[(x,y),(-x,y),(x,-y),(-x,-y),(y,x),(-y,x),(y,-x),(-y,-x)] {
                            let ux = (ci + dx) as u32;
                            let uy = (cj + dy) as u32;
                            if ux < w && uy < h && sel.is_selected(ux, uy) {
                                layer.set_pixel(ux, uy, color)?;
                                c += 1;
                            }
                        }
                        if d < 0 { d += 4 * x + 6; }
                        else { d += 4 * (x - y) + 10; y -= 1; }
                        x += 1;
                    }
                }
                c
            } else {
                layer.draw_circle(cx, cy, r, color, filled)?
            }
        };

        if count > 0 {
            self.recomposite()?;
            self.record_state(format!("draw circle ({cx},{cy}) r={r} [{mode}]"));
            self.mark_modified();
        }
        Ok(count)
    }

    // ------------------------------------------------------------------
    // Selection management (Milestone 3)
    // ------------------------------------------------------------------

    pub fn select_rect(&mut self, x: u32, y: u32, w: u32, h: u32) -> Result<usize, PainterError> {
        let w_c = self.canvas.width();
        let h_c = self.canvas.height();
        let sel = Selection::new_rect(w_c, h_c, x, y, w, h)?;
        let count = sel.len();
        self.selection = Some(sel);
        Ok(count)
    }

    pub fn select_magic_wand(&mut self, x: u32, y: u32, tolerance: u8) -> Result<usize, PainterError> {
        let w = self.canvas.width();
        let h = self.canvas.height();
        let sel = Selection::magic_wand(w, h, x, y, tolerance, &self.canvas)?;
        let count = sel.len();
        self.selection = Some(sel);
        Ok(count)
    }

    pub fn select_lasso(&mut self, points: &[(u32, u32)]) -> usize {
        let w = self.canvas.width();
        let h = self.canvas.height();
        let sel = Selection::new_lasso(w, h, points);
        let count = sel.len();
        self.selection = Some(sel);
        count
    }

    pub fn select_all(&mut self) -> usize {
        let w = self.canvas.width();
        let h = self.canvas.height();
        let sel = Selection::new_full(w, h);
        let count = sel.len();
        self.selection = Some(sel);
        count
    }

    pub fn deselect(&mut self) {
        self.selection = None;
    }

    pub fn invert_selection(&mut self) -> Result<usize, PainterError> {
        let sel = self.selection.as_mut().ok_or(PainterError::NoSelection)?;
        sel.invert();
        Ok(sel.len())
    }

    pub fn modify_selection(
        &mut self, x: u32, y: u32, w: u32, h: u32, mode: &str,
    ) -> Result<usize, PainterError> {
        let w_c = self.canvas.width();
        let h_c = self.canvas.height();
        let other = Selection::new_rect(w_c, h_c, x, y, w, h)?;
        let sel = self.selection.as_mut().ok_or(PainterError::NoSelectionToModify)?;
        match mode {
            "add" | "union" => sel.union(&other),
            "subtract" => sel.subtract(&other),
            "intersect" => sel.intersect(&other),
            _ => return Err(PainterError::Other(format!("Unknown selection mode: {mode}"))),
        }
        Ok(sel.len())
    }

    pub fn selection_info(&self) -> usize {
        self.selection.as_ref().map_or(0, |s| s.len())
    }

    // ------------------------------------------------------------------
    // Transforms (Milestone 3 — with layers, history)
    // ------------------------------------------------------------------

    /// Scale all layers to new dimensions.
    pub fn scale_canvas(&mut self, new_w: u32, new_h: u32) -> Result<(), PainterError> {
        for layer in &mut self.layers {
            layer.canvas = layer.canvas.scale(new_w, new_h)?;
            layer.mask = layer.mask.take().map(|m| m.scale(new_w, new_h).ok()).flatten();
        }
        self.canvas = self.canvas.scale(new_w, new_h)?;
        self.selection = None;
        self.record_state(format!("scale to {new_w}×{new_h}"));
        self.mark_modified();
        Ok(())
    }

    /// Crop all layers to a region.
    pub fn crop_canvas(&mut self, x: u32, y: u32, w: u32, h: u32) -> Result<(), PainterError> {
        for layer in &mut self.layers {
            layer.canvas = layer.canvas.crop(x, y, w, h)?;
            layer.mask = layer.mask.take().map(|m| m.crop(x, y, w, h).ok()).flatten();
        }
        self.canvas = self.canvas.crop(x, y, w, h)?;
        self.selection = None;
        self.record_state(format!("crop ({x},{y}) {w}×{h}"));
        self.mark_modified();
        Ok(())
    }

    /// Flip all layers horizontally.
    pub fn flip_horizontal(&mut self) -> Result<(), PainterError> {
        for layer in &mut self.layers {
            layer.canvas.flip_horizontal();
            if let Some(ref mut m) = layer.mask { m.flip_horizontal(); }
        }
        self.canvas.flip_horizontal();
        if let Some(ref mut sel) = self.selection { *sel = sel.flipped_h(); }
        self.record_state("flip horizontal");
        self.mark_modified();
        Ok(())
    }

    /// Flip all layers vertically.
    pub fn flip_vertical(&mut self) -> Result<(), PainterError> {
        for layer in &mut self.layers {
            layer.canvas.flip_vertical();
            if let Some(ref mut m) = layer.mask { m.flip_vertical(); }
        }
        self.canvas.flip_vertical();
        if let Some(ref mut sel) = self.selection { *sel = sel.flipped_v(); }
        self.record_state("flip vertical");
        self.mark_modified();
        Ok(())
    }

    /// Rotate all layers.
    pub fn rotate_canvas(&mut self, degrees: u32) -> Result<(), PainterError> {
        for layer in &mut self.layers {
            layer.canvas = match degrees {
                90 => layer.canvas.rotate_90()?,
                180 => layer.canvas.rotate_180()?,
                270 => layer.canvas.rotate_270()?,
                _ => return Err(PainterError::Other(format!("Unsupported rotation: {degrees}"))),
            };
            layer.mask = layer.mask.take().map(|m| {
                match degrees {
                    90 => m.rotate_90(),
                    180 => m.rotate_180(),
                    270 => m.rotate_270(),
                    _ => Ok(m),
                }.ok()
            }).flatten();
        }
        self.canvas = match degrees {
            90 => self.canvas.rotate_90()?,
            180 => self.canvas.rotate_180()?,
            270 => self.canvas.rotate_270()?,
            _ => unreachable!(),
        };
        self.selection = None;
        self.record_state(format!("rotate {degrees}°"));
        self.mark_modified();
        Ok(())
    }

    // ------------------------------------------------------------------
    // Undo / Redo (M4: restore layers from snapshot)
    // ------------------------------------------------------------------

    pub fn undo(&mut self) -> Result<String, PainterError> {
        let rr = self.history.undo().ok_or(PainterError::NothingToUndo)?;
        // Clone before dropping the history borrow
        let snap = rr.snapshot.clone();
        let layers_clone = rr.layers_state.cloned();
        drop(rr);
        self.canvas.restore(&snap);
        if let Some(ls) = layers_clone {
            self.restore_layers_from_state(&ls);
        }
        self.selection = None;
        self.mark_modified();
        Ok("Undo: restored previous state".into())
    }

    pub fn redo(&mut self) -> Result<String, PainterError> {
        let rr = self.history.redo().ok_or(PainterError::NothingToRedo)?;
        let snap = rr.snapshot.clone();
        let layers_clone = rr.layers_state.cloned();
        drop(rr);
        self.canvas.restore(&snap);
        if let Some(ls) = layers_clone {
            self.restore_layers_from_state(&ls);
        }
        self.selection = None;
        self.mark_modified();
        Ok("Redo: restored next state".into())
    }

    /// Restore the layer stack from a `LayersState` snapshot.
    fn restore_layers_from_state(&mut self, state: &LayersState) {
        self.layers.clear();
        for ls in &state.layers {
            let mut layer = Layer::new(ls.name.clone(), state.width, state.height).unwrap();
            layer.restore(ls);
            self.layers.push(layer);
        }
        self.active_layer = state.active_layer.min(self.layers.len().saturating_sub(1));
    }

    // ------------------------------------------------------------------
    // Layer management (Milestone 4)
    // ------------------------------------------------------------------

    /// Get the number of layers.
    pub fn layer_count(&self) -> usize {
        self.layers.len()
    }

    /// Create a new raster layer above the current active layer.
    /// Returns the new layer's index.
    pub fn create_layer(&mut self, name: String) -> Result<usize, PainterError> {
        let w = self.canvas.width();
        let h = self.canvas.height();
        let layer = Layer::new(name.clone(), w, h)?;
        let insert_at = (self.active_layer + 1).min(self.layers.len());
        self.layers.insert(insert_at, layer);
        self.active_layer = insert_at;
        self.recomposite()?;
        self.record_state(format!("create layer '{name}'"));
        self.mark_modified();
        Ok(insert_at)
    }

    /// Delete the layer at the given index (0-based).
    /// Cannot delete the last remaining layer.
    pub fn delete_layer(&mut self, index: usize) -> Result<(), PainterError> {
        if index >= self.layers.len() {
            return Err(PainterError::LayerIndexOutOfBounds { index, total: self.layers.len() });
        }
        if self.layers.len() <= 1 {
            return Err(PainterError::CannotDeleteLastLayer);
        }
        let name = self.layers[index].name.clone();
        self.layers.remove(index);
        if self.active_layer >= self.layers.len() {
            self.active_layer = self.layers.len() - 1;
        }
        self.recomposite()?;
        self.record_state(format!("delete layer '{name}'"));
        self.mark_modified();
        Ok(())
    }

    /// Duplicate the layer at the given index. New layer is inserted above it.
    /// Returns the new layer's index.
    pub fn duplicate_layer(&mut self, index: usize) -> Result<usize, PainterError> {
        if index >= self.layers.len() {
            return Err(PainterError::LayerIndexOutOfBounds { index, total: self.layers.len() });
        }
        let mut dup = self.layers[index].clone();
        dup.name = format!("{} copy", dup.name);
        let insert_at = (index + 1).min(self.layers.len());
        self.layers.insert(insert_at, dup);
        self.active_layer = insert_at;
        self.recomposite()?;
        self.record_state(format!("duplicate layer at index {index}"));
        self.mark_modified();
        Ok(insert_at)
    }

    /// Rename the layer at the given index.
    pub fn rename_layer(&mut self, index: usize, new_name: String) -> Result<(), PainterError> {
        if index >= self.layers.len() {
            return Err(PainterError::LayerIndexOutOfBounds { index, total: self.layers.len() });
        }
        let old = self.layers[index].name.clone();
        self.layers[index].name = new_name.clone();
        self.recomposite()?;
        self.record_state(format!("rename layer '{old}' → '{new_name}'"));
        self.mark_modified();
        Ok(())
    }

    /// Move a layer from `from_index` to `to_index` (both 0-based).
    pub fn reorder_layer(&mut self, from_index: usize, to_index: usize) -> Result<(), PainterError> {
        let len = self.layers.len();
        if from_index >= len || to_index >= len {
            return Err(PainterError::LayerIndexOutOfBounds {
                index: if from_index >= len { from_index } else { to_index },
                total: len,
            });
        }
        let layer = self.layers.remove(from_index);
        self.layers.insert(to_index, layer);
        // Adjust active layer
        if self.active_layer == from_index {
            self.active_layer = to_index;
        } else if from_index < self.active_layer && to_index >= self.active_layer {
            self.active_layer = self.active_layer.saturating_sub(1);
        } else if from_index > self.active_layer && to_index <= self.active_layer {
            self.active_layer += 1;
        }
        self.recomposite()?;
        self.record_state(format!("reorder layer {from_index} → {to_index}"));
        self.mark_modified();
        Ok(())
    }

    /// Set the active layer by index.
    pub fn set_active_layer(&mut self, index: usize) -> Result<(), PainterError> {
        if index >= self.layers.len() {
            return Err(PainterError::LayerIndexOutOfBounds { index, total: self.layers.len() });
        }
        self.active_layer = index;
        Ok(())
    }

    /// Set the opacity of the layer at the given index (0.0 .. 1.0).
    pub fn set_layer_opacity(&mut self, index: usize, opacity: f32) -> Result<(), PainterError> {
        if index >= self.layers.len() {
            return Err(PainterError::LayerIndexOutOfBounds { index, total: self.layers.len() });
        }
        self.layers[index].opacity = opacity.clamp(0.0, 1.0);
        self.recomposite()?;
        self.record_state(format!("set layer {index} opacity {opacity}"));
        self.mark_modified();
        Ok(())
    }

    /// Set the visibility of the layer at the given index.
    pub fn set_layer_visible(&mut self, index: usize, visible: bool) -> Result<(), PainterError> {
        if index >= self.layers.len() {
            return Err(PainterError::LayerIndexOutOfBounds { index, total: self.layers.len() });
        }
        self.layers[index].visible = visible;
        self.recomposite()?;
        self.record_state(format!("set layer {index} visible={visible}"));
        self.mark_modified();
        Ok(())
    }

    /// Set the blend mode of the layer at the given index.
    pub fn set_layer_blend_mode(&mut self, index: usize, mode: BlendMode) -> Result<(), PainterError> {
        if index >= self.layers.len() {
            return Err(PainterError::LayerIndexOutOfBounds { index, total: self.layers.len() });
        }
        self.layers[index].blend_mode = mode;
        self.recomposite()?;
        self.record_state(format!("set layer {index} blend mode {mode:?}"));
        self.mark_modified();
        Ok(())
    }

    /// Create a mask for the layer at the given index.
    pub fn create_layer_mask(&mut self, index: usize) -> Result<(), PainterError> {
        if index >= self.layers.len() {
            return Err(PainterError::LayerIndexOutOfBounds { index, total: self.layers.len() });
        }
        self.layers[index].create_mask(Color::WHITE)?;
        self.recomposite()?;
        self.record_state(format!("create mask for layer {index}"));
        self.mark_modified();
        Ok(())
    }

    /// Edit a layer mask: set a pixel on the mask. White = visible, Black = hidden.
    pub fn edit_layer_mask(&mut self, index: usize, x: u32, y: u32, r: u8, g: u8, b: u8) -> Result<(), PainterError> {
        if index >= self.layers.len() {
            return Err(PainterError::LayerIndexOutOfBounds { index, total: self.layers.len() });
        }
        let layer = &mut self.layers[index];
        let mask = layer.mask.as_mut().ok_or_else(|| {
            PainterError::Other(format!("Layer {index} has no mask. Create one first."))
        })?;
        mask.set_pixel(x, y, Color::new(r, g, b, 255))?;
        self.recomposite()?;
        self.record_state(format!("edit mask for layer {index}"));
        self.mark_modified();
        Ok(())
    }

    /// Remove the mask from the layer at the given index.
    pub fn remove_layer_mask(&mut self, index: usize) -> Result<(), PainterError> {
        if index >= self.layers.len() {
            return Err(PainterError::LayerIndexOutOfBounds { index, total: self.layers.len() });
        }
        self.layers[index].remove_mask();
        self.recomposite()?;
        self.record_state(format!("remove mask for layer {index}"));
        self.mark_modified();
        Ok(())
    }

    /// Merge two adjacent layers (from bottom_layer downwards).
    /// `upper_index` is merged down into `lower_index`. Upper layer is removed.
    /// Returns the remaining layer index.
    pub fn merge_down(&mut self, upper_index: usize) -> Result<usize, PainterError> {
        if self.layers.len() < 2 {
            return Err(PainterError::CannotMergeFewerThanTwo);
        }
        if upper_index == 0 || upper_index >= self.layers.len() {
            return Err(PainterError::LayerIndexOutOfBounds { index: upper_index, total: self.layers.len() });
        }
        let lower_index = upper_index - 1;

        // Composite the two layers into the lower one
        let temp = vec![
            self.layers[lower_index].clone(),
            self.layers[upper_index].clone(),
        ];
        let merged = layer::composite_layers(
            self.canvas.width(),
            self.canvas.height(),
            &temp,
        )?;

        self.layers[lower_index].canvas = merged;
        self.layers[lower_index].opacity = 1.0;
        self.layers[lower_index].blend_mode = BlendMode::Normal;
        self.layers.remove(upper_index);
        if self.active_layer > lower_index {
            self.active_layer = self.active_layer.saturating_sub(1);
        }
        self.recomposite()?;
        self.record_state(format!("merge layers {lower_index}+{upper_index}"));
        self.mark_modified();
        Ok(lower_index)
    }

    /// Flatten all visible layers into a single layer.
    pub fn flatten_image(&mut self) -> Result<(), PainterError> {
        let w = self.canvas.width();
        let h = self.canvas.height();
        let flat = layer::composite_layers(w, h, &self.layers)?;
        let bg = Layer::from_canvas("Flattened".into(), flat);
        self.layers = vec![bg];
        self.active_layer = 0;
        self.recomposite()?;
        self.record_state("flatten image");
        self.mark_modified();
        Ok(())
    }

    /// Get info about all layers for API responses.
    pub fn layers_info(&self) -> Vec<serde_json::Value> {
        self.layers.iter().enumerate().map(|(i, l)| {
            serde_json::json!({
                "index": i,
                "name": l.name,
                "visible": l.visible,
                "opacity": (l.opacity * 100.0).round() as u32,
                "blend_mode": format!("{:?}", l.blend_mode),
                "width": l.width(),
                "height": l.height(),
                "has_mask": l.mask.is_some(),
                "is_active": i == self.active_layer,
            })
        }).collect()
    }

    // ------------------------------------------------------------------
    // Helpers
    // ------------------------------------------------------------------

    fn mark_modified(&mut self) {
        self.dirty = true;
        self.last_modified = Instant::now();
    }

    pub fn mark_saved(&mut self) {
        self.dirty = false;
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    pub fn elapsed_since_created(&self) -> std::time::Duration {
        self.created_at.elapsed()
    }
}

// ---------------------------------------------------------------------------
// SessionManager
// ---------------------------------------------------------------------------

/// Thread-safe manager for multiple editing sessions.
///
/// Sessions are keyed by a string ID (UUID v4).
#[derive(Debug, Default)]
pub struct SessionManager {
    sessions: HashMap<String, Session>,
}

impl SessionManager {
    pub fn new() -> Self {
        Self {
            sessions: HashMap::new(),
        }
    }

    pub fn create(&mut self, width: u32, height: u32, bg_color: Color) -> Result<&Session, PainterError> {
        let id = uuid::Uuid::new_v4().to_string();
        let session = Session::new(id.clone(), width, height, bg_color)?;
        self.sessions.insert(id.clone(), session);
        Ok(self.sessions.get(&id).unwrap())
    }

    pub fn create_from_canvas(&mut self, canvas: Canvas) -> &Session {
        let id = uuid::Uuid::new_v4().to_string();
        let session = Session::from_canvas(id.clone(), canvas);
        self.sessions.insert(id.clone(), session);
        self.sessions.get(&id).unwrap()
    }

    pub fn get(&self, id: &str) -> Option<&Session> {
        self.sessions.get(id)
    }

    pub fn get_mut(&mut self, id: &str) -> Option<&mut Session> {
        self.sessions.get_mut(id)
    }

    pub fn remove(&mut self, id: &str) -> Option<Session> {
        self.sessions.remove(id)
    }

    pub fn exists(&self, id: &str) -> bool {
        self.sessions.contains_key(id)
    }

    pub fn count(&self) -> usize {
        self.sessions.len()
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_session() {
        let session = Session::new("test-1".into(), 16, 16, Color::TRANSPARENT).unwrap();
        assert_eq!(session.canvas.width(), 16);
        assert_eq!(session.canvas.height(), 16);
        assert!(!session.history.can_undo());
        assert_eq!(session.history.history_info().total_entries, 1);
        assert!(session.selection.is_none());
    }

    #[test]
    fn test_session_pixel_with_undo() {
        let mut session = Session::new("test-2".into(), 4, 4, Color::BLACK).unwrap();
        assert_eq!(session.get_pixel(2, 2).unwrap(), Color::BLACK);

        session.set_pixel(2, 2, Color::WHITE).unwrap();
        assert_eq!(session.get_pixel(2, 2).unwrap(), Color::WHITE);

        session.set_pixel(0, 0, Color::new(255, 0, 0, 255)).unwrap();
        assert_eq!(session.get_pixel(0, 0).unwrap(), Color::new(255, 0, 0, 255));
        assert_eq!(session.get_pixel(2, 2).unwrap(), Color::WHITE);

        session.undo().unwrap();
        assert_eq!(session.get_pixel(2, 2).unwrap(), Color::WHITE);
        assert_eq!(session.get_pixel(0, 0).unwrap(), Color::BLACK);

        session.undo().unwrap();
        assert_eq!(session.get_pixel(2, 2).unwrap(), Color::BLACK);

        assert!(session.undo().is_err());

        session.redo().unwrap();
        assert_eq!(session.get_pixel(2, 2).unwrap(), Color::WHITE);
        assert_eq!(session.get_pixel(0, 0).unwrap(), Color::BLACK);

        session.redo().unwrap();
        assert_eq!(session.get_pixel(2, 2).unwrap(), Color::WHITE);
        assert_eq!(session.get_pixel(0, 0).unwrap(), Color::new(255, 0, 0, 255));

        assert!(session.redo().is_err());
    }

    #[test]
    fn test_session_manager() {
        let mut mgr = SessionManager::new();
        let s = mgr.create(8, 8, Color::WHITE).unwrap();
        let id = s.id.clone();

        assert!(mgr.exists(&id));
        assert_eq!(mgr.count(), 1);

        let s = mgr.get_mut(&id).unwrap();
        s.set_pixel(0, 0, Color::BLACK).unwrap();
        assert!(s.is_dirty());

        mgr.remove(&id);
        assert!(!mgr.exists(&id));
        assert_eq!(mgr.count(), 0);
    }

    // ---- M2: drawing with history ----

    #[test]
    fn test_session_flood_fill_with_undo() {
        let mut s = Session::new("ff".into(), 6, 6, Color::BLACK).unwrap();
        let red = Color::new(255, 0, 0, 255);
        let count = s.flood_fill(2, 2, red).unwrap();
        assert_eq!(count, 36);
        assert_eq!(s.get_pixel(0, 0).unwrap(), red);
        assert!(s.history.can_undo());
        s.undo().unwrap();
        assert_eq!(s.get_pixel(0, 0).unwrap(), Color::BLACK);
        s.redo().unwrap();
        assert_eq!(s.get_pixel(0, 0).unwrap(), red);
    }

    #[test]
    fn test_session_draw_line_with_undo() {
        let mut s = Session::new("line".into(), 8, 8, Color::WHITE).unwrap();
        s.draw_line(0, 0, 7, 7, Color::BLACK).unwrap();
        assert_eq!(s.get_pixel(0, 0).unwrap(), Color::BLACK);
        assert!(s.history.can_undo());
        s.undo().unwrap();
        assert_eq!(s.get_pixel(0, 0).unwrap(), Color::WHITE);
    }

    #[test]
    fn test_session_draw_rect_with_undo() {
        let mut s = Session::new("rect".into(), 8, 8, Color::WHITE).unwrap();
        s.draw_rect(2, 2, 3, 3, Color::BLACK, true).unwrap();
        assert_eq!(s.get_pixel(3, 3).unwrap(), Color::BLACK);
        s.undo().unwrap();
        assert_eq!(s.get_pixel(3, 3).unwrap(), Color::WHITE);
    }

    #[test]
    fn test_session_draw_circle_with_undo() {
        let mut s = Session::new("circle".into(), 8, 8, Color::WHITE).unwrap();
        s.draw_circle(4, 4, 2, Color::BLACK, true).unwrap();
        assert_eq!(s.get_pixel(4, 4).unwrap(), Color::BLACK);
        assert!(s.history.can_undo());
        s.undo().unwrap();
        assert_eq!(s.get_pixel(4, 4).unwrap(), Color::WHITE);
    }

    #[test]
    fn test_session_palette_integration() {
        let mut s = Session::new("pal".into(), 4, 4, Color::BLACK).unwrap();
        s.palette = Palette::default_pixel_art();
        s.set_pixel_by_index(0, 0, 2).unwrap();
        assert_eq!(s.get_pixel(0, 0).unwrap(), Color::new(255, 0, 0, 255));
        assert!(s.set_pixel_by_index(0, 0, 999).is_err());
    }

    // ---- M3: selection-aware drawing ----

    #[test]
    fn test_set_pixel_with_selection() {
        let mut s = Session::new("sel-pix".into(), 4, 4, Color::BLACK).unwrap();
        s.select_rect(1, 1, 2, 2).unwrap();
        assert_eq!(s.selection_info(), 4);

        // In selection → works
        s.set_pixel(1, 1, Color::WHITE).unwrap();
        assert_eq!(s.get_pixel(1, 1).unwrap(), Color::WHITE);

        // Outside selection → silently skipped
        s.set_pixel(0, 0, Color::WHITE).unwrap();
        assert_eq!(s.get_pixel(0, 0).unwrap(), Color::BLACK);
    }

    #[test]
    fn test_flood_fill_with_selection() {
        let mut s = Session::new("sel-ff".into(), 6, 6, Color::BLACK).unwrap();
        s.select_rect(1, 1, 4, 4).unwrap();

        let red = Color::new(255, 0, 0, 255);
        let count = s.flood_fill(2, 2, red).unwrap();
        // Only the 4x4 selection (16 pixels) should be filled
        assert_eq!(count, 16);
        assert_eq!(s.get_pixel(2, 2).unwrap(), red);
        // Corner pixels should remain black (outside selection)
        assert_eq!(s.get_pixel(0, 0).unwrap(), Color::BLACK);
    }

    #[test]
    fn test_draw_rect_with_selection() {
        let mut s = Session::new("sel-rect".into(), 8, 8, Color::WHITE).unwrap();
        // Select only top-left 4x4
        s.select_rect(0, 0, 4, 4).unwrap();

        // Draw a 6x6 rect that extends past selection
        let count = s.draw_rect(1, 1, 6, 6, Color::BLACK, true).unwrap();
        // Only pixels in the 4x4 selection should be affected
        assert!(count < 36);
        assert!(count > 0);
        assert_eq!(s.get_pixel(2, 2).unwrap(), Color::BLACK); // in selection
        assert_eq!(s.get_pixel(5, 5).unwrap(), Color::WHITE); // outside
    }

    #[test]
    fn test_draw_circle_with_selection() {
        let mut s = Session::new("sel-circle".into(), 10, 10, Color::WHITE).unwrap();
        s.select_rect(2, 2, 6, 6).unwrap();

        let count = s.draw_circle(5, 5, 3, Color::BLACK, true).unwrap();
        assert!(count > 0);
        // Center in selection → drawn
        assert_eq!(s.get_pixel(5, 5).unwrap(), Color::BLACK);
        // Corner outside selection → not drawn
        assert_eq!(s.get_pixel(0, 0).unwrap(), Color::WHITE);
    }

    #[test]
    fn test_draw_line_with_selection() {
        let mut s = Session::new("sel-line".into(), 8, 8, Color::WHITE).unwrap();
        s.select_rect(0, 0, 4, 8).unwrap(); // left half

        let count = s.draw_line(0, 0, 7, 7, Color::BLACK).unwrap();
        // Only pixels on the diagonal that fall within x < 4
        assert!(count > 0);
        assert!(count < 8);
        assert_eq!(s.get_pixel(0, 0).unwrap(), Color::BLACK);
        assert_eq!(s.get_pixel(7, 7).unwrap(), Color::WHITE); // outside selection
    }

    // ---- M3: selection operations ----

    #[test]
    fn test_select_all_deselect() {
        let mut s = Session::new("sad".into(), 4, 4, Color::WHITE).unwrap();
        let count = s.select_all();
        assert_eq!(count, 16);
        assert!(s.selection.is_some());
        s.deselect();
        assert!(s.selection.is_none());
        // Drawing without selection should work normally
        s.set_pixel(0, 0, Color::BLACK).unwrap();
        assert_eq!(s.get_pixel(0, 0).unwrap(), Color::BLACK);
    }

    #[test]
    fn test_invert_selection() {
        let mut s = Session::new("inv".into(), 4, 4, Color::WHITE).unwrap();
        s.select_rect(1, 1, 2, 2).unwrap();
        assert_eq!(s.selection_info(), 4);
        s.invert_selection().unwrap();
        assert_eq!(s.selection_info(), 12);
        assert!(!s.selection.as_ref().unwrap().is_selected(1, 1));
        assert!(s.selection.as_ref().unwrap().is_selected(0, 0));
    }

    #[test]
    fn test_modify_selection_add() {
        let mut s = Session::new("mod-add".into(), 4, 4, Color::WHITE).unwrap();
        s.select_rect(0, 0, 2, 2).unwrap(); // 4 pix
        s.modify_selection(2, 2, 2, 2, "add").unwrap(); // + 4 pix = 8
        assert_eq!(s.selection_info(), 8);
        assert!(s.selection.as_ref().unwrap().is_selected(0, 0));
        assert!(s.selection.as_ref().unwrap().is_selected(3, 3));
    }

    #[test]
    fn test_modify_selection_subtract() {
        let mut s = Session::new("mod-sub".into(), 4, 4, Color::WHITE).unwrap();
        s.select_rect(0, 0, 4, 4).unwrap(); // full 16
        s.modify_selection(1, 1, 2, 2, "subtract").unwrap(); // -4 = 12
        assert_eq!(s.selection_info(), 12);
        assert!(s.selection.as_ref().unwrap().is_selected(0, 0));
        assert!(!s.selection.as_ref().unwrap().is_selected(1, 1));
    }

    #[test]
    fn test_modify_selection_intersect() {
        let mut s = Session::new("mod-inter".into(), 4, 4, Color::WHITE).unwrap();
        s.select_rect(0, 0, 3, 3).unwrap(); // 9 pix
        s.modify_selection(1, 1, 3, 3, "intersect").unwrap(); // intersection = 2x2 = 4
        assert_eq!(s.selection_info(), 4);
        assert!(!s.selection.as_ref().unwrap().is_selected(0, 0));
        assert!(s.selection.as_ref().unwrap().is_selected(1, 1));
    }

    // ---- M3: transforms ----

    #[test]
    fn test_flip_horizontal() {
        let mut s = Session::new("fliph".into(), 4, 4, Color::TRANSPARENT).unwrap();
        s.set_pixel(0, 0, Color::WHITE).unwrap();
        s.flip_horizontal().unwrap();
        assert_eq!(s.get_pixel(3, 0).unwrap(), Color::WHITE);
        assert_eq!(s.get_pixel(0, 0).unwrap(), Color::TRANSPARENT);
    }

    #[test]
    fn test_flip_vertical() {
        let mut s = Session::new("flipv".into(), 4, 4, Color::TRANSPARENT).unwrap();
        s.set_pixel(0, 0, Color::WHITE).unwrap();
        s.flip_vertical().unwrap();
        assert_eq!(s.get_pixel(0, 3).unwrap(), Color::WHITE);
        assert_eq!(s.get_pixel(0, 0).unwrap(), Color::TRANSPARENT);
    }

    #[test]
    fn test_rotate_90() {
        let mut s = Session::new("rot90".into(), 4, 2, Color::TRANSPARENT).unwrap();
        s.set_pixel(0, 0, Color::WHITE).unwrap();
        s.rotate_canvas(90).unwrap();
        // After 90° CW: (0,0) on 4×2 → (H-1-0, 0) = (1, 0) on 2×4
        assert_eq!(s.canvas.width(), 2);
        assert_eq!(s.canvas.height(), 4);
        assert_eq!(s.get_pixel(1, 0).unwrap(), Color::WHITE);
    }

    #[test]
    fn test_rotate_180() {
        let mut s = Session::new("rot180".into(), 4, 4, Color::TRANSPARENT).unwrap();
        s.set_pixel(0, 0, Color::WHITE).unwrap();
        s.rotate_canvas(180).unwrap();
        assert_eq!(s.canvas.width(), 4);
        assert_eq!(s.canvas.height(), 4);
        assert_eq!(s.get_pixel(3, 3).unwrap(), Color::WHITE);
    }

    #[test]
    fn test_rotate_270() {
        let mut s = Session::new("rot270".into(), 4, 2, Color::TRANSPARENT).unwrap();
        s.set_pixel(0, 0, Color::WHITE).unwrap();
        s.rotate_canvas(270).unwrap();
        // 270° CW: (0,0) on 4×2 → (0, W-1-0) = (0, 3) on 2×4
        assert_eq!(s.canvas.width(), 2);
        assert_eq!(s.canvas.height(), 4);
        assert_eq!(s.get_pixel(0, 3).unwrap(), Color::WHITE);
    }

    #[test]
    fn test_crop() {
        let mut s = Session::new("crop".into(), 8, 8, Color::WHITE).unwrap();
        s.set_pixel(3, 3, Color::BLACK).unwrap();
        s.crop_canvas(2, 2, 4, 4).unwrap();
        assert_eq!(s.canvas.width(), 4);
        assert_eq!(s.canvas.height(), 4);
        // (3,3) in original = (1,1) in cropped
        assert_eq!(s.get_pixel(1, 1).unwrap(), Color::BLACK);
    }

    #[test]
    fn test_scale() {
        let mut s = Session::new("scale".into(), 2, 2, Color::WHITE).unwrap();
        s.set_pixel(0, 0, Color::BLACK).unwrap();
        s.scale_canvas(4, 4).unwrap();
        assert_eq!(s.canvas.width(), 4);
        assert_eq!(s.canvas.height(), 4);
        // Nearest-neighbor: 2x2→4x4: (0,0) maps to top-left quadrant
        assert_eq!(s.get_pixel(0, 0).unwrap(), Color::BLACK);
        assert_eq!(s.get_pixel(0, 1).unwrap(), Color::BLACK);
        assert_eq!(s.get_pixel(1, 0).unwrap(), Color::BLACK);
        assert_eq!(s.get_pixel(1, 1).unwrap(), Color::BLACK);
        // Bottom-right should be white
        assert_eq!(s.get_pixel(3, 3).unwrap(), Color::WHITE);
    }

    #[test]
    fn test_undo_clears_selection() {
        let mut s = Session::new("undo-sel".into(), 4, 4, Color::WHITE).unwrap();
        s.set_pixel(0, 0, Color::BLACK).unwrap();
        s.select_rect(0, 0, 2, 2).unwrap();
        assert!(s.selection.is_some());
        s.undo().unwrap();
        assert!(s.selection.is_none());
    }

    // ---- M4: layer operations ----

    #[test]
    fn test_create_layer() {
        let mut s = Session::new("l1".into(), 8, 8, Color::WHITE).unwrap();
        assert_eq!(s.layer_count(), 1);
        assert_eq!(s.active_layer, 0);

        let idx = s.create_layer("Foreground".into()).unwrap();
        assert_eq!(idx, 1);
        assert_eq!(s.layer_count(), 2);
        assert_eq!(s.active_layer, 1);
        assert_eq!(s.layers[1].name, "Foreground");
    }

    #[test]
    fn test_delete_layer() {
        let mut s = Session::new("l2".into(), 8, 8, Color::WHITE).unwrap();
        s.create_layer("Layer 1".into()).unwrap();
        s.create_layer("Layer 2".into()).unwrap();
        assert_eq!(s.layer_count(), 3);

        // Delete middle layer
        s.delete_layer(1).unwrap();
        assert_eq!(s.layer_count(), 2);
        assert_eq!(s.layers[0].name, "Background");
        assert_eq!(s.layers[1].name, "Layer 2");

        // Cannot delete last layer
        s.delete_layer(0).unwrap();
        assert_eq!(s.layer_count(), 1);
        assert!(s.delete_layer(0).is_err());
    }

    #[test]
    fn test_duplicate_layer() {
        let mut s = Session::new("l3".into(), 8, 8, Color::WHITE).unwrap();
        s.set_pixel(0, 0, Color::BLACK).unwrap();
        let idx = s.duplicate_layer(0).unwrap();
        assert_eq!(idx, 1);
        assert_eq!(s.layer_count(), 2);
        assert_eq!(s.layers[1].name, "Background copy");
        // Duplicate should have same pixel
        assert_eq!(s.layers[1].canvas.get_pixel(0, 0).unwrap(), Color::BLACK);
    }

    #[test]
    fn test_rename_layer() {
        let mut s = Session::new("l4".into(), 8, 8, Color::WHITE).unwrap();
        s.rename_layer(0, "BG Layer".into()).unwrap();
        assert_eq!(s.layers[0].name, "BG Layer");
    }

    #[test]
    fn test_reorder_layer() {
        let mut s = Session::new("l5".into(), 8, 8, Color::WHITE).unwrap();
        s.create_layer("A".into()).unwrap();  // index 1
        s.create_layer("B".into()).unwrap();  // index 2

        // Move B from 2 to 1
        s.reorder_layer(2, 1).unwrap();
        assert_eq!(s.layers[0].name, "Background");
        assert_eq!(s.layers[1].name, "B");
        assert_eq!(s.layers[2].name, "A");
    }

    #[test]
    fn test_set_active_layer() {
        let mut s = Session::new("l6".into(), 8, 8, Color::WHITE).unwrap();
        s.create_layer("Layer A".into()).unwrap();
        s.create_layer("Layer B".into()).unwrap();
        s.set_active_layer(1).unwrap();
        assert_eq!(s.active_layer, 1);

        // Draw on active layer (index 1 = "Layer A")
        s.set_pixel(3, 3, Color::BLACK).unwrap();
        // Layer A canvas should have the pixel
        assert_eq!(s.layers[1].canvas.get_pixel(3, 3).unwrap(), Color::BLACK);
        // Background layer should not
        assert_eq!(s.layers[0].canvas.get_pixel(3, 3).unwrap(), Color::WHITE);
        // Composite should show the pixel
        assert_eq!(s.get_pixel(3, 3).unwrap(), Color::BLACK);
    }

    #[test]
    fn test_layer_opacity() {
        let mut s = Session::new("l7".into(), 4, 4, Color::BLACK).unwrap();
        let idx = s.create_layer("Overlay".into()).unwrap();
        s.set_active_layer(idx).unwrap();
        // Fill overlay with white
        s.draw_rect(0, 0, 4, 4, Color::WHITE, true).unwrap();
        assert_eq!(s.get_pixel(2, 2).unwrap(), Color::WHITE);

        // Set opacity to 0.5 — should blend
        s.set_layer_opacity(idx, 0.5).unwrap();
        let px = s.get_pixel(2, 2).unwrap();
        // 50% white over black → gray
        assert!(px.r >= 100 && px.r <= 160);
    }

    #[test]
    fn test_layer_visibility() {
        let mut s = Session::new("l8".into(), 4, 4, Color::BLACK).unwrap();
        let idx = s.create_layer("Hidden".into()).unwrap();
        s.set_active_layer(idx).unwrap();
        s.draw_rect(0, 0, 4, 4, Color::WHITE, true).unwrap();

        // Hide the white overlay
        s.set_layer_visible(idx, false).unwrap();
        // Composite should show background (black)
        assert_eq!(s.get_pixel(2, 2).unwrap(), Color::BLACK);

        // Show it again
        s.set_layer_visible(idx, true).unwrap();
        assert_eq!(s.get_pixel(2, 2).unwrap(), Color::WHITE);
    }

    #[test]
    fn test_layer_blend_mode() {
        let mut s = Session::new("l9".into(), 4, 4, Color::new(255, 255, 255, 255)).unwrap();
        let idx = s.create_layer("Multiply".into()).unwrap();
        s.set_active_layer(idx).unwrap();
        // Fill with 50% gray
        s.draw_rect(0, 0, 4, 4, Color::new(128, 128, 128, 255), true).unwrap();
        // Normal mode: gray over white = gray
        assert_eq!(s.get_pixel(2, 2).unwrap(), Color::new(128, 128, 128, 255));

        // Multiply mode: gray × white = gray (128,128,128)
        s.set_layer_blend_mode(idx, BlendMode::Multiply).unwrap();
        assert_eq!(s.get_pixel(2, 2).unwrap(), Color::new(128, 128, 128, 255));
    }

    #[test]
    fn test_layer_mask() {
        let mut s = Session::new("l10".into(), 4, 4, Color::BLACK).unwrap();
        let idx = s.create_layer("Masked".into()).unwrap();
        s.set_active_layer(idx).unwrap();
        s.draw_rect(0, 0, 4, 4, Color::WHITE, true).unwrap();

        // Create mask and hide some pixels
        s.create_layer_mask(idx).unwrap();
        // Mask is initially all white (fully visible)
        // Edit mask at (3,3) to black — hides that pixel
        s.edit_layer_mask(idx, 3, 3, 0, 0, 0).unwrap();

        // (3,3) should show background (black) because mask blocks it
        assert_eq!(s.get_pixel(3, 3).unwrap(), Color::new(0, 0, 0, 255));
        // (0,0) should still be white (mask allows)
        assert_eq!(s.get_pixel(0, 0).unwrap(), Color::new(255, 255, 255, 255));

        // Remove mask — pixel should be visible again
        s.remove_layer_mask(idx).unwrap();
        assert_eq!(s.get_pixel(3, 3).unwrap(), Color::new(255, 255, 255, 255));
    }

    #[test]
    fn test_merge_layers() {
        let mut s = Session::new("l11".into(), 4, 4, Color::BLACK).unwrap();
        s.create_layer("Upper".into()).unwrap();
        s.set_active_layer(1).unwrap();
        s.draw_rect(1, 1, 2, 2, Color::WHITE, true).unwrap();
        // Composite: black bg + white rect on layer 1
        assert_eq!(s.get_pixel(1, 1).unwrap(), Color::WHITE);

        // Merge layer 1 down into layer 0
        let idx = s.merge_down(1).unwrap();
        assert_eq!(idx, 0);
        assert_eq!(s.layer_count(), 1);
        // After merge, the pixel should still be white
        assert_eq!(s.get_pixel(1, 1).unwrap(), Color::WHITE);
    }

    #[test]
    fn test_flatten_image() {
        let mut s = Session::new("l12".into(), 4, 4, Color::BLACK).unwrap();
        s.create_layer("A".into()).unwrap();
        s.create_layer("B".into()).unwrap();
        s.flatten_image().unwrap();
        assert_eq!(s.layer_count(), 1);
        assert_eq!(s.active_layer, 0);
        assert_eq!(s.layers[0].name, "Flattened");
    }

    #[test]
    fn test_layers_undo_redo() {
        let mut s = Session::new("l13".into(), 4, 4, Color::BLACK).unwrap();
        s.set_pixel(0, 0, Color::WHITE).unwrap();
        s.create_layer("New".into()).unwrap();
        assert_eq!(s.layer_count(), 2);

        // Undo layer creation
        s.undo().unwrap();
        assert_eq!(s.layer_count(), 1);

        // Undo pixel change
        s.undo().unwrap();
        assert_eq!(s.get_pixel(0, 0).unwrap(), Color::BLACK);

        // Redo pixel change
        s.redo().unwrap();
        assert_eq!(s.get_pixel(0, 0).unwrap(), Color::WHITE);

        // Redo layer creation
        s.redo().unwrap();
        assert_eq!(s.layer_count(), 2);
    }

    #[test]
    fn test_multi_layer_composite() {
        let mut s = Session::new("l14".into(), 4, 4, Color::new(255, 0, 0, 255)).unwrap();
        // Layer 0: red bg

        let idx1 = s.create_layer("Green rect".into()).unwrap();
        s.set_active_layer(idx1).unwrap();
        s.draw_rect(0, 0, 4, 2, Color::new(0, 255, 0, 255), true).unwrap();

        let idx2 = s.create_layer("Blue dot".into()).unwrap();
        s.set_active_layer(idx2).unwrap();
        s.set_pixel(2, 2, Color::new(0, 0, 255, 255)).unwrap();

        // Top half: green over red = green
        assert_eq!(s.get_pixel(1, 0).unwrap(), Color::new(0, 255, 0, 255));
        // Bottom half: red
        assert_eq!(s.get_pixel(1, 3).unwrap(), Color::new(255, 0, 0, 255));
        // Blue dot at (2,2)
        assert_eq!(s.get_pixel(2, 2).unwrap(), Color::new(0, 0, 255, 255));
    }

    #[test]
    fn test_create_layer_mask_no_mask_error() {
        let mut s = Session::new("l15".into(), 4, 4, Color::WHITE).unwrap();
        // Try to edit mask on layer without mask
        let err = s.edit_layer_mask(0, 0, 0, 255, 255, 255);
        assert!(err.is_err());
    }
}
