//! Orquestração do tick (v1): as funções (cenas) rodando pelos caminhos do
//! `MasterTimer` do fork — a fila de start é drenada no mesmo tick (`write`
//! imediato) e o stop cai no `postRun`/fade-out antes do tick de universo
//! seguinte — mais as DMXSources (sliders Level/Playback) e os universos.
//! Spec: `notes/f11-semantica-vc.md` §2–§4; ordem do tick: f04 §6.

use std::collections::HashMap;

use crate::doc::{Doc, FixtureDefCache};
use crate::scene::Scene;
use crate::vc::{ButtonAction, SliderMode, VirtualConsole, write_level};
use crate::workspace::{FunctionKind, Workspace};

pub struct MasterTimer {
    pub doc: Doc,
    pub vc: VirtualConsole,
    /// Templates por id de função (o `Doc` do fork persiste os objetos; nós
    /// clonamos por run e mantemos a intensidade ajustada no template).
    scene_defs: HashMap<u32, Scene>,
    /// Cenas rodando, na ordem de entrada (a "lista de funções" do MasterTimer).
    running: Vec<(u32, Scene)>,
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
        }
    }

    pub fn is_running(&self, id: u32) -> bool {
        self.running.iter().any(|(running_id, _)| *running_id == id)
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

    /// Um frame: fontes (Playback → Level, na ordem dos sliders) → universos.
    /// Devolve `hasChanged` agregado dos universos.
    pub fn tick(&mut self, elapsed_ms: u32) -> bool {
        self.run_sources();
        let mut changed = false;
        for universe in self.doc.universes_mut() {
            changed |= universe.process_faders(elapsed_ms);
        }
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
        if let Some((_, scene)) = self.running.iter_mut().find(|(running_id, _)| *running_id == id) {
            scene.set_intensity(&mut self.doc, intensity);
        }
        if let Some(template) = self.scene_defs.get_mut(&id) {
            template.intensity = intensity;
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

    /// `widget.press`: Toggle já; Flash/Blackout/StopAll nas próximas fatias.
    pub fn vc_press(&mut self, id: u32) {
        let Some((action, function)) = self.vc.button(id).map(|button| (button.action, button.function))
        else {
            return;
        };
        match action {
            ButtonAction::Toggle => {
                if let Some(function) = function {
                    if self.is_running(function) {
                        self.stop_function(function);
                    } else {
                        self.start_function(function);
                    }
                }
            }
            // Flash/Blackout/StopAll: fatia 2 (spec §3/§6).
            ButtonAction::Flash | ButtonAction::Blackout | ButtonAction::StopAll => {}
        }
    }

    /// `widget.release` (Flash desliga no release — fatia 2).
    pub fn vc_release(&mut self, _id: u32) {}
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixture_def::FixtureDef;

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
}
