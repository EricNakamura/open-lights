//! Mensagens do protocolo: comandos (UI → engine) e eventos (engine → UI).
//! Nomes no wire com **pontos** (spec 06/f11 §7); o schema fino foi fechado aqui.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(tag = "cmd")]
pub enum Command {
    /// `setFunctionStatus` do webaccess (source = master, limpa todas as sources).
    #[serde(rename = "function.set_status")]
    FunctionSetStatus { id: u32, status: FunctionStatus },
    /// Par press/release (Flash desliga no release; Toggle ignora release).
    #[serde(rename = "widget.press")]
    WidgetPress { id: u32 },
    #[serde(rename = "widget.release")]
    WidgetRelease { id: u32 },
    /// Slider 0–255 cru (Level faz clamp em Low/High) ou dial do SpeedDial (ms).
    #[serde(rename = "widget.set_value")]
    WidgetSetValue { id: u32, value: u32 },
    /// `<Preset>` do SpeedDial (factor relativo ou valor fixo — spec f11 §4.2).
    #[serde(rename = "widget.preset")]
    WidgetPreset { id: u32, preset_id: u32 },
    #[serde(rename = "widget.speed_dial")]
    WidgetSpeeddial { id: u32, action: SpeeddialAction },
    #[serde(rename = "frame.set_page")]
    FrameSetPage { id: u32, page: u32 },
    #[serde(rename = "frame.next_page")]
    FrameNextPage { id: u32 },
    #[serde(rename = "frame.prev_page")]
    FramePrevPage { id: u32 },
    #[serde(rename = "grandmaster.set")]
    GrandmasterSet { value: u8 },
    #[serde(rename = "engine.blackout")]
    EngineBlackout { on: bool },
    #[serde(rename = "engine.stop_all")]
    EngineStopAll,
    #[serde(rename = "engine.fade_and_stop_all")]
    EngineFadeAndStopAll { ms: u32 },
}

impl Command {
    pub fn name(&self) -> &'static str {
        match self {
            Command::FunctionSetStatus { .. } => "function.set_status",
            Command::WidgetPress { .. } => "widget.press",
            Command::WidgetRelease { .. } => "widget.release",
            Command::WidgetSetValue { .. } => "widget.set_value",
            Command::WidgetPreset { .. } => "widget.preset",
            Command::WidgetSpeeddial { .. } => "widget.speed_dial",
            Command::FrameSetPage { .. } => "frame.set_page",
            Command::FrameNextPage { .. } => "frame.next_page",
            Command::FramePrevPage { .. } => "frame.prev_page",
            Command::GrandmasterSet { .. } => "grandmaster.set",
            Command::EngineBlackout { .. } => "engine.blackout",
            Command::EngineStopAll => "engine.stop_all",
            Command::EngineFadeAndStopAll { .. } => "engine.fade_and_stop_all",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FunctionStatus {
    Running,
    Stopped,
    /// Fora do v1 (pausa não portada) — o despachante devolve `error`.
    Paused,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SpeeddialAction {
    Tap,
    /// Mult/Div/Reset (botões da UI) ainda fora do v1.
    Mult,
    Div,
    Reset,
    /// Reaplica o valor corrente com o factor atual.
    Apply,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "event")]
pub enum Event {
    #[serde(rename = "welcome")]
    Welcome { protocol: u32, role: String },
    #[serde(rename = "ack")]
    Ack { command: String, tick: u64 },
    #[serde(rename = "error")]
    Error { command: String, reason: String },
    #[serde(rename = "function.state")]
    FunctionState { id: u32, running: bool },
    #[serde(rename = "engine.state")]
    EngineState {
        blackout: bool,
        grandmaster: u8,
        global_transition_ms: u32,
    },
    /// Botão: 0 = Inactive, 127 = Monitoring, 255 = Active (webaccess §7).
    #[serde(rename = "widget.button")]
    ButtonState { id: u32, state: u8 },
    #[serde(rename = "widget.slider")]
    SliderState { id: u32, value: u8 },
    #[serde(rename = "widget.speed_dial")]
    SpeedDialState { id: u32, ms: u32, factor: i32 },
    #[serde(rename = "widget.frame")]
    FrameState { id: u32, page: u32 },
}
