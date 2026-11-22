//! Programmer do console (E2b): seleção de fixtures e valores staged por canal
//! de fixture. A saída é uma camada de override no `MasterTimer` (prioridade
//! `Override` + flag `OVERRIDE`): funções perdem; Flash e Simple Desk vencem.
//! Sem fanning e sem UPDATE (issues 11/13).

use std::collections::HashMap;

/// Seleção + valores staged. Puro (sem doc): a validação e o mapeamento para
/// endereços absolutos ficam no `MasterTimer`.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Programmer {
    selection: Vec<u32>,
    values: HashMap<(u32, u32), u8>,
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

    /// Limpa os valores staged (mantém a seleção — como o CLEAR do console).
    pub fn clear(&mut self) {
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
}
