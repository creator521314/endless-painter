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
    #[serde(default = "default_alpha")]
    pub r: u8,
    #[schemars(description = "Background green channel (0-255)")]
    #[serde(default)]
    pub g: u8,
    #[schemars(description = "Background blue channel (0-255)")]
    #[serde(default)]
    pub b: u8,
    #[schemars(description = "Background alpha channel (0-255). 0 = transparent, 255 = opaque")]
    #[serde(default = "default_alpha")]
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
                 2. Use `set_pixel` and `get_pixel` to modify pixels.\n\
                 3. Use `undo` / `redo` to manage edit history.\n\
                 4. Use `save_image` to export your work as PNG.\n\
                 5. Use `close_session` when done.\n\
                 \n\
                 Use `get_session_info` to check canvas state at any time.",
            )
    }
}
