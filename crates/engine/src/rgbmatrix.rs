//! RGBMatrix — o motor de matrizes RGB (porte de `rgbmatrix.cpp`; spec
//! `notes/f13b-semantica-rgbmatrix.md`): fase contínua a 50 Hz com
//! `SpeedMultiplier`, `roundCheck` depois do render, cores do `RGBMatrixStep`,
//! `updateMapChannels` por `ControlMode` e o fader com o blend da função.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::channel_preset::{Colour, Group};
use crate::chaser::Tempo;
use crate::doc::{Doc, RuntimeFixture};
use crate::fadechannel;
use crate::genericfader::FaderPriority;
use crate::lua_script::LuaScript;
use crate::universe::{BlendMode, UNIVERSE_SIZE};
use crate::xml::Element;

/// `MasterTimer::tick()` nominal — a fase usa **este** valor, não o elapsedMs medido.
pub const TICK_MS: u32 = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlMode {
    Rgb,
    White,
    Amber,
    Uv,
    Dimmer,
    Shutter,
}

/// `Random` cai no ramo do `Loop` no fork (quirk) — o parse já mapeia.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunOrder {
    Loop,
    PingPong,
    SingleShot,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Rgb {
    r: u8,
    g: u8,
    b: u8,
}

/// `Qt::red` do ctor do fork (`rgbmatrix.cpp:88-89`).
const DEFAULT_START: Rgb = Rgb { r: 255, g: 0, b: 0 };

impl Rgb {
    fn from_argb(value: u32) -> Self {
        Self {
            r: ((value >> 16) & 0xFF) as u8,
            g: ((value >> 8) & 0xFF) as u8,
            b: (value & 0xFF) as u8,
        }
    }

    fn packed(&self) -> i64 {
        ((self.r as i64) << 16) | ((self.g as i64) << 8) | self.b as i64
    }
}

/// Cache de scripts por **nome declarado** (spec 05-luajit §1.1): sistema
/// primeiro, usuário depois (o de usuário ganha).
#[derive(Debug, Clone, Default)]
pub struct ScriptCache {
    scripts: HashMap<String, PathBuf>,
}

impl ScriptCache {
    pub fn load_dirs(dirs: &[PathBuf]) -> Self {
        let mut scripts = HashMap::new();
        for dir in dirs {
            let Ok(entries) = std::fs::read_dir(dir) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|ext| ext.to_str()) != Some("lua") {
                    continue;
                }
                if let Some(name) = declared_name(&path) {
                    scripts.insert(name, path);
                }
            }
        }
        Self { scripts }
    }

    pub fn get(&self, name: &str) -> Option<&PathBuf> {
        self.scripts.get(name)
    }

    pub fn load(&self, name: &str) -> Option<LuaScript> {
        LuaScript::load(self.scripts.get(name)?)
    }

    /// Defaults das propriedades declaradas pelo script (para criar a matriz
    /// já com os controles visíveis no editor).
    pub fn declared_properties(&self, name: &str) -> Vec<(String, String)> {
        self.load(name)
            .map(|script| script.declared_properties())
            .unwrap_or_default()
    }

    /// Nomes declarados dos scripts disponíveis (wizard de cenas), ordenados.
    pub fn names(&self) -> Vec<String> {
        let mut names: Vec<String> = self.scripts.keys().cloned().collect();
        names.sort();
        names
    }
}

/// Extrai `name = "..."` de uma linha própria do script (leitura textual, como o fork).
fn declared_name(path: &Path) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    for line in text.lines() {
        let mut tokens = line.split('=');
        if tokens.next()?.trim() == "name" {
            let value = tokens.next()?.trim();
            let value = value.trim_end_matches(';').trim();
            return Some(value.trim_matches('"').to_string());
        }
    }
    None
}

/// Propriedade efetiva da matriz + descritor do script (tipo/valores).
#[derive(Debug, Clone, PartialEq)]
pub struct PropertySpec {
    pub name: String,
    pub value: String,
    /// `range`, `list`, `float`, `string`; vazio = script antigo sem descritor.
    pub kind: String,
    pub values: Vec<String>,
}

pub struct RgbMatrix {
    pub id: u32,
    pub name: String,
    pub fade_in: u32,
    pub fade_out: u32,
    /// Duração do passo (ms no `Time`; milésimos de batida no `Beats`).
    pub duration: u32,
    pub tempo: Tempo,
    pub speed_multiplier: f64,
    pub blend_mode: BlendMode,
    pub control_mode: ControlMode,
    pub fixture_group: u32,
    pub backward: bool,
    pub run_order: RunOrder,
    pub intensity: f64,
    pub paused: bool,

    script_path: Option<PathBuf>,
    script: Option<LuaScript>,
    properties: Vec<(String, String)>,
    colors: [Option<Rgb>; 5],
    delta: (i32, i32, i32),
    step_color: Rgb,

    // Estado do motor.
    steps_count: i32,
    phase: f64,
    step_index: i32,
    elapsed: u32,
    time_total: u32,
    map: Vec<Vec<u32>>,
    faders: Vec<(usize, u64)>,
    flashing: bool,
    flash_overrides: bool,
    flash_force_ltp: bool,
}

/// O `clone()` do fork recria a VM e reaplica as propriedades (05-luajit §1.1).
impl Clone for RgbMatrix {
    fn clone(&self) -> Self {
        let script = self
            .script_path
            .as_ref()
            .and_then(|path| LuaScript::load(path));
        if let Some(script) = &script {
            for (name, value) in &self.properties {
                script.set_property(name, value);
            }
        }
        Self {
            id: self.id,
            name: self.name.clone(),
            fade_in: self.fade_in,
            fade_out: self.fade_out,
            duration: self.duration,
            tempo: self.tempo,
            speed_multiplier: self.speed_multiplier,
            blend_mode: self.blend_mode,
            control_mode: self.control_mode,
            fixture_group: self.fixture_group,
            backward: self.backward,
            run_order: self.run_order,
            intensity: self.intensity,
            paused: false,
            script_path: self.script_path.clone(),
            script,
            properties: self.properties.clone(),
            colors: self.colors,
            delta: self.delta,
            step_color: self.step_color,
            steps_count: self.steps_count,
            phase: 0.0,
            step_index: 0,
            elapsed: 0,
            time_total: 0,
            map: Vec::new(),
            faders: Vec::new(),
            flashing: false,
            flash_overrides: false,
            flash_force_ltp: false,
        }
    }
}

impl RgbMatrix {
    pub fn from_element(element: &Element, scripts: &ScriptCache) -> Option<Self> {
        let id = element.attr("ID").and_then(|value| value.parse().ok())?;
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
        let tempo = match element
            .child("Tempo")
            .map(|tempo| tempo.text().trim().to_string())
            .as_deref()
        {
            Some("Beats") => Tempo::Beats,
            _ => Tempo::Time,
        };
        let backward = element
            .child("Direction")
            .map(|direction| direction.text().trim() == "Backward")
            .unwrap_or(false);
        let run_order = match element
            .child("RunOrder")
            .map(|order| order.text().trim().to_string())
            .as_deref()
        {
            Some("PingPong") => RunOrder::PingPong,
            Some("SingleShot") => RunOrder::SingleShot,
            _ => RunOrder::Loop, // Loop e Random (quirk do fork)
        };
        let script_name = element.child("Algorithm").and_then(|algorithm| {
            if algorithm.attr("Type") == Some("RGBLua") {
                Some(algorithm.text().trim().to_string())
            } else {
                None
            }
        });
        let script_path = script_name
            .as_deref()
            .and_then(|name| scripts.get(name))
            .cloned();
        let script = script_path.as_ref().and_then(|path| LuaScript::load(path));
        let speed_multiplier = element
            .child("SpeedMultiplier")
            .map(|multiplier| multiplier.text().trim().parse().unwrap_or(1.0))
            .unwrap_or(1.0);
        let blend_mode = match element.attr("BlendMode") {
            Some("Mask") => BlendMode::Mask,
            Some("Additive") => BlendMode::Additive,
            Some("Subtractive") => BlendMode::Subtractive,
            _ => BlendMode::Normal,
        };
        let control_mode = match element
            .child("ControlMode")
            .map(|mode| mode.text().trim().to_string())
            .as_deref()
        {
            Some("White") => ControlMode::White,
            Some("Amber") => ControlMode::Amber,
            Some("UV") => ControlMode::Uv,
            Some("Dimmer") => ControlMode::Dimmer,
            Some("Shutter") => ControlMode::Shutter,
            _ => ControlMode::Rgb,
        };
        let fixture_group = element
            .child("FixtureGroup")
            .map(|group| group.text().trim().parse().unwrap_or(0))
            .unwrap_or(0);

        let mut colors: [Option<Rgb>; 5] = [None; 5];
        colors[0] = Some(DEFAULT_START);
        for color in element.children_named("Color") {
            let index = color
                .attr("Index")
                .and_then(|value| value.parse::<usize>().ok())
                .unwrap_or(0);
            if index < 5 {
                if let Ok(value) = color.text().trim().parse::<u32>() {
                    colors[index] = Some(Rgb::from_argb(value));
                }
            }
        }

        let mut properties: Vec<(String, String)> = element
            .children_named("Property")
            .filter_map(|property| {
                Some((
                    property.attr("Name")?.to_string(),
                    property.attr("Value").unwrap_or_default().to_string(),
                ))
            })
            .collect();
        // Scripts declaram os modos (orientação/direção/…) em `properties`;
        // matrizes antigas sem `<Property>` ainda mostram os defaults no editor.
        if let Some(script) = &script {
            for (name, value) in script.declared_properties() {
                if !properties.iter().any(|(existing, _)| existing == &name) {
                    properties.push((name, value));
                }
            }
        }
        if let Some(script) = &script {
            for (name, value) in &properties {
                script.set_property(name, value);
            }
        }

        Some(Self {
            id,
            name: element.attr("Name").unwrap_or_default().to_string(),
            fade_in,
            fade_out,
            duration,
            tempo,
            speed_multiplier,
            blend_mode,
            control_mode,
            fixture_group,
            backward,
            run_order,
            intensity: 1.0,
            paused: false,
            script_path,
            script,
            properties,
            colors,
            delta: (0, 0, 0),
            step_color: DEFAULT_START,
            steps_count: 0,
            phase: 0.0,
            step_index: 0,
            elapsed: 0,
            time_total: 0,
            map: Vec::new(),
            faders: Vec::new(),
            flashing: false,
            flash_overrides: false,
            flash_force_ltp: false,
        })
    }

    // ── Acessores (testes/protocolo) ────────────────────────────────────────

    pub fn steps_count(&self) -> i32 {
        self.steps_count
    }

    pub fn phase(&self) -> f64 {
        self.phase
    }

    pub fn step_index(&self) -> i32 {
        self.step_index
    }

    /// Duração efetiva do passo. No `Beats` a `duration` é em milésimos de
    /// batida e vira ms com `60000/BPM` (BPM 0 cai em 120, como o busk).
    pub fn effective_duration(&self, beat_ms: u32) -> u32 {
        if self.tempo == Tempo::Beats {
            let beat_ms = if beat_ms == 0 { 500 } else { beat_ms };
            ((u64::from(self.duration) * u64::from(beat_ms)) / 1000) as u32
        } else {
            self.duration
        }
    }

    fn start_color(&self) -> Rgb {
        self.colors[0].unwrap_or(DEFAULT_START)
    }

    /// Cores em ARGB por índice (0..=4); `None` = inválida (default do Qt).
    pub fn color_argb(&self, index: usize) -> Option<u32> {
        self.colors.get(index)?.map(|color| {
            ((color.r as u32) << 16) | ((color.g as u32) << 8) | color.b as u32 | 0xFF00_0000
        })
    }

    pub fn properties(&self) -> &[(String, String)] {
        &self.properties
    }

    /// Propriedade efetiva (salva ou default) + descritor do script, para a UI
    /// renderizar dropdown (`list`) ou campo numérico (`range`/`float`).
    pub fn property_specs(&self) -> Vec<PropertySpec> {
        let descriptors = self
            .script
            .as_ref()
            .map(LuaScript::property_descriptors)
            .unwrap_or_default();
        self.properties
            .iter()
            .map(|(name, value)| {
                let descriptor = descriptors.iter().find(|entry| &entry.name == name);
                PropertySpec {
                    name: name.clone(),
                    value: value.clone(),
                    kind: descriptor.map(|entry| entry.kind.clone()).unwrap_or_default(),
                    values: descriptor
                        .map(|entry| entry.values.clone())
                        .unwrap_or_default(),
                }
            })
            .collect()
    }

    pub fn script_name(&self) -> Option<&str> {
        self.script.as_ref().map(|script| script.name())
    }

    /// `previewMap` (`rgbmatrix.cpp:331-359`): renderiza numa fase, reusando o
    /// script — o editor vê o passo atual sem mexer em fader nenhum. A cor é a
    /// do passo (`color_for_step`), como o `initializeDirection` do editor.
    pub fn preview_map(
        &mut self,
        size: (u32, u32),
        phase: f64,
        step: i32,
        map: &mut Vec<Vec<u32>>,
    ) {
        self.calculate_color_delta();
        let color = self.color_for_step(step).unwrap_or(self.step_color);
        let Some(script) = &mut self.script else {
            return;
        };
        script.set_step_float(phase);
        script.rgb_map(size.0 as usize, size.1 as usize, color.packed(), map);
    }

    /// Edição ao vivo (issue 01): copia do template os campos editáveis para um
    /// run em curso **sem** resetar o motor (`phase`/`step_index`/`elapsed`/
    /// `time_total` ficam como estão). Reaplica as propriedades no script da
    /// instância e recalcula cor do passo/delta, como o start faz.
    pub fn apply_edits_from(&mut self, template: &RgbMatrix, group_size: Option<(u32, u32)>) {
        self.fade_in = template.fade_in;
        self.fade_out = template.fade_out;
        self.duration = template.duration;
        self.tempo = template.tempo;
        self.run_order = template.run_order;
        self.backward = template.backward;
        self.blend_mode = template.blend_mode;
        self.control_mode = template.control_mode;
        self.colors = template.colors;
        self.properties = template.properties.clone();
        if let Some(script) = &self.script {
            for (name, value) in &self.properties {
                script.set_property(name, value);
            }
        }
        self.calculate_color_delta();
        if let Some((width, height)) = group_size {
            self.refresh_steps_count(width, height);
        }
        self.update_step_color();
    }

    /// `algorithmStepsCount` (spec §3): `rgbMapStepCount(tamanho do grupo)`.
    pub fn refresh_steps_count(&mut self, width: u32, height: u32) {
        self.steps_count = match &self.script {
            Some(script) => script.rgb_map_step_count(width as i64, height as i64),
            None => 0,
        };
    }

    // ── Cores (spec §2) ─────────────────────────────────────────────────────

    fn calculate_color_delta(&mut self) {
        self.delta = (0, 0, 0);
        let accept_colors = self.script.is_some(); // scripts: acceptColors() = 2
        if let (Some(end), true) = (self.colors[1], accept_colors) {
            let start = self.start_color();
            self.delta = (
                end.r as i32 - start.r as i32,
                end.g as i32 - start.g as i32,
                end.b as i32 - start.b as i32,
            );
        }
    }

    /// `updateStepColor` (spec §2.3): divisão **inteira** (trunca para zero) + clamp.
    /// `stepsCount <= 0` mantém a cor anterior.
    fn color_for_step(&self, index: i32) -> Option<Rgb> {
        if self.steps_count <= 0 {
            return None;
        }
        let start = self.start_color();
        if self.steps_count == 1 {
            return Some(start);
        }
        let divisor = self.steps_count - 1;
        let index = index.clamp(0, divisor);
        Some(Rgb {
            r: (start.r as i32 + self.delta.0 * index / divisor).clamp(0, 255) as u8,
            g: (start.g as i32 + self.delta.1 * index / divisor).clamp(0, 255) as u8,
            b: (start.b as i32 + self.delta.2 * index / divisor).clamp(0, 255) as u8,
        })
    }

    fn update_step_color(&mut self) {
        if let Some(color) = self.color_for_step(self.step_index) {
            self.step_color = color;
        }
    }

    fn initialize_direction(&mut self) {
        self.calculate_color_delta();
        if self.backward {
            self.step_index = self.steps_count - 1;
            self.step_color = self.colors[1].or(self.colors[0]).unwrap_or(DEFAULT_START);
        } else {
            self.step_index = 0;
            self.step_color = self.start_color();
        }
    }

    /// `checkNextStep` (spec §2.4): devolve `false` só no `SingleShot` na ponta.
    fn check_next_step(&mut self) -> bool {
        let last = self.steps_count - 1;
        match self.run_order {
            RunOrder::Loop => {
                if self.backward {
                    if self.step_index <= 0 {
                        self.step_index = last;
                        if let Some(end) = self.colors[1] {
                            self.step_color = end;
                        }
                    } else {
                        self.step_index -= 1;
                        self.update_step_color();
                    }
                } else if self.step_index >= last {
                    self.step_index = 0;
                    self.step_color = self.start_color();
                } else {
                    self.step_index += 1;
                    self.update_step_color();
                }
                true
            }
            RunOrder::PingPong => {
                if self.backward {
                    if self.step_index - 1 < 0 {
                        self.backward = false;
                        self.step_index = 1;
                        self.update_step_color();
                    } else {
                        self.step_index -= 1;
                        self.update_step_color();
                    }
                } else if self.step_index + 1 == self.steps_count {
                    self.backward = true;
                    self.step_index = self.steps_count - 2;
                    self.update_step_color();
                } else {
                    self.step_index += 1;
                    self.update_step_color();
                }
                true
            }
            RunOrder::SingleShot => {
                if self.backward {
                    if self.step_index <= 0 {
                        return false;
                    }
                    self.step_index -= 1;
                    self.update_step_color();
                } else {
                    if self.step_index >= last {
                        return false;
                    }
                    self.step_index += 1;
                    self.update_step_color();
                }
                true
            }
        }
    }

    // ── Ciclo de vida (spec §6) ─────────────────────────────────────────────

    /// `preRun`: única coisa que reseta a fase (`stepIndex/stepsCount`).
    pub fn pre_run(&mut self, doc: &mut Doc) -> bool {
        let Some(size) = doc
            .fixture_group(self.fixture_group)
            .map(|group| group.size)
        else {
            return false; // a matriz morre antes de rodar
        };
        if let Some(script) = &self.script {
            for (name, value) in &self.properties {
                script.set_property(name, value);
            }
        }
        self.refresh_steps_count(size.0, size.1);
        self.initialize_direction();
        if self.steps_count > 0 {
            self.phase = self.step_index as f64 / self.steps_count as f64;
        }
        self.time_total = 0;
        true
    }

    /// `postRun` (spec §6.2): fade-out (`0 ⇒ 20 ms`) nos faders da matriz.
    pub fn post_run(&mut self, doc: &mut Doc) {
        let fade_out = self.effective_fade(doc, self.fade_out);
        let fade_out = if fade_out == 0 { TICK_MS } else { fade_out };
        for (universe_index, fader_id) in std::mem::take(&mut self.faders) {
            if let Some(fader) = doc.universes_mut()[universe_index].fader_mut(fader_id) {
                fader.set_fade_out(true, fade_out);
            }
        }
        self.flashing = false;
    }

    /// `flash` (spec §6.3): liga a flag; quem inicia/para é o `MasterTimer`.
    pub fn flash(&mut self, overrides: bool, force_ltp: bool) {
        if self.flashing {
            return;
        }
        self.flash_overrides = overrides;
        self.flash_force_ltp = force_ltp;
        self.flashing = true;
    }

    /// `unFlash`: limpa a flag (o stop/fade-out fica com o `MasterTimer`).
    pub fn unflash(&mut self) {
        self.flashing = false;
    }

    /// `Function::flashing()` — o `MasterTimer` consulta para o `is_flashing`.
    pub fn is_flashing(&self) -> bool {
        self.flashing
    }

    pub fn set_intensity(&mut self, doc: &mut Doc, intensity: f64) {
        self.intensity = intensity;
        self.adjust_faders_intensity(doc, intensity);
    }

    fn adjust_faders_intensity(&mut self, doc: &mut Doc, intensity: f64) {
        for (universe_index, fader_id) in &self.faders {
            if let Some(fader) = doc.universes_mut()[*universe_index].fader_mut(*fader_id) {
                fader.set_intensity(intensity);
            }
        }
    }

    fn effective_fade(&self, doc: &Doc, speed: u32) -> u32 {
        if !self.flashing && doc.global_transition_time() > 0 {
            doc.global_transition_time()
        } else {
            speed
        }
    }

    // ── O tick (spec §1) ────────────────────────────────────────────────────

    /// `write()` do tick: fase (nominal 20 ms) → `rgbMap` → `updateMapChannels`,
    /// depois fade-in e `roundCheck`. Devolve `false` quando o `SingleShot`
    /// terminou (o `MasterTimer` faz o `postRun` no tick seguinte).
    pub fn write(&mut self, doc: &mut Doc, beat_ms: u32, tick_ms: u32) -> bool {
        if doc.fixture_group(self.fixture_group).is_none() {
            return false;
        }
        // `Beats`: a duração do passo segue o BPM; a fase continua avançando
        // a cada tick (sem salto por batida). Duração 0 rodava "mudo" para
        // sempre; 1 tick por passo é o mínimo seguro (issue 13).
        let duration = self.effective_duration(beat_ms).max(TICK_MS);
        if self.script.is_none() {
            return true; // sem algoritmo (apiVersion 0): segue rodando sem render
        }
        let size = doc
            .fixture_group(self.fixture_group)
            .map(|group| group.size)
            .unwrap_or((0, 0));

        if !self.paused {
            let delta_phase = (tick_ms as f64 / duration as f64) * self.speed_multiplier;
            self.phase += delta_phase;
            while self.phase >= 1.0 {
                self.phase -= 1.0;
            }
            while self.phase < 0.0 {
                self.phase += 1.0;
            }
            let rgb = self.step_color.packed();
            if let Some(script) = &mut self.script {
                script.set_step_float(self.phase);
                script.rgb_map(size.0 as usize, size.1 as usize, rgb, &mut self.map);
            }
            self.update_map_channels(doc);
        }

        if !self.paused {
            self.elapsed = self.elapsed.saturating_add(tick_ms);
            let fade_in = self.effective_fade(doc, self.fade_in);
            if fade_in > 0 && self.time_total <= fade_in + tick_ms {
                self.time_total += tick_ms;
                let fade_intensity = if self.time_total < fade_in {
                    self.time_total as f64 / fade_in as f64
                } else {
                    1.0
                };
                let base = self.intensity;
                self.adjust_faders_intensity(doc, base * fade_intensity);
            }
            if self.elapsed >= duration {
                if !self.check_next_step() {
                    return false; // SingleShot na ponta: para
                }
                self.elapsed %= duration;
            }
        }
        true
    }

    /// `updateMapChannels` (spec §4): por head do grupo (ordem `(y,x)`), com o
    /// valor do mapa e o fader `Auto` da função.
    fn update_map_channels(&mut self, doc: &mut Doc) {
        let Some(group) = doc.fixture_group(self.fixture_group).cloned() else {
            return;
        };
        for group_head in &group.heads {
            let (channels, values, fixture_id, fixture_universe, fixture_address, flags) = {
                let Some(fixture) = doc.fixture(group_head.fixture) else {
                    continue;
                };
                let y = group_head.y as usize;
                let x = group_head.x as usize;
                let Some(&col) = self.map.get(y).and_then(|row| row.get(x)) else {
                    continue;
                };
                let (channels, values) =
                    self.channel_value_lists(fixture, group_head.head as usize, col);
                let flags: Vec<u32> = channels
                    .iter()
                    .map(|channel| fixture.channel_flags(*channel))
                    .collect();
                (
                    channels,
                    values,
                    fixture.id,
                    fixture.universe,
                    fixture.address,
                    flags,
                )
            };
            for ((channel, value), channel_flags) in
                channels.iter().zip(values.iter()).zip(flags.iter())
            {
                if *channel == u32::MAX {
                    continue;
                }
                let universe_index = fixture_universe as usize;
                let address = (fixture_address + *channel) as usize % UNIVERSE_SIZE;
                let fader_id = match self
                    .faders
                    .iter()
                    .find(|(universe, _)| *universe == universe_index)
                {
                    Some((_, id)) => *id,
                    None => {
                        let id =
                            doc.universes_mut()[universe_index].request_fader(FaderPriority::Auto);
                        self.faders.push((universe_index, id));
                        id
                    }
                };
                let current = doc.universes_mut()[universe_index].pre_gm_value(address) as u32;
                let intensity = self.intensity;
                let blend_mode = self.blend_mode;
                let flashing = self.flashing;
                let flash_force_ltp = self.flash_force_ltp;
                let flash_overrides = self.flash_overrides;
                let matrix_id = self.id;
                let Some(fader) = doc.universes_mut()[universe_index].fader_mut(fader_id) else {
                    continue;
                };
                fader.set_intensity(intensity);
                fader.set_blend_mode(blend_mode);
                fader.set_parent_function_id(matrix_id);

                // `updateFaderValues` (`rgbmatrix.cpp:979-1001`): start = corrente
                // do **próprio canal** (não o preGM), alvo do mapa, 20 ms.
                let fade = fader.channel_or_create(
                    fixture_id,
                    *channel,
                    fixture_address,
                    fixture_universe,
                    *channel_flags,
                    current,
                );
                if flashing {
                    fade.add_flag(fadechannel::FLASHING);
                    if flash_force_ltp {
                        fade.add_flag(fadechannel::FORCE_LTP);
                    }
                    if flash_overrides {
                        fade.add_flag(fadechannel::OVERRIDE);
                    }
                }
                let start = fade.current();
                fade.set_start(start, 0);
                fade.set_target(*value as u32, 0);
                fade.set_elapsed(0);
                fade.set_ready(false);
                fade.set_fade_time(TICK_MS); // sempre 20 ms (fork; o param é ignorado)
            }
        }
    }

    /// A lista de canais/valores por `ControlMode` (spec §4.2/§4.3).
    fn channel_value_lists(
        &self,
        fixture: &RuntimeFixture,
        head: usize,
        col: u32,
    ) -> (Vec<u32>, Vec<u8>) {
        let grey = rgb_to_grey(col);
        match self.control_mode {
            ControlMode::Dimmer => {
                let master = fixture.master_intensity_channel();
                let head_dim = fixture.head_channel_number(head, Group::Intensity, None);
                let mut channels = Vec::new();
                let mut values = Vec::new();
                if let Some(master) = master {
                    channels.push(master);
                    values.push(grey);
                }
                if let Some(head_dim) = head_dim {
                    if Some(head_dim) != master {
                        channels.push(head_dim);
                        values.push(if master.is_some() {
                            if grey == 0 { 0 } else { 255 }
                        } else {
                            grey
                        });
                    }
                }
                (channels, values)
            }
            ControlMode::White | ControlMode::Amber | ControlMode::Uv => {
                let colour = match self.control_mode {
                    ControlMode::White => Colour::White,
                    ControlMode::Amber => Colour::Amber,
                    _ => Colour::UV,
                };
                match fixture.head_channel_number(head, Group::Intensity, Some(colour)) {
                    Some(channel) => (vec![channel], vec![grey]),
                    None => (Vec::new(), Vec::new()),
                }
            }
            ControlMode::Shutter => match fixture.head_channel_number(head, Group::Shutter, None) {
                Some(channel) => (vec![channel], vec![grey]),
                None => (Vec::new(), Vec::new()),
            },
            ControlMode::Rgb => {
                let r = fixture.head_channel_number(head, Group::Intensity, Some(Colour::Red));
                let g = fixture.head_channel_number(head, Group::Intensity, Some(Colour::Green));
                let b = fixture.head_channel_number(head, Group::Intensity, Some(Colour::Blue));
                if let (Some(r), Some(g), Some(b)) = (r, g, b) {
                    (
                        vec![r, g, b],
                        vec![
                            ((col >> 16) & 0xFF) as u8,
                            ((col >> 8) & 0xFF) as u8,
                            (col & 0xFF) as u8,
                        ],
                    )
                } else {
                    // Fallback CMY (spec §4.2).
                    let c = fixture.head_channel_number(head, Group::Intensity, Some(Colour::Cyan));
                    let m =
                        fixture.head_channel_number(head, Group::Intensity, Some(Colour::Magenta));
                    let y =
                        fixture.head_channel_number(head, Group::Intensity, Some(Colour::Yellow));
                    if let (Some(c), Some(m), Some(y)) = (c, m, y) {
                        (
                            vec![c, m, y],
                            vec![
                                255u8.wrapping_sub(((col >> 16) & 0xFF) as u8),
                                255u8.wrapping_sub(((col >> 8) & 0xFF) as u8),
                                255u8.wrapping_sub((col & 0xFF) as u8),
                            ],
                        )
                    } else {
                        (Vec::new(), Vec::new())
                    }
                }
            }
        }
    }
}

/// `rgbToGrey` (`rgbmatrix.cpp:1139-1153`): cinza puro passa; senão o `qGray`.
fn rgb_to_grey(col: u32) -> u8 {
    let r = ((col >> 16) & 0xFF) as u32;
    let g = ((col >> 8) & 0xFF) as u32;
    let b = (col & 0xFF) as u32;
    if r == g && g == b {
        r as u8
    } else {
        ((r * 11 + g * 16 + b * 5) / 32) as u8
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TESTDATA: &str = "testdata";

    fn scripts() -> ScriptCache {
        ScriptCache::load_dirs(&[PathBuf::from(TESTDATA)])
    }

    fn matrix(xml: &str) -> RgbMatrix {
        let document = crate::xml::parse(xml).unwrap();
        RgbMatrix::from_element(&document.root, &scripts()).unwrap()
    }

    #[test]
    fn loads_corpus_shape_and_script_by_declared_name() {
        let mut matrix = matrix(
            "<Function ID=\"4\" Type=\"RGBMatrix\" Name=\"Sine\" BlendMode=\"Subtractive\"><Speed FadeIn=\"550\" FadeOut=\"860\" Duration=\"818\"/><Direction>Forward</Direction><RunOrder>Loop</RunOrder><Algorithm Type=\"RGBLua\">Onda Sine Continua</Algorithm><SpeedMultiplier>0.9</SpeedMultiplier><Color Index=\"0\">4294967295</Color><ControlMode>Dimmer</ControlMode><FixtureGroup>0</FixtureGroup><Property Name=\"resolution\" Value=\"12\"/></Function>",
        );
        assert_eq!(matrix.duration, 818);
        assert_eq!(matrix.speed_multiplier, 0.9);
        assert_eq!(matrix.blend_mode, BlendMode::Subtractive);
        assert_eq!(matrix.control_mode, ControlMode::Dimmer);
        assert_eq!(matrix.script.as_ref().unwrap().name(), "Onda Sine Continua");
        // Propriedades do script aparecem no estado mesmo sem `<Property>`
        // (matrizes antigas); o valor salvo tem precedência.
        assert_eq!(
            matrix.properties(),
            &[
                ("resolution".to_string(), "12".to_string()),
                ("orientation".to_string(), "Horizontal".to_string()),
            ]
        );
        let specs = matrix.property_specs();
        assert_eq!(specs[1].kind, "list");
        assert_eq!(specs[1].values, vec!["Horizontal", "Vertical"]);
        assert_eq!(specs[0].kind, "range");
        matrix.refresh_steps_count(8, 1);
        assert_eq!(matrix.steps_count, 12); // resolution=12
        assert_eq!(matrix.script.as_ref().unwrap().rgb_map_step_count(8, 1), 12);
    }

    /// `<Tempo>Beats</Tempo>`: a duração do passo segue o BPM (contínua).
    #[test]
    fn beats_tempo_scales_duration_by_bpm() {
        let beats = matrix(
            "<Function ID=\"4\" Type=\"RGBMatrix\" Name=\"M\"><Tempo>Beats</Tempo><Speed Duration=\"4000\"/><Algorithm Type=\"RGBLua\">Onda Sine Continua</Algorithm></Function>",
        );
        assert_eq!(beats.tempo, Tempo::Beats);
        assert_eq!(beats.effective_duration(500), 2000); // 4 batidas a 120 BPM
        assert_eq!(beats.effective_duration(400), 1600); // 4 batidas a 150 BPM
        assert_eq!(beats.effective_duration(0), 2000); // BPM 0 → 120 (busk)

        let time = matrix(
            "<Function ID=\"4\" Type=\"RGBMatrix\" Name=\"M\"><Speed Duration=\"4000\"/><Algorithm Type=\"RGBLua\">Onda Sine Continua</Algorithm></Function>",
        );
        assert_eq!(time.tempo, Tempo::Time);
        assert_eq!(time.effective_duration(500), 4000);
    }

    #[test]
    fn color_interpolation_truncates_toward_zero() {
        // Branco → vermelho (`4294901760` = 0xFFFF0000): delta = (0, -255, -255).
        let mut matrix = matrix(
            "<Function ID=\"4\" Type=\"RGBMatrix\" Name=\"M\"><Speed Duration=\"20\"/><Algorithm Type=\"RGBLua\">Onda Sine Continua</Algorithm><Color Index=\"0\">4294967295</Color><Color Index=\"1\">4294901760</Color></Function>",
        );
        matrix.refresh_steps_count(1, 1);
        matrix.initialize_direction(); // calcula o delta das cores
        assert_eq!(matrix.steps_count, 16); // resolution default
        matrix.step_index = 5;
        matrix.update_step_color();
        // 255 + (-255 × 5 / 15) = 255 - 85 = 170.
        assert_eq!(
            matrix.step_color,
            Rgb {
                r: 255,
                g: 170,
                b: 170
            }
        );
        matrix.step_index = 7;
        matrix.update_step_color();
        // 255 + (-255 × 7 / 15) = 255 + (-119) = 136 (trunca para zero: -1785/15 = -119).
        assert_eq!(
            matrix.step_color,
            Rgb {
                r: 255,
                g: 136,
                b: 136
            }
        );
        matrix.step_index = 15;
        matrix.update_step_color();
        assert_eq!(matrix.step_color, Rgb { r: 255, g: 0, b: 0 });
    }

    #[test]
    fn no_end_color_keeps_start() {
        let mut matrix = matrix(
            "<Function ID=\"4\" Type=\"RGBMatrix\" Name=\"M\"><Speed Duration=\"20\"/><Algorithm Type=\"RGBLua\">Onda Sine Continua</Algorithm><Color Index=\"0\">4294967295</Color></Function>",
        );
        matrix.refresh_steps_count(1, 1);
        matrix.step_index = 9;
        matrix.update_step_color();
        assert_eq!(
            matrix.step_color,
            Rgb {
                r: 255,
                g: 255,
                b: 255
            }
        );
    }

    /// B8 (issue 07): sem `<Color Index="0">` a cor inicial é o vermelho do Qt
    /// (`DEFAULT_START`), não "sem cor" — a UI reflete essa amostra.
    #[test]
    fn color0_missing_falls_back_to_qt_red() {
        let matrix = matrix(
            "<Function ID=\"4\" Type=\"RGBMatrix\" Name=\"M\"><Speed Duration=\"20\"/><Algorithm Type=\"RGBLua\">Onda Sine Continua</Algorithm><Color Index=\"1\">4278255360</Color></Function>",
        );
        assert_eq!(matrix.color_argb(0), Some(0xFFFF_0000));
        assert_eq!(matrix.start_color(), DEFAULT_START);
    }

    /// Issue 01: a edição ao vivo copia os campos do template sem reiniciar o
    /// motor (fase, passo e tempos ficam) e reaplica as propriedades.
    #[test]
    fn apply_edits_from_keeps_engine_state() {
        let mut running = matrix(
            "<Function ID=\"4\" Type=\"RGBMatrix\" Name=\"M\"><Speed FadeIn=\"550\" FadeOut=\"860\" Duration=\"818\"/><Direction>Forward</Direction><RunOrder>Loop</RunOrder><Algorithm Type=\"RGBLua\">Onda Sine Continua</Algorithm><SpeedMultiplier>0.9</SpeedMultiplier><Color Index=\"0\">4294967295</Color><ControlMode>Dimmer</ControlMode><FixtureGroup>0</FixtureGroup><Property Name=\"resolution\" Value=\"12\"/></Function>",
        );
        running.refresh_steps_count(1, 1);
        running.initialize_direction();
        running.phase = 0.25;
        running.step_index = 3;
        running.elapsed = 100;
        running.time_total = 50;

        let edited = matrix(
            "<Function ID=\"4\" Type=\"RGBMatrix\" Name=\"M\"><Speed FadeIn=\"100\" FadeOut=\"60\" Duration=\"4000\"/><Direction>Backward</Direction><RunOrder>PingPong</RunOrder><Algorithm Type=\"RGBLua\">Onda Sine Continua</Algorithm><SpeedMultiplier>2</SpeedMultiplier><Color Index=\"0\">4294901760</Color><ControlMode>White</ControlMode><FixtureGroup>0</FixtureGroup><Property Name=\"resolution\" Value=\"4\"/></Function>",
        );
        running.apply_edits_from(&edited, Some((1, 1)));

        assert_eq!(
            (running.fade_in, running.fade_out, running.duration),
            (100, 60, 4000)
        );
        assert_eq!(running.run_order, RunOrder::PingPong);
        assert!(running.backward);
        assert_eq!(running.control_mode, ControlMode::White);
        assert_eq!(running.color_argb(0), Some(0xFFFF_0000));
        assert_eq!(running.steps_count(), 4);
        assert!(
            running
                .properties()
                .iter()
                .any(|(name, value)| name == "resolution" && value == "4")
        );

        // O motor fica onde estava.
        assert_eq!(running.phase(), 0.25);
        assert_eq!(running.step_index(), 3);
        assert_eq!(running.elapsed, 100);
        assert_eq!(running.time_total, 50);
        // E a cor do passo atual segue as cores novas (não fica a antiga).
        assert_eq!(running.step_color, Rgb { r: 255, g: 0, b: 0 });
    }

    #[test]
    fn check_next_step_loop_wrap_and_single_shot_stop() {
        let mut matrix = matrix(
            "<Function ID=\"4\" Type=\"RGBMatrix\" Name=\"M\"><Speed Duration=\"20\"/><Algorithm Type=\"RGBLua\">Onda Sine Continua</Algorithm><RunOrder>SingleShot</RunOrder></Function>",
        );
        matrix.refresh_steps_count(1, 1);
        matrix.steps_count = 4;
        matrix.step_index = 3;
        assert!(!matrix.check_next_step()); // SingleShot na ponta para

        matrix.run_order = RunOrder::Loop;
        assert!(matrix.check_next_step());
        assert_eq!(matrix.step_index, 0); // Loop dá a volta

        matrix.run_order = RunOrder::PingPong;
        matrix.backward = false;
        matrix.step_index = 2;
        assert!(matrix.check_next_step()); // 2+1 == 3 != 4? n=4 → 2+1==3 != 4 → idx 3
        assert_eq!(matrix.step_index, 3);
        assert!(matrix.check_next_step()); // 3+1 == 4 == n → inverte
        assert!(matrix.backward);
        assert_eq!(matrix.step_index, 2);
    }
}
