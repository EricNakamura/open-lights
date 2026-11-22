//! Paletas — porte do núcleo do `QLCPalette` (`engine/src/qlcpalette.{h,cpp}`):
//! leitura do `<Palette>` e resolução de valores por fixture
//! (`valuesFromFixtures`). Fanning fica de fora na v1 (issue 11) e a
//! criação/edição na issue 21 — o elemento cru continua no `Workspace`.

use crate::channel_preset::{Colour, Group};
use crate::doc::Doc;
use crate::scene::SceneValue;
use crate::xml::Element;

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Palette {
    pub id: u32,
    pub kind: PaletteKind,
    pub name: String,
    /// `Value` cru do XML (formatos do fork — ver `rgb`/`wauv`/`dimmer`/`pan_tilt`).
    pub value: String,
}

impl Palette {
    /// `Palette::loadXML`: ID obrigatório; `Type` inválido vira `Undefined`.
    pub fn from_element(element: &Element) -> Option<Self> {
        let id = element.attr("ID")?.parse().ok()?;
        Some(Self {
            id,
            kind: PaletteKind::from_type(element.attr("Type").unwrap_or_default()),
            name: element.attr("Name").unwrap_or_default().to_string(),
            value: element.attr("Value").unwrap_or_default().to_string(),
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

    /// `valuesFromFixtures` (sem fanning): Dimmer e Color na v1. Pan/Tilt
    /// dependem de degrees→DMX das definições (issue 21) — ficam vazios.
    pub fn values_from_fixtures(&self, doc: &Doc, fixtures: &[u32]) -> Vec<SceneValue> {
        let mut values = Vec::new();
        for &id in fixtures {
            let Some(fixture) = doc.fixture(id) else {
                continue;
            };
            match self.kind {
                PaletteKind::Dimmer => {
                    let Some(level) = self.level() else { continue };
                    if let Some(channel) = fixture.master_intensity_channel() {
                        values.push(SceneValue {
                            fixture: id,
                            channel,
                            value: level,
                        });
                    }
                    for head in 0..fixture.heads.len() {
                        if let Some(channel) =
                            fixture.head_channel_number(head, Group::Intensity, None)
                        {
                            values.push(SceneValue {
                                fixture: id,
                                channel,
                                value: level,
                            });
                        }
                    }
                }
                PaletteKind::Color => {
                    let Some((red, green, blue)) = self.rgb() else {
                        continue;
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
                    values.extend(fixture.position_to_values(Group::Pan, degrees));
                }
                PaletteKind::Tilt => {
                    let Ok(degrees) = self.value.trim().parse::<f32>() else {
                        continue;
                    };
                    values.extend(fixture.position_to_values(Group::Tilt, degrees));
                }
                PaletteKind::PanTilt => {
                    let Some((pan, tilt)) = self.pan_tilt() else {
                        continue;
                    };
                    values.extend(fixture.position_to_values(Group::Pan, pan as f32));
                    values.extend(fixture.position_to_values(Group::Tilt, tilt as f32));
                }
                _ => {}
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
}
