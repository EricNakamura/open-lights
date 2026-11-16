//! Doc — runtime do documento: universos, fixtures resolvidas (defs → grupos e
//! defaults por endereço, com a **primária** definindo sobreposições) e grupos
//! de canais (spec `f04-semantica-nucleo.md` §3.1; corpus §2.2).

use std::collections::HashMap;

use crate::channel_preset::{self, Group};
use crate::fadechannel::{CAN_FADE, HTP, INTENSITY, LTP};
use crate::fixture_def::{Channel as DefChannel, FixtureDef};
use crate::universe::{Forced, Universe, UNIVERSE_SIZE};
use crate::workspace::Workspace;
use crate::xml::{Element, Node};

/// Cache de definições por `(fabricante, modelo)`.
pub type FixtureDefCache = HashMap<(String, String), FixtureDef>;

#[derive(Debug, Clone, PartialEq)]
pub struct ChannelInfo {
    pub group: Group,
    pub default: u8,
}

#[derive(Debug, Clone)]
pub struct RuntimeFixture {
    pub id: u32,
    pub name: String,
    pub universe: u32,
    pub address: u32,
    pub channels: usize,
    pub channel_info: Vec<ChannelInfo>,
    pub exclude_fade: Vec<usize>,
    pub forced_htp: Vec<usize>,
    pub forced_ltp: Vec<usize>,
}

impl RuntimeFixture {
    /// Flags do `FadeChannel::autoDetect` para um canal relativo (spec §1.2).
    pub fn channel_flags(&self, channel: u32) -> u32 {
        let index = channel as usize;
        match self.channel_info.get(index) {
            Some(info) => {
                let mut flags = 0;
                if !self.exclude_fade.contains(&index) {
                    flags |= CAN_FADE;
                }
                if info.group == Group::Intensity {
                    flags |= HTP | INTENSITY;
                } else {
                    flags |= LTP;
                }
                if self.forced_htp.contains(&index) {
                    flags &= !LTP;
                    flags |= HTP;
                } else if self.forced_ltp.contains(&index) {
                    flags &= !HTP;
                    flags |= LTP;
                }
                flags
            }
            // Canal inexistente na fixture: HTP | Intensity | CanFade (como o C++).
            None => HTP | INTENSITY | CAN_FADE,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ChannelsGroup {
    pub id: u32,
    pub name: String,
    /// Pares `(fixture, canal relativo)`.
    pub channels: Vec<(u32, u32)>,
}

pub struct FixtureSpec<'a> {
    pub id: u32,
    pub name: &'a str,
    pub universe: u32,
    pub address: u32,
    pub channels: usize,
    pub mode: &'a str,
    pub def: Option<&'a FixtureDef>,
    pub exclude_fade: Vec<usize>,
    pub forced_htp: Vec<usize>,
    pub forced_ltp: Vec<usize>,
}

pub struct Doc {
    universes: Vec<Universe>,
    fixtures: Vec<RuntimeFixture>,
    channels_groups: Vec<ChannelsGroup>,
    /// Endereço absoluto → id da fixture dona (a primária define o canal).
    owners: HashMap<usize, u32>,
    /// Transição global do fork (runtime; alimentada pelo slider da VC).
    global_transition_time: u32,
}

impl Doc {
    pub fn new(universe_count: usize) -> Self {
        let count = universe_count.max(1);
        Self {
            universes: (0..count).map(|_| Universe::new()).collect(),
            fixtures: Vec::new(),
            channels_groups: Vec::new(),
            owners: HashMap::new(),
            global_transition_time: 0,
        }
    }

    /// Universos, grupos de canais e fixtures de um `.qxw` (na ordem — a
    /// primeira define sobreposições).
    pub fn from_workspace(workspace: &Workspace, defs: &FixtureDefCache) -> Self {
        let universe_count = workspace
            .engine
            .input_output_map
            .as_ref()
            .map(|map| map.children_named("Universe").count())
            .unwrap_or(0);
        let mut doc = Self::new(universe_count);
        for element in &workspace.engine.channels_groups {
            doc.add_channels_group(channels_group_from_element(element));
        }
        for fixture in &workspace.engine.fixtures {
            let manufacturer = fixture.manufacturer();
            let model = fixture.model();
            let def = defs.get(&(manufacturer, model));
            let name = fixture.name();
            let mode = fixture.mode();
            doc.add_fixture(FixtureSpec {
                id: fixture.id(),
                name: &name,
                universe: fixture.universe(),
                address: fixture.address(),
                channels: fixture.channels() as usize,
                mode: &mode,
                def,
                exclude_fade: index_list(&fixture.element, "ExcludeFade"),
                forced_htp: index_list(&fixture.element, "ForcedHTP"),
                forced_ltp: index_list(&fixture.element, "ForcedLTP"),
            });
        }
        doc
    }

    pub fn add_channels_group(&mut self, group: ChannelsGroup) {
        self.channels_groups.push(group);
    }

    /// Registra a fixture: grupos/defaults por endereço (máscaras do universo),
    /// pulando endereços já possuídos por outra fixture (spec §3.1).
    pub fn add_fixture(&mut self, spec: FixtureSpec) {
        while self.universes.len() <= spec.universe as usize {
            self.universes.push(Universe::new());
        }
        let channel_info = match spec.def {
            Some(def) => channel_info_for(def, spec.mode, spec.channels),
            // Sem def (ou modo): "dimmer genérico" com a contagem do arquivo.
            None => generic_dimmer_info(spec.channels),
        };
        for (index, info) in channel_info.iter().enumerate() {
            let local = spec.address as usize + index;
            if local >= UNIVERSE_SIZE {
                break;
            }
            let absolute = spec.universe as usize * UNIVERSE_SIZE + local;
            if self.owners.contains_key(&absolute) {
                continue; // a primária define o canal
            }
            self.owners.insert(absolute, spec.id);
            let forced = if spec.forced_htp.contains(&index) {
                Forced::Htp
            } else if spec.forced_ltp.contains(&index) {
                Forced::Ltp
            } else {
                Forced::None
            };
            let universe = &mut self.universes[spec.universe as usize];
            universe.set_channel_capability(local, info.group, forced);
            universe.set_channel_default_value(local, info.default);
        }
        self.fixtures.push(RuntimeFixture {
            id: spec.id,
            name: spec.name.to_string(),
            universe: spec.universe,
            address: spec.address,
            channels: spec.channels,
            channel_info,
            exclude_fade: spec.exclude_fade,
            forced_htp: spec.forced_htp,
            forced_ltp: spec.forced_ltp,
        });
    }

    pub fn universes(&self) -> &[Universe] {
        &self.universes
    }

    pub fn universes_mut(&mut self) -> &mut [Universe] {
        &mut self.universes
    }

    pub fn fixtures(&self) -> &[RuntimeFixture] {
        &self.fixtures
    }

    pub fn fixture(&self, id: u32) -> Option<&RuntimeFixture> {
        self.fixtures.iter().find(|fixture| fixture.id == id)
    }

    pub fn channels_groups(&self) -> &[ChannelsGroup] {
        &self.channels_groups
    }

    pub fn channels_group(&self, id: u32) -> Option<&ChannelsGroup> {
        self.channels_groups.iter().find(|group| group.id == id)
    }

    pub fn global_transition_time(&self) -> u32 {
        self.global_transition_time
    }

    pub fn set_global_transition_time(&mut self, ms: u32) {
        self.global_transition_time = ms;
    }
}

fn channel_info_for(def: &FixtureDef, mode_name: &str, channels: usize) -> Vec<ChannelInfo> {
    let Some(mode) = def.modes.iter().find(|mode| mode.name == mode_name) else {
        return generic_dimmer_info(channels);
    };
    (0..channels)
        .map(|index| {
            let name = mode
                .channels
                .iter()
                .find(|(number, _)| *number as usize == index)
                .map(|(_, name)| name.as_str());
            name.and_then(|name| def.channels.iter().find(|channel| channel.name == name))
                .map(|channel| ChannelInfo {
                    group: channel_group(channel),
                    default: channel
                        .default
                        .as_deref()
                        .and_then(|value| value.trim().parse().ok())
                        .unwrap_or(0),
                })
                .unwrap_or(ChannelInfo {
                    group: Group::NoGroup,
                    default: 0,
                })
        })
        .collect()
}

/// O `<Group>` explícito sobrescreve o grupo do preset (spec §3.1).
fn channel_group(channel: &DefChannel) -> Group {
    let explicit = channel.children.iter().find_map(|node| match node {
        Node::Element(element) if element.name == "Group" => Some(element.text()),
        _ => None,
    });
    if let Some(text) = explicit {
        if let Some(group) = group_from_text(text.trim()) {
            return group;
        }
    }
    channel
        .preset
        .as_deref()
        .and_then(channel_preset::preset)
        .map(|preset| preset.group)
        .unwrap_or(Group::NoGroup)
}

fn group_from_text(text: &str) -> Option<Group> {
    Some(match text {
        "Intensity" => Group::Intensity,
        "Colour" | "Color" => Group::Colour,
        "Gobo" => Group::Gobo,
        "Speed" => Group::Speed,
        "Pan" => Group::Pan,
        "Tilt" => Group::Tilt,
        "Shutter" => Group::Shutter,
        "Prism" => Group::Prism,
        "Beam" => Group::Beam,
        "Effect" => Group::Effect,
        "Maintenance" => Group::Maintenance,
        "Nothing" => Group::Nothing,
        "NoGroup" => Group::NoGroup,
        _ => return None,
    })
}

fn generic_dimmer_info(channels: usize) -> Vec<ChannelInfo> {
    (0..channels)
        .map(|_| ChannelInfo {
            group: Group::Intensity,
            default: 0,
        })
        .collect()
}

/// Lista `i,j,k` de um filho do `<Fixture>` (ex.: `ForcedHTP`).
fn index_list(element: &Element, child_name: &str) -> Vec<usize> {
    element
        .child(child_name)
        .map(|child| child.text())
        .unwrap_or_default()
        .split(',')
        .filter_map(|part| part.trim().parse().ok())
        .collect()
}

fn channels_group_from_element(element: &Element) -> ChannelsGroup {
    let channels = element
        .text()
        .split(',')
        .filter_map(|part| part.trim().parse::<u32>().ok())
        .collect::<Vec<u32>>()
        .chunks_exact(2)
        .map(|pair| (pair[0], pair[1]))
        .collect();
    ChannelsGroup {
        id: element.attr("ID").and_then(|value| value.parse().ok()).unwrap_or(0),
        name: element.attr("Name").unwrap_or_default().to_string(),
        channels,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::universe::{MASK_HTP, MASK_INTENSITY, MASK_LTP};

    const MINILED: &str = include_str!("../testdata/Generic-MiniLED.qxf");
    const LEGACY: &str = include_str!("../testdata/Legacy.qxw");

    fn defs() -> FixtureDefCache {
        let def = FixtureDef::load(MINILED).unwrap();
        let mut cache = FixtureDefCache::new();
        cache.insert(("Generic".to_string(), "MiniLED".to_string()), def);
        cache
    }

    fn miniled_spec<'a>(id: u32, address: u32, def: &'a FixtureDef) -> FixtureSpec<'a> {
        FixtureSpec {
            id,
            name: "F",
            universe: 0,
            address,
            channels: 6,
            mode: "6ch",
            def: Some(def),
            exclude_fade: vec![],
            forced_htp: vec![],
            forced_ltp: vec![],
        }
    }

    #[test]
    fn resolves_groups_from_preset_and_registers_masks() {
        let def = FixtureDef::load(MINILED).unwrap();
        let mut doc = Doc::new(1);
        doc.add_fixture(miniled_spec(0, 0, &def));

        let fixture = &doc.fixtures()[0];
        assert_eq!(fixture.channel_info[0].group, Group::Intensity); // Dimmer
        assert_eq!(fixture.channel_info[1].group, Group::Shutter); // Strobe
        assert_eq!(fixture.channel_info[2].group, Group::Intensity); // Red

        let universe = &doc.universes()[0];
        assert_eq!(universe.channel_mask(0), MASK_HTP | MASK_INTENSITY);
        assert_eq!(universe.channel_mask(1), MASK_LTP);
        assert_eq!(universe.channel_mask(2), MASK_HTP | MASK_INTENSITY);
    }

    #[test]
    fn overlap_primary_wins() {
        let def = FixtureDef::load(MINILED).unwrap();
        let mut doc = Doc::new(1);
        doc.add_fixture(miniled_spec(0, 0, &def)); // cobre 0..6
        doc.add_fixture(FixtureSpec {
            forced_ltp: vec![0], // se a B ganhasse o endereço 2, a máscara viraria LTP
            ..miniled_spec(1, 2, &def) // cobre 2..8
        });

        let universe = &doc.universes()[0];
        assert_eq!(universe.channel_mask(2), MASK_HTP | MASK_INTENSITY); // da A
        assert_eq!(universe.channel_mask(6), MASK_HTP | MASK_INTENSITY); // da B (novo)
    }

    #[test]
    fn missing_def_degrades_to_generic_dimmer() {
        let mut doc = Doc::new(1);
        doc.add_fixture(FixtureSpec {
            id: 0,
            name: "X",
            universe: 0,
            address: 0,
            channels: 3,
            mode: "?",
            def: None,
            exclude_fade: vec![],
            forced_htp: vec![],
            forced_ltp: vec![],
        });
        assert!(doc.fixtures()[0]
            .channel_info
            .iter()
            .all(|info| info.group == Group::Intensity));
        assert_eq!(doc.universes()[0].channel_mask(0), MASK_HTP | MASK_INTENSITY);
    }

    #[test]
    fn channel_flags_follow_group_and_forced() {
        let def = FixtureDef::load(MINILED).unwrap();
        let mut doc = Doc::new(1);
        doc.add_fixture(FixtureSpec {
            exclude_fade: vec![2],
            forced_ltp: vec![0],
            ..miniled_spec(0, 0, &def)
        });
        let fixture = &doc.fixtures()[0];
        let flags_0 = fixture.channel_flags(0);
        assert!(flags_0 & LTP != 0 && flags_0 & HTP == 0); // forçado LTP
        assert!(fixture.channel_flags(1) & LTP != 0); // shutter
        assert!(fixture.channel_flags(2) & CAN_FADE == 0); // excluído do fade
        assert!(fixture.channel_flags(9) & INTENSITY != 0); // fora da fixture
    }

    #[test]
    fn from_workspace_legacy_registers_everything() {
        let workspace = Workspace::load(LEGACY).unwrap();
        let doc = Doc::from_workspace(&workspace, &defs());
        assert_eq!(doc.fixtures().len(), 9);
        assert_eq!(doc.fixtures()[0].address, 0);
        assert_eq!(doc.fixtures()[1].address, 16);
        assert_eq!(doc.channels_groups().len(), 4);
        let universe = &doc.universes()[0];
        assert_eq!(universe.channel_mask(0), MASK_HTP | MASK_INTENSITY);
        assert_eq!(universe.channel_mask(1), MASK_LTP); // Strobe
    }
}
