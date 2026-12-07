//! Chaser — meta-função que roda membros em sequência (spec
//! `notes/f3a-chaser.md`; porte de `chaser.{h,cpp}` + `chaserrunner.{h,cpp}`).
//!
//! O run **possui** as cenas membro (cada passo é um `Scene` próprio; o fork
//! roda os membros como funções da lista). O que difere do fork de propósito:
//! `Random` embaralha com PRNG determinístico (o fork usa o gerador global) e
//! a pausa não existe (o fork pausa faders pelo id da função — v2).
//!
//! Fora do v1: `startupAction` (Shows), passos que não são cena (matriz/coleção
//! membro viram aviso), `Sequence` legado.

use std::collections::HashMap;

use crate::doc::Doc;
use crate::scene::Scene;
use crate::xml::Element;

/// `Function::defaultSpeed()`: "não toca" (a função membro mantém a sua).
pub const DEFAULT_SPEED: u32 = u32::MAX;
/// `Function::infiniteSpeed()`: `(uint)-2` no fork.
pub const INFINITE_SPEED: u32 = u32::MAX - 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpeedMode {
    Default,
    Common,
    PerStep,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Forward,
    Backward,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunOrder {
    Loop,
    PingPong,
    SingleShot,
    Random,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tempo {
    Time,
    Beats,
}

/// `Chaser::FadeControlMode` — como o próximo passo entra (o Cue List usa as
/// variantes de crossfade).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FadeControl {
    FromFunction,
    Blended,
    Crossfade,
    BlendedCrossfade,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ChaserStep {
    pub fid: u32,
    pub fade_in: u32,
    /// `Hold` do `<Step>` (ms no tempo Time; milésimos de batida no Beats).
    /// **Não** é a duração do passo: `ChaserStep::loadXML` grava
    /// `duration = fadeIn + hold` e o runner usa a `duration`.
    pub hold: u32,
    pub fade_out: u32,
    /// Duração efetiva do passo (`fadeIn + hold`; valores com o bit alto —
    /// `defaultSpeed`/`infiniteSpeed` — passam direto, como `(int)hold < 0`).
    pub duration: u32,
}

#[derive(Debug, Clone)]
pub struct Chaser {
    pub id: u32,
    pub name: String,
    pub fade_in: u32,
    pub fade_out: u32,
    pub duration: u32,
    pub fade_in_mode: SpeedMode,
    pub fade_out_mode: SpeedMode,
    pub duration_mode: SpeedMode,
    pub direction: Direction,
    pub run_order: RunOrder,
    pub tempo: Tempo,
    pub steps: Vec<ChaserStep>,
}

impl Chaser {
    pub fn from_element(element: &Element) -> Option<Self> {
        let id = element.attr("ID")?.parse().ok()?;
        let name = element.attr("Name").unwrap_or_default().to_string();
        let speed = element.child("Speed");
        let attr = |name: &str| {
            speed
                .and_then(|speed| speed.attr(name))
                .and_then(|value| value.parse::<u32>().ok())
                .unwrap_or(0)
        };
        let speed_modes = element.child("SpeedModes");
        let mode = |name: &str| match speed_modes.and_then(|modes| modes.attr(name)) {
            Some("Common") => SpeedMode::Common,
            Some("PerStep") => SpeedMode::PerStep,
            _ => SpeedMode::Default,
        };
        let text = |name: &str| {
            element
                .child(name)
                .map(|child| child.text().trim().to_string())
        };
        // Defaults do load do fork (`chaser.cpp:69-71`): Duration é `Common`.
        let mut chaser = Self {
            id,
            name,
            fade_in: attr("FadeIn"),
            fade_out: attr("FadeOut"),
            duration: attr("Duration"),
            fade_in_mode: mode("FadeIn"),
            fade_out_mode: mode("FadeOut"),
            duration_mode: match speed_modes.and_then(|modes| modes.attr("Duration")) {
                Some("PerStep") => SpeedMode::PerStep,
                _ => SpeedMode::Common,
            },
            direction: match text("Direction").as_deref() {
                Some("Backward") => Direction::Backward,
                _ => Direction::Forward,
            },
            run_order: match text("RunOrder").as_deref() {
                Some("PingPong") => RunOrder::PingPong,
                Some("SingleShot") => RunOrder::SingleShot,
                Some("Random") => RunOrder::Random,
                _ => RunOrder::Loop,
            },
            tempo: match text("Tempo").as_deref() {
                Some("Beats") => Tempo::Beats,
                _ => Tempo::Time,
            },
            steps: Vec::new(),
        };
        for step in element.children_named("Step") {
            let fid = step.text().trim().parse().ok().unwrap_or(u32::MAX);
            let number = step
                .attr("Number")
                .and_then(|value| value.parse::<usize>().ok())
                .unwrap_or(chaser.steps.len());
            let attr = |name: &str| {
                step.attr(name)
                    .and_then(|value| value.parse::<u32>().ok())
                    .unwrap_or(0)
            };
            let fade_in = attr("FadeIn");
            let fade_out = attr("FadeOut");
            // `ChaserStep::loadXML`: com `Hold`, `duration = fadeIn + hold`;
            // sem, `hold = duration - fadeIn`. O bit alto (negativo no C++)
            // indica `defaultSpeed`/`infiniteSpeed` e passa direto.
            let (hold, duration) = if step.attr("Hold").is_some() {
                let hold = attr("Hold");
                let duration = if hold >= 0x8000_0000 {
                    hold
                } else {
                    fade_in.saturating_add(hold)
                };
                (hold, duration)
            } else {
                let duration = attr("Duration");
                let hold = if duration >= 0x8000_0000 {
                    duration
                } else {
                    duration.saturating_sub(fade_in)
                };
                (hold, duration)
            };
            let parsed = ChaserStep {
                fid,
                fade_in,
                hold,
                fade_out,
                duration,
            };
            if number >= chaser.steps.len() {
                chaser.steps.push(parsed);
            } else {
                chaser.steps.insert(number, parsed);
            }
        }
        Some(chaser)
    }

    pub fn steps_count(&self) -> usize {
        self.steps.len()
    }
}

/// Passo rodando: a cena membro + relógios do passo.
pub struct RunnerStep {
    pub index: usize,
    scene: Scene,
    elapsed: u32,
    elapsed_beats: u32,
    duration: u32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Pending {
    None,
    Next { fade: FadeControl },
    Previous { fade: FadeControl },
    SetStep { index: usize, fade: FadeControl },
    // Pausa (o fork pausa os faders pelo id da função); v1: registra o pedido.
    Pause(bool),
}

pub struct ChaserRun {
    template: Chaser,
    steps: Vec<RunnerStep>,
    last_run_step_idx: i32,
    last_function_id: Option<u32>,
    /// Estado (mutável no PingPong, como o `m_direction` do runner).
    direction: Direction,
    pending: Pending,
    /// Ordem do `Random` (embaralhada no `fillOrder`).
    order: Vec<usize>,
    /// `m_roundTime`: ms desde o último `startNewStep` (para o tap).
    round_time: u32,
    /// Speed Master global (issue 08): 1.0 = nominal, 0 = congelado.
    speed_multiplier: f64,
}

impl ChaserRun {
    pub fn new(template: Chaser) -> Self {
        let mut run = Self {
            template,
            steps: Vec::new(),
            last_run_step_idx: -1,
            last_function_id: None,
            direction: Direction::Forward,
            pending: Pending::None,
            order: Vec::new(),
            round_time: 0,
            speed_multiplier: 1.0,
        };
        run.direction = run.template.direction;
        run.fill_order();
        run
    }

    pub fn id(&self) -> u32 {
        self.template.id
    }

    /// `currentStepIndex()` — para a UI/Cue List.
    pub fn current_step_index(&self) -> i32 {
        self.last_run_step_idx
    }

    /// `Chaser::setAction` (Next/Previous com o fade do chamador).
    pub fn next(&mut self, fade: FadeControl) {
        self.pending = Pending::Next { fade };
    }

    pub fn previous(&mut self, fade: FadeControl) {
        self.pending = Pending::Previous { fade };
    }

    pub fn set_step_index(&mut self, index: usize, fade: FadeControl) {
        self.pending = Pending::SetStep { index, fade };
    }

    /// Speed Master global (issue 08): escala o relógio dos passos e os fades
    /// efetivos (0 = congela o passo atual, como a matriz).
    pub fn set_speed_multiplier(&mut self, multiplier: f64) {
        self.speed_multiplier = multiplier.max(0.0);
    }

    /// `Chaser::setPause` (v1: registra o pedido; o fader pause vem na v2).
    pub fn pause(&mut self, enable: bool) {
        self.pending = Pending::Pause(enable);
    }

    /// `ChaserRunner::tap` — só vira Next se já passou de 1/4 do passo.
    pub fn tap(&mut self) {
        let duration = self.step_duration(self.last_run_step_idx.max(0) as usize, 0);
        if duration != INFINITE_SPEED
            && duration != DEFAULT_SPEED
            && self.round_time >= duration / 4
        {
            self.pending = Pending::Next {
                fade: FadeControl::FromFunction,
            };
        }
    }

    /// Um tick do runner; `false` = o chaser terminou (`stop(master)`).
    /// `beat` = este tick é uma batida (`MasterTimer::isBeat`).
    pub fn write(
        &mut self,
        doc: &mut Doc,
        scenes: &HashMap<u32, Scene>,
        beat: bool,
        tick: u32,
    ) -> bool {
        if self.template.steps.is_empty() {
            return false;
        }
        // Speed Master (issue 08): o relógio do passo anda `× speed`; 0 congela.
        let speed = self.speed_multiplier;
        let tick = if speed <= 0.0 {
            0
        } else {
            (f64::from(tick) * speed).round() as u32
        };
        let beat_step = if speed <= 0.0 {
            0
        } else {
            (1000.0 * speed).round() as u32
        };
        let global_transition = doc.global_transition_time();

        // 1. Ações pendentes (o `m_pendingAction` do runner).
        let pending_fade = match self.pending {
            Pending::Next { fade } | Pending::Previous { fade } => {
                self.clear_running_list(doc, global_transition);
                Some(fade)
            }
            Pending::SetStep { index, fade } => {
                self.clear_running_list(doc, global_transition);
                let index = if self.template.run_order == RunOrder::Random {
                    self.random_step_index(index as i32)
                } else {
                    index as i32
                };
                self.last_run_step_idx = index;
                self.start_new_step(
                    index as usize,
                    doc,
                    scenes,
                    fade,
                    0,
                    global_transition,
                    tick,
                );
                Some(fade)
            }
            Pending::Pause(enable) => {
                self.set_pause(doc, enable);
                None
            }
            Pending::None => None,
        };

        // 2. Passos rodando: batidas, fim da duração e relógio.
        let tempo = self.template.tempo;
        let fade_outs: Vec<u32> = self
            .steps
            .iter()
            .map(|step| self.step_fade_out(step.index, global_transition))
            .collect();
        let mut prev_step_round_elapsed = 0;
        let mut finished: Vec<(usize, i32, u32)> = Vec::new();
        for (position, step) in self.steps.iter_mut().enumerate() {
            if tempo == Tempo::Beats && beat {
                step.elapsed_beats += beat_step;
            }
            let over = step.duration != INFINITE_SPEED
                && ((tempo == Tempo::Time && step.elapsed >= step.duration)
                    || (tempo == Tempo::Beats && step.elapsed_beats >= step.duration));
            if over {
                if step.duration != 0 {
                    prev_step_round_elapsed = step.elapsed % step.duration;
                }
                if fade_outs[position] != DEFAULT_SPEED {
                    step.scene.fade_out = fade_outs[position];
                }
                step.scene.stop(doc);
                finished.push((position, step.index as i32, step.scene.id));
            } else if step.elapsed < u32::MAX {
                step.elapsed = step.elapsed.saturating_add(tick);
            }
        }
        for (position, index, scene_id) in finished.into_iter().rev() {
            self.steps.remove(position);
            self.last_function_id = Some(scene_id);
            self.last_run_step_idx = index;
        }

        // 3. Lista vazia: próximo passo (ou fim).
        if self.steps.is_empty() {
            let index = self.get_next_step_index();
            if index == -1 {
                self.pending = Pending::None;
                return false;
            }
            let blend = match pending_fade {
                Some(fade) => fade,
                None => FadeControl::FromFunction,
            };
            self.last_run_step_idx = index;
            self.start_new_step(
                index as usize,
                doc,
                scenes,
                blend,
                prev_step_round_elapsed,
                global_transition,
                tick,
            );
        }

        self.pending = Pending::None;
        self.round_time = self.round_time.saturating_add(tick);
        true
    }

    /// `postRun`: para tudo (com o fade-out do passo, convertido pela última
    /// batida vista no `write`).
    pub fn post_run(&mut self, doc: &mut Doc) {
        let global_transition = doc.global_transition_time();
        self.clear_running_list(doc, global_transition);
    }

    fn clear_running_list(&mut self, doc: &mut Doc, global_transition: u32) {
        let mut steps = std::mem::take(&mut self.steps);
        for step in &mut steps {
            let fade_out = rate_duration(
                self.step_fade_out(step.index, global_transition),
                self.speed_multiplier,
            );
            if fade_out != DEFAULT_SPEED {
                step.scene.fade_out = fade_out;
            }
            step.scene.stop(doc);
            self.last_function_id = Some(step.scene.id);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn start_new_step(
        &mut self,
        index: usize,
        doc: &mut Doc,
        scenes: &HashMap<u32, Scene>,
        fade: FadeControl,
        elapsed: u32,
        global_transition: u32,
        tick: u32,
    ) {
        let Some(step) = self.template.steps.get(index).cloned() else {
            return;
        };
        let Some(template) = scenes.get(&step.fid) else {
            return; // membro não é cena (matriz/coleção: fora do v1)
        };
        let mut scene = template.clone();
        let fade_in = rate_duration(
            self.step_fade_in(index, global_transition),
            self.speed_multiplier,
        );
        let fade_out = rate_duration(
            self.step_fade_out(index, global_transition),
            self.speed_multiplier,
        );
        match fade {
            FadeControl::Crossfade | FadeControl::BlendedCrossfade => {
                scene.fade_in = 0;
                scene.fade_out = 0; // o stop do membro faz `0 → tick`
            }
            _ => {
                if fade_in != DEFAULT_SPEED {
                    scene.fade_in = fade_in;
                }
                if fade_out != DEFAULT_SPEED {
                    scene.fade_out = fade_out;
                }
            }
        }
        scene.write(doc);
        let duration = self.step_duration(index, global_transition);
        self.steps.push(RunnerStep {
            index,
            scene,
            elapsed: tick.saturating_add(elapsed),
            elapsed_beats: 0,
            duration,
        });
        self.round_time = 0;
    }

    fn set_pause(&mut self, _doc: &mut Doc, _enable: bool) {
        // v1: a pausa de fader por id de função não existe; o Cue List para e
        // re-toca do passo (registrar aqui quando o pause entrar na v2).
    }

    /// `stepFadeIn` (`chaserrunner.cpp:122-156`): o override (global transition
    /// ativa, no fork) vence os modos.
    fn step_fade_in(&self, index: usize, global_transition: u32) -> u32 {
        if global_transition > 0 {
            return global_transition;
        }
        match self.template.fade_in_mode {
            SpeedMode::Common => self.template.fade_in,
            SpeedMode::PerStep => self
                .template
                .steps
                .get(index)
                .map(|step| step.fade_in)
                .unwrap_or(DEFAULT_SPEED),
            SpeedMode::Default => DEFAULT_SPEED,
        }
    }

    fn step_fade_out(&self, index: usize, global_transition: u32) -> u32 {
        if global_transition > 0 {
            return global_transition;
        }
        match self.template.fade_out_mode {
            SpeedMode::Common => self.template.fade_out,
            SpeedMode::PerStep => self
                .template
                .steps
                .get(index)
                .map(|step| step.fade_out)
                .unwrap_or(DEFAULT_SPEED),
            SpeedMode::Default => DEFAULT_SPEED,
        }
    }

    /// `stepDuration` (`chaserrunner.cpp:194-228`): `Default` cai no `Common`;
    /// o global transition **não** afeta a duração.
    fn step_duration(&self, index: usize, _global_transition: u32) -> u32 {
        match self.template.duration_mode {
            SpeedMode::Default | SpeedMode::Common => self.template.duration,
            SpeedMode::PerStep => self
                .template
                .steps
                .get(index)
                .map(|step| step.duration)
                .unwrap_or(self.template.duration),
        }
    }

    /// `getNextStepIndex` (`chaserrunner.cpp:604-722`).
    fn get_next_step_index(&mut self) -> i32 {
        let count = self.template.steps.len() as i32;
        let mut current = self.last_run_step_idx;
        if self.template.run_order == RunOrder::Random {
            current = self
                .order
                .iter()
                .position(|&index| index as i32 == self.last_run_step_idx)
                .map(|position| position as i32)
                .unwrap_or(self.last_run_step_idx);
        }
        if current == -1 && self.direction == Direction::Backward {
            current = count;
        }
        let previous = matches!(self.pending, Pending::Previous { .. });
        if self.template.run_order == RunOrder::PingPong && previous {
            if current == 0 {
                self.direction = Direction::Backward;
            } else if current == count - 1 {
                self.direction = Direction::Forward;
            }
        }
        if self.direction == Direction::Forward {
            if previous {
                current -= 1;
            } else {
                current += 1;
            }
        } else if previous {
            current += 1;
        } else {
            current -= 1;
        }

        if current < count && current >= 0 {
            if self.template.run_order == RunOrder::Random {
                current = self.random_step_index(current);
            }
            return current;
        }

        match self.template.run_order {
            RunOrder::SingleShot => -1,
            RunOrder::Loop => {
                if self.direction == Direction::Forward {
                    if current >= count { 0 } else { count - 1 }
                } else if current < 0 {
                    count - 1
                } else {
                    0
                }
            }
            RunOrder::Random => {
                self.fill_order();
                let mut index = if self.direction == Direction::Forward {
                    if current >= count { 0 } else { count - 1 }
                } else if current < 0 {
                    count - 1
                } else {
                    0
                };
                while index < count && self.random_step_index(index) == self.last_run_step_idx {
                    index += 1;
                }
                self.random_step_index(index)
            }
            RunOrder::PingPong => {
                let index = if self.direction == Direction::Forward {
                    self.direction = Direction::Backward;
                    count - 2
                } else {
                    self.direction = Direction::Forward;
                    1
                };
                index.clamp(0, count - 1)
            }
        }
    }

    fn random_step_index(&self, step: i32) -> i32 {
        if self.template.run_order == RunOrder::Random
            && step >= 0
            && (step as usize) < self.order.len()
        {
            self.order[step as usize] as i32
        } else {
            step
        }
    }

    fn fill_order(&mut self) {
        let size = self.template.steps.len();
        self.order = (0..size).collect();
        // PRNG determinístico (divergência deliberada: o fork usa o gerador global).
        let mut state = 0x9E37_79B9_7F4A_7C15u64 ^ (self.template.id as u64);
        for index in (1..size).rev() {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let swap = (state % (index as u64 + 1)) as usize;
            self.order.swap(index, swap);
        }
    }
}

/// Duração efetiva com o Speed Master: `ms / multiplier` (sentinelas e 0
/// passam intactos; o relógio é que congela quando o master é 0).
fn rate_duration(value: u32, multiplier: f64) -> u32 {
    if value >= 0x8000_0000 || multiplier <= 0.0 {
        return value;
    }
    (f64::from(value) / multiplier).round() as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::FixtureDefCache;
    use crate::fixture_def::FixtureDef;
    use crate::workspace::Workspace;

    const MINILED: &str = include_str!("../testdata/Generic-MiniLED.qxf");

    fn workspace_with(functions: &str) -> Workspace {
        let xml = format!(
            "<?xml version=\"1.0\"?>\n<!DOCTYPE Workspace>\n<Workspace xmlns=\"x\"><Engine><InputOutputMap><Universe Name=\"U1\" ID=\"0\"/></InputOutputMap><Fixture><Manufacturer>Generic</Manufacturer><Model>MiniLED</Model><Mode>6ch</Mode><ID>0</ID><Name>F</Name><Universe>0</Universe><Address>0</Address><Channels>6</Channels></Fixture>{functions}</Engine></Workspace>"
        );
        Workspace::load(&xml).unwrap()
    }

    fn scene_function(
        id: u32,
        name: &str,
        fade_in: u32,
        fade_out: u32,
        values: &[(u32, u8)],
    ) -> String {
        let mut fixture_val = String::new();
        for (channel, value) in values {
            if !fixture_val.is_empty() {
                fixture_val.push(',');
            }
            fixture_val.push_str(&format!("{channel},{value}"));
        }
        format!(
            "<Function ID=\"{id}\" Type=\"Scene\" Name=\"{name}\"><Speed FadeIn=\"{fade_in}\" FadeOut=\"{fade_out}\" Duration=\"0\"/><FixtureVal ID=\"0\">{fixture_val}</FixtureVal></Function>"
        )
    }

    fn chaser_function(steps: &[(u32, u32, u32, u32)], run_order: &str, modes: &str) -> String {
        let mut body = String::new();
        for (number, (fid, fade_in, hold, fade_out)) in steps.iter().enumerate() {
            body.push_str(&format!(
                "<Step Number=\"{number}\" FadeIn=\"{fade_in}\" Hold=\"{hold}\" FadeOut=\"{fade_out}\">{fid}</Step>"
            ));
        }
        format!(
            "<Function ID=\"10\" Type=\"Chaser\" Name=\"C\"><Tempo>Time</Tempo><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"2000\"/><Direction>Forward</Direction><RunOrder>{run_order}</RunOrder><SpeedModes {modes}/>{body}</Function>"
        )
    }

    fn defs() -> FixtureDefCache {
        let def = FixtureDef::load(MINILED).unwrap();
        let mut cache = FixtureDefCache::new();
        cache.insert(("Generic".to_string(), "MiniLED".to_string()), def);
        cache
    }

    fn scenes(workspace: &Workspace) -> HashMap<u32, Scene> {
        workspace
            .engine
            .functions
            .iter()
            .filter(|function| function.kind == crate::workspace::FunctionKind::Scene)
            .filter_map(|function| Scene::from_element(&function.element))
            .map(|scene| (scene.id, scene))
            .collect()
    }

    fn chaser_of(workspace: &Workspace) -> Chaser {
        workspace
            .engine
            .functions
            .iter()
            .find(|function| function.id() == 10)
            .and_then(|function| Chaser::from_element(&function.element))
            .expect("chaser")
    }

    fn channel(doc: &Doc, address: usize) -> u8 {
        doc.universes()[0].pre_gm_value(address)
    }

    #[test]
    fn step_speeds_follow_modes() {
        let workspace = workspace_with(&format!(
            "{}{}",
            scene_function(0, "A", 0, 0, &[(0, 255)]),
            chaser_function(
                &[(0, 10, 20, 30)],
                "Loop",
                "FadeIn=\"PerStep\" FadeOut=\"Default\" Duration=\"Common\""
            )
        ));
        let chaser = chaser_of(&workspace);
        assert_eq!(chaser.steps_count(), 1);
        let run = ChaserRun::new(chaser);
        assert_eq!(run.step_fade_in(0, 0), 10);
        assert_eq!(run.step_fade_in(1, 0), DEFAULT_SPEED);
        assert_eq!(run.step_fade_out(0, 0), DEFAULT_SPEED);
        // Duração em modo Common = a do chaser (o passo não conta).
        assert_eq!(run.step_duration(0, 0), 2000);
        // A duração PorStep é `fadeIn + hold` (`ChaserStep::loadXML`).
        let mut per_step = run.template.clone();
        per_step.duration_mode = SpeedMode::PerStep;
        let per_step = ChaserRun::new(per_step);
        assert_eq!(per_step.step_duration(0, 0), 30); // 10 + 20
        // Global transition ativa vence os fades (não a duração).
        assert_eq!(run.step_fade_in(0, 500), 500);
        assert_eq!(run.step_fade_out(0, 500), 500);
        assert_eq!(run.step_duration(0, 500), 2000);
    }

    #[test]
    fn loop_runs_steps_with_hold_and_fades() {
        let workspace = workspace_with(&format!(
            "{}{}{}",
            scene_function(0, "A", 0, 0, &[(0, 255)]),
            scene_function(1, "B", 0, 0, &[(0, 100)]),
            chaser_function(
                &[(0, 0, 200, 0), (1, 0, 200, 0)],
                "Loop",
                "FadeIn=\"Common\" FadeOut=\"Common\" Duration=\"PerStep\""
            )
        ));
        let defs_cache = defs();
        let mut doc = Doc::from_workspace(&workspace, &defs_cache);
        let scenes = scenes(&workspace);
        let mut run = ChaserRun::new(chaser_of(&workspace));

        // Primeiro write: passo 0 (elapsed = tick).
        assert!(run.write(&mut doc, &scenes, false, 20));
        doc.universes_mut()[0].process_faders(20);
        assert_eq!(channel(&doc, 0), 255);
        assert_eq!(run.current_step_index(), 0);

        // 19 ticks depois (200 ms de hold, elapsed começa em 20): ainda no 0.
        for _ in 0..9 {
            run.write(&mut doc, &scenes, false, 20);
            doc.universes_mut()[0].process_faders(20);
        }
        assert_eq!(channel(&doc, 0), 255);

        // No 10º tick o passo 0 fecha e o 1 começa (100).
        run.write(&mut doc, &scenes, false, 20);
        doc.universes_mut()[0].process_faders(20);
        assert_eq!(run.current_step_index(), 1);
        assert_eq!(channel(&doc, 0), 100);

        // O passo 0 continua no fader (fade-out); o loop volta ao 0 no 11º.
        for _ in 0..10 {
            run.write(&mut doc, &scenes, false, 20);
            doc.universes_mut()[0].process_faders(20);
        }
        assert_eq!(run.current_step_index(), 0);
        assert_eq!(channel(&doc, 0), 255);
    }

    #[test]
    fn single_shot_finishes_and_post_run_stops() {
        let workspace = workspace_with(&format!(
            "{}{}",
            scene_function(0, "A", 0, 0, &[(0, 255)]),
            chaser_function(
                &[(0, 0, 60, 0)],
                "SingleShot",
                "FadeIn=\"Common\" FadeOut=\"Common\" Duration=\"PerStep\""
            )
        ));
        let defs_cache = defs();
        let mut doc = Doc::from_workspace(&workspace, &defs_cache);
        let scenes = scenes(&workspace);
        let mut run = ChaserRun::new(chaser_of(&workspace));
        assert!(run.write(&mut doc, &scenes, false, 20));
        // O hold (60) fecha em 2 ticks: 20 → 40 → 60.
        assert!(run.write(&mut doc, &scenes, false, 20));
        assert!(run.write(&mut doc, &scenes, false, 20));
        assert!(!run.write(&mut doc, &scenes, false, 20)); // fim do SingleShot
        run.post_run(&mut doc);
        doc.universes_mut()[0].process_faders(20);
        assert_eq!(channel(&doc, 0), 0); // fade-out do stop (0 → tick = 20 ms)
    }

    #[test]
    fn ping_pong_flips_direction_at_bounds() {
        let workspace = workspace_with(&format!(
            "{}{}{}",
            scene_function(0, "A", 0, 0, &[(0, 255)]),
            scene_function(1, "B", 0, 0, &[(0, 100)]),
            chaser_function(
                &[(0, 0, 40, 0), (1, 0, 40, 0)],
                "PingPong",
                "FadeIn=\"Common\" FadeOut=\"Common\" Duration=\"PerStep\""
            )
        ));
        let defs_cache = defs();
        let mut doc = Doc::from_workspace(&workspace, &defs_cache);
        let scenes = scenes(&workspace);
        let mut run = ChaserRun::new(chaser_of(&workspace));
        // Passo 0 (hold 40): elapsed 20 → 40 → fecha no 3º write.
        for _ in 0..3 {
            run.write(&mut doc, &scenes, false, 20);
        }
        assert_eq!(run.current_step_index(), 1);
        assert_eq!(run.direction, Direction::Forward);
        // Passo 1 no fim: volta pro 0 e inverte.
        for _ in 0..3 {
            run.write(&mut doc, &scenes, false, 20);
        }
        assert_eq!(run.current_step_index(), 0, "volta pelo PingPong");
        assert_eq!(run.direction, Direction::Backward);
        // No começo, andando pra trás: vai pro 1 e inverte de novo.
        run.write(&mut doc, &scenes, false, 20);
        assert_eq!(run.current_step_index(), 1, "inverte de novo no começo");
        assert_eq!(run.direction, Direction::Forward);
        // E o ciclo bate ponto entre 0 e 1 (PingPong com 2 passos).
        for _ in 0..3 {
            run.write(&mut doc, &scenes, false, 20);
        }
        assert_eq!(run.current_step_index(), 0);
        assert_eq!(run.direction, Direction::Backward);
    }

    #[test]
    fn beats_tempo_counts_beats_not_ms() {
        let workspace = workspace_with(&format!(
            "{}{}{}",
            scene_function(0, "A", 0, 0, &[(0, 255)]),
            scene_function(1, "B", 0, 0, &[(0, 100)]),
            chaser_function(
                &[(0, 0, 2000, 0), (1, 0, 1000, 0)],
                "Loop",
                "FadeIn=\"Common\" FadeOut=\"Common\" Duration=\"PerStep\""
            )
        ));
        let defs_cache = defs();
        let mut doc = Doc::from_workspace(&workspace, &defs_cache);
        let scenes = scenes(&workspace);
        let mut chaser = chaser_of(&workspace);
        chaser.tempo = Tempo::Beats; // o `<Tempo>` do XML entra na fatia do gate
        let mut run = ChaserRun::new(chaser);

        // Sem batida, o relógio de ms não avança o passo.
        run.write(&mut doc, &scenes, false, 20);
        assert_eq!(run.current_step_index(), 0);
        for _ in 0..30 {
            run.write(&mut doc, &scenes, false, 20);
        }
        assert_eq!(run.current_step_index(), 0, "sem batida, não avança");
        // 2 batidas fecham o hold de 2000; a 3ª fecha o passo de 1000 e dá a volta.
        run.write(&mut doc, &scenes, true, 20);
        assert_eq!(run.current_step_index(), 0);
        run.write(&mut doc, &scenes, true, 20);
        assert_eq!(run.current_step_index(), 1, "2 batidas fecham o passo");
        run.write(&mut doc, &scenes, true, 20);
        assert_eq!(run.current_step_index(), 0, "1 batida fecha o passo 1");
    }

    #[test]
    fn speed_master_scales_time_and_beats() {
        let workspace = workspace_with(&format!(
            "{}{}{}",
            scene_function(0, "A", 0, 0, &[(0, 255)]),
            scene_function(1, "B", 0, 0, &[(0, 100)]),
            chaser_function(
                &[(0, 0, 200, 0), (1, 0, 200, 0)],
                "Loop",
                "FadeIn=\"Common\" FadeOut=\"Common\" Duration=\"PerStep\""
            )
        ));
        let defs_cache = defs();
        let mut doc = Doc::from_workspace(&workspace, &defs_cache);
        let scenes = scenes(&workspace);
        let chaser = chaser_of(&workspace);

        // Tempo Time: 200 ms. 1× fecha em 10 writes; 2× em 5; 0,5× em 20.
        for (multiplier, writes) in [(1.0, 10), (2.0, 5), (0.5, 20)] {
            let mut run = ChaserRun::new(chaser.clone());
            run.set_speed_multiplier(multiplier);
            for _ in 0..writes {
                run.write(&mut doc, &scenes, false, 20);
            }
            assert_eq!(
                run.current_step_index(),
                0,
                "{multiplier}× ainda no primeiro passo"
            );
            run.write(&mut doc, &scenes, false, 20);
            assert_eq!(
                run.current_step_index(),
                1,
                "{multiplier}× fecha o passo no write seguinte"
            );
        }
        // 0 congela: nem 100 ticks avançam.
        let mut frozen = ChaserRun::new(chaser.clone());
        frozen.set_speed_multiplier(0.0);
        for _ in 0..100 {
            frozen.write(&mut doc, &scenes, false, 20);
        }
        assert_eq!(frozen.current_step_index(), 0);

        // Tempo Beats: 2000 milésimos de batida = 2 batidas a 1×.
        let mut beats = chaser;
        beats.tempo = Tempo::Beats;
        for step in &mut beats.steps {
            step.hold = 2000;
            step.duration = 2000;
        }
        for (multiplier, beat_writes) in [(1.0, 3), (2.0, 2), (0.5, 5)] {
            let mut run = ChaserRun::new(beats.clone());
            run.set_speed_multiplier(multiplier);
            for _ in 0..beat_writes {
                run.write(&mut doc, &scenes, true, 20);
            }
            assert_eq!(
                run.current_step_index(),
                1,
                "{multiplier}× fecha o passo em {beat_writes} batidas"
            );
        }
        let mut frozen = ChaserRun::new(beats);
        frozen.set_speed_multiplier(0.0);
        for _ in 0..100 {
            frozen.write(&mut doc, &scenes, true, 20);
        }
        assert_eq!(frozen.current_step_index(), 0, "0× congela em Batidas");

        // Fades efetivos acompanham o master (metade da velocidade = dobro).
        assert_eq!(rate_duration(100, 0.5), 200);
        assert_eq!(rate_duration(100, 2.0), 50);
        assert_eq!(rate_duration(INFINITE_SPEED, 2.0), INFINITE_SPEED);
    }

    #[test]
    fn next_and_previous_actions() {
        let workspace = workspace_with(&format!(
            "{}{}{}",
            scene_function(0, "A", 0, 0, &[(0, 255)]),
            scene_function(1, "B", 0, 0, &[(0, 100)]),
            chaser_function(
                &[(0, 0, 100000, 0), (1, 0, 100000, 0)],
                "Loop",
                "FadeIn=\"Common\" FadeOut=\"Common\" Duration=\"PerStep\""
            )
        ));
        let defs_cache = defs();
        let mut doc = Doc::from_workspace(&workspace, &defs_cache);
        let scenes = scenes(&workspace);
        let mut run = ChaserRun::new(chaser_of(&workspace));
        run.write(&mut doc, &scenes, false, 20);
        assert_eq!(run.current_step_index(), 0);
        run.next(FadeControl::FromFunction);
        run.write(&mut doc, &scenes, false, 20);
        assert_eq!(run.current_step_index(), 1);
        run.previous(FadeControl::FromFunction);
        run.write(&mut doc, &scenes, false, 20);
        assert_eq!(run.current_step_index(), 0);
        run.set_step_index(1, FadeControl::Crossfade);
        run.write(&mut doc, &scenes, false, 20);
        assert_eq!(run.current_step_index(), 1);
    }
}
