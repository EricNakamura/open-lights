//! Scene v1 (porte de `scene.cpp`; spec `f04-semantica-nucleo.md` §5).
//! Fora do v1: paletas, blend functions, beats, flash pela VC e `setValue` ao vivo.

use crate::doc::Doc;
use crate::fadechannel::{self, FadeChannel};
use crate::genericfader::FaderPriority;
use crate::universe::UNIVERSE_SIZE;
use crate::xml::Element;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SceneValue {
    pub fixture: u32,
    pub channel: u32,
    pub value: u8,
}

#[derive(Debug, Clone)]
pub struct Scene {
    pub id: u32,
    pub name: String,
    pub fade_in: u32,
    pub fade_out: u32,
    /// Duração (SpeedDial; a matriz usa como tempo do passo — Scene não usa no v1).
    pub duration: u32,
    /// `Function::adjustIntensity` do fork: o Playback slider dirige a intensidade.
    pub intensity: f64,
    values: Vec<SceneValue>,
    channel_group_values: Vec<(u32, u8)>,
    /// `(índice do universo, id do fader)`.
    faders: Vec<(usize, u64)>,
    running: bool,
    flashing: bool,
    /// Faders do caminho de flash (`Scene::flash` — DMXSource próprio).
    flash_faders: Vec<(usize, u64)>,
    flash_overrides: bool,
    flash_force_ltp: bool,
}

impl Scene {
    pub fn from_element(element: &Element) -> Option<Scene> {
        let speed = element.child("Speed");
        let fade_in = speed
            .and_then(|speed| speed.attr("FadeIn"))
            .and_then(|value| value.parse().ok())
            .unwrap_or(0);
        let fade_out = speed
            .and_then(|speed| speed.attr("FadeOut"))
            .and_then(|value| value.parse().ok())
            .unwrap_or(0);
        let duration = speed
            .and_then(|speed| speed.attr("Duration"))
            .and_then(|value| value.parse().ok())
            .unwrap_or(0);

        let mut values = Vec::new();
        for fixture_val in element.children_named("FixtureVal") {
            let Some(fixture) = fixture_val.attr("ID").and_then(|value| value.parse().ok()) else {
                continue;
            };
            let parts: Vec<u32> = fixture_val
                .text()
                .split(',')
                .filter_map(|part| part.trim().parse().ok())
                .collect();
            for pair in parts.chunks_exact(2) {
                values.push(SceneValue {
                    fixture,
                    channel: pair[0],
                    value: pair[1] as u8,
                });
            }
        }

        let mut channel_group_values = Vec::new();
        for group_val in element.children_named("ChannelGroupsVal") {
            let parts: Vec<u32> = group_val
                .text()
                .split(',')
                .filter_map(|part| part.trim().parse().ok())
                .collect();
            for pair in parts.chunks_exact(2) {
                channel_group_values.push((pair[0], pair[1] as u8));
            }
        }

        Some(Scene {
            id: element.attr("ID").and_then(|value| value.parse().ok()).unwrap_or(0),
            name: element.attr("Name").unwrap_or_default().to_string(),
            fade_in,
            fade_out,
            duration,
            values,
            channel_group_values,
            faders: Vec::new(),
            running: false,
            flashing: false,
            flash_faders: Vec::new(),
            flash_overrides: false,
            flash_force_ltp: false,
            intensity: 1.0,
        })
    }

    pub fn is_running(&self) -> bool {
        self.running
    }

    pub fn values(&self) -> &[SceneValue] {
        &self.values
    }

    /// Transição global do fork substitui fadeIn/fadeOut (exceto em flash, §5.2).
    fn effective_fade(&self, doc: &Doc, speed: u32) -> u32 {
        if !self.flashing && doc.global_transition_time() > 0 {
            doc.global_transition_time()
        } else {
            speed
        }
    }

    /// Primeira `write()` do run: cria os faders e aplica os valores (§5.2).
    pub fn write(&mut self, doc: &mut Doc) {
        if self.running {
            return;
        }
        if self.values.is_empty() && self.channel_group_values.is_empty() {
            return;
        }
        let fade_in = self.effective_fade(doc, self.fade_in);

        let mut expanded = self.values.clone();
        for (group_id, value) in &self.channel_group_values {
            if let Some(group) = doc.channels_group(*group_id) {
                for (fixture, channel) in &group.channels {
                    expanded.push(SceneValue {
                        fixture: *fixture,
                        channel: *channel,
                        value: *value,
                    });
                }
            }
        }
        expanded.sort_by_key(|value| (value.fixture, value.channel)); // QMap ordenado
        for value in &expanded {
            self.process_value(doc, fade_in, value);
        }
        self.running = true;
    }

    fn process_value(&mut self, doc: &mut Doc, fade_in: u32, value: &SceneValue) {
        let Some(fixture) = doc.fixture(value.fixture) else {
            return;
        };
        let universe_index = fixture.universe as usize;
        let address = (fixture.address + value.channel) as usize % UNIVERSE_SIZE;
        let flags = fixture.channel_flags(value.channel);
        let can_fade = flags & fadechannel::CAN_FADE != 0;
        let (fixture_id, fixture_universe, fixture_address) =
            (fixture.id, fixture.universe, fixture.address);

        let fader_id = match self
            .faders
            .iter()
            .find(|(universe, _)| *universe == universe_index)
        {
            Some((_, id)) => *id,
            None => {
                let id = doc.universes_mut()[universe_index].request_fader(FaderPriority::Auto);
                self.faders.push((universe_index, id));
                id
            }
        };
        let pre_gm = doc.universes_mut()[universe_index].pre_gm_value(address);
        let Some(fader) = doc.universes_mut()[universe_index].fader_mut(fader_id) else {
            return;
        };
        fader.set_intensity(self.intensity);
        fader.set_parent_function_id(self.id);

        let mut fade = FadeChannel::with_channel(value.channel);
        fade.fixture = fixture_id;
        fade.universe = fixture_universe;
        fade.address = fixture_address;
        fade.flags = flags;
        // Fork: parte do valor corrente (pre-GM) com o flag CrossFade (§1.4).
        fade.add_flag(fadechannel::CROSS_FADE);
        fade.set_current(pre_gm as u32, 0);
        fade.set_start(pre_gm as u32, 0);
        fade.set_target(value.value as u32, 0);
        fade.set_fade_time(if can_fade { fade_in } else { 0 });
        fader.replace(fade);
    }

    /// Stop: `handleFadersEnd` (§5.3) — `fadeOut == 0` vira `MasterTimer::tick()` = 20 ms.
    pub fn stop(&mut self, doc: &mut Doc) {
        if !self.running {
            return;
        }
        let fade_out = self.effective_fade(doc, self.fade_out);
        let fade_out = if fade_out == 0 { 20 } else { fade_out };
        for (universe_index, fader_id) in std::mem::take(&mut self.faders) {
            if let Some(fader) = doc.universes_mut()[universe_index].fader_mut(fader_id) {
                fader.set_fade_out(true, fade_out);
            }
        }
        self.running = false;
    }

    /// `Function::adjustIntensity` (fork): o Playback slider dirige a intensidade.
    pub fn set_intensity(&mut self, doc: &mut Doc, intensity: f64) {
        self.intensity = intensity;
        for &(universe_index, fader_id) in &self.faders {
            if let Some(fader) = doc.universes_mut()[universe_index].fader_mut(fader_id) {
                fader.set_intensity(intensity);
            }
        }
    }

    /// `Scene::flash` (spec §3.2): com a cena parada, cria faders próprios com
    /// prioridade `Flashing` (se `overrides`) e canais com `Flashing`
    /// (+`ForceLTP`). Cena já rodando: o flash **não** cria fader (fork).
    pub fn flash(&mut self, doc: &mut Doc, overrides: bool, force_ltp: bool) {
        if self.flashing {
            return;
        }
        self.flashing = true;
        self.flash_overrides = overrides;
        self.flash_force_ltp = force_ltp;
        if !self.faders.is_empty() {
            return; // cena já rodando: flash não faz nada em DMX (fork)
        }
        let priority = if overrides {
            FaderPriority::Flashing
        } else {
            FaderPriority::Auto
        };
        let mut expanded = self.values.clone();
        for (group_id, value) in &self.channel_group_values {
            if let Some(group) = doc.channels_group(*group_id) {
                for (fixture, channel) in &group.channels {
                    expanded.push(SceneValue {
                        fixture: *fixture,
                        channel: *channel,
                        value: *value,
                    });
                }
            }
        }
        expanded.sort_by_key(|value| (value.fixture, value.channel));
        for value in &expanded {
            let Some(fixture) = doc.fixture(value.fixture) else {
                continue;
            };
            let universe_index = fixture.universe as usize;
            let address = (fixture.address + value.channel) as usize % UNIVERSE_SIZE;
            let mut flags = fixture.channel_flags(value.channel);
            flags |= fadechannel::FLASHING;
            if force_ltp {
                flags |= fadechannel::FORCE_LTP;
            }
            let (fixture_id, fixture_universe, fixture_address) =
                (fixture.id, fixture.universe, fixture.address);

            let fader_id = match self
                .flash_faders
                .iter()
                .find(|(universe, _)| *universe == universe_index)
            {
                Some((_, id)) => *id,
                None => {
                    let id = doc.universes_mut()[universe_index].request_fader(priority);
                    self.flash_faders.push((universe_index, id));
                    id
                }
            };
            let pre_gm = doc.universes_mut()[universe_index].pre_gm_value(address) as u32;
            let Some(fader) = doc.universes_mut()[universe_index].fader_mut(fader_id) else {
                continue;
            };
            fader.set_parent_function_id(self.id);

            let mut fade = FadeChannel::with_channel(value.channel);
            fade.fixture = fixture_id;
            fade.universe = fixture_universe;
            fade.address = fixture_address;
            fade.flags = flags;
            fade.set_start(pre_gm, 0);
            fade.set_target(value.value as u32, 0);
            fade.set_fade_time(0);
            fader.replace(fade);
        }
    }

    /// `unFlash` (spec §3.2): o fade-out (20 ms quando `fadeOut == 0`) roda antes
    /// do próximo tick de universo e solta os canais.
    pub fn unflash(&mut self, doc: &mut Doc) {
        if !self.flashing {
            return;
        }
        self.flashing = false;
        if self.flash_faders.is_empty() {
            return;
        }
        let fade_out = self.effective_fade(doc, self.fade_out);
        let fade_out = if fade_out == 0 { 20 } else { fade_out };
        for (universe_index, fader_id) in std::mem::take(&mut self.flash_faders) {
            if let Some(fader) = doc.universes_mut()[universe_index].fader_mut(fader_id) {
                fader.set_fade_out(true, fade_out);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::{ChannelsGroup, FixtureSpec};
    use crate::fixture_def::FixtureDef;

    const MINILED: &str = include_str!("../testdata/Generic-MiniLED.qxf");

    fn doc_with_fixture() -> Doc {
        let def = FixtureDef::load(MINILED).unwrap();
        let mut doc = Doc::new(1);
        doc.add_fixture(FixtureSpec {
            id: 0,
            name: "F",
            universe: 0,
            address: 0,
            channels: 6,
            mode: "6ch",
            def: Some(&def),
            exclude_fade: vec![],
            forced_htp: vec![],
            forced_ltp: vec![],
        });
        doc
    }

    fn scene(fade_in: u32, fade_out: u32, values: Vec<(u32, u32, u8)>) -> Scene {
        Scene {
            id: 0,
            name: "S".into(),
            fade_in,
            fade_out,
            duration: 0,
            intensity: 1.0,
            values: values
                .into_iter()
                .map(|(fixture, channel, value)| SceneValue {
                    fixture,
                    channel,
                    value,
                })
                .collect(),
            channel_group_values: vec![],
            faders: vec![],
            running: false,
            flashing: false,
            flash_faders: vec![],
            flash_overrides: false,
            flash_force_ltp: false,
        }
    }

    fn tick(doc: &mut Doc, ms: u32) {
        doc.universes_mut()[0].process_faders(ms);
    }

    /// Fade 0→255 em 1000 ms chega tick a tick como o vetor V1, via pipeline real.
    #[test]
    fn scene_fade_reaches_values_tick_by_tick() {
        let mut doc = doc_with_fixture();
        let mut scene = scene(1000, 0, vec![(0, 5, 255)]); // canal 5 = White
        scene.write(&mut doc);

        tick(&mut doc, 20);
        assert_eq!(doc.universes()[0].pre_gm_value(5), 5);
        for _ in 2..=10 {
            tick(&mut doc, 20);
        }
        assert_eq!(doc.universes()[0].pre_gm_value(5), 51);
        for _ in 11..=25 {
            tick(&mut doc, 20);
        }
        assert_eq!(doc.universes()[0].pre_gm_value(5), 127);
        for _ in 26..=50 {
            tick(&mut doc, 20);
        }
        assert_eq!(doc.universes()[0].pre_gm_value(5), 255);
    }

    /// O start parte do pre-GM corrente (fork, `CrossFade`); com fade 0 chega ao alvo.
    #[test]
    fn start_reads_pre_gm_for_crossfade() {
        let mut doc = doc_with_fixture();
        doc.universes_mut()[0].set_channel_default_value(5, 100);
        let mut scene = scene(0, 0, vec![(0, 5, 200)]);
        scene.write(&mut doc);
        tick(&mut doc, 20);
        assert_eq!(doc.universes()[0].pre_gm_value(5), 200);
    }

    /// Stop com fadeOut 0 no fork: 1 tick de 20 ms até o zero (vetor V7 via pipeline).
    #[test]
    fn stop_with_zero_fade_out_takes_one_tick() {
        let mut doc = doc_with_fixture();
        let mut scene = scene(0, 0, vec![(0, 5, 200)]);
        scene.write(&mut doc);
        tick(&mut doc, 20);
        assert_eq!(doc.universes()[0].pre_gm_value(5), 200);

        scene.stop(&mut doc);
        assert!(!scene.is_running());
        tick(&mut doc, 20);
        assert_eq!(doc.universes()[0].pre_gm_value(5), 0);
    }

    /// `ChannelGroupsVal` expande para os canais do grupo.
    #[test]
    fn channel_group_values_expand_to_channels() {
        let mut doc = doc_with_fixture();
        doc.add_channels_group(ChannelsGroup {
            id: 1,
            name: "G".into(),
            channels: vec![(0, 5)],
        });
        let mut scene = scene(0, 0, vec![]);
        scene.channel_group_values.push((1, 200));
        scene.write(&mut doc);
        tick(&mut doc, 20);
        assert_eq!(doc.universes()[0].pre_gm_value(5), 200);
    }

    /// Transição global sobrepõe o fadeIn (exceto flash) — fork, §5.2.
    #[test]
    fn global_transition_overrides_fade_in() {
        let mut doc = doc_with_fixture();
        doc.set_global_transition_time(40);
        let mut scene = scene(0, 0, vec![(0, 5, 255)]);
        scene.write(&mut doc);
        tick(&mut doc, 20);
        assert_eq!(doc.universes()[0].pre_gm_value(5), 127); // trunc(255 × 20/40)
        tick(&mut doc, 20);
        assert_eq!(doc.universes()[0].pre_gm_value(255 - 250), doc.universes()[0].pre_gm_value(5));
        assert_eq!(doc.universes()[0].pre_gm_value(5), 255);
    }

    /// Parse de `<Function Type="Scene">`: Speed + FixtureVal + ChannelGroupsVal.
    #[test]
    fn parses_speed_and_values() {
        let source = "<Function ID=\"2\" Type=\"Scene\" Name=\"X\"><Speed FadeIn=\"100\" FadeOut=\"1\" Duration=\"0\"/><FixtureVal ID=\"8\">0,6</FixtureVal><FixtureVal ID=\"0\">2,0,3,0,4,255,5,0</FixtureVal><ChannelGroupsVal>1,0</ChannelGroupsVal></Function>";
        let document = crate::xml::parse(source).unwrap();
        let scene = Scene::from_element(&document.root).unwrap();
        assert_eq!(scene.fade_in, 100);
        assert_eq!(scene.fade_out, 1);
        assert_eq!(scene.values().len(), 5);
        assert_eq!(scene.values()[0], SceneValue { fixture: 8, channel: 0, value: 6 });
        assert_eq!(scene.channel_group_values, vec![(1, 0)]);
    }
}
