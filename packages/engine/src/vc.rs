//! Operação da Virtual Console no engine (v1): Button (Toggle/Flash), Slider
//! (Level/Playback/GlobalTransition), SpeedDial (`Factor` + presets) e Frame
//! (páginas são estado puro: não param funções nem desligam DMX).
//! Spec `notes/f11-semantica-vc.md`; o XML da VC segue gravado como lido (R5).

use crate::doc::Doc;
use crate::fadechannel::{self, FadeChannel};
use crate::genericfader::FaderPriority;
use crate::universe::UNIVERSE_SIZE;
use crate::xml::{Element, Node};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonAction {
    Toggle,
    Flash,
    Blackout,
    StopAll,
}

/// Estados do webaccess (`webaccess.cpp:306-315`): Inactive → 0,
/// Monitoring → 127, Active → 255.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonState {
    Inactive,
    Monitoring,
    Active,
}

#[derive(Debug, Clone)]
pub struct VcButton {
    pub id: u32,
    pub caption: String,
    pub action: ButtonAction,
    pub function: Option<u32>,
    pub flash_overrides: bool,
    pub flash_force_ltp: bool,
    pub state: ButtonState,
}

#[derive(Debug, Clone)]
pub enum SliderMode {
    Level {
        low: u8,
        high: u8,
        value: u8,
        /// Pares `(fixture, canal relativo)` do `<Level>`.
        channels: Vec<(u32, u32)>,
    },
    Playback {
        function: u32,
    },
    /// Sem efeito DMX direto (ajusta a intensidade dos filhos do Frame).
    Submaster,
    /// Alimenta `Doc::global_transition_time` (spec §2/V7).
    GlobalTransition,
}

#[derive(Debug, Clone)]
pub struct VcSlider {
    pub id: u32,
    pub caption: String,
    pub mode: SliderMode,
    /// Intensidade do fader (submaster do pai; default 1.0).
    pub intensity: f64,
    pub playback_value: u8,
    /// `m_levelValueChanged`: o tick consome (borda de tick).
    level_changed: bool,
    /// `m_playbackChangeCounter` (5 por mudança — `vcslider.cpp:1022-1030`).
    playback_counter: u32,
    /// `(índice do universo, id do fader)`.
    faders: Vec<(usize, u64)>,
}

impl VcSlider {
    /// Consome uma mudança pendente do Playback.
    pub fn take_playback_change(&mut self) -> bool {
        if self.playback_counter == 0 {
            return false;
        }
        self.playback_counter -= 1;
        true
    }
}

#[derive(Debug, Clone)]
pub struct VcFrame {
    pub id: u32,
    pub pages: u32,
    pub current_page: u32,
}

/// Tabela ×1000 do enum do fork (`vcspeeddialfunction.cpp:115-136`): None,
/// Zero, 1/16…16. Índice 0 = não controla o atributo.
pub const SPEED_MULTIPLIERS: [u32; 11] = [0, 0, 62, 125, 250, 500, 1000, 2000, 4000, 8000, 16000];

#[derive(Debug, Clone, Copy)]
pub struct SpeedDialFunction {
    pub function: u32,
    pub fade_in: u8,
    pub fade_out: u8,
    pub duration: u8,
}

#[derive(Debug, Clone, Copy)]
pub struct SpeedDialPreset {
    pub id: u32,
    pub value: u32,
    pub factor: i32,
}

#[derive(Debug, Clone)]
pub struct VcSpeedDial {
    pub id: u32,
    pub caption: String,
    /// Valor do dial em ms.
    pub value: u32,
    /// `Factor` corrente (frear `< 0` divide o tempo; acelerar `> 0` multiplica).
    pub factor: i32,
    pub presets: Vec<SpeedDialPreset>,
    pub functions: Vec<SpeedDialFunction>,
}

impl VcSpeedDial {
    /// `m_factoredValue` (spec §4.3): `factor > 0` multiplica, `factor < 0`
    /// divide — decisão do Eric: o `Factor` multiplica o **tempo** (replicar).
    pub fn factored_value(&self) -> u32 {
        let value = self.value as i64;
        let factored = if self.factor > 0 {
            value * i64::from(self.factor)
        } else if self.factor < 0 {
            value / i64::from(self.factor.unsigned_abs())
        } else {
            value
        };
        factored.clamp(0, i64::from(u32::MAX)) as u32
    }
}

#[derive(Debug, Default)]
pub struct VirtualConsole {
    pub buttons: Vec<VcButton>,
    pub sliders: Vec<VcSlider>,
    pub speed_dials: Vec<VcSpeedDial>,
    pub frames: Vec<VcFrame>,
    pub labels: usize,
}

impl VirtualConsole {
    pub fn from_element(element: &Element) -> Self {
        let mut vc = Self::default();
        for child in children_elements(element) {
            vc.walk(child);
        }
        vc
    }

    fn walk(&mut self, element: &Element) {
        match element.name.as_str() {
            "Frame" | "SoloFrame" => {
                if let Some(frame) = parse_frame(element) {
                    self.frames.push(frame);
                }
                for child in children_elements(element) {
                    self.walk(child);
                }
            }
            "Button" => {
                if let Some(button) = parse_button(element) {
                    self.buttons.push(button);
                }
            }
            "Slider" => {
                if let Some(slider) = parse_slider(element) {
                    self.sliders.push(slider);
                }
            }
            "SpeedDial" => {
                if let Some(dial) = parse_speed_dial(element) {
                    self.speed_dials.push(dial);
                }
            }
            "Label" => self.labels += 1,
            _ => {} // CueList/Clock/… e desconhecidos: próximas fatias
        }
    }

    pub fn button(&self, id: u32) -> Option<&VcButton> {
        self.buttons.iter().find(|button| button.id == id)
    }

    pub fn button_mut(&mut self, id: u32) -> Option<&mut VcButton> {
        self.buttons.iter_mut().find(|button| button.id == id)
    }

    pub fn slider(&self, id: u32) -> Option<&VcSlider> {
        self.sliders.iter().find(|slider| slider.id == id)
    }

    pub fn speed_dial(&self, id: u32) -> Option<&VcSpeedDial> {
        self.speed_dials.iter().find(|dial| dial.id == id)
    }

    pub fn speed_dial_mut(&mut self, id: u32) -> Option<&mut VcSpeedDial> {
        self.speed_dials.iter_mut().find(|dial| dial.id == id)
    }

    pub fn frame(&self, id: u32) -> Option<&VcFrame> {
        self.frames.iter().find(|frame| frame.id == id)
    }

    pub fn frame_mut(&mut self, id: u32) -> Option<&mut VcFrame> {
        self.frames.iter_mut().find(|frame| frame.id == id)
    }

    /// `setSliderValue(value, scale=false, external=true)` para Level/Playback
    /// (o GlobalTransition é tratado no `MasterTimer`, que tem o `Doc`).
    pub fn set_slider_value(&mut self, id: u32, value: u8) {
        let Some(slider) = self.sliders.iter_mut().find(|slider| slider.id == id) else {
            return;
        };
        match &mut slider.mode {
            SliderMode::Level {
                low,
                high,
                value: current,
                ..
            } => {
                *current = value.clamp(*low, *high);
                slider.level_changed = true;
            }
            SliderMode::Playback { .. } => {
                if slider.playback_value != value {
                    slider.playback_value = value;
                    slider.playback_counter = 5;
                }
            }
            SliderMode::Submaster | SliderMode::GlobalTransition => {}
        }
    }
}

/// `writeDMXLevel` (spec §2/V1): salto imediato via fader próprio (`fadeTime=0`);
/// canais LTP ganham `AutoRemove` (soltam após a escrita).
pub(crate) fn write_level(slider: &mut VcSlider, doc: &mut Doc) {
    if !slider.level_changed {
        return;
    }
    slider.level_changed = false;
    let SliderMode::Level {
        value, channels, ..
    } = &slider.mode
    else {
        return;
    };
    let value = *value as u32;
    let intensity = slider.intensity;
    for &(fixture_id, channel) in channels {
        let Some(fixture) = doc.fixture(fixture_id) else {
            continue;
        };
        let universe_index = fixture.universe as usize;
        let address = (fixture.address + channel) as usize % UNIVERSE_SIZE;
        let flags = fixture.channel_flags(channel);
        let (fixture_universe, fixture_address) = (fixture.universe, fixture.address);

        let fader_id = match slider
            .faders
            .iter()
            .find(|(universe, _)| *universe == universe_index)
        {
            Some((_, id)) => *id,
            None => {
                let id = doc.universes_mut()[universe_index].request_fader(FaderPriority::Auto);
                slider.faders.push((universe_index, id));
                id
            }
        };
        let current = doc.universes_mut()[universe_index].pre_gm_value(address) as u32;
        let Some(fader) = doc.universes_mut()[universe_index].fader_mut(fader_id) else {
            continue;
        };
        fader.set_intensity(intensity);

        let mut fade = FadeChannel::with_channel(channel);
        fade.fixture = fixture_id;
        fade.universe = fixture_universe;
        fade.address = fixture_address;
        fade.flags = flags;
        if flags & fadechannel::HTP == 0 {
            fade.add_flag(fadechannel::AUTO_REMOVE);
        }
        fade.set_start(current, 0);
        fade.set_target(value, 0);
        fade.set_ready(false);
        fade.set_elapsed(0);
        fade.set_fade_time(0);
        fader.replace(fade);
    }
}

fn children_elements(element: &Element) -> impl Iterator<Item = &Element> {
    element.children.iter().filter_map(|node| match node {
        Node::Element(element) => Some(element),
        Node::Text(_) => None,
    })
}

fn parse_button(element: &Element) -> Option<VcButton> {
    let id = element.attr("ID").and_then(|value| value.parse().ok())?;
    let action_element = element.child("Action");
    let action = match action_element
        .map(|action| action.text().trim().to_string())
        .as_deref()
    {
        Some("Flash") => ButtonAction::Flash,
        Some("Blackout") => ButtonAction::Blackout,
        Some("StopAll") => ButtonAction::StopAll,
        _ => ButtonAction::Toggle,
    };
    let function = element
        .child("Function")
        .and_then(|function| function.attr("ID"))
        .and_then(|value| value.parse::<u32>().ok())
        .filter(|id| *id != u32::MAX); // `UINT_MAX` = sem função (caso do corpus)
    Some(VcButton {
        id,
        caption: element.attr("Caption").unwrap_or_default().to_string(),
        action,
        function,
        flash_overrides: action_element
            .and_then(|action| action.attr("Override"))
            .map(|value| value == "1")
            .unwrap_or(false),
        flash_force_ltp: action_element
            .and_then(|action| action.attr("ForceLTP"))
            .map(|value| value == "1")
            .unwrap_or(false),
        state: ButtonState::Inactive,
    })
}

fn parse_slider(element: &Element) -> Option<VcSlider> {
    let id = element.attr("ID").and_then(|value| value.parse().ok())?;
    let caption = element.attr("Caption").unwrap_or_default().to_string();
    let mode_name = element
        .child("SliderMode")
        .map(|mode| mode.text().trim().to_string())
        .unwrap_or_else(|| "Playback".to_string()); // ctor do fork começa Playback
    let mode = match mode_name.as_str() {
        "Level" => {
            let level = element.child("Level");
            let low = level
                .and_then(|level| level.attr("LowLimit"))
                .and_then(|value| value.parse().ok())
                .unwrap_or(0);
            let high = level
                .and_then(|level| level.attr("HighLimit"))
                .and_then(|value| value.parse().ok())
                .unwrap_or(255);
            let value = level
                .and_then(|level| level.attr("Value"))
                .and_then(|value| value.parse().ok())
                .unwrap_or(0);
            let channels = level
                .map(|level| {
                    level
                        .children_named("Channel")
                        .filter_map(|channel| {
                            let fixture = channel.attr("Fixture")?.parse().ok()?;
                            let fixture_channel = channel
                                .attr("Channel")
                                .and_then(|value| value.parse().ok())
                                .unwrap_or(0);
                            Some((fixture, fixture_channel))
                        })
                        .collect()
                })
                .unwrap_or_default();
            SliderMode::Level {
                low,
                high,
                value: value.clamp(low, high),
                channels,
            }
        }
        "Submaster" => SliderMode::Submaster,
        "GlobalTransition" => SliderMode::GlobalTransition,
        _ => SliderMode::Playback {
            function: element
                .child("Playback")
                .and_then(|playback| playback.child("Function"))
                .and_then(|function| function.attr("ID"))
                .and_then(|value| value.parse().ok())
                .unwrap_or(u32::MAX),
        },
    };
    Some(VcSlider {
        id,
        caption,
        mode,
        intensity: 1.0,
        playback_value: 0,
        level_changed: false,
        playback_counter: 0,
        faders: Vec::new(),
    })
}

fn parse_frame(element: &Element) -> Option<VcFrame> {
    let id = element.attr("ID").and_then(|value| value.parse().ok())?; // a raiz não tem ID
    let multipage = element.child("Multipage");
    let pages = multipage
        .and_then(|multipage| multipage.attr("PagesNum"))
        .and_then(|value| value.parse().ok())
        .unwrap_or(1);
    let current_page = multipage
        .and_then(|multipage| multipage.attr("CurrentPage"))
        .and_then(|value| value.parse().ok())
        .unwrap_or(0);
    Some(VcFrame {
        id,
        pages,
        current_page,
    })
}

fn parse_speed_dial(element: &Element) -> Option<VcSpeedDial> {
    let id = element.attr("ID").and_then(|value| value.parse().ok())?;
    let value = element
        .child("Time")
        .map(|time| time.text().trim().parse().unwrap_or(0))
        .unwrap_or(0);
    let presets = element
        .children_named("Preset")
        .filter_map(|preset| {
            Some(SpeedDialPreset {
                id: preset.attr("ID")?.parse().ok()?,
                value: preset
                    .child("Value")
                    .map(|value| value.text().trim().parse().unwrap_or(0))
                    .unwrap_or(0),
                factor: preset
                    .attr("Factor")
                    .and_then(|value| value.parse().ok())
                    .unwrap_or(0),
            })
        })
        .collect();
    let functions = element
        .children_named("Function")
        .filter_map(|function| {
            // O fork grava o id como **texto** (`<Function …>4</Function>`); o
            // editor da VC usava atributo — aceita as duas formas (B1/issue 11).
            let id = function
                .attr("ID")
                .and_then(|value| value.parse().ok())
                .or_else(|| function.text().trim().parse().ok())?;
            Some(SpeedDialFunction {
                function: id,
                fade_in: function
                    .attr("FadeIn")
                    .and_then(|value| value.parse().ok())
                    .unwrap_or(0),
                fade_out: function
                    .attr("FadeOut")
                    .and_then(|value| value.parse().ok())
                    .unwrap_or(0),
                duration: function
                    .attr("Duration")
                    .and_then(|value| value.parse().ok())
                    .unwrap_or(0),
            })
        })
        .collect();
    Some(VcSpeedDial {
        id,
        caption: element.attr("Caption").unwrap_or_default().to_string(),
        value,
        factor: 1,
        presets,
        functions,
    })
}
