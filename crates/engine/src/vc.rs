//! Operação da Virtual Console no engine (v1): Button (Toggle/Flash), Slider
//! (Level/Playback/GlobalTransition). SpeedDial, páginas e blackout entram nas
//! fatias seguintes (spec `notes/f11-semantica-vc.md`).
//!
//! O XML da VC continua sendo gravado como lido (R5); aqui só se extrai o que a
//! **operação** precisa.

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
    /// Sem efeito DMX direto (ajusta a intensidade dos filhos do Frame — fatia 2b).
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

#[derive(Debug, Default)]
pub struct VirtualConsole {
    pub buttons: Vec<VcButton>,
    pub sliders: Vec<VcSlider>,
    pub labels: usize,
    pub frames: usize,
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
                self.frames += 1;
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
            "Label" => self.labels += 1,
            _ => {} // SpeedDial/CueList/… e desconhecidos: próximas fatias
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
    let SliderMode::Level { value, channels, .. } = &slider.mode else {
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
