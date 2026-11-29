//! Definições de fixture (`.qxf`): leitura/escrita fiéis ao fork.
//! Contrato do corpus: DTD `FixtureDefinition` obrigatório, ≥1 modo, canais
//! não usados por nenhum modo sobrevivem ao round-trip (R1/R4/R5).

use crate::xml::{self, Document, Element, Node, XmlError};
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub struct FixtureDef {
    pub manufacturer: String,
    pub model: String,
    pub type_name: String,
    pub creator: Option<Element>,
    pub channels: Vec<Channel>,
    pub modes: Vec<Mode>,
    pub physical: Option<Element>,
    /// Nome do arquivo de origem no diretório de definições (preenchido pelo
    /// host no `load_defs`; o editor usa para sobrescrever o mesmo `.qxf`).
    pub source: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Channel {
    pub name: String,
    pub preset: Option<String>,
    pub default: Option<String>,
    pub channel_type: Option<String>,
    /// `Group`/`Colour`/`Capability`/`ChannelModifier` — preservados como
    /// árvore (R5). Os modifiers da definição (issue 23) são os filhos
    /// `<ChannelModifier>` aqui dentro.
    pub children: Vec<Node>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Mode {
    pub name: String,
    /// `Number` → nome do canal.
    pub channels: Vec<(u32, String)>,
    pub heads: Vec<Vec<u32>>,
    pub physical: Option<Element>,
}

#[derive(Debug)]
pub enum LoadError {
    Xml(XmlError),
    NotFixtureDefinition,
    NoModes,
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoadError::Xml(error) => write!(f, "{error}"),
            LoadError::NotFixtureDefinition => {
                write!(f, "não é uma FixtureDefinition (DOCTYPE/raiz)")
            }
            LoadError::NoModes => write!(f, "FixtureDefinition sem nenhum <Mode>"),
        }
    }
}

impl std::error::Error for LoadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            LoadError::Xml(error) => Some(error),
            _ => None,
        }
    }
}

impl FixtureDef {
    pub fn load(input: &str) -> Result<Self, LoadError> {
        let document = xml::parse(input).map_err(LoadError::Xml)?;
        if document.doctype.as_deref() != Some("FixtureDefinition")
            || document.root.name != "FixtureDefinition"
        {
            return Err(LoadError::NotFixtureDefinition);
        }
        let root = &document.root;

        let channels = root
            .children_named("Channel")
            .map(|element| Channel {
                name: element.attr("Name").unwrap_or_default().to_string(),
                preset: element.attr("Preset").map(str::to_string),
                default: element.attr("Default").map(str::to_string),
                channel_type: element.attr("Type").map(str::to_string),
                children: element.children.clone(),
            })
            .collect();

        let modes: Vec<Mode> = root
            .children_named("Mode")
            .map(|element| Mode {
                name: element.attr("Name").unwrap_or_default().to_string(),
                channels: element
                    .children_named("Channel")
                    .map(|channel| {
                        (
                            channel
                                .attr("Number")
                                .and_then(|n| n.parse().ok())
                                .unwrap_or(0),
                            channel.text().trim().to_string(),
                        )
                    })
                    .collect(),
                heads: element
                    .children_named("Head")
                    .map(|head| {
                        head.children_named("Channel")
                            .filter_map(|channel| channel.text().trim().parse().ok())
                            .collect()
                    })
                    .collect(),
                physical: element.child("Physical").cloned(),
            })
            .collect();

        if modes.is_empty() {
            return Err(LoadError::NoModes);
        }

        Ok(Self {
            manufacturer: text_of(root, "Manufacturer"),
            model: text_of(root, "Model"),
            type_name: {
                let value = text_of(root, "Type");
                if value.is_empty() {
                    "Other".to_string()
                } else {
                    value
                }
            },
            creator: root.child("Creator").cloned(),
            channels,
            modes,
            physical: root.child("Physical").cloned(),
            source: None,
        })
    }

    pub fn save(&self) -> String {
        let mut root = Element::new("FixtureDefinition");
        root.attrs.push((
            "xmlns".into(),
            "http://www.qlcplus.org/FixtureDefinition".into(),
        ));
        if let Some(creator) = &self.creator {
            root.children.push(Node::Element(creator.clone()));
        }
        root.children
            .push(text_element("Manufacturer", &self.manufacturer));
        root.children.push(text_element("Model", &self.model));
        root.children.push(text_element("Type", &self.type_name));
        for channel in &self.channels {
            let mut element = Element::new("Channel");
            element.attrs.push(("Name".into(), channel.name.clone()));
            if let Some(default) = &channel.default {
                element.attrs.push(("Default".into(), default.clone()));
            }
            // `QLCChannel::saveXML`: canal com preset grava só Name/Default/
            // Preset (o fork sintetiza grupo/cor/capabilities do preset).
            if let Some(preset) = channel.preset.as_deref().filter(|preset| !preset.is_empty()) {
                element.attrs.push(("Preset".into(), preset.to_string()));
                // Grupo/cor/capabilities são implícitos do preset (o fork os
                // sintetiza); filhos desconhecidos (ex.: ChannelModifier)
                // sobrevivem ao save.
                if let Some(channel_type) = &channel.channel_type {
                    element.attrs.push(("Type".into(), channel_type.clone()));
                }
                element.children = channel
                    .children
                    .iter()
                    .filter(|node| {
                        !matches!(node, Node::Element(child)
                            if matches!(child.name.as_str(), "Group" | "Colour" | "Capability"))
                    })
                    .cloned()
                    .collect();
                root.children.push(Node::Element(element));
                continue;
            }
            if let Some(channel_type) = &channel.channel_type {
                element.attrs.push(("Type".into(), channel_type.clone()));
            }
            element.children = channel.children.clone();
            root.children.push(Node::Element(element));
        }
        for mode in &self.modes {
            let mut element = Element::new("Mode");
            element.attrs.push(("Name".into(), mode.name.clone()));
            for (number, name) in &mode.channels {
                let mut channel = Element::new("Channel");
                channel.attrs.push(("Number".into(), number.to_string()));
                channel.children.push(Node::Text(name.clone()));
                element.children.push(Node::Element(channel));
            }
            for head in &mode.heads {
                let mut head_element = Element::new("Head");
                for index in head {
                    head_element
                        .children
                        .push(text_element("Channel", &index.to_string()));
                }
                element.children.push(Node::Element(head_element));
            }
            if let Some(physical) = &mode.physical {
                element.children.push(Node::Element(physical.clone()));
            }
            root.children.push(Node::Element(element));
        }
        if let Some(physical) = &self.physical {
            root.children.push(Node::Element(physical.clone()));
        }
        Document {
            doctype: Some("FixtureDefinition".into()),
            root,
        }
        .to_string()
    }
}

fn text_of(element: &Element, child_name: &str) -> String {
    element
        .child(child_name)
        .map(|child| child.text().trim().to_string())
        .unwrap_or_default()
}

/// Modificadores da definição (issue 23: os `<ChannelModifier>` de um
/// `<Channel>` do `.qxf`). O formato do fork usa `Modifier` (aceito também
/// `Type`); nomes desconhecidos são ignorados mas preservados no XML.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChannelModifier {
    Invert,
    Swap,
    Curve,
}

impl Channel {
    pub fn modifiers(&self) -> Vec<ChannelModifier> {
        self.children
            .iter()
            .filter_map(|node| {
                let Node::Element(element) = node else {
                    return None;
                };
                if element.name != "ChannelModifier" {
                    return None;
                }
                let raw = element
                    .attr("Modifier")
                    .or_else(|| element.attr("Type"))?
                    .to_ascii_lowercase();
                match raw.as_str() {
                    "invert" => Some(ChannelModifier::Invert),
                    "swap" => Some(ChannelModifier::Swap),
                    "curve" | "ramp" => Some(ChannelModifier::Curve),
                    _ => None,
                }
            })
            .collect()
    }
}

fn text_element(name: &str, text: &str) -> Node {
    let mut element = Element::new(name);
    element.children.push(Node::Text(text.to_string()));
    Node::Element(element)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    const MINILED: &str = include_str!("../testdata/Generic-MiniLED.qxf");
    const CHINA_V5: &str = include_str!("../testdata/miniLed-china.qxf");
    const CHINA_UNUSED_CHANNEL: &str = include_str!("../testdata/china-miniled.qxf");

    #[test]
    fn loads_real_production_def() {
        let def = FixtureDef::load(MINILED).unwrap();
        assert_eq!(def.manufacturer, "Generic");
        assert_eq!(def.model, "MiniLED");
        assert_eq!(def.type_name, "LED Bar (Beams)");
        assert_eq!(def.channels.len(), 6);
        assert!(
            def.channels
                .iter()
                .any(|channel| channel.preset.as_deref() == Some("IntensityMasterDimmer"))
        );
        assert_eq!(def.modes.len(), 1);
        assert_eq!(def.modes[0].name, "6ch");
        assert_eq!(def.modes[0].channels.len(), 6);
        assert_eq!(def.modes[0].heads, vec![vec![0, 2, 3, 4, 5, 1]]);
    }

    #[test]
    fn second_write_is_byte_stable() {
        for source in [MINILED, CHINA_V5, CHINA_UNUSED_CHANNEL] {
            let first = FixtureDef::load(source).unwrap().save();
            let second = FixtureDef::load(&first).unwrap().save();
            assert_eq!(first, second);
        }
    }

    #[test]
    fn channel_unused_by_modes_survives_with_children() {
        let def = FixtureDef::load(CHINA_UNUSED_CHANNEL).unwrap();
        let referenced: HashSet<&str> = def
            .modes
            .iter()
            .flat_map(|mode| mode.channels.iter().map(|(_, name)| name.as_str()))
            .collect();
        assert!(!referenced.contains("whiteDimmer"));

        let saved = def.save();
        let reloaded = FixtureDef::load(&saved).unwrap();
        let channel = reloaded
            .channels
            .iter()
            .find(|channel| channel.name == "whiteDimmer")
            .expect("canal não usado por modo deve sobreviver");
        assert!(
            channel
                .children
                .iter()
                .any(|node| matches!(node, Node::Element(e) if e.name == "Group"))
        );
        assert!(channel.children.iter().any(
            |node| matches!(node, Node::Element(e) if e.name == "Capability" && e.attr("Max") == Some("255"))
        ));
    }

    #[test]
    fn channel_modifiers_from_def_apply_to_dmx() {
        let source = r#"<?xml version="1.0"?>
<!DOCTYPE FixtureDefinition>
<FixtureDefinition xmlns="x">
<Manufacturer>Test</Manufacturer><Model>Mod</Model><Type>Other</Type>
<Channel Name="Dimmer" Preset="IntensityDimmer"><ChannelModifier Modifier="Invert"/><ChannelModifier Modifier="Curve"/></Channel>
<Channel Name="Pan" Preset="PositionPan"><ChannelModifier Type="Swap"/></Channel>
<Mode Name="2ch"><Channel Number="0">Dimmer</Channel><Channel Number="1">Pan</Channel></Mode>
</FixtureDefinition>"#;
        let def = FixtureDef::load(source).unwrap();
        assert_eq!(
            def.channels[0].modifiers(),
            vec![ChannelModifier::Invert, ChannelModifier::Curve]
        );
        assert_eq!(def.channels[1].modifiers(), vec![ChannelModifier::Swap]);
        // Round-trip: os modifiers sobrevivem ao save (R5).
        let reloaded = FixtureDef::load(&def.save()).unwrap();
        assert_eq!(reloaded.channels[0].modifiers(), def.channels[0].modifiers());
    }

    #[test]
    fn rejects_without_doctype() {
        let source = "<?xml version=\"1.0\"?>\n<FixtureDefinition xmlns=\"x\"/>";
        assert!(matches!(
            FixtureDef::load(source),
            Err(LoadError::NotFixtureDefinition)
        ));
    }

    #[test]
    fn rejects_without_modes() {
        let source = "<?xml version=\"1.0\"?>\n<!DOCTYPE FixtureDefinition>\n<FixtureDefinition xmlns=\"http://www.qlcplus.org/FixtureDefinition\"><Manufacturer>M</Manufacturer><Model>X</Model><Type>Other</Type><Channel Name=\"A\"/></FixtureDefinition>";
        assert!(matches!(FixtureDef::load(source), Err(LoadError::NoModes)));
    }
}
