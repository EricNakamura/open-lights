//! Paletas — porte do núcleo do `QLCPalette` (`engine/src/qlcpalette.{h,cpp}`):
//! leitura do `<Palette>` e resolução de valores por fixture
//! (`valuesFromFixtures`), incluindo o **fanning** (issue 11: tipos `Fan`,
//! `Layout`, `Amount`, `FanValue`; posições do `<Monitor>`). A criação/edição
//! de paletas fica na issue 21 — o elemento cru continua no `Workspace`.

use std::cmp::Ordering;

use crate::channel_preset::{Colour, Group};
use crate::doc::Doc;
use crate::scene::SceneValue;
use crate::xml::Element;

/// `QLCPalette::FanningType` — atributo `Fan`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FanningType {
    Flat,
    Linear,
    Sine,
    Square,
    Saw,
}

impl FanningType {
    pub fn from_type(value: &str) -> Self {
        match value {
            "Linear" => Self::Linear,
            "Sine" => Self::Sine,
            "Square" => Self::Square,
            "Saw" => Self::Saw,
            _ => Self::Flat,
        }
    }
}

/// `QLCPalette::FanningLayout` — atributo `Layout` (eixo + direção).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FanningLayout {
    XAscending,
    XDescending,
    XCentered,
    YAscending,
    YDescending,
    YCentered,
    ZAscending,
    ZDescending,
    ZCentered,
}

impl FanningLayout {
    pub fn from_type(value: &str) -> Self {
        match value {
            "XDescending" => Self::XDescending,
            "XCentered" => Self::XCentered,
            "YAscending" => Self::YAscending,
            "YDescending" => Self::YDescending,
            "YCentered" => Self::YCentered,
            "ZAscending" => Self::ZAscending,
            "ZDescending" => Self::ZDescending,
            "ZCentered" => Self::ZCentered,
            _ => Self::XAscending,
        }
    }

    /// Índice do eixo em `[x, y, z]`.
    fn axis(self) -> usize {
        match self {
            Self::XAscending | Self::XDescending | Self::XCentered => 0,
            Self::YAscending | Self::YDescending | Self::YCentered => 1,
            Self::ZAscending | Self::ZDescending | Self::ZCentered => 2,
        }
    }

    fn centered(self) -> bool {
        matches!(self, Self::XCentered | Self::YCentered | Self::ZCentered)
    }

    fn descending(self) -> bool {
        matches!(self, Self::XDescending | Self::YDescending | Self::ZDescending)
    }
}

/// `FanValue`: int nos tipos de intensidade/posição; cor `#rrggbb` no `Color`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FanValue {
    Int(i32),
    Color(u8, u8, u8),
}

/// `QLCPalette::PaletteType` — os nomes do atributo `Type` do `.qxw`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaletteKind {
    Undefined,
    Dimmer,
    Color,
    Pan,
    Tilt,
    PanTilt,
    Shutter,
    Gobo,
    Zoom,
    Position3D,
}

impl PaletteKind {
    pub fn from_type(value: &str) -> Self {
        match value {
            "Dimmer" => Self::Dimmer,
            "Color" => Self::Color,
            "Pan" => Self::Pan,
            "Tilt" => Self::Tilt,
            "PanTilt" => Self::PanTilt,
            "Shutter" => Self::Shutter,
            "Gobo" => Self::Gobo,
            "Zoom" => Self::Zoom,
            "Position3D" => Self::Position3D,
            _ => Self::Undefined,
        }
    }

    pub fn as_type(self) -> &'static str {
        match self {
            Self::Dimmer => "Dimmer",
            Self::Color => "Color",
            Self::Pan => "Pan",
            Self::Tilt => "Tilt",
            Self::PanTilt => "PanTilt",
            Self::Shutter => "Shutter",
            Self::Gobo => "Gobo",
            Self::Zoom => "Zoom",
            Self::Position3D => "Position3D",
            Self::Undefined => "",
        }
    }
}

/// `QLCCapability::Preset` — nomes na **ordem do enum do fork** (`qlccapability.h`):
/// o `Value` das paletas `Shutter` guarda o índice, e as `<Capability>` do `.qxf`
/// guardam o nome.
pub const CAPABILITY_PRESETS: [&str; 65] = [
    "Custom",
    "SlowToFast",
    "FastToSlow",
    "NearToFar",
    "FarToNear",
    "BigToSmall",
    "SmallToBig",
    "ShutterOpen",
    "ShutterClose",
    "StrobeSlowToFast",
    "StrobeFastToSlow",
    "StrobeRandom",
    "StrobeRandomSlowToFast",
    "StrobeRandomFastToSlow",
    "StrobeFrequency",
    "StrobeFreqRange",
    "PulseSlowToFast",
    "PulseFastToSlow",
    "PulseFrequency",
    "PulseFreqRange",
    "RampUpSlowToFast",
    "RampUpFastToSlow",
    "RampDownSlowToFast",
    "RampDownFastToSlow",
    "RampUpFrequency",
    "RampUpFreqRange",
    "RampDownFrequency",
    "RampDownFreqRange",
    "RotationStop",
    "RotationIndexed",
    "RotationClockwise",
    "RotationClockwiseSlowToFast",
    "RotationClockwiseFastToSlow",
    "RotationCounterClockwise",
    "RotationCounterClockwiseSlowToFast",
    "RotationCounterClockwiseFastToSlow",
    "ColorMacro",
    "ColorDoubleMacro",
    "ColorWheelIndex",
    "GoboMacro",
    "GoboShakeMacro",
    "GenericPicture",
    "PrismEffectOn",
    "PrismEffectOff",
    "LampOn",
    "LampOff",
    "ResetAll",
    "ResetPanTilt",
    "ResetPan",
    "ResetTilt",
    "ResetMotors",
    "ResetGobo",
    "ResetColor",
    "ResetCMY",
    "ResetCTO",
    "ResetEffects",
    "ResetPrism",
    "ResetBlades",
    "ResetIris",
    "ResetFrost",
    "ResetZoom",
    "SilentModeOn",
    "SilentModeOff",
    "SilentModeAutomatic",
    "Alias",
];

#[derive(Debug, Clone, PartialEq)]
pub struct Palette {
    pub id: u32,
    pub kind: PaletteKind,
    pub name: String,
    /// `Value` cru do XML (formatos do fork — ver `rgb`/`wauv`/`dimmer`/`pan_tilt`).
    pub value: String,
    /// Presets capturados por atributo (bloco `<AttributeValues>`; ADR-0005):
    /// `(identificador do atributo, valor em graus/%)`. Vazio = paleta nativa.
    pub attributes: Vec<(String, f64)>,
    /// Fanning (issue 11): tipo do atributo `Fan` (default `Flat`).
    pub fanning: FanningType,
    pub layout: FanningLayout,
    /// `Amount` em % (default 100).
    pub amount: i32,
    fan_value: Option<FanValue>,
}

impl Palette {
    /// Paleta temporária em memória (sem ID/XML, sem fanning) — usada por
    /// geradores (ex.: o assistente de console monta as cenas a partir de
    /// paletas `Dimmer`/`Color`).
    pub fn temporary(kind: PaletteKind, value: &str) -> Self {
        Self {
            id: 0,
            kind,
            name: String::new(),
            value: value.to_string(),
            attributes: Vec::new(),
            fanning: FanningType::Flat,
            layout: FanningLayout::XAscending,
            amount: 100,
            fan_value: None,
        }
    }

    /// `Palette::loadXML`: ID obrigatório; `Type` inválido vira `Undefined`.
    pub fn from_element(element: &Element) -> Option<Self> {
        let id = element.attr("ID")?.parse().ok()?;
        let kind = PaletteKind::from_type(element.attr("Type").unwrap_or_default());
        let fan_value = match kind {
            PaletteKind::Dimmer
            | PaletteKind::Pan
            | PaletteKind::Tilt
            | PaletteKind::PanTilt
            | PaletteKind::Zoom => element
                .attr("FanValue")
                .and_then(|value| value.parse::<i32>().ok())
                .map(FanValue::Int),
            PaletteKind::Color => element.attr("FanValue").and_then(|value| {
                let hex = value.strip_prefix('#')?;
                Some(FanValue::Color(hex_pair(hex, 0)?, hex_pair(hex, 2)?, hex_pair(hex, 4)?))
            }),
            _ => None,
        };
        let attributes = element
            .child("AttributeValues")
            .map(|block| {
                block
                    .children_named("Attribute")
                    .filter_map(|attribute| {
                        Some((
                            attribute.attr("Name")?.to_string(),
                            attribute.attr("Value")?.parse().ok()?,
                        ))
                    })
                    .collect()
            })
            .unwrap_or_default();
        Some(Self {
            id,
            kind,
            name: element.attr("Name").unwrap_or_default().to_string(),
            value: element.attr("Value").unwrap_or_default().to_string(),
            attributes,
            fanning: FanningType::from_type(element.attr("Fan").unwrap_or_default()),
            layout: FanningLayout::from_type(element.attr("Layout").unwrap_or_default()),
            amount: element
                .attr("Amount")
                .and_then(|value| value.parse().ok())
                .unwrap_or(100),
            fan_value,
        })
    }

    /// `rgbValue`: `#rrggbb` ou `#rrggbbwwaauv` (13 chars).
    pub fn rgb(&self) -> Option<(u8, u8, u8)> {
        let hex = self.value.strip_prefix('#')?;
        if hex.len() < 6 {
            return None;
        }
        Some((hex_pair(hex, 0)?, hex_pair(hex, 2)?, hex_pair(hex, 4)?))
    }

    /// `wauvValue`: só quando o `Value` tem os 13 chars (`#rrggbbwwaauv`).
    pub fn wauv(&self) -> Option<(u8, u8, u8)> {
        let hex = self.value.strip_prefix('#')?;
        if hex.len() != 12 {
            return None;
        }
        Some((hex_pair(hex, 6)?, hex_pair(hex, 8)?, hex_pair(hex, 10)?))
    }

    /// `Dimmer`/`Zoom`: `Value` float truncado para 0–255.
    pub fn level(&self) -> Option<u8> {
        let value: f64 = self.value.trim().parse().ok()?;
        Some(value.clamp(0.0, 255.0) as u8)
    }

    /// `PanTilt`: `"pan,tilt"` em graus.
    pub fn pan_tilt(&self) -> Option<(i32, i32)> {
        let (pan, tilt) = self.value.split_once(',')?;
        Some((pan.trim().parse().ok()?, tilt.trim().parse().ok()?))
    }

    /// `QLCPalette::valueFactor` — fator [0,1] do progresso pelo tipo/custo.
    fn value_factor(&self, progress: f64) -> f64 {
        let normalized = self.amount as f64 / 100.0;
        match self.fanning {
            FanningType::Flat => 1.0,
            FanningType::Linear => {
                if normalized < 1.0 {
                    if progress > normalized {
                        1.0
                    } else {
                        progress * normalized
                    }
                } else if normalized > 1.0 {
                    progress / normalized
                } else {
                    progress
                }
            }
            FanningType::Sine => {
                ((normalized * (progress * 360.0 + 270.0).to_radians()).sin() + 1.0) / 2.0
            }
            FanningType::Square => {
                if (normalized * (progress * 360.0).to_radians()).sin() < 0.0 {
                    1.0
                } else {
                    0.0
                }
            }
            // O fork deixa `Saw` sem efeito (o factor fica 1.0) — porte fiel.
            FanningType::Saw => 1.0,
        }
    }

    /// Graus com o offset do fanning (`int(fanValue * factor)`, com sinal nos
    /// layouts centered) — como o fork; sem fanning devolve os graus originais.
    fn fanned_degrees(&self, degrees: f32, factor: f64, centered_sign: f64) -> f32 {
        if self.fanning == FanningType::Flat {
            return degrees;
        }
        let int_fan = match self.fan_value {
            Some(FanValue::Int(value)) => value,
            _ => 0,
        };
        let mut offset = (int_fan as f64 * factor) as i32;
        if self.layout.centered() {
            offset = (offset as f64 * centered_sign) as i32;
        }
        (degrees as i32 + offset) as f32
    }

    /// `valuesFromFixtures` (issue 11: com fanning). A ordem das fixtures sai
    /// da posição do `<Monitor>` quando há `Fan` (layout asc/desc/centered); o
    /// fator de cada fixture vem do progresso (ou da distância ao centro).
    pub fn values_from_fixtures(&self, doc: &Doc, fixtures: &[u32]) -> Vec<SceneValue> {
        // Preset capturado (`<AttributeValues>`): resolve atributo → DMX por
        // fixture, sem passar pelas codificações nativas do fork.
        if !self.attributes.is_empty() {
            let mut values = Vec::new();
            for &id in fixtures {
                let Some(fixture) = doc.fixture(id) else {
                    continue;
                };
                for (name, value) in &self.attributes {
                    let Some(attribute) = crate::fixture_features::Attribute::from_id(name) else {
                        continue;
                    };
                    values.extend(fixture.attribute_scene_values(attribute, *value));
                }
            }
            return values;
        }
        let mut fixtures: Vec<u32> = fixtures.to_vec();
        let axis = self.layout.axis();
        let mut center = 0.0;
        let mut max_center_distance = 0.0;
        if self.fanning != FanningType::Flat {
            if self.layout.centered() {
                let mut min = f64::INFINITY;
                let mut max = f64::NEG_INFINITY;
                for &id in &fixtures {
                    let coord = doc.fixture_position(id)[axis];
                    min = min.min(coord);
                    max = max.max(coord);
                }
                center = (min + max) / 2.0;
                max_center_distance = (min - center).abs().max((max - center).abs());
            }
            // O fork ordena pela posição (sort não estável lá); sem fanning o
            // valor não depende da ordem, então aqui a ordenação só entra
            // quando muda o resultado — com sort estável (divergência segura).
            fixtures.sort_by(|&a, &b| {
                let pa = doc.fixture_position(a)[axis];
                let pb = doc.fixture_position(b)[axis];
                if self.layout.centered() {
                    let da = (pa - center).abs();
                    let db = (pb - center).abs();
                    if da == db {
                        pa.partial_cmp(&pb).unwrap_or(Ordering::Equal)
                    } else {
                        da.partial_cmp(&db).unwrap_or(Ordering::Equal)
                    }
                } else if self.layout.descending() {
                    pb.partial_cmp(&pa).unwrap_or(Ordering::Equal)
                } else {
                    pa.partial_cmp(&pb).unwrap_or(Ordering::Equal)
                }
            });
        }
        let count = fixtures.len();
        let mut progress = 0.0;
        let mut values = Vec::new();
        for &id in &fixtures {
            let Some(fixture) = doc.fixture(id) else {
                continue;
            };
            let mut factor = self.value_factor(progress);
            let mut centered_sign = 1.0;
            if self.layout.centered() {
                let coord = doc.fixture_position(id)[axis];
                centered_sign = if coord > center {
                    1.0
                } else if coord < center {
                    -1.0
                } else {
                    0.0
                };
                factor = if max_center_distance > 0.0 {
                    self.value_factor((coord - center).abs() / max_center_distance)
                } else {
                    self.value_factor(0.0)
                };
            }
            match self.kind {
                PaletteKind::Dimmer => {
                    let Some(level) = self.level() else {
                        continue;
                    };
                    let mut value = level as i32;
                    if self.fanning != FanningType::Flat {
                        let int_fan = match self.fan_value {
                            Some(FanValue::Int(value)) => value,
                            _ => 0,
                        };
                        value = ((int_fan - value) as f64 * factor + value as f64) as i32;
                    }
                    if let Some(channel) = fixture.master_intensity_channel() {
                        values.push(SceneValue {
                            fixture: id,
                            channel,
                            value: value as u8,
                        });
                    }
                    for head in 0..fixture.heads.len() {
                        if let Some(channel) =
                            fixture.head_channel_number(head, Group::Intensity, None)
                        {
                            values.push(SceneValue {
                                fixture: id,
                                channel,
                                value: value as u8,
                            });
                        }
                    }
                }
                PaletteKind::Color => {
                    let Some((red, green, blue)) = self.rgb() else {
                        continue;
                    };
                    let (red, green, blue) = if self.fanning != FanningType::Flat {
                        let (end_red, end_green, end_blue) = match self.fan_value {
                            Some(FanValue::Color(red, green, blue)) => (red, green, blue),
                            _ => (0, 0, 0),
                        };
                        (
                            (red as f64 + (end_red as f64 - red as f64) * factor).round() as u8,
                            (green as f64 + (end_green as f64 - green as f64) * factor).round()
                                as u8,
                            (blue as f64 + (end_blue as f64 - blue as f64) * factor).round() as u8,
                        )
                    } else {
                        (red, green, blue)
                    };
                    let wauv = self.wauv();
                    for head in 0..fixture.heads.len() {
                        let rgb = [Colour::Red, Colour::Green, Colour::Blue].map(|colour| {
                            fixture.head_channel_number(head, Group::Intensity, Some(colour))
                        });
                        if let [Some(red_ch), Some(green_ch), Some(blue_ch)] = rgb {
                            values.push(SceneValue {
                                fixture: id,
                                channel: red_ch,
                                value: red,
                            });
                            values.push(SceneValue {
                                fixture: id,
                                channel: green_ch,
                                value: green,
                            });
                            values.push(SceneValue {
                                fixture: id,
                                channel: blue_ch,
                                value: blue,
                            });
                        }
                        let cmy = [Colour::Cyan, Colour::Magenta, Colour::Yellow].map(|colour| {
                            fixture.head_channel_number(head, Group::Intensity, Some(colour))
                        });
                        if let [Some(cyan), Some(magenta), Some(yellow)] = cmy {
                            for (channel, value) in [
                                (cyan, 255 - red),
                                (magenta, 255 - green),
                                (yellow, 255 - blue),
                            ] {
                                values.push(SceneValue {
                                    fixture: id,
                                    channel,
                                    value,
                                });
                            }
                        }
                        if let Some((white, amber, uv)) = wauv {
                            for (colour, value) in [
                                (Colour::White, white),
                                (Colour::Amber, amber),
                                (Colour::UV, uv),
                            ] {
                                if let Some(channel) = fixture.head_channel_number(
                                    head,
                                    Group::Intensity,
                                    Some(colour),
                                ) {
                                    values.push(SceneValue {
                                        fixture: id,
                                        channel,
                                        value,
                                    });
                                }
                            }
                        }
                    }
                }
                PaletteKind::Pan => {
                    let Ok(degrees) = self.value.trim().parse::<f32>() else {
                        continue;
                    };
                    let degrees = self.fanned_degrees(degrees, factor, centered_sign);
                    values.extend(fixture.position_to_values(Group::Pan, degrees));
                }
                PaletteKind::Tilt => {
                    let Ok(degrees) = self.value.trim().parse::<f32>() else {
                        continue;
                    };
                    let degrees = self.fanned_degrees(degrees, factor, centered_sign);
                    values.extend(fixture.position_to_values(Group::Tilt, degrees));
                }
                PaletteKind::PanTilt => {
                    let Some((pan, tilt)) = self.pan_tilt() else {
                        continue;
                    };
                    let pan = self.fanned_degrees(pan as f32, factor, centered_sign);
                    let tilt = self.fanned_degrees(tilt as f32, factor, centered_sign);
                    values.extend(fixture.position_to_values(Group::Pan, pan));
                    values.extend(fixture.position_to_values(Group::Tilt, tilt));
                }
                PaletteKind::Shutter => {
                    // `Value` = "preset,percentual" (o preset é o índice do enum).
                    let Some((preset, percent)) = self.value.split_once(',') else {
                        continue;
                    };
                    let (Ok(preset), Ok(percent)) = (
                        preset.trim().parse::<usize>(),
                        percent.trim().parse::<i64>(),
                    ) else {
                        continue;
                    };
                    let Some(target) = CAPABILITY_PRESETS.get(preset) else {
                        continue;
                    };
                    for channel in 0..fixture.channels as u32 {
                        let Some(info) = fixture.channel_info.get(channel as usize) else {
                            continue;
                        };
                        if info.group != Group::Shutter {
                            continue;
                        }
                        let Some(capability) =
                            info.capabilities.iter().find(|cap| cap.preset == *target)
                        else {
                            continue;
                        };
                        // Open/Close = meio da faixa; o resto distribui o percentual
                        // (como o `valuesFromFixtures` do fork).
                        let dmx = if *target == "ShutterOpen" || *target == "ShutterClose" {
                            ((capability.min as u32 + capability.max as u32) / 2) as u8
                        } else {
                            let span = capability.max.saturating_sub(capability.min) as u32;
                            (capability.min as u32
                                + span * percent.clamp(0, 100) as u32 / 100)
                                as u8
                        };
                        values.push(SceneValue {
                            fixture: id,
                            channel,
                            value: dmx,
                        });
                        break;
                    }
                }
                PaletteKind::Zoom => {
                    // `Value` float 0–255 (como Dimmer no fork); o fanning
                    // interpola entre o valor e o `fan_value` (issue 21).
                    let Some(level) = self.level() else {
                        continue;
                    };
                    let mut value = level as i32;
                    if self.fanning != FanningType::Flat {
                        let int_fan = match self.fan_value {
                            Some(FanValue::Int(value)) => value,
                            _ => 0,
                        };
                        value = ((int_fan - value) as f64 * factor + value as f64) as i32;
                    }
                    for channel in 0..fixture.channels as u32 {
                        let Some(info) = fixture.channel_info.get(channel as usize) else {
                            continue;
                        };
                        if info.group == Group::Beam && !info.lsb {
                            values.push(SceneValue {
                                fixture: id,
                                channel,
                                value: value as u8,
                            });
                            break;
                        }
                    }
                }
                PaletteKind::Gobo => {
                    // `Value` = DMX cru do canal de gobo (como o fork).
                    let Ok(value) = self.value.trim().parse::<u8>() else {
                        continue;
                    };
                    for channel in 0..fixture.channels as u32 {
                        let Some(info) = fixture.channel_info.get(channel as usize) else {
                            continue;
                        };
                        if info.group == Group::Gobo && !info.lsb {
                            values.push(SceneValue {
                                fixture: id,
                                channel,
                                value,
                            });
                            break;
                        }
                    }
                }
                _ => {}
            }
            if count > 1 {
                progress += 1.0 / (count as f64 - 1.0);
            }
        }
        values
    }
}

fn hex_pair(hex: &str, index: usize) -> Option<u8> {
    u8::from_str_radix(hex.get(index..index + 2)?, 16).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::FixtureDefCache;
    use crate::fixture_def::FixtureDef;
    use crate::workspace::Workspace;

    const MINILED: &str = include_str!("../testdata/Generic-MiniLED.qxf");

    const MOVING: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE FixtureDefinition>\n\
<FixtureDefinition xmlns=\"http://www.qlcplus.org/FixtureDefinition\">\
<Manufacturer>Test</Manufacturer><Model>Moving</Model><Type>Moving Head</Type>\
<Channel Name=\"Pan\" Preset=\"PositionPan\"/>\
<Channel Name=\"Pan Fine\" Preset=\"PositionPanFine\"/>\
<Channel Name=\"Tilt\" Preset=\"PositionTilt\"/>\
<Mode Name=\"3ch\"><Channel Number=\"0\">Pan</Channel><Channel Number=\"1\">Pan Fine</Channel><Channel Number=\"2\">Tilt</Channel>\
<Head><Channel>0</Channel><Channel>1</Channel><Channel>2</Channel></Head>\
<Physical><Focus Type=\"Fixed\" PanMax=\"540\" TiltMax=\"270\"/></Physical></Mode>\
</FixtureDefinition>";

    fn palette(attributes: &[(&str, &str)]) -> Palette {
        let mut element = Element::new("Palette");
        for (name, value) in attributes {
            element.attrs.push((name.to_string(), value.to_string()));
        }
        Palette::from_element(&element).expect("paleta")
    }

    fn doc() -> Doc {
        let xml = "<?xml version=\"1.0\"?>\n<!DOCTYPE Workspace>\n<Workspace xmlns=\"x\"><Engine>\
<Fixture><Manufacturer>Generic</Manufacturer><Model>MiniLED</Model><Mode>6ch</Mode><ID>0</ID><Name>F</Name><Universe>0</Universe><Address>0</Address><Channels>6</Channels></Fixture>\
</Engine></Workspace>";
        let workspace = Workspace::load(xml).unwrap();
        let mut defs = FixtureDefCache::new();
        defs.insert(
            ("Generic".to_string(), "MiniLED".to_string()),
            FixtureDef::load(MINILED).unwrap(),
        );
        Doc::from_workspace(&workspace, &defs)
    }

    #[test]
    fn parses_types_and_values() {
        let warm = palette(&[
            ("ID", "3"),
            ("Type", "Color"),
            ("Name", "Branco Quente"),
            ("Value", "#FFE9C4"),
        ]);
        assert_eq!(warm.id, 3);
        assert_eq!(warm.kind, PaletteKind::Color);
        assert_eq!(warm.name, "Branco Quente");
        assert_eq!(warm.rgb(), Some((0xFF, 0xE9, 0xC4)));
        assert_eq!(warm.wauv(), None);

        let rgbw = palette(&[("ID", "4"), ("Type", "Color"), ("Value", "#112233445566")]);
        assert_eq!(rgbw.rgb(), Some((0x11, 0x22, 0x33)));
        assert_eq!(rgbw.wauv(), Some((0x44, 0x55, 0x66)));

        let dimmer = palette(&[("ID", "5"), ("Type", "Dimmer"), ("Value", "128.7")]);
        assert_eq!(dimmer.level(), Some(128));

        let pan_tilt = palette(&[("ID", "6"), ("Type", "PanTilt"), ("Value", "128,096")]);
        assert_eq!(pan_tilt.pan_tilt(), Some((128, 96)));

        assert_eq!(
            palette(&[("ID", "7"), ("Type", "Nope")]).kind,
            PaletteKind::Undefined
        );
    }

    #[test]
    fn color_and_dimmer_values_map_to_miniled_channels() {
        let doc = doc();
        let warm = palette(&[("ID", "0"), ("Type", "Color"), ("Value", "#FF8000")]);
        let values = warm.values_from_fixtures(&doc, &[0]);
        // MiniLED 6ch: head 0 = [Dimmer, Red, Green, Blue, White, Strobe].
        assert_eq!(
            values,
            vec![
                SceneValue {
                    fixture: 0,
                    channel: 2,
                    value: 255
                },
                SceneValue {
                    fixture: 0,
                    channel: 3,
                    value: 128
                },
                SceneValue {
                    fixture: 0,
                    channel: 4,
                    value: 0
                },
            ]
        );

        let rgbw = palette(&[("ID", "1"), ("Type", "Color"), ("Value", "#112233445566")]);
        let values = rgbw.values_from_fixtures(&doc, &[0]);
        assert!(values.contains(&SceneValue {
            fixture: 0,
            channel: 5,
            value: 0x44
        })); // White

        let dimmer = palette(&[("ID", "2"), ("Type", "Dimmer"), ("Value", "128")]);
        assert_eq!(
            dimmer.values_from_fixtures(&doc, &[0]),
            vec![SceneValue {
                fixture: 0,
                channel: 0,
                value: 128
            }]
        );

        // Fixture inexistente é ignorada; tipo não resolvido devolve vazio.
        assert!(warm.values_from_fixtures(&doc, &[99]).is_empty());
        let pan = palette(&[("ID", "3"), ("Type", "Pan"), ("Value", "128")]);
        assert!(pan.values_from_fixtures(&doc, &[0]).is_empty());
    }

    #[test]
    fn position_palettes_map_degrees_to_dmx() {
        let xml = "<?xml version=\"1.0\"?>\n<!DOCTYPE Workspace>\n<Workspace xmlns=\"x\"><Engine>\
<Fixture><Manufacturer>Test</Manufacturer><Model>Moving</Model><Mode>3ch</Mode><ID>0</ID><Name>M</Name><Universe>0</Universe><Address>0</Address><Channels>3</Channels></Fixture>\
</Engine></Workspace>";
        let workspace = Workspace::load(xml).unwrap();
        let mut defs = FixtureDefCache::new();
        defs.insert(
            ("Test".to_string(), "Moving".to_string()),
            FixtureDef::load(MOVING).unwrap(),
        );
        let doc = Doc::from_workspace(&workspace, &defs);

        // Pan 270° de 540° → 32767 (MSB 127 + LSB 255); Tilt 135° de 270° → 127.
        let pan = palette(&[("ID", "0"), ("Type", "Pan"), ("Value", "270")]);
        assert_eq!(
            pan.values_from_fixtures(&doc, &[0]),
            vec![
                SceneValue {
                    fixture: 0,
                    channel: 0,
                    value: 127
                },
                SceneValue {
                    fixture: 0,
                    channel: 1,
                    value: 255
                },
            ]
        );
        let tilt = palette(&[("ID", "1"), ("Type", "Tilt"), ("Value", "135")]);
        assert_eq!(
            tilt.values_from_fixtures(&doc, &[0]),
            vec![SceneValue {
                fixture: 0,
                channel: 2,
                value: 127
            }]
        );
        let both = palette(&[("ID", "2"), ("Type", "PanTilt"), ("Value", "540,270")]);
        assert_eq!(
            both.values_from_fixtures(&doc, &[0]),
            vec![
                SceneValue {
                    fixture: 0,
                    channel: 0,
                    value: 255
                },
                SceneValue {
                    fixture: 0,
                    channel: 1,
                    value: 255
                },
                SceneValue {
                    fixture: 0,
                    channel: 2,
                    value: 255
                },
            ]
        );
    }

    #[test]
    fn palette_element_round_trips_through_workspace() {
        let xml = "<?xml version=\"1.0\"?>\n<!DOCTYPE Workspace>\n<Workspace xmlns=\"x\"><Engine>\
<Palette ID=\"3\" Type=\"Color\" Name=\"Branco Quente\" Value=\"#FFE9C4\"/>\
</Engine></Workspace>";
        let workspace = Workspace::load(xml).unwrap();
        let saved = workspace.save();
        assert!(saved.contains(
            "<Palette ID=\"3\" Type=\"Color\" Name=\"Branco Quente\" Value=\"#FFE9C4\"/>"
        ));
        let palette = Palette::from_element(&workspace.engine.palettes[0]).unwrap();
        assert_eq!(palette.kind, PaletteKind::Color);
    }

    #[test]
    fn fanning_attributes_parse() {
        let sine = palette(&[
            ("ID", "0"),
            ("Type", "Dimmer"),
            ("Value", "100"),
            ("Fan", "Sine"),
            ("Layout", "YDescending"),
            ("Amount", "50"),
            ("FanValue", "200"),
        ]);
        assert_eq!(sine.fanning, FanningType::Sine);
        assert_eq!(sine.layout, FanningLayout::YDescending);
        assert_eq!(sine.amount, 50);
        assert_eq!(sine.fan_value, Some(FanValue::Int(200)));

        let flat = palette(&[("ID", "1"), ("Type", "Color"), ("Value", "#000000")]);
        assert_eq!(flat.fanning, FanningType::Flat);
        assert_eq!(flat.layout, FanningLayout::XAscending);
        assert_eq!(flat.amount, 100);

        let color_fan = palette(&[
            ("ID", "2"),
            ("Type", "Color"),
            ("Value", "#000000"),
            ("FanValue", "#FF8000"),
        ]);
        assert_eq!(color_fan.fan_value, Some(FanValue::Color(0xFF, 0x80, 0x00)));
    }

    /// Três MiniLED em X 0/100/200 — fonte do fanning por posição.
    fn fanning_doc() -> Doc {
        let xml = "<?xml version=\"1.0\"?>\n<!DOCTYPE Workspace>\n<Workspace xmlns=\"x\"><Engine>\
<Fixture><Manufacturer>Generic</Manufacturer><Model>MiniLED</Model><Mode>6ch</Mode><ID>0</ID><Name>F0</Name><Universe>0</Universe><Address>0</Address><Channels>6</Channels></Fixture>\
<Fixture><Manufacturer>Generic</Manufacturer><Model>MiniLED</Model><Mode>6ch</Mode><ID>1</ID><Name>F1</Name><Universe>0</Universe><Address>6</Address><Channels>6</Channels></Fixture>\
<Fixture><Manufacturer>Generic</Manufacturer><Model>MiniLED</Model><Mode>6ch</Mode><ID>2</ID><Name>F2</Name><Universe>0</Universe><Address>12</Address><Channels>6</Channels></Fixture>\
<Monitor DisplayMode=\"0\">\
<FxItem ID=\"0\" XPos=\"0\" YPos=\"0\" ZPos=\"0\"/>\
<FxItem ID=\"1\" XPos=\"100\" YPos=\"0\" ZPos=\"0\"/>\
<FxItem ID=\"2\" XPos=\"200\" YPos=\"0\" ZPos=\"0\"/>\
</Monitor>\
</Engine></Workspace>";
        let workspace = Workspace::load(xml).unwrap();
        let mut defs = FixtureDefCache::new();
        defs.insert(
            ("Generic".to_string(), "MiniLED".to_string()),
            FixtureDef::load(MINILED).unwrap(),
        );
        Doc::from_workspace(&workspace, &defs)
    }

    #[test]
    fn fanning_linear_dimmer_sorts_by_position_and_spreads() {
        let doc = fanning_doc();
        let palette = palette(&[
            ("ID", "0"),
            ("Type", "Dimmer"),
            ("Value", "100"),
            ("Fan", "Linear"),
            ("Layout", "XAscending"),
            ("Amount", "100"),
            ("FanValue", "255"),
        ]);
        // Entrada fora de ordem: a saída sai ordenada pela posição X.
        assert_eq!(
            palette.values_from_fixtures(&doc, &[2, 0, 1]),
            vec![
                SceneValue {
                    fixture: 0,
                    channel: 0,
                    value: 100
                },
                SceneValue {
                    fixture: 1,
                    channel: 0,
                    value: 177
                }, // 100 + 155 × 0.5
                SceneValue {
                    fixture: 2,
                    channel: 0,
                    value: 255
                },
            ]
        );
    }

    #[test]
    fn fanning_color_interpolates_towards_fan_value() {
        let doc = fanning_doc();
        let palette = palette(&[
            ("ID", "1"),
            ("Type", "Color"),
            ("Value", "#000000"),
            ("Fan", "Linear"),
            ("Layout", "XAscending"),
            ("FanValue", "#FF0000"),
        ]);
        assert_eq!(
            palette.values_from_fixtures(&doc, &[0, 2]),
            vec![
                SceneValue {
                    fixture: 0,
                    channel: 2,
                    value: 0
                },
                SceneValue {
                    fixture: 0,
                    channel: 3,
                    value: 0
                },
                SceneValue {
                    fixture: 0,
                    channel: 4,
                    value: 0
                },
                SceneValue {
                    fixture: 2,
                    channel: 2,
                    value: 255
                },
                SceneValue {
                    fixture: 2,
                    channel: 3,
                    value: 0
                },
                SceneValue {
                    fixture: 2,
                    channel: 4,
                    value: 0
                },
            ]
        );
    }

    #[test]
    fn fanning_centered_spreads_from_the_center() {
        let doc = fanning_doc();
        let palette = palette(&[
            ("ID", "2"),
            ("Type", "Dimmer"),
            ("Value", "100"),
            ("Fan", "Linear"),
            ("Layout", "XCentered"),
            ("FanValue", "255"),
        ]);
        // Centro (fixture 1) fica com o valor; as pontas recebem o FanValue.
        assert_eq!(
            palette.values_from_fixtures(&doc, &[0, 1, 2]),
            vec![
                SceneValue {
                    fixture: 1,
                    channel: 0,
                    value: 100
                },
                SceneValue {
                    fixture: 0,
                    channel: 0,
                    value: 255
                },
                SceneValue {
                    fixture: 2,
                    channel: 0,
                    value: 255
                },
            ]
        );
    }

    #[test]
    fn shutter_and_gobo_palettes_map_to_channels() {
        // Def sintética: canal de shutter com capabilities + gobo, modo 2ch.
        let effects = "<?xml version=\"1.0\"?>\n<!DOCTYPE FixtureDefinition>\n<FixtureDefinition xmlns=\"x\">\
<Manufacturer>Test</Manufacturer><Model>Effects</Model><Type>Moving Head</Type>\
<Channel Name=\"Shutter\" Preset=\"ShutterStrobeSlowFast\">\
<Capability Name=\"Open\" Preset=\"ShutterOpen\" Min=\"10\" Max=\"20\"/>\
<Capability Name=\"Strobe\" Preset=\"StrobeSlowToFast\" Min=\"50\" Max=\"150\"/>\
</Channel>\
<Channel Name=\"Gobo\" Preset=\"GoboWheel\"/>\
<Mode Name=\"2ch\"><Channel Number=\"0\">Shutter</Channel><Channel Number=\"1\">Gobo</Channel></Mode>\
</FixtureDefinition>";
        let xml = "<?xml version=\"1.0\"?>\n<!DOCTYPE Workspace>\n<Workspace xmlns=\"x\"><Engine>\
<Fixture><Manufacturer>Test</Manufacturer><Model>Effects</Model><Mode>2ch</Mode><ID>0</ID><Name>E</Name><Universe>0</Universe><Address>0</Address><Channels>2</Channels></Fixture>\
</Engine></Workspace>";
        let workspace = Workspace::load(xml).unwrap();
        let mut defs = FixtureDefCache::new();
        defs.insert(
            ("Test".to_string(), "Effects".to_string()),
            FixtureDef::load(effects).unwrap(),
        );
        let doc = Doc::from_workspace(&workspace, &defs);

        // ShutterOpen (índice 7 no enum do fork) → meio da faixa (10..20).
        let open = palette(&[("ID", "0"), ("Type", "Shutter"), ("Value", "7,50")]);
        assert_eq!(
            open.values_from_fixtures(&doc, &[0]),
            vec![SceneValue {
                fixture: 0,
                channel: 0,
                value: 15
            }]
        );
        // StrobeSlowToFast (índice 9) a 50% → 50 + 100 × 50/100.
        let strobe = palette(&[("ID", "1"), ("Type", "Shutter"), ("Value", "9,50")]);
        assert_eq!(
            strobe.values_from_fixtures(&doc, &[0]),
            vec![SceneValue {
                fixture: 0,
                channel: 0,
                value: 100
            }]
        );
        // Gobo: valor cru no canal de gobo.
        let gobo = palette(&[("ID", "2"), ("Type", "Gobo"), ("Value", "42")]);
        assert_eq!(
            gobo.values_from_fixtures(&doc, &[0]),
            vec![SceneValue {
                fixture: 0,
                channel: 1,
                value: 42
            }]
        );
    }

    #[test]
    fn zoom_palette_writes_the_beam_channel() {
        let effects = r#"<?xml version="1.0"?>
<!DOCTYPE FixtureDefinition>
<FixtureDefinition xmlns="x">
<Manufacturer>Test</Manufacturer><Model>Zoom</Model><Type>Moving Head</Type>
<Channel Name="Zoom" Preset="BeamZoomSmallBig"/>
<Mode Name="1ch"><Channel Number="0">Zoom</Channel></Mode>
</FixtureDefinition>"#;
        let xml = r#"<?xml version="1.0"?>
<!DOCTYPE Workspace>
<Workspace xmlns="x"><Engine>
<Fixture><Manufacturer>Test</Manufacturer><Model>Zoom</Model><Mode>1ch</Mode><ID>0</ID><Name>Z</Name><Universe>0</Universe><Address>0</Address><Channels>1</Channels></Fixture>
</Engine></Workspace>"#;
        let workspace = Workspace::load(xml).unwrap();
        let mut defs = FixtureDefCache::new();
        defs.insert(("Test".into(), "Zoom".into()), FixtureDef::load(effects).unwrap());
        let doc = Doc::from_workspace(&workspace, &defs);

        // Zoom é nível 0–255 truncado, no canal de Beam (issue 21).
        let zoom = palette(&[("ID", "0"), ("Type", "Zoom"), ("Value", "128")]);
        assert_eq!(
            zoom.values_from_fixtures(&doc, &[0]),
            vec![SceneValue { fixture: 0, channel: 0, value: 128 }]
        );
    }

    #[test]
    fn fanning_pan_offsets_degrees_per_fixture() {
        let xml = "<?xml version=\"1.0\"?>\n<!DOCTYPE Workspace>\n<Workspace xmlns=\"x\"><Engine>\
<Fixture><Manufacturer>Test</Manufacturer><Model>Moving</Model><Mode>3ch</Mode><ID>0</ID><Name>A</Name><Universe>0</Universe><Address>0</Address><Channels>3</Channels></Fixture>\
<Fixture><Manufacturer>Test</Manufacturer><Model>Moving</Model><Mode>3ch</Mode><ID>1</ID><Name>B</Name><Universe>0</Universe><Address>3</Address><Channels>3</Channels></Fixture>\
<Monitor DisplayMode=\"0\"><FxItem ID=\"0\" XPos=\"0\"/><FxItem ID=\"1\" XPos=\"10\"/></Monitor>\
</Engine></Workspace>";
        let workspace = Workspace::load(xml).unwrap();
        let mut defs = FixtureDefCache::new();
        defs.insert(
            ("Test".to_string(), "Moving".to_string()),
            FixtureDef::load(MOVING).unwrap(),
        );
        let doc = Doc::from_workspace(&workspace, &defs);

        // Pan 90 (de 540) com fanning 45: o segundo desloca para 135.
        let palette = palette(&[
            ("ID", "0"),
            ("Type", "Pan"),
            ("Value", "90"),
            ("Fan", "Linear"),
            ("FanValue", "45"),
        ]);
        assert_eq!(
            palette.values_from_fixtures(&doc, &[0, 1]),
            vec![
                SceneValue {
                    fixture: 0,
                    channel: 0,
                    value: 42
                }, // 10922
                SceneValue {
                    fixture: 0,
                    channel: 1,
                    value: 170
                },
                SceneValue {
                    fixture: 1,
                    channel: 0,
                    value: 63
                }, // 16383 (135°)
                SceneValue {
                    fixture: 1,
                    channel: 1,
                    value: 255
                },
            ]
        );
    }
}
