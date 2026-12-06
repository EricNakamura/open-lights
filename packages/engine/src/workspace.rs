//! Documento `.qxw` (Workspace): superfície v1 tipada + preservação opaca (R5).
//! Ordem de escrita espelha o fork: Creator, Engine, VirtualConsole, SimpleDesk.
//! `Fixture`/`Function` legados direto sob Workspace migram para o Engine (como o fork).

use crate::xml::{self, Document, Element, Node, XmlError};
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub struct Workspace {
    /// Atributos da raiz (`xmlns`, `CurrentWindow`…) — preservados como lidos.
    pub attrs: Vec<(String, String)>,
    pub creator: Option<Element>,
    pub engine: Engine,
    /// Opaco até a F1.1 (widgets da VC).
    pub virtual_console: Option<Element>,
    /// Opaco (vazio no corpus).
    pub simple_desk: Option<Element>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Engine {
    pub autostart: Option<u32>,
    /// Opaco na v1 (a F0.5 tipa universos/patch de saída).
    pub input_output_map: Option<Element>,
    pub fixtures: Vec<Fixture>,
    pub fixture_groups: Vec<Element>,
    pub channels_groups: Vec<Element>,
    pub palettes: Vec<Element>,
    pub functions: Vec<Function>,
    /// Páginas de playback do console (issue 12) — opcional: arquivo antigo
    /// carrega sem o bloco e a grade cai no sequencial.
    pub console_pages: Vec<Element>,
    /// `<ConsoleShortcuts>` do console (tecla → função; opcional, como as
    /// páginas — o fork ignora/descarta o bloco ao salvar).
    pub console_shortcuts: Option<Element>,
    /// `<ConsoleFaders>` do console (faders de playback; opcional como as
    /// páginas — o fork ignora/descarta o bloco ao salvar).
    pub console_faders: Option<Element>,
    pub monitor: Option<Element>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Fixture {
    pub element: Element,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Function {
    pub element: Element,
    pub kind: FunctionKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FunctionKind {
    Scene,
    Chaser,
    Sequence,
    Collection,
    Script,
    Efx,
    Show,
    RgbMatrix,
    Audio,
    Video,
}

/// Modo de um fader de playback do console (`<ConsoleFader Mode="…">`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConsoleFaderMode {
    /// Master: escala só a intensidade (dimmer) da função.
    Intensity,
    /// Temp: crossfade de todos os canais entre o palco atual e a cena.
    Temp,
    /// Velocidade: escala fade/tempo da cena/matriz em runtime.
    Speed,
    /// Group Master: master de intensidade de um grupo (E1).
    Group,
    /// Speed Master global (E3): escala EFX/Chaser/RGBMatrix.
    SpeedMaster,
    /// Size Master global (E3): escala a amplitude dos EFX.
    SizeMaster,
}

impl ConsoleFaderMode {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "intensity" => Some(Self::Intensity),
            "temp" => Some(Self::Temp),
            "speed" => Some(Self::Speed),
            "group" => Some(Self::Group),
            "speed_master" => Some(Self::SpeedMaster),
            "size_master" => Some(Self::SizeMaster),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Intensity => "intensity",
            Self::Temp => "temp",
            Self::Speed => "speed",
            Self::Group => "group",
            Self::SpeedMaster => "speed_master",
            Self::SizeMaster => "size_master",
        }
    }
}

#[derive(Debug)]
pub enum LoadError {
    Xml(XmlError),
    NotWorkspace,
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoadError::Xml(error) => write!(f, "{error}"),
            LoadError::NotWorkspace => write!(f, "não é um Workspace (DOCTYPE/raiz)"),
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

impl Workspace {
    /// Show novo como o fork grava (`Doc` com 4 universos): Creator e
    /// `InputOutputMap` sem saídas, nada patchado.
    pub fn empty() -> Self {
        fn text_element(name: &str, text: &str) -> Element {
            let mut element = Element::new(name);
            element.children.push(Node::Text(text.into()));
            element
        }
        let mut creator = Element::new("Creator");
        for (tag, text) in [
            ("Name", "Open Lights"),
            ("Version", "0.1"),
            ("Author", "Open Lights"),
        ] {
            creator
                .children
                .push(Node::Element(text_element(tag, text)));
        }
        let mut map = Element::new("InputOutputMap");
        let mut beat = Element::new("BeatGenerator");
        beat.attrs.push(("BeatType".into(), "Disabled".into()));
        beat.attrs.push(("BPM".into(), "0".into()));
        map.children.push(Node::Element(beat));
        let mut server = Element::new("NetworkServer");
        for (key, value) in [
            ("Type", "Native"),
            ("AutoStart", "False"),
            ("Name", ""),
            ("Password", ""),
        ] {
            server.attrs.push((key.into(), value.into()));
        }
        map.children.push(Node::Element(server));
        for id in 0..4 {
            let mut universe = Element::new("Universe");
            universe
                .attrs
                .push(("Name".into(), format!("Universe {}", id + 1)));
            universe.attrs.push(("ID".into(), id.to_string()));
            map.children.push(Node::Element(universe));
        }
        Workspace {
            attrs: vec![
                ("xmlns".into(), "http://www.qlcplus.org/Workspace".into()),
                ("CurrentWindow".into(), "VirtualConsole".into()),
            ],
            creator: Some(creator),
            engine: Engine {
                input_output_map: Some(map),
                ..Engine::default()
            },
            virtual_console: None,
            simple_desk: None,
        }
    }

    pub fn load(input: &str) -> Result<Self, LoadError> {
        let document = xml::parse(input).map_err(LoadError::Xml)?;
        if document.doctype.as_deref() != Some("Workspace") || document.root.name != "Workspace" {
            return Err(LoadError::NotWorkspace);
        }
        let root = document.root;
        let mut workspace = Workspace {
            attrs: root.attrs.clone(),
            creator: None,
            engine: Engine::default(),
            virtual_console: None,
            simple_desk: None,
        };
        for child in root.children.iter().filter_map(as_element) {
            match child.name.as_str() {
                "Creator" => workspace.creator = Some(child.clone()),
                "Engine" => workspace.engine = Engine::load(child),
                "VirtualConsole" => workspace.virtual_console = Some(child.clone()),
                "SimpleDesk" => workspace.simple_desk = Some(child.clone()),
                // Legado: migram para o Engine (o fork carrega e salva lá).
                "Fixture" => workspace.engine.fixtures.push(Fixture {
                    element: child.clone(),
                }),
                "Function" => {
                    if let Some(function) = Function::load(child) {
                        workspace.engine.functions.push(function);
                    }
                }
                _ => {} // o fork descarta com aviso (R3 fica para o canal de avisos)
            }
        }
        Ok(workspace)
    }

    pub fn save(&self) -> String {
        let mut root = Element {
            name: "Workspace".into(),
            attrs: self.attrs.clone(),
            children: Vec::new(),
        };
        if let Some(creator) = &self.creator {
            root.children.push(Node::Element(creator.clone()));
        }
        root.children.push(Node::Element(self.engine.to_element()));
        if let Some(virtual_console) = &self.virtual_console {
            root.children.push(Node::Element(virtual_console.clone()));
        }
        if let Some(simple_desk) = &self.simple_desk {
            root.children.push(Node::Element(simple_desk.clone()));
        }
        Document {
            doctype: Some("Workspace".into()),
            root,
        }
        .to_string()
    }
}

impl Engine {
    fn load(element: &Element) -> Engine {
        let mut engine = Engine {
            autostart: element
                .attr("Autostart")
                .and_then(|value| value.parse().ok()),
            ..Engine::default()
        };
        for child in element.children.iter().filter_map(as_element) {
            match child.name.as_str() {
                "InputOutputMap" if engine.input_output_map.is_none() => {
                    engine.input_output_map = Some(child.clone());
                }
                "Fixture" => engine.fixtures.push(Fixture {
                    element: child.clone(),
                }),
                "FixtureGroup" => engine.fixture_groups.push(child.clone()),
                "ChannelsGroup" => engine.channels_groups.push(child.clone()),
                "Palette" => engine.palettes.push(child.clone()),
                "Function" => {
                    if let Some(function) = Function::load(child) {
                        engine.functions.push(function);
                    }
                }
                "ConsolePage" => engine.console_pages.push(child.clone()),
                "ConsoleShortcuts" if engine.console_shortcuts.is_none() => {
                    engine.console_shortcuts = Some(child.clone());
                }
                "ConsoleFaders" if engine.console_faders.is_none() => {
                    engine.console_faders = Some(child.clone());
                }
                "Monitor" => engine.monitor = Some(child.clone()),
                _ => {}
            }
        }
        engine
    }

    fn to_element(&self) -> Element {
        let mut element = Element::new("Engine");
        if let Some(autostart) = self.autostart {
            element
                .attrs
                .push(("Autostart".into(), autostart.to_string()));
        }
        if let Some(map) = &self.input_output_map {
            element.children.push(Node::Element(map.clone()));
        }
        for fixture in &self.fixtures {
            element
                .children
                .push(Node::Element(fixture.element.clone()));
        }
        for group in &self.fixture_groups {
            element.children.push(Node::Element(group.clone()));
        }
        for group in &self.channels_groups {
            element.children.push(Node::Element(group.clone()));
        }
        for palette in &self.palettes {
            element.children.push(Node::Element(palette.clone()));
        }
        for function in &self.functions {
            element
                .children
                .push(Node::Element(function.element.clone()));
        }
        for page in &self.console_pages {
            element.children.push(Node::Element(page.clone()));
        }
        if let Some(shortcuts) = &self.console_shortcuts {
            element.children.push(Node::Element(shortcuts.clone()));
        }
        if let Some(faders) = &self.console_faders {
            element.children.push(Node::Element(faders.clone()));
        }
        if let Some(monitor) = &self.monitor {
            element.children.push(Node::Element(monitor.clone()));
        }
        element
    }
}

impl Fixture {
    fn text(&self, name: &str) -> String {
        self.element
            .child(name)
            .map(|child| child.text().trim().to_string())
            .unwrap_or_default()
    }

    pub fn id(&self) -> u32 {
        self.text("ID").parse().unwrap_or(0)
    }

    pub fn name(&self) -> String {
        self.text("Name")
    }

    pub fn manufacturer(&self) -> String {
        self.text("Manufacturer")
    }

    pub fn model(&self) -> String {
        self.text("Model")
    }

    pub fn mode(&self) -> String {
        self.text("Mode")
    }

    pub fn universe(&self) -> u32 {
        self.text("Universe").parse().unwrap_or(0)
    }

    pub fn address(&self) -> u32 {
        self.text("Address").parse().unwrap_or(0)
    }

    /// Como o fork: canal inválido degrada para 1.
    pub fn channels(&self) -> u32 {
        self.text("Channels").parse().unwrap_or(1)
    }
}

impl Function {
    fn load(element: &Element) -> Option<Function> {
        let kind = FunctionKind::from_type(element.attr("Type")?)?;
        Some(Function {
            element: element.clone(),
            kind,
        })
    }

    pub fn id(&self) -> u32 {
        self.element
            .attr("ID")
            .and_then(|value| value.parse().ok())
            .unwrap_or(0)
    }

    pub fn name(&self) -> String {
        self.element.attr("Name").unwrap_or_default().to_string()
    }
}

impl FunctionKind {
    fn from_type(value: &str) -> Option<Self> {
        match value {
            "Scene" => Some(Self::Scene),
            "Chaser" => Some(Self::Chaser),
            "Sequence" => Some(Self::Sequence),
            "Collection" => Some(Self::Collection),
            "Script" => Some(Self::Script),
            "EFX" => Some(Self::Efx),
            "Show" => Some(Self::Show),
            "RGBMatrix" => Some(Self::RgbMatrix),
            "Audio" => Some(Self::Audio),
            "Video" => Some(Self::Video),
            _ => None, // tipo desconhecido: o fork descarta
        }
    }
}

fn as_element(node: &Node) -> Option<&Element> {
    match node {
        Node::Element(element) => Some(element),
        Node::Text(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    const LEGACY: &str = include_str!("../testdata/Legacy.qxw");
    const TEST_PATCH: &str = include_str!("../testdata/test-patch.qxw");
    const AUTOSAVE: &str = include_str!("../testdata/NewProject.autosave.qxw");

    #[test]
    fn loads_production_project() {
        let workspace = Workspace::load(LEGACY).unwrap();
        assert_eq!(workspace.engine.fixtures.len(), 9);
        let ids: Vec<u32> = workspace.engine.fixtures.iter().map(Fixture::id).collect();
        assert_eq!(ids, vec![0, 1, 2, 3, 4, 5, 6, 8, 9]); // buraco no 7 (R4)
        assert_eq!(workspace.engine.fixtures[0].name(), "MiniLED #1");
        assert_eq!(workspace.engine.fixtures[0].address(), 0);
        assert_eq!(workspace.engine.fixtures[1].address(), 16);
        assert_eq!(workspace.engine.fixtures[0].channels(), 6);

        assert_eq!(workspace.engine.functions.len(), 21);
        let mut kinds: HashMap<FunctionKind, usize> = HashMap::new();
        for function in &workspace.engine.functions {
            *kinds.entry(function.kind).or_default() += 1;
        }
        assert_eq!(kinds.get(&FunctionKind::Scene), Some(&18));
        assert_eq!(kinds.get(&FunctionKind::RgbMatrix), Some(&3));

        assert!(workspace.engine.input_output_map.is_some());
        assert!(workspace.engine.monitor.is_some());
        assert!(workspace.virtual_console.is_some());
        assert!(workspace.simple_desk.is_some());
        assert_eq!(
            workspace
                .attrs
                .iter()
                .find(|(key, _)| key == "CurrentWindow")
                .map(|(_, value)| value.as_str()),
            Some("VirtualConsole")
        );
    }

    #[test]
    fn second_write_is_byte_stable() {
        for source in [LEGACY, TEST_PATCH, AUTOSAVE] {
            let first = Workspace::load(source).unwrap().save();
            let second = Workspace::load(&first).unwrap().save();
            assert_eq!(first, second);
        }
    }

    #[test]
    fn overlap_addresses_are_preserved() {
        let workspace = Workspace::load(TEST_PATCH).unwrap();
        assert_eq!(workspace.engine.fixtures.len(), 3);
        assert_eq!(workspace.engine.fixtures[1].name(), "PAR 2 (overlap)");
        assert_eq!(workspace.engine.fixtures[1].address(), 2);

        let saved = workspace.save();
        let reloaded = Workspace::load(&saved).unwrap();
        assert_eq!(reloaded.engine.fixtures[1].address(), 2);
    }

    #[test]
    fn legacy_fixture_direct_under_workspace_migrates_to_engine() {
        let source = "<?xml version=\"1.0\"?>\n<!DOCTYPE Workspace>\n<Workspace xmlns=\"x\"><Fixture><ID>0</ID><Name>F</Name><Universe>0</Universe><Address>0</Address><Channels>1</Channels></Fixture></Workspace>";
        let workspace = Workspace::load(source).unwrap();
        assert_eq!(workspace.engine.fixtures.len(), 1);
        let saved = workspace.save();
        assert!(saved.contains("<Engine>"));
        assert!(saved.contains("<Name>F</Name>"));
    }

    #[test]
    fn unknown_elements_are_dropped_like_the_fork() {
        let source = "<?xml version=\"1.0\"?>\n<!DOCTYPE Workspace>\n<Workspace xmlns=\"x\"><Bogus/><Engine/></Workspace>";
        let workspace = Workspace::load(source).unwrap();
        assert!(!workspace.save().contains("Bogus"));
    }

    #[test]
    fn function_with_unknown_type_is_dropped() {
        let source = "<?xml version=\"1.0\"?>\n<!DOCTYPE Workspace>\n<Workspace xmlns=\"x\"><Engine><Function ID=\"0\" Type=\"Bogus\" Name=\"x\"/></Engine></Workspace>";
        let workspace = Workspace::load(source).unwrap();
        assert!(workspace.engine.functions.is_empty());
    }

    #[test]
    fn empty_workspace_has_the_fork_default_four_universes_and_round_trips() {
        let workspace = Workspace::empty();
        assert!(workspace.engine.fixtures.is_empty());
        assert!(workspace.engine.functions.is_empty());

        let saved = workspace.save();
        let loaded = Workspace::load(&saved).unwrap();
        assert_eq!(loaded.save(), saved); // R1
        let map = loaded.engine.input_output_map.expect("InputOutputMap");
        let universes: Vec<&Element> = map.children_named("Universe").collect();
        assert_eq!(universes.len(), 4);
        assert_eq!(universes[3].attr("Name"), Some("Universe 4"));
        assert_eq!(universes[3].attr("ID"), Some("3"));
        assert!(
            universes
                .iter()
                .all(|universe| universe.child("Output").is_none())
        );
    }

    #[test]
    fn console_pages_round_trip_and_are_optional() {
        // Arquivo antigo: sem bloco (a grade cai no sequencial).
        assert!(
            Workspace::load(LEGACY)
                .unwrap()
                .engine
                .console_pages
                .is_empty()
        );

        // Com bloco: preservado e a segunda escrita é byte-estável (R1).
        let source = "<?xml version=\"1.0\"?>\n<!DOCTYPE Workspace>\n<Workspace xmlns=\"x\"><Engine><ConsolePage ID=\"0\"><Cell Slot=\"4\" Function=\"2\"/></ConsolePage></Engine></Workspace>";
        let workspace = Workspace::load(source).unwrap();
        assert_eq!(workspace.engine.console_pages.len(), 1);
        let saved = workspace.save();
        assert!(saved.contains("<Cell Slot=\"4\" Function=\"2\"/>"));
        assert_eq!(Workspace::load(&saved).unwrap().save(), saved);

        // Página vazia (issue 34): sobrevive ao round-trip.
        let mut workspace = Workspace::load(source).unwrap();
        assert_eq!(crate::edit::console_add_page(&mut workspace), 1);
        assert_eq!(workspace.engine.console_pages.len(), 2);
        let saved = workspace.save();
        assert!(saved.contains("<ConsolePage ID=\"1\"/>"));
        let reloaded = Workspace::load(&saved).unwrap();
        assert_eq!(reloaded.engine.console_pages.len(), 2);
        assert_eq!(reloaded.save(), saved); // R1: segunda escrita byte-estável
    }

    #[test]
    fn rejects_without_workspace_doctype() {
        assert!(matches!(
            Workspace::load("<Workspace/>"),
            Err(LoadError::NotWorkspace)
        ));
    }
}
