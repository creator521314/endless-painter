use crate::canvas::{Canvas, CanvasSnapshot};
use crate::layer::LayersState;

// ---------------------------------------------------------------------------
// History
// ---------------------------------------------------------------------------

/// A multi-step undo/redo history based on canvas snapshots + optional
/// layer-stack snapshots.
///
/// ## Design
///
/// - `entries` stores checkpoints of the canvas state **after** each
///   meaningful point (creation, successful modifications).
/// - `position` is the index of the currently active checkpoint.
/// - The canvas is always restored from `entries[position]`.
///
/// ```text
/// // After session creation + 2 modifications:
/// entries:  [E0,     E1,       E2       ]
///            ↑S0     ↑S1       ↑S2
/// position = 2  → canvas = S2 (latest)
///
/// undo → position = 1, restore E1 → canvas = S1
/// undo → position = 0, restore E0 → canvas = S0 (initial)
/// undo → None (at oldest state)
///
/// redo → position = 1, restore E1 → canvas = S1
/// redo → position = 2, restore E2 → canvas = S2
/// redo → None (at newest state)
/// ```
///
/// ## Layer snapshots (M4)
/// Each entry may optionally carry a `LayersState` snapshot. When present,
/// undo/redo returns it alongside the canvas snapshot so the session can
/// restore the full layer stack.
///
/// ## Record semantics
/// - `record(desc, canvas)` **appends** a new checkpoint representing the
///   current canvas state **after** a successful operation.
/// - If `position` is not at the tip (user has undone some steps), all
///   entries after `position + 1` are discarded before appending
///   (branch-and-commit semantics).
///
/// ## Limits
/// - `max_entries` caps the total history length. When exceeded the oldest
///   entries are dropped from the front and `position` is adjusted.
#[derive(Debug, Clone)]
pub struct History {
    entries: Vec<HistoryEntry>,
    /// Index of the currently active checkpoint in `entries`.
    position: usize,
    max_entries: usize,
}

#[derive(Debug, Clone)]
struct HistoryEntry {
    description: String,
    snapshot: CanvasSnapshot,
    /// Full layer-stack state (Milestone 4). Present when the session
    /// has layers and the operation affected layer state.
    layers_state: Option<LayersState>,
}

/// Result of an undo or redo operation.
#[derive(Debug)]
pub struct RestoreResult<'a> {
    /// Canvas state to restore (always present).
    pub snapshot: &'a CanvasSnapshot,
    /// Layer stack state (present when layers were active).
    pub layers_state: Option<&'a LayersState>,
}

impl History {
    /// Create a new history with a maximum capacity.
    pub fn new(max_entries: usize) -> Self {
        Self {
            entries: Vec::new(),
            position: 0, // will be set on first record
            max_entries: max_entries.max(1),
        }
    }

    /// Record the current canvas state as a new checkpoint.
    ///
    /// Call this **after** a successful operation.
    pub fn record(&mut self, description: impl Into<String>, canvas: &Canvas) {
        self.record_inner(description, canvas, None);
    }

    /// Record canvas + layers state as a new checkpoint.
    pub fn record_with_layers(
        &mut self,
        description: impl Into<String>,
        canvas: &Canvas,
        layers_state: LayersState,
    ) {
        self.record_inner(description, canvas, Some(layers_state));
    }

    fn record_inner(
        &mut self,
        description: impl Into<String>,
        canvas: &Canvas,
        layers_state: Option<LayersState>,
    ) {
        let snap = canvas.snapshot();

        // If we're not at the tip, discard the redo entries.
        if self.position + 1 < self.entries.len() {
            self.entries.truncate(self.position + 1);
        }

        self.entries.push(HistoryEntry {
            description: description.into(),
            snapshot: snap,
            layers_state,
        });
        self.position = self.entries.len() - 1;

        // Enforce capacity — drop oldest entries
        while self.entries.len() > self.max_entries {
            self.entries.remove(0);
            self.position = self.position.saturating_sub(1);
        }
    }

    /// Record the initial state (for use right after canvas creation/load).
    /// Different from `record` because it's required even before any
    /// modifications, to establish the baseline checkpoint.
    pub fn record_initial(&mut self, description: impl Into<String>, canvas: &Canvas) {
        assert!(self.entries.is_empty(), "record_initial called on non-empty history");
        self.record(description, canvas);
    }

    /// Record initial state with layer info.
    pub fn record_initial_with_layers(
        &mut self,
        description: impl Into<String>,
        canvas: &Canvas,
        layers_state: LayersState,
    ) {
        assert!(self.entries.is_empty(), "record_initial called on non-empty history");
        self.record_with_layers(description, canvas, layers_state);
    }

    /// Undo the last modification.
    /// Returns the state to restore, or `None` if at the oldest state.
    pub fn undo(&mut self) -> Option<RestoreResult<'_>> {
        if self.position == 0 {
            return None;
        }
        self.position -= 1;
        Some(RestoreResult {
            snapshot: &self.entries[self.position].snapshot,
            layers_state: self.entries[self.position].layers_state.as_ref(),
        })
    }

    /// Redo a previously undone modification.
    /// Returns the state to restore, or `None` if at the newest state.
    pub fn redo(&mut self) -> Option<RestoreResult<'_>> {
        if self.position + 1 >= self.entries.len() {
            return None;
        }
        self.position += 1;
        Some(RestoreResult {
            snapshot: &self.entries[self.position].snapshot,
            layers_state: self.entries[self.position].layers_state.as_ref(),
        })
    }

    /// Whether undo is available.
    pub fn can_undo(&self) -> bool {
        self.position > 0
    }

    /// Whether redo is available.
    pub fn can_redo(&self) -> bool {
        self.position + 1 < self.entries.len()
    }

    /// Return human-readable info about the history state.
    pub fn history_info(&self) -> HistoryInfo {
        let total = self.entries.len();
        let undo_count = self.position;
        let redo_count = total.saturating_sub(self.position + 1);

        let undo_descriptions: Vec<String> = self.entries[..=self.position]
            .iter()
            .map(|e| e.description.clone())
            .rev()
            .collect();

        let redo_descriptions: Vec<String> = self.entries[self.position + 1..]
            .iter()
            .map(|e| e.description.clone())
            .collect();

        HistoryInfo {
            total_entries: total,
            undo_count,
            redo_count,
            undo_descriptions,
            redo_descriptions,
        }
    }
}

impl Default for History {
    fn default() -> Self {
        Self::new(100)
    }
}

/// Public read-only info about the history state.
#[derive(Debug, Clone, serde::Serialize)]
pub struct HistoryInfo {
    pub total_entries: usize,
    pub undo_count: usize,
    pub redo_count: usize,
    pub undo_descriptions: Vec<String>,
    pub redo_descriptions: Vec<String>,
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canvas::{Canvas, Color};

    fn test_canvas() -> Canvas {
        Canvas::new(2, 2, Color::TRANSPARENT).unwrap()
    }

    #[test]
    fn test_undo_redo_basic() {
        let mut canvas = test_canvas();
        let mut history = History::new(10);

        // Initial checkpoint
        history.record_initial("initial", &canvas);

        // Op 1: set (0,0) to white
        canvas.set_pixel(0, 0, Color::WHITE).unwrap();
        history.record("set white", &canvas);

        // Op 2: set (1,1) to black
        canvas.set_pixel(1, 1, Color::BLACK).unwrap();
        history.record("set black", &canvas);

        // Current: white at (0,0), black at (1,1)
        assert_eq!(canvas.get_pixel(0, 0).unwrap(), Color::WHITE);
        assert_eq!(canvas.get_pixel(1, 1).unwrap(), Color::BLACK);

        // Undo 1: back to "set white" = white at (0,0) only
        let rr = history.undo().unwrap();
        canvas.restore(rr.snapshot);
        assert_eq!(canvas.get_pixel(0, 0).unwrap(), Color::WHITE);
        assert_eq!(canvas.get_pixel(1, 1).unwrap(), Color::TRANSPARENT);

        // Undo 2: back to "initial" = transparent
        let rr = history.undo().unwrap();
        canvas.restore(rr.snapshot);
        assert_eq!(canvas.get_pixel(0, 0).unwrap(), Color::TRANSPARENT);

        // Undo 3: nothing more
        assert!(history.undo().is_none());

        // Redo 1: "set white" = white at (0,0)
        let rr = history.redo().unwrap();
        canvas.restore(rr.snapshot);
        assert_eq!(canvas.get_pixel(0, 0).unwrap(), Color::WHITE);
        assert_eq!(canvas.get_pixel(1, 1).unwrap(), Color::TRANSPARENT);

        // Redo 2: "set black" = white + black
        let rr = history.redo().unwrap();
        canvas.restore(rr.snapshot);
        assert_eq!(canvas.get_pixel(0, 0).unwrap(), Color::WHITE);
        assert_eq!(canvas.get_pixel(1, 1).unwrap(), Color::BLACK);

        // Redo 3: nothing more
        assert!(history.redo().is_none());
    }

    #[test]
    fn test_branch_discard() {
        let mut canvas = test_canvas();
        let mut history = History::new(10);

        history.record_initial("initial", &canvas);

        canvas.set_pixel(0, 0, Color::WHITE).unwrap();
        history.record("a", &canvas);

        canvas.set_pixel(1, 0, Color::WHITE).unwrap();
        history.record("b", &canvas);

        // Undo to "a"
        history.undo();
        // Now record a new state — "b" should be discarded
        canvas.set_pixel(0, 1, Color::BLACK).unwrap();
        history.record("c", &canvas);

        let info = history.history_info();
        // entries: [initial, a, c] — "b" discarded
        assert_eq!(info.total_entries, 3);
        assert_eq!(info.redo_count, 0);
    }

    #[test]
    fn test_capacity_enforcement() {
        let canvas = test_canvas();
        let mut history = History::new(3);
        history.record_initial("init", &canvas);

        for i in 0..5 {
            history.record(&format!("step {}", i), &canvas);
        }

        let info = history.history_info();
        assert!(info.total_entries <= 3);
    }

    #[test]
    fn test_cannot_undo_at_start() {
        let canvas = test_canvas();
        let mut history = History::new(10);
        history.record_initial("init", &canvas);
        // position = 0, cannot undo past the initial state
        assert!(!history.can_undo());
        assert!(history.undo().is_none());
    }

    #[test]
    fn test_can_redo_after_full_undo() {
        let canvas = test_canvas();
        let mut history = History::new(10);
        history.record_initial("init", &canvas);
        // position = 0, cannot redo (only initial state)
        assert!(!history.can_redo());
        assert!(history.redo().is_none());
    }
}
