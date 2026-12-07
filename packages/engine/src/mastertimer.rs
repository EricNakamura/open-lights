//! Orquestração do tick (v1): a "lista de funções" do `MasterTimer` do fork —
//! cenas, matrizes e coleções — mais as DMXSources (sliders Level/Playback) e os
//! universos. Ordem do tick: funções → sources → universos (f04 §6.1); a fila de
//! start drena no **fim** da fase de funções (`preRun` + `write` imediatos — é o
//! que dá o primeiro passo da matriz); o stop marca `stopped` e o `postRun`
//! (fade-out) roda na fase de funções do tick seguinte, como o laço do
//! `timerTickFunctions` (`mastertimer.cpp:227-316`). Spec: `f11-semantica-vc.md`
//! §2–§4; matriz: `f13b-semantica-rgbmatrix.md` §6.

use std::collections::HashMap;

use crate::channel_preset::{Colour, Group};
use crate::chaser::{Chaser, ChaserRun, FadeControl};
use crate::collection::Collection;
use crate::doc::{Doc, FixtureDefCache};
use crate::efx::{Efx, EfxRun};
use crate::fadechannel::{self, INVALID};
use crate::genericfader::FaderPriority;
use crate::palette::Palette;
use crate::programmer::{Programmer, ProgrammerEffect, ProgrammerFixtureValues};
use crate::rgbmatrix::{RgbMatrix, ScriptCache, TICK_MS};
use crate::scene::Scene;
use crate::universe::{BlendMode, UNIVERSE_SIZE};
use crate::vc::{ButtonAction, ButtonState, SliderMode, VirtualConsole, write_level};
use crate::workspace::{ConsoleFaderMode, FunctionKind, Workspace};

/// Modos do Doc (`doc.h:70`): Design não deixa os widgets da VC escreverem DMX;/// `setMode(Operate)` roda a função de autostart (`doc.cpp:345-375`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Design,
    Operate,
}

#[derive(Debug, Clone, Copy)]
struct SpeedBase {
    fade_in: u32,
    fade_out: u32,
    duration: u32,
}

/// Lê `<ConsoleFaders>` do projeto (slot/função/modo) e resolve a base de tempo
/// dos faders de velocidade. Modo alvo inválido é ignorado (o editor valida).
fn console_faders_from_workspace(
    workspace: &Workspace,
    scenes: &HashMap<u32, Scene>,
    matrices: &HashMap<u32, RgbMatrix>,
) -> Vec<ConsoleFader> {
    let Some(block) = &workspace.engine.console_faders else {
        return Vec::new();
    };
    let functions: std::collections::HashSet<u32> = workspace
        .engine
        .functions
        .iter()
        .map(|function| function.id())
        .collect();
    let groups: std::collections::HashSet<u32> = workspace
        .engine
        .fixture_groups
        .iter()
        .filter_map(|group| group.attr("ID").and_then(|value| value.parse().ok()))
        .collect();
    let mut faders: Vec<ConsoleFader> = Vec::new();
    for element in block.children_named("Fader") {
        let Some(slot) = element.attr("Slot").and_then(|value| value.parse().ok()) else {
            continue;
        };
        let Some(mode) = element.attr("Mode").and_then(ConsoleFaderMode::parse) else {
            continue;
        };
        if mode == ConsoleFaderMode::Group {
            let Some(group) = element.attr("Group").and_then(|value| value.parse().ok()) else {
                continue;
            };
            if !groups.contains(&group) {
                continue;
            }
            faders.retain(|fader| fader.slot != slot);
            faders.push(ConsoleFader {
                slot,
                function: 0,
                group: Some(group),
                mode,
                // Group Master nasce em 100% (255 = sem master): criar o fader
                // não muda a saída até o operador descer.
                value: 255,
                touched: 0,
                speed_base: None,
                speed_dirty: false,
            });
            continue;
        }
        if matches!(
            mode,
            ConsoleFaderMode::SpeedMaster | ConsoleFaderMode::SizeMaster
        ) {
            faders.retain(|fader| fader.slot != slot);
            faders.push(ConsoleFader {
                slot,
                function: 0,
                group: None,
                mode,
                // Speed Master nasce em 50% (1×); Size Master em 100%.
                value: if mode == ConsoleFaderMode::SpeedMaster {
                    128
                } else {
                    255
                },
                touched: 0,
                speed_base: None,
                speed_dirty: false,
            });
            continue;
        }
        let Some(function) = element
            .attr("Function")
            .and_then(|value| value.parse().ok())
        else {
            continue;
        };
        if !functions.contains(&function) {
            continue;
        }
        let speed_base = match mode {
            ConsoleFaderMode::Temp if !scenes.contains_key(&function) => continue,
            ConsoleFaderMode::Speed => {
                if let Some(scene) = scenes.get(&function) {
                    Some(SpeedBase {
                        fade_in: scene.fade_in,
                        fade_out: scene.fade_out,
                        duration: scene.duration,
                    })
                } else if let Some(matrix) = matrices.get(&function) {
                    Some(SpeedBase {
                        fade_in: matrix.fade_in,
                        fade_out: matrix.fade_out,
                        duration: matrix.duration,
                    })
                } else {
                    continue;
                }
            }
            _ => None,
        };
        faders.retain(|fader| fader.slot != slot);
        faders.push(ConsoleFader {
            slot,
            function,
            group: None,
            mode,
            // Velocidade nasce no centro (1×); os outros em 0.
            value: if mode == ConsoleFaderMode::Speed {
                128
            } else {
                0
            },
            touched: 0,
            speed_base,
            speed_dirty: mode == ConsoleFaderMode::Speed,
        });
    }
    faders.sort_by_key(|fader| fader.slot);
    faders
}

/// 0 → 0,25×, 128 → 1×, 192 → 2×, 255 → ~3,94× de **velocidade** (o fator
/// divide o tempo: subir o fader acelera, como o Speed Master).
fn speed_factor(value: u8) -> f64 {
    2f64.powf((value as f64 - 128.0) / 64.0)
}

/// Speed Master (E3): 0 → 0 (freeze), 128 → ~1×, 255 → 4× (`4^(2x-1)`).
fn master_speed_factor(value: u8) -> f64 {
    if value == 0 {
        0.0
    } else {
        4f64.powf(2.0 * (value as f64 / 255.0) - 1.0)
    }
}

/// Fader de playback do console (`<ConsoleFader>`), estado de runtime.
/// O valor não é persistido: o `.qxw` guarda só slot/função/modo.
#[derive(Debug, Clone)]
pub struct ConsoleFader {
    pub slot: u32,
    /// Função alvo (0 quando é Group Master).
    pub function: u32,
    /// Grupo alvo do Group Master (E1).
    pub group: Option<u32>,
    pub mode: ConsoleFaderMode,
    pub value: u8,
    /// Ordem do último movimento (desempate na mistura Temp, como LTP).
    touched: u64,
    speed_base: Option<SpeedBase>,
    speed_dirty: bool,
}

/// Um dos tipos rodáveis do v1 (a entrada da lista de funções).
enum RunningFunction {
    Scene(Scene),
    RgbMatrix(RgbMatrix),
    Collection(CollectionRun),
    Chaser(ChaserRun),
    Efx(EfxRun),
}

/// `<BeatGenerator>` do `InputOutputMap` (spec f3a §2): só o `Internal` bate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BeatClock {
    pub enabled: bool,
    pub bpm: u32,
    /// ms desde a última batida (carrega o delta, como o `m_lastBeatOffset`).
    timer_ms: u32,
}

impl BeatClock {
    pub fn from_map(map: Option<&crate::xml::Element>) -> Self {
        let beat_generator = map.and_then(|map| map.child("BeatGenerator"));
        let beat_type = beat_generator
            .and_then(|element| element.attr("BeatType"))
            .unwrap_or("Disabled");
        let bpm = beat_generator
            .and_then(|element| element.attr("BPM"))
            .and_then(|value| value.parse::<u32>().ok())
            .unwrap_or(0);
        Self {
            enabled: beat_type == "Internal" && bpm > 0,
            bpm,
            timer_ms: 0,
        }
    }

    /// Duração da batida em ms (`60000/BPM`; 0 sem gerador).
    pub fn beat_ms(&self) -> u32 {
        if self.enabled {
            (60000 / self.bpm).max(1)
        } else {
            0
        }
    }

    /// Avança o relógio e diz se este tick é uma batida (`MasterTimer::isBeat`).
    pub fn tick(&mut self, elapsed_ms: u32) -> bool {
        if !self.enabled {
            return false;
        }
        let duration = (60000 / self.bpm).max(1);
        self.timer_ms = self.timer_ms.saturating_add(elapsed_ms);
        if self.timer_ms >= duration {
            self.timer_ms -= duration; // carrega o delta (m_lastBeatOffset)
            return true;
        }
        false
    }
}

/// Estado de runtime da coleção: filhos na ordem do `<Step>` e os que ainda
/// rodam (os `m_runningChildren` do fork; a coleção para quando zera).
struct CollectionRun {
    /// Filhos que ainda rodam (os `m_runningChildren` do fork; a coleção para
    /// quando zera).
    running_children: Vec<u32>,
}

struct Running {
    id: u32,
    function: RunningFunction,
    /// `Function::stopped()`: o `postRun` roda na próxima fase de funções.
    stopped: bool,
}

pub struct MasterTimer {
    pub doc: Doc,
    pub vc: VirtualConsole,
    /// `(id, nome, tipo)` de todas as funções do projeto (UI/harness).
    function_info: Vec<(u32, String, String)>,
    /// `Doc::fileName()`/`Doc::modified()` do fork (v1: só o caminho).
    project_path: String,
    project_dirty: bool,
    /// Templates por id de função (o `Doc` do fork persiste os objetos; nós
    /// clonamos por run e mantemos a intensidade ajustada no template).
    scene_defs: HashMap<u32, Scene>,
    matrix_defs: HashMap<u32, RgbMatrix>,
    collection_defs: HashMap<u32, Collection>,
    chaser_defs: HashMap<u32, Chaser>,
    efx_defs: HashMap<u32, Efx>,
    /// `<BeatGenerator>` (Internal/BPM); `beat` vale para o tick corrente.
    beat_clock: BeatClock,
    beat: bool,
    /// A lista de funções rodando, na ordem de entrada.
    running: Vec<Running>,
    /// `m_startQueue`: drenada no fim da fase de funções (`preRun` + `write`).
    start_queue: Vec<u32>,
    /// Cenas em flash (DMXSource próprio, fora da lista de funções).
    flashing: Vec<(u32, Scene)>,
    /// `setBlackout`: flag do patch — troca o buffer enviado (spec f11 §6).
    pub blackout: bool,
    /// Blind do console: congela a saída Art-Net (o host para de transmitir; o
    /// nó segura o último frame). O engine continua rodando normalmente.
    pub blind: bool,
    /// `Doc::mode()` (Design default; autostart ao virar Operate).
    mode: Mode,
    /// `<Engine Autostart>` do `.qxw`.
    autostart: Option<u32>,
    /// Simple Desk (v1): override por canal absoluto (`valor`), fader próprio por
    /// universo na prioridade `SimpleDesk` com o flag `Override` (fork:
    /// `ui/src/simpledeskengine.cpp:286,378-388`).
    simple_desk: HashMap<u32, u8>,
    simple_desk_changed: bool,
    simple_desk_faders: Vec<(usize, u64)>,
    /// Programmer do console (E2b): seleção + valores staged; camada própria na
    /// prioridade `Override` (perde para Flash e Simple Desk).
    programmer: Programmer,
    programmer_changed: bool,
    /// Fade do próximo `programmer_tick` (busk de paleta, E2; 0 = snap).
    programmer_fade_ms: u32,
    programmer_faders: Vec<(usize, u64)>,
    /// Blind de edição (issue 20): a camada do programmer não entra no cálculo
    /// (os valores staged ficam; cenas/sliders seguem no fio).
    programmer_blind: bool,
    /// Master dimmer por grupo (0–255; ausente = 255). Fader `Mask` próprio na
    /// prioridade `Flashing` (depois de funções/programmer; o Simple Desk vence).
    group_masters: HashMap<u32, u8>,
    group_master_changed: bool,
    group_master_faders: Vec<(usize, u64)>,
    /// LOCATE/TESTAR do patch: fixtures com o teste de bancada ligado (intensidade
    /// a 100% numa camada acima de tudo; some no release).
    locate: std::collections::HashSet<u32>,
    locate_changed: bool,
    locate_faders: Vec<(usize, u64)>,
    /// Faders de playback do console (intensidade/temp/velocidade/group).
    console_faders: Vec<ConsoleFader>,
    /// Contador de "último movimento" para o desempate dos faders Temp.
    console_touch: u64,
    /// Valor anterior de cada fader em Flash (E3) para restaurar no release.
    console_flash_restore: HashMap<u32, u8>,
    /// Última cena disparada pelo operador (alvo do UPDATE rápido, E1).
    active_edit_target: Option<u32>,
    /// Speed Master global (E3): 1.0 = nominal, 0 = freeze.
    speed_master: f64,
    /// Size Master global (E3): 1.0 = amplitude cheia, 0 = centro.
    size_master: f64,
    /// Relógio do efeito inline do programmer (issue 07), em ms.
    programmer_effect_ms: u32,
    /// Saída com os faders Temp aplicados (vazia = usa a saída normal).
    temp_output: Vec<Vec<u8>>,
}

impl MasterTimer {
    pub fn new(workspace: &Workspace, defs: &FixtureDefCache, scripts: &ScriptCache) -> Self {
        let doc = Doc::from_workspace(workspace, defs);
        let mut scene_defs = HashMap::new();
        let mut matrix_defs = HashMap::new();
        let mut collection_defs = HashMap::new();
        let mut chaser_defs = HashMap::new();
        let mut efx_defs = HashMap::new();
        for function in &workspace.engine.functions {
            match function.kind {
                FunctionKind::Scene => {
                    if let Some(scene) = Scene::from_element(&function.element) {
                        scene_defs.insert(scene.id, scene);
                    }
                }
                FunctionKind::RgbMatrix => {
                    if let Some(matrix) = RgbMatrix::from_element(&function.element, scripts) {
                        matrix_defs.insert(matrix.id, matrix);
                    }
                }
                FunctionKind::Collection => {
                    if let Some(collection) = Collection::from_element(&function.element) {
                        collection_defs.insert(collection.id, collection);
                    }
                }
                FunctionKind::Chaser => {
                    if let Some(chaser) = Chaser::from_element(&function.element) {
                        chaser_defs.insert(chaser.id, chaser);
                    }
                }
                FunctionKind::Efx => {
                    if let Some(efx) = Efx::from_element(&function.element) {
                        efx_defs.insert(efx.id, efx);
                    }
                }
                _ => {}
            }
        }
        let vc = workspace
            .virtual_console
            .as_ref()
            .map(VirtualConsole::from_element)
            .unwrap_or_default();
        let function_info = workspace
            .engine
            .functions
            .iter()
            .map(|function| {
                (
                    function.id(),
                    function
                        .element
                        .attr("Name")
                        .unwrap_or_default()
                        .to_string(),
                    function
                        .element
                        .attr("Type")
                        .unwrap_or_default()
                        .to_string(),
                )
            })
            .collect();
        let console_faders = console_faders_from_workspace(workspace, &scene_defs, &matrix_defs);
        Self {
            doc,
            vc,
            function_info,
            project_path: String::new(),
            project_dirty: false,
            scene_defs,
            matrix_defs,
            collection_defs,
            chaser_defs,
            efx_defs,
            beat_clock: BeatClock::from_map(workspace.engine.input_output_map.as_ref()),
            beat: false,
            running: Vec::new(),
            start_queue: Vec::new(),
            flashing: Vec::new(),
            blackout: false,
            blind: false,
            mode: Mode::Design,
            autostart: workspace.engine.autostart,
            simple_desk: HashMap::new(),
            simple_desk_changed: false,
            simple_desk_faders: Vec::new(),
            programmer: Programmer::default(),
            programmer_changed: false,
            programmer_fade_ms: 0,
            programmer_faders: Vec::new(),
            programmer_blind: false,
            group_masters: HashMap::new(),
            group_master_changed: false,
            group_master_faders: Vec::new(),
            locate: std::collections::HashSet::new(),
            locate_changed: false,
            locate_faders: Vec::new(),
            console_faders,
            console_touch: 0,
            console_flash_restore: HashMap::new(),
            active_edit_target: None,
            speed_master: 1.0,
            size_master: 1.0,
            programmer_effect_ms: 0,
            temp_output: Vec::new(),
        }
    }

    pub fn mode(&self) -> Mode {
        self.mode
    }

    /// `(id, nome, tipo)` de todas as funções do projeto (UI/harness).
    pub fn function_info(&self) -> &[(u32, String, String)] {
        &self.function_info
    }

    pub fn project_path(&self) -> &str {
        &self.project_path
    }

    pub fn project_dirty(&self) -> bool {
        self.project_dirty
    }

    pub fn set_project_path(&mut self, path: &str) {
        self.project_path = path.to_string();
    }

    pub fn set_project_dirty(&mut self, dirty: bool) {
        self.project_dirty = dirty;
    }

    /// `Doc::setMode` (`doc.cpp:345-375`): a troca roda o autostart uma única vez
    /// (modo igual não faz nada); Design **não** para funções que já rodam.
    pub fn set_mode(&mut self, mode: Mode) {
        if self.mode == mode {
            return;
        }
        self.mode = mode;
        if mode == Mode::Operate {
            if let Some(id) = self.autostart {
                self.start_function(id);
            }
        }
    }

    // ── Simple Desk (v1: override por canal) ─────────────────────────────────

    /// `simpledesk.set_channel`: valor cru 0–255 no canal absoluto do universo.
    pub fn simple_desk_set_channel(&mut self, universe: u32, channel: u32, value: u8) {
        if channel >= 512 {
            return;
        }
        self.simple_desk.insert(universe * 512 + channel, value);
        self.simple_desk_changed = true;
    }

    /// `simpledesk.reset`: solta um canal (volta ao que os outros escrevem) ou o
    /// universo inteiro (restaura os defaults; fork `simpledeskengine.cpp:300-375`).
    pub fn simple_desk_reset(&mut self, universe: u32, channel: Option<u32>) {
        match channel {
            Some(channel) => {
                self.simple_desk.remove(&(universe * 512 + channel));
                let universe_index = universe as usize;
                if let Some((_, fader_id)) = self
                    .simple_desk_faders
                    .iter()
                    .find(|(index, _)| *index == universe_index)
                {
                    let fader_id = *fader_id;
                    if let Some(fader) =
                        self.doc.universes_mut()[universe_index].fader_mut(fader_id)
                    {
                        fader.remove(INVALID, universe * 512 + channel);
                    }
                }
            }
            None => {
                self.simple_desk
                    .retain(|address, _| address / 512 != universe);
                let universe_index = universe as usize;
                if universe_index >= self.doc.universes().len() {
                    return;
                }
                if let Some(position) = self
                    .simple_desk_faders
                    .iter()
                    .position(|(index, _)| *index == universe_index)
                {
                    let (_, fader_id) = self.simple_desk_faders.remove(position);
                    self.doc.universes_mut()[universe_index].dismiss_fader(fader_id);
                }
                self.doc.universes_mut()[universe_index].reset_all();
            }
        }
        self.simple_desk_changed = true;
    }

    /// A fase de sources do tick aplica os valores do Simple Desk (o fork é um
    /// DMXSource: `writeDMX` com `Override` e prioridade `SimpleDesk`).
    fn simple_desk_tick(&mut self) {
        if !self.simple_desk_changed {
            return;
        }
        self.simple_desk_changed = false;
        let values: Vec<(u32, u8)> = self.simple_desk.iter().map(|(a, v)| (*a, *v)).collect();
        for (address, value) in values {
            let universe_index = address as usize / 512;
            if universe_index >= self.doc.universes().len() {
                continue;
            }
            let fader_id = match self
                .simple_desk_faders
                .iter()
                .find(|(index, _)| *index == universe_index)
            {
                Some((_, id)) => *id,
                None => {
                    let id = self.doc.universes_mut()[universe_index]
                        .request_fader(FaderPriority::SimpleDesk);
                    self.simple_desk_faders.push((universe_index, id));
                    id
                }
            };
            let pre_gm = self.doc.universes_mut()[universe_index].pre_gm_value(address as usize);
            let Some(fader) = self.doc.universes_mut()[universe_index].fader_mut(fader_id) else {
                continue;
            };
            let fade =
                fader.channel_or_create(INVALID, address, INVALID, address / 512, 0, pre_gm as u32);
            fade.set_current(value as u32, 0);
            fade.set_target(value as u32, 0);
            fade.add_flag(fadechannel::OVERRIDE);
        }
    }

    // ── Programmer do console (E2b) ──────────────────────────────────────────

    pub fn programmer(&self) -> &Programmer {
        &self.programmer
    }

    /// Seleciona fixtures (ids diretos + grupos; `toggle` alterna). Fixtures e
    /// grupos inexistentes são erro.
    pub fn programmer_select(
        &mut self,
        fixtures: &[u32],
        groups: &[u32],
        toggle: bool,
    ) -> Result<(), String> {
        let mut ids: Vec<u32> = Vec::new();
        for &fixture in fixtures {
            if !ids.contains(&fixture) {
                ids.push(fixture);
            }
        }
        for &group in groups {
            let fixture_group = self
                .doc
                .fixture_group(group)
                .ok_or_else(|| format!("grupo {group} não existe"))?;
            for head in &fixture_group.heads {
                if !ids.contains(&head.fixture) {
                    ids.push(head.fixture);
                }
            }
        }
        for &fixture in &ids {
            if self.doc.fixture(fixture).is_none() {
                return Err(format!("fixture {fixture} não existe"));
            }
        }
        self.programmer.select(&ids, toggle);
        Ok(())
    }

    pub fn programmer_clear_selection(&mut self) {
        self.programmer.clear_selection();
    }

    /// Walk (E5): inverte Pan/Tilt e/ou troca os eixos em runtime.
    pub fn set_fixture_invert(&mut self, id: u32, pan: bool, tilt: bool, swap: bool) -> bool {
        self.doc.set_fixture_invert(id, pan, tilt, swap)
    }

    /// Valor cru de canal relativo da fixture (valida existência e faixa).
    pub fn programmer_set_value(
        &mut self,
        fixture: u32,
        channel: u32,
        value: u8,
    ) -> Result<(), String> {
        let Some(runtime) = self.doc.fixture(fixture) else {
            return Err(format!("fixture {fixture} não existe"));
        };
        if channel as usize >= runtime.channels {
            return Err(format!("canal {channel} fora da fixture {fixture}"));
        }
        self.programmer.set_value(fixture, channel, value);
        self.programmer_changed = true;
        Ok(())
    }

    pub fn programmer_reset_value(&mut self, fixture: u32, channel: Option<u32>) {
        self.programmer.reset_value(fixture, channel);
        self.programmer_changed = true;
    }

    /// CLEAR: limpa os valores staged (a seleção fica).
    pub fn programmer_clear_values(&mut self) {
        self.programmer.clear();
        self.programmer_changed = true;
    }

    /// Carrega a cena no programmer para edição (issue 13): os valores viram
    /// staged, a seleção vira as fixtures da cena e o UPDATE passa a ter origem.
    pub fn programmer_load_scene(&mut self, id: u32) -> Result<(), String> {
        let Some(scene) = self.scene_template(id) else {
            return Err(format!("cena {id} não existe"));
        };
        let values: Vec<(u32, u32, u8)> = scene
            .values()
            .iter()
            .map(|value| (value.fixture, value.channel, value.value))
            .collect();
        let mut fixtures: Vec<u32> = Vec::new();
        for &(fixture, _, _) in &values {
            if !fixtures.contains(&fixture) {
                fixtures.push(fixture);
            }
        }
        self.programmer.load(id, &values);
        self.programmer.clear_selection();
        self.programmer.select(&fixtures, false);
        self.active_edit_target = Some(id);
        self.programmer_changed = true;
        Ok(())
    }

    /// UPDATE: a cena carregada + os canais alterados desde o load (só eles —
    /// a decisão da issue 13). A cena sumiu? Erro (a origem fica até um CLEAR).
    pub fn programmer_update(&mut self) -> Result<(u32, Vec<(u32, u32, u8)>), String> {
        let Some(scene) = self.programmer.origin() else {
            return Err("nenhuma cena carregada no programmer".into());
        };
        if self.scene_template(scene).is_none() {
            return Err(format!("cena {scene} não existe"));
        }
        let changed = self.programmer.changed_values();
        if changed.is_empty() {
            return Err("nenhum canal alterado".into());
        }
        Ok((scene, changed))
    }

    /// UPDATE aplicado pelo host: a cena continua carregada com a nova base.
    pub fn programmer_commit(&mut self, values: &[(u32, u32, u8)]) {
        self.programmer.commit(values);
        self.programmer_changed = true;
    }

    /// UPDATE rápido (E1): resolve o alvo (explícito → cena carregada → última
    /// cena disparada) e devolve os valores staged a gravar. `merge` mantém os
    /// canais que não estão no programmer; `false` limpa a cena antes.
    pub fn programmer_update_active(
        &mut self,
        target: Option<u32>,
        _merge: bool,
    ) -> Result<(u32, Vec<(u32, u32, u8)>), String> {
        let target = target
            .or_else(|| self.programmer.origin())
            .or(self.active_edit_target)
            .ok_or_else(|| "nenhuma cena ativa para atualizar".to_string())?;
        if self.scene_template(target).is_none() {
            return Err(format!("cena {target} não existe"));
        }
        let values = self.programmer.values();
        if values.is_empty() {
            return Err("programmer vazio: nada para atualizar".into());
        }
        Ok((target, values))
    }

    /// UPDATE rápido aplicado pelo host: a cena alvo vira a origem e os staged
    /// esvaziam (a saída continua sem piscar — a cena já tem os valores).
    pub fn programmer_commit_active(&mut self, target: u32, values: &[(u32, u32, u8)]) {
        self.programmer.load(target, values);
        self.programmer.clear_values();
        self.active_edit_target = Some(target);
        self.programmer_changed = true;
    }

    /// DIMMER do drawer: aplica o nível nos dimmers das fixtures selecionadas
    /// (master + heads) — o front não conhece o índice dos canais.
    pub fn programmer_set_dimmer(&mut self, value: u8) {
        let selection: Vec<u32> = self.programmer.selection().to_vec();
        for fixture_id in selection {
            let channels: Vec<u32> = {
                let Some(fixture) = self.doc.fixture(fixture_id) else {
                    continue;
                };
                let mut channels = Vec::new();
                if let Some(channel) = fixture.master_intensity_channel() {
                    channels.push(channel);
                }
                for head in 0..fixture.heads.len() {
                    if let Some(channel) = fixture.head_channel_number(head, Group::Intensity, None)
                    {
                        channels.push(channel);
                    }
                }
                channels
            };
            for channel in channels {
                self.programmer.set_value(fixture_id, channel, value);
                self.programmer_changed = true;
            }
        }
    }

    /// COLOR·RGBW do drawer: aplica R/G/B/W nos canais de cor das fixtures
    /// selecionadas (o W só nas que têm canal branco).
    pub fn programmer_set_color(&mut self, red: u8, green: u8, blue: u8, white: u8) {
        let selection: Vec<u32> = self.programmer.selection().to_vec();
        for fixture_id in selection {
            let channels: Vec<(u32, u8)> = {
                let Some(fixture) = self.doc.fixture(fixture_id) else {
                    continue;
                };
                let mut channels = Vec::new();
                for head in 0..fixture.heads.len() {
                    for (colour, value) in [
                        (Colour::Red, red),
                        (Colour::Green, green),
                        (Colour::Blue, blue),
                        (Colour::White, white),
                    ] {
                        if let Some(channel) =
                            fixture.head_channel_number(head, Group::Intensity, Some(colour))
                        {
                            channels.push((channel, value));
                        }
                    }
                }
                channels
            };
            for (channel, value) in channels {
                self.programmer.set_value(fixture_id, channel, value);
                self.programmer_changed = true;
            }
        }
    }

    /// PAN/TILT do drawer: graus → DMX da fixture (canais Pan/Tilt do head);
    /// `None` mantém o eixo.
    pub fn programmer_set_pan_tilt(&mut self, pan: Option<f32>, tilt: Option<f32>) {
        let selection: Vec<u32> = self.programmer.selection().to_vec();
        for fixture_id in selection {
            let Some(fixture) = self.doc.fixture(fixture_id) else {
                continue;
            };
            let mut values = Vec::new();
            if let Some(pan) = pan {
                values.extend(fixture.position_to_values(Group::Pan, pan));
            }
            if let Some(tilt) = tilt {
                values.extend(fixture.position_to_values(Group::Tilt, tilt));
            }
            for value in values {
                self.programmer
                    .set_value(value.fixture, value.channel, value.value);
                self.programmer_changed = true;
            }
        }
    }

    /// Busk de paleta (E2): aplica os valores da paleta nos `fixtures` com um
    /// crossfade de `fade_ms` na camada do programmer (0 = snap).
    pub fn programmer_apply_palette_live(
        &mut self,
        palette: &Palette,
        fixtures: &[u32],
        fade_ms: u32,
    ) -> Result<(), String> {
        let values = palette.values_from_fixtures(&self.doc, fixtures);
        if values.is_empty() {
            return Err("paleta não aplica em nenhuma fixture".into());
        }
        for value in values {
            self.programmer
                .set_value(value.fixture, value.channel, value.value);
        }
        self.programmer_fade_ms = fade_ms;
        self.programmer_changed = true;
        Ok(())
    }

    /// Efeito inline do programmer (E7).
    pub fn programmer_effect(&self) -> Option<&ProgrammerEffect> {
        self.programmer.effect()
    }

    pub fn programmer_set_effect(&mut self, effect: ProgrammerEffect) {
        self.programmer.set_effect(effect);
        self.programmer_changed = true;
    }

    pub fn programmer_clear_effect(&mut self) {
        self.programmer.clear_effect();
        self.programmer_changed = true;
    }

    /// Valores ordenados `(fixture, canal, valor)` — evento e STORE.
    pub fn programmer_values(&self) -> Vec<(u32, u32, u8)> {
        self.programmer.values()
    }

    /// Valores semânticos por fixture selecionada (issue 30): o que o drawer
    /// mostra (dimmer/RGBW/pan-tilt em graus). Usa o staged e, sem ele, a base
    /// da cena carregada — o UPDATE esvazia os staged e o drawer continua
    /// mostrando os valores gravados. Aproximação: primeiro canal de cada grupo
    /// (heads diferentes mostram o primeiro).
    pub fn programmer_fixture_values(&self) -> Vec<(u32, ProgrammerFixtureValues)> {
        let base = self.programmer.origin_base();
        let value = |fixture: u32, channel: u32| -> Option<u8> {
            self.programmer
                .value(fixture, channel)
                .or_else(|| base.and_then(|base| base.get(&(fixture, channel)).copied()))
        };
        let mut values = Vec::new();
        for &fixture_id in self.programmer.selection() {
            let Some(fixture) = self.doc.fixture(fixture_id) else {
                continue;
            };
            let mut semantic = ProgrammerFixtureValues::default();
            // DIMMER: master + dimmers de head (primeiro canal com valor).
            let mut dimmer_channels: Vec<u32> = Vec::new();
            if let Some(channel) = fixture.master_intensity_channel() {
                dimmer_channels.push(channel);
            }
            for head in 0..fixture.heads.len() {
                if let Some(channel) = fixture.head_channel_number(head, Group::Intensity, None) {
                    dimmer_channels.push(channel);
                }
            }
            semantic.dimmer = dimmer_channels
                .into_iter()
                .find_map(|channel| value(fixture_id, channel));
            // COR: primeiro head com canais RGB/W.
            for head in 0..fixture.heads.len() {
                let channels = [
                    fixture.head_channel_number(head, Group::Intensity, Some(Colour::Red)),
                    fixture.head_channel_number(head, Group::Intensity, Some(Colour::Green)),
                    fixture.head_channel_number(head, Group::Intensity, Some(Colour::Blue)),
                    fixture.head_channel_number(head, Group::Intensity, Some(Colour::White)),
                ];
                if channels.iter().all(Option::is_none) {
                    continue;
                }
                let [red, green, blue, white] = channels;
                semantic.red = red.and_then(|channel| value(fixture_id, channel));
                semantic.green = green.and_then(|channel| value(fixture_id, channel));
                semantic.blue = blue.and_then(|channel| value(fixture_id, channel));
                semantic.white = white.and_then(|channel| value(fixture_id, channel));
                break;
            }
            // PAN/TILT em graus (inverso do `position_to_values`).
            semantic.pan = self.position_degrees(fixture_id, Group::Pan, &value);
            semantic.tilt = self.position_degrees(fixture_id, Group::Tilt, &value);
            values.push((fixture_id, semantic));
        }
        values
    }

    /// Páginas de atributos da seleção (feature group → atributos → valores),
    /// com fallback para a base da origem (mesma regra do `fixture_values`).
    pub fn programmer_attribute_pages(&self) -> Vec<crate::fixture_features::AttributePageValues> {
        use crate::fixture_features::AttributePageValues;
        let base = self.programmer.origin_base();
        let value = |fixture: u32, channel: u32| -> Option<u8> {
            self.programmer
                .value(fixture, channel)
                .or_else(|| base.and_then(|base| base.get(&(fixture, channel)).copied()))
        };
        let mut pages: Vec<AttributePageValues> = Vec::new();
        for &fixture_id in self.programmer.selection() {
            let Some(fixture) = self.doc.fixture(fixture_id) else {
                continue;
            };
            for entry in fixture.attributes() {
                // A página lista o que a fixture **tem**, mesmo sem valor staged
                // (seleção limpa): sem valor, o encoder começa em 0.
                let computed = fixture.attribute_entry_value(&entry, &value).unwrap_or(0.0);
                let group = entry.attribute.feature_group();
                let page = match pages.iter_mut().find(|page| page.group == group) {
                    Some(page) => page,
                    None => {
                        pages.push(AttributePageValues {
                            group,
                            attributes: Vec::new(),
                        });
                        pages.last_mut().expect("página recém-criada")
                    }
                };
                let entry_max = match entry.attribute.unit() {
                    crate::fixture_features::AttributeUnit::Degrees => {
                        if entry.range > 0.0 {
                            entry.range as f64
                        } else if entry.attribute == crate::fixture_features::Attribute::Pan {
                            360.0
                        } else {
                            270.0
                        }
                    }
                    crate::fixture_features::AttributeUnit::Percent => 100.0,
                };
                let attribute = match page
                    .attributes
                    .iter_mut()
                    .find(|attribute| attribute.attribute == entry.attribute)
                {
                    Some(attribute) => {
                        attribute.max = attribute.max.max(entry_max);
                        attribute
                    }
                    None => {
                        page.attributes
                            .push(crate::fixture_features::AttributeValues {
                                attribute: entry.attribute,
                                max: entry_max,
                                values: Vec::new(),
                            });
                        page.attributes.last_mut().expect("atributo recém-criado")
                    }
                };
                let key = (fixture_id, entry.head as u32);
                match attribute
                    .values
                    .iter_mut()
                    .find(|(fixture, head, _)| (*fixture, *head) == key)
                {
                    Some((_, _, value)) => *value = computed,
                    None => attribute
                        .values
                        .push((fixture_id, entry.head as u32, computed)),
                }
            }
        }
        pages.sort_by_key(|page| page.group.index());
        for page in &mut pages {
            page.attributes
                .sort_by_key(|attribute| attribute.attribute.index());
            for attribute in &mut page.attributes {
                attribute
                    .values
                    .sort_by_key(|(fixture, head, _)| (*fixture, *head));
            }
        }
        pages
    }

    /// Graus do pan/tilt a partir dos canais (MSB + LSB quando existe).
    fn position_degrees(
        &self,
        fixture_id: u32,
        group: Group,
        value: &impl Fn(u32, u32) -> Option<u8>,
    ) -> Option<u16> {
        let fixture = self.doc.fixture(fixture_id)?;
        let head = (0..fixture.heads.len())
            .find(|&head| fixture.head_channel_number(head, group, None).is_some())?;
        let msb = fixture.head_channel_number(head, group, None)?;
        let msb = value(fixture_id, msb)?;
        let dmx = match fixture
            .head_channel_lsb(head, group)
            .and_then(|channel| value(fixture_id, channel))
        {
            Some(lsb) => ((msb as u16) << 8) | lsb as u16,
            None => (msb as u16) << 8,
        };
        let max = match group {
            Group::Pan => fixture.pan_max,
            Group::Tilt => fixture.tilt_max,
            _ => return None,
        };
        let max = if max > 0.0 {
            max
        } else if group == Group::Pan {
            360.0
        } else {
            270.0
        };
        Some((dmx as f32 * max / 65535.0).round() as u16)
    }

    /// Blind de edição (issue 20): liga/desliga a camada do programmer sem
    /// mexer nos valores staged.
    pub fn set_programmer_blind(&mut self, on: bool) {
        self.programmer_blind = on;
        self.programmer_changed = true;
    }

    pub fn programmer_blind(&self) -> bool {
        self.programmer_blind
    }

    /// Aplica os valores staged como camada de override (prioridade `Override`,
    /// flag `OVERRIDE`): funções perdem, Flash/Simple Desk vencem. A camada é
    /// re-mapeada a cada mudança (o patch pode ter mudado) — e **não** entra no
    /// cálculo com o blind de edição ligado (issue 20).
    fn programmer_tick(&mut self) {
        let effect = self.programmer.effect().cloned();
        if !self.programmer_changed && effect.is_none() {
            return;
        }
        self.programmer_changed = false;
        for (universe_index, fader_id) in std::mem::take(&mut self.programmer_faders) {
            if universe_index < self.doc.universes().len() {
                self.doc.universes_mut()[universe_index].dismiss_fader(fader_id);
            }
        }
        if self.programmer_blind {
            self.programmer_effect_ms = 0;
            return;
        }
        let fade_ms = self.programmer_fade_ms;
        self.programmer_fade_ms = 0;
        let mut values = self.programmer.values();
        if let Some(effect) = &effect {
            // O efeito inline anda a cada tick (issue 07), mesmo sem mudança
            // nos valores staged.
            self.programmer_effect_ms = self.programmer_effect_ms.saturating_add(TICK_MS);
            values.extend(self.programmer_effect_values(effect));
        }
        let mut by_universe: HashMap<usize, Vec<(u32, u8)>> = HashMap::new();
        for (fixture_id, channel, value) in values {
            let Some(fixture) = self.doc.fixture(fixture_id) else {
                continue;
            };
            // ChannelModifiers da definição (issue 23) — aplicados antes do GM.
            let value = fixture.apply_modifiers(channel as usize, value);
            let address =
                fixture.universe as usize * 512 + fixture.address as usize + channel as usize;
            by_universe
                .entry(fixture.universe as usize)
                .or_default()
                .push((address as u32, value));
        }
        for (universe_index, values) in by_universe {
            if universe_index >= self.doc.universes().len() {
                continue;
            }
            let fader_id =
                self.doc.universes_mut()[universe_index].request_fader(FaderPriority::Override);
            self.programmer_faders.push((universe_index, fader_id));
            for (address, value) in values {
                let pre_gm =
                    self.doc.universes_mut()[universe_index].pre_gm_value(address as usize);
                let Some(fader) = self.doc.universes_mut()[universe_index].fader_mut(fader_id)
                else {
                    continue;
                };
                let fade = fader.channel_or_create(
                    INVALID,
                    address,
                    INVALID,
                    address / 512,
                    0,
                    pre_gm as u32,
                );
                fade.set_current(pre_gm as u32, 0);
                fade.set_start(pre_gm as u32, 0);
                fade.set_target(value as u32, 0);
                fade.set_fade_time(fade_ms);
                fade.add_flag(fadechannel::OVERRIDE);
            }
        }
    }

    /// Canais do efeito inline (issue 07): um ponto do padrão por fixture da
    /// seleção, no relógio do programmer. Reusa `Efx::point` e o mapeamento
    /// Pan/Tilt/Dimmer/RGB do EFX.
    fn programmer_effect_values(&self, effect: &ProgrammerEffect) -> Vec<(u32, u32, u8)> {
        let efx = effect.to_efx(0, "programmer");
        let duration = efx.duration.max(1);
        let iterator = std::f64::consts::TAU * f64::from(self.programmer_effect_ms % duration)
            / f64::from(duration);
        let (x, y) = efx.point(efx.direction, 0, iterator);
        let mut values = Vec::new();
        for &fixture_id in self.programmer.selection() {
            let Some(fixture) = self.doc.fixture(fixture_id) else {
                continue;
            };
            let has_position = (0..fixture.heads.len()).any(|head| {
                fixture
                    .head_channel_number(head, Group::Pan, None)
                    .is_some()
                    || fixture
                        .head_channel_number(head, Group::Tilt, None)
                        .is_some()
            });
            let has_rgb = (0..fixture.heads.len()).any(|head| {
                fixture
                    .head_channel_number(head, Group::Intensity, Some(Colour::Red))
                    .is_some()
            });
            let mode = match effect.mode() {
                crate::efx::EfxMode::PanTilt if !has_position => {
                    if has_rgb {
                        crate::efx::EfxMode::Rgb
                    } else {
                        crate::efx::EfxMode::Dimmer
                    }
                }
                mode => mode,
            };
            for head in 0..fixture.heads.len() {
                values.extend(crate::efx::point_values(&fixture, head, mode, x, y));
            }
        }
        values
    }

    // ── Bancadas: master dimmer por grupo (issue 15) ─────────────────────────

    /// Master do grupo (0–255; `255` = sem master).
    pub fn group_master(&self, id: u32) -> u8 {
        self.group_masters.get(&id).copied().unwrap_or(255)
    }

    pub fn set_group_master(&mut self, id: u32, value: u8) {
        if value == 255 {
            self.group_masters.remove(&id);
        } else {
            self.group_masters.insert(id, value);
        }
        self.group_master_changed = true;
    }

    /// Aplica os masters como fader `Mask` (multiplica a intensidade acumulada)
    /// na prioridade `Flashing`: funções e programmer são dimmados; o Simple
    /// Desk (3) vence. Um fixture em dois grupos recebe as duas máscaras.
    fn group_master_tick(&mut self) {
        if !self.group_master_changed {
            return;
        }
        self.group_master_changed = false;
        for (universe_index, fader_id) in std::mem::take(&mut self.group_master_faders) {
            if universe_index < self.doc.universes().len() {
                self.doc.universes_mut()[universe_index].dismiss_fader(fader_id);
            }
        }
        let masters: Vec<(u32, u8)> = self
            .group_masters
            .iter()
            .map(|(id, value)| (*id, *value))
            .collect();
        if masters.is_empty() {
            return;
        }
        for (group_id, master) in masters {
            let Some(group) = self.doc.fixture_group(group_id) else {
                continue;
            };
            let mut fixtures: Vec<u32> = Vec::new();
            for head in &group.heads {
                if !fixtures.contains(&head.fixture) {
                    fixtures.push(head.fixture);
                }
            }
            let mut by_universe: HashMap<usize, Vec<u32>> = HashMap::new();
            for fixture_id in fixtures {
                let Some(fixture) = self.doc.fixture(fixture_id) else {
                    continue;
                };
                let universe_index = fixture.universe as usize;
                if universe_index >= self.doc.universes().len() {
                    continue;
                }
                let base = universe_index * 512 + fixture.address as usize;
                let mut channels: Vec<u32> = Vec::new();
                if let Some(channel) = fixture.master_intensity_channel() {
                    channels.push((base + channel as usize) as u32);
                }
                for head in 0..fixture.heads.len() {
                    if let Some(channel) = fixture.head_channel_number(head, Group::Intensity, None)
                    {
                        channels.push((base + channel as usize) as u32);
                    }
                }
                by_universe
                    .entry(universe_index)
                    .or_default()
                    .extend(channels);
            }
            for (universe_index, addresses) in by_universe {
                let fader_id =
                    self.doc.universes_mut()[universe_index].request_fader(FaderPriority::Flashing);
                self.group_master_faders.push((universe_index, fader_id));
                for address in addresses {
                    let pre_gm =
                        self.doc.universes_mut()[universe_index].pre_gm_value(address as usize);
                    let Some(fader) = self.doc.universes_mut()[universe_index].fader_mut(fader_id)
                    else {
                        continue;
                    };
                    fader.set_blend_mode(BlendMode::Mask);
                    let fade = fader.channel_or_create(
                        INVALID,
                        address,
                        INVALID,
                        address / 512,
                        0,
                        pre_gm as u32,
                    );
                    fade.set_current(master as u32, 0);
                    fade.set_target(master as u32, 0);
                }
            }
        }
    }

    // ── LOCATE/TESTAR do patch (issue 16) ────────────────────────────────────

    /// Fixtures com o teste de bancada ligado (ordenadas).
    pub fn locate_fixtures(&self) -> Vec<u32> {
        let mut fixtures: Vec<u32> = self.locate.iter().copied().collect();
        fixtures.sort_unstable();
        fixtures
    }

    /// Liga/desliga o LOCATE de fixtures (master de intensidade a 100% numa
    /// camada acima de tudo). TESTAR usa on/off no press/release.
    pub fn set_locate(&mut self, fixtures: &[u32], on: bool) -> Result<(), String> {
        for fixture in fixtures {
            if self.doc.fixture(*fixture).is_none() {
                return Err(format!("fixture {fixture} não existe"));
            }
        }
        for fixture in fixtures {
            if on {
                self.locate.insert(*fixture);
            } else {
                self.locate.remove(fixture);
            }
        }
        self.locate_changed = true;
        Ok(())
    }

    /// Fader próprio na prioridade `Locate` (extensão; vence tudo): os dimmers
    /// das fixtures testadas vão a 255; nada persiste no projeto.
    fn locate_tick(&mut self) {
        if !self.locate_changed {
            return;
        }
        self.locate_changed = false;
        for (universe_index, fader_id) in std::mem::take(&mut self.locate_faders) {
            if universe_index < self.doc.universes().len() {
                self.doc.universes_mut()[universe_index].dismiss_fader(fader_id);
            }
        }
        if self.locate.is_empty() {
            return;
        }
        let mut by_universe: HashMap<usize, Vec<u32>> = HashMap::new();
        for fixture_id in &self.locate {
            let Some(fixture) = self.doc.fixture(*fixture_id) else {
                continue;
            };
            let universe_index = fixture.universe as usize;
            if universe_index >= self.doc.universes().len() {
                continue;
            }
            let base = universe_index * 512 + fixture.address as usize;
            let mut channels: Vec<u32> = Vec::new();
            if let Some(channel) = fixture.master_intensity_channel() {
                channels.push((base + channel as usize) as u32);
            }
            for head in 0..fixture.heads.len() {
                if let Some(channel) = fixture.head_channel_number(head, Group::Intensity, None) {
                    channels.push((base + channel as usize) as u32);
                }
            }
            by_universe
                .entry(universe_index)
                .or_default()
                .extend(channels);
        }
        for (universe_index, addresses) in by_universe {
            let fader_id =
                self.doc.universes_mut()[universe_index].request_fader(FaderPriority::Locate);
            self.locate_faders.push((universe_index, fader_id));
            for address in addresses {
                let pre_gm =
                    self.doc.universes_mut()[universe_index].pre_gm_value(address as usize);
                let Some(fader) = self.doc.universes_mut()[universe_index].fader_mut(fader_id)
                else {
                    continue;
                };
                let fade = fader.channel_or_create(
                    INVALID,
                    address,
                    INVALID,
                    address / 512,
                    0,
                    pre_gm as u32,
                );
                fade.set_current(255, 0);
                fade.set_target(255, 0);
                fade.add_flag(fadechannel::OVERRIDE);
            }
        }
    }

    /// Valores para o Monitor (`query.channels`/stream): a saída pós-GM.
    pub fn output_values(&self, universe: usize, from: usize, count: usize) -> Vec<u8> {
        if universe >= self.doc.universes().len() {
            return Vec::new();
        }
        let output = self.output_for(universe);
        let from = from.min(output.len());
        let end = (from + count).min(output.len());
        output[from..end].to_vec()
    }

    /// Universos que o Monitor pode ler (todos os do doc).
    pub fn universe_count(&self) -> usize {
        self.doc.universes().len()
    }

    /// Na lista **sem stop pedido** (`stopped()`) ou na fila de start (a janela
    /// sub-tick da fila conta como rodando — o fork só responde `isRunning()`
    /// depois do dreno).
    pub fn is_running(&self, id: u32) -> bool {
        self.start_queue.contains(&id)
            || self
                .running
                .iter()
                .any(|running| running.id == id && !running.stopped)
    }

    /// Faders de playback do console (config + valor de runtime).
    pub fn console_faders(&self) -> &[ConsoleFader] {
        &self.console_faders
    }

    /// Move um fader de playback. `false` se o slot está vazio.
    pub fn console_fader_value(&mut self, slot: u32, value: u8) -> bool {
        self.console_touch = self.console_touch.wrapping_add(1);
        let touch = self.console_touch;
        let Some(fader) = self
            .console_faders
            .iter_mut()
            .find(|fader| fader.slot == slot)
        else {
            return false;
        };
        if fader.value != value {
            fader.speed_dirty = fader.mode == ConsoleFaderMode::Speed;
        }
        fader.value = value;
        fader.touched = touch;
        true
    }

    /// Flash/bump de um fader (E3): no press guarda o valor e sobe a 255; no
    /// release restaura. Devolve o valor novo (None = slot vazio).
    pub fn console_fader_flash(&mut self, slot: u32, active: bool) -> Option<u8> {
        let current = self
            .console_faders
            .iter()
            .find(|fader| fader.slot == slot)
            .map(|fader| fader.value)?;
        let value = if active {
            self.console_flash_restore.entry(slot).or_insert(current);
            255
        } else {
            self.console_flash_restore.remove(&slot).unwrap_or(current)
        };
        self.console_fader_value(slot, value);
        Some(value)
    }

    /// Recarrega a configuração depois de `console.set_fader` (Abrir/Novo já
    /// re-instancia o timer). Preserva o valor dos slots que continuam iguais.
    pub fn reload_console_faders(&mut self, workspace: &Workspace) {
        // Um fader de velocidade que sai devolve os tempos originais antes de
        // a nova configuração capturar a base.
        let previous = std::mem::take(&mut self.console_faders);
        for fader in &previous {
            if fader.mode == ConsoleFaderMode::Speed {
                if let Some(base) = fader.speed_base {
                    self.apply_speed_base(fader.function, base);
                }
            }
        }
        let mut next =
            console_faders_from_workspace(workspace, &self.scene_defs, &self.matrix_defs);
        for fader in &mut next {
            if let Some(old) = previous.iter().find(|old| {
                old.slot == fader.slot
                    && old.function == fader.function
                    && old.group == fader.group
                    && old.mode == fader.mode
            }) {
                fader.value = old.value;
                fader.touched = old.touched;
            }
            // A base de velocidade foi restaurada acima; reaplica o valor atual.
            fader.speed_dirty = fader.mode == ConsoleFaderMode::Speed;
        }
        self.console_faders = next;
        self.temp_output.clear();
    }

    /// Intensidade (Master) e velocidade: aplicados a cada tick; o valor lido é
    /// o que o fader tem agora. Temp é aplicado depois dos faders do universo.
    fn run_console_faders(&mut self) {
        let intensity: Vec<(u32, u8)> = self
            .console_faders
            .iter()
            .filter(|fader| fader.mode == ConsoleFaderMode::Intensity)
            .map(|fader| (fader.function, fader.value))
            .collect();
        for (function, value) in intensity {
            if value == 0 {
                if self.is_running(function) {
                    self.stop_function(function);
                }
            } else {
                if !self.is_running(function) {
                    self.start_function(function);
                }
                self.set_function_intensity(function, value as f64 / 255.0);
            }
        }

        // Group Master (E1): o fader é o master do grupo (255 = sem master).
        let groups: Vec<(u32, u8)> = self
            .console_faders
            .iter()
            .filter(|fader| fader.mode == ConsoleFaderMode::Group)
            .filter_map(|fader| fader.group.map(|group| (group, fader.value)))
            .collect();
        for (group, value) in groups {
            if self.group_master(group) != value {
                self.set_group_master(group, value);
            }
        }

        // Speed/Size Masters globais (E3).
        let masters: Vec<(ConsoleFaderMode, u8)> = self
            .console_faders
            .iter()
            .filter(|fader| {
                matches!(
                    fader.mode,
                    ConsoleFaderMode::SpeedMaster | ConsoleFaderMode::SizeMaster
                )
            })
            .map(|fader| (fader.mode, fader.value))
            .collect();
        for (mode, value) in masters {
            match mode {
                ConsoleFaderMode::SpeedMaster => self.speed_master = master_speed_factor(value),
                ConsoleFaderMode::SizeMaster => self.size_master = value as f64 / 255.0,
                _ => {}
            }
        }

        let mut speeds: Vec<(u32, SpeedBase, f64)> = Vec::new();
        for fader in &mut self.console_faders {
            if fader.mode != ConsoleFaderMode::Speed || !fader.speed_dirty {
                continue;
            }
            fader.speed_dirty = false;
            if let Some(base) = fader.speed_base {
                speeds.push((fader.function, base, speed_factor(fader.value)));
            }
        }
        for (function, base, factor) in speeds {
            self.apply_speed_factor(function, base, factor);
        }
    }

    fn apply_speed_factor(&mut self, id: u32, base: SpeedBase, factor: f64) {
        // O fator é de **velocidade** (issue 05): 2× divide o tempo à metade.
        let scale = |value: u32| (value as f64 / factor).round().clamp(0.0, u32::MAX as f64) as u32;
        let (fade_in, fade_out, duration) = (
            scale(base.fade_in),
            scale(base.fade_out),
            scale(base.duration),
        );
        if let Some(scene) = self.scene_defs.get_mut(&id) {
            scene.fade_in = fade_in;
            scene.fade_out = fade_out;
            scene.duration = duration;
        }
        if let Some(matrix) = self.matrix_defs.get_mut(&id) {
            matrix.fade_in = fade_in;
            matrix.fade_out = fade_out;
            matrix.duration = duration;
        }
        if let Some(running) = self.running.iter_mut().find(|running| running.id == id) {
            match &mut running.function {
                RunningFunction::Scene(scene) => {
                    scene.fade_in = fade_in;
                    scene.fade_out = fade_out;
                    scene.duration = duration;
                }
                RunningFunction::RgbMatrix(matrix) => {
                    matrix.fade_in = fade_in;
                    matrix.fade_out = fade_out;
                    matrix.duration = duration;
                }
                _ => {}
            }
        }
    }

    fn apply_speed_base(&mut self, id: u32, base: SpeedBase) {
        self.apply_speed_factor(id, base, 1.0);
    }

    /// Issue 05: os tempos da função mudaram (edição) — a base de cada fader de
    /// velocidade do id passa a ser o tempo **editado** (sem o recorte do fader)
    /// e o recorte é reaplicado no template/run, para a matriz não voltar à
    /// velocidade nominal ao editar cor/ordem no meio do show. `value`/`touched`
    /// ficam como estão; sem fader movido o recorte é identidade.
    fn refresh_speed_base(&mut self, id: u32) {
        let times = self
            .scene_defs
            .get(&id)
            .map(|scene| (scene.fade_in, scene.fade_out, scene.duration))
            .or_else(|| {
                self.matrix_defs
                    .get(&id)
                    .map(|matrix| (matrix.fade_in, matrix.fade_out, matrix.duration))
            });
        let Some((fade_in, fade_out, duration)) = times else {
            return;
        };
        let base = SpeedBase {
            fade_in,
            fade_out,
            duration,
        };
        let mut trims: Vec<(SpeedBase, f64)> = Vec::new();
        for fader in &mut self.console_faders {
            if fader.mode != ConsoleFaderMode::Speed || fader.function != id {
                continue;
            }
            fader.speed_base = Some(base);
            if fader.touched > 0 {
                trims.push((base, speed_factor(fader.value)));
            }
        }
        for (base, factor) in trims {
            self.apply_speed_factor(id, base, factor);
        }
    }

    /// Temp: crossfade de **todos** os canais da cena alvo sobre a saída atual.
    /// A base é lida depois de `process_faders` (sem a camada Temp), então os
    /// movimentos não contaminam a origem. Vários faders aplicam em ordem de
    /// último movimento (aproximação LTP; HTP por fader fica para o próximo).
    fn apply_temp_faders(&mut self, changed: &mut [bool]) {
        self.temp_output.clear();
        let mut order: Vec<usize> = self
            .console_faders
            .iter()
            .enumerate()
            .filter(|(_, fader)| fader.mode == ConsoleFaderMode::Temp && fader.value > 0)
            .map(|(index, _)| index)
            .collect();
        if order.is_empty() {
            return;
        }
        order.sort_by_key(|&index| {
            let fader = &self.console_faders[index];
            (fader.touched, fader.slot)
        });
        let universes = self.doc.universes().len();
        let mut buffers: Vec<Vec<u8>> = (0..universes)
            .map(|universe| {
                let universe = &self.doc.universes()[universe];
                let len = universe.channel_count();
                (0..len)
                    .map(|address| universe.pre_gm_value(address))
                    .collect()
            })
            .collect();
        for index in order {
            let fader = &self.console_faders[index];
            let Some(scene) = self.scene_defs.get(&fader.function) else {
                continue;
            };
            let amount = fader.value as f64 / 255.0;
            for value in scene.values() {
                let Some(fixture) = self.doc.fixture(value.fixture) else {
                    continue;
                };
                let universe = fixture.universe as usize;
                let Some(buffer) = buffers.get_mut(universe) else {
                    continue;
                };
                let address = (fixture.address + value.channel) as usize % UNIVERSE_SIZE;
                if address >= buffer.len() {
                    buffer.resize(address + 1, 0);
                }
                let current = buffer[address] as f64;
                let mixed = current + (value.value as f64 - current) * amount;
                buffer[address] = mixed.round().clamp(0.0, 255.0) as u8;
            }
        }
        self.temp_output = buffers
            .into_iter()
            .enumerate()
            .map(|(index, buffer)| {
                let universe = &self.doc.universes()[index];
                if let Some(changed) = changed.get_mut(index) {
                    *changed = true;
                }
                buffer
                    .iter()
                    .enumerate()
                    .map(|(address, value)| universe.post_gm_from_pre(address, *value))
                    .collect()
            })
            .collect();
    }

    pub fn running_ids(&self) -> Vec<u32> {
        let mut ids = self.start_queue.clone();
        for running in &self.running {
            if !ids.contains(&running.id) {
                ids.push(running.id);
            }
        }
        ids
    }

    pub fn is_flashing(&self, id: u32) -> bool {
        if self
            .flashing
            .iter()
            .any(|(flashing_id, _)| *flashing_id == id)
        {
            return true;
        }
        self.running.iter().any(|running| {
            running.id == id
                && matches!(&running.function, RunningFunction::RgbMatrix(matrix) if matrix.is_flashing())
        })
    }

    /// `Function::start` (master): enfileira; o dreno roda `preRun` + `write` no
    /// fim da fase de funções do tick (mesmo tick se o comando veio da borda).
    pub fn start_function(&mut self, id: u32) -> bool {
        if self.is_running(id) {
            return true; // fonte duplicada: a função continua (fork)
        }
        let known = self.scene_defs.contains_key(&id)
            || self.matrix_defs.contains_key(&id)
            || self.collection_defs.contains_key(&id)
            || self.chaser_defs.contains_key(&id)
            || self.efx_defs.contains_key(&id);
        if !known {
            return false;
        }
        // UPDATE rápido (E1): a última cena disparada pelo operador vira alvo.
        if self.scene_defs.contains_key(&id) {
            self.active_edit_target = Some(id);
        }
        self.start_queue.push(id);
        true
    }

    /// Última cena disparada pelo operador (alvo do UPDATE rápido, E1).
    pub fn active_edit_target(&self) -> Option<u32> {
        self.active_edit_target
    }

    /// `Function::stop(master)`: tira da fila ou marca o stop — o `postRun`
    /// (fade-out) roda na fase de funções do próximo tick.
    pub fn stop_function(&mut self, id: u32) {
        if let Some(index) = self.start_queue.iter().position(|queued| *queued == id) {
            // shortcut: o fork deixa a fila drenar e a função roda um tick antes
            // de parar; remover direto só difere para start+stop no mesmo lote.
            self.start_queue.remove(index);
            return;
        }
        if let Some(running) = self.running.iter_mut().find(|running| running.id == id) {
            running.stopped = true;
        }
    }

    /// Panic (`stopAllFunctions`).
    pub fn stop_all(&mut self) {
        self.start_queue.clear(); // shortcut: o fork drena a fila mesmo no panic
        for running in &mut self.running {
            running.stopped = true;
        }
    }

    fn start_flash(&mut self, id: u32, overrides: bool, force_ltp: bool) {
        if self.is_flashing(id) {
            return;
        }
        // Matriz: `flash` liga a flag e `start(master)` põe na lista — o write do
        // tick marca os canais com `Flashing`/`ForceLTP`/`Override` (f13b §6.3).
        let is_matrix = self.running.iter().any(|running| {
            running.id == id && matches!(running.function, RunningFunction::RgbMatrix(_))
        });
        if is_matrix {
            if let Some(running) = self.running.iter_mut().find(|running| running.id == id) {
                if let RunningFunction::RgbMatrix(matrix) = &mut running.function {
                    matrix.flash(overrides, force_ltp);
                }
            }
            return;
        }
        if let Some(template) = self.matrix_defs.get(&id) {
            let mut matrix = template.clone();
            matrix.flash(overrides, force_ltp);
            let ok = matrix.pre_run(&mut self.doc);
            let wrote = ok && matrix.write(&mut self.doc, self.beat_clock.beat_ms(), TICK_MS);
            self.running.push(Running {
                id,
                function: RunningFunction::RgbMatrix(matrix),
                stopped: !wrote,
            });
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
        // Matriz: `unFlash` desliga a flag e para (postRun/fade-out no próximo tick).
        let is_matrix = self.running.iter().any(|running| {
            running.id == id && matches!(running.function, RunningFunction::RgbMatrix(_))
        });
        if is_matrix {
            if let Some(running) = self.running.iter_mut().find(|running| running.id == id) {
                if let RunningFunction::RgbMatrix(matrix) = &mut running.function {
                    matrix.unflash();
                }
                running.stopped = true;
            }
            return;
        }
        if let Some(index) = self
            .flashing
            .iter()
            .position(|(flashing_id, _)| *flashing_id == id)
        {
            let (_, mut scene) = self.flashing.remove(index);
            scene.unflash(&mut self.doc);
        }
    }

    /// Um frame: funções (`write` + dreno da fila) → sources → universos.
    /// Devolve o `hasChanged` por universo (o `dataChanged` do patch de saída).
    pub fn tick(&mut self, elapsed_ms: u32) -> Vec<bool> {
        // A batida nasce no início do tick e vale para ele (f3a §2).
        self.beat = self.beat_clock.tick(elapsed_ms);
        self.timer_tick_functions();
        self.run_sources();
        let mut changed: Vec<bool> = self
            .doc
            .universes_mut()
            .iter_mut()
            .map(|universe| universe.process_faders(elapsed_ms))
            .collect();
        self.apply_temp_faders(&mut changed);
        self.sync_button_states();
        changed
    }

    /// `timerTickFunctions` (`mastertimer.cpp:227-316`): a passada repete enquanto
    /// alguma função for parada (o postRun de uma coleção pode parar filhos que
    /// ainda não passaram na lista).
    fn timer_tick_functions(&mut self) {
        let mut first_iteration = true;
        let mut stopped_a_function = true;
        while stopped_a_function {
            stopped_a_function = false;
            let mut remove: Vec<usize> = Vec::new();
            {
                let running = &mut self.running;
                let doc = &mut self.doc;
                let scene_defs = &self.scene_defs;
                let matrix_defs = &self.matrix_defs;
                let beat = self.beat;
                let beat_ms = self.beat_clock.beat_ms();
                let speed_master = self.speed_master;
                let size_master = self.size_master;
                for index in 0..running.len() {
                    let entry = &mut running[index];
                    let id = entry.id;
                    // Speed/Size Masters (E3): aplicados aos geradores dinâmicos.
                    match &mut entry.function {
                        RunningFunction::Efx(run) => {
                            run.set_speed_multiplier(speed_master);
                            run.set_size_multiplier(size_master);
                        }
                        RunningFunction::RgbMatrix(matrix) => {
                            let base = matrix_defs
                                .get(&id)
                                .map(|template| template.speed_multiplier)
                                .unwrap_or(1.0);
                            matrix.speed_multiplier = base * speed_master;
                            matrix.paused = speed_master <= 0.0;
                        }
                        RunningFunction::Chaser(run) => {
                            run.set_speed_multiplier(speed_master);
                        }
                        _ => {}
                    }
                    if entry.stopped {
                        remove.push(index);
                        stopped_a_function = true;
                    } else if first_iteration
                        && !write_running(&mut entry.function, doc, scene_defs, beat, beat_ms)
                    {
                        entry.stopped = true; // `stop(master)` durante o write
                    }
                }
            }
            if !remove.is_empty() {
                let mut removed: Vec<Running> = Vec::new();
                for &index in remove.iter().rev() {
                    removed.push(self.running.remove(index));
                }
                removed.reverse(); // postRun na ordem da lista (fork)
                for entry in removed {
                    self.post_run_entry(entry);
                }
            }
            first_iteration = false;
        }
        self.drain_start_queue();
    }

    /// `Collection::postRun` + `Function::postRun`/`Scene::stop` da entrada.
    fn post_run_entry(&mut self, entry: Running) {
        let id = entry.id;
        let mut children: Vec<u32> = Vec::new();
        match entry.function {
            RunningFunction::Scene(mut scene) => scene.stop(&mut self.doc),
            RunningFunction::RgbMatrix(mut matrix) => matrix.post_run(&mut self.doc),
            RunningFunction::Collection(mut run) => {
                children = std::mem::take(&mut run.running_children)
            }
            RunningFunction::Chaser(mut run) => run.post_run(&mut self.doc),
            RunningFunction::Efx(mut run) => run.post_run(&mut self.doc),
        }
        // `slotChildStopped`: nenhuma coleção segura um filho já parado.
        for running in &mut self.running {
            if let RunningFunction::Collection(run) = &mut running.function {
                run.running_children.retain(|&child| child != id);
            }
        }
        // `stop(functionParent())` do `Collection::postRun` (v1: fonte única).
        for child in children {
            if let Some(target) = self.running.iter_mut().find(|running| running.id == child) {
                target.stopped = true;
            }
        }
    }

    /// O dreno da fila (`mastertimer.cpp:286-312`): `preRun` + `write` + append.
    /// Os filhos de uma coleção entram na fila durante o dreno e caem nele mesmo.
    fn drain_start_queue(&mut self) {
        while !self.start_queue.is_empty() {
            let queue = std::mem::take(&mut self.start_queue);
            for id in queue {
                self.prepare_and_push(id);
            }
        }
    }

    fn prepare_and_push(&mut self, id: u32) {
        if self.running.iter().any(|running| running.id == id) {
            return; // o `start` já descarta fonte duplicada
        }
        if let Some(template) = self.scene_defs.get(&id) {
            let mut scene = template.clone();
            scene.write(&mut self.doc);
            self.running.push(Running {
                id,
                function: RunningFunction::Scene(scene),
                stopped: false,
            });
            return;
        }
        if let Some(template) = self.matrix_defs.get(&id) {
            let mut matrix = template.clone();
            let ok = matrix.pre_run(&mut self.doc);
            let wrote = ok && matrix.write(&mut self.doc, self.beat_clock.beat_ms(), TICK_MS);
            self.running.push(Running {
                id,
                function: RunningFunction::RgbMatrix(matrix),
                stopped: !wrote,
            });
            return;
        }
        if let Some(template) = self.collection_defs.get(&id) {
            let children = template.steps.clone();
            self.running.push(Running {
                id,
                function: RunningFunction::Collection(CollectionRun {
                    running_children: children.clone(),
                }),
                stopped: false,
            });
            for child in children {
                self.start_queue.push(child); // `Collection::preRun`
            }
            return;
        }
        if let Some(template) = self.efx_defs.get(&id) {
            let mut run = EfxRun::new(template.clone());
            let wrote = run.write(&mut self.doc, self.beat_clock.beat_ms(), TICK_MS);
            self.running.push(Running {
                id,
                function: RunningFunction::Efx(run),
                stopped: !wrote,
            });
            return;
        }
        if let Some(template) = self.chaser_defs.get(&id) {
            let mut run = ChaserRun::new(template.clone());
            // O dreno do fork dá o primeiro `write` no mesmo tick (a cena já faz
            // isso via `Scene::write` no `prepare_and_push`).
            let wrote = run.write(&mut self.doc, &self.scene_defs, self.beat, TICK_MS);
            self.running.push(Running {
                id,
                function: RunningFunction::Chaser(run),
                stopped: !wrote,
            });
        }
    }

    fn run_sources(&mut self) {
        self.run_console_faders();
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
        // Simple Desk: override por canal (DMXSource do fork, prioridade máxima).
        self.simple_desk_tick();
        // Programmer do console: camada de override logo abaixo do Simple Desk.
        self.programmer_tick();
        // Masters de grupo (bancadas): máscara depois de funções/programmer.
        self.group_master_tick();
        // LOCATE/TESTAR: camada de teste por cima de tudo.
        self.locate_tick();
    }

    fn set_function_intensity(&mut self, id: u32, intensity: f64) {
        let doc = &mut self.doc;
        if let Some(running) = self.running.iter_mut().find(|running| running.id == id) {
            match &mut running.function {
                RunningFunction::Scene(scene) => scene.set_intensity(doc, intensity),
                RunningFunction::RgbMatrix(matrix) => matrix.set_intensity(doc, intensity),
                RunningFunction::Collection(_) => {} // v1: não propaga aos filhos
                RunningFunction::Chaser(_) => {}     // idem (o Cue List traz o fader)
                RunningFunction::Efx(run) => run.set_intensity(doc, intensity),
            }
        }
        if let Some(template) = self.scene_defs.get_mut(&id) {
            template.intensity = intensity;
        }
        if let Some(template) = self.matrix_defs.get_mut(&id) {
            template.intensity = intensity;
        }
    }

    /// Estados Inactive/Monitoring/Active do botão (spec §3.3): Toggle
    /// acompanha a função; iniciada por outro caminho → Monitoring.
    fn sync_button_states(&mut self) {
        let mut states: Vec<(u32, ButtonState)> = Vec::new();
        for button in &self.vc.buttons {
            if button.action != ButtonAction::Toggle {
                continue;
            }
            let Some(function) = button.function else {
                continue;
            };
            let running = self.is_running(function);
            states.push((
                button.id,
                if !running {
                    ButtonState::Inactive
                } else if button.state == ButtonState::Active {
                    ButtonState::Active
                } else {
                    ButtonState::Monitoring
                },
            ));
        }
        for (id, state) in states {
            if let Some(button) = self.vc.button_mut(id) {
                button.state = state;
            }
        }
    }

    // ── Comandos (borda do tick) ────────────────────────────────────────────

    /// `widget.set_value` (0–255 cru): Level faz clamp em Low/High; Playback
    /// arma o contador de 5; GlobalTransition alimenta o `Doc` (spec §2/V7).
    /// Em Design os widgets da VC não escrevem (fork: `vcbutton.cpp:717`, etc.).
    pub fn vc_set_slider_value(&mut self, id: u32, value: u8) {
        if self.mode == Mode::Design {
            return;
        }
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
        if self.mode == Mode::Design {
            return;
        }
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
        if self.mode == Mode::Design {
            return;
        }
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
        if self.mode == Mode::Design {
            return;
        }
        if let Some(dial) = self.vc.speed_dial_mut(id) {
            dial.value = ms;
        }
        self.apply_speed_dial(id);
    }

    /// `widget.preset {preset_id}`: preset relativo muda o `Factor`; preset
    /// fixo seta o valor absoluto do dial.
    pub fn vc_speeddial_preset(&mut self, id: u32, preset_id: u32) {
        if self.mode == Mode::Design {
            return;
        }
        let preset = self.vc.speed_dial(id).and_then(|dial| {
            dial.presets
                .iter()
                .find(|preset| preset.id == preset_id)
                .copied()
        });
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
            if let Some(template) = self.matrix_defs.get_mut(&entry.function) {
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
            if let Some(running) = self
                .running
                .iter_mut()
                .find(|running| running.id == entry.function)
            {
                match &mut running.function {
                    RunningFunction::Scene(scene) => {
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
                    RunningFunction::RgbMatrix(matrix) => {
                        if let Some(value) = fade_in {
                            matrix.fade_in = value;
                        }
                        if let Some(value) = fade_out {
                            matrix.fade_out = value;
                        }
                        if let Some(value) = duration {
                            matrix.duration = value;
                        }
                    }
                    RunningFunction::Collection(_) => {}
                    RunningFunction::Chaser(_) => {}
                    RunningFunction::Efx(_) => {}
                }
            }
        }
    }

    /// Passo corrente de um chaser rodando (UI/diagnóstico).
    pub fn chaser_step(&self, id: u32) -> Option<i32> {
        self.running
            .iter()
            .find_map(|running| match &running.function {
                RunningFunction::Chaser(run) if running.id == id => Some(run.current_step_index()),
                _ => None,
            })
    }

    /// `chaser.goto` (editor em painel): toca o passo `index` — inicia o cue
    /// list se estiver parado. O `SetStep` do runner entra no próximo `write`.
    pub fn set_chaser_step(&mut self, id: u32, index: usize) -> Result<(), String> {
        let Some(template) = self.chaser_defs.get(&id) else {
            return Err(format!("cue list {id} não existe"));
        };
        if index >= template.steps.len() {
            return Err(format!("passo {} não existe", index + 1));
        }
        if !self.is_running(id) {
            self.start_function(id);
            self.drain_start_queue();
        }
        let Some(running) = self.running.iter_mut().find(|running| running.id == id) else {
            return Err(format!("cue list {id} não iniciou"));
        };
        let RunningFunction::Chaser(run) = &mut running.function else {
            return Err(format!("função {id} não é cue list"));
        };
        run.set_step_index(index, FadeControl::FromFunction);
        Ok(())
    }

    /// Template da cena (leitura — protocolo e testes).
    pub fn scene_template(&self, id: u32) -> Option<&Scene> {
        self.scene_defs.get(&id)
    }

    /// Template da matriz (leitura — protocolo e testes).
    pub fn matrix_template(&self, id: u32) -> Option<&RgbMatrix> {
        self.matrix_defs.get(&id)
    }

    // ── Edição (F2): o host aplica no `Workspace` e chama daqui ────────────

    /// Recarrega o template de cena (valores/velocidades editados). Se a cena
    /// está rodando, os valores novos entram nos faders existentes sem parar
    /// (UPDATE rápido/E1 — a saída não pisca).
    pub fn reload_scene(&mut self, element: &crate::xml::Element) {
        if let Some(scene) = Scene::from_element(element) {
            self.remember_function(scene.id, scene.name.clone(), "Scene");
            let id = scene.id;
            let values = scene.values().to_vec();
            self.scene_defs.insert(id, scene);
            let doc = &mut self.doc;
            if let Some(running) = self.running.iter_mut().find(|running| running.id == id) {
                if let RunningFunction::Scene(scene) = &mut running.function {
                    scene.update_values(doc, &values);
                }
            }
            self.refresh_speed_base(id);
        }
    }

    /// Recarrega o template de matriz (propriedades/cores/velocidades). Se a
    /// matriz está rodando, os campos editáveis entram no run **sem** resetar o
    /// motor (issue 01: fase/passo/elapsed ficam).
    pub fn reload_matrix(&mut self, element: &crate::xml::Element, scripts: &ScriptCache) {
        if let Some(matrix) = RgbMatrix::from_element(element, scripts) {
            let id = matrix.id;
            self.remember_function(id, matrix.name.clone(), "RGBMatrix");
            self.matrix_defs.insert(id, matrix);
            let group = self.matrix_defs.get(&id).map(|matrix| matrix.fixture_group);
            let size =
                group.and_then(|group| self.doc.fixture_group(group).map(|group| group.size));
            if let Some(running) = self.running.iter_mut().find(|running| running.id == id) {
                if let RunningFunction::RgbMatrix(run) = &mut running.function {
                    if let Some(template) = self.matrix_defs.get(&id) {
                        run.apply_edits_from(template, size);
                    }
                }
            }
            self.refresh_speed_base(id);
        }
    }

    /// Recarrega só os grupos de fixtures (create/set_fixtures/delete/rename):
    /// o `Doc` é o que o `programmer_select` e o RGBMatrix consultam.
    pub fn reload_fixture_groups(&mut self, workspace: &Workspace) {
        self.doc.set_fixture_groups(
            workspace
                .engine
                .fixture_groups
                .iter()
                .map(crate::doc::fixture_group_from_element)
                .collect(),
        );
    }

    /// Recarrega o template de Collection (E7).
    pub fn reload_collection(&mut self, element: &crate::xml::Element) {
        if let Some(collection) = Collection::from_element(element) {
            self.remember_function(collection.id, collection.name.clone(), "Collection");
            self.collection_defs.insert(collection.id, collection);
        }
    }

    /// Recarrega o template de EFX (algoritmo/geometria/velocidades).
    pub fn reload_efx(&mut self, element: &crate::xml::Element) {
        if let Some(efx) = Efx::from_element(element) {
            self.remember_function(efx.id, efx.name.clone(), "EFX");
            self.efx_defs.insert(efx.id, efx);
        }
    }

    /// Template do EFX (leitura — protocolo/editor).
    pub fn efx_template(&self, id: u32) -> Option<&Efx> {
        self.efx_defs.get(&id)
    }

    /// Recarrega o template de um cue list editado (nome/tempos/passos).
    pub fn reload_chaser(&mut self, element: &crate::xml::Element) {
        if let Some(chaser) = Chaser::from_element(element) {
            self.remember_function(chaser.id, chaser.name.clone(), "Chaser");
            self.chaser_defs.insert(chaser.id, chaser);
        }
    }

    /// Template do cue list (leitura — protocolo/editor).
    pub fn chaser_template(&self, id: u32) -> Option<&Chaser> {
        self.chaser_defs.get(&id)
    }

    /// Esquece um template (função apagada).
    pub fn forget_function(&mut self, id: u32) {
        self.function_info.retain(|(info_id, _, _)| *info_id != id);
        self.scene_defs.remove(&id);
        self.matrix_defs.remove(&id);
        self.collection_defs.remove(&id);
        self.chaser_defs.remove(&id);
        self.efx_defs.remove(&id);
    }

    /// Mantém o snapshot de `function_info` em dia depois de criar/renomear
    /// (antes ele só era montado no construtor — `functions.list` ficava velho).
    fn remember_function(&mut self, id: u32, name: String, kind: &'static str) {
        match self
            .function_info
            .iter_mut()
            .find(|(info_id, _, _)| *info_id == id)
        {
            Some((_, info_name, _)) => *info_name = name,
            None => self.function_info.push((id, name, kind.to_string())),
        }
    }

    /// Recarrega a VC inteira (geometria é lida do XML; a semântica re-instancia).
    pub fn reload_vc(&mut self, element: &crate::xml::Element) {
        self.vc = crate::vc::VirtualConsole::from_element(element);
    }

    /// Atualiza a função de um widget sem re-instanciar a VC (F2).
    pub fn vc_set_widget_function(&mut self, id: u32, function: Option<u32>) {
        for button in &mut self.vc.buttons {
            if button.id == id {
                button.function = function;
                return;
            }
        }
        for slider in &mut self.vc.sliders {
            if slider.id == id {
                if let SliderMode::Playback { function: current } = &mut slider.mode {
                    *current = function.unwrap_or(u32::MAX);
                }
                return;
            }
        }
    }

    /// Preview do editor (F2): roda o algoritmo numa fase, sem tocar faders
    /// (`RGBMatrix::previewMap`, `rgbmatrix.cpp:331-359`).
    pub fn preview_matrix(
        &mut self,
        id: u32,
        phase: f64,
        step: Option<i32>,
    ) -> Option<(u32, u32, Vec<Vec<u32>>)> {
        let size = self
            .matrix_defs
            .get(&id)
            .and_then(|matrix| self.doc.fixture_group(matrix.fixture_group))
            .map(|group| group.size)?;
        let matrix = self.matrix_defs.get_mut(&id)?;
        // O fork calcula `m_stepsCount` no load (`setFixtureGroup`/`setAlgorithm`);
        // aqui o template só o recalcula no `preRun` — o preview faz o mesmo.
        matrix.refresh_steps_count(size.0, size.1);
        let step = step.unwrap_or(if matrix.backward {
            matrix.steps_count().saturating_sub(1)
        } else {
            0
        });
        let mut map = Vec::new();
        matrix.preview_map(size, phase, step, &mut map);
        Some((size.0, size.1, map))
    }

    /// Matriz rodando (fase/`stepIndex` para testes e diagnóstico).
    pub fn running_matrix(&self, id: u32) -> Option<&RgbMatrix> {
        self.running
            .iter()
            .find(|running| running.id == id)
            .and_then(|running| match &running.function {
                RunningFunction::RgbMatrix(matrix) => Some(matrix),
                _ => None,
            })
    }

    /// Issue 04: `(paused, velocidade efetiva)` da matriz — do run quando ela
    /// roda (base × Speed Master, já aplicado por tick) e do template × master
    /// quando está parada.
    pub fn matrix_effective_speed(&self, id: u32) -> Option<(bool, f64)> {
        if let Some(matrix) = self.running_matrix(id) {
            return Some((matrix.paused, matrix.speed_multiplier));
        }
        let base = self.matrix_defs.get(&id)?.speed_multiplier;
        Some((self.speed_master <= 0.0, base * self.speed_master))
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
    /// Aplica `setBlackout`; `bpm` é o gerador de batidas interno (issue 19).
    pub fn set_bpm(&mut self, bpm: u32) {
        self.beat_clock.enabled = bpm > 0;
        self.beat_clock.bpm = bpm;
    }

    /// BPM corrente (0 = sem gerador).
    pub fn bpm(&self) -> u32 {
        if self.beat_clock.enabled {
            self.beat_clock.bpm
        } else {
            0
        }
    }

    pub fn set_blackout(&mut self, on: bool) {
        self.blackout = on;
    }

    /// Blind do console: a saída Art-Net é congelada (quem decide é o host).
    pub fn set_blind(&mut self, on: bool) {
        self.blind = on;
    }

    pub fn output_for(&self, universe: usize) -> &[u8] {
        if self.blackout {
            self.doc.universes()[universe].blackout_output()
        } else if let Some(buffer) = self
            .temp_output
            .get(universe)
            .filter(|buffer| !buffer.is_empty())
        {
            buffer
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

/// `write()` da função do tick; `false` = `stop(master)` pedido no meio do write.
fn write_running(
    function: &mut RunningFunction,
    doc: &mut Doc,
    scenes: &HashMap<u32, Scene>,
    beat: bool,
    beat_ms: u32,
) -> bool {
    match function {
        RunningFunction::Scene(scene) => {
            scene.write(doc); // só a primeira write cria faders (fork)
            true
        }
        RunningFunction::RgbMatrix(matrix) => matrix.write(doc, beat_ms, TICK_MS),
        // `Collection::write` para quando todos os filhos pararam.
        RunningFunction::Collection(run) => !run.running_children.is_empty(),
        RunningFunction::Chaser(run) => run.write(doc, scenes, beat, TICK_MS),
        RunningFunction::Efx(run) => run.write(doc, beat_ms, TICK_MS),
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
    use std::path::PathBuf;

    const MINILED: &str = include_str!("../testdata/Generic-MiniLED.qxf");
    const LEGACY: &str = include_str!("../testdata/Legacy.qxw");
    const FIXTURE: &str = "<Fixture><Manufacturer>Generic</Manufacturer><Model>MiniLED</Model><Mode>6ch</Mode><ID>0</ID><Name>F</Name><Universe>0</Universe><Address>0</Address><Channels>6</Channels></Fixture>";

    fn defs() -> FixtureDefCache {
        let def = FixtureDef::load(MINILED).unwrap();
        let mut cache = FixtureDefCache::new();
        cache.insert(("Generic".to_string(), "MiniLED".to_string()), def);
        cache
    }

    fn scripts() -> ScriptCache {
        ScriptCache::load_dirs(&[PathBuf::from("testdata")])
    }

    fn make_timer(functions: &str, vc: &str) -> MasterTimer {
        let xml = format!(
            "<?xml version=\"1.0\"?>\n<!DOCTYPE Workspace>\n<Workspace xmlns=\"x\"><Engine><InputOutputMap><Universe Name=\"U1\" ID=\"0\"/></InputOutputMap>{FIXTURE}{functions}</Engine><VirtualConsole>{vc}</VirtualConsole></Workspace>"
        );
        let workspace = Workspace::load(&xml).unwrap();
        let mut timer = MasterTimer::new(&workspace, &defs(), &scripts());
        timer.set_mode(Mode::Operate); // operação (Design gateia os widgets)
        timer
    }

    /// Issue 07: o efeito inline do programmer anda a cada tick e escreve na
    /// saída (RGB do MiniLED, que não tem Pan/Tilt).
    #[test]
    fn programmer_effect_moves_channels_on_output() {
        let mut timer = make_timer("", "");
        timer.programmer_select(&[0], &[], false).unwrap();
        timer.programmer_set_effect(ProgrammerEffect {
            kind: "color_pulse".into(),
            size: 100.0,
            speed: 4.0,
            phase: 0.0,
            direction: "Forward".into(),
        });
        let mut samples = Vec::new();
        for _ in 0..8 {
            timer.tick(20);
            samples.push((channel(&timer, 2), channel(&timer, 3), channel(&timer, 4)));
        }
        assert!(
            samples.iter().any(|sample| *sample != samples[0]),
            "o efeito muda a cor a cada tick: {samples:?}"
        );
        assert!(
            samples
                .iter()
                .any(|(red, green, blue)| *red > 0 || *green > 0 || *blue > 0),
            "a cor do efeito sai na saída: {samples:?}"
        );
    }

    /// Chaser dentro do timer: start para a função, passos avançam no tick e o
    /// fim do SingleShot para sozinho (com o fade-out).
    #[test]
    fn chaser_runs_on_the_timer() {
        let timer = make_timer(
            "<Function ID=\"0\" Type=\"Scene\" Name=\"A\"><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"0\"/><FixtureVal ID=\"0\">0,255</FixtureVal></Function>\
             <Function ID=\"1\" Type=\"Scene\" Name=\"B\"><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"0\"/><FixtureVal ID=\"0\">0,100</FixtureVal></Function>\
             <Function ID=\"10\" Type=\"Chaser\" Name=\"C\"><Tempo>Time</Tempo><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"0\"/><Direction>Forward</Direction><RunOrder>SingleShot</RunOrder><SpeedModes FadeIn=\"Common\" FadeOut=\"Common\" Duration=\"PerStep\"/><Step Number=\"0\" FadeIn=\"0\" Hold=\"40\" FadeOut=\"0\">0</Step><Step Number=\"1\" FadeIn=\"0\" Hold=\"40\" FadeOut=\"0\">1</Step></Function>",
            "",
        );
        let mut timer = timer;
        assert!(timer.start_function(10));
        timer.tick(20); // passo 0 (elapsed 20)
        assert_eq!(channel(&timer, 0), 255);
        timer.tick(20); // elapsed 40
        timer.tick(20); // fecha o 0 → passo 1
        assert_eq!(channel(&timer, 0), 100);
        timer.tick(20);
        timer.tick(20); // fecha o 1 → SingleShot termina
        timer.tick(20); // postRun (stop com fade)
        assert!(!timer.is_running(10));
        timer.tick(20);
        assert_eq!(channel(&timer, 0), 0, "fade-out do fim");
    }

    /// `chaser.goto` (editor em painel): inicia parado no passo pedido, troca
    /// de passo rodando e recusa índice/ID inexistente.
    #[test]
    fn chaser_goto_starts_and_jumps_steps() {
        let mut timer = make_timer(
            "<Function ID=\"0\" Type=\"Scene\" Name=\"A\"><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"0\"/><FixtureVal ID=\"0\">0,255</FixtureVal></Function>\
             <Function ID=\"1\" Type=\"Scene\" Name=\"B\"><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"0\"/><FixtureVal ID=\"0\">0,100</FixtureVal></Function>\
             <Function ID=\"10\" Type=\"Chaser\" Name=\"C\"><Tempo>Time</Tempo><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"0\"/><Direction>Forward</Direction><RunOrder>Loop</RunOrder><SpeedModes FadeIn=\"Common\" FadeOut=\"Common\" Duration=\"PerStep\"/><Step Number=\"0\" FadeIn=\"0\" Hold=\"40\" FadeOut=\"0\">0</Step><Step Number=\"1\" FadeIn=\"0\" Hold=\"40\" FadeOut=\"0\">1</Step></Function>",
            "",
        );
        assert!(!timer.is_running(10));
        timer.set_chaser_step(10, 1).expect("inicia no passo 2");
        assert!(timer.is_running(10));
        timer.tick(20); // o pending SetStep entra no primeiro write
        assert_eq!(timer.chaser_step(10), Some(1));
        assert_eq!(channel(&timer, 0), 100);

        timer.set_chaser_step(10, 0).expect("volta ao passo 1");
        timer.tick(20);
        assert_eq!(timer.chaser_step(10), Some(0));
        assert_eq!(channel(&timer, 0), 255);

        assert!(timer.set_chaser_step(10, 9).is_err());
        assert!(timer.set_chaser_step(99, 0).is_err());
    }

    /// Chaser em Beats: passos contam batidas (o cenário do gate, com os mesmos
    /// números) e um print do passo por tick para conferir contra o oráculo.
    #[test]
    fn chaser_beats_step_timing() {
        let xml = "<?xml version=\"1.0\"?>\n<!DOCTYPE Workspace>\n<Workspace xmlns=\"x\"><Engine><InputOutputMap><BeatGenerator BeatType=\"Internal\" BPM=\"150\"/><Universe Name=\"U1\" ID=\"0\"/></InputOutputMap>".to_string()
            + FIXTURE
            + "<Function ID=\"21\" Type=\"Scene\" Name=\"A\"><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"0\"/><FixtureVal ID=\"0\">0,10,2,0</FixtureVal></Function>\
               <Function ID=\"22\" Type=\"Scene\" Name=\"B\"><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"0\"/><FixtureVal ID=\"0\">0,200,2,255</FixtureVal></Function>\
               <Function ID=\"23\" Type=\"Scene\" Name=\"C\"><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"0\"/><FixtureVal ID=\"0\">0,255,2,0</FixtureVal></Function>\
               <Function ID=\"24\" Type=\"Chaser\" Name=\"Ch\"><Tempo>Beats</Tempo><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"1000\"/><Direction>Forward</Direction><RunOrder>Loop</RunOrder><SpeedModes FadeIn=\"PerStep\" FadeOut=\"PerStep\" Duration=\"PerStep\"/>\
               <Step Number=\"0\" FadeIn=\"1000\" Hold=\"2000\" FadeOut=\"500\">21</Step>\
               <Step Number=\"1\" FadeIn=\"0\" Hold=\"1000\" FadeOut=\"1000\">22</Step>\
               <Step Number=\"2\" FadeIn=\"500\" Hold=\"1500\" FadeOut=\"0\">23</Step></Function></Engine></Workspace>";
        let workspace = Workspace::load(&xml).unwrap();
        let mut timer = MasterTimer::new(&workspace, &defs(), &scripts());
        timer.set_mode(Mode::Operate);
        assert!(timer.start_function(24));
        let mut events: Vec<(u64, i32)> = Vec::new();
        let mut previous = None;
        for tick in 1..=200u64 {
            timer.tick(20);
            if let Some(step) = timer.chaser_step(24) {
                if previous != Some(step) {
                    events.push((tick, step));
                    previous = Some(step);
                }
            }
        }
        // A = 3000 milli-beats = 3 batidas (60 ticks), B = 1000 (20), C = 2000 (40).
        assert_eq!(
            events.iter().take(5).cloned().collect::<Vec<_>>(),
            vec![(1, 0), (60, 1), (80, 2), (120, 0), (180, 1)],
            "troca de passo fora da grade das batidas: {events:?}"
        );
    }

    /// `<BeatGenerator Internal BPM>`: batida a cada 60000/BPM ms, com carrego.
    #[test]
    fn beat_clock_internal() {
        let mut clock = BeatClock {
            enabled: true,
            bpm: 150, // 400 ms
            timer_ms: 0,
        };
        let mut beats = 0;
        for _ in 0..20 {
            if clock.tick(20) {
                beats += 1;
            }
        }
        assert_eq!(beats, 1, "400 ms = 20 ticks");
        // Um tick atrasado (dt de 25) carrega o delta para o próximo.
        let mut offset_clock = BeatClock {
            enabled: true,
            bpm: 150,
            timer_ms: 0,
        };
        assert!(!offset_clock.tick(395));
        assert!(offset_clock.tick(25)); // 420 ≥ 400, carrega 20
        for _ in 0..18 {
            assert!(!offset_clock.tick(20));
        }
        assert!(offset_clock.tick(20), "o delta de 20 correu a grade");
    }

    fn corpus_timer() -> MasterTimer {
        let workspace = Workspace::load(LEGACY).unwrap();
        let mut timer = MasterTimer::new(&workspace, &defs(), &scripts());
        timer.set_mode(Mode::Operate);
        timer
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
        assert!(timer.is_running(0)); // na fila de start
        timer.tick(20);
        assert_eq!(channel(&timer, 5), 200); // canal 5 = White (Intensity/HTP)

        timer.vc_press(20);
        assert!(!timer.is_running(0)); // stop pedido: o postRun cai no tick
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
    /// O start do slider cai na fila do tick e drena no seguinte (fork).
    #[test]
    fn v2_playback_slider_drives_scene_intensity() {
        let mut timer = make_timer(
            "<Function ID=\"3\" Type=\"Scene\" Name=\"S\"><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"0\"/><FixtureVal ID=\"0\">0,200</FixtureVal></Function>",
            "<Slider ID=\"31\" Caption=\"P\"><SliderMode>Playback</SliderMode><Playback><Function ID=\"3\"/></Playback></Slider>",
        );
        timer.vc_set_slider_value(31, 51);
        timer.tick(20); // consome o contador e enfileira
        assert!(timer.is_running(3));
        timer.tick(20); // dreno: preRun + write com a intensidade 0,2
        assert_eq!(channel(&timer, 0), 40); // trunc(200 × 51/255) no morph do CrossFade

        timer.vc_set_slider_value(31, 0);
        timer.tick(20); // consome o 0 e marca o stop (depois da fase de funções)
        assert!(!timer.is_running(3));
        assert_eq!(channel(&timer, 0), 40); // o fade-out ainda não começou
        timer.tick(20); // postRun: fade de 20 ms
        assert_eq!(channel(&timer, 0), 0);
    }

    /// Console: Temp mistura **todos** os canais da cena alvo sobre a saída do
    /// palco; em 0 volta ao palco, sem mexer no que está rodando.
    #[test]
    fn console_temp_fader_crossfades_all_channels() {
        let mut timer = make_timer(
            "<Function ID=\"0\" Type=\"Scene\" Name=\"A\"><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"0\"/><FixtureVal ID=\"0\">0,255,2,255</FixtureVal></Function>\
             <Function ID=\"1\" Type=\"Scene\" Name=\"B\"><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"0\"/><FixtureVal ID=\"0\">0,100,2,0</FixtureVal></Function>\
             <ConsoleFaders><Fader Slot=\"0\" Function=\"0\" Mode=\"temp\"/></ConsoleFaders>",
            "",
        );
        assert!(timer.start_function(1));
        for _ in 0..3 {
            timer.tick(20);
        }
        let base = timer.output_for(0).to_vec();
        assert_eq!((base[0], base[2]), (100, 0));

        assert!(timer.console_fader_value(0, 128));
        timer.tick(20);
        let mixed = timer.output_for(0).to_vec();
        assert_eq!(mixed[0], 178, "dimmer 100 → 255 em 50%");
        assert_eq!(mixed[2], 128, "canal LTP 0 → 255 em 50%");

        assert!(timer.console_fader_value(0, 0));
        timer.tick(20);
        assert_eq!(&timer.output_for(0)[..3], &[100, 0, 0]);

        // Fader vazio recusa o movimento.
        assert!(!timer.console_fader_value(3, 255));
    }

    /// Console: fader de intensidade inicia/para e escala como o Playback.
    #[test]
    fn console_intensity_fader_starts_and_dims() {
        let mut timer = make_timer(
            "<Function ID=\"0\" Type=\"Scene\" Name=\"S\"><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"0\"/><FixtureVal ID=\"0\">0,200</FixtureVal></Function>\
             <ConsoleFaders><Fader Slot=\"0\" Function=\"0\" Mode=\"intensity\"/></ConsoleFaders>",
            "",
        );
        timer.console_fader_value(0, 51);
        timer.tick(20); // enfileira
        assert!(timer.is_running(0));
        timer.tick(20); // dreno: write com a intensidade
        assert_eq!(timer.output_for(0)[0], 40); // trunc(200 × 51/255)

        timer.console_fader_value(0, 0);
        timer.tick(20);
        assert!(!timer.is_running(0));
        timer.tick(20);
        assert_eq!(timer.output_for(0)[0], 0);
    }

    /// Console: fader de velocidade escala fade/duration do template em runtime
    /// (0,25×–4×, 128 = 1×), sem editar o `.qxw`. Issue 05: subir acelera.
    #[test]
    fn console_speed_fader_scales_scene_times() {
        let mut timer = make_timer(
            "<Function ID=\"0\" Type=\"Scene\" Name=\"S\"><Speed FadeIn=\"1000\" FadeOut=\"500\" Duration=\"2000\"/><FixtureVal ID=\"0\">0,255</FixtureVal></Function>\
             <ConsoleFaders><Fader Slot=\"0\" Function=\"0\" Mode=\"speed\"/></ConsoleFaders>",
            "",
        );
        timer.console_fader_value(0, 192); // 2× de velocidade
        timer.tick(20);
        let scene = timer.scene_template(0).unwrap();
        assert_eq!(
            (scene.fade_in, scene.fade_out, scene.duration),
            (500, 250, 1000)
        );

        timer.console_fader_value(0, 64); // 0,5×
        timer.tick(20);
        let scene = timer.scene_template(0).unwrap();
        assert_eq!(
            (scene.fade_in, scene.fade_out, scene.duration),
            (2000, 1000, 4000)
        );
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

    #[test]
    fn programmer_pan_tilt_maps_degrees_to_dmx() {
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
        let xml = "<?xml version=\"1.0\"?>\n<!DOCTYPE Workspace>\n<Workspace xmlns=\"x\"><Engine>\
<InputOutputMap><Universe Name=\"U1\" ID=\"0\"/></InputOutputMap>\
<Fixture><Manufacturer>Test</Manufacturer><Model>Moving</Model><Mode>3ch</Mode><ID>0</ID><Name>M</Name><Universe>0</Universe><Address>0</Address><Channels>3</Channels></Fixture>\
</Engine></Workspace>";
        let workspace = Workspace::load(xml).unwrap();
        let mut defs = FixtureDefCache::new();
        defs.insert(
            ("Test".to_string(), "Moving".to_string()),
            FixtureDef::load(MOVING).unwrap(),
        );
        let mut timer = MasterTimer::new(&workspace, &defs, &scripts());
        timer.set_mode(Mode::Operate);
        timer.programmer_select(&[0], &[], false).unwrap();
        timer.programmer_set_pan_tilt(Some(270.0), Some(135.0));
        for expected in [(0, 0, 127), (0, 1, 255), (0, 2, 127)] {
            assert!(
                timer.programmer_values().contains(&expected),
                "{expected:?}"
            );
        }
        timer.tick(20);
        assert_eq!(timer.output_for(0)[0], 127);
        assert_eq!(timer.output_for(0)[2], 127);
    }

    /// Snapshot de `function_info` acompanha criar/renomear/apagar (bug pré-existente
    /// que escondia a cena criada/gravada do `functions.list`).
    #[test]
    fn reload_scene_updates_function_info() {
        let mut timer = make_timer("", "");
        let mut workspace = Workspace::load(
            "<?xml version=\"1.0\"?>\n<!DOCTYPE Workspace>\n<Workspace xmlns=\"x\"><Engine></Engine></Workspace>",
        )
        .unwrap();
        let id = crate::edit::scene_create(&mut workspace, "Nova");
        let element = workspace
            .engine
            .functions
            .iter()
            .find(|function| function.id() == id)
            .unwrap()
            .element
            .clone();
        timer.reload_scene(&element);
        assert!(
            timer
                .function_info()
                .iter()
                .any(|(info_id, name, kind)| *info_id == id && name == "Nova" && kind == "Scene")
        );

        crate::edit::function_rename(&mut workspace, id, "Renomeada").unwrap();
        let element = workspace
            .engine
            .functions
            .iter()
            .find(|function| function.id() == id)
            .unwrap()
            .element
            .clone();
        timer.reload_scene(&element);
        assert!(
            timer
                .function_info()
                .iter()
                .any(|(info_id, name, _)| *info_id == id && name == "Renomeada")
        );

        timer.forget_function(id);
        assert!(
            !timer
                .function_info()
                .iter()
                .any(|(info_id, _, _)| *info_id == id)
        );
    }

    /// E2b: programmer vence a função e perde para o Simple Desk; clear devolve.
    #[test]
    fn programmer_layer_precedence_and_clear() {
        let mut timer = make_timer(
            "<Function ID=\"0\" Type=\"Scene\" Name=\"A\"><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"0\"/><FixtureVal ID=\"0\">0,200,1,50</FixtureVal></Function>",
            "<Frame><Button ID=\"20\"><Function ID=\"0\"/><Action>Toggle</Action></Button></Frame>",
        );
        timer.vc_press(20);
        timer.tick(20);
        assert_eq!(timer.output_for(0)[0], 200);

        // Programmer (prioridade Override) vence a cena (Auto).
        timer.programmer_set_value(0, 0, 100).unwrap();
        timer.tick(20);
        assert_eq!(timer.output_for(0)[0], 100);

        // Simple Desk (prioridade 3) vence o programmer (1).
        timer.simple_desk_set_channel(0, 0, 33);
        timer.tick(20);
        assert_eq!(timer.output_for(0)[0], 33);

        // Clear do programmer não mexe no desk; soltar o desk devolve a cena.
        timer.programmer_clear_values();
        timer.tick(20);
        assert_eq!(timer.output_for(0)[0], 33);
        timer.simple_desk_reset(0, Some(0));
        timer.tick(20);
        assert_eq!(timer.output_for(0)[0], 200);

        // Validação de fixture/canal.
        assert!(timer.programmer_set_value(99, 0, 1).is_err());
        assert!(timer.programmer_set_value(0, 99, 1).is_err());
        assert!(timer.programmer_select(&[99], &[], false).is_err());
    }

    /// Issue 13: carregar a cena no programmer e o UPDATE devolver só o alterado.
    #[test]
    fn programmer_load_scene_and_update_diff() {
        let mut timer = make_timer(
            "<Function ID=\"0\" Type=\"Scene\" Name=\"A\"><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"0\"/><FixtureVal ID=\"0\">0,200,1,50</FixtureVal></Function>",
            "",
        );
        assert!(timer.programmer_update().is_err()); // sem origem
        assert!(timer.programmer_load_scene(99).is_err());

        timer.programmer_load_scene(0).unwrap();
        assert_eq!(timer.programmer().origin(), Some(0));
        assert_eq!(timer.programmer_values(), vec![(0, 0, 200), (0, 1, 50)]);
        assert_eq!(timer.programmer().selection(), &[0]); // fixtures da cena
        assert!(timer.programmer_update().is_err()); // nada alterado

        timer.programmer_set_value(0, 0, 120).unwrap();
        let (scene, changed) = timer.programmer_update().unwrap();
        assert_eq!(scene, 0);
        assert_eq!(changed, vec![(0, 0, 120)]);

        timer.programmer_commit(&changed);
        assert!(timer.programmer_values().is_empty());
        assert_eq!(timer.programmer().origin(), Some(0)); // segue carregada
        assert!(timer.programmer_update().is_err()); // base já é a nova
        timer.programmer_set_value(0, 0, 120).unwrap();
        assert!(timer.programmer_update().is_err()); // igual à base: não é alteração

        timer.programmer_clear_values();
        assert_eq!(timer.programmer().origin(), None); // CLEAR solta a cena
    }

    /// Issue 30: valores semânticos do drawer por fixture selecionada
    /// (dimmer/RGBW resolvidos; pan/tilt de volta em graus).
    /// Selecionar uma fixture **sem valores** ainda lista os atributos dela no
    /// programmer (páginas por feature group com encoder em 0).
    #[test]
    fn programmer_attribute_pages_list_unstaged_attributes() {
        use crate::fixture_features::Attribute;
        let xml = format!(
            "<?xml version=\"1.0\"?>\n<!DOCTYPE Workspace>\n<Workspace xmlns=\"x\"><Engine><InputOutputMap><Universe Name=\"U1\" ID=\"0\"/></InputOutputMap>{FIXTURE}</Engine></Workspace>"
        );
        let workspace = Workspace::load(&xml).unwrap();
        let mut timer = MasterTimer::new(&workspace, &defs(), &ScriptCache::default());
        timer.programmer_select(&[0], &[], false).unwrap();
        let pages = timer.programmer_attribute_pages();
        let groups: Vec<&str> = pages.iter().map(|page| page.group.as_str()).collect();
        assert!(groups.contains(&"Dimmer"), "{groups:?}");
        assert!(groups.contains(&"Color"), "{groups:?}");
        // Par fixo não tem Pan/Tilt/Zoom/Focus: essas páginas não existem.
        assert!(!groups.contains(&"Position"), "{groups:?}");
        assert!(!groups.contains(&"Beam"), "{groups:?}");
        assert!(!groups.contains(&"Focus"), "{groups:?}");
        assert!(!groups.contains(&"Gobo"), "{groups:?}");
        let dimmer = pages
            .iter()
            .find(|page| page.group.as_str() == "Dimmer")
            .unwrap();
        let master = dimmer
            .attributes
            .iter()
            .find(|attribute| attribute.attribute == Attribute::MasterDimmer)
            .expect("MasterDimmer");
        assert_eq!(master.values, vec![(0, 0, 0.0)]);
    }

    #[test]
    fn programmer_fixture_values_semantic() {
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
        let xml = format!(
            "<?xml version=\"1.0\"?>\n<!DOCTYPE Workspace>\n<Workspace xmlns=\"x\"><Engine><InputOutputMap><Universe Name=\"U1\" ID=\"0\"/></InputOutputMap>{FIXTURE}\
<Fixture><Manufacturer>Test</Manufacturer><Model>Moving</Model><Mode>3ch</Mode><ID>1</ID><Name>M</Name><Universe>0</Universe><Address>10</Address><Channels>3</Channels></Fixture>\
<Function ID=\"0\" Type=\"Scene\" Name=\"A\"><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"0\"/><FixtureVal ID=\"0\">0,150,2,10</FixtureVal></Function>\
</Engine><VirtualConsole></VirtualConsole></Workspace>"
        );
        let workspace = Workspace::load(&xml).unwrap();
        let mut defs = defs();
        defs.insert(
            ("Test".to_string(), "Moving".to_string()),
            FixtureDef::load(MOVING).unwrap(),
        );
        let mut timer = MasterTimer::new(&workspace, &defs, &scripts());

        timer.programmer_select(&[0, 1], &[], false).unwrap();
        timer.programmer_set_dimmer(200);
        timer.programmer_set_color(255, 122, 46, 0);
        timer.programmer_set_pan_tilt(Some(270.0), Some(135.0));

        let values = timer.programmer_fixture_values();
        let led = values.iter().find(|(id, _)| *id == 0).unwrap().1.clone();
        assert_eq!(led.dimmer, Some(200));
        assert_eq!(
            (led.red, led.green, led.blue, led.white),
            (Some(255), Some(122), Some(46), Some(0))
        );
        assert_eq!((led.pan, led.tilt), (None, None)); // LED não tem pan/tilt

        let moving = values.iter().find(|(id, _)| *id == 1).unwrap().1.clone();
        // Pan com LSB volta exato; tilt de 8 bits arredonda (135° → 134°).
        assert_eq!((moving.pan, moving.tilt), (Some(270), Some(134)));
        assert_eq!(moving.dimmer, None);

        // Depois do UPDATE os staged esvaziam: o drawer cai na base da origem.
        timer.programmer_clear_values();
        timer.programmer_load_scene(0).unwrap();
        timer.programmer_commit(&[(0, 0, 180)]);
        let values = timer.programmer_fixture_values();
        let led = values.iter().find(|(id, _)| *id == 0).unwrap().1.clone();
        assert_eq!(led.dimmer, Some(180)); // base (não staged)
        assert_eq!(led.red, Some(10)); // base: canal 2 = 10

        // CLEAR abandona a origem: nada para mostrar (defaults).
        timer.programmer_clear_values();
        let values = timer.programmer_fixture_values();
        assert_eq!(values, vec![(0, ProgrammerFixtureValues::default())]);
    }

    /// Issue 20: o blind de edição tira a camada do programmer do cálculo sem
    /// perder os valores nem o resto do show.
    #[test]
    fn programmer_blind_removes_the_layer_and_returns() {
        let mut timer = make_timer(
            "<Function ID=\"0\" Type=\"Scene\" Name=\"A\"><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"0\"/><FixtureVal ID=\"0\">0,200,1,50</FixtureVal></Function>",
            "<Frame><Button ID=\"20\"><Function ID=\"0\"/><Action>Toggle</Action></Button></Frame>",
        );
        timer.vc_press(20);
        timer.tick(20);
        assert_eq!(timer.output_for(0)[0], 200);

        // Programmer vence a cena.
        timer.programmer_set_value(0, 0, 100).unwrap();
        timer.tick(20);
        assert_eq!(timer.output_for(0)[0], 100);

        // Blind de edição: a camada sai; a cena continua no fio.
        timer.set_programmer_blind(true);
        timer.tick(20);
        assert_eq!(timer.output_for(0)[0], 200);
        assert_eq!(timer.output_for(0)[1], 50);
        assert_eq!(timer.programmer_values(), vec![(0, 0, 100)]); // staged fica

        // Desligar devolve a camada.
        timer.set_programmer_blind(false);
        timer.tick(20);
        assert_eq!(timer.output_for(0)[0], 100);
        assert!(!timer.programmer_blind());
    }

    /// DIMMER/COLOR semânticos: aplicam nos canais certos da seleção.
    #[test]
    fn programmer_semantic_dimmer_and_color() {
        let mut timer = make_timer("", "");
        timer.programmer_select(&[0], &[], false).unwrap();
        timer.programmer_set_dimmer(180);
        assert!(timer.programmer_values().contains(&(0, 0, 180))); // dimmer = canal 0
        timer.programmer_set_color(10, 20, 30, 40);
        for expected in [(0, 2, 10), (0, 3, 20), (0, 4, 30), (0, 5, 40)] {
            assert!(
                timer.programmer_values().contains(&expected),
                "{expected:?}"
            );
        }
        timer.tick(20);
        assert_eq!(timer.output_for(0)[0], 180);
        assert_eq!(timer.output_for(0)[2], 10);
        assert_eq!(timer.output_for(0)[5], 40);
    }

    /// LOCATE/TESTAR vence cena, programmer e Simple Desk (extensão `Locate`).
    #[test]
    fn locate_overrides_show_programmer_and_desk() {
        let mut timer = make_timer(
            "<Function ID=\"0\" Type=\"Scene\" Name=\"A\"><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"0\"/><FixtureVal ID=\"0\">0,200</FixtureVal></Function>",
            "<Frame><Button ID=\"20\"><Function ID=\"0\"/><Action>Toggle</Action></Button></Frame>",
        );
        timer.vc_press(20);
        timer.tick(20);
        assert_eq!(timer.output_for(0)[0], 200);

        timer.set_locate(&[0], true).unwrap();
        timer.tick(20);
        assert_eq!(timer.output_for(0)[0], 255);
        assert_eq!(timer.locate_fixtures(), vec![0]);

        timer.programmer_set_value(0, 0, 10).unwrap();
        timer.tick(20);
        assert_eq!(timer.output_for(0)[0], 255);
        timer.simple_desk_set_channel(0, 0, 33);
        timer.tick(20);
        assert_eq!(timer.output_for(0)[0], 255);

        timer.set_locate(&[0], false).unwrap();
        timer.tick(20);
        assert_eq!(timer.output_for(0)[0], 33); // desk volta a mandar
        timer.simple_desk_reset(0, None);
        timer.tick(20);
        assert_eq!(timer.output_for(0)[0], 10); // programmer
        timer.programmer_clear_values();
        timer.tick(20);
        assert_eq!(timer.output_for(0)[0], 200); // cena

        assert!(timer.set_locate(&[99], true).is_err());
    }

    /// Master por grupo (bancada): máscara depois de funções/programmer; o desk vence.
    #[test]
    fn group_master_masks_the_show() {
        let xml = "<?xml version=\"1.0\"?>\n<!DOCTYPE Workspace>\n<Workspace xmlns=\"x\"><Engine>\
<InputOutputMap><Universe Name=\"U1\" ID=\"0\"/></InputOutputMap>\
<Fixture><Manufacturer>Generic</Manufacturer><Model>MiniLED</Model><Mode>6ch</Mode><ID>0</ID><Name>F</Name><Universe>0</Universe><Address>0</Address><Channels>6</Channels></Fixture>\
<FixtureGroup ID=\"0\"><Name>G</Name><Size X=\"1\" Y=\"1\"/><Head X=\"0\" Y=\"0\" Fixture=\"0\">0</Head></FixtureGroup>\
<Function ID=\"0\" Type=\"Scene\" Name=\"A\"><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"0\"/><FixtureVal ID=\"0\">0,200</FixtureVal></Function>\
</Engine><VirtualConsole><Frame><Button ID=\"20\"><Function ID=\"0\"/><Action>Toggle</Action></Button></Frame></VirtualConsole></Workspace>";
        let workspace = Workspace::load(xml).unwrap();
        let mut timer = MasterTimer::new(&workspace, &defs(), &scripts());
        timer.set_mode(Mode::Operate);
        timer.vc_press(20);
        timer.tick(20);
        assert_eq!(timer.output_for(0)[0], 200);

        timer.set_group_master(0, 128);
        timer.tick(20);
        assert_eq!(timer.output_for(0)[0], 100); // 200 × 128/255

        // O programmer (Override) também é dimmado pela máscara (Flashing).
        timer.programmer_set_value(0, 0, 200).unwrap();
        timer.tick(20);
        assert_eq!(timer.output_for(0)[0], 100);

        // Simple Desk (prioridade 3) vence a máscara.
        timer.simple_desk_set_channel(0, 0, 33);
        timer.tick(20);
        assert_eq!(timer.output_for(0)[0], 33);
        timer.simple_desk_reset(0, Some(0));

        timer.set_group_master(0, 0);
        timer.tick(20);
        assert_eq!(timer.output_for(0)[0], 0);

        timer.set_group_master(0, 255); // 255 = sem master
        assert_eq!(timer.group_master(0), 255);
        timer.tick(20);
        assert_eq!(timer.output_for(0)[0], 200);
    }

    /// E1: fader de playback em modo `group` é um Group Master.
    #[test]
    fn console_group_fader_controls_group_master() {
        let xml = "<?xml version=\"1.0\"?>\n<!DOCTYPE Workspace>\n<Workspace xmlns=\"x\"><Engine>\
<InputOutputMap><Universe Name=\"U1\" ID=\"0\"/></InputOutputMap>\
<Fixture><Manufacturer>Generic</Manufacturer><Model>MiniLED</Model><Mode>6ch</Mode><ID>0</ID><Name>F</Name><Universe>0</Universe><Address>0</Address><Channels>6</Channels></Fixture>\
<FixtureGroup ID=\"0\"><Name>G</Name><Size X=\"1\" Y=\"1\"/><Head X=\"0\" Y=\"0\" Fixture=\"0\">0</Head></FixtureGroup>\
<Function ID=\"0\" Type=\"Scene\" Name=\"A\"><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"0\"/><FixtureVal ID=\"0\">0,200</FixtureVal></Function>\
<ConsoleFaders><Fader Slot=\"0\" Group=\"0\" Mode=\"group\"/></ConsoleFaders>\
</Engine><VirtualConsole><Frame><Button ID=\"20\"><Function ID=\"0\"/><Action>Toggle</Action></Button></Frame></VirtualConsole></Workspace>";
        let workspace = Workspace::load(xml).unwrap();
        let mut timer = MasterTimer::new(&workspace, &defs(), &scripts());
        timer.set_mode(Mode::Operate);
        // O Group Master nasce em 100% (255 = sem master).
        timer.vc_press(20);
        timer.tick(20);
        assert_eq!(timer.output_for(0)[0], 200);

        assert!(timer.console_fader_value(0, 128));
        timer.tick(20);
        assert_eq!(timer.output_for(0)[0], 100); // 200 × 128/255

        assert!(timer.console_fader_value(0, 0));
        timer.tick(20);
        assert_eq!(timer.output_for(0)[0], 0);

        assert!(timer.console_fader_value(0, 255));
        timer.tick(20);
        assert_eq!(timer.output_for(0)[0], 200);
    }

    /// E3: Flash sobe a 255 e restaura o valor anterior no release.
    #[test]
    fn console_fader_flash_saves_and_restores() {
        let xml = "<?xml version=\"1.0\"?>\n<!DOCTYPE Workspace>\n<Workspace xmlns=\"x\"><Engine>\
<InputOutputMap><Universe Name=\"U1\" ID=\"0\"/></InputOutputMap>\
<Fixture><Manufacturer>Generic</Manufacturer><Model>MiniLED</Model><Mode>6ch</Mode><ID>0</ID><Name>F</Name><Universe>0</Universe><Address>0</Address><Channels>6</Channels></Fixture>\
<Function ID=\"0\" Type=\"Scene\" Name=\"A\"><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"0\"/><FixtureVal ID=\"0\">0,200</FixtureVal></Function>\
<ConsoleFaders><Fader Slot=\"0\" Function=\"0\" Mode=\"intensity\"/></ConsoleFaders>\
</Engine><VirtualConsole></VirtualConsole></Workspace>";
        let workspace = Workspace::load(xml).unwrap();
        let mut timer = MasterTimer::new(&workspace, &defs(), &scripts());
        assert!(timer.console_fader_value(0, 100));
        assert_eq!(timer.console_fader_flash(0, true), Some(255));
        assert_eq!(timer.console_faders()[0].value, 255);
        assert_eq!(timer.console_fader_flash(0, false), Some(100));
        assert_eq!(timer.console_faders()[0].value, 100);
        assert_eq!(timer.console_fader_flash(9, true), None);
    }

    /// E1: o UPDATE rápido usa a última cena disparada e limpa os staged.
    #[test]
    fn programmer_update_active_uses_last_started_scene() {
        let mut timer = make_timer(
            "<Function ID=\"0\" Type=\"Scene\" Name=\"A\"><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"0\"/><FixtureVal ID=\"0\">0,200</FixtureVal></Function>",
            "",
        );
        assert!(timer.programmer_update_active(None, true).is_err());

        timer.start_function(0);
        timer.programmer_set_value(0, 0, 123).unwrap();
        let (target, values) = timer.programmer_update_active(None, true).unwrap();
        assert_eq!(target, 0);
        assert_eq!(values, vec![(0, 0, 123)]);

        timer.programmer_commit_active(0, &[(0, 0, 123)]);
        assert!(timer.programmer_values().is_empty());
        assert_eq!(timer.programmer().origin(), Some(0));
        assert_eq!(timer.active_edit_target(), Some(0));
    }

    /// E1: recarregar uma cena rodando aplica os valores novos sem reiniciar
    /// os faders (a saída não pisca quando o programmer é limpo).
    #[test]
    fn reload_scene_updates_running_scene_without_restart() {
        let xml = format!(
            "<?xml version=\"1.0\"?>\n<!DOCTYPE Workspace>\n<Workspace xmlns=\"x\"><Engine><InputOutputMap><Universe Name=\"U1\" ID=\"0\"/></InputOutputMap>{FIXTURE}<Function ID=\"0\" Type=\"Scene\" Name=\"A\"><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"0\"/><FixtureVal ID=\"0\">0,200</FixtureVal></Function></Engine><VirtualConsole></VirtualConsole></Workspace>"
        );
        let workspace = Workspace::load(&xml).unwrap();
        let mut timer = MasterTimer::new(&workspace, &defs(), &scripts());
        timer.set_mode(Mode::Operate);
        timer.start_function(0);
        timer.tick(20);
        assert_eq!(timer.output_for(0)[0], 200);

        let updated = Workspace::load(&xml.replace("0,200", "0,100")).unwrap();
        let element = updated
            .engine
            .functions
            .iter()
            .find(|function| function.id() == 0)
            .unwrap()
            .element
            .clone();
        timer.reload_scene(&element);
        timer.tick(20);
        assert_eq!(timer.output_for(0)[0], 100);
    }

    /// E2: o busk de paleta interpola o fade a cada tick (50 Hz).
    #[test]
    fn palette_live_apply_fades_over_time() {
        let xml = format!(
            "<?xml version=\"1.0\"?>\n<!DOCTYPE Workspace>\n<Workspace xmlns=\"x\"><Engine><InputOutputMap><Universe Name=\"U1\" ID=\"0\"/></InputOutputMap>{FIXTURE}<Palette ID=\"0\" Type=\"Dimmer\" Name=\"D\" Value=\"200\"/></Engine><VirtualConsole></VirtualConsole></Workspace>"
        );
        let workspace = Workspace::load(&xml).unwrap();
        let mut timer = MasterTimer::new(&workspace, &defs(), &scripts());
        timer.set_mode(Mode::Operate);
        let palette = Palette::from_element(
            workspace
                .engine
                .palettes
                .iter()
                .find(|palette| palette.attr("ID") == Some("0"))
                .unwrap(),
        )
        .unwrap();
        timer
            .programmer_apply_palette_live(&palette, &[0], 1000)
            .unwrap();
        timer.tick(20);
        let first = timer.output_for(0)[0];
        assert!(first > 0 && first < 200, "primeiro tick = {first}");
        timer.tick(500);
        let mid = timer.output_for(0)[0];
        assert!(mid > first && mid < 200, "meio do fade = {mid}");
        timer.tick(600);
        assert_eq!(timer.output_for(0)[0], 200);
    }

    /// Seleção por grupo resolve os heads do `FixtureGroup` (corpus Legacy).
    #[test]
    fn programmer_selects_by_group() {
        let workspace = Workspace::load(include_str!("../testdata/Legacy.qxw")).unwrap();
        let mut timer = MasterTimer::new(
            &workspace,
            &crate::doc::FixtureDefCache::new(),
            &ScriptCache::default(),
        );
        // Grupo 0 do Legacy: heads das fixtures 0..=6 e 9.
        timer.programmer_select(&[], &[0], false).unwrap();
        assert_eq!(timer.programmer().selection(), &[0, 1, 2, 3, 4, 5, 6, 9]);
        // Toggle tira as já selecionadas.
        timer.programmer_select(&[3, 1], &[], true).unwrap();
        assert_eq!(timer.programmer().selection(), &[0, 2, 4, 5, 6, 9]);
        assert!(timer.programmer_select(&[], &[99], false).is_err());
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

    /// Design gateia os widgets da VC; Operate roda o autostart (`doc.cpp:358-372`).
    #[test]
    fn design_gates_widgets_and_operate_runs_autostart() {
        let xml = "<?xml version=\"1.0\"?>\n<!DOCTYPE Workspace>\n<Workspace xmlns=\"x\"><Engine Autostart=\"0\"><InputOutputMap><Universe Name=\"U1\" ID=\"0\"/></InputOutputMap><Fixture><Manufacturer>Generic</Manufacturer><Model>MiniLED</Model><Mode>6ch</Mode><ID>0</ID><Name>F</Name><Universe>0</Universe><Address>0</Address><Channels>6</Channels></Fixture><Function ID=\"0\" Type=\"Scene\" Name=\"S\"><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"0\"/><FixtureVal ID=\"0\">5,200</FixtureVal></Function></Engine><VirtualConsole><Frame><Button ID=\"20\"><Function ID=\"0\"/><Action>Toggle</Action></Button></Frame></VirtualConsole></Workspace>";
        let workspace = Workspace::load(xml).unwrap();
        let mut timer = MasterTimer::new(&workspace, &defs(), &scripts());
        assert_eq!(timer.mode(), Mode::Design);
        timer.vc_press(20); // Design: ignorado (fork: vcbutton.cpp:717)
        assert!(!timer.is_running(0));
        timer.tick(20);
        assert_eq!(channel(&timer, 5), 0);

        timer.set_mode(Mode::Operate); // o autostart dispara na virada
        assert!(timer.is_running(0));
        timer.tick(20);
        assert_eq!(channel(&timer, 5), 200);
        timer.set_mode(Mode::Operate); // troca repetida não re-inicia
        timer.set_mode(Mode::Design); // e Design não para funções
        assert!(timer.is_running(0));
    }

    /// Simple Desk: override por canal (prioridade máxima) e reset devolvendo o canal.
    #[test]
    fn simple_desk_overrides_and_resets() {
        let mut timer = make_timer(
            "<Function ID=\"0\" Type=\"Scene\" Name=\"S\"><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"0\"/><FixtureVal ID=\"0\">5,200,2,64</FixtureVal></Function>",
            "",
        );
        timer.start_function(0);
        timer.tick(20);
        assert_eq!(channel(&timer, 5), 200); // cena (HTP)

        timer.simple_desk_set_channel(0, 5, 128);
        timer.tick(20);
        assert_eq!(channel(&timer, 5), 128); // o override vence a cena

        timer.simple_desk_reset(0, Some(5));
        timer.tick(20);
        assert_eq!(channel(&timer, 5), 200); // a cena volta a mandar

        // Valor 0 é um override legítimo (não é "reset").
        timer.simple_desk_set_channel(0, 5, 0);
        timer.tick(20);
        assert_eq!(channel(&timer, 5), 0);

        timer.simple_desk_reset(0, None);
        timer.tick(20);
        assert_eq!(channel(&timer, 5), 200);
    }

    /// V1/V2 (f13b §8): fase por tick e avanço do `stepIndex` com o corpus real.
    #[test]
    fn matrix_phase_and_step_advance_follow_the_vectors() {
        let mut timer = corpus_timer();
        assert!(timer.start_function(4));
        timer.tick(20);
        let matrix = timer.running_matrix(4).unwrap();
        assert_eq!(matrix.phase(), 0.022004889975550123);
        assert_eq!(matrix.step_index(), 0);

        timer.tick(20);
        assert_eq!(
            timer.running_matrix(4).unwrap().phase(),
            0.044009779951100246
        );

        for _ in 2..40 {
            timer.tick(20);
        }
        assert_eq!(timer.running_matrix(4).unwrap().step_index(), 0); // avança no tick 41
        timer.tick(20);
        assert_eq!(timer.running_matrix(4).unwrap().step_index(), 1);

        for _ in 41..46 {
            timer.tick(20);
        }
        assert_eq!(
            timer.running_matrix(4).unwrap().phase(),
            0.012224938875306401
        ); // wrap

        for _ in 46..408 {
            timer.tick(20);
        }
        assert_eq!(timer.running_matrix(4).unwrap().step_index(), 9);
        timer.tick(20);
        assert_eq!(timer.running_matrix(4).unwrap().step_index(), 10); // 10 passos em 409 ticks
    }

    /// V4 (f13b §7.2): `[Scene 5, RGBMatrix 4]` — tick 1 dá os dimmers do gate
    /// (cena 255 menos o fade-in de 550 ms, `Subtractive`).
    #[test]
    fn sine_over_scene_tick_one_matches_the_gate_vector() {
        let mut timer = corpus_timer();
        timer.start_function(5); // Scene "MiniLED ON": o fader dela fica primeiro
        timer.start_function(4); // RGBMatrix "Sine"
        timer.tick(20);
        let dimmers: Vec<u8> = [0, 16, 32, 48, 64, 80, 96, 112]
            .iter()
            .map(|address| channel(&timer, *address))
            .collect();
        assert_eq!(dimmers, vec![247, 246, 247, 250, 254, 255, 254, 250]);

        // A matriz não escreve RGBW: canais 1..5 seguem o que a cena mandou.
        assert_eq!(channel(&timer, 1), 0); // strobe (LTP, 0)
        assert_eq!(channel(&timer, 2), 0); // red (zero por tick)
        assert_eq!(channel(&timer, 3), 0);
        assert_eq!(channel(&timer, 4), 0);
        assert_eq!(channel(&timer, 5), 0);
    }

    /// Matriz sozinha (`Subtractive` contra preGM 0) não acende nada (f13b §7.2).
    #[test]
    fn matrix_alone_subtracts_from_zero() {
        let mut timer = corpus_timer();
        timer.start_function(4);
        timer.tick(20);
        for address in [0, 16, 32, 48, 64, 80, 96, 112] {
            assert_eq!(channel(&timer, address), 0);
        }
    }

    /// Coleção: filhos na ordem do `<Step>` (o fader da cena fica primeiro).
    #[test]
    fn collection_orders_children() {
        let functions = "<Function ID=\"1\" Type=\"Scene\" Name=\"S\"><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"0\"/><FixtureVal ID=\"0\">5,255</FixtureVal></Function><Function ID=\"4\" Type=\"RGBMatrix\" Name=\"M\"><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"20\"/><Direction>Forward</Direction><RunOrder>Loop</RunOrder><Algorithm Type=\"RGBLua\">Onda Sine Continua</Algorithm><Color Index=\"0\">4294967295</Color><ControlMode>White</ControlMode><FixtureGroup>0</FixtureGroup><Property Name=\"resolution\" Value=\"4\"/></Function><Function ID=\"30\" Type=\"Collection\" Name=\"C\"><Step Number=\"0\">1</Step><Step Number=\"1\">4</Step></Function>";
        let group = "<FixtureGroup ID=\"0\"><Name>G</Name><Size X=\"1\" Y=\"1\"/><Head X=\"0\" Y=\"0\" Fixture=\"0\">0</Head></FixtureGroup>";
        let xml = format!(
            "<?xml version=\"1.0\"?>\n<!DOCTYPE Workspace>\n<Workspace xmlns=\"x\"><Engine><InputOutputMap><Universe Name=\"U1\" ID=\"0\"/></InputOutputMap>{FIXTURE}{group}{functions}</Engine></Workspace>"
        );
        let workspace = Workspace::load(&xml).unwrap();
        let mut timer = MasterTimer::new(&workspace, &defs(), &scripts());
        timer.start_function(30);
        timer.tick(20);
        // Ordem: coleção, cena, matriz (os faders seguem a ordem de criação).
        assert_eq!(timer.running_ids(), vec![30, 1, 4]);
        assert_eq!(channel(&timer, 5), 255); // a cena rodou
        assert!(timer.running_matrix(4).is_some());
    }

    /// Coleção com um `SingleShot` só: quando o filho para, a coleção para.
    #[test]
    fn collection_stops_when_children_stop() {
        let functions = "<Function ID=\"4\" Type=\"RGBMatrix\" Name=\"M\"><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"20\"/><Direction>Forward</Direction><RunOrder>SingleShot</RunOrder><Algorithm Type=\"RGBLua\">Onda Sine Continua</Algorithm><Color Index=\"0\">4294967295</Color><ControlMode>White</ControlMode><FixtureGroup>0</FixtureGroup><Property Name=\"resolution\" Value=\"4\"/></Function><Function ID=\"30\" Type=\"Collection\" Name=\"C\"><Step Number=\"0\">4</Step></Function>";
        let group = "<FixtureGroup ID=\"0\"><Name>G</Name><Size X=\"1\" Y=\"1\"/><Head X=\"0\" Y=\"0\" Fixture=\"0\">0</Head></FixtureGroup>";
        let xml = format!(
            "<?xml version=\"1.0\"?>\n<!DOCTYPE Workspace>\n<Workspace xmlns=\"x\"><Engine><InputOutputMap><Universe Name=\"U1\" ID=\"0\"/></InputOutputMap>{FIXTURE}{group}{functions}</Engine></Workspace>"
        );
        let workspace = Workspace::load(&xml).unwrap();
        let mut timer = MasterTimer::new(&workspace, &defs(), &scripts());
        timer.start_function(30);
        timer.tick(20);
        assert_eq!(timer.running_ids(), vec![30, 4]);

        // SingleShot de 4 passos (20 ms cada): para no tick 4, postRun no 5.
        for _ in 0..4 {
            timer.tick(20);
        }
        assert!(!timer.is_running(4));
        assert!(timer.is_running(30)); // a coleção ainda vê o filho no tick em que ele parou
        timer.tick(20); // a coleção vê os filhos vazios e pede o stop
        timer.tick(20); // postRun da coleção
        assert!(!timer.is_running(30));
    }

    /// Elemento `<Function>` de um XML do corpus (fonte do `reload_*`).
    fn function_element(xml: &str, id: u32) -> crate::xml::Element {
        let workspace = Workspace::load(xml).unwrap();
        workspace
            .engine
            .functions
            .iter()
            .find(|function| function.id() == id)
            .expect("função no corpus")
            .element
            .clone()
    }

    /// Issue 01: com a matriz rodando, Duração/Fades/Tempo/Ordem/Direção/Modo/
    /// Cor/Propriedade entram no run no tick seguinte e a fase **não** reinicia.
    #[test]
    fn reload_matrix_applies_edits_to_the_running_matrix() {
        use crate::chaser::Tempo;
        use crate::rgbmatrix::{ControlMode, RunOrder};

        let mut timer = corpus_timer();
        timer.start_function(4);
        for _ in 0..5 {
            timer.tick(20);
        }
        let before_phase = timer.running_matrix(4).unwrap().phase();
        let before_step = timer.running_matrix(4).unwrap().step_index();

        let edited = LEGACY
            .replace(
                "<Speed FadeIn=\"550\" FadeOut=\"860\" Duration=\"818\"/>",
                "<Speed FadeIn=\"550\" FadeOut=\"60\" Duration=\"4000\"/>",
            )
            .replace("<RunOrder>Loop</RunOrder>", "<RunOrder>PingPong</RunOrder>")
            .replace(
                "<Direction>Forward</Direction>",
                "<Direction>Backward</Direction>",
            )
            .replace(
                "<Color Index=\"0\">4294967295</Color>",
                "<Color Index=\"0\">4294901760</Color>",
            )
            .replace(
                "<ControlMode>Dimmer</ControlMode>",
                "<ControlMode>White</ControlMode>",
            )
            .replace(
                "<Property Name=\"resolution\" Value=\"12\"/>",
                "<Property Name=\"resolution\" Value=\"4\"/>",
            );
        timer.reload_matrix(&function_element(&edited, 4), &scripts());

        {
            let running = timer.running_matrix(4).unwrap();
            assert_eq!(running.duration, 4000);
            assert_eq!((running.fade_in, running.fade_out), (550, 60));
            assert_eq!(running.tempo, Tempo::Time);
            assert_eq!(running.run_order, RunOrder::PingPong);
            assert!(running.backward);
            assert_eq!(running.control_mode, ControlMode::White);
            assert_eq!(running.color_argb(0), Some(0xFFFF_0000));
            assert_eq!(running.steps_count(), 4, "resolution 12 → 4");
            assert_eq!(running.phase(), before_phase, "a fase não reinicia");
            assert_eq!(running.step_index(), before_step);
        }
        // Tick seguinte: a fase anda com a duração nova (20/4000 × 0.9).
        let before = timer.running_matrix(4).unwrap().phase();
        timer.tick(20);
        let after = timer.running_matrix(4).unwrap().phase();
        let delta = delta_phase(before, after);
        assert!((delta - 0.0045).abs() < 1e-9, "delta {delta}");

        // Tempo ao vivo: Beats com BPM 120 → 4000 milésimos de batida = 2000 ms.
        let beats = edited.replace(
            "<ControlMode>White</ControlMode>",
            "<Tempo>Beats</Tempo><ControlMode>White</ControlMode>",
        );
        timer.set_bpm(120);
        timer.reload_matrix(&function_element(&beats, 4), &scripts());
        assert_eq!(timer.running_matrix(4).unwrap().tempo, Tempo::Beats);
        let before = timer.running_matrix(4).unwrap().phase();
        timer.tick(20);
        let after = timer.running_matrix(4).unwrap().phase();
        let delta = delta_phase(before, after);
        assert!((delta - 0.009).abs() < 1e-9, "delta {delta}");
    }

    /// Issue 04: velocidade efetiva/freeze vêm do run quando roda e do
    /// template × Speed Master quando está parada.
    #[test]
    fn matrix_effective_speed_comes_from_run_or_template() {
        let xml = LEGACY.replace(
            "<Engine>",
            "<Engine><ConsoleFaders><Fader Slot=\"0\" Mode=\"speed_master\"/></ConsoleFaders>",
        );
        let workspace = Workspace::load(&xml).unwrap();
        let mut timer = MasterTimer::new(&workspace, &defs(), &scripts());
        timer.set_mode(Mode::Operate);
        timer.tick(20); // lê o master do fader (128 ≈ 1×)

        // Parada: base (0.9) × master (128 ≈ 1,0054).
        let (paused, speed) = timer.matrix_effective_speed(4).unwrap();
        assert!(!paused);
        assert!((speed - 0.9 * 1.005_45).abs() < 1e-3, "speed {speed}");

        // Rodando: o próprio run.
        timer.start_function(4);
        timer.tick(20);
        let (paused, speed) = timer.matrix_effective_speed(4).unwrap();
        assert!(!paused);
        assert_eq!(speed, timer.running_matrix(4).unwrap().speed_multiplier);

        // Master em 0: congela (o master é lido no fim do tick anterior).
        assert!(timer.console_fader_value(0, 0));
        timer.tick(20);
        timer.tick(20);
        assert_eq!(timer.matrix_effective_speed(4), Some((true, 0.0)));
    }

    /// Issue 05 (a): o fader de velocidade agora **acelera** ao subir, como o
    /// Speed Master — 2× divide a duração à metade.
    #[test]
    fn speed_fader_2x_halves_duration() {
        let xml = LEGACY.replace(
            "<Engine>",
            "<Engine><ConsoleFaders><Fader Slot=\"1\" Function=\"4\" Mode=\"speed\"/></ConsoleFaders>",
        );
        let workspace = Workspace::load(&xml).unwrap();
        let mut timer = MasterTimer::new(&workspace, &defs(), &scripts());
        timer.set_mode(Mode::Operate);
        timer.start_function(4);
        timer.tick(20);

        assert!(timer.console_fader_value(1, 192)); // 2×
        timer.tick(20);
        assert_eq!(timer.matrix_template(4).unwrap().duration, 409);
        let before = timer.running_matrix(4).unwrap().phase();
        timer.tick(20);
        let fast = delta_phase(before, timer.running_matrix(4).unwrap().phase());

        assert!(timer.console_fader_value(1, 128)); // 1×
        timer.tick(20);
        assert_eq!(timer.matrix_template(4).unwrap().duration, 818);
        let before = timer.running_matrix(4).unwrap().phase();
        timer.tick(20);
        let nominal = delta_phase(before, timer.running_matrix(4).unwrap().phase());

        println!("fader: 2x={fast:.6} 1x={nominal:.6}");
        assert!(fast / nominal > 1.9, "2× deve acelerar (~dobro)");
    }

    /// Issue 05 (b): editar a Duração com um fader de velocidade ativo recaptura
    /// a base; o próximo movimento parte do valor editado, não da base velha.
    #[test]
    fn speed_fader_refreshes_base_after_duration_edit() {
        let xml = LEGACY.replace(
            "<Engine>",
            "<Engine><ConsoleFaders><Fader Slot=\"1\" Function=\"4\" Mode=\"speed\"/></ConsoleFaders>",
        );
        let workspace = Workspace::load(&xml).unwrap();
        let mut timer = MasterTimer::new(&workspace, &defs(), &scripts());
        timer.set_mode(Mode::Operate);
        timer.tick(20); // fader em 128 (1×)

        let edited = LEGACY.replace(
            "<Speed FadeIn=\"550\" FadeOut=\"860\" Duration=\"818\"/>",
            "<Speed FadeIn=\"550\" FadeOut=\"860\" Duration=\"5000\"/>",
        );
        timer.reload_matrix(&function_element(&edited, 4), &scripts());
        assert_eq!(timer.matrix_template(4).unwrap().duration, 5000);
        // value/touched do fader ficam como estavam.
        assert_eq!(timer.console_faders()[0].value, 128);

        assert!(timer.console_fader_value(1, 192)); // 2× sobre a base nova
        timer.tick(20);
        assert_eq!(
            timer.matrix_template(4).unwrap().duration,
            2500,
            "base recapturada: 5000/2 (a base velha daria 409)"
        );
    }

    /// Issue 05: um recorte de velocidade ativo não se perde ao editar outra
    /// propriedade — o reload relê o template do `.qxw` e o trim é reaplicado
    /// com a base nova (sem voltar à velocidade nominal no meio do show).
    #[test]
    fn speed_fader_trim_survives_non_temporal_reload() {
        let xml = LEGACY.replace(
            "<Engine>",
            "<Engine><ConsoleFaders><Fader Slot=\"1\" Function=\"4\" Mode=\"speed\"/></ConsoleFaders>",
        );
        let workspace = Workspace::load(&xml).unwrap();
        let mut timer = MasterTimer::new(&workspace, &defs(), &scripts());
        timer.set_mode(Mode::Operate);
        timer.start_function(4);
        timer.tick(20);

        assert!(timer.console_fader_value(1, 192)); // 2×
        timer.tick(20);
        assert_eq!(timer.matrix_template(4).unwrap().duration, 409);

        // Edição que não mexe em tempo (cor): o XML de origem tem 818 de novo.
        let edited = LEGACY.replace(
            "<Color Index=\"0\">4294967295</Color>",
            "<Color Index=\"0\">4294901760</Color>",
        );
        timer.reload_matrix(&function_element(&edited, 4), &scripts());
        assert_eq!(
            timer.matrix_template(4).unwrap().duration,
            409,
            "recorte 2× reaplicado sobre a base editada"
        );
        assert_eq!(timer.running_matrix(4).unwrap().duration, 409);

        // Devolver o fader a 1× parte da base editada (818), não da recortada.
        assert!(timer.console_fader_value(1, 128));
        timer.tick(20);
        assert_eq!(timer.matrix_template(4).unwrap().duration, 818);
    }

    /// B1/issue 11: o SpeedDial aceita o id em **texto** (formato do `.qxw`).
    #[test]
    fn speed_dial_binds_function_by_text_and_legacy() {
        let timer = make_timer(
            "",
            "<SpeedDial ID=\"9\" Caption=\"D\"><Time>818</Time><Function FadeIn=\"0\" FadeOut=\"0\" Duration=\"6\">4</Function></SpeedDial>",
        );
        let dial = timer.vc.speed_dial(9).unwrap();
        assert_eq!(dial.functions.len(), 1);
        assert_eq!(dial.functions[0].function, 4);
        assert_eq!(dial.functions[0].duration, 6);

        // O corpus: os três dials da VC passam a ter 1 função.
        let corpus = corpus_timer();
        for id in [9, 20, 23] {
            let dial = corpus.vc.speed_dial(id).unwrap();
            assert_eq!(dial.functions.len(), 1, "dial {id}");
        }
    }

    /// B1: girar o dial da VC muda a duração da matriz **rodando**.
    #[test]
    fn speed_dial_scales_running_matrix() {
        let mut timer = corpus_timer();
        timer.start_function(4);
        timer.tick(20);
        let before = timer.running_matrix(4).unwrap().phase();
        timer.tick(20);
        let nominal = delta_phase(before, timer.running_matrix(4).unwrap().phase());

        timer.vc_speeddial_set_value(9, 409); // 818 → 409 ms (2×)
        assert_eq!(timer.matrix_template(4).unwrap().duration, 409);
        assert_eq!(timer.running_matrix(4).unwrap().duration, 409);
        let before = timer.running_matrix(4).unwrap().phase();
        timer.tick(20);
        let fast = delta_phase(before, timer.running_matrix(4).unwrap().phase());
        assert!(fast / nominal > 1.9, "dial: {fast} vs {nominal}");
    }

    /// B9/issue 13: Duração 0 roda como 1 tick por passo (não fica muda).
    #[test]
    fn zero_duration_matrix_advances_every_tick() {
        let xml = LEGACY.replace(
            "<Speed FadeIn=\"550\" FadeOut=\"860\" Duration=\"818\"/>",
            "<Speed FadeIn=\"550\" FadeOut=\"860\" Duration=\"0\"/>",
        );
        let workspace = Workspace::load(&xml).unwrap();
        let mut timer = MasterTimer::new(&workspace, &defs(), &scripts());
        timer.set_mode(Mode::Operate);
        timer.start_function(4);
        timer.tick(20);
        let first = timer.running_matrix(4).unwrap();
        assert!(first.phase() > 0.0, "a fase anda com duração 0");
        let step = first.step_index();
        timer.tick(20);
        assert_ne!(
            timer.running_matrix(4).unwrap().step_index(),
            step,
            "cada tick avança um passo (20 ms)"
        );
        assert!(timer.is_running(4));
    }
}

/// Delta da fase, dando a volta no 1.0 (helpers dos testes de matriz).
#[cfg(test)]
fn delta_phase(before: f64, after: f64) -> f64 {
    if after >= before {
        after - before
    } else {
        after + 1.0 - before
    }
}
