//! Gerador de cenas por atributo (wizard do SETUP): lê o que cada fixture
//! realmente tem — dimmer, RGB/RGBW/CMY, Pan/Tilt, strobe e a geometria dos
//! grupos — e monta o **plano** de cenas por grupo. O host aplica no
//! `Workspace` (cria/atualiza cenas, páginas e matrizes).
//!
//! A resolução de valores reusa as paletas temporárias (`values_from_fixtures`),
//! então RGB→CMY, W/Âmbar/UV, Pan/Tilt em graus e strobe por capability seguem
//! exatamente o que o programmer/paletas já fazem.

use crate::channel_preset::{Colour, Group};
use crate::doc::{Doc, FixtureGroup, GroupHead, RuntimeFixture};
use crate::palette::{Palette, PaletteKind, CAPABILITY_PRESETS};
use crate::scene::SceneValue;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LookCategory {
    Dimmer,
    Color,
    Move,
    Strobe,
    Matrix,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WizardLook {
    pub category: LookCategory,
    /// Nome sem o prefixo do grupo (ex.: "Vermelho", "DIM 50%").
    pub name: String,
    pub values: Vec<SceneValue>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WizardGroup {
    pub id: u32,
    pub name: String,
    pub fixtures: Vec<u32>,
    pub looks: Vec<WizardLook>,
    /// Tem geometria (>1 posição) e RGB: aceita padrões e RGBMatrix animada.
    pub matrix: bool,
    /// Fixtures do grupo sem definição carregada (ficam fora do plano).
    pub without_def: Vec<String>,
}

/// Plano de cenas de todos os grupos pedidos. `brighten` adiciona o dimmer
/// 255 às cenas de cor/strobo/matriz (a separação padrão deixa o dimmer fora).
pub fn inspect(doc: &Doc, groups: &[FixtureGroup], brighten: bool) -> Vec<WizardGroup> {
    groups
        .iter()
        .map(|group| {
            let fixtures = group_fixtures(group);
            let without_def: Vec<String> = fixtures
                .iter()
                .filter_map(|id| doc.fixture(*id))
                .filter(|fixture| !fixture.has_def)
                .map(|fixture| fixture.name.clone())
                .collect();
            // Sem definição o doc cai no dimmer genérico; o wizard não gera
            // cor/move para elas (só avisa) — o plano usa as definidas.
            let defined: Vec<u32> = fixtures
                .iter()
                .copied()
                .filter(|id| doc.fixture(*id).is_some_and(|fixture| fixture.has_def))
                .collect();
            let looks = group_looks(doc, group, &defined, brighten);
            let matrix = !matrix_looks(doc, group).is_empty();
            WizardGroup {
                id: group.id,
                name: group.name.clone(),
                fixtures,
                looks,
                matrix,
                without_def,
            }
        })
        .collect()
}

/// Geometria (>1 posição) e RGB: o grupo aceita RGBMatrix animada. Mesma
/// regra do relatório do wizard, exposta para o `groups.list` (`GroupInfo.matrix`).
pub fn accepts_matrix(doc: &Doc, group: &FixtureGroup) -> bool {
    !matrix_looks(doc, group).is_empty()
}

/// Grupos por região quando o projeto ainda não tem grupos (mesma heurística
/// do assistente antigo: Palco/Frente/Aéreo/Piso pelo nome da fixture).
pub fn suggested_groups(doc: &Doc) -> Vec<FixtureGroup> {
    let mut buckets: [(&str, Vec<u32>); 4] = [
        ("Palco", Vec::new()),
        ("Frente", Vec::new()),
        ("Aéreo", Vec::new()),
        ("Piso", Vec::new()),
    ];
    for fixture in doc.fixtures() {
        let name = fold_accents(&fixture.name.to_lowercase());
        let index = if name.contains("frente") || name.contains("front") {
            1
        } else if name.contains("aereo") || name.contains("lateral") {
            2
        } else if name.contains("piso") || name.contains("chao") || name.contains("floor") {
            3
        } else {
            0
        };
        buckets[index].1.push(fixture.id);
    }
    buckets
        .iter()
        .enumerate()
        .filter(|(_, (_, fixtures))| !fixtures.is_empty())
        .map(|(index, (name, fixtures))| FixtureGroup {
            id: index as u32,
            name: (*name).to_string(),
            size: (fixtures.len() as u32, 1),
            heads: fixtures
                .iter()
                .enumerate()
                .map(|(x, fixture)| GroupHead {
                    x: x as u32,
                    y: 0,
                    fixture: *fixture,
                    head: 0,
                })
                .collect(),
        })
        .collect()
}

fn group_looks(
    doc: &Doc,
    group: &FixtureGroup,
    fixtures: &[u32],
    brighten: bool,
) -> Vec<WizardLook> {
    let mut looks = Vec::new();
    if fixtures.iter().any(|id| doc.fixture(*id).is_some_and(has_dimmer)) {
        for (name, level) in [
            ("DIM 0%", "0"),
            ("DIM 25%", "64"),
            ("DIM 50%", "128"),
            ("DIM 75%", "191"),
            ("DIM 100%", "255"),
        ] {
            let values = dimmer_values(doc, fixtures, level);
            if !values.is_empty() {
                looks.push(WizardLook {
                    category: LookCategory::Dimmer,
                    name: name.into(),
                    values,
                });
            }
        }
    }

    let caps = color_caps(doc, fixtures);
    for (name, hex) in color_looks(caps) {
        let mut values = Palette::temporary(PaletteKind::Color, hex)
            .values_from_fixtures(doc, fixtures);
        if values.is_empty() {
            continue;
        }
        if brighten {
            values.extend(dimmer_values(doc, fixtures, "255"));
        }
        looks.push(WizardLook {
            category: LookCategory::Color,
            name: name.into(),
            values,
        });
    }

    looks.extend(move_looks(doc, fixtures));

    if let Some(mut look) = strobe_look(doc, fixtures) {
        if brighten {
            look.values.extend(dimmer_values(doc, fixtures, "255"));
        }
        looks.push(look);
    }

    for mut look in matrix_looks(doc, group) {
        if brighten {
            look.values.extend(dimmer_values(doc, fixtures, "255"));
        }
        looks.push(look);
    }

    looks
}

#[derive(Debug, Default, Clone, Copy)]
struct ColorCaps {
    rgb: bool,
    cmy: bool,
    white: bool,
    amber: bool,
    uv: bool,
}

fn color_caps(doc: &Doc, fixtures: &[u32]) -> ColorCaps {
    let mut caps = ColorCaps::default();
    for id in fixtures {
        let Some(fixture) = doc.fixture(*id) else {
            continue;
        };
        let has = |colour: Colour| has_colour(fixture, colour);
        caps.rgb |= has(Colour::Red) && has(Colour::Green) && has(Colour::Blue);
        caps.cmy |= has(Colour::Cyan) && has(Colour::Magenta) && has(Colour::Yellow);
        caps.white |= has(Colour::White);
        caps.amber |= has(Colour::Amber);
        caps.uv |= has(Colour::UV);
    }
    caps
}

/// Looks de cor com o W/A/UV zerado quando não usados (senão um branco anterior
/// lava o vermelho no RGBW). Os hex têm 12 chars (`#rrggbbwwaauv`).
fn color_looks(caps: ColorCaps) -> Vec<(&'static str, &'static str)> {
    let mut looks = Vec::new();
    if caps.rgb || caps.cmy {
        looks.extend([
            ("Vermelho", "#ff0000000000"),
            ("Verde", "#00ff00000000"),
            ("Azul", "#0000ff000000"),
            ("Ciano", "#00ffff000000"),
            ("Magenta", "#ff00ff000000"),
            ("Amarelo", "#ffff00000000"),
        ]);
    }
    if caps.rgb || caps.cmy || caps.white {
        looks.push(("Branco", "#ffffffff0000"));
    }
    if caps.amber {
        looks.push(("Âmbar", "#ffbf0000ff00"));
    }
    if caps.uv {
        looks.push(("UV", "#0000000000ff"));
    }
    looks
}

fn move_looks(doc: &Doc, fixtures: &[u32]) -> Vec<WizardLook> {
    let pan = fixtures
        .iter()
        .any(|id| doc.fixture(*id).is_some_and(|fixture| has_group(fixture, Group::Pan)));
    let tilt = fixtures
        .iter()
        .any(|id| doc.fixture(*id).is_some_and(|fixture| has_group(fixture, Group::Tilt)));
    let positions: &[(&str, f64, f64)] = match (pan, tilt) {
        (true, true) => &[
            ("Centro", 0.5, 0.5),
            ("Esquerda", 0.25, 0.5),
            ("Direita", 0.75, 0.5),
            ("Cima", 0.5, 0.25),
            ("Baixo", 0.5, 0.75),
        ],
        (true, false) => &[
            ("Centro", 0.5, 0.5),
            ("Esquerda", 0.25, 0.5),
            ("Direita", 0.75, 0.5),
        ],
        (false, true) => &[
            ("Centro", 0.5, 0.5),
            ("Cima", 0.5, 0.25),
            ("Baixo", 0.5, 0.75),
        ],
        (false, false) => &[],
    };
    let mut looks = Vec::new();
    for (name, pan_fraction, tilt_fraction) in positions {
        let mut values = Vec::new();
        for id in fixtures {
            let Some(fixture) = doc.fixture(*id) else {
                continue;
            };
            if pan {
                let max = if fixture.pan_max > 0.0 {
                    fixture.pan_max
                } else {
                    360.0
                };
                values.extend(
                    fixture.position_to_values(Group::Pan, max * *pan_fraction as f32),
                );
            }
            if tilt {
                let max = if fixture.tilt_max > 0.0 {
                    fixture.tilt_max
                } else {
                    270.0
                };
                values.extend(
                    fixture.position_to_values(Group::Tilt, max * *tilt_fraction as f32),
                );
            }
        }
        if !values.is_empty() {
            looks.push(WizardLook {
                category: LookCategory::Move,
                name: (*name).into(),
                values,
            });
        }
    }
    looks
}

fn strobe_look(doc: &Doc, fixtures: &[u32]) -> Option<WizardLook> {
    for id in fixtures {
        let fixture = doc.fixture(*id)?;
        for info in &fixture.channel_info {
            if info.group != Group::Shutter {
                continue;
            }
            for capability in &info.capabilities {
                if !capability.preset.starts_with("Strobe") {
                    continue;
                }
                let Some(index) = CAPABILITY_PRESETS
                    .iter()
                    .position(|preset| *preset == capability.preset)
                else {
                    continue;
                };
                // FastSlow: 0% é o extremo rápido; SlowFast/randômico: 100%.
                let percent = if capability.preset.contains("FastSlow") {
                    0
                } else {
                    100
                };
                let value = format!("{index},{percent}");
                let values = Palette::temporary(PaletteKind::Shutter, &value)
                    .values_from_fixtures(doc, fixtures);
                if !values.is_empty() {
                    return Some(WizardLook {
                        category: LookCategory::Strobe,
                        name: "Strobo".into(),
                        values,
                    });
                }
            }
        }
    }

    // Fallback do corpus: canal de strobe sem `<Capability>` (o MiniLED do
    // Eric) — 255 como o gerador antigo.
    let mut values = Vec::new();
    for id in fixtures {
        let Some(fixture) = doc.fixture(*id) else {
            continue;
        };
        for (channel, info) in fixture.channel_info.iter().enumerate() {
            if info.group == Group::Shutter
                && info.attribute == Some(crate::fixture_features::Attribute::Strobe)
                && !info.lsb
            {
                values.push(SceneValue {
                    fixture: fixture.id,
                    channel: channel as u32,
                    value: 255,
                });
            }
        }
    }
    (!values.is_empty()).then(|| WizardLook {
        category: LookCategory::Strobe,
        name: "Strobo".into(),
        values,
    })
}

/// Padrões estáticos de matriz (por head do grupo, RGB; W/A/UV em 0).
fn matrix_looks(doc: &Doc, group: &FixtureGroup) -> Vec<WizardLook> {
    let (grid_width, grid_height) = geometry(group);
    if group.heads.len() <= 1 || grid_width * grid_height <= 1 {
        return Vec::new();
    }
    // O padrão usa a extensão dos heads, não a grade declarada: um grupo 27×1
    // com 8 heads não pode ver só 8/27 do arco-íris.
    let width = group.heads.iter().map(|head| head.x).max().unwrap_or(0) + 1;
    let has_rgb = group.heads.iter().any(|head| {
        doc.fixture(head.fixture).is_some_and(|fixture| {
            let head = head.head as usize;
            head_channel(fixture, head, Colour::Red).is_some()
                && head_channel(fixture, head, Colour::Green).is_some()
                && head_channel(fixture, head, Colour::Blue).is_some()
        })
    });
    if !has_rgb {
        return Vec::new();
    }

    let patterns: [(&str, fn(u32, u32, u32) -> (u8, u8, u8)); 3] = [
        ("Arco-íris", rainbow),
        ("Xadrez", checker),
        ("Onda", wave),
    ];
    let mut looks = Vec::new();
    for (name, pattern) in patterns {
        let mut values = Vec::new();
        for head in &group.heads {
            let Some(fixture) = doc.fixture(head.fixture) else {
                continue;
            };
            let (red, green, blue) = pattern(head.x, head.y, width);
            push_head(&mut values, fixture, head.head as usize, Colour::Red, red);
            push_head(&mut values, fixture, head.head as usize, Colour::Green, green);
            push_head(&mut values, fixture, head.head as usize, Colour::Blue, blue);
            // Zera o que a cor não usa (um branco anterior não lava o padrão).
            push_head(&mut values, fixture, head.head as usize, Colour::White, 0);
            push_head(&mut values, fixture, head.head as usize, Colour::Amber, 0);
            push_head(&mut values, fixture, head.head as usize, Colour::UV, 0);
        }
        if values.is_empty() {
            continue;
        }
        looks.push(WizardLook {
            category: LookCategory::Matrix,
            name: name.into(),
            values,
        });
    }
    looks
}

fn rainbow(x: u32, _y: u32, width: u32) -> (u8, u8, u8) {
    let span = width.max(2) - 1;
    hsv(x as f64 / span as f64)
}

fn checker(x: u32, y: u32, _width: u32) -> (u8, u8, u8) {
    if (x + y) % 2 == 0 {
        (255, 255, 255)
    } else {
        (0, 0, 0)
    }
}

fn wave(x: u32, _y: u32, width: u32) -> (u8, u8, u8) {
    let phase = x as f64 / width.max(1) as f64 * std::f64::consts::TAU;
    let green = (phase.sin() * 0.5 + 0.5) * 255.0;
    (0, green.round() as u8, 255)
}

fn hsv(hue: f64) -> (u8, u8, u8) {
    let sector = (hue.rem_euclid(1.0) * 6.0).floor();
    let fraction = hue.rem_euclid(1.0) * 6.0 - sector;
    let (red, green, blue) = match sector as i32 % 6 {
        0 => (1.0, fraction, 0.0),
        1 => (1.0 - fraction, 1.0, 0.0),
        2 => (0.0, 1.0, fraction),
        3 => (0.0, 1.0 - fraction, 1.0),
        4 => (fraction, 0.0, 1.0),
        _ => (1.0, 0.0, 1.0 - fraction),
    };
    (
        (red * 255.0).round() as u8,
        (green * 255.0).round() as u8,
        (blue * 255.0).round() as u8,
    )
}

fn geometry(group: &FixtureGroup) -> (u32, u32) {
    if group.size.0 > 0 && group.size.1 > 0 {
        group.size
    } else {
        (group.heads.len().max(1) as u32, 1)
    }
}

fn group_fixtures(group: &FixtureGroup) -> Vec<u32> {
    let mut fixtures = Vec::new();
    for head in &group.heads {
        if !fixtures.contains(&head.fixture) {
            fixtures.push(head.fixture);
        }
    }
    fixtures
}

fn dimmer_values(doc: &Doc, fixtures: &[u32], level: &str) -> Vec<SceneValue> {
    Palette::temporary(PaletteKind::Dimmer, level).values_from_fixtures(doc, fixtures)
}

fn has_dimmer(fixture: &RuntimeFixture) -> bool {
    fixture
        .channel_info
        .iter()
        .any(|info| info.group == Group::Intensity && info.colour.is_none() && !info.lsb)
}

fn has_group(fixture: &RuntimeFixture, group: Group) -> bool {
    fixture
        .channel_info
        .iter()
        .any(|info| info.group == group && !info.lsb)
}

fn has_colour(fixture: &RuntimeFixture, colour: Colour) -> bool {
    fixture.channel_info.iter().any(|info| {
        info.group == Group::Intensity && info.colour == Some(colour) && !info.lsb
    })
}

fn head_channel(fixture: &RuntimeFixture, head: usize, colour: Colour) -> Option<u32> {
    fixture.head_channel_number(head, Group::Intensity, Some(colour))
}

fn push_head(
    values: &mut Vec<SceneValue>,
    fixture: &RuntimeFixture,
    head: usize,
    colour: Colour,
    value: u8,
) {
    if let Some(channel) = head_channel(fixture, head, colour) {
        values.push(SceneValue {
            fixture: fixture.id,
            channel,
            value,
        });
    }
}

/// Minúsculas sem acento (heurística de nome dos grupos sugeridos).
fn fold_accents(value: &str) -> String {
    value
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            other => other,
        })
        .collect()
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

    fn fixture_xml(id: u32, model: &str, name: &str, address: u32, channels: u32) -> String {
        format!(
            "<Fixture><Manufacturer>{}</Manufacturer><Model>{model}</Model><Mode>{}</Mode><ID>{id}</ID><Name>{name}</Name><Universe>0</Universe><Address>{address}</Address><Channels>{channels}</Channels></Fixture>",
            if model == "Moving" { "Test" } else { "Generic" },
            if model == "Moving" { "3ch" } else { "6ch" },
        )
    }

    fn doc(fixtures: &[(u32, &str, &str, u32)]) -> Doc {
        let mut body = String::new();
        for (id, model, name, address) in fixtures {
            body.push_str(&fixture_xml(
                *id,
                model,
                name,
                *address,
                if *model == "Moving" { 3 } else { 6 },
            ));
        }
        let xml = format!(
            "<?xml version=\"1.0\"?>\n<!DOCTYPE Workspace>\n<Workspace xmlns=\"x\"><Engine>\
<InputOutputMap><Universe Name=\"U1\" ID=\"0\"/></InputOutputMap>{body}</Engine></Workspace>"
        );
        let workspace = Workspace::load(&xml).unwrap();
        let mut defs = FixtureDefCache::new();
        defs.insert(
            ("Generic".into(), "MiniLED".into()),
            FixtureDef::load(MINILED).unwrap(),
        );
        defs.insert(
            ("Test".into(), "Moving".into()),
            FixtureDef::load(MOVING).unwrap(),
        );
        Doc::from_workspace(&workspace, &defs)
    }

    fn group(id: u32, name: &str, fixtures: &[(u32, u32, u32)]) -> FixtureGroup {
        FixtureGroup {
            id,
            name: name.into(),
            size: (fixtures.len() as u32, 1),
            heads: fixtures
                .iter()
                .map(|(x, fixture, head)| GroupHead {
                    x: *x,
                    y: 0,
                    fixture: *fixture,
                    head: *head,
                })
                .collect(),
        }
    }

    fn look<'a>(group: &'a WizardGroup, name: &str) -> &'a WizardLook {
        group
            .looks
            .iter()
            .find(|look| look.name == name)
            .unwrap_or_else(|| panic!("look {name} não existe"))
    }

    fn value(look: &WizardLook, fixture: u32, channel: u32) -> Option<u8> {
        look.values
            .iter()
            .find(|value| value.fixture == fixture && value.channel == channel)
            .map(|value| value.value)
    }

    #[test]
    fn rgbw_group_gets_dimmer_colors_strobe_and_matrix() {
        let doc = doc(&[(0, "MiniLED", "Piso 1", 0), (1, "MiniLED", "Piso 2", 6)]);
        let group = group(0, "Piso", &[(0, 0, 0), (1, 1, 0)]);
        let plan = inspect(&doc, &[group], false);
        let group = &plan[0];

        let names: Vec<&str> = group.looks.iter().map(|look| look.name.as_str()).collect();
        assert!(names.contains(&"DIM 50%"));
        assert!(names.contains(&"Vermelho"));
        assert!(names.contains(&"Branco"));
        assert!(names.contains(&"Strobo"));
        assert!(names.contains(&"Xadrez"));
        assert!(group.matrix);

        // Dimmer 50% no canal 0; cor zera o W e não mexe no dimmer.
        assert_eq!(value(look(group, "DIM 50%"), 0, 0), Some(128));
        let red = look(group, "Vermelho");
        assert_eq!(value(red, 0, 2), Some(255));
        assert_eq!(value(red, 0, 3), Some(0));
        assert_eq!(value(red, 0, 4), Some(0));
        assert_eq!(value(red, 0, 5), Some(0));
        assert_eq!(value(red, 0, 0), None);

        // Branco acende o W (RGBW).
        assert_eq!(value(look(group, "Branco"), 0, 5), Some(255));

        // Strobo usa a capability SlowFast no extremo rápido.
        assert_eq!(value(look(group, "Strobo"), 0, 1), Some(255));

        // Xadrez: heads 0 e 1 alternam.
        let checker = look(group, "Xadrez");
        assert_eq!(value(checker, 0, 2), Some(255));
        assert_eq!(value(checker, 1, 2), Some(0));
    }

    #[test]
    fn brighten_adds_the_dimmer_to_color_and_strobe() {
        let doc = doc(&[(0, "MiniLED", "Piso 1", 0)]);
        let group = group(0, "Piso", &[(0, 0, 0)]);
        let plan = inspect(&doc, &[group], true);
        let group = &plan[0];
        assert_eq!(value(look(group, "Vermelho"), 0, 0), Some(255));
        assert_eq!(value(look(group, "Strobo"), 0, 0), Some(255));
    }

    #[test]
    fn moving_group_gets_positions_and_no_color() {
        let doc = doc(&[(0, "Moving", "Aéreo 1", 0), (1, "Moving", "Aéreo 2", 3)]);
        let group = group(0, "Aéreo", &[(0, 0, 0), (1, 1, 0)]);
        let plan = inspect(&doc, &[group], false);
        let group = &plan[0];

        let names: Vec<&str> = group.looks.iter().map(|look| look.name.as_str()).collect();
        assert!(names.contains(&"Centro"));
        assert!(names.contains(&"Cima"));
        assert!(!names.contains(&"Vermelho"));
        assert!(!group.matrix);

        // Centro: pan 540*0.5 = 270° → 32767 (MSB 127, LSB 255); tilt 135°.
        let center = look(group, "Centro");
        assert_eq!(value(center, 0, 0), Some(127));
        assert_eq!(value(center, 0, 1), Some(255));
        assert_eq!(value(center, 0, 2), Some(127));
    }

    #[test]
    fn suggested_groups_follow_the_name_heuristic() {
        let doc = doc(&[
            (0, "MiniLED", "Frente 1", 0),
            (1, "MiniLED", "Aéreo 1", 6),
            (2, "MiniLED", "Piso Par", 12),
            (3, "MiniLED", "MiniLED 4", 18),
        ]);
        let groups = suggested_groups(&doc);
        let summary: Vec<(&str, Vec<u32>)> = groups
            .iter()
            .map(|group| {
                (
                    group.name.as_str(),
                    group.heads.iter().map(|head| head.fixture).collect(),
                )
            })
            .collect();
        assert_eq!(
            summary,
            vec![
                ("Palco", vec![3]),
                ("Frente", vec![0]),
                ("Aéreo", vec![1]),
                ("Piso", vec![2]),
            ]
        );
    }

    #[test]
    fn fixture_without_definition_is_reported_and_skipped() {
        let doc = doc(&[
            (0, "MiniLED", "Piso 1", 0),
            (1, "Unknown", "Piso 2", 6),
        ]);
        let group = group(0, "Piso", &[(0, 0, 0), (1, 1, 0)]);
        let plan = inspect(&doc, &[group], false);
        assert_eq!(plan[0].without_def, vec!["Piso 2".to_string()]);
        assert_eq!(plan[0].fixtures, vec![0, 1]);
        // A fixture sem def não entra nos valores (só a 0 tem canais).
        for look in &plan[0].looks {
            assert!(
                look.values.iter().all(|value| value.fixture == 0),
                "look {} incluiu a fixture sem def",
                look.name
            );
        }
    }
}
