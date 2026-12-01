//! Doc — runtime do documento: universos, fixtures resolvidas (defs → grupos,
//! cores e defaults por endereço, com a **primária** definindo sobreposições),
//! grupos de canais e **grupos de fixtures** (heads) para o RGBMatrix.
//! Spec: `notes/f04-semantica-nucleo.md` §3.1; corpus §2.2.

use std::collections::HashMap;

use crate::channel_preset::{self, Colour, Group};
use crate::fadechannel::{CAN_FADE, HTP, INTENSITY, LTP};
use crate::fixture_def::{Channel as DefChannel, FixtureDef};
use crate::fixture_features::{Attribute, AttributeUnit};
use crate::scene::SceneValue;
use crate::universe::{Forced, UNIVERSE_SIZE, Universe};
use crate::workspace::Workspace;
use crate::xml::{Element, Node};

/// Cache de definições por `(fabricante, modelo)`.
pub type FixtureDefCache = HashMap<(String, String), FixtureDef>;

#[derive(Debug, Clone, PartialEq)]
pub struct ChannelInfo {
    pub group: Group,
    /// `None` = sem cor (`NoColour`); alimenta o `channelNumber` dos heads.
    pub colour: Option<Colour>,
    /// Control byte LSB (presets `*Fine`).
    pub lsb: bool,
    pub default: u8,
    /// `<Capability Preset Min Max>` do canal, na ordem do arquivo — paletas
    /// `Shutter` (issue 21).
    pub capabilities: Vec<ChannelCapability>,
    /// `<ChannelModifier>` da definição (issue 23): inversão/swap/curva.
    pub modifiers: Vec<crate::fixture_def::ChannelModifier>,
    /// Atributo do programmer (páginas por feature group). `None` = canal não
    /// controlável (NoFunction/Maintenance) e fica fora das páginas.
    pub attribute: Option<Attribute>,
    /// A variante do preset inverte o DMX (`BigSmall`/`FastSlow`/…): o encoder
    /// mostra a semântica física.
    pub inverted: bool,
}

/// Uma `<Capability>` do canal do `.qxf` (`Preset` pelo nome, faixa DMX).
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelCapability {
    pub preset: String,
    pub min: u8,
    pub max: u8,
}

fn channel_capabilities(channel: &DefChannel) -> Vec<ChannelCapability> {
    channel
        .children
        .iter()
        .filter_map(|node| match node {
            Node::Element(element) if element.name == "Capability" => Some(ChannelCapability {
                preset: element.attr("Preset").unwrap_or_default().to_string(),
                min: element
                    .attr("Min")
                    .and_then(|value| value.parse().ok())
                    .unwrap_or(0),
                max: element
                    .attr("Max")
                    .and_then(|value| value.parse().ok())
                    .unwrap_or(0),
            }),
            _ => None,
        })
        .collect()
}

#[derive(Debug, Clone)]
pub struct RuntimeFixture {
    pub id: u32,
    pub name: String,
    pub universe: u32,
    pub address: u32,
    pub channels: usize,
    /// Modo da def (`<Mode>` do `.qxw`).
    pub mode: String,
    /// Fabricante/modelo do `<Fixture>` (para o diálogo de modo/definição).
    pub manufacturer: String,
    pub model: String,
    /// A definição e o modo (`.qxf`) foram encontrados? Sem isso o doc cai no
    /// dimmer genérico — o wizard de cenas não gera cor/move para essas.
    pub has_def: bool,
    pub channel_info: Vec<ChannelInfo>,
    /// Canais (relativos) por head, do modo da def (ex.: MiniLED `[0,2,3,4,5,1]`).
    pub heads: Vec<Vec<u32>>,
    /// Curso de Pan/Tilt em graus (`<Physical><Focus PanMax/TiltMax>`); `0` =
    /// default do fork (360/270) na conversão.
    pub pan_max: f32,
    pub tilt_max: f32,
    pub exclude_fade: Vec<usize>,
    pub forced_htp: Vec<usize>,
    pub forced_ltp: Vec<usize>,
    /// Override de Walk (E5): `(invert_pan, invert_tilt, swap_pan_tilt)`.
    /// Só runtime — não grava no `.qxw`.
    pub invert: (bool, bool, bool),
}

/// Atributo controlável de uma fixture, com MSB e LSB já pareados (uma
/// entrada por head). O programmer escreve e lê por aqui.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FixtureAttribute {
    pub attribute: Attribute,
    pub head: usize,
    pub msb: u32,
    pub lsb: Option<u32>,
    /// O DMX da variante é invertido (`BigSmall`/`FastSlow`/…).
    pub inverted: bool,
    /// Curso em graus (só Pan/Tilt); `0` = default do fork (360/270).
    pub range: f32,
}

impl RuntimeFixture {
    /// Atributos controláveis da fixture (um por canal MSB, com o LSB pareado).
    pub fn attributes(&self) -> Vec<FixtureAttribute> {
        let mut out = Vec::new();
        for channel in 0..self.channels as u32 {
            let Some(info) = self.channel_info.get(channel as usize) else {
                continue;
            };
            if info.lsb {
                continue;
            }
            let Some(attribute) = info.attribute else {
                continue;
            };
            let head = self.heads.iter().position(|head| head.contains(&channel));
            let lsb = (0..self.channels as u32).find(|&candidate| {
                self.channel_info
                    .get(candidate as usize)
                    .is_some_and(|info| {
                        info.lsb
                            && info.attribute == Some(attribute)
                            && self.heads.iter().position(|head| head.contains(&candidate)) == head
                    })
            });
            let range = match attribute {
                Attribute::Pan => self.pan_max,
                Attribute::Tilt => self.tilt_max,
                _ => 0.0,
            };
            out.push(FixtureAttribute {
                attribute,
                head: head.unwrap_or(0),
                msb: channel,
                lsb,
                inverted: info.inverted,
                range,
            });
        }
        out
    }

    /// Valor do atributo na unidade do encoder (graus/%), lendo os canais pelo
    /// `value` (programmer → base da origem). `None` = fixture sem o atributo.
    pub fn attribute_value(
        &self,
        attribute: Attribute,
        value: &impl Fn(u32, u32) -> Option<u8>,
    ) -> Option<f64> {
        let entry = self
            .attributes()
            .into_iter()
            .find(|entry| entry.attribute == attribute)?;
        self.attribute_entry_value(&entry, value)
    }

    /// Idem, para uma entrada específica (heads múltiplos).
    pub fn attribute_entry_value(
        &self,
        entry: &FixtureAttribute,
        value: &impl Fn(u32, u32) -> Option<u8>,
    ) -> Option<f64> {
        let msb = value(self.id, entry.msb)?;
        let dmx = match entry.lsb {
            // Sem LSB staged, o MSB vale como parte alta (8 bits → 16 bits).
            Some(lsb) => ((msb as u32) << 8) | value(self.id, lsb).unwrap_or(0) as u32,
            None => msb as u32,
        };
        Some(self.dmx_to_unit(&entry, dmx))
    }

    /// DMX → unidade do encoder (a inversão da variante volta à semântica
    /// física: 0 % = lento/estreito/near).
    fn dmx_to_unit(&self, entry: &FixtureAttribute, mut dmx: u32) -> f64 {
        let max = if entry.lsb.is_some() { 65535.0 } else { 255.0 };
        if entry.inverted {
            dmx = max as u32 - dmx;
        }
        match entry.attribute.unit() {
            AttributeUnit::Degrees => {
                let range = if entry.range > 0.0 {
                    entry.range as f64
                } else if entry.attribute == Attribute::Pan {
                    360.0
                } else {
                    270.0
                };
                (dmx as f64 * range / max * 10.0).round() / 10.0
            }
            AttributeUnit::Percent => (dmx as f64 * 1000.0 / max).round() / 10.0,
        }
    }

    /// Valores DMX para escrever o atributo a partir da unidade do encoder.
    /// Pan/Tilt usam graus (`position_to_values`, 16-bit); o resto é %.
    pub fn attribute_scene_values(&self, attribute: Attribute, value: f64) -> Vec<SceneValue> {
        if matches!(attribute, Attribute::Pan | Attribute::Tilt) {
            let group = if attribute == Attribute::Pan {
                Group::Pan
            } else {
                Group::Tilt
            };
            return self.position_to_values(group, value as f32);
        }
        let mut out = Vec::new();
        for entry in self
            .attributes()
            .into_iter()
            .filter(|entry| entry.attribute == attribute)
        {
            let max = if entry.lsb.is_some() { 65535.0 } else { 255.0 };
            let mut dmx = ((value.clamp(0.0, 100.0) / 100.0) * max).round() as u32;
            if entry.inverted {
                dmx = max as u32 - dmx;
            }
            match entry.lsb {
                Some(lsb) => {
                    out.push(SceneValue {
                        fixture: self.id,
                        channel: entry.msb,
                        value: (dmx >> 8) as u8,
                    });
                    out.push(SceneValue {
                        fixture: self.id,
                        channel: lsb,
                        value: (dmx & 0xff) as u8,
                    });
                }
                None => out.push(SceneValue {
                    fixture: self.id,
                    channel: entry.msb,
                    value: dmx as u8,
                }),
            }
        }
        out
    }

    /// Aplica os `<ChannelModifier>` da definição a um valor escrito (issue
    /// 23): Invert = 255-v; Curve = curva quadrática (applyCurve do fork);
    /// Swap é resolvido pelo par Pan/Tilt no chamador.
    pub fn apply_modifiers(&self, channel: usize, value: u8) -> u8 {
        let Some(info) = self.channel_info.get(channel) else {
            return value;
        };
        let mut value = value;
        for modifier in &info.modifiers {
            match modifier {
                crate::fixture_def::ChannelModifier::Invert => value = 255 - value,
                crate::fixture_def::ChannelModifier::Curve => {
                    let normalized = value as f32 / 255.0;
                    value = (normalized * normalized * 255.0).round() as u8;
                }
                crate::fixture_def::ChannelModifier::Swap => {}
            }
        }
        value
    }

    /// Canal relativo com `Swap` (troca Pan↔Tilt na escrita).
    pub fn swaps(&self, channel: usize) -> bool {
        self.channel_info.get(channel).is_some_and(|info| {
            info.modifiers
                .contains(&crate::fixture_def::ChannelModifier::Swap)
        })
    }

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

    /// `QLCFixtureHead::channelNumber` — primeiro canal do head com grupo+cor
    /// (e control byte MSB), como o motor do RGBMatrix usa.
    pub fn head_channel_number(
        &self,
        head: usize,
        group: Group,
        colour: Option<Colour>,
    ) -> Option<u32> {
        self.heads.get(head)?.iter().copied().find(|channel| {
            self.channel_info
                .get(*channel as usize)
                .map(|info| info.group == group && info.colour == colour && !info.lsb)
                .unwrap_or(false)
        })
    }

    /// `Fixture::masterIntensityChannel` — Intensity+NoColour+MSB **fora** de
    /// qualquer head (no MiniLED do corpus é `None`: o dimmer está no head).
    pub fn master_intensity_channel(&self) -> Option<u32> {
        let in_head = |channel: u32| self.heads.iter().any(|head| head.contains(&channel));
        (0..self.channels as u32).find(|&channel| {
            !in_head(channel)
                && self
                    .channel_info
                    .get(channel as usize)
                    .map(|info| {
                        info.group == Group::Intensity && info.colour.is_none() && !info.lsb
                    })
                    .unwrap_or(false)
        })
    }

    /// Canal LSB (`*Fine`) do head para o grupo (Pan/Tilt).
    pub fn head_channel_lsb(&self, head: usize, group: Group) -> Option<u32> {
        self.heads.get(head)?.iter().copied().find(|channel| {
            self.channel_info
                .get(*channel as usize)
                .map(|info| info.group == group && info.lsb)
                .unwrap_or(false)
        })
    }

    /// `Fixture::positionToValues` (absoluto): graus → DMX (MSB + LSB quando
    /// existe). O curso vem do `<Physical><Focus PanMax/TiltMax>` do modo/def;
    /// `0` cai no default do fork (360° pan / 270° tilt).
    pub fn position_to_values(&self, group: Group, degrees: f32) -> Vec<SceneValue> {
        // Walk (E5): swap troca os canais Pan↔Tilt; invert espelha o curso.
        let (invert_pan, invert_tilt, swap) = self.invert;
        let (group, invert) = if swap {
            match group {
                Group::Pan => (Group::Tilt, invert_pan),
                Group::Tilt => (Group::Pan, invert_tilt),
                _ => return Vec::new(),
            }
        } else {
            match group {
                Group::Pan => (Group::Pan, invert_pan),
                Group::Tilt => (Group::Tilt, invert_tilt),
                _ => return Vec::new(),
            }
        };
        let max = match group {
            Group::Pan => self.pan_max,
            Group::Tilt => self.tilt_max,
            _ => return Vec::new(),
        };
        let max = if max > 0.0 {
            max
        } else if group == Group::Pan {
            360.0
        } else {
            270.0
        };
        let degrees = degrees.clamp(0.0, max);
        let degrees = if invert { max - degrees } else { degrees };
        let dmx = (degrees * 65535.0 / max) as u16;
        let mut values: Vec<SceneValue> = Vec::new();
        for head in 0..self.heads.len() {
            let Some(msb) = self.head_channel_number(head, group, None) else {
                continue;
            };
            if values.iter().any(|value| value.channel == msb) {
                continue; // heads compartilhando o mesmo canal (chDone do fork)
            }
            values.push(SceneValue {
                fixture: self.id,
                channel: msb,
                value: (dmx >> 8) as u8,
            });
            if let Some(lsb) = self.head_channel_lsb(head, group) {
                values.push(SceneValue {
                    fixture: self.id,
                    channel: lsb,
                    value: (dmx & 0x00ff) as u8,
                });
            }
        }
        values
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GroupHead {
    pub x: u32,
    pub y: u32,
    pub fixture: u32,
    pub head: u32,
}

#[derive(Debug, Clone)]
pub struct FixtureGroup {
    pub id: u32,
    pub name: String,
    pub size: (u32, u32),
    /// Heads ordenados por `(y, x)` — a ordem do `QMap<QLCPoint>` do fork.
    pub heads: Vec<GroupHead>,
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
    pub manufacturer: &'a str,
    pub model: &'a str,
    pub def: Option<&'a FixtureDef>,
    pub exclude_fade: Vec<usize>,
    pub forced_htp: Vec<usize>,
    pub forced_ltp: Vec<usize>,
}

pub struct Doc {
    universes: Vec<Universe>,
    fixtures: Vec<RuntimeFixture>,
    fixture_groups: Vec<FixtureGroup>,
    channels_groups: Vec<ChannelsGroup>,
    /// Endereço absoluto → id da fixture dona (a primária define o canal).
    owners: HashMap<usize, u32>,
    /// Transição global do fork (runtime; alimentada pelo slider da VC).
    global_transition_time: u32,
    /// Posição do item base de cada fixture (`<Monitor><FxItem>`) — fanning de
    /// paletas (issue 11).
    monitor_positions: HashMap<u32, [f64; 3]>,
}

impl Doc {
    pub fn new(universe_count: usize) -> Self {
        let count = universe_count.max(1);
        Self {
            universes: (0..count).map(|_| Universe::new()).collect(),
            fixtures: Vec::new(),
            fixture_groups: Vec::new(),
            channels_groups: Vec::new(),
            owners: HashMap::new(),
            global_transition_time: 0,
            monitor_positions: HashMap::new(),
        }
    }

    /// Universos, grupos, fixtures e grupos de canais de um `.qxw` (na ordem —
    /// a primeira fixture define sobreposições).
    pub fn from_workspace(workspace: &Workspace, defs: &FixtureDefCache) -> Self {
        let universe_count = workspace
            .engine
            .input_output_map
            .as_ref()
            .map(|map| map.children_named("Universe").count())
            .unwrap_or(0);
        let mut doc = Self::new(universe_count);
        for element in &workspace.engine.fixture_groups {
            doc.fixture_groups.push(fixture_group_from_element(element));
        }
        for element in &workspace.engine.channels_groups {
            doc.add_channels_group(channels_group_from_element(element));
        }
        doc.monitor_positions = monitor_positions(workspace.engine.monitor.as_ref());
        for fixture in &workspace.engine.fixtures {
            let manufacturer = fixture.manufacturer();
            let model = fixture.model();
            let def = defs.get(&(manufacturer.clone(), model.clone()));
            let name = fixture.name();
            let mode = fixture.mode();
            doc.add_fixture(FixtureSpec {
                id: fixture.id(),
                name: &name,
                universe: fixture.universe(),
                address: fixture.address(),
                channels: fixture.channels() as usize,
                mode: &mode,
                manufacturer: &manufacturer,
                model: &model,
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

    /// Registra a fixture: grupos/cores/defaults por endereço (máscaras do
    /// universo), pulando endereços já possuídos (spec §3.1).
    pub fn add_fixture(&mut self, spec: FixtureSpec) {
        while self.universes.len() <= spec.universe as usize {
            self.universes.push(Universe::new());
        }
        let channel_info = match spec.def {
            Some(def) => channel_info_for(def, spec.mode, spec.channels),
            // Sem def (ou modo): "dimmer genérico" com a contagem do arquivo.
            None => generic_dimmer_info(spec.channels),
        };
        let mut heads = spec
            .def
            .and_then(|def| def.modes.iter().find(|mode| mode.name == spec.mode))
            .map(|mode| mode.heads.clone())
            .unwrap_or_default();
        // `Fixture::setFixtureDef` do fork (fixture.cpp:679): modo sem `<Head>`
        // ganha **um head com todos os canais**. Sem isso Pan/Tilt, EFX,
        // paletas e RGBMatrix não acham canal (wash/defs antigos).
        if heads.is_empty() {
            heads = vec![(0..spec.channels as u32).collect()];
        }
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
            mode: spec.mode.to_string(),
            manufacturer: spec.manufacturer.to_string(),
            model: spec.model.to_string(),
            has_def: spec
                .def
                .is_some_and(|def| def.modes.iter().any(|mode| mode.name == spec.mode)),
            channel_info,
            heads,
            pan_max: focus_limits(spec.def, spec.mode).0,
            tilt_max: focus_limits(spec.def, spec.mode).1,
            exclude_fade: spec.exclude_fade,
            forced_htp: spec.forced_htp,
            forced_ltp: spec.forced_ltp,
            invert: (false, false, false),
        });
    }

    pub fn universes(&self) -> &[Universe] {
        &self.universes
    }

    pub fn universes_mut(&mut self) -> &mut [Universe] {
        &mut self.universes
    }

    /// Fixture dona de um endereço absoluto (a primeira define o canal).
    pub fn owner_of(&self, address: usize) -> Option<u32> {
        self.owners.get(&address).copied()
    }

    pub fn fixtures(&self) -> &[RuntimeFixture] {
        &self.fixtures
    }

    pub fn fixture(&self, id: u32) -> Option<&RuntimeFixture> {
        self.fixtures.iter().find(|fixture| fixture.id == id)
    }

    /// Override de Walk (E5): inverte Pan/Tilt e/ou troca os eixos em runtime.
    pub fn set_fixture_invert(&mut self, id: u32, pan: bool, tilt: bool, swap: bool) -> bool {
        match self.fixtures.iter_mut().find(|fixture| fixture.id == id) {
            Some(fixture) => {
                fixture.invert = (pan, tilt, swap);
                true
            }
            None => false,
        }
    }

    /// Posição do item base da fixture no `<Monitor>` (fanning de paletas);
    /// sem `<FxItem>` a posição é a origem (como o `MonitorProperties` vazio).
    pub fn fixture_position(&self, id: u32) -> [f64; 3] {
        self.monitor_positions.get(&id).copied().unwrap_or([0.0; 3])
    }

    pub fn fixture_groups(&self) -> &[FixtureGroup] {
        &self.fixture_groups
    }

    /// Substitui os grupos de fixtures (edições de grupo no host, sem
    /// re-instanciar o runtime — seleção/RGBMatrix leem daqui).
    pub fn set_fixture_groups(&mut self, groups: Vec<FixtureGroup>) {
        self.fixture_groups = groups;
    }

    pub fn fixture_group(&self, id: u32) -> Option<&FixtureGroup> {
        self.fixture_groups.iter().find(|group| group.id == id)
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

/// `<Physical><Focus PanMax/TiltMax>` do modo (quando ele tem físico próprio)
/// ou da definição — `0` = default do fork (360/270) na conversão.
fn focus_limits(def: Option<&FixtureDef>, mode_name: &str) -> (f32, f32) {
    let Some(def) = def else {
        return (0.0, 0.0);
    };
    let mode_physical = def
        .modes
        .iter()
        .find(|mode| mode.name == mode_name)
        .and_then(|mode| mode.physical.as_ref());
    let Some(focus) = mode_physical
        .or(def.physical.as_ref())
        .and_then(|physical| physical.child("Focus"))
    else {
        return (0.0, 0.0);
    };
    (
        focus
            .attr("PanMax")
            .and_then(|value| value.parse().ok())
            .unwrap_or(0.0),
        focus
            .attr("TiltMax")
            .and_then(|value| value.parse().ok())
            .unwrap_or(0.0),
    )
}

pub fn channel_info_for(def: &FixtureDef, mode_name: &str, channels: usize) -> Vec<ChannelInfo> {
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
                .map(|channel| {
                    let preset = channel.preset.as_deref().and_then(channel_preset::preset);
                    ChannelInfo {
                        group: channel_group(channel),
                        colour: channel_colour(channel),
                        lsb: preset.map(|preset| preset.control_byte).unwrap_or(false),
                        attribute: channel_attribute(channel),
                        inverted: channel
                            .preset
                            .as_deref()
                            .is_some_and(Attribute::inverted_preset),
                        default: channel
                            .default
                            .as_deref()
                            .and_then(|value| value.trim().parse().ok())
                            .unwrap_or(0),
                        capabilities: channel_capabilities(channel),
                        modifiers: channel.modifiers(),
                    }
                })
                .unwrap_or(ChannelInfo {
                    group: Group::NoGroup,
                    colour: None,
                    lsb: false,
                    default: 0,
                    capabilities: Vec::new(),
                    modifiers: Vec::new(),
                    attribute: None,
                    inverted: false,
                })
        })
        .collect()
}

/// Atributo do canal: preset → nome do canal → grupo (último recurso).
fn channel_attribute(channel: &DefChannel) -> Option<Attribute> {
    if let Some(attribute) = channel.preset.as_deref().and_then(Attribute::from_preset) {
        return Some(attribute);
    }
    let name = channel.name.to_ascii_lowercase();
    let has = |needle: &str| name.contains(needle);
    let by_name = if has("master dimmer") || has("master intensity") {
        Some(Attribute::MasterDimmer)
    } else if has("pan") && has("speed") {
        Some(Attribute::PanSpeed)
    } else if has("tilt") && has("speed") {
        Some(Attribute::TiltSpeed)
    } else if has("speed") {
        Some(Attribute::PanTiltSpeed)
    } else if has("pan") {
        Some(Attribute::Pan)
    } else if has("tilt") {
        Some(Attribute::Tilt)
    } else if has("dimmer") || has("intensity") || has("intensidade") {
        Some(Attribute::Dimmer)
    } else if has("strobe") {
        Some(Attribute::Strobe)
    } else if has("iris") {
        Some(Attribute::Iris)
    } else if has("shutter") {
        Some(Attribute::Strobe)
    } else if has("gobo") && (has("index") || has("rotation") || has("rot")) {
        Some(Attribute::GoboIndex)
    } else if has("gobo") {
        Some(Attribute::GoboWheel)
    } else if has("zoom") {
        Some(Attribute::Zoom)
    } else if has("focus") {
        Some(Attribute::Focus)
    } else if has("prism") {
        Some(Attribute::PrismRotation)
    } else if has("red") || has("vermelho") {
        Some(Attribute::Red)
    } else if has("green") || has("verde") {
        Some(Attribute::Green)
    } else if has("blue") || has("azul") {
        Some(Attribute::Blue)
    } else if has("white") || has("branco") {
        Some(Attribute::White)
    } else if has("amber") || has("ambar") {
        Some(Attribute::Amber)
    } else if has("uv") || has("ultra") {
        Some(Attribute::Uv)
    } else if has("hue") || has("matiz") {
        Some(Attribute::Hue)
    } else if has("saturation") || has("saturação") || has("saturacao") {
        Some(Attribute::Saturation)
    } else {
        None
    };
    if by_name.is_some() {
        return by_name;
    }
    match channel_group(channel) {
        Group::Intensity => Some(Attribute::Dimmer),
        Group::Pan => Some(Attribute::Pan),
        Group::Tilt => Some(Attribute::Tilt),
        Group::Colour => Some(Attribute::ColorMixer),
        Group::Gobo => Some(Attribute::GoboWheel),
        Group::Shutter => Some(Attribute::Strobe),
        Group::Beam => Some(Attribute::Zoom),
        Group::Prism => Some(Attribute::PrismRotation),
        Group::Speed => Some(Attribute::PanTiltSpeed),
        _ => None,
    }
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

/// O `<Colour>` explícito vence o do preset.
fn channel_colour(channel: &DefChannel) -> Option<Colour> {
    let explicit = channel.children.iter().find_map(|node| match node {
        Node::Element(element) if element.name == "Colour" => Some(element.text()),
        _ => None,
    });
    if let Some(text) = explicit {
        if let Some(colour) = colour_from_text(text.trim()) {
            return Some(colour);
        }
    }
    channel
        .preset
        .as_deref()
        .and_then(channel_preset::preset)
        .and_then(|preset| preset.colour)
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

fn colour_from_text(text: &str) -> Option<Colour> {
    Some(match text {
        "Red" => Colour::Red,
        "Green" => Colour::Green,
        "Blue" => Colour::Blue,
        "Cyan" => Colour::Cyan,
        "Magenta" => Colour::Magenta,
        "Yellow" => Colour::Yellow,
        "Amber" => Colour::Amber,
        "White" => Colour::White,
        "UV" => Colour::UV,
        "Lime" => Colour::Lime,
        "Indigo" => Colour::Indigo,
        "NoColour" => Colour::NoColour,
        _ => return None,
    })
}

fn generic_dimmer_info(channels: usize) -> Vec<ChannelInfo> {
    (0..channels)
        .map(|_| ChannelInfo {
            group: Group::Intensity,
            colour: None,
            lsb: false,
            default: 0,
            capabilities: Vec::new(),
            modifiers: Vec::new(),
            attribute: Some(Attribute::Dimmer),
            inverted: false,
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

/// Posições do `<Monitor>` (issue 11): só o **item base** de cada fixture
/// (`<FxItem>` sem `Head`/`Linked`) — é o que o `QLCPalette` consulta
/// (`fixturePosition(id, 0, 0)`).
fn monitor_positions(monitor: Option<&Element>) -> HashMap<u32, [f64; 3]> {
    let mut positions = HashMap::new();
    let Some(monitor) = monitor else {
        return positions;
    };
    for item in monitor.children_named("FxItem") {
        let head = item
            .attr("Head")
            .and_then(|value| value.parse::<u32>().ok())
            .unwrap_or(0);
        let linked = item
            .attr("Linked")
            .and_then(|value| value.parse::<u32>().ok())
            .unwrap_or(0);
        if head != 0 || linked != 0 {
            continue;
        }
        let Some(id) = item.attr("ID").and_then(|value| value.parse::<u32>().ok()) else {
            continue;
        };
        let coord = |name: &str| {
            item.attr(name)
                .and_then(|value| value.parse::<f64>().ok())
                .unwrap_or(0.0)
        };
        positions.insert(id, [coord("XPos"), coord("YPos"), coord("ZPos")]);
    }
    positions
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
        id: element
            .attr("ID")
            .and_then(|value| value.parse().ok())
            .unwrap_or(0),
        name: element.attr("Name").unwrap_or_default().to_string(),
        channels,
    }
}

/// Tipa um `<FixtureGroup>` do `.qxw` (usado pelo runtime e pelo protocolo).
pub fn fixture_group_from_element(element: &Element) -> FixtureGroup {
    let size = element.child("Size");
    let mut heads: Vec<GroupHead> = element
        .children_named("Head")
        .filter_map(|head| {
            Some(GroupHead {
                x: head.attr("X")?.parse().ok()?,
                y: head.attr("Y")?.parse().ok()?,
                fixture: head.attr("Fixture")?.parse().ok()?,
                head: head.text().trim().parse().ok()?,
            })
        })
        .collect();
    heads.sort_by_key(|head| (head.y, head.x)); // ordem do QMap<QLCPoint>
    FixtureGroup {
        id: element
            .attr("ID")
            .and_then(|value| value.parse().ok())
            .unwrap_or(0),
        name: element
            .child("Name")
            .map(|name| name.text().trim().to_string())
            .unwrap_or_default(),
        size: (
            size.and_then(|size| size.attr("X"))
                .and_then(|value| value.parse().ok())
                .unwrap_or(0),
            size.and_then(|size| size.attr("Y"))
                .and_then(|value| value.parse().ok())
                .unwrap_or(0),
        ),
        heads,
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
            manufacturer: "Generic",
            model: "MiniLED",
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
        assert_eq!(fixture.channel_info[2].colour, Some(Colour::Red));

        let universe = &doc.universes()[0];
        assert_eq!(universe.channel_mask(0), MASK_HTP | MASK_INTENSITY);
        assert_eq!(universe.channel_mask(1), MASK_LTP);
        assert_eq!(universe.channel_mask(2), MASK_HTP | MASK_INTENSITY);
    }

    #[test]
    fn attributes_from_presets_and_percent_conversion() {
        let def = FixtureDef::load(MINILED).unwrap();
        let mut doc = Doc::new(1);
        doc.add_fixture(miniled_spec(0, 0, &def));
        let fixture = &doc.fixtures()[0];
        let attributes = fixture.attributes();
        let ids: Vec<Attribute> = attributes.iter().map(|entry| entry.attribute).collect();
        assert!(ids.contains(&Attribute::MasterDimmer));
        assert!(ids.contains(&Attribute::Strobe));
        for colour in [
            Attribute::Red,
            Attribute::Green,
            Attribute::Blue,
            Attribute::White,
        ] {
            assert!(ids.contains(&colour), "faltou {colour:?}");
        }
        // Sem LSB no MiniLED: cada atributo é 8-bit (sem `lsb`).
        assert!(attributes.iter().all(|entry| entry.lsb.is_none()));

        // 50 % → 128 (arredondado de 127,5).
        let values = fixture.attribute_scene_values(Attribute::MasterDimmer, 50.0);
        assert_eq!(values.len(), 1);
        assert_eq!(values[0].channel, 0);
        assert_eq!(values[0].value, 128);
        // 0 % e 100 %.
        assert_eq!(
            fixture.attribute_scene_values(Attribute::MasterDimmer, 0.0)[0].value,
            0
        );
        assert_eq!(
            fixture.attribute_scene_values(Attribute::MasterDimmer, 100.0)[0].value,
            255
        );

        // Leitura de volta (programmer com 128 → 50,2 %).
        let read = fixture.attribute_value(Attribute::MasterDimmer, &|_, channel| {
            (channel == 0).then_some(128)
        });
        assert_eq!(read, Some(50.2));
    }

    #[test]
    fn mode_without_head_synthesizes_a_head_with_all_channels() {
        // Def de moving head sem `<Head>` (caso do wash): o fork cria um head
        // com todos os canais ao montar a fixture.
        let def = FixtureDef::load(
            r#"<?xml version="1.0"?>
<!DOCTYPE FixtureDefinition>
<FixtureDefinition xmlns="x">
<Manufacturer>Test</Manufacturer><Model>Wash</Model><Type>Moving Head</Type>
<Channel Name="Pan" Preset="PositionPan"/>
<Channel Name="Pan Fine" Preset="PositionPanFine"/>
<Channel Name="Tilt" Preset="PositionTilt"/>
<Mode Name="3ch">
<Channel Number="0">Pan</Channel><Channel Number="1">Pan Fine</Channel><Channel Number="2">Tilt</Channel>
<Physical><Focus Type="Fixed" PanMax="540" TiltMax="270"/></Physical>
</Mode>
</FixtureDefinition>"#,
        )
        .unwrap();
        let mut doc = Doc::new(1);
        doc.add_fixture(FixtureSpec {
            id: 0,
            name: "W",
            universe: 0,
            address: 0,
            channels: 3,
            mode: "3ch",
            manufacturer: "Test",
            model: "Wash",
            def: Some(&def),
            exclude_fade: vec![],
            forced_htp: vec![],
            forced_ltp: vec![],
        });
        let fixture = &doc.fixtures()[0];
        assert_eq!(fixture.heads, vec![vec![0, 1, 2]]);
        let attributes = fixture.attributes();
        assert!(
            attributes
                .iter()
                .any(|entry| entry.attribute == Attribute::Pan)
        );
        let values = fixture.attribute_scene_values(Attribute::Pan, 270.0);
        assert_eq!(
            values,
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
    }

    #[test]
    fn moving_head_pairs_fine_and_converts_degrees() {
        let def = FixtureDef::load(
            r#"<?xml version="1.0"?>
<!DOCTYPE FixtureDefinition>
<FixtureDefinition xmlns="x">
<Manufacturer>Test</Manufacturer><Model>Head</Model><Type>Moving Head</Type>
<Channel Name="Pan" Preset="PositionPan"/>
<Channel Name="Pan Fine" Preset="PositionPanFine"/>
<Channel Name="Tilt" Preset="PositionTilt"/>
<Channel Name="Tilt Fine" Preset="PositionTiltFine"/>
<Channel Name="Zoom" Preset="BeamZoomBigSmall"/>
<Channel Name="Zoom Fine" Preset="BeamZoomFine"/>
<Mode Name="6ch">
<Channel Number="0">Pan</Channel><Channel Number="1">Pan Fine</Channel>
<Channel Number="2">Tilt</Channel><Channel Number="3">Tilt Fine</Channel>
<Channel Number="4">Zoom</Channel><Channel Number="5">Zoom Fine</Channel>
<Head><Channel>0</Channel><Channel>1</Channel><Channel>2</Channel><Channel>3</Channel><Channel>4</Channel><Channel>5</Channel></Head>
<Physical><Focus Type="Fixed" PanMax="540" TiltMax="270"/></Physical>
</Mode>
</FixtureDefinition>"#,
        )
        .unwrap();
        let mut doc = Doc::new(1);
        doc.add_fixture(FixtureSpec {
            id: 0,
            name: "H",
            universe: 0,
            address: 0,
            channels: 6,
            mode: "6ch",
            manufacturer: "Test",
            model: "Head",
            def: Some(&def),
            exclude_fade: vec![],
            forced_htp: vec![],
            forced_ltp: vec![],
        });
        let fixture = &doc.fixtures()[0];
        let attributes = fixture.attributes();
        let pan = attributes
            .iter()
            .find(|entry| entry.attribute == Attribute::Pan)
            .unwrap();
        assert_eq!(pan.msb, 0);
        assert_eq!(pan.lsb, Some(1));
        assert_eq!(pan.range, 540.0);

        // Pan 180° de 540° = 1/3 → 21845.
        let values = fixture.attribute_scene_values(Attribute::Pan, 180.0);
        assert_eq!(
            values,
            vec![
                SceneValue {
                    fixture: 0,
                    channel: 0,
                    value: 85
                },
                SceneValue {
                    fixture: 0,
                    channel: 1,
                    value: 85
                },
            ]
        );
        // Leitura: 85/85 → ~1/3 de 540 = 180.0°.
        let read = fixture.attribute_value(Attribute::Pan, &|_, channel| match channel {
            0 | 1 => Some(85),
            _ => None,
        });
        assert_eq!(read, Some(180.0));

        // Zoom invertido (BigSmall): 0 % no encoder = DMX máximo (grande→
        // estreito? a variante inverte; a semântica física fica 0 % = 0).
        let zoom = fixture
            .attributes()
            .into_iter()
            .find(|entry| entry.attribute == Attribute::Zoom)
            .unwrap();
        assert!(zoom.inverted);
        let values = fixture.attribute_scene_values(Attribute::Zoom, 0.0);
        assert_eq!(values[0].value, 255); // DMX cru invertido
        let values = fixture.attribute_scene_values(Attribute::Zoom, 100.0);
        assert_eq!(values[0].value, 0);
    }

    #[test]
    fn overlap_primary_wins() {
        let def = FixtureDef::load(MINILED).unwrap();
        let mut doc = Doc::new(1);
        doc.add_fixture(miniled_spec(0, 0, &def)); // cobre 0..6
        doc.add_fixture(FixtureSpec {
            forced_ltp: vec![0],        // se a B ganhasse o endereço 2, a máscara viraria LTP
            ..miniled_spec(1, 2, &def)  // cobre 2..8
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
            manufacturer: "X",
            model: "Y",
            def: None,
            exclude_fade: vec![],
            forced_htp: vec![],
            forced_ltp: vec![],
        });
        assert!(
            doc.fixtures()[0]
                .channel_info
                .iter()
                .all(|info| info.group == Group::Intensity)
        );
        assert_eq!(
            doc.universes()[0].channel_mask(0),
            MASK_HTP | MASK_INTENSITY
        );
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
    fn miniled_heads_and_master_dimmer() {
        let def = FixtureDef::load(MINILED).unwrap();
        let mut doc = Doc::new(1);
        doc.add_fixture(miniled_spec(0, 0, &def));
        let fixture = &doc.fixtures()[0];
        assert_eq!(fixture.heads, vec![vec![0, 2, 3, 4, 5, 1]]);
        // Dimmer do head = canal 0 (Intensity, sem cor, MSB).
        assert_eq!(
            fixture.head_channel_number(0, Group::Intensity, None),
            Some(0)
        );
        assert_eq!(
            fixture.head_channel_number(0, Group::Intensity, Some(Colour::Red)),
            Some(2)
        );
        // O dimmer está DENTRO do head ⇒ master inválido (fato do corpus).
        assert_eq!(fixture.master_intensity_channel(), None);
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

    #[test]
    fn legacy_groups_and_heads_are_parsed() {
        let workspace = Workspace::load(LEGACY).unwrap();
        let doc = Doc::from_workspace(&workspace, &defs());
        assert_eq!(doc.fixture_groups().len(), 2); // na real: 2 grupos de fixtures (o corpus dizia 4)
        let group = doc.fixture_group(0).unwrap();
        assert_eq!(group.name, "MiniLED H");
        assert_eq!(group.size, (8, 1));
        assert_eq!(group.heads.len(), 8);
        assert_eq!(group.heads[7].fixture, 9); // fixtures 0..6 e 9
        assert_eq!(group.heads[7].head, 0);
    }
}
