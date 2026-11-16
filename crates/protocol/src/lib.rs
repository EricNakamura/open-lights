//! Protocolo UI ↔ engine (spec `research/06-protocolo-ui-engine.md`, corrigida
//! pela `notes/f11-semantica-vc.md` §7): schema JSON dos comandos/eventos, o
//! despachante que aplica comandos na borda do tick e o log `commands.jsonl`.
//! A camada WebSocket (transporte/auth) entra na fatia seguinte.

pub mod dispatch;
pub mod schema;

pub use dispatch::{CommandLog, apply_command, read_log};
pub use schema::{Command, Event, FunctionStatus, SpeeddialAction};
