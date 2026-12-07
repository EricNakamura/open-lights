//! GenericFader — um dono (função/widget) contra um universo (porte de
//! `genericfader.{h,cpp}`; spec `f04-semantica-nucleo.md` §2; vetores V6/V7).
//!
//! Fora do v1 (fórmula na spec §7): flags `Relative`/16 bits, monitor,
//! `Mask/Additive/Subtractive`. A lista de faders do universo (com prioridades
//! e FIFO) chega junto com o `scene.rs` — aqui o fader é standalone.

use std::collections::HashMap;

use crate::fadechannel::{
    self, AUTO_REMOVE, CROSS_FADE, FLASHING, FORCE_LTP, FadeChannel, HTP, INTENSITY, OVERRIDE,
    RELATIVE, SET_TARGET,
};
use crate::universe::{BlendMode, Universe};

/// Prioridades do C++ (`universe.h:332-338`); maior = processado depois (vence o LTP).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum FaderPriority {
    Auto = 0,
    Override = 1,
    Flashing = 2,
    SimpleDesk = 3,
    /// Extensão do console (sem equivalente no C++): LOCATE/TESTAR do patch —
    /// vence tudo enquanto ativo (é um teste de bancada, não um estado de show).
    Locate = 4,
}

#[derive(Debug, Clone)]
pub struct GenericFader {
    /// Chave = `channel_hash(fixture, canal)`.
    channels: HashMap<u32, FadeChannel>,
    priority: FaderPriority,
    intensity: f64,
    parent_intensity: f64,
    paused: bool,
    enabled: bool,
    fade_out: bool,
    delete_request: bool,
    blend_mode: BlendMode,
    monitoring: bool,
    /// Id da função-pai (`Function::invalidId` = `u32::MAX`).
    fid: u32,
    name: String,
    /// Handle local no universo (atribuído por `Universe::request_fader`).
    universe_fader_id: u64,
}

impl GenericFader {
    pub fn new() -> Self {
        Self {
            channels: HashMap::new(),
            priority: FaderPriority::Auto,
            intensity: 1.0,
            parent_intensity: 1.0,
            paused: false,
            enabled: true,
            fade_out: false,
            delete_request: false,
            blend_mode: BlendMode::Normal,
            monitoring: false,
            fid: u32::MAX,
            name: String::new(),
            universe_fader_id: 0,
        }
    }

    pub fn priority(&self) -> FaderPriority {
        self.priority
    }

    pub fn set_priority(&mut self, priority: FaderPriority) {
        self.priority = priority;
    }

    pub fn intensity(&self) -> f64 {
        self.intensity
    }

    pub fn set_intensity(&mut self, intensity: f64) {
        self.intensity = intensity;
    }

    pub fn parent_intensity(&self) -> f64 {
        self.parent_intensity
    }

    pub fn set_parent_intensity(&mut self, intensity: f64) {
        self.parent_intensity = intensity;
    }

    pub fn is_paused(&self) -> bool {
        self.paused
    }

    pub fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    pub fn is_fading_out(&self) -> bool {
        self.fade_out
    }

    pub fn delete_requested(&self) -> bool {
        self.delete_request
    }

    pub fn request_delete(&mut self) {
        self.delete_request = true;
    }

    pub fn set_monitoring(&mut self, monitoring: bool) {
        self.monitoring = monitoring;
    }

    pub fn is_monitoring(&self) -> bool {
        self.monitoring
    }

    pub fn blend_mode(&self) -> BlendMode {
        self.blend_mode
    }

    pub fn set_blend_mode(&mut self, blend_mode: BlendMode) {
        self.blend_mode = blend_mode;
    }

    pub fn set_parent_function_id(&mut self, fid: u32) {
        self.fid = fid;
    }

    pub fn parent_function_id(&self) -> u32 {
        self.fid
    }

    pub fn set_name(&mut self, name: &str) {
        self.name = name.to_string();
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn fader_id(&self) -> u64 {
        self.universe_fader_id
    }

    pub fn set_fader_id(&mut self, id: u64) {
        self.universe_fader_id = id;
    }

    pub fn is_empty(&self) -> bool {
        self.channels.is_empty()
    }

    pub fn channel_count(&self) -> usize {
        self.channels.len()
    }

    pub fn get(&self, fixture: u32, channel: u32) -> Option<&FadeChannel> {
        self.channels.get(&channel_hash(fixture, channel))
    }

    /// `add` (`genericfader.cpp:91-107`): se já existe, o novo só entra se o
    /// corrente antigo `<=` o novo (empate: o novo ganha).
    pub fn add(&mut self, fade: FadeChannel) {
        let key = channel_hash(fade.fixture, fade.channel());
        match self.channels.get(&key) {
            Some(existing) if existing.current() > fade.current() => {}
            _ => {
                self.channels.insert(key, fade);
            }
        }
    }

    /// `replace` (`:109-114`): sobrescreve sem checagem (usado pela Scene).
    pub fn replace(&mut self, fade: FadeChannel) {
        let key = channel_hash(fade.fixture, fade.channel());
        self.channels.insert(key, fade);
    }

    pub fn remove(&mut self, fixture: u32, channel: u32) {
        self.channels.remove(&channel_hash(fixture, channel));
    }

    /// `channelFaderLocked` (`genericfader.cpp:162-223`) com `handleSecondary = false`
    /// (o fader do RGBMatrix): obtém o canal ou **cria** uma vez com o corrente do
    /// universo (`setCurrent(preGM)`); ticks seguintes reusam o canal existente.
    pub fn channel_or_create(
        &mut self,
        fixture: u32,
        channel: u32,
        address: u32,
        universe: u32,
        flags: u32,
        pre_gm: u32,
    ) -> &mut FadeChannel {
        let key = channel_hash(fixture, channel);
        if !self.channels.contains_key(&key) {
            let mut fade = FadeChannel::with_channel(channel);
            fade.fixture = fixture;
            fade.universe = universe;
            fade.address = address;
            fade.flags = flags;
            fade.set_current(pre_gm, 0);
            self.channels.insert(key, fade);
        }
        self.channels.get_mut(&key).expect("canal recém-inserido")
    }

    pub fn remove_all(&mut self) {
        self.channels.clear();
    }

    /// `write(universe, elapsedMs)` (`genericfader.cpp:225-324`; spec §2.2).
    pub fn write(&mut self, universe: &mut Universe, elapsed_ms: u32) {
        let comp_intensity = self.intensity * self.parent_intensity;
        let mut to_remove: Vec<u32> = Vec::new();

        for (&key, fade) in self.channels.iter_mut() {
            let address = fade.address_in_universe();
            if address == fadechannel::INVALID {
                continue;
            }
            let address = address as usize;
            let count = fade.channels.len().max(1);
            let mut flags = fade.flags;

            // [A] SetTarget: "devolve" o canal ao valor corrente do universo.
            if flags & SET_TARGET != 0 {
                fade.remove_flag(SET_TARGET);
                fade.add_flag(AUTO_REMOVE);
                for index in 0..count {
                    let current = universe.pre_gm_value(address + index) as u32;
                    fade.set_target(current, index);
                }
                flags = fade.flags;
            }

            // [B] avança o fade (pausado congela).
            if !self.paused {
                fade.next_step(elapsed_ms);
            }

            // [C] valor corrente.
            let mut value = fade.current();

            // [D] escala.
            if fade.can_fade() {
                if flags & CROSS_FADE != 0 && fade.fade_time() == 0 {
                    // Morph do fork: start ± trunc(d × intensity), depois × parent.
                    let ramp_up = fade.target() > fade.start();
                    let distance = fade.target().abs_diff(fade.start());
                    let scaled = (distance as f64 * self.intensity) as u32;
                    let merged = if ramp_up {
                        fade.start() + scaled
                    } else {
                        fade.start() - scaled
                    };
                    value = (merged as f64 * self.parent_intensity) as u32;
                } else if flags & INTENSITY != 0 {
                    value = fade.current_scaled(comp_intensity);
                }
            }

            // [E] escrita no universo.
            if flags & OVERRIDE != 0 {
                universe.write(address, value as u8, true);
                continue;
            }
            if flags & FLASHING != 0 {
                for index in 0..count {
                    let byte = ((value >> (8 * (count - 1 - index))) & 0xFF) as u8;
                    universe.write(address + index, byte, flags & FORCE_LTP != 0);
                }
                continue;
            }
            // `Relative`/16 bits fora do v1 (spec §7); cai no caminho normal.
            let _ = RELATIVE;
            universe.write_blended(address, value, count, self.blend_mode);

            // [F] remoção 1: intensidade HTP normal em repouso, ou fade-out concluído.
            let intensity_htp =
                flags & INTENSITY != 0 && flags & HTP != 0 && self.blend_mode == BlendMode::Normal;
            if (intensity_htp || self.fade_out)
                && fade.current() == 0
                && fade.target() == 0
                && fade.is_ready()
            {
                to_remove.push(key);
                continue;
            }

            // [G] remoção 2: AutoRemove chegou ao alvo (valor pós-escala).
            if flags & AUTO_REMOVE != 0 && value == fade.target() {
                to_remove.push(key);
            }
        }

        for key in to_remove {
            self.channels.remove(&key);
        }

        if self.fade_out && self.channels.is_empty() {
            self.fade_out = false;
            self.request_delete();
        }
    }

    /// `setFadeOut` no fork (`genericfader.cpp:373-400`): **sem** o early-return
    /// de `fadeTime == 0`, com `removeFlag(Override)` (spec §2.3; vetor V7).
    pub fn set_fade_out(&mut self, enable: bool, fade_time: u32) {
        self.fade_out = enable;
        for fade in self.channels.values_mut() {
            let count = fade.channels.len().max(1);
            for index in 0..count {
                fade.set_start(fade.current_byte(index), index);
            }
            if !fade.has_flag(FLASHING) && !fade.has_flag(INTENSITY) {
                fade.add_flag(SET_TARGET);
            }
            for index in 0..count {
                fade.set_target(0, index);
            }
            fade.set_elapsed(0);
            fade.set_ready(false);
            let fade_time = if fade.can_fade() { fade_time } else { 0 };
            fade.set_fade_time(fade_time);
            fade.remove_flag(FLASHING);
            fade.remove_flag(OVERRIDE);
        }
    }
}

impl Default for GenericFader {
    fn default() -> Self {
        Self::new()
    }
}

/// `channelHash` (`genericfader.cpp:86-89`).
fn channel_hash(fixture: u32, channel: u32) -> u32 {
    ((fixture & 0xFFFF) << 16) | (channel & 0xFFFF)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::channel_preset::Group;
    use crate::universe::Forced;

    /// Canal de intensidade no endereço 10, com fade pronto e corrente ajustável.
    fn intensity_channel(current: u32) -> FadeChannel {
        let mut fade = FadeChannel::with_channel(10);
        fade.fixture = 0;
        fade.add_flag(fadechannel::CAN_FADE | INTENSITY | HTP);
        fade.set_start(0, 0);
        fade.set_target(current, 0);
        fade.set_fade_time(0);
        fade.set_current(current, 0);
        fade.set_ready(true);
        fade
    }

    fn universe_with_intensity() -> Universe {
        let mut universe = Universe::new();
        universe.set_channel_capability(10, Group::Intensity, Forced::None);
        universe
    }

    /// O tick do universo de verdade: zera a intensidade **antes** dos faders (§3.6).
    fn tick(universe: &mut Universe, fader: &mut GenericFader, elapsed_ms: u32) {
        universe.zero_intensity_channels();
        fader.write(universe, elapsed_ms);
    }

    /// V7: fim de cena com `fadeOut == 0` no fork ⇒ fade-out de 1 tick (20 ms).
    #[test]
    fn v7_fade_out_of_one_tick() {
        let mut universe = universe_with_intensity();
        let mut fader = GenericFader::new();
        fader.add(intensity_channel(200));

        fader.set_fade_out(true, 20);
        assert!(fader.is_fading_out());
        tick(&mut universe, &mut fader, 20);

        assert_eq!(universe.pre_gm_value(10), 0);
        assert!(fader.is_empty()); // removido no [F] (fade-out concluído)
        assert!(fader.delete_requested()); // e o fader se auto-requer
    }

    /// V7 (variação): com ticks curtos o fade-out se espalha (200, 150, 100, 50, 0).
    #[test]
    fn v7_fade_out_spreads_across_short_ticks() {
        let mut universe = universe_with_intensity();
        let mut fader = GenericFader::new();
        fader.add(intensity_channel(200));
        fader.set_fade_out(true, 20);

        tick(&mut universe, &mut fader, 5);
        assert_eq!(universe.pre_gm_value(10), 150);
        tick(&mut universe, &mut fader, 5);
        assert_eq!(universe.pre_gm_value(10), 100);
        tick(&mut universe, &mut fader, 5);
        assert_eq!(universe.pre_gm_value(10), 50);
        tick(&mut universe, &mut fader, 5);
        assert_eq!(universe.pre_gm_value(10), 0);
        assert!(fader.is_empty());
    }

    /// V6: `CrossFade + fadeTime == 0` — morph por intensidade do fork.
    #[test]
    fn v6_crossfade_morph_by_intensity() {
        for (intensity, parent, expected) in [
            (1.0, 1.0, 200u8),
            (0.5, 1.0, 150),
            (0.25, 1.0, 125),
            (0.5, 0.5, 75),
        ] {
            let mut universe = universe_with_intensity();
            universe.set_channel_default_value(10, 100); // preGM atual = 100

            let mut fade = FadeChannel::with_channel(10);
            fade.fixture = 0;
            fade.add_flag(fadechannel::CAN_FADE | INTENSITY | HTP | CROSS_FADE);
            fade.set_current(100, 0);
            fade.set_start(100, 0);
            fade.set_target(200, 0);
            fade.set_fade_time(0);

            let mut fader = GenericFader::new();
            fader.set_intensity(intensity);
            fader.set_parent_intensity(parent);
            fader.add(fade);
            tick(&mut universe, &mut fader, 20);

            assert_eq!(
                universe.pre_gm_value(10),
                expected,
                "intensity={intensity} parent={parent}"
            );
        }
    }

    /// `add` respeita HTP contra o canal existente (empate: o novo ganha).
    #[test]
    fn add_checks_htp_against_existing() {
        let mut fader = GenericFader::new();
        let mut first = intensity_channel(100);
        first.set_current(100, 0);
        fader.add(first);

        let mut lower = intensity_channel(50);
        lower.set_current(50, 0);
        fader.add(lower);
        assert_eq!(fader.get(0, 10).unwrap().current(), 100); // menor não substitui

        let mut higher = intensity_channel(150);
        higher.set_current(150, 0);
        fader.add(higher);
        assert_eq!(fader.get(0, 10).unwrap().current(), 150); // maior substitui
    }

    /// [A]/[G]: `SetTarget` devolve o canal ao universo e `AutoRemove` o retira.
    #[test]
    fn set_target_returns_channel_and_auto_removes() {
        let mut universe = universe_with_intensity();
        universe.set_channel_default_value(10, 77); // valor corrente do universo

        let mut fade = FadeChannel::with_channel(10);
        fade.fixture = 0;
        fade.add_flag(fadechannel::LTP | SET_TARGET);
        fade.set_current(200, 0);
        fade.set_ready(true);

        let mut fader = GenericFader::new();
        fader.add(fade);
        fader.write(&mut universe, 20);

        assert_eq!(universe.pre_gm_value(10), 77); // canal "solto" de volta ao universo
        assert!(fader.is_empty());
    }

    /// Pausado: o corrente congela (nextStep não roda).
    #[test]
    fn paused_freezes_current() {
        let mut universe = universe_with_intensity();
        let mut fader = GenericFader::new();
        let mut fade = FadeChannel::with_channel(10);
        fade.fixture = 0;
        fade.add_flag(fadechannel::CAN_FADE | INTENSITY | HTP);
        fade.set_start(0, 0);
        fade.set_target(200, 0);
        fade.set_fade_time(1000);
        fader.add(fade);

        tick(&mut universe, &mut fader, 100);
        let after_first = fader.get(0, 10).unwrap().current();
        assert_eq!(after_first, 20); // trunc(200 × 100/1000)

        fader.set_paused(true);
        tick(&mut universe, &mut fader, 100);
        assert_eq!(fader.get(0, 10).unwrap().current(), after_first); // congelado
    }

    /// Lista do universo: prioridade ascendente, FIFO dentro da prioridade.
    #[test]
    fn universe_fader_list_priority_and_fifo() {
        let mut universe = Universe::new();
        let auto1 = universe.request_fader(FaderPriority::Auto);
        let flashing = universe.request_fader(FaderPriority::Flashing);
        let auto2 = universe.request_fader(FaderPriority::Auto);
        assert_eq!(universe.fader_ids(), vec![auto1, auto2, flashing]);
    }

    /// `process_faders` roda os faders e remove os marcados (sem fade-out) no tick seguinte.
    #[test]
    fn process_faders_runs_and_removes_deleted() {
        let mut universe = universe_with_intensity();
        let fader_id = universe.request_fader(FaderPriority::Auto);
        universe
            .fader_mut(fader_id)
            .unwrap()
            .add(intensity_channel(120));

        assert!(universe.process_faders(20));
        assert_eq!(universe.pre_gm_value(10), 120);

        universe.fader_mut(fader_id).unwrap().request_delete();
        universe.process_faders(20);
        assert!(universe.fader_ids().is_empty());
        assert_eq!(universe.pre_gm_value(10), 0); // intensidade zerada, fader foi embora
    }
}
