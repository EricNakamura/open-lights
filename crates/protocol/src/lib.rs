//! Protocolo UI ↔ engine (spec `research/06-protocolo-ui-engine.md`, corrigida
//! pela `notes/f11-semantica-vc.md` §7): schema JSON dos comandos/eventos, o
//! despachante que aplica comandos na borda do tick e o log `commands.jsonl`.
//! A camada WebSocket (transporte/auth) entra na fatia seguinte.

pub mod dispatch;
pub mod layout;
pub mod schema;
pub mod server;

pub use dispatch::{
    CommandLog, DispatchContext, ProjectRequest, apply_command, apply_command_ctx, read_log,
};
pub use layout::{VcLayout, WidgetInfo};
pub use schema::{Command, EngineMode, Event, FunctionStatus, SpeeddialAction};
pub use server::{DEFAULT_PORT, PROTOCOL_VERSION, ProtocolServer};
