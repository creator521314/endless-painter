use std::collections::HashMap;
use std::time::Instant;

use crate::canvas::{Canvas, Color};
use crate::error::PainterError;
use crate::history::History;

// ---------------------------------------------------------------------------
// Session
// ---------------------------------------------------------------------------

/// An editing session holding a canvas, history, and metadata.
///
/// All mutating operations on the canvas should go through the `Session`
/// so that history snapshots are automatically recorded.
///
/// # Future extensibility
/// - `layers: Vec<Layer>` — added in Milestone 4
/// - `selection: Option<Selection>` — added in Milestone 3
/// - `palette: Palette` — added in Milestone 2
/// - `frames: Vec<Frame>` — added in Milestone 5
#[derive(Debug, Clone)]
pub struct Session {
    pub id: String,
    pub canvas: Canvas,
    pub history: History,
    pub dirty: bool,
    created_at: Instant,
    last_modified: Instant,
}

impl Session {
    /// Create a new session with a canvas of the given dimensions.
    pub fn new(id: String, width: u32, height: u32, bg_color: Color) -> Result<Self, PainterError> {
        let canvas = Canvas::new(width, height, bg_color)?;
        let mut history = History::default();
        history.record_initial(format!("create canvas {width}x{height}"), &canvas);

        Ok(Self {
            id,
            canvas,
            history,
            dirty: false,
            created_at: Instant::now(),
            last_modified: Instant::now(),
        })
    }

    /// Create a session from an existing canvas (e.g. loaded from a file).
    pub fn from_canvas(id: String, canvas: Canvas) -> Self {
        let mut history = History::default();
        history.record_initial("load image", &canvas);

        Self {
            id,
            canvas,
            history,
            dirty: false,
            created_at: Instant::now(),
            last_modified: Instant::now(),
        }
    }

    // ------------------------------------------------------------------
    // Pixel operations (with history)
    // ------------------------------------------------------------------

    /// Set a pixel color, recording the new state for undo.
    ///
    /// Validates bounds *before* any modification so that failed
    /// operations do not pollute the history.
    pub fn set_pixel(&mut self, x: u32, y: u32, color: Color) -> Result<(), PainterError> {
        // Validate bounds first — don't record history for operations that will fail.
        self.canvas.get_pixel(x, y)?;
        // Modify the canvas.
        self.canvas.set_pixel(x, y, color)?;
        // Record the new state **after** successful modification.
        self.history
            .record(format!("set pixel ({x}, {y})"), &self.canvas);
        self.mark_modified();
        Ok(())
    }

    /// Get a pixel color (read-only, no history).
    pub fn get_pixel(&self, x: u32, y: u32) -> Result<Color, PainterError> {
        self.canvas.get_pixel(x, y)
    }

    // ------------------------------------------------------------------
    // Undo / Redo
    // ------------------------------------------------------------------

    pub fn undo(&mut self) -> Result<String, PainterError> {
        let snap = self
            .history
            .undo()
            .ok_or(PainterError::NothingToUndo)?;
        self.canvas.restore(snap);
        self.mark_modified();
        Ok(format!("Undo: restored previous state"))
    }

    pub fn redo(&mut self) -> Result<String, PainterError> {
        let snap = self
            .history
            .redo()
            .ok_or(PainterError::NothingToRedo)?;
        self.canvas.restore(snap);
        self.mark_modified();
        Ok(format!("Redo: restored next state"))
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
/// The manager is designed to be shared behind `Arc<Mutex<>>`
/// (or `Arc<tokio::sync::Mutex<>>`) for async access.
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
        // After record_initial: 1 entry (the baseline), but can't undo past it.
        assert!(!session.history.can_undo());
        assert_eq!(session.history.history_info().total_entries, 1);
    }

    #[test]
    fn test_session_pixel_with_undo() {
        let mut session = Session::new("test-2".into(), 4, 4, Color::BLACK).unwrap();
        // After record_initial: entries = [E0(all black)], pos = 0
        assert_eq!(session.get_pixel(2, 2).unwrap(), Color::BLACK);

        // Set pixel: entries = [E0, E1(white at 2,2)], pos = 1
        session.set_pixel(2, 2, Color::WHITE).unwrap();
        assert_eq!(session.get_pixel(2, 2).unwrap(), Color::WHITE);

        // Set another pixel: entries = [E0, E1, E2(white + red)], pos = 2
        session.set_pixel(0, 0, Color::new(255, 0, 0, 255)).unwrap();
        assert_eq!(session.get_pixel(0, 0).unwrap(), Color::new(255, 0, 0, 255));
        assert_eq!(session.get_pixel(2, 2).unwrap(), Color::WHITE);

        // Undo 1: pos=1, canvas=E1 (white at 2,2, rest black)
        session.undo().unwrap();
        assert_eq!(session.get_pixel(2, 2).unwrap(), Color::WHITE);
        assert_eq!(session.get_pixel(0, 0).unwrap(), Color::BLACK);

        // Undo 2: pos=0, canvas=E0 (all black)
        session.undo().unwrap();
        assert_eq!(session.get_pixel(2, 2).unwrap(), Color::BLACK);

        // Undo 3: nothing more to undo (at oldest state)
        assert!(session.undo().is_err());

        // Redo 1: pos=1, canvas=E1 (white at 2,2)
        session.redo().unwrap();
        assert_eq!(session.get_pixel(2, 2).unwrap(), Color::WHITE);
        assert_eq!(session.get_pixel(0, 0).unwrap(), Color::BLACK);

        // Redo 2: pos=2, canvas=E2 (white at 2,2 + red at 0,0)
        session.redo().unwrap();
        assert_eq!(session.get_pixel(2, 2).unwrap(), Color::WHITE);
        assert_eq!(session.get_pixel(0, 0).unwrap(), Color::new(255, 0, 0, 255));

        // Redo 3: nothing more (at newest state)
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
}
