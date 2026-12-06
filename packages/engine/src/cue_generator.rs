//! Gerador do cue list com Matricks: resolve o look base (dimmer/cor/posição/
//! strobo) a partir do wizard de cenas e aplica a janela de intensidade do
//! Matricks em cada passo. Devolve só o plano (fixtures + valores por passo); o
//! host cria/atualiza as Scenes e o Chaser.

use crate::channel_preset::Group;
use crate::doc::{Doc, FixtureGroup};
use crate::matricks::{Matricks, pattern};
use crate::palette::{Palette, PaletteKind};
use crate::scene::SceneValue;
use crate::scene_wizard::{self, LookCategory};

/// Um look por categoria; `None` = categoria fora do look base.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CueLook {
    pub dimmer: Option<String>,
    pub color: Option<String>,
    pub position: Option<String>,
    pub strobe: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CuePlan {
    /// Fixtures na ordem dos grupos/heads (a mesma do preview).
    pub fixtures: Vec<u32>,
    pub steps: Vec<Vec<SceneValue>>,
    /// Categorias pedidas que não existiam em algum grupo.
    pub warnings: Vec<String>,
}

/// Monta os valores dos passos. A janela do Matricks escala os canais de
/// intensidade; cor/posição/strobo ficam completos em todos os passos para a
/// fixture já entrar no look certo quando a janela a acende.
pub fn plan(
    doc: &Doc,
    groups: &[FixtureGroup],
    look: &CueLook,
    matricks: &Matricks,
) -> CuePlan {
    let report = scene_wizard::inspect(doc, groups, false);
    let mut fixtures: Vec<u32> = Vec::new();
    for group in &report {
        for fixture in &group.fixtures {
            if !fixtures.contains(fixture) {
                fixtures.push(*fixture);
            }
        }
    }

    let mut values: std::collections::BTreeMap<(u32, u32), u8> =
        std::collections::BTreeMap::new();
    let mut warnings = Vec::new();
    let mut merge = |category: LookCategory, name: &str, missing: &mut Vec<String>| {
        let mut found = false;
        for group in &report {
            if let Some(look) = group
                .looks
                .iter()
                .find(|look| look.category == category && look.name == name)
            {
                found = true;
                for value in &look.values {
                    values.insert((value.fixture, value.channel), value.value);
                }
            }
        }
        if !found {
            missing.push(name.to_string());
        }
    };

    if let Some(name) = look.dimmer.as_deref() {
        merge(LookCategory::Dimmer, name, &mut warnings);
    }
    if let Some(name) = look.color.as_deref() {
        merge(LookCategory::Color, name, &mut warnings);
    }
    if let Some(name) = look.position.as_deref() {
        merge(LookCategory::Move, name, &mut warnings);
    }
    if let Some(name) = look.strobe.as_deref() {
        merge(LookCategory::Strobe, name, &mut warnings);
    }

    // Sem dimmer explícito, acende em 100% para o look aparecer.
    if look.dimmer.is_none()
        && (look.color.is_some() || look.position.is_some() || look.strobe.is_some())
    {
        for value in Palette::temporary(PaletteKind::Dimmer, "255")
            .values_from_fixtures(doc, &fixtures)
        {
            values.entry((value.fixture, value.channel)).or_insert(value.value);
        }
    }

    let levels = pattern(fixtures.len(), matricks);
    let mut steps = Vec::with_capacity(levels.len());
    for step_levels in levels {
        let mut step_values = Vec::with_capacity(values.len());
        for (&(fixture_id, channel), &value) in &values {
            let Some(fixture) = doc.fixture(fixture_id) else {
                continue;
            };
            let Some(position) = fixtures.iter().position(|id| *id == fixture_id) else {
                continue;
            };
            let level = step_levels.get(position).copied().unwrap_or(0) as u32;
            let info = fixture.channel_info.get(channel as usize);
            let main_dimmer = fixture
                .channel_info
                .iter()
                .any(|info| info.group == Group::Intensity && info.colour.is_none());
            let scale = info.is_some_and(|info| {
                info.group == Group::Intensity && (info.colour.is_none() || !main_dimmer)
            });
            let value = if scale {
                ((value as u32 * level + 127) / 255) as u8
            } else {
                value
            };
            step_values.push(SceneValue {
                fixture: fixture_id,
                channel,
                value,
            });
        }
        steps.push(step_values);
    }

    CuePlan {
        fixtures,
        steps,
        warnings,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::FixtureDefCache;
    use crate::fixture_def::FixtureDef;
    use crate::matricks::{MatricksDirection, Matricks};
    use crate::workspace::Workspace;

    const MINILED: &str = include_str!("../testdata/Generic-MiniLED.qxf");
    const SOURCE: &str = include_str!("../testdata/Legacy.qxw");

    fn doc() -> (Workspace, Doc) {
        let def = FixtureDef::load(MINILED).unwrap();
        let mut defs = FixtureDefCache::new();
        defs.insert(("Generic".to_string(), "MiniLED".to_string()), def);
        let workspace = Workspace::load(SOURCE).unwrap();
        let doc = Doc::from_workspace(&workspace, &defs);
        (workspace, doc)
    }

    #[test]
    fn plan_scales_dimmer_and_keeps_colour() {
        let (_workspace, doc) = doc();
        let group = doc.fixture_group(0).unwrap().clone();
        let look = CueLook {
            dimmer: Some("DIM 100%".into()),
            color: Some("Vermelho".into()),
            ..CueLook::default()
        };
        let matricks = Matricks {
            blocks: 1,
            wings: 0,
            groups: 0,
            interleave: false,
            phase: 0,
            direction: MatricksDirection::Forward,
            steps: 2,
        };
        let plan = plan(&doc, &[group], &look, &matricks);
        assert_eq!(plan.steps.len(), 2);
        assert!(!plan.steps[0].is_empty());
        // Step 0 acende a primeira fixture; a última fica com o dimmer em 0.
        let first = plan.fixtures[0];
        let last = *plan.fixtures.last().unwrap();
        let dimmer_of = |fixture: u32, step: &[SceneValue]| {
            step.iter()
                .find(|value| value.fixture == fixture && value.channel == 0)
                .map(|value| value.value)
        };
        assert_eq!(dimmer_of(first, &plan.steps[0]), Some(255));
        assert_eq!(dimmer_of(last, &plan.steps[0]), Some(0));
        // O canal de cor continua em 255 mesmo com a fixture apagada.
        assert!(plan.steps[0].iter().any(|value| value.value == 255 && value.channel != 0));
    }
}
