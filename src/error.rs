use std::io;

/// Unified error type for the Endless Painter application.
///
/// This covers canvas operations, file I/O, image processing,
/// session management, and history issues.
#[derive(Debug, thiserror::Error)]
pub enum PainterError {
    #[error("Session not found: {0}")]
    SessionNotFound(String),

    #[error("Coordinates out of bounds: ({x}, {y}) for canvas ({w}x{h})")]
    OutOfBounds { x: u32, y: u32, w: u32, h: u32 },

    #[error("Invalid canvas dimensions: {width}x{height} (must be > 0)")]
    InvalidDimensions { width: u32, height: u32 },

    #[error("IO error: {0}")]
    Io(#[from] io::Error),

    #[error("Image processing error: {0}")]
    Image(#[from] image::ImageError),

    #[error("Nothing to undo")]
    NothingToUndo,

    #[error("Nothing to redo")]
    NothingToRedo,

    #[error("No selection active")]
    NoSelection,

    #[error("No selection to modify — create a selection first")]
    NoSelectionToModify,

    #[error("Layer not found: {0}")]
    LayerNotFound(String),

    #[error("Layer index out of bounds: index {index}, total {total}")]
    LayerIndexOutOfBounds { index: usize, total: usize },

    #[error("Cannot delete the last layer")]
    CannotDeleteLastLayer,

    #[error("Cannot merge fewer than 2 layers")]
    CannotMergeFewerThanTwo,

    #[error("Unknown blend mode: {0}")]
    UnknownBlendMode(String),

    #[error("{0}")]
    Other(String),
}
