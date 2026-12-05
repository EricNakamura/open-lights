//! Programmer do console (E2b): seleção de fixtures e valores staged por canal
//! de fixture. A saída é uma camada de override no `MasterTimer` (prioridade
//! `Override` + flag `OVERRIDE`): funções perdem; Flash e Simple Desk vencem.
//! Sem fanning (issue 11). O UPDATE (issue 13) rastreia a cena carregada
//! (`origin`) e compara contra os valores dela no momento do load.

use std::collections::HashMap;

use crate::chaser::{Direction, RunOrder, Tempo};
use crate::efx::{Efx, EfxAlgorithm, EfxMode, Propagation};

/// Cena carregada para edição: id + valores da cena no momento do load (base
/// do "só alterados" do UPDATE).
#[derive(Debug, Clone, PartialEq)]
struct Origin {
    scene: u32,
    base: HashMap<(u32, u32), u8>,
}

/// Valores semânticos de uma fixture selecionada (issue 30): o que o drawer
/// mostra por controle. `None` = a fixture não tem o canal ou não há valor.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProgrammerFixtureValues {
    pub dimmer: Option<u8>,
    pub red: Option<u8>,
    pub green: Option<u8>,
    pub blue: Option<u8>,
    pub white: Option<u8>,
    /// Pan/Tilt em graus (inverso do `position_to_values`).
    pub pan: Option<u16>,
    pub tilt: Option<u16>,
}

/// Efeito inline do programmer (E7): o STORE empacota Scene + EFX numa
/// Collection.
#[derive(Debug, Clone, PartialEq)]
pub struct ProgrammerEffect {
    pub kind: String,
    pub size: f64,
    pub speed: f64,
    pub phase: f64,
    pub direction: String,
}

impl ProgrammerEffect {
    /// EFX efêmero do efeito inline (issue 07): mesmas escalas do STORE
    /// (Duração = 10000/speed ms, Width/Height = Size) para a camada do
    /// programmer andar como o EFX gravado.
    pub fn to_efx(&self, id: u32, name: &str) -> Efx {
        let algorithm = match self.kind.as_str() {
            "figure8" => "Eight",
            "tilt_sine" => "Line2",
            "pan_sweep" => "Line",
            "random_sparkle" => "SquareChoppy",
            _ => "Circle",
        };
        let size = (self.size.clamp(0.0, 100.0) / 100.0 * 127.0).round();
        let duration = if self.speed > 0.0 {
            (10000.0 / self.speed).round().max(100.0) as u32
        } else {
            10000
        };
        Efx {
            id,
            name: name.to_string(),
            fade_in: 0,
            fade_out: 0,
            duration,
            tempo: Tempo::Time,
            direction: if self.direction == "Backward" {
                Direction::Backward
            } else {
                Direction::Forward
            },
            run_order: RunOrder::Loop,
            algorithm: EfxAlgorithm::from_name(algorithm),
            width: size,
            height: size,
            rotation: 0,
            start_offset: self.phase.round() as i32,
            is_relative: false,
            x_offset: 127.0,
            y_offset: 127.0,
            x_frequency: 2.0,
            y_frequency: 3.0,
            x_phase: std::f64::consts::FRAC_PI_2,
            y_phase: 0.0,
            propagation: Propagation::Parallel,
            fixtures: Vec::new(),
        }
    }

    /// Modo do efeito: movimento (Pan/Tilt), dimmer ou cor.
    pub fn mode(&self) -> EfxMode {
        match self.kind.as_str() {
            "dimmer_sine" | "random_sparkle" => EfxMode::Dimmer,
            "color_pulse" => EfxMode::Rgb,
            _ => EfxMode::PanTilt,
        }
    }
}

/// Seleção + valores staged. Puro (sem doc): a validação e o mapeamento para
/// endereços absolutos ficam no `MasterTimer`.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Programmer {
    selection: Vec<u32>,
    values: HashMap<(u32, u32), u8>,
    origin: Option<Origin>,
    effect: Option<ProgrammerEffect>,
}

impl Programmer {
    pub fn selection(&self) -> &[u32] {
        &self.selection
    }

    /// Valores ordenados por `(fixture, canal)` — eventos determinísticos.
    pub fn values(&self) -> Vec<(u32, u32, u8)> {
        let mut values: Vec<(u32, u32, u8)> = self
            .values
            .iter()
            .map(|((fixture, channel), value)| (*fixture, *channel, *value))
            .collect();
        values.sort_unstable();
        values
    }

    /// Adiciona (ou remove, com `toggle`) fixtures da seleção, na ordem dada.
    pub fn select(&mut self, fixtures: &[u32], toggle: bool) {
        for &fixture in fixtures {
            if let Some(position) = self.selection.iter().position(|id| *id == fixture) {
                if toggle {
                    self.selection.remove(position);
                }
            } else {
                self.selection.push(fixture);
            }
        }
    }

    pub fn clear_selection(&mut self) {
        self.selection.clear();
    }

    pub fn set_value(&mut self, fixture: u32, channel: u32, value: u8) {
        self.values.insert((fixture, channel), value);
    }

    /// Solta um canal (ou todos os canais da fixture).
    pub fn reset_value(&mut self, fixture: u32, channel: Option<u32>) {
        match channel {
            Some(channel) => {
                self.values.remove(&(fixture, channel));
            }
            None => self.values.retain(|(id, _), _| *id != fixture),
        }
    }

    /// Limpa os valores staged (mantém a seleção — como o CLEAR do console) e
    /// abandona a cena carregada (o UPDATE perde a origem).
    pub fn clear(&mut self) {
        self.values.clear();
        self.origin = None;
        self.effect = None;
    }

    /// Efeito inline ativo (E7).
    pub fn effect(&self) -> Option<&ProgrammerEffect> {
        self.effect.as_ref()
    }

    pub fn set_effect(&mut self, effect: ProgrammerEffect) {
        self.effect = Some(effect);
    }

    pub fn clear_effect(&mut self) {
        self.effect = None;
    }

    /// Limpa só os valores staged, mantendo a cena carregada como origem (o
    /// UPDATE rápido grava e a cena continua rastreada).
    pub fn clear_values(&mut self) {
        self.values.clear();
    }

    /// Cena carregada no programmer (issue 13), se houver.
    pub fn origin(&self) -> Option<u32> {
        self.origin.as_ref().map(|origin| origin.scene)
    }

    /// Valor staged de um canal, se houver.
    pub fn value(&self, fixture: u32, channel: u32) -> Option<u8> {
        self.values.get(&(fixture, channel)).copied()
    }

    /// Base da cena carregada (issue 30): fallback do drawer depois do UPDATE,
    /// quando o commit esvazia os staged.
    pub fn origin_base(&self) -> Option<&HashMap<(u32, u32), u8>> {
        self.origin.as_ref().map(|origin| &origin.base)
    }

    /// Substitui os valores staged pelos da cena carregada e passa a rastreá-la
    /// (o UPDATE grava só o que diferir destes valores).
    pub fn load(&mut self, scene: u32, values: &[(u32, u32, u8)]) {
        self.values = values
            .iter()
            .map(|&(fixture, channel, value)| ((fixture, channel), value))
            .collect();
        self.origin = Some(Origin {
            scene,
            base: self.values.clone(),
        });
    }

    /// Canais staged que diferem da cena carregada (novos ou alterados) — o
    /// que o UPDATE grava. Canais soltos voltam ao valor da cena (merge).
    pub fn changed_values(&self) -> Vec<(u32, u32, u8)> {
        let Some(origin) = &self.origin else {
            return Vec::new();
        };
        let mut changed: Vec<(u32, u32, u8)> = self
            .values
            .iter()
            .filter(|((fixture, channel), value)| {
                origin.base.get(&(*fixture, *channel)) != Some(value)
            })
            .map(|((fixture, channel), value)| (*fixture, *channel, *value))
            .collect();
        changed.sort_unstable();
        changed
    }

    /// UPDATE aplicado: os valores gravados viram a nova base e os staged
    /// esvaziam (a cena continua carregada).
    pub fn commit(&mut self, values: &[(u32, u32, u8)]) {
        if let Some(origin) = &mut self.origin {
            for &(fixture, channel, value) in values {
                origin.base.insert((fixture, channel), value);
            }
        }
        self.values.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn select_toggle_reset_and_clear() {
        let mut programmer = Programmer::default();
        programmer.select(&[3, 1, 2], false);
        assert_eq!(programmer.selection(), &[3, 1, 2]);
        programmer.select(&[3, 2, 3], false); // já selecionadas: não duplica
        assert_eq!(programmer.selection(), &[3, 1, 2]);
        programmer.select(&[1, 5], true); // toggle: tira 1, entra 5
        assert_eq!(programmer.selection(), &[3, 2, 5]);
        programmer.clear_selection();
        assert!(programmer.selection().is_empty());

        programmer.set_value(2, 3, 200);
        programmer.set_value(2, 4, 10);
        programmer.set_value(1, 0, 7);
        assert_eq!(
            programmer.values(),
            vec![(1, 0, 7), (2, 3, 200), (2, 4, 10)]
        );
        programmer.reset_value(2, Some(4));
        assert_eq!(programmer.values(), vec![(1, 0, 7), (2, 3, 200)]);
        programmer.reset_value(2, None);
        assert_eq!(programmer.values(), vec![(1, 0, 7)]);
        programmer.clear();
        assert!(programmer.values().is_empty());
    }

    #[test]
    fn update_tracks_origin_and_only_changed_values() {
        let mut programmer = Programmer::default();
        programmer.load(7, &[(1, 0, 100), (1, 1, 200)]);
        assert_eq!(programmer.origin(), Some(7));
        assert_eq!(programmer.values(), vec![(1, 0, 100), (1, 1, 200)]);
        assert!(programmer.changed_values().is_empty());

        // Só o canal alterado entra; um canal solto volta ao valor da cena.
        programmer.set_value(1, 0, 150);
        assert_eq!(programmer.changed_values(), vec![(1, 0, 150)]);
        programmer.reset_value(1, Some(1));
        assert_eq!(programmer.changed_values(), vec![(1, 0, 150)]);
        programmer.set_value(2, 3, 9); // canal novo (fora da cena) também é alterado
        assert_eq!(programmer.changed_values(), vec![(1, 0, 150), (2, 3, 9)]);

        // Commit: grava a diferença, zera os staged e o UPDATE seguinte parte da nova base.
        programmer.commit(&programmer.changed_values());
        assert!(programmer.values().is_empty());
        assert_eq!(programmer.origin(), Some(7));
        assert!(programmer.changed_values().is_empty());
        programmer.set_value(1, 0, 150);
        assert!(programmer.changed_values().is_empty());

        // CLEAR abandona a cena carregada.
        programmer.clear();
        assert_eq!(programmer.origin(), None);
        assert!(programmer.changed_values().is_empty());
    }
}
