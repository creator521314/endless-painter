use std::borrow::Cow;
use std::path::PathBuf;
use std::sync::Arc;

use rmcp::{
    ErrorData as McpError, ServerHandler,
    handler::server::{
        router::tool::ToolRouter,
        wrapper::Parameters,
    },
    model::*,
    schemars,
    tool, tool_handler, tool_router,
};
use serde::Deserialize;
use tokio::sync::Mutex;

use endless_painter::canvas::{Canvas, Color};
use endless_painter::error::PainterError;
use endless_painter::session::SessionManager;

// ---------------------------------------------------------------------------
// Server struct
// ---------------------------------------------------------------------------

#[derive(Clone)]
pub struct EndlessPainterServer {
    tool_router: ToolRouter<Self>,
    sessions: Arc<Mutex<SessionManager>>,
}

impl EndlessPainterServer {
    pub fn new() -> Self {
        Self {
            tool_router: Self::tool_router(),
            sessions: Arc::new(Mutex::new(SessionManager::new())),
        }
    }
}

// ---------------------------------------------------------------------------
// Helper: PainterError → McpError
// ---------------------------------------------------------------------------

fn to_mcp_error(err: PainterError) -> McpError {
    McpError {
        code: ErrorCode(-32603),
        message: Cow::Owned(err.to_string()),
        data: None,
    }
}

// ---------------------------------------------------------------------------
// Helper: build a success result with JSON text
// ---------------------------------------------------------------------------

fn json_result(data: impl serde::Serialize) -> Result<CallToolResult, McpError> {
    let text = serde_json::to_string(&data).map_err(|e| McpError {
        code: ErrorCode(-32603),
        message: Cow::Owned(format!("JSON serialization error: {e}")),
        data: None,
    })?;
    Ok(CallToolResult::success(vec![Content::text(text)]))
}

fn text_result(msg: impl Into<String>) -> Result<CallToolResult, McpError> {
    Ok(CallToolResult::success(vec![Content::text(msg.into())]))
}

// ---------------------------------------------------------------------------
// Tool parameter types
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct CreateCanvasParams {
    #[schemars(description = "Width of the canvas in pixels")]
    pub width: u32,
    #[schemars(description = "Height of the canvas in pixels")]
    pub height: u32,
    #[schemars(description = "Background red channel (0-255)")]
    #[serde(default)]
    pub r: u8,
    #[schemars(description = "Background green channel (0-255)")]
    #[serde(default)]
    pub g: u8,
    #[schemars(description = "Background blue channel (0-255)")]
    #[serde(default)]
    pub b: u8,
    #[schemars(description = "Background alpha channel (0-255). 0 = transparent, 255 = opaque. Default 0 (transparent)")]
    #[serde(default)]
    pub a: u8,
}

fn default_alpha() -> u8 {
    255
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct LoadImageParams {
    #[schemars(description = "Path to the PNG file to load")]
    pub file_path: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct SaveImageParams {
    #[schemars(description = "Session ID of the canvas to save")]
    pub session_id: String,
    #[schemars(description = "Output file path (PNG format)")]
    pub file_path: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct SetPixelParams {
    #[schemars(description = "Session ID of the target canvas")]
    pub session_id: String,
    #[schemars(description = "X coordinate (0-based)")]
    pub x: u32,
    #[schemars(description = "Y coordinate (0-based)")]
    pub y: u32,
    #[schemars(description = "Red channel (0-255)")]
    pub r: u8,
    #[schemars(description = "Green channel (0-255)")]
    pub g: u8,
    #[schemars(description = "Blue channel (0-255)")]
    pub b: u8,
    #[schemars(description = "Alpha channel (0-255). 0 = fully transparent, 255 = opaque")]
    #[serde(default = "default_alpha")]
    pub a: u8,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct GetPixelParams {
    #[schemars(description = "Session ID of the target canvas")]
    pub session_id: String,
    #[schemars(description = "X coordinate (0-based)")]
    pub x: u32,
    #[schemars(description = "Y coordinate (0-based)")]
    pub y: u32,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct SessionIdParam {
    #[schemars(description = "Session ID")]
    pub session_id: String,
}

// ---- Milestone 2: drawing tools ----

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct FloodFillParams {
    #[schemars(description = "Session ID")]
    pub session_id: String,
    #[schemars(description = "X coordinate to start fill")]
    pub x: u32,
    #[schemars(description = "Y coordinate to start fill")]
    pub y: u32,
    #[schemars(description = "Fill red channel (0-255)")]
    pub r: u8,
    #[schemars(description = "Fill green channel (0-255)")]
    pub g: u8,
    #[schemars(description = "Fill blue channel (0-255)")]
    pub b: u8,
    #[schemars(description = "Fill alpha channel (0-255)")]
    #[serde(default = "default_alpha")]
    pub a: u8,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct DrawLineParams {
    #[schemars(description = "Session ID")]
    pub session_id: String,
    #[schemars(description = "Start X coordinate")]
    pub x1: u32,
    #[schemars(description = "Start Y coordinate")]
    pub y1: u32,
    #[schemars(description = "End X coordinate")]
    pub x2: u32,
    #[schemars(description = "End Y coordinate")]
    pub y2: u32,
    #[schemars(description = "Line red channel (0-255)")]
    pub r: u8,
    #[schemars(description = "Line green channel (0-255)")]
    pub g: u8,
    #[schemars(description = "Line blue channel (0-255)")]
    pub b: u8,
    #[schemars(description = "Line alpha channel (0-255)")]
    #[serde(default = "default_alpha")]
    pub a: u8,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct DrawRectParams {
    #[schemars(description = "Session ID")]
    pub session_id: String,
    #[schemars(description = "Top-left X coordinate")]
    pub x: u32,
    #[schemars(description = "Top-left Y coordinate")]
    pub y: u32,
    #[schemars(description = "Width of rectangle")]
    pub width: u32,
    #[schemars(description = "Height of rectangle")]
    pub height: u32,
    #[schemars(description = "Red channel (0-255)")]
    pub r: u8,
    #[schemars(description = "Green channel (0-255)")]
    pub g: u8,
    #[schemars(description = "Blue channel (0-255)")]
    pub b: u8,
    #[schemars(description = "Alpha channel (0-255)")]
    #[serde(default = "default_alpha")]
    pub a: u8,
    #[schemars(description = "If true, fill the rectangle; if false, draw only the border")]
    #[serde(default)]
    pub filled: bool,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct DrawCircleParams {
    #[schemars(description = "Session ID")]
    pub session_id: String,
    #[schemars(description = "Center X coordinate")]
    pub cx: u32,
    #[schemars(description = "Center Y coordinate")]
    pub cy: u32,
    #[schemars(description = "Radius in pixels")]
    pub radius: u32,
    #[schemars(description = "Red channel (0-255)")]
    pub r: u8,
    #[schemars(description = "Green channel (0-255)")]
    pub g: u8,
    #[schemars(description = "Blue channel (0-255)")]
    pub b: u8,
    #[schemars(description = "Alpha channel (0-255)")]
    #[serde(default = "default_alpha")]
    pub a: u8,
    #[schemars(description = "If true, fill the circle; if false, draw only the outline")]
    #[serde(default)]
    pub filled: bool,
}

// ---- Milestone 2: palette tools ----

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct AddPaletteColorParams {
    #[schemars(description = "Session ID")]
    pub session_id: String,
    #[schemars(description = "Red channel (0-255)")]
    pub r: u8,
    #[schemars(description = "Green channel (0-255)")]
    pub g: u8,
    #[schemars(description = "Blue channel (0-255)")]
    pub b: u8,
    #[schemars(description = "Alpha channel (0-255)")]
    #[serde(default = "default_alpha")]
    pub a: u8,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct PaletteIndexParams {
    #[schemars(description = "Session ID")]
    pub session_id: String,
    #[schemars(description = "Palette color index (0-based)")]
    pub index: usize,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct SetPaletteColorParams {
    #[schemars(description = "Session ID")]
    pub session_id: String,
    #[schemars(description = "Palette color index to modify")]
    pub index: usize,
    #[schemars(description = "New red channel (0-255)")]
    pub r: u8,
    #[schemars(description = "New green channel (0-255)")]
    pub g: u8,
    #[schemars(description = "New blue channel (0-255)")]
    pub b: u8,
    #[schemars(description = "New alpha channel (0-255)")]
    #[serde(default = "default_alpha")]
    pub a: u8,
}

// ---------------------------------------------------------------------------
// Tool implementations
// ---------------------------------------------------------------------------

#[tool_router]
impl EndlessPainterServer {
    // ==================================================================
    // Canvas & Session tools
    // ==================================================================

    #[tool(description = "Create a new canvas with the specified dimensions and background color. Returns a session ID for further editing.")]
    async fn create_canvas(
        &self,
        Parameters(params): Parameters<CreateCanvasParams>,
    ) -> Result<CallToolResult, McpError> {
        let mut sessions = self.sessions.lock().await;
        let bg = Color::new(params.r, params.g, params.b, params.a);
        let session = sessions
            .create(params.width, params.height, bg)
            .map_err(to_mcp_error)?;

        #[derive(serde::Serialize)]
        struct R {
            session_id: String,
            width: u32,
            height: u32,
            message: String,
        }

        json_result(R {
            session_id: session.id.clone(),
            width: session.canvas.width(),
            height: session.canvas.height(),
            message: format!(
                "Canvas created: {}x{}, background rgba({},{},{},{})",
                params.width, params.height, params.r, params.g, params.b, params.a
            ),
        })
    }

    #[tool(description = "Load a PNG image file into a new editing session. Returns a session ID for further editing.")]
    async fn load_image(
        &self,
        Parameters(params): Parameters<LoadImageParams>,
    ) -> Result<CallToolResult, McpError> {
        let canvas = Canvas::from_png(&PathBuf::from(&params.file_path)).map_err(to_mcp_error)?;
        let mut sessions = self.sessions.lock().await;
        let session = sessions.create_from_canvas(canvas);

        #[derive(serde::Serialize)]
        struct R {
            session_id: String,
            width: u32,
            height: u32,
            file: String,
            message: String,
        }

        json_result(R {
            session_id: session.id.clone(),
            width: session.canvas.width(),
            height: session.canvas.height(),
            file: params.file_path,
            message: format!(
                "Image loaded: {}x{}",
                session.canvas.width(),
                session.canvas.height()
            ),
        })
    }

    #[tool(description = "Save the canvas from a session to a PNG file.")]
    async fn save_image(
        &self,
        Parameters(params): Parameters<SaveImageParams>,
    ) -> Result<CallToolResult, McpError> {
        let mut sessions = self.sessions.lock().await;
        let session = sessions
            .get_mut(&params.session_id)
            .ok_or_else(|| to_mcp_error(PainterError::SessionNotFound(params.session_id.clone())))?;

        session
            .canvas
            .save_png(&PathBuf::from(&params.file_path))
            .map_err(to_mcp_error)?;
        session.mark_saved();

        text_result(format!(
            "Saved session '{}' to '{}' ({}x{})",
            params.session_id,
            params.file_path,
            session.canvas.width(),
            session.canvas.height()
        ))
    }

    // ==================================================================
    // Pixel tools
    // ==================================================================

    #[tool(description = "Set the color of a single pixel. This operation is undo-able.")]
    async fn set_pixel(
        &self,
        Parameters(params): Parameters<SetPixelParams>,
    ) -> Result<CallToolResult, McpError> {
        let mut sessions = self.sessions.lock().await;
        let session = sessions
            .get_mut(&params.session_id)
            .ok_or_else(|| to_mcp_error(PainterError::SessionNotFound(params.session_id.clone())))?;

        let color = Color::new(params.r, params.g, params.b, params.a);
        session.set_pixel(params.x, params.y, color).map_err(to_mcp_error)?;

        #[derive(serde::Serialize)]
        struct R {
            session_id: String,
            x: u32,
            y: u32,
            r: u8,
            g: u8,
            b: u8,
            a: u8,
        }

        json_result(R {
            session_id: params.session_id,
            x: params.x,
            y: params.y,
            r: params.r,
            g: params.g,
            b: params.b,
            a: params.a,
        })
    }

    #[tool(description = "Get the RGBA color of a pixel at the specified coordinates.")]
    async fn get_pixel(
        &self,
        Parameters(params): Parameters<GetPixelParams>,
    ) -> Result<CallToolResult, McpError> {
        let sessions = self.sessions.lock().await;
        let session = sessions
            .get(&params.session_id)
            .ok_or_else(|| to_mcp_error(PainterError::SessionNotFound(params.session_id.clone())))?;

        let color = session.get_pixel(params.x, params.y).map_err(to_mcp_error)?;

        json_result(&color)
    }

    // ==================================================================
    // Session management tools
    // ==================================================================

    #[tool(description = "Create a new empty editing session with a canvas of the given dimensions.")]
    async fn create_session(
        &self,
        Parameters(params): Parameters<CreateCanvasParams>,
    ) -> Result<CallToolResult, McpError> {
        // Reuse create_canvas logic
        self.create_canvas(Parameters(params)).await
    }

    #[tool(description = "Close and remove an editing session, freeing its resources.")]
    async fn close_session(
        &self,
        Parameters(params): Parameters<SessionIdParam>,
    ) -> Result<CallToolResult, McpError> {
        let mut sessions = self.sessions.lock().await;
        match sessions.remove(&params.session_id) {
            Some(s) => {
                if s.is_dirty() {
                    text_result(format!(
                        "Session '{}' closed (WARNING: unsaved changes lost)",
                        params.session_id
                    ))
                } else {
                    text_result(format!("Session '{}' closed", params.session_id))
                }
            }
            None => Err(to_mcp_error(PainterError::SessionNotFound(params.session_id))),
        }
    }

    #[tool(description = "Get information about an editing session (dimensions, dirty state, history status).")]
    async fn get_session_info(
        &self,
        Parameters(params): Parameters<SessionIdParam>,
    ) -> Result<CallToolResult, McpError> {
        let sessions = self.sessions.lock().await;
        let session = sessions
            .get(&params.session_id)
            .ok_or_else(|| to_mcp_error(PainterError::SessionNotFound(params.session_id.clone())))?;

        let history_info = session.history.history_info();

        #[derive(serde::Serialize)]
        struct R {
            session_id: String,
            width: u32,
            height: u32,
            pixel_count: usize,
            dirty: bool,
            history_total: usize,
            undo_available: usize,
            redo_available: usize,
            undo_descriptions: Vec<String>,
            redo_descriptions: Vec<String>,
            elapsed_secs: u64,
        }

        json_result(R {
            session_id: params.session_id,
            width: session.canvas.width(),
            height: session.canvas.height(),
            pixel_count: session.canvas.pixel_count(),
            dirty: session.is_dirty(),
            history_total: history_info.total_entries,
            undo_available: history_info.undo_count,
            redo_available: history_info.redo_count,
            undo_descriptions: history_info.undo_descriptions,
            redo_descriptions: history_info.redo_descriptions,
            elapsed_secs: session.elapsed_since_created().as_secs(),
        })
    }

    // ==================================================================
    // History tools
    // ==================================================================

    #[tool(description = "Undo the last operation on the session canvas.")]
    async fn undo(
        &self,
        Parameters(params): Parameters<SessionIdParam>,
    ) -> Result<CallToolResult, McpError> {
        let mut sessions = self.sessions.lock().await;
        let session = sessions
            .get_mut(&params.session_id)
            .ok_or_else(|| to_mcp_error(PainterError::SessionNotFound(params.session_id.clone())))?;

        let msg = session.undo().map_err(to_mcp_error)?;

        #[derive(serde::Serialize)]
        struct R {
            session_id: String,
            message: String,
            undo_remaining: usize,
            redo_available: usize,
        }

        let info = session.history.history_info();
        json_result(R {
            session_id: params.session_id,
            message: msg,
            undo_remaining: info.undo_count,
            redo_available: info.redo_count,
        })
    }

    #[tool(description = "Redo the last undone operation on the session canvas.")]
    async fn redo(
        &self,
        Parameters(params): Parameters<SessionIdParam>,
    ) -> Result<CallToolResult, McpError> {
        let mut sessions = self.sessions.lock().await;
        let session = sessions
            .get_mut(&params.session_id)
            .ok_or_else(|| to_mcp_error(PainterError::SessionNotFound(params.session_id.clone())))?;

        let msg = session.redo().map_err(to_mcp_error)?;

        let info = session.history.history_info();
        #[derive(serde::Serialize)]
        struct R {
            session_id: String,
            message: String,
            undo_available: usize,
            redo_remaining: usize,
        }

        json_result(R {
            session_id: params.session_id,
            message: msg,
            undo_available: info.undo_count,
            redo_remaining: info.redo_count,
        })
    }

    #[tool(description = "Get the undo/redo history for a session.")]
    async fn get_history(
        &self,
        Parameters(params): Parameters<SessionIdParam>,
    ) -> Result<CallToolResult, McpError> {
        let sessions = self.sessions.lock().await;
        let session = sessions
            .get(&params.session_id)
            .ok_or_else(|| to_mcp_error(PainterError::SessionNotFound(params.session_id.clone())))?;

        json_result(session.history.history_info())
    }

    // ==================================================================
    // Drawing tools (Milestone 2)
    // ==================================================================

    #[tool(description = "Flood-fill (4-connected) starting from (x,y). Replaces all contiguous pixels of the same color with the new fill color.")]
    async fn flood_fill(
        &self,
        Parameters(params): Parameters<FloodFillParams>,
    ) -> Result<CallToolResult, McpError> {
        let mut sessions = self.sessions.lock().await;
        let session = sessions
            .get_mut(&params.session_id)
            .ok_or_else(|| to_mcp_error(PainterError::SessionNotFound(params.session_id.clone())))?;

        let fill_color = Color::new(params.r, params.g, params.b, params.a);
        let count = session.flood_fill(params.x, params.y, fill_color).map_err(to_mcp_error)?;

        #[derive(serde::Serialize)]
        struct R {
            session_id: String,
            pixels_filled: usize,
            message: String,
        }
        json_result(R {
            session_id: params.session_id,
            pixels_filled: count,
            message: if count > 0 {
                format!("Flood filled {} pixels", count)
            } else {
                "No pixels filled (target color == fill color)".into()
            },
        })
    }

    #[tool(description = "Draw a line from (x1,y1) to (x2,y2) using Bresenham's algorithm.")]
    async fn draw_line(
        &self,
        Parameters(params): Parameters<DrawLineParams>,
    ) -> Result<CallToolResult, McpError> {
        let mut sessions = self.sessions.lock().await;
        let session = sessions
            .get_mut(&params.session_id)
            .ok_or_else(|| to_mcp_error(PainterError::SessionNotFound(params.session_id.clone())))?;

        let color = Color::new(params.r, params.g, params.b, params.a);
        let count = session
            .draw_line(params.x1, params.y1, params.x2, params.y2, color)
            .map_err(to_mcp_error)?;

        #[derive(serde::Serialize)]
        struct R {
            session_id: String,
            pixels_drawn: usize,
            message: String,
        }
        json_result(R {
            session_id: params.session_id,
            pixels_drawn: count,
            message: format!("Line drawn — {} pixels", count),
        })
    }

    #[tool(description = "Draw a rectangle. Set filled=true for a solid rectangle, or false for a 1px border.")]
    async fn draw_rect(
        &self,
        Parameters(params): Parameters<DrawRectParams>,
    ) -> Result<CallToolResult, McpError> {
        let mut sessions = self.sessions.lock().await;
        let session = sessions
            .get_mut(&params.session_id)
            .ok_or_else(|| to_mcp_error(PainterError::SessionNotFound(params.session_id.clone())))?;

        let color = Color::new(params.r, params.g, params.b, params.a);
        let count = session
            .draw_rect(params.x, params.y, params.width, params.height, color, params.filled)
            .map_err(to_mcp_error)?;

        let mode = if params.filled { "filled" } else { "stroke" };
        #[derive(serde::Serialize)]
        struct R {
            session_id: String,
            pixels_drawn: usize,
            message: String,
        }
        json_result(R {
            session_id: params.session_id,
            pixels_drawn: count,
            message: format!("Rectangle [{mode}] — {} pixels", count),
        })
    }

    #[tool(description = "Draw a circle. Set filled=true for a solid circle, or false for a 1px outline.")]
    async fn draw_circle(
        &self,
        Parameters(params): Parameters<DrawCircleParams>,
    ) -> Result<CallToolResult, McpError> {
        let mut sessions = self.sessions.lock().await;
        let session = sessions
            .get_mut(&params.session_id)
            .ok_or_else(|| to_mcp_error(PainterError::SessionNotFound(params.session_id.clone())))?;

        let color = Color::new(params.r, params.g, params.b, params.a);
        let count = session
            .draw_circle(params.cx, params.cy, params.radius, color, params.filled)
            .map_err(to_mcp_error)?;

        let mode = if params.filled { "filled" } else { "stroke" };
        #[derive(serde::Serialize)]
        struct R {
            session_id: String,
            pixels_drawn: usize,
            message: String,
        }
        json_result(R {
            session_id: params.session_id,
            pixels_drawn: count,
            message: format!("Circle [{mode}] — {} pixels", count),
        })
    }

    // ==================================================================
    // Palette tools (Milestone 2)
    // ==================================================================

    #[tool(description = "Get the current palette of a session (list of colors with indices).")]
    async fn get_palette(
        &self,
        Parameters(params): Parameters<SessionIdParam>,
    ) -> Result<CallToolResult, McpError> {
        let sessions = self.sessions.lock().await;
        let session = sessions
            .get(&params.session_id)
            .ok_or_else(|| to_mcp_error(PainterError::SessionNotFound(params.session_id.clone())))?;

        #[derive(serde::Serialize)]
        struct PaletteEntry {
            index: usize,
            r: u8,
            g: u8,
            b: u8,
            a: u8,
        }
        let colors: Vec<PaletteEntry> = session
            .palette
            .all_colors()
            .iter()
            .enumerate()
            .map(|(i, c)| PaletteEntry {
                index: i,
                r: c.r,
                g: c.g,
                b: c.b,
                a: c.a,
            })
            .collect();

        #[derive(serde::Serialize)]
        struct R {
            session_id: String,
            palette_name: String,
            color_count: usize,
            colors: Vec<PaletteEntry>,
        }
        json_result(R {
            session_id: params.session_id,
            palette_name: session.palette.name.clone(),
            color_count: session.palette.len(),
            colors,
        })
    }

    #[tool(description = "Add a color to the session palette. Returns the new color's index.")]
    async fn add_palette_color(
        &self,
        Parameters(params): Parameters<AddPaletteColorParams>,
    ) -> Result<CallToolResult, McpError> {
        let mut sessions = self.sessions.lock().await;
        let session = sessions
            .get_mut(&params.session_id)
            .ok_or_else(|| to_mcp_error(PainterError::SessionNotFound(params.session_id.clone())))?;

        let color = Color::new(params.r, params.g, params.b, params.a);
        let idx = session.palette.add_color(color);

        #[derive(serde::Serialize)]
        struct R {
            session_id: String,
            index: usize,
            r: u8,
            g: u8,
            b: u8,
            a: u8,
            palette_size: usize,
        }
        json_result(R {
            session_id: params.session_id,
            index: idx,
            r: params.r,
            g: params.g,
            b: params.b,
            a: params.a,
            palette_size: session.palette.len(),
        })
    }

    #[tool(description = "Remove a color from the session palette by index.")]
    async fn remove_palette_color(
        &self,
        Parameters(params): Parameters<PaletteIndexParams>,
    ) -> Result<CallToolResult, McpError> {
        let mut sessions = self.sessions.lock().await;
        let session = sessions
            .get_mut(&params.session_id)
            .ok_or_else(|| to_mcp_error(PainterError::SessionNotFound(params.session_id.clone())))?;

        if session.palette.remove_color(params.index) {
            text_result(format!(
                "Removed color at index {} from palette. Palette size: {}",
                params.index,
                session.palette.len()
            ))
        } else {
            Err(to_mcp_error(PainterError::Other(format!(
                "Palette index out of range: {}",
                params.index
            ))))
        }
    }

    #[tool(description = "Set (modify) a palette color at the given index.")]
    async fn set_palette_color(
        &self,
        Parameters(params): Parameters<SetPaletteColorParams>,
    ) -> Result<CallToolResult, McpError> {
        let mut sessions = self.sessions.lock().await;
        let session = sessions
            .get_mut(&params.session_id)
            .ok_or_else(|| to_mcp_error(PainterError::SessionNotFound(params.session_id.clone())))?;

        let new_color = Color::new(params.r, params.g, params.b, params.a);
        match session.palette.set_color(params.index, new_color) {
            Some(_old) => text_result(format!("Palette color {} updated", params.index)),
            None => Err(to_mcp_error(PainterError::Other(format!(
                "Palette index out of range: {}",
                params.index
            )))),
        }
    }
}

// ---------------------------------------------------------------------------
// ServerHandler implementation
// ---------------------------------------------------------------------------

#[tool_handler]
impl ServerHandler for EndlessPainterServer {
    fn get_info(&self) -> ServerInfo {
        ServerInfo::new(ServerCapabilities::builder().enable_tools().build())
            .with_protocol_version(ProtocolVersion::V_2025_06_18)
            .with_instructions(
                "Endless Painter — An MCP server for AI-driven pixel art editing.\n\
                 \n\
                 Workflow:\n\
                 1. Use `create_canvas` or `load_image` to start an editing session.\n\
                 2. Use `set_pixel`, `get_pixel`, `flood_fill`, `draw_line`, `draw_rect`, or `draw_circle` to modify pixels.\n\
                 3. Use `undo` / `redo` / `get_history` to manage edit history.\n\
                 4. Use palette tools (`get_palette`, `add_palette_color`, `remove_palette_color`, `set_palette_color`) for color management.\n\
                 5. Use `save_image` to export your work as PNG.\n\
                 6. Use `close_session` when done.\n\
                 \n\
                 Use `get_session_info` to check canvas state at any time.",
            )
    }
}
