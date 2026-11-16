//! Orquestração do tick (v1): as funções (cenas) rodando pelos caminhos do
//! `MasterTimer` do fork — a fila de start é drenada no mesmo tick (`write`
//! imediato) e o stop cai no `postRun`/fade-out antes do tick de universo
//! seguinte — mais as DMXSources (sliders Level/Playback), as cenas em flash e
//! os universos. Spec: `notes/f11-semantica-vc.md` §2–§4; ordem: f04 §6.

use std::collections::HashMap;

use crate::doc::{Doc, FixtureDefCache};
use crate::scene::Scene;
use crate::vc::{ButtonAction, ButtonState, SliderMode, VirtualConsole, write_level};
use crate::workspace::{FunctionKind, Workspace};

pub struct MasterTimer {
    pub doc: Doc,
    pub vc: VirtualConsole,
    /// Templates por id de função (o `Doc` do fork persiste os objetos; nós
    /// clonamos por run e mantemos a intensidade ajustada no template).
    scene_defs: HashMap<u32, Scene>,
    /// Cenas rodando, na ordem de entrada (a "lista de funções" do MasterTimer).
    running: Vec<(u32, Scene)>,
    /// Cenas em flash (DMXSource próprio, fora da lista de funções).
    flashing: Vec<(u32, Scene)>,
    /// `setBlackout`: flag do patch — troca o buffer enviado (spec f11 §6).
    pub blackout: bool,
}

impl MasterTimer {
    pub fn new(workspace: &Workspace, defs: &FixtureDefCache) -> Self {
        let doc = Doc::from_workspace(workspace, defs);
        let mut scene_defs = HashMap::new();
        for function in &workspace.engine.functions {
            if function.kind == FunctionKind::Scene {
                if let Some(scene) = Scene::from_element(&function.element) {
                    scene_defs.insert(scene.id, scene);
                }
            }
        }
        let vc = workspace
            .virtual_console
            .as_ref()
            .map(VirtualConsole::from_element)
            .unwrap_or_default();
        Self {
            doc,
            vc,
            scene_defs,
            running: Vec::new(),
            flashing: Vec::new(),
            blackout: false,
        }
    }

    pub fn is_running(&self, id: u32) -> bool {
        self.running.iter().any(|(running_id, _)| *running_id == id)
    }

    pub fn running_ids(&self) -> Vec<u32> {
        self.running.iter().map(|(running_id, _)| *running_id).collect()
    }

    pub fn is_flashing(&self, id: u32) -> bool {
        self.flashing.iter().any(|(flashing_id, _)| *flashing_id == id)
    }

    /// `Function::start` (v1: cenas): a fila drena no mesmo tick com um `write`
    /// imediato (o botão aparece no tick em que foi apertado).
    pub fn start_function(&mut self, id: u32) -> bool {
        if self.is_running(id) {
            return true; // source duplicada: a função continua (fork)
        }
        let Some(template) = self.scene_defs.get(&id) else {
            return false;
        };
        let mut scene = template.clone();
        scene.write(&mut self.doc);
        self.running.push((id, scene));
        true
    }

    /// `Function::stop`: remove a source; o `postRun` (handleFadersEnd) roda
    /// antes do próximo tick de universo — mesmo observável do fork.
    pub fn stop_function(&mut self, id: u32) {
        if let Some(index) = self
            .running
            .iter()
            .position(|(running_id, _)| *running_id == id)
        {
            let (_, mut scene) = self.running.remove(index);
            scene.stop(&mut self.doc);
        }
    }

    /// Panic (`stopAllFunctions`).
    pub fn stop_all(&mut self) {
        for (_, mut scene) in std::mem::take(&mut self.running) {
            scene.stop(&mut self.doc);
        }
    }

    fn start_flash(&mut self, id: u32, overrides: bool, force_ltp: bool) {
        if self.is_flashing(id) {
            return;
        }
        let Some(template) = self.scene_defs.get(&id) else {
            return;
        };
        let mut scene = template.clone();
        scene.flash(&mut self.doc, overrides, force_ltp);
        self.flashing.push((id, scene));
    }

    fn stop_flash(&mut self, id: u32) {
        if let Some(index) = self
            .flashing
            .iter()
            .position(|(flashing_id, _)| *flashing_id == id)
        {
            let (_, mut scene) = self.flashing.remove(index);
            scene.unflash(&mut self.doc);
        }
    }

    /// Um frame: fontes (Playback → Level, na ordem dos sliders) → universos.
    /// Devolve `hasChanged` agregado dos universos.
    pub fn tick(&mut self, elapsed_ms: u32) -> bool {
        self.run_sources();
        let mut changed = false;
        for universe in self.doc.universes_mut() {
            changed |= universe.process_faders(elapsed_ms);
        }
        self.sync_button_states();
        changed
    }

    fn run_sources(&mut self) {
        // Playback: consome o contador e dirige a função (spec §2/V2).
        let mut playback: Vec<(u32, u8)> = Vec::new();
        for slider in self.vc.sliders.iter_mut() {
            if let SliderMode::Playback { function } = &slider.mode {
                let function = *function;
                if slider.take_playback_change() && function != u32::MAX {
                    playback.push((function, slider.playback_value));
                }
            }
        }
        for (function, value) in playback {
            if value == 0 {
                self.stop_function(function);
            } else {
                if !self.is_running(function) {
                    self.start_function(function);
                }
                self.set_function_intensity(function, value as f64 / 255.0);
            }
        }
        // Level: escreve os canais via fader próprio (spec §2/V1).
        for index in 0..self.vc.sliders.len() {
            write_level(&mut self.vc.sliders[index], &mut self.doc);
        }
    }

    fn set_function_intensity(&mut self, id: u32, intensity: f64) {
        if let Some((_, scene)) = self
            .running
            .iter_mut()
            .find(|(running_id, _)| *running_id == id)
        {
            scene.set_intensity(&mut self.doc, intensity);
        }
        if let Some(template) = self.scene_defs.get_mut(&id) {
            template.intensity = intensity;
        }
    }

    /// Estados Inactive/Monitoring/Active do botão (spec §3.3): Toggle
    /// acompanha a função; iniciada por outro caminho → Monitoring.
    fn sync_button_states(&mut self) {
        for button in &mut self.vc.buttons {
            if button.action != ButtonAction::Toggle {
                continue;
            }
            let Some(function) = button.function else {
                continue;
            };
            let running = self.running.iter().any(|(running_id, _)| *running_id == function);
            button.state = if !running {
                ButtonState::Inactive
            } else if button.state == ButtonState::Active {
                ButtonState::Active
            } else {
                ButtonState::Monitoring
            };
        }
    }

    // ── Comandos (borda do tick) ────────────────────────────────────────────

    /// `widget.set_value` (0–255 cru): Level faz clamp em Low/High; Playback
    /// arma o contador de 5; GlobalTransition alimenta o `Doc` (spec §2/V7).
    pub fn vc_set_slider_value(&mut self, id: u32, value: u8) {
        let Some(slider) = self.vc.slider(id) else {
            return;
        };
        if matches!(slider.mode, SliderMode::GlobalTransition) {
            self.doc
                .set_global_transition_time(value as u32 * 5000 / 255);
            return;
        }
        self.vc.set_slider_value(id, value);
    }

    /// `widget.press` — Toggle e Flash já; Blackout/StopAll na fatia 2b.
    pub fn vc_press(&mut self, id: u32) {
        let Some((action, function, flash_overrides, flash_force_ltp)) =
            self.vc.button(id).map(|button| {
                (
                    button.action,
                    button.function,
                    button.flash_overrides,
                    button.flash_force_ltp,
                )
            })
        else {
            return;
        };
        match action {
            ButtonAction::Toggle => {
                if let Some(function) = function {
                    if self.is_running(function) {
                        self.stop_function(function);
                        if let Some(button) = self.vc.button_mut(id) {
                            button.state = ButtonState::Inactive;
                        }
                    } else {
                        self.start_function(function);
                        if let Some(button) = self.vc.button_mut(id) {
                            button.state = ButtonState::Active;
                        }
                    }
                }
            }
            ButtonAction::Flash => {
                if let Some(function) = function {
                    self.start_flash(function, flash_overrides, flash_force_ltp);
                    if let Some(button) = self.vc.button_mut(id) {
                        button.state = ButtonState::Active;
                    }
                }
            }
            // Blackout/StopAll: fatia 2b (spec §3.1/§6).
            ButtonAction::Blackout | ButtonAction::StopAll => {}
        }
        self.sync_button_states();
    }

    /// `widget.release` — desliga o Flash (`unFlash`).
    pub fn vc_release(&mut self, id: u32) {
        let Some((action, function)) = self
            .vc
            .button(id)
            .map(|button| (button.action, button.function))
        else {
            return;
        };
        if action == ButtonAction::Flash {
            if let Some(function) = function {
                self.stop_flash(function);
                if let Some(button) = self.vc.button_mut(id) {
                    button.state = ButtonState::Inactive;
                }
            }
        }
        self.sync_button_states();
    }

    // ── SpeedDial (spec f11 §4/V5) ──────────────────────────────────────────

    /// `widget.set_value {ms}`: gira o dial aplicando o `Factor` corrente.
    pub fn vc_speeddial_set_value(&mut self, id: u32, ms: u32) {
        if let Some(dial) = self.vc.speed_dial_mut(id) {
            dial.value = ms;
        }
        self.apply_speed_dial(id);
    }

    /// `widget.preset {preset_id}`: preset relativo muda o `Factor`; preset
    /// fixo seta o valor absoluto do dial.
    pub fn vc_speeddial_preset(&mut self, id: u32, preset_id: u32) {
        let preset = self
            .vc
            .speed_dial(id)
            .and_then(|dial| dial.presets.iter().find(|preset| preset.id == preset_id).copied());
        let Some(preset) = preset else {
            return;
        };
        if let Some(dial) = self.vc.speed_dial_mut(id) {
            if preset.factor != 0 {
                dial.factor = preset.factor;
            } else {
                dial.value = preset.value;
            }
        }
        self.apply_speed_dial(id);
    }

    /// `tap()` do dial: em cenas é no-op (`Function::tap` base).
    pub fn vc_speeddial_tap(&mut self, _id: u32) {}

    fn apply_speed_dial(&mut self, id: u32) {
        let Some(dial) = self.vc.speed_dial(id) else {
            return;
        };
        let ms = dial.factored_value();
        let functions = dial.functions.clone();
        for entry in functions {
            let fade_in = scale_speed(ms, entry.fade_in);
            let fade_out = scale_speed(ms, entry.fade_out);
            let duration = scale_speed(ms, entry.duration);
            if let Some(template) = self.scene_defs.get_mut(&entry.function) {
                if let Some(value) = fade_in {
                    template.fade_in = value;
                }
                if let Some(value) = fade_out {
                    template.fade_out = value;
                }
                if let Some(value) = duration {
                    template.duration = value;
                }
            }
            if let Some((_, scene)) = self
                .running
                .iter_mut()
                .find(|(running_id, _)| *running_id == entry.function)
            {
                if let Some(value) = fade_in {
                    scene.fade_in = value;
                }
                if let Some(value) = fade_out {
                    scene.fade_out = value;
                }
                if let Some(value) = duration {
                    scene.duration = value;
                }
            }
        }
    }

    /// Template da função (leitura — protocolo e testes).
    pub fn scene_template(&self, id: u32) -> Option<&Scene> {
        self.scene_defs.get(&id)
    }

    // ── GM / blackout / páginas / panic (spec f11 §5/§6/V6) ────────────────

    pub fn set_grandmaster(&mut self, value: u8) {
        for universe in self.doc.universes_mut() {
            let mut grandmaster = universe.grandmaster();
            grandmaster.value = value;
            universe.set_grandmaster(grandmaster);
        }
    }

    pub fn set_grandmaster_modes(
        &mut self,
        channel_mode: crate::universe::GmChannelMode,
        value_mode: crate::universe::GmValueMode,
    ) {
        for universe in self.doc.universes_mut() {
            let mut grandmaster = universe.grandmaster();
            grandmaster.channel_mode = channel_mode;
            grandmaster.value_mode = value_mode;
            universe.set_grandmaster(grandmaster);
        }
    }

    /// `setBlackout` (spec f11 §6): o engine segue calculando; o que muda é o
    /// buffer enviado (HTP → 0, LTP → último valor).
    pub fn set_blackout(&mut self, on: bool) {
        self.blackout = on;
    }

    pub fn output_for(&self, universe: usize) -> &[u8] {
        if self.blackout {
            self.doc.universes()[universe].blackout_output()
        } else {
            self.doc.universes()[universe].output()
        }
    }

    /// `fadeAndStopAll` (spec f11 §6): fade do timeout nos faders de função e o
    /// stop — o `handleFadersEnd` de cada cena re-escreve o fade (quirk do fork).
    pub fn fade_and_stop_all(&mut self, timeout_ms: u32) {
        for universe in self.doc.universes_mut() {
            universe.fade_out_function_faders(timeout_ms);
        }
        self.stop_all();
    }

    /// `frame.set_page`: não para funções nem desliga DMX (spec f11 §1.4/V6c).
    pub fn vc_set_page(&mut self, id: u32, page: u32) {
        if let Some(frame) = self.vc.frame_mut(id) {
            frame.current_page = page.min(frame.pages.saturating_sub(1));
        }
    }
}

/// `ms × (multipliers[i] / 1000)` truncado (índice 0 = não controla).
fn scale_speed(ms: u32, index: u8) -> Option<u32> {
    let multiplier = *crate::vc::SPEED_MULTIPLIERS.get(index as usize)?;
    if index == 0 {
        return None;
    }
    Some((ms as f64 * (multiplier as f64 / 1000.0)) as u32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixture_def::FixtureDef;
    use crate::vc::ButtonState;

    const MINILED: &str = include_str!("../testdata/Generic-MiniLED.qxf");
    const FIXTURE: &str = "<Fixture><Manufacturer>Generic</Manufacturer><Model>MiniLED</Model><Mode>6ch</Mode><ID>0</ID><Name>F</Name><Universe>0</Universe><Address>0</Address><Channels>6</Channels></Fixture>";

    fn defs() -> FixtureDefCache {
        let def = FixtureDef::load(MINILED).unwrap();
        let mut cache = FixtureDefCache::new();
        cache.insert(("Generic".to_string(), "MiniLED".to_string()), def);
        cache
    }

    fn make_timer(functions: &str, vc: &str) -> MasterTimer {
        let xml = format!(
            "<?xml version=\"1.0\"?>\n<!DOCTYPE Workspace>\n<Workspace xmlns=\"x\"><Engine><InputOutputMap><Universe Name=\"U1\" ID=\"0\"/></InputOutputMap>{FIXTURE}{functions}</Engine><VirtualConsole>{vc}</VirtualConsole></Workspace>"
        );
        let workspace = Workspace::load(&xml).unwrap();
        MasterTimer::new(&workspace, &defs())
    }

    fn channel(timer: &MasterTimer, address: usize) -> u8 {
        timer.doc.universes()[0].pre_gm_value(address)
    }

    /// V4: Toggle liga/desliga a cena (start drena no mesmo tick).
    #[test]
    fn v4_toggle_button_starts_and_stops_scene() {
        let mut timer = make_timer(
            "<Function ID=\"0\" Type=\"Scene\" Name=\"S\"><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"0\"/><FixtureVal ID=\"0\">5,200</FixtureVal></Function>",
            "<Frame><Button ID=\"20\" Caption=\"B\"><Function ID=\"0\"/><Action Override=\"0\" ForceLTP=\"0\">Toggle</Action></Button></Frame>",
        );
        assert!(!timer.is_running(0));
        timer.vc_press(20);
        assert!(timer.is_running(0));
        timer.tick(20);
        assert_eq!(channel(&timer, 5), 200); // canal 5 = White (Intensity/HTP)

        timer.vc_press(20);
        assert!(!timer.is_running(0));
        timer.tick(20);
        assert_eq!(channel(&timer, 5), 0); // fade-out de 1 tick (fadeOut 0 → 20 ms)
    }

    /// V1: Level com Low/High, clamp e salto imediato (fade 0).
    #[test]
    fn v1_level_slider_clamps_and_writes() {
        let mut timer = make_timer(
            "",
            "<Slider ID=\"30\" Caption=\"L\"><SliderMode>Level</SliderMode><Level LowLimit=\"32\" HighLimit=\"224\" Value=\"0\"><Channel Fixture=\"0\"/></Level></Slider>",
        );
        timer.vc_set_slider_value(30, 128);
        timer.tick(20);
        assert_eq!(channel(&timer, 0), 128); // canal 0 = Dimmer

        timer.vc_set_slider_value(30, 10);
        timer.tick(20);
        assert_eq!(channel(&timer, 0), 32);

        timer.vc_set_slider_value(30, 250);
        timer.tick(20);
        assert_eq!(channel(&timer, 0), 224);

        // Canal LTP ganha AutoRemove: escreve uma vez e solta (canal 1 = Strobe).
        let mut timer = make_timer(
            "",
            "<Slider ID=\"31\" Caption=\"S\"><SliderMode>Level</SliderMode><Level LowLimit=\"0\" HighLimit=\"255\"><Channel Fixture=\"0\" Channel=\"1\"/></Level></Slider>",
        );
        timer.vc_set_slider_value(31, 90);
        timer.tick(20);
        assert_eq!(channel(&timer, 1), 90); // LTP persiste entre ticks
        timer.tick(20);
        assert_eq!(channel(&timer, 1), 90);
    }

    /// V2: Playback dirige intensidade (51 → 40) e stop com fade de 1 tick.
    #[test]
    fn v2_playback_slider_drives_scene_intensity() {
        let mut timer = make_timer(
            "<Function ID=\"3\" Type=\"Scene\" Name=\"S\"><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"0\"/><FixtureVal ID=\"0\">0,200</FixtureVal></Function>",
            "<Slider ID=\"31\" Caption=\"P\"><SliderMode>Playback</SliderMode><Playback><Function ID=\"3\"/></Playback></Slider>",
        );
        timer.vc_set_slider_value(31, 51);
        timer.tick(20);
        assert!(timer.is_running(3));
        assert_eq!(channel(&timer, 0), 40); // trunc(200 × 51/255) no morph do CrossFade

        timer.vc_set_slider_value(31, 0);
        timer.tick(20);
        assert_eq!(channel(&timer, 0), 0);
        assert!(!timer.is_running(3));
    }

    /// V7: slider GlobalTransition alimenta o Doc; a cena usa o tempo global.
    #[test]
    fn v7_global_transition_overrides_fade_in() {
        let mut timer = make_timer(
            "<Function ID=\"0\" Type=\"Scene\" Name=\"S\"><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"0\"/><FixtureVal ID=\"0\">0,255</FixtureVal></Function>",
            "<Slider ID=\"40\" Caption=\"G\"><SliderMode>GlobalTransition</SliderMode></Slider><Frame><Button ID=\"20\"><Function ID=\"0\"/><Action>Toggle</Action></Button></Frame>",
        );
        timer.vc_set_slider_value(40, 51);
        assert_eq!(timer.doc.global_transition_time(), 1000); // 51 × 5000/255

        timer.vc_press(20);
        for _ in 0..25 {
            timer.tick(20);
        }
        assert_eq!(channel(&timer, 0), 127); // trunc(255 × 500/1000)
        for _ in 25..50 {
            timer.tick(20);
        }
        assert_eq!(channel(&timer, 0), 255);
    }

    /// V3: flash de cena — `Flashing` vence o LTP; HTP exige `ForceLTP`.
    #[test]
    fn v3_scene_flash_beats_ltp_and_respects_htp() {
        // Cena A: HTP (canal 0 = Dimmer) e LTP (canal 1 = Strobe) em 200.
        // Cena B: os mesmos canais em 100.
        let functions = "<Function ID=\"0\" Type=\"Scene\" Name=\"A\"><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"0\"/><FixtureVal ID=\"0\">0,200,1,200</FixtureVal></Function><Function ID=\"1\" Type=\"Scene\" Name=\"B\"><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"0\"/><FixtureVal ID=\"0\">0,100,1,100</FixtureVal></Function>";
        let mut timer = make_timer(
            functions,
            "<Frame><Button ID=\"20\"><Function ID=\"0\"/><Action Override=\"0\">Toggle</Action></Button><Button ID=\"21\"><Function ID=\"1\"/><Action Override=\"1\" ForceLTP=\"0\">Flash</Action></Button></Frame>",
        );
        timer.vc_press(20);
        timer.tick(20);
        assert_eq!(channel(&timer, 0), 200);
        assert_eq!(channel(&timer, 1), 200);

        timer.vc_press(21); // flash de B, com Override (prioridade Flashing)
        timer.tick(20);
        assert_eq!(channel(&timer, 1), 100); // LTP: o flash vence
        assert_eq!(channel(&timer, 0), 200); // HTP: 100 < 200 ⇒ descartado

        timer.vc_release(21); // unFlash: fade de 20 ms solta o LTP
        timer.tick(20);
        assert_eq!(channel(&timer, 1), 0); // o fader de flash zera no LTP
        timer.tick(20);
        assert_eq!(channel(&timer, 1), 200); // A volta a mandar
        assert_eq!(channel(&timer, 0), 200);

        // ForceLTP fura o HTP.
        let mut timer = make_timer(
            functions,
            "<Frame><Button ID=\"20\"><Function ID=\"0\"/><Action Override=\"0\">Toggle</Action></Button><Button ID=\"22\"><Function ID=\"1\"/><Action Override=\"1\" ForceLTP=\"1\">Flash</Action></Button></Frame>",
        );
        timer.vc_press(20);
        timer.tick(20);
        timer.vc_press(22);
        timer.tick(20);
        assert_eq!(channel(&timer, 0), 100); // ForceLTP vence o HTP
    }

    /// Estados 0/127/255 do botão (spec §3.3).
    #[test]
    fn button_states_follow_toggle_and_monitoring() {
        let mut timer = make_timer(
            "<Function ID=\"0\" Type=\"Scene\" Name=\"S\"><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"0\"/><FixtureVal ID=\"0\">5,200</FixtureVal></Function>",
            "<Frame><Button ID=\"20\"><Function ID=\"0\"/><Action>Toggle</Action></Button></Frame>",
        );
        let state = |timer: &MasterTimer| timer.vc.button(20).unwrap().state;
        assert_eq!(state(&timer), ButtonState::Inactive);

        timer.vc_press(20);
        timer.tick(20);
        assert_eq!(state(&timer), ButtonState::Active);

        timer.vc_press(20);
        timer.tick(20);
        assert_eq!(state(&timer), ButtonState::Inactive);

        timer.start_function(0); // iniciada por outro caminho
        timer.tick(20);
        assert_eq!(state(&timer), ButtonState::Monitoring);
    }

    /// Botão sem função (`UINT_MAX`) e Submaster são inertes.
    #[test]
    fn buttons_without_function_and_submaster_are_inert() {
        let mut timer = make_timer(
            "",
            "<Frame><Button ID=\"25\" Caption=\"X\"><Function ID=\"4294967295\"/><Action>Toggle</Action></Button><Slider ID=\"41\"><SliderMode>Submaster</SliderMode></Slider></Frame>",
        );
        timer.vc_press(25);
        timer.vc_set_slider_value(41, 200);
        timer.tick(20);
        assert!(!timer.is_running(0));
        for address in 0..6 {
            assert_eq!(channel(&timer, address), 0); // defaults do registro, nada escrito
        }
    }

    /// V5: SpeedDial com `Factor` do corpus — o Factor multiplica o **tempo**
    /// (decisão do Eric): 818 × 2 = 1636 ms por passo.
    #[test]
    fn v5_speed_dial_factor_scales_time() {
        let mut timer = make_timer(
            "<Function ID=\"4\" Type=\"Scene\" Name=\"M\"><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"0\"/><FixtureVal ID=\"0\">0,255</FixtureVal></Function>",
            "<SpeedDial ID=\"9\" Caption=\"D\"><Time>818</Time><Function ID=\"4\" FadeIn=\"0\" FadeOut=\"0\" Duration=\"6\"/><Preset ID=\"1\" Factor=\"2\"><Value>0</Value></Preset><Preset ID=\"2\" Factor=\"-2\"><Value>0</Value></Preset><Preset ID=\"3\"><Value>1000</Value></Preset></SpeedDial><Frame><Button ID=\"20\"><Function ID=\"4\"/><Action>Toggle</Action></Button></Frame>",
        );
        // Preset 2x: 818 × 2 = 1636 (Duration="6" = One → ×1000/1000)
        timer.vc_speeddial_preset(9, 1);
        assert_eq!(timer.vc.speed_dial(9).unwrap().factored_value(), 1636);
        assert_eq!(timer.scene_template(4).unwrap().duration, 1636);
        assert_eq!(timer.scene_template(4).unwrap().fade_in, 0); // FadeIn="0" = não controla

        // Preset 1/2x: 818 / 2 = 409
        timer.vc_speeddial_preset(9, 2);
        assert_eq!(timer.scene_template(4).unwrap().duration, 409);

        // Girar o dial para 1000 com Factor=2 → 2000
        timer.vc_speeddial_preset(9, 1);
        timer.vc_speeddial_set_value(9, 1000);
        assert_eq!(timer.scene_template(4).unwrap().duration, 2000);

        // Preset fixo (factor 0) seta o valor absoluto
        timer.vc_speeddial_preset(9, 3);
        assert_eq!(timer.vc.speed_dial(9).unwrap().factored_value(), 2000); // 1000 × factor 2 corrente

        // A cena continua rodando com o SpeedDial ativo (duration não afeta cena)
        timer.vc_press(20);
        for _ in 0..5 {
            timer.tick(20);
        }
        assert_eq!(channel(&timer, 0), 255);
    }

    /// V6a: blackout troca o buffer (HTP → 0, LTP → último valor).
    #[test]
    fn v6a_blackout_swaps_output_buffer() {
        let mut timer = make_timer(
            "<Function ID=\"0\" Type=\"Scene\" Name=\"A\"><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"0\"/><FixtureVal ID=\"0\">0,200,1,200</FixtureVal></Function>",
            "<Frame><Button ID=\"20\"><Function ID=\"0\"/><Action>Toggle</Action></Button></Frame>",
        );
        timer.vc_press(20);
        timer.tick(20);
        assert_eq!(timer.output_for(0)[0], 200);
        assert_eq!(timer.output_for(0)[1], 200);

        timer.set_blackout(true);
        assert_eq!(timer.output_for(0)[0], 0); // HTP → 0
        assert_eq!(timer.output_for(0)[1], 200); // LTP → último valor
        timer.set_blackout(false);
        assert_eq!(timer.output_for(0)[0], 200);
    }

    /// V6b: GM reducedor (half-up) e o modo Limit.
    #[test]
    fn v6b_grand_master_reduce_and_limit() {
        use crate::universe::{GmChannelMode, GmValueMode};

        let mut timer = make_timer(
            "<Function ID=\"0\" Type=\"Scene\" Name=\"A\"><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"0\"/><FixtureVal ID=\"0\">0,200,1,100</FixtureVal></Function>",
            "<Frame><Button ID=\"20\"><Function ID=\"0\"/><Action>Toggle</Action></Button></Frame>",
        );
        timer.vc_press(20);
        timer.tick(20);
        assert_eq!(timer.doc.universes()[0].post_gm_value(0), 200);

        timer.set_grandmaster(128);
        assert_eq!(timer.doc.universes()[0].post_gm_value(0), 100); // floor(200×0,50196)
        assert_eq!(timer.doc.universes()[0].post_gm_value(1), 100); // shutter intocado

        timer.set_grandmaster_modes(GmChannelMode::AllChannels, GmValueMode::Reduce);
        assert_eq!(timer.doc.universes()[0].post_gm_value(1), 50);

        timer.set_grandmaster_modes(GmChannelMode::Intensity, GmValueMode::Limit);
        assert_eq!(timer.doc.universes()[0].post_gm_value(0), 128); // min(200, 128)
    }

    /// V6c + panic: página não para função; fade-and-stop-all com o quirk do postRun.
    #[test]
    fn v6c_pages_and_fade_and_stop_all() {
        let mut timer = make_timer(
            "<Function ID=\"0\" Type=\"Scene\" Name=\"A\"><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"0\"/><FixtureVal ID=\"0\">0,200</FixtureVal></Function>",
            "<Frame ID=\"1\"><Multipage PagesNum=\"2\" CurrentPage=\"0\" PagesLoop=\"true\"/><Button ID=\"20\"><Function ID=\"0\"/><Action>Toggle</Action></Button></Frame>",
        );
        timer.vc_press(20);
        timer.tick(20);
        assert_eq!(channel(&timer, 0), 200);

        timer.vc_set_page(1, 1); // troca de página: nada para
        assert_eq!(timer.vc.frame(1).unwrap().current_page, 1);
        timer.tick(20);
        assert_eq!(channel(&timer, 0), 200); // função continua e o DMX segue
        assert!(timer.is_running(0));

        timer.fade_and_stop_all(30000); // o postRun re-escreve o fade (quirk): 0 em 1 tick
        timer.tick(20);
        assert_eq!(channel(&timer, 0), 0);
        assert!(!timer.is_running(0));
    }
}
