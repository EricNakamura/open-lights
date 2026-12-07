//! Aplicação de comandos na borda do tick + log `commands.jsonl` (spec 06 §2).

use std::io::Write;

use openlights_engine::mastertimer::{MasterTimer, Mode};
use openlights_engine::palette::Palette;
use openlights_engine::vc::{ButtonState, SliderMode, VcSlider};
use openlights_engine::workspace::ConsoleFaderMode as EngineFaderMode;
use openlights_engine::xml::Element;

use crate::layout;
use crate::schema::{
    AttributeInfo, AttributePageInfo, AttributeValueInfo, ChaserStepInfo, ColorInfo, Command,
    ConsoleCellInfo, ConsoleFaderInfo, ConsoleFaderMode, ConsolePageInfo, ConsoleStoreMode,
    CueLook, DialValue, EfxTrailMember, EngineMode, Event, FixtureAttributeInfo, FixtureInfo,
    FrameValue, FunctionInfo, FunctionStatus, GroupHeadInfo, GroupInfo, GroupSize, MatricksDirection,
    MatricksInfo, PaletteInfo, ProgrammerEffectInfo, ProgrammerFixtureValues, ProgrammerValue,
    ProjectInfo, PropertyInfo, SceneValueInfo, SpeeddialAction, UniversePatchInfo, WidgetValue,
};

/// Contexto de projeto do despachante: os elementos crus (só a UI lê) e o caminho.
#[derive(Default)]
pub struct DispatchContext {
    /// `<VirtualConsole>` cru do projeto.
    pub virtual_console: Option<Element>,
    /// `<InputOutputMap>` cru do projeto (patch de saída).
    pub input_output_map: Option<Element>,
    /// `<FixtureGroup>` crus do projeto (pool de grupos do console).
    pub fixture_groups: Vec<Element>,
    /// `<Palette>` crus do projeto (pools de cores/posições).
    pub palettes: Vec<Element>,
    /// `<ConsolePage>` crus do projeto (páginas de playback do console).
    pub console_pages: Vec<Element>,
    /// `<ConsoleShortcuts>` cru do projeto (atalhos tecla → função).
    pub console_shortcuts: Option<Element>,
    /// Definições de fixture do `--fixtures` (diálogo de adicionar).
    pub fixture_defs: Vec<crate::schema::FixtureDefInfo>,
    /// Pedido ao chamador (o loop do app/serve executa — precisa de filesystem).
    pub request: Option<ProjectRequest>,
    /// Projeto pronto para ser descrito nas respostas (`query.state`).
    pub project_ready: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ProjectRequest {
    Load(String),
    /// Cria um show vazio em memória (sem arquivo); o save escolhe o destino.
    New,
    /// Grava; `Some(path)` = Salvar como.
    Save(Option<String>),
    /// F2 — editores: o host aplica no `Workspace` e recarrega o runtime.
    Edit(EditRequest),
    /// SETUP › FIXTURES: definição completa para o editor (cache do host).
    FixtureDefState {
        manufacturer: String,
        model: String,
    },
    /// Catálogo estático do editor de fixtures.
    FixtureDefMeta,
    /// Relatório do wizard de cenas (atributos/scripts do host).
    SceneWizard,
    /// Scripts de matriz do host + matrizes existentes (galeria do SETUP).
    RgbMatrixScripts,
    /// Gera cenas + cue list (Matricks) e devolve o relatório de geração.
    GenerateCueList {
        name: String,
        groups: Vec<u32>,
        look: CueLook,
        matricks: MatricksInfo,
        fade_in: u32,
        hold: u32,
        fade_out: u32,
        create_groups: bool,
        bind: bool,
    },
}

/// Mutações tipadas dos editores (o I/O e o runtime ficam com o host).
#[derive(Debug, Clone, PartialEq)]
pub enum EditRequest {
    SceneCreate {
        name: String,
        /// Vínculo opcional à página/slot de console (issue 12).
        page: Option<u32>,
        slot: Option<u32>,
    },
    SceneSetValue {
        scene: u32,
        fixture: u32,
        channel: u32,
        value: u8,
    },
    /// Vários pares (fixture, canal, valor) em várias cenas (issue 19).
    SceneSetValues {
        scenes: Vec<u32>,
        values: Vec<(u32, u32, u8)>,
    },
    SceneRemoveValue {
        scene: u32,
        fixture: u32,
        channel: u32,
    },
    FunctionDelete {
        id: u32,
    },
    FunctionRename {
        id: u32,
        name: String,
    },
    FunctionSetSpeed {
        id: u32,
        fade_in: Option<u32>,
        fade_out: Option<u32>,
        duration: Option<u32>,
    },
    RgbMatrixSetProperty {
        id: u32,
        name: String,
        value: String,
    },
    /// Grava uma definição editada no `--fixtures` (SETUP › FIXTURES).
    FixtureDefSave {
        def: crate::schema::FixtureDefEdit,
    },
    FixtureDefDelete {
        manufacturer: String,
        model: String,
    },
    /// Propriedade do EFX (F3).
    EfxSetProperty {
        id: u32,
        property: String,
        value: String,
    },
    ChaserSetProperty {
        id: u32,
        property: String,
        value: String,
    },
    ChaserCreate {
        name: String,
    },
    ChaserAddStep {
        id: u32,
        scene: u32,
        index: Option<usize>,
    },
    ChaserRemoveStep {
        id: u32,
        index: usize,
    },
    ChaserMoveStep {
        id: u32,
        from: usize,
        to: usize,
    },
    ChaserSetStep {
        id: u32,
        index: usize,
        scene: Option<u32>,
        fade_in: Option<u32>,
        hold: Option<u32>,
        fade_out: Option<u32>,
    },
    EfxAddFixture {
        id: u32,
        fixture: u32,
        head: u32,
    },
    EfxRemoveFixture {
        id: u32,
        fixture: u32,
        head: u32,
    },
    /// Adiciona membros ao EFX (seleção do programmer já expandida em heads).
    EfxAddSelection {
        id: u32,
        members: Vec<(u32, u32)>,
    },
    /// Direção/offset de um membro do EFX (editor em painel).
    EfxSetMember {
        id: u32,
        fixture: u32,
        head: u32,
        direction: String,
        start_offset: i32,
    },
    EfxCreate {
        name: String,
    },
    RgbMatrixSetColor {
        id: u32,
        index: u32,
        argb: Option<u32>,
    },
    RgbMatrixSetSpeedMultiplier {
        id: u32,
        multiplier: f64,
    },
    RgbMatrixSetOption {
        id: u32,
        tag: String,
        value: String,
    },
    FixtureSetPatch {
        id: u32,
        universe: Option<u32>,
        address: Option<u32>,
        name: Option<String>,
    },
    FixtureAdd {
        manufacturer: String,
        model: String,
        mode: String,
        universe: u32,
        address: u32,
        name: String,
        group: Option<u32>,
    },
    FixtureDelete {
        id: u32,
    },
    FixtureSetMode {
        id: u32,
        mode: String,
    },
    FixtureReplace {
        id: u32,
        manufacturer: String,
        model: String,
        mode: String,
    },
    GroupCreate {
        name: String,
        fixtures: Vec<u32>,
    },
    GroupSetFixtures {
        id: u32,
        fixtures: Vec<u32>,
    },
    GroupSetLayout {
        id: u32,
        size: GroupSize,
        heads: Vec<GroupHeadInfo>,
    },
    GroupDelete {
        id: u32,
    },
    /// Renomeia o grupo (issue 35).
    GroupRename {
        id: u32,
        name: String,
    },
    /// Vincula/limpa um slot da página de console (issue 12).
    ConsoleSetCell {
        page: u32,
        slot: u32,
        function: Option<u32>,
    },
    /// Cria uma página de console vazia (issue 34).
    ConsoleAddPage,
    ConsoleSetShortcuts {
        shortcuts: Vec<crate::schema::ConsoleShortcutInfo>,
    },
    /// Atribui/limpa um fader de playback do console (ou um Group Master).
    ConsoleSetFader {
        slot: u32,
        function: Option<u32>,
        mode: ConsoleFaderMode,
        group: Option<u32>,
    },
    /// Direct Store (E1): grava o programmer numa cena e vincula ao fader.
    /// Com `effect`, o host empacota Scene + EFX numa Collection (E7).
    ConsoleStoreToFader {
        page_id: Option<u32>,
        fader_index: u32,
        mode: crate::schema::ConsoleStoreMode,
        name_hint: Option<String>,
        values: Vec<(u32, u32, u8)>,
        effect: Option<openlights_engine::programmer::ProgrammerEffect>,
    },
    /// Auto-bootstrap pós-patch (E6): grupos, paletas e bancada.
    ConsoleBootstrap,
    /// Wizard de cenas: o host monta/atualiza as cenas por grupo, as páginas
    /// por categoria e as RGBMatrix animadas.
    SceneWizardGenerate {
        groups: Vec<u32>,
        categories: Vec<crate::schema::SceneWizardCategory>,
        matrix_scripts: Vec<String>,
        brighten: bool,
        create_groups: bool,
    },
    /// Importa um `.qxf` (issue 17): o host valida, grava no diretório de
    /// definições (`--fixtures`) e recarrega o catálogo.
    FixtureDefImport {
        filename: String,
        content: String,
    },
    /// STORE do console: cria a cena com os valores staged do programmer.
    /// Com `effect`, o host empacota Scene + EFX numa Collection (E7).
    ProgrammerStore {
        name: String,
        values: Vec<(u32, u32, u8)>,
        effect: Option<openlights_engine::programmer::ProgrammerEffect>,
        page: Option<u32>,
        slot: Option<u32>,
        mode: crate::schema::ConsoleStoreMode,
    },
    /// Edição de paletas do pool (issue 21).
    PaletteCreate {
        palette_type: String,
        name: String,
        value: String,
    },
    /// Captura o preset do group a partir do programmer (M4).
    PaletteCapture {
        group: String,
        name: String,
    },
    PaletteRename {
        id: u32,
        name: String,
    },
    PaletteSetValue {
        id: u32,
        value: String,
    },
    PaletteDelete {
        id: u32,
    },
    /// UPDATE do console (issue 13): grava os canais alterados na cena carregada.
    ProgrammerUpdate {
        scene: u32,
        values: Vec<(u32, u32, u8)>,
    },
    /// UPDATE rápido (E1): grava os valores staged na cena ativa/alvo.
    ProgrammerUpdateActive {
        target: u32,
        values: Vec<(u32, u32, u8)>,
        merge: bool,
    },
    PatchSetOutput {
        universe: u32,
        output_ip: Option<String>,
        output_uni: Option<u16>,
        transmit_mode: Option<String>,
    },
    /// Cria um universo vazio (issue 43).
    PatchAddUniverse,
    /// Remove um universo sem fixtures patchadas (issue 43).
    PatchRemoveUniverse {
        universe: u32,
    },
    VcSetGeometry {
        id: u32,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
    },
    VcSetCaption {
        id: u32,
        caption: String,
    },
    VcSetFunction {
        id: u32,
        function: Option<u32>,
    },
    /// Dump do DMX corrente (pre-GM) dos canais das fixtures para uma cena nova.
    DmxDump {
        name: String,
        nonzero_only: bool,
        universe: Option<u32>,
        page: Option<u32>,
        slot: Option<u32>,
    },
    /// Cria uma RGBMatrix (`grupo × script`); o host reusa uma existente.
    RgbMatrixCreate {
        name: String,
        group: u32,
        script: String,
    },
}

/// Aplica um comando (sem contexto de projeto — testes e runner headless).
pub fn apply_command(command: &Command, timer: &mut MasterTimer, tick: u64) -> Vec<Event> {
    apply_command_ctx(command, timer, &mut DispatchContext::default(), tick)
}

/// Aplica um comando e devolve os eventos a emitir (o primeiro é o `ack`).
pub fn apply_command_ctx(
    command: &Command,
    timer: &mut MasterTimer,
    context: &mut DispatchContext,
    tick: u64,
) -> Vec<Event> {
    let name = command.name();
    let mut events = vec![Event::Ack {
        command: name.to_string(),
        tick,
    }];
    let error = |events: &mut Vec<Event>, reason: String| {
        events.push(Event::Error {
            command: name.to_string(),
            reason,
        });
    };

    match command {
        Command::FunctionSetStatus { id, status } => match status {
            FunctionStatus::Running => {
                if timer.start_function(*id) {
                    events.push(Event::FunctionState {
                        id: *id,
                        running: true,
                    });
                    // E1: a cena disparada vira o alvo do UPDATE rápido; a UI
                    // precisa do `active_edit_target` novo.
                    if timer.active_edit_target() == Some(*id) {
                        events.push(programmer_state(timer));
                    }
                } else {
                    error(&mut events, format!("função {id} não existe"));
                }
            }
            FunctionStatus::Stopped => {
                timer.stop_function(*id);
                events.push(Event::FunctionState {
                    id: *id,
                    running: false,
                });
            }
            FunctionStatus::Paused => error(&mut events, "paused fora do v1".into()),
        },
        Command::WidgetPress { id } => {
            if timer.vc.button(*id).is_some() {
                timer.vc_press(*id);
                let button = timer.vc.button(*id).unwrap();
                events.push(Event::ButtonState {
                    id: *id,
                    state: state_code(button.state),
                });
                if let Some(function) = button.function {
                    events.push(Event::FunctionState {
                        id: function,
                        running: timer.is_running(function),
                    });
                }
            } else {
                error(&mut events, format!("widget {id} não existe"));
            }
        }
        Command::WidgetRelease { id } => {
            if timer.vc.button(*id).is_some() {
                timer.vc_release(*id);
                let button = timer.vc.button(*id).unwrap();
                events.push(Event::ButtonState {
                    id: *id,
                    state: state_code(button.state),
                });
            } else {
                error(&mut events, format!("widget {id} não existe"));
            }
        }
        Command::WidgetSetValue { id, value } => {
            if timer.vc.slider(*id).is_some() {
                timer.vc_set_slider_value(*id, (*value).min(255) as u8);
                events.push(Event::SliderState {
                    id: *id,
                    value: timer.vc.slider(*id).map(slider_state_value).unwrap_or(0),
                });
            } else if timer.vc.speed_dial(*id).is_some() {
                timer.vc_speeddial_set_value(*id, *value);
                let dial = timer.vc.speed_dial(*id).unwrap();
                events.push(Event::SpeedDialState {
                    id: *id,
                    ms: dial.value,
                    factor: dial.factor,
                });
            } else {
                error(&mut events, format!("widget {id} não existe"));
            }
        }
        Command::WidgetPreset { id, preset_id } => {
            if timer.vc.speed_dial(*id).is_some() {
                timer.vc_speeddial_preset(*id, *preset_id);
                let dial = timer.vc.speed_dial(*id).unwrap();
                events.push(Event::SpeedDialState {
                    id: *id,
                    ms: dial.value,
                    factor: dial.factor,
                });
            } else {
                error(&mut events, format!("widget {id} não existe"));
            }
        }
        Command::WidgetSpeeddial { id, action } => {
            if timer.vc.speed_dial(*id).is_none() {
                error(&mut events, format!("widget {id} não existe"));
            } else {
                match action {
                    SpeeddialAction::Tap => timer.vc_speeddial_tap(*id),
                    SpeeddialAction::Apply => {
                        let ms = timer.vc.speed_dial(*id).map(|dial| dial.value).unwrap_or(0);
                        timer.vc_speeddial_set_value(*id, ms);
                    }
                    SpeeddialAction::Mult | SpeeddialAction::Div | SpeeddialAction::Reset => {
                        error(&mut events, "ação do SpeedDial fora do v1".into());
                    }
                }
                let dial = timer.vc.speed_dial(*id).unwrap();
                events.push(Event::SpeedDialState {
                    id: *id,
                    ms: dial.value,
                    factor: dial.factor,
                });
            }
        }
        Command::FrameSetPage { id, page } => {
            if timer.vc.frame(*id).is_some() {
                timer.vc_set_page(*id, *page);
                events.push(frame_state(timer, *id));
            } else {
                error(&mut events, format!("frame {id} não existe"));
            }
        }
        Command::FrameNextPage { id } => match timer.vc.frame(*id) {
            Some(frame) => {
                let next = if frame.current_page + 1 >= frame.pages {
                    0
                } else {
                    frame.current_page + 1
                };
                timer.vc_set_page(*id, next);
                events.push(frame_state(timer, *id));
            }
            None => error(&mut events, format!("frame {id} não existe")),
        },
        Command::FramePrevPage { id } => match timer.vc.frame(*id) {
            Some(frame) => {
                let previous = if frame.current_page == 0 {
                    frame.pages.saturating_sub(1)
                } else {
                    frame.current_page - 1
                };
                timer.vc_set_page(*id, previous);
                events.push(frame_state(timer, *id));
            }
            None => error(&mut events, format!("frame {id} não existe")),
        },
        Command::GrandmasterSet { value } => {
            timer.set_grandmaster(*value);
            events.push(engine_state(timer));
        }
        Command::EngineBlackout { on } => {
            timer.set_blackout(*on);
            events.push(engine_state(timer));
        }
        Command::EngineBlind { on } => {
            timer.set_blind(*on);
            events.push(engine_state(timer));
        }
        Command::EngineSetBpm { bpm } => {
            timer.set_bpm(*bpm);
            events.push(engine_state(timer));
        }
        Command::EngineStopAll => {
            let running = timer.running_ids();
            timer.stop_all();
            for id in running {
                events.push(Event::FunctionState { id, running: false });
            }
        }
        Command::EngineFadeAndStopAll { ms } => {
            let running = timer.running_ids();
            timer.fade_and_stop_all(*ms);
            for id in running {
                events.push(Event::FunctionState { id, running: false });
            }
        }
        Command::EngineSet { mode } => {
            timer.set_mode(match mode {
                EngineMode::Design => Mode::Design,
                EngineMode::Operate => Mode::Operate,
            });
            events.push(engine_state(timer));
            for id in timer.running_ids() {
                events.push(Event::FunctionState { id, running: true });
            }
        }
        Command::EngineLoadProject { path } => {
            context.request = Some(ProjectRequest::Load(path.clone()));
            events.push(project_state(timer));
        }
        Command::EngineNewProject => {
            context.request = Some(ProjectRequest::New);
            events.push(project_state(timer));
        }
        Command::EngineSaveProject { path } => {
            context.request = Some(ProjectRequest::Save(path.clone()));
            events.push(project_state(timer));
        }
        // O valor só aparece no DMX depois do tick (a UI se atualiza pelo stream
        // do Monitor ou localmente); o `ack` já confirma a borda.
        Command::SimpleDeskSetChannel {
            universe,
            channel,
            value,
        } => timer.simple_desk_set_channel(*universe, *channel, *value),
        Command::SimpleDeskReset { universe, channel } => {
            timer.simple_desk_reset(*universe, *channel)
        }
        Command::QueryState => {
            let mut buttons: Vec<WidgetValue> = timer
                .vc
                .buttons
                .iter()
                .map(|button| WidgetValue {
                    id: button.id,
                    value: state_code(button.state),
                })
                .collect();
            buttons.sort_by_key(|button| button.id);
            let sliders: Vec<WidgetValue> = timer
                .vc
                .sliders
                .iter()
                .map(|slider| WidgetValue {
                    id: slider.id,
                    value: slider_state_value(slider),
                })
                .collect();
            let speed_dials: Vec<DialValue> = timer
                .vc
                .speed_dials
                .iter()
                .map(|dial| DialValue {
                    id: dial.id,
                    ms: dial.value,
                    factor: dial.factor,
                })
                .collect();
            let mut frames: Vec<FrameValue> = timer
                .vc
                .frames
                .iter()
                .map(|frame| FrameValue {
                    id: frame.id,
                    page: frame.current_page,
                })
                .collect();
            frames.sort_by_key(|frame| frame.id);
            events.push(Event::State {
                mode: engine_mode(timer),
                blackout: timer.blackout,
                grandmaster: timer.doc.universes()[0].grandmaster().value,
                global_transition_ms: timer.doc.global_transition_time(),
                blind: timer.blind,
                bpm: timer.bpm(),
                universes: timer.universe_count() as u32,
                running: timer.running_ids(),
                buttons,
                sliders,
                speed_dials,
                frames,
                project: ProjectInfo {
                    path: timer.project_path().to_string(),
                    dirty: timer.project_dirty(),
                },
            });
        }
        Command::QueryWidgets => {
            let layout = context
                .virtual_console
                .as_ref()
                .map(layout::parse)
                .unwrap_or(layout::VcLayout {
                    width: 1920,
                    height: 1080,
                    widgets: Vec::new(),
                });
            events.push(Event::WidgetsList {
                width: layout.width,
                height: layout.height,
                widgets: layout.widgets,
            });
        }
        Command::QueryFunctions => {
            let functions: Vec<FunctionInfo> = timer
                .function_info()
                .iter()
                .map(|(id, name, kind)| FunctionInfo {
                    id: *id,
                    name: name.clone(),
                    kind: kind.clone(),
                    running: timer.is_running(*id),
                })
                .collect();
            events.push(Event::FunctionsList { functions });
        }
        Command::QueryChannels {
            universe,
            from,
            count,
        } => {
            events.push(channels_values(timer, *universe, *from, *count));
        }
        Command::SceneCreate { name, page, slot } => {
            context.request = Some(ProjectRequest::Edit(EditRequest::SceneCreate {
                name: name.clone(),
                page: *page,
                slot: *slot,
            }));
        }
        Command::SceneSetValue {
            id,
            fixture,
            channel,
            value,
        } => {
            if timer.scene_template(*id).is_none() {
                error(&mut events, format!("cena {id} não existe"));
            } else {
                context.request = Some(ProjectRequest::Edit(EditRequest::SceneSetValue {
                    scene: *id,
                    fixture: *fixture,
                    channel: *channel,
                    value: *value,
                }));
            }
        }
        Command::SceneSetValues { ids, values } => {
            // Valida todas as cenas antes de montar o pedido: uma inválida não
            // pode gravar metade.
            if let Some(id) = ids.iter().find(|id| timer.scene_template(**id).is_none()) {
                error(&mut events, format!("cena {id} não existe"));
            } else {
                context.request = Some(ProjectRequest::Edit(EditRequest::SceneSetValues {
                    scenes: ids.clone(),
                    values: values
                        .iter()
                        .map(|value| (value.fixture, value.channel, value.value))
                        .collect(),
                }));
            }
        }
        Command::SceneRemoveValue {
            id,
            fixture,
            channel,
        } => {
            if timer.scene_template(*id).is_none() {
                error(&mut events, format!("cena {id} não existe"));
            } else {
                context.request = Some(ProjectRequest::Edit(EditRequest::SceneRemoveValue {
                    scene: *id,
                    fixture: *fixture,
                    channel: *channel,
                }));
            }
        }
        Command::FunctionDelete { id } => {
            if !timer
                .function_info()
                .iter()
                .any(|(function, _, _)| function == id)
            {
                error(&mut events, format!("função {id} não existe"));
            } else {
                context.request = Some(ProjectRequest::Edit(EditRequest::FunctionDelete {
                    id: *id,
                }));
            }
        }
        Command::FunctionRename { id, name } => {
            if !timer
                .function_info()
                .iter()
                .any(|(function, _, _)| function == id)
            {
                error(&mut events, format!("função {id} não existe"));
            } else {
                context.request = Some(ProjectRequest::Edit(EditRequest::FunctionRename {
                    id: *id,
                    name: name.clone(),
                }));
            }
        }
        Command::FunctionSetSpeed {
            id,
            fade_in,
            fade_out,
            duration,
        } => {
            if timer.scene_template(*id).is_none() && timer.matrix_template(*id).is_none() {
                error(&mut events, format!("função {id} não é cena nem matriz"));
            } else {
                context.request = Some(ProjectRequest::Edit(EditRequest::FunctionSetSpeed {
                    id: *id,
                    fade_in: *fade_in,
                    fade_out: *fade_out,
                    duration: *duration,
                }));
            }
        }
        Command::RgbMatrixSetProperty { id, name, value } => {
            if timer.matrix_template(*id).is_none() {
                error(&mut events, format!("matriz {id} não existe"));
            } else {
                context.request = Some(ProjectRequest::Edit(EditRequest::RgbMatrixSetProperty {
                    id: *id,
                    name: name.clone(),
                    value: value.clone(),
                }));
            }
        }
        Command::RgbMatrixSetColor { id, index, argb } => {
            if timer.matrix_template(*id).is_none() {
                error(&mut events, format!("matriz {id} não existe"));
            } else {
                context.request = Some(ProjectRequest::Edit(EditRequest::RgbMatrixSetColor {
                    id: *id,
                    index: *index,
                    argb: *argb,
                }));
            }
        }
        Command::RgbMatrixSetSpeedMultiplier { id, multiplier } => {
            if timer.matrix_template(*id).is_none() {
                error(&mut events, format!("matriz {id} não existe"));
            } else if *multiplier < 0.0 || !multiplier.is_finite() {
                error(&mut events, "multiplicador inválido".into());
            } else {
                context.request = Some(ProjectRequest::Edit(
                    EditRequest::RgbMatrixSetSpeedMultiplier {
                        id: *id,
                        multiplier: *multiplier,
                    },
                ));
            }
        }
        Command::RgbMatrixSetOption { id, tag, value } => {
            if timer.matrix_template(*id).is_none() {
                error(&mut events, format!("matriz {id} não existe"));
            } else if !matches!(
                tag.as_str(),
                "ControlMode"
                    | "RunOrder"
                    | "Direction"
                    | "BlendMode"
                    | "Algorithm"
                    | "FixtureGroup"
            ) {
                error(&mut events, format!("opção {tag} não editável"));
            } else {
                context.request = Some(ProjectRequest::Edit(EditRequest::RgbMatrixSetOption {
                    id: *id,
                    tag: tag.clone(),
                    value: value.clone(),
                }));
            }
        }
        Command::RgbMatrixPreview { id, phase, step } => {
            let phase = phase.clamp(0.0, 1.0);
            match timer.preview_matrix(*id, phase, *step) {
                Some((width, height, map)) => {
                    let pixels = map
                        .iter()
                        .flat_map(|row| row.iter().copied())
                        .collect::<Vec<u32>>();
                    events.push(Event::RgbMatrixMap {
                        id: *id,
                        phase,
                        width,
                        height,
                        pixels,
                    });
                }
                None => error(&mut events, format!("matriz {id} não existe")),
            }
        }
        Command::VcSetGeometry {
            id,
            x,
            y,
            width,
            height,
        } => {
            context.request = Some(ProjectRequest::Edit(EditRequest::VcSetGeometry {
                id: *id,
                x: *x,
                y: *y,
                width: *width,
                height: *height,
            }));
        }
        Command::VcSetCaption { id, caption } => {
            context.request = Some(ProjectRequest::Edit(EditRequest::VcSetCaption {
                id: *id,
                caption: caption.clone(),
            }));
        }
        Command::VcSetFunction { id, function } => {
            if let Some(function) = function {
                if !timer
                    .function_info()
                    .iter()
                    .any(|(candidate, _, _)| candidate == function)
                {
                    error(&mut events, format!("função {function} não existe"));
                }
            }
            if events
                .iter()
                .all(|event| !matches!(event, Event::Error { .. }))
            {
                context.request = Some(ProjectRequest::Edit(EditRequest::VcSetFunction {
                    id: *id,
                    function: *function,
                }));
            }
        }
        Command::DmxDumpToScene {
            name,
            nonzero_only,
            universe,
            page,
            slot,
        } => {
            context.request = Some(ProjectRequest::Edit(EditRequest::DmxDump {
                name: name.clone(),
                nonzero_only: *nonzero_only,
                universe: *universe,
                page: *page,
                slot: *slot,
            }));
        }
        Command::FixtureSetPatch {
            id,
            universe,
            address,
            name,
        } => {
            if timer.doc.fixture(*id).is_none() {
                error(&mut events, format!("fixture {id} não existe"));
            } else {
                context.request = Some(ProjectRequest::Edit(EditRequest::FixtureSetPatch {
                    id: *id,
                    universe: *universe,
                    address: *address,
                    name: name.clone(),
                }));
            }
        }
        Command::PatchSetOutput {
            universe,
            output_ip,
            output_uni,
            transmit_mode,
        } => {
            context.request = Some(ProjectRequest::Edit(EditRequest::PatchSetOutput {
                universe: *universe,
                output_ip: output_ip.clone(),
                output_uni: *output_uni,
                transmit_mode: transmit_mode.clone(),
            }));
        }
        Command::PatchAddUniverse => {
            context.request = Some(ProjectRequest::Edit(EditRequest::PatchAddUniverse));
        }
        Command::PatchRemoveUniverse { universe } => {
            context.request = Some(ProjectRequest::Edit(EditRequest::PatchRemoveUniverse {
                universe: *universe,
            }));
        }
        Command::FixtureAdd {
            manufacturer,
            model,
            mode,
            universe,
            address,
            name,
            group,
        } => {
            // A definição/modo vive no host (cache do `--fixtures`) — valida lá
            // e emite `error` com a razão quando não existir.
            context.request = Some(ProjectRequest::Edit(EditRequest::FixtureAdd {
                manufacturer: manufacturer.clone(),
                model: model.clone(),
                mode: mode.clone(),
                universe: *universe,
                address: *address,
                name: name.clone(),
                group: *group,
            }));
        }
        Command::FixtureDelete { id } => {
            if timer.doc.fixture(*id).is_none() {
                error(&mut events, format!("fixture {id} não existe"));
            } else {
                context.request =
                    Some(ProjectRequest::Edit(EditRequest::FixtureDelete { id: *id }));
            }
        }
        Command::FixtureSetMode { id, mode } => {
            if timer.doc.fixture(*id).is_none() {
                error(&mut events, format!("fixture {id} não existe"));
            } else {
                context.request = Some(ProjectRequest::Edit(EditRequest::FixtureSetMode {
                    id: *id,
                    mode: mode.clone(),
                }));
            }
        }
        Command::FixtureReplace {
            id,
            manufacturer,
            model,
            mode,
        } => {
            if timer.doc.fixture(*id).is_none() {
                error(&mut events, format!("fixture {id} não existe"));
            } else {
                context.request = Some(ProjectRequest::Edit(EditRequest::FixtureReplace {
                    id: *id,
                    manufacturer: manufacturer.clone(),
                    model: model.clone(),
                    mode: mode.clone(),
                }));
            }
        }
        Command::FixtureSetInvert {
            id,
            pan,
            tilt,
            swap,
        } => {
            if timer.set_fixture_invert(*id, *pan, *tilt, *swap) {
                let fixtures = timer
                    .doc
                    .fixtures()
                    .iter()
                    .map(|fixture| fixture_info(fixture, &timer.doc))
                    .collect();
                events.push(Event::FixturesList { fixtures });
            } else {
                error(&mut events, format!("fixture {id} não existe"));
            }
        }
        Command::QueryGroups => {
            let groups = context
                .fixture_groups
                .iter()
                .map(|element| {
                    let mut info = group_info(element);
                    info.master = timer.group_master(info.id);
                    info.matrix = timer.doc.fixture_group(info.id).is_some_and(|group| {
                        openlights_engine::scene_wizard::accepts_matrix(&timer.doc, group)
                    });
                    info
                })
                .collect();
            events.push(Event::GroupsList { groups });
        }
        Command::GroupSetMaster { id, value } => {
            if !context
                .fixture_groups
                .iter()
                .any(|group| group_has_id(group, *id))
            {
                error(&mut events, format!("grupo {id} não existe"));
            } else {
                timer.set_group_master(*id, *value);
                events.push(Event::GroupMaster {
                    id: *id,
                    value: *value,
                });
            }
        }
        Command::FixtureLocate { fixtures, on } => match timer.set_locate(fixtures, *on) {
            Ok(()) => events.push(Event::LocateState {
                fixtures: timer.locate_fixtures(),
            }),
            Err(reason) => error(&mut events, reason),
        },
        Command::QueryLocate => events.push(Event::LocateState {
            fixtures: timer.locate_fixtures(),
        }),
        Command::GroupCreate { name, fixtures } => {
            context.request = Some(ProjectRequest::Edit(EditRequest::GroupCreate {
                name: name.clone(),
                fixtures: fixtures.clone(),
            }));
        }
        Command::GroupSetFixtures { id, fixtures } => {
            if !context
                .fixture_groups
                .iter()
                .any(|group| group_has_id(group, *id))
            {
                error(&mut events, format!("grupo {id} não existe"));
            } else {
                context.request = Some(ProjectRequest::Edit(EditRequest::GroupSetFixtures {
                    id: *id,
                    fixtures: fixtures.clone(),
                }));
            }
        }
        Command::GroupSetLayout { id, size, heads } => {
            if !context
                .fixture_groups
                .iter()
                .any(|group| group_has_id(group, *id))
            {
                error(&mut events, format!("grupo {id} não existe"));
            } else {
                context.request = Some(ProjectRequest::Edit(EditRequest::GroupSetLayout {
                    id: *id,
                    size: *size,
                    heads: heads.clone(),
                }));
            }
        }
        Command::GroupDelete { id } => {
            if !context
                .fixture_groups
                .iter()
                .any(|group| group_has_id(group, *id))
            {
                error(&mut events, format!("grupo {id} não existe"));
            } else {
                context.request = Some(ProjectRequest::Edit(EditRequest::GroupDelete { id: *id }));
            }
        }
        Command::GroupRename { id, name } => {
            if !context
                .fixture_groups
                .iter()
                .any(|group| group_has_id(group, *id))
            {
                error(&mut events, format!("grupo {id} não existe"));
            } else if name.trim().is_empty() {
                error(&mut events, "nome vazio".to_string());
            } else {
                context.request = Some(ProjectRequest::Edit(EditRequest::GroupRename {
                    id: *id,
                    name: name.clone(),
                }));
            }
        }
        Command::QueryConsole => {
            events.push(Event::ConsoleList {
                pages: console_pages_info(&context.console_pages),
                shortcuts: console_shortcuts_info(context.console_shortcuts.as_ref()),
                faders: console_faders_info(timer),
            });
        }
        Command::ConsoleSetCell {
            page,
            slot,
            function,
        } => {
            context.request = Some(ProjectRequest::Edit(EditRequest::ConsoleSetCell {
                page: *page,
                slot: *slot,
                function: *function,
            }));
        }
        Command::ConsoleAddPage => {
            context.request = Some(ProjectRequest::Edit(EditRequest::ConsoleAddPage));
        }
        Command::ConsoleSetShortcuts { shortcuts } => {
            context.request = Some(ProjectRequest::Edit(EditRequest::ConsoleSetShortcuts {
                shortcuts: shortcuts.clone(),
            }));
        }
        Command::ConsoleSetFader {
            slot,
            function,
            mode,
            group,
        } => {
            if *mode == ConsoleFaderMode::Group {
                if group.is_none() {
                    error(&mut events, "Group Master precisa de um grupo".into());
                }
            } else if let Some(function) = function {
                if !timer
                    .function_info()
                    .iter()
                    .any(|(candidate, _, _)| candidate == function)
                {
                    error(&mut events, format!("função {function} não existe"));
                }
            }
            if events
                .iter()
                .all(|event| !matches!(event, Event::Error { .. }))
            {
                context.request = Some(ProjectRequest::Edit(EditRequest::ConsoleSetFader {
                    slot: *slot,
                    function: *function,
                    mode: *mode,
                    group: *group,
                }));
            }
        }
        Command::ConsoleStoreToFader {
            page_id,
            fader_index,
            mode,
            name_hint,
        } => {
            let values = timer.programmer_values();
            if values.is_empty() {
                error(&mut events, "programmer vazio: nada para gravar".into());
            } else if *fader_index >= 8 {
                error(
                    &mut events,
                    format!("fader {fader_index} fora da bancada (0–7)"),
                );
            } else {
                context.request = Some(ProjectRequest::Edit(EditRequest::ConsoleStoreToFader {
                    page_id: *page_id,
                    fader_index: *fader_index,
                    mode: *mode,
                    name_hint: name_hint.clone(),
                    values,
                    effect: timer.programmer_effect().cloned(),
                }));
            }
        }
        Command::ConsoleFaderValue { slot, value } => {
            if timer.console_fader_value(*slot, *value) {
                events.push(Event::ConsoleFader {
                    slot: *slot,
                    value: *value,
                });
            } else {
                error(&mut events, format!("fader {slot} não está configurado"));
            }
        }
        Command::ConsoleFaderFlash { slot, active } => {
            match timer.console_fader_flash(*slot, *active) {
                Some(value) => events.push(Event::ConsoleFader { slot: *slot, value }),
                None => error(&mut events, format!("fader {slot} não está configurado")),
            }
        }
        Command::ConsoleBootstrap => {
            context.request = Some(ProjectRequest::Edit(EditRequest::ConsoleBootstrap));
        }
        Command::ConsoleGenerateScenes {
            groups,
            categories,
            matrix_scripts,
            brighten,
            create_groups,
        } => {
            if categories.is_empty() && matrix_scripts.is_empty() {
                events.push(Event::Error {
                    command: "console.generate_scenes".into(),
                    reason: "escolha pelo menos uma categoria ou efeito de matriz".into(),
                });
            } else {
                context.request = Some(ProjectRequest::Edit(EditRequest::SceneWizardGenerate {
                    groups: groups.clone(),
                    categories: categories.clone(),
                    matrix_scripts: matrix_scripts.clone(),
                    brighten: *brighten,
                    create_groups: *create_groups,
                }));
            }
        }
        Command::FixtureDefImport { filename, content } => {
            context.request = Some(ProjectRequest::Edit(EditRequest::FixtureDefImport {
                filename: filename.clone(),
                content: content.clone(),
            }));
        }
        Command::QueryFixtureDefs => {
            events.push(Event::FixtureDefsList {
                defs: context.fixture_defs.clone(),
            });
        }
        Command::QueryFixtureDef {
            manufacturer,
            model,
        } => {
            context.request = Some(ProjectRequest::FixtureDefState {
                manufacturer: manufacturer.clone(),
                model: model.clone(),
            });
        }
        Command::QueryFixtureDefMeta => {
            context.request = Some(ProjectRequest::FixtureDefMeta);
        }
        Command::FixtureDefSave { def } => {
            context.request = Some(ProjectRequest::Edit(EditRequest::FixtureDefSave {
                def: def.clone(),
            }));
        }
        Command::FixtureDefDelete {
            manufacturer,
            model,
        } => {
            context.request = Some(ProjectRequest::Edit(EditRequest::FixtureDefDelete {
                manufacturer: manufacturer.clone(),
                model: model.clone(),
            }));
        }
        Command::QueryPalettes => {
            let palettes = context
                .palettes
                .iter()
                .filter_map(openlights_engine::palette::Palette::from_element)
                .map(|palette| PaletteInfo {
                    id: palette.id,
                    palette_type: palette.kind.as_type().to_string(),
                    name: palette.name,
                    value: palette.value,
                })
                .collect();
            events.push(Event::PalettesList { palettes });
        }
        Command::ProgrammerSetAttribute { attribute, value } => {
            let Some(attr) = openlights_engine::fixture_features::Attribute::from_id(attribute)
            else {
                error(&mut events, format!("atributo desconhecido: {attribute}"));
                return events;
            };
            let selection = timer.programmer().selection().to_vec();
            let mut staged: Vec<openlights_engine::scene::SceneValue> = Vec::new();
            for fixture_id in selection {
                let Some(fixture) = timer.doc.fixture(fixture_id) else {
                    continue;
                };
                staged.extend(fixture.attribute_scene_values(attr, *value));
            }
            if staged.is_empty() {
                error(
                    &mut events,
                    format!(
                        "nenhuma fixture da seleção tem o atributo {}",
                        attr.as_str()
                    ),
                );
            } else {
                for value in staged {
                    let _ = timer.programmer_set_value(value.fixture, value.channel, value.value);
                }
                events.push(programmer_state(timer));
            }
        }
        Command::ProgrammerSelect {
            fixtures,
            groups,
            toggle,
        } => match timer.programmer_select(fixtures, groups, *toggle) {
            Ok(()) => events.push(programmer_state(timer)),
            Err(reason) => error(&mut events, reason),
        },
        Command::ProgrammerClearSelection => {
            timer.programmer_clear_selection();
            events.push(programmer_state(timer));
        }
        Command::ProgrammerSetValue {
            fixture,
            channel,
            value,
        } => match timer.programmer_set_value(*fixture, *channel, *value) {
            Ok(()) => events.push(programmer_state(timer)),
            Err(reason) => error(&mut events, reason),
        },
        Command::ProgrammerResetValue { fixture, channel } => {
            timer.programmer_reset_value(*fixture, *channel);
            events.push(programmer_state(timer));
        }
        Command::ProgrammerApplyPalette { id } => {
            let palette = context
                .palettes
                .iter()
                .filter_map(Palette::from_element)
                .find(|palette| palette.id == *id);
            match palette {
                None => error(&mut events, format!("paleta {id} não existe")),
                Some(palette) => {
                    let values =
                        palette.values_from_fixtures(&timer.doc, timer.programmer().selection());
                    if values.is_empty() {
                        error(
                            &mut events,
                            format!("paleta {id} não aplica em nenhuma fixture selecionada"),
                        );
                    } else {
                        for value in values {
                            let _ = timer.programmer_set_value(
                                value.fixture,
                                value.channel,
                                value.value,
                            );
                        }
                        events.push(programmer_state(timer));
                    }
                }
            }
        }
        Command::PaletteApply {
            palette_id,
            fixture_ids,
            fade_ms,
        } => {
            let palette = context
                .palettes
                .iter()
                .filter_map(Palette::from_element)
                .find(|palette| palette.id == *palette_id);
            match palette {
                None => error(&mut events, format!("paleta {palette_id} não existe")),
                Some(palette) => {
                    let fixtures: Vec<u32> = if fixture_ids.is_empty() {
                        timer.programmer().selection().to_vec()
                    } else {
                        fixture_ids.clone()
                    };
                    match timer.programmer_apply_palette_live(&palette, &fixtures, *fade_ms) {
                        Ok(()) => events.push(programmer_state(timer)),
                        Err(reason) => error(&mut events, reason),
                    }
                }
            }
        }
        Command::ProgrammerClear => {
            timer.programmer_clear_values();
            events.push(programmer_state(timer));
        }
        Command::PaletteCreate {
            palette_type,
            name,
            value,
        } => {
            context.request = Some(ProjectRequest::Edit(EditRequest::PaletteCreate {
                palette_type: palette_type.clone(),
                name: name.clone(),
                value: value.clone(),
            }));
        }
        Command::PaletteCapture { group, name } => {
            if name.trim().is_empty() {
                error(&mut events, "nome vazio".to_string());
            } else {
                context.request = Some(ProjectRequest::Edit(EditRequest::PaletteCapture {
                    group: group.clone(),
                    name: name.clone(),
                }));
            }
        }
        Command::PaletteRename { id, name } => {
            if name.trim().is_empty() {
                error(&mut events, "nome vazio".to_string());
            } else {
                context.request = Some(ProjectRequest::Edit(EditRequest::PaletteRename {
                    id: *id,
                    name: name.clone(),
                }));
            }
        }
        Command::PaletteSetValue { id, value } => {
            if value.trim().is_empty() {
                error(&mut events, "valor vazio".to_string());
            } else {
                context.request = Some(ProjectRequest::Edit(EditRequest::PaletteSetValue {
                    id: *id,
                    value: value.clone(),
                }));
            }
        }
        Command::PaletteDelete { id } => {
            context.request = Some(ProjectRequest::Edit(EditRequest::PaletteDelete { id: *id }));
        }
        Command::ProgrammerSetDimmer { value } => {
            timer.programmer_set_dimmer(*value);
            events.push(programmer_state(timer));
        }
        Command::ProgrammerSetColor {
            red,
            green,
            blue,
            white,
        } => {
            timer.programmer_set_color(*red, *green, *blue, *white);
            events.push(programmer_state(timer));
        }
        Command::ProgrammerSetPanTilt { pan, tilt } => {
            timer.programmer_set_pan_tilt(*pan, *tilt);
            events.push(programmer_state(timer));
        }
        Command::ProgrammerSetEffect {
            kind,
            size,
            speed,
            phase,
            direction,
        } => {
            timer.programmer_set_effect(openlights_engine::programmer::ProgrammerEffect {
                kind: kind.clone(),
                size: *size,
                speed: *speed,
                phase: *phase,
                direction: direction.clone(),
            });
            events.push(programmer_state(timer));
        }
        Command::ProgrammerClearEffect => {
            timer.programmer_clear_effect();
            events.push(programmer_state(timer));
        }
        Command::ProgrammerStore {
            name,
            page,
            slot,
            mode,
        } => {
            let values = timer.programmer_values();
            if values.is_empty() {
                error(&mut events, "programmer vazio: nada para gravar".into());
            } else {
                context.request = Some(ProjectRequest::Edit(EditRequest::ProgrammerStore {
                    name: name.clone(),
                    values,
                    effect: timer.programmer_effect().cloned(),
                    page: *page,
                    slot: *slot,
                    mode: mode.unwrap_or(ConsoleStoreMode::Overwrite),
                }));
            }
        }
        Command::ProgrammerLoadScene { id } => match timer.programmer_load_scene(*id) {
            Ok(()) => events.push(programmer_state(timer)),
            Err(reason) => error(&mut events, reason),
        },
        Command::ProgrammerUpdate => match timer.programmer_update() {
            Ok((scene, values)) => {
                context.request = Some(ProjectRequest::Edit(EditRequest::ProgrammerUpdate {
                    scene,
                    values,
                }));
            }
            Err(reason) => error(&mut events, reason),
        },
        Command::ProgrammerUpdateActive {
            target_function_id,
            merge,
        } => match timer.programmer_update_active(*target_function_id, *merge) {
            Ok((target, values)) => {
                events.push(programmer_state(timer));
                context.request = Some(ProjectRequest::Edit(EditRequest::ProgrammerUpdateActive {
                    target,
                    values,
                    merge: *merge,
                }));
            }
            Err(reason) => error(&mut events, reason),
        },
        Command::ProgrammerBlind { on } => {
            timer.set_programmer_blind(*on);
            events.push(programmer_state(timer));
        }
        Command::QueryScene { id } => match timer.scene_template(*id) {
            Some(scene) => events.push(scene_state(scene)),
            None => error(&mut events, format!("cena {id} não existe")),
        },
        Command::QueryRgbMatrix { id } => match timer.matrix_template(*id) {
            Some(_) => events.push(matrix_state(timer, *id)),
            None => error(&mut events, format!("matriz {id} não existe")),
        },
        Command::QueryEfx { id } => match timer.efx_template(*id) {
            Some(efx) => events.push(efx_state(efx)),
            None => error(&mut events, format!("EFX {id} não existe")),
        },
        Command::QueryEfxPreview { id } => match timer.efx_template(*id) {
            Some(efx) => events.push(efx_trail(efx)),
            None => error(&mut events, format!("EFX {id} não existe")),
        },
        Command::QueryChaser { id } => match chaser_state_info(timer, *id) {
            Some(state) => events.push(state),
            None => error(&mut events, format!("cue list {id} não existe")),
        },
        Command::ChaserCreate { name } => {
            context.request = Some(ProjectRequest::Edit(EditRequest::ChaserCreate {
                name: name.clone(),
            }));
        }
        Command::ConsolePreviewMatricks { count, matricks } => {
            events.push(Event::MatricksPreview {
                steps: openlights_engine::matricks::pattern(
                    *count as usize,
                    &engine_matricks(matricks),
                ),
            });
        }
        Command::ConsoleGenerateCueList {
            name,
            groups,
            look,
            matricks,
            fade_in,
            hold,
            fade_out,
            create_groups,
            bind,
        } => {
            context.request = Some(ProjectRequest::GenerateCueList {
                name: name.clone(),
                groups: groups.clone(),
                look: look.clone(),
                matricks: *matricks,
                fade_in: *fade_in,
                hold: *hold,
                fade_out: *fade_out,
                create_groups: *create_groups,
                bind: *bind,
            });
        }
        Command::ChaserSetProperty {
            id,
            property,
            value,
        } => {
            if timer.chaser_template(*id).is_none() {
                error(&mut events, format!("cue list {id} não existe"));
            } else {
                context.request = Some(ProjectRequest::Edit(EditRequest::ChaserSetProperty {
                    id: *id,
                    property: property.clone(),
                    value: value.clone(),
                }));
            }
        }
        Command::ChaserAddStep { id, scene, index } => {
            if timer.chaser_template(*id).is_none() {
                error(&mut events, format!("cue list {id} não existe"));
            } else {
                context.request = Some(ProjectRequest::Edit(EditRequest::ChaserAddStep {
                    id: *id,
                    scene: *scene,
                    index: *index,
                }));
            }
        }
        Command::ChaserRemoveStep { id, index } => {
            if timer.chaser_template(*id).is_none() {
                error(&mut events, format!("cue list {id} não existe"));
            } else {
                context.request = Some(ProjectRequest::Edit(EditRequest::ChaserRemoveStep {
                    id: *id,
                    index: *index,
                }));
            }
        }
        Command::ChaserMoveStep { id, from, to } => {
            if timer.chaser_template(*id).is_none() {
                error(&mut events, format!("cue list {id} não existe"));
            } else {
                context.request = Some(ProjectRequest::Edit(EditRequest::ChaserMoveStep {
                    id: *id,
                    from: *from,
                    to: *to,
                }));
            }
        }
        Command::ChaserSetStep {
            id,
            index,
            scene,
            fade_in,
            hold,
            fade_out,
        } => {
            if timer.chaser_template(*id).is_none() {
                error(&mut events, format!("cue list {id} não existe"));
            } else {
                context.request = Some(ProjectRequest::Edit(EditRequest::ChaserSetStep {
                    id: *id,
                    index: *index,
                    scene: *scene,
                    fade_in: *fade_in,
                    hold: *hold,
                    fade_out: *fade_out,
                }));
            }
        }
        Command::EfxAddFixture { id, fixture, head } => {
            if timer.efx_template(*id).is_none() {
                error(&mut events, format!("EFX {id} não existe"));
            } else {
                context.request = Some(ProjectRequest::Edit(EditRequest::EfxAddFixture {
                    id: *id,
                    fixture: *fixture,
                    head: *head,
                }));
            }
        }
        Command::EfxRemoveFixture { id, fixture, head } => {
            if timer.efx_template(*id).is_none() {
                error(&mut events, format!("EFX {id} não existe"));
            } else {
                context.request = Some(ProjectRequest::Edit(EditRequest::EfxRemoveFixture {
                    id: *id,
                    fixture: *fixture,
                    head: *head,
                }));
            }
        }
        Command::EfxAddSelection { id } => {
            if timer.efx_template(*id).is_none() {
                error(&mut events, format!("EFX {id} não existe"));
            } else {
                // Seleção × heads do modo: o host não conhece as definições.
                let mut members: Vec<(u32, u32)> = Vec::new();
                for fixture in timer.programmer().selection() {
                    let heads = timer
                        .doc
                        .fixture(*fixture)
                        .map(|runtime| runtime.heads.len().max(1))
                        .unwrap_or(1);
                    for head in 0..heads {
                        members.push((*fixture, head as u32));
                    }
                }
                if members.is_empty() {
                    error(&mut events, "seleção vazia: nada para adicionar".into());
                } else {
                    context.request = Some(ProjectRequest::Edit(EditRequest::EfxAddSelection {
                        id: *id,
                        members,
                    }));
                }
            }
        }
        Command::EfxSetMember {
            id,
            fixture,
            head,
            direction,
            start_offset,
        } => {
            if timer.efx_template(*id).is_none() {
                error(&mut events, format!("EFX {id} não existe"));
            } else if !matches!(direction.as_str(), "Forward" | "Backward") {
                error(&mut events, format!("direção inválida: {direction}"));
            } else {
                context.request = Some(ProjectRequest::Edit(EditRequest::EfxSetMember {
                    id: *id,
                    fixture: *fixture,
                    head: *head,
                    direction: direction.clone(),
                    start_offset: *start_offset,
                }));
            }
        }
        Command::EfxCreate { name } => {
            context.request = Some(ProjectRequest::Edit(EditRequest::EfxCreate {
                name: name.clone(),
            }));
        }
        Command::EfxSetProperty {
            id,
            property,
            value,
        } => {
            if timer.efx_template(*id).is_none() {
                error(&mut events, format!("EFX {id} não existe"));
            } else {
                context.request = Some(ProjectRequest::Edit(EditRequest::EfxSetProperty {
                    id: *id,
                    property: property.clone(),
                    value: value.clone(),
                }));
            }
        }
        Command::QueryPatch => {
            let universes = context
                .input_output_map
                .as_ref()
                .map(patch_universes_info)
                .unwrap_or_default();
            events.push(Event::PatchList { universes });
        }
        Command::QuerySceneWizard => {
            context.request = Some(ProjectRequest::SceneWizard);
        }
        Command::QueryFixtures => {
            let fixtures = timer
                .doc
                .fixtures()
                .iter()
                .map(|fixture| fixture_info(fixture, &timer.doc))
                .collect();
            events.push(Event::FixturesList { fixtures });
        }
        Command::ChaserGoto { id, index } => match timer.set_chaser_step(*id, *index) {
            Ok(()) => {
                events.push(Event::FunctionState {
                    id: *id,
                    running: true,
                });
                if let Some(state) = chaser_state_info(timer, *id) {
                    events.push(state);
                }
            }
            Err(reason) => error(&mut events, reason),
        },
        Command::RgbMatrixCreate {
            name,
            group,
            script,
        } => {
            if timer.doc.fixture_group(*group).is_none() {
                error(&mut events, format!("grupo {group} não existe"));
            } else if script.trim().is_empty() {
                error(&mut events, "script vazio".into());
            } else {
                context.request = Some(ProjectRequest::Edit(EditRequest::RgbMatrixCreate {
                    name: name.clone(),
                    group: *group,
                    script: script.clone(),
                }));
            }
        }
        Command::QueryRgbMatrixScripts => {
            context.request = Some(ProjectRequest::RgbMatrixScripts);
        }
    }
    events
}

/// `RuntimeFixture` → `FixtureInfo` (patch, modificadores, Walk e Stage View).
fn fixture_info(
    fixture: &openlights_engine::doc::RuntimeFixture,
    doc: &openlights_engine::doc::Doc,
) -> FixtureInfo {
    FixtureInfo {
        id: fixture.id,
        name: fixture.name.clone(),
        universe: fixture.universe,
        address: fixture.address,
        channels: fixture.channels as u32,
        mode: fixture.mode.clone(),
        manufacturer: fixture.manufacturer.clone(),
        model: fixture.model.clone(),
        modifiers: fixture
            .channel_info
            .iter()
            .map(|info| {
                let group = match info.group {
                    openlights_engine::channel_preset::Group::Pan => "Pan:",
                    openlights_engine::channel_preset::Group::Tilt => "Tilt:",
                    openlights_engine::channel_preset::Group::Intensity => "Dimmer:",
                    _ => "",
                };
                let mut mods: Vec<String> = info
                    .modifiers
                    .iter()
                    .map(|modifier| format!("{modifier:?}"))
                    .collect();
                if !group.is_empty() && !mods.is_empty() {
                    mods = mods
                        .into_iter()
                        .map(|modifier| format!("{group}{modifier}"))
                        .collect();
                }
                mods
            })
            .collect(),
        invert: [fixture.invert.0, fixture.invert.1, fixture.invert.2],
        position: doc.fixture_position(fixture.id),
        attributes: fixture
            .attributes()
            .into_iter()
            .map(|entry| FixtureAttributeInfo {
                attribute: entry.attribute.as_str().to_string(),
                channel: entry.msb,
            })
            .collect(),
    }
}

/// `<ConsolePage>` crus → informação do protocolo (issue 12). Slots sem célula
/// não aparecem — a grade os desenha vazios.
/// `<InputOutputMap>` → informação dos universos (query.patch; o host reemite
/// depois de editar o patch).
pub fn patch_universes_info(map: &Element) -> Vec<UniversePatchInfo> {
    map.children_named("Universe")
        .enumerate()
        .map(|(index, universe)| {
            let id = universe
                .attr("ID")
                .and_then(|value| value.parse().ok())
                .unwrap_or(index as u32);
            let output = universe.children_named("Output").next();
            let params = output.and_then(|output| output.child("PluginParameters"));
            UniversePatchInfo {
                universe: id,
                name: universe.attr("Name").unwrap_or_default().to_string(),
                plugin: output
                    .and_then(|output| output.attr("Plugin"))
                    .map(str::to_string),
                output_ip: params
                    .and_then(|params| params.attr("outputIP"))
                    .map(str::to_string),
                output_uni: params
                    .and_then(|params| params.attr("outputUni"))
                    .and_then(|value| value.parse().ok()),
                transmit_mode: params
                    .and_then(|params| params.attr("transmitMode"))
                    .map(str::to_string),
            }
        })
        .collect()
}

pub fn console_pages_info(elements: &[Element]) -> Vec<ConsolePageInfo> {
    elements
        .iter()
        .filter_map(|element| {
            let id = element.attr("ID")?.parse().ok()?;
            let cells = element
                .children_named("Cell")
                .filter_map(|cell| {
                    Some(ConsoleCellInfo {
                        slot: cell.attr("Slot")?.parse().ok()?,
                        function: cell.attr("Function")?.parse().ok()?,
                    })
                })
                .collect();
            Some(ConsolePageInfo {
                id,
                name: element
                    .child("Name")
                    .map(|name| name.text().trim().to_string())
                    .unwrap_or_default(),
                cells,
            })
        })
        .collect()
}

/// `<ConsoleShortcuts>` → lista de atalhos (tecla → função).
pub fn console_shortcuts_info(
    element: Option<&Element>,
) -> Vec<crate::schema::ConsoleShortcutInfo> {
    element
        .map(|block| {
            block
                .children_named("Shortcut")
                .filter_map(|shortcut| {
                    Some(crate::schema::ConsoleShortcutInfo {
                        key: shortcut.attr("Key")?.to_string(),
                        function: shortcut.attr("Function")?.parse().ok()?,
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Faders de playback do console (config do `.qxw` + valor de runtime).
pub fn console_faders_info(timer: &MasterTimer) -> Vec<ConsoleFaderInfo> {
    timer
        .console_faders()
        .iter()
        .map(|fader| ConsoleFaderInfo {
            slot: fader.slot,
            function: fader.group.is_none().then_some(fader.function),
            group: fader.group,
            mode: match fader.mode {
                EngineFaderMode::Intensity => ConsoleFaderMode::Intensity,
                EngineFaderMode::Temp => ConsoleFaderMode::Temp,
                EngineFaderMode::Speed => ConsoleFaderMode::Speed,
                EngineFaderMode::Group => ConsoleFaderMode::Group,
                EngineFaderMode::SpeedMaster => ConsoleFaderMode::SpeedMaster,
                EngineFaderMode::SizeMaster => ConsoleFaderMode::SizeMaster,
            },
            value: fader.value,
        })
        .collect()
}

/// `(grupo do XML)` → evento/informação do protocolo: fixtures únicas na ordem
/// dos heads (o pool usa o conjunto; heads repetidos viram uma fixture só).
pub fn group_info(element: &Element) -> GroupInfo {
    let group = openlights_engine::doc::fixture_group_from_element(element);
    let mut fixtures: Vec<u32> = Vec::new();
    for head in &group.heads {
        if !fixtures.contains(&head.fixture) {
            fixtures.push(head.fixture);
        }
    }
    GroupInfo {
        id: group.id,
        name: group.name,
        fixtures,
        size: GroupSize {
            x: group.size.0,
            y: group.size.1,
        },
        heads: group
            .heads
            .iter()
            .map(|head| GroupHeadInfo {
                x: head.x,
                y: head.y,
                fixture: head.fixture,
                head: head.head,
            })
            .collect(),
        master: 255,
        matrix: false,
    }
}

fn group_has_id(element: &Element, id: u32) -> bool {
    element
        .attr("ID")
        .and_then(|value| value.parse::<u32>().ok())
        == Some(id)
}

/// Estado do programmer para o evento `programmer.state` (também usado pelo
/// host quando uma edição mexe no programmer — STORE/UPDATE).
pub fn programmer_state(timer: &MasterTimer) -> Event {
    Event::ProgrammerState {
        selection: timer.programmer().selection().to_vec(),
        values: timer
            .programmer_values()
            .into_iter()
            .map(|(fixture, channel, value)| ProgrammerValue {
                fixture,
                channel,
                value,
            })
            .collect(),
        origin: timer.programmer().origin(),
        active_edit_target: timer.active_edit_target(),
        effect: timer
            .programmer_effect()
            .map(|effect| ProgrammerEffectInfo {
                kind: effect.kind.clone(),
                size: effect.size,
                speed: effect.speed,
                phase: effect.phase,
                direction: effect.direction.clone(),
            }),
        blind: timer.programmer_blind(),
        fixture_values: timer
            .programmer_fixture_values()
            .into_iter()
            .map(|(fixture, values)| ProgrammerFixtureValues {
                fixture,
                dimmer: values.dimmer,
                red: values.red,
                green: values.green,
                blue: values.blue,
                white: values.white,
                pan: values.pan,
                tilt: values.tilt,
            })
            .collect(),
        attribute_pages: timer
            .programmer_attribute_pages()
            .into_iter()
            .map(|page| AttributePageInfo {
                group: page.group.as_str().to_string(),
                attributes: page
                    .attributes
                    .into_iter()
                    .map(|attribute| AttributeInfo {
                        attribute: attribute.attribute.as_str().to_string(),
                        label: attribute.attribute.label().to_string(),
                        unit: match attribute.attribute.unit() {
                            openlights_engine::fixture_features::AttributeUnit::Degrees => {
                                "degrees"
                            }
                            openlights_engine::fixture_features::AttributeUnit::Percent => {
                                "percent"
                            }
                        }
                        .to_string(),
                        max: attribute.max,
                        values: attribute
                            .values
                            .into_iter()
                            .map(|(fixture, head, value)| AttributeValueInfo {
                                fixture,
                                head,
                                value,
                            })
                            .collect(),
                    })
                    .collect(),
            })
            .collect(),
    }
}

fn scene_state(scene: &openlights_engine::scene::Scene) -> Event {
    Event::SceneState {
        id: scene.id,
        name: scene.name.clone(),
        fade_in: scene.fade_in,
        fade_out: scene.fade_out,
        duration: scene.duration,
        values: scene
            .values()
            .iter()
            .map(|value| SceneValueInfo {
                fixture: value.fixture,
                channel: value.channel,
                value: value.value,
            })
            .collect(),
    }
}

/// Prévia da trajetória (issue 04): um ciclo completo do padrão por membro.
pub fn efx_trail(efx: &openlights_engine::efx::Efx) -> Event {
    const SAMPLES: usize = 64;
    let members = efx
        .fixtures
        .iter()
        .map(|member| EfxTrailMember {
            fixture: member.fixture,
            head: member.head,
            points: (0..=SAMPLES)
                .map(|index| {
                    let iterator = std::f64::consts::TAU * index as f64 / SAMPLES as f64;
                    efx.point(member.direction, member.start_offset, iterator)
                })
                .collect(),
        })
        .collect();
    Event::EfxTrail {
        id: efx.id,
        members,
    }
}

pub fn efx_state(efx: &openlights_engine::efx::Efx) -> Event {
    use openlights_engine::chaser::{Direction, RunOrder, Tempo};
    use openlights_engine::efx::{EfxMode, Propagation};
    Event::EfxState {
        id: efx.id,
        name: efx.name.clone(),
        algorithm: efx.algorithm.as_name().to_string(),
        width: efx.width,
        height: efx.height,
        rotation: efx.rotation,
        start_offset: efx.start_offset,
        is_relative: efx.is_relative,
        fade_in: efx.fade_in,
        fade_out: efx.fade_out,
        duration: efx.duration,
        tempo: match efx.tempo {
            Tempo::Time => "Time",
            Tempo::Beats => "Beats",
        }
        .into(),
        direction: match efx.direction {
            Direction::Forward => "Forward",
            Direction::Backward => "Backward",
        }
        .into(),
        run_order: match efx.run_order {
            RunOrder::Loop => "Loop",
            RunOrder::PingPong => "PingPong",
            RunOrder::SingleShot => "SingleShot",
            RunOrder::Random => "Random",
        }
        .into(),
        propagation: match efx.propagation {
            Propagation::Parallel => "Parallel",
            Propagation::Serial => "Serial",
            Propagation::Asymmetric => "Asymmetric",
        }
        .into(),
        x_offset: efx.x_offset,
        y_offset: efx.y_offset,
        x_frequency: efx.x_frequency,
        y_frequency: efx.y_frequency,
        x_phase: efx.x_phase,
        y_phase: efx.y_phase,
        fixtures: efx
            .fixtures
            .iter()
            .map(|fixture| crate::schema::EfxFixtureInfo {
                fixture: fixture.fixture,
                head: fixture.head,
                mode: match fixture.mode {
                    EfxMode::PanTilt => "pan_tilt",
                    EfxMode::Dimmer => "dimmer",
                    EfxMode::Rgb => "rgb",
                }
                .into(),
                direction: match fixture.direction {
                    Direction::Forward => "Forward",
                    Direction::Backward => "Backward",
                }
                .into(),
                start_offset: fixture.start_offset,
            })
            .collect(),
    }
}

pub fn engine_matricks(info: &MatricksInfo) -> openlights_engine::matricks::Matricks {
    openlights_engine::matricks::Matricks {
        blocks: info.blocks,
        wings: info.wings,
        groups: info.groups,
        interleave: info.interleave,
        phase: info.phase,
        direction: match info.direction {
            MatricksDirection::Forward => openlights_engine::matricks::MatricksDirection::Forward,
            MatricksDirection::Backward => openlights_engine::matricks::MatricksDirection::Backward,
        },
        steps: info.steps,
    }
}

pub fn chaser_state_info(timer: &MasterTimer, id: u32) -> Option<Event> {
    use openlights_engine::chaser::{Direction, RunOrder, SpeedMode, Tempo};
    let chaser = timer.chaser_template(id)?;
    let mode = |mode: SpeedMode| {
        match mode {
            SpeedMode::Default => "Default",
            SpeedMode::Common => "Common",
            SpeedMode::PerStep => "PerStep",
        }
        .to_string()
    };
    let names: std::collections::HashMap<u32, String> = timer
        .function_info()
        .iter()
        .map(|(id, name, _)| (*id, name.clone()))
        .collect();
    Some(Event::ChaserState {
        id: chaser.id,
        name: chaser.name.clone(),
        fade_in: chaser.fade_in,
        fade_out: chaser.fade_out,
        duration: chaser.duration,
        fade_in_mode: mode(chaser.fade_in_mode),
        fade_out_mode: mode(chaser.fade_out_mode),
        duration_mode: mode(chaser.duration_mode),
        direction: match chaser.direction {
            Direction::Forward => "Forward",
            Direction::Backward => "Backward",
        }
        .into(),
        run_order: match chaser.run_order {
            RunOrder::Loop => "Loop",
            RunOrder::PingPong => "PingPong",
            RunOrder::SingleShot => "SingleShot",
            RunOrder::Random => "Random",
        }
        .into(),
        tempo: match chaser.tempo {
            Tempo::Time => "Time",
            Tempo::Beats => "Beats",
        }
        .into(),
        lead: timer.chaser_step(chaser.id).unwrap_or(-1),
        steps: chaser
            .steps
            .iter()
            .map(|step| ChaserStepInfo {
                scene: step.fid,
                name: names.get(&step.fid).cloned().unwrap_or_default(),
                fade_in: step.fade_in,
                hold: step.hold,
                fade_out: step.fade_out,
            })
            .collect(),
    })
}

fn matrix_state(timer: &MasterTimer, id: u32) -> Event {
    let matrix = timer.matrix_template(id).expect("matriz consultada existe");
    let (paused, effective_speed) = timer.matrix_effective_speed(id).unwrap_or((false, 0.0));
    use openlights_engine::chaser::Tempo;
    use openlights_engine::rgbmatrix::{ControlMode, RunOrder};
    use openlights_engine::universe::BlendMode;
    let blend_mode = match matrix.blend_mode {
        BlendMode::Normal => "normal",
        BlendMode::Mask => "mask",
        BlendMode::Additive => "additive",
        BlendMode::Subtractive => "subtractive",
    };
    let control_mode = match matrix.control_mode {
        ControlMode::Rgb => "rgb",
        ControlMode::White => "white",
        ControlMode::Amber => "amber",
        ControlMode::Uv => "uv",
        ControlMode::Dimmer => "dimmer",
        ControlMode::Shutter => "shutter",
    };
    let run_order = match matrix.run_order {
        RunOrder::Loop => "loop",
        RunOrder::PingPong => "ping_pong",
        RunOrder::SingleShot => "single_shot",
    };
    Event::RgbMatrixState {
        id: matrix.id,
        name: matrix.name.clone(),
        fade_in: matrix.fade_in,
        fade_out: matrix.fade_out,
        duration: matrix.duration,
        tempo: match matrix.tempo {
            Tempo::Time => "Time",
            Tempo::Beats => "Beats",
        }
        .into(),
        speed_multiplier: matrix.speed_multiplier,
        paused,
        effective_speed,
        blend_mode: blend_mode.to_string(),
        control_mode: control_mode.to_string(),
        fixture_group: matrix.fixture_group,
        run_order: run_order.to_string(),
        backward: matrix.backward,
        colors: (0..5)
            .map(|index| ColorInfo {
                index: index as u32,
                argb: matrix.color_argb(index as usize),
            })
            .collect(),
        properties: matrix
            .property_specs()
            .into_iter()
            .map(|property| PropertyInfo {
                name: property.name,
                value: property.value,
                kind: property.kind,
                values: property.values,
            })
            .collect(),
    }
}

fn engine_mode(timer: &MasterTimer) -> EngineMode {
    match timer.mode() {
        Mode::Design => EngineMode::Design,
        Mode::Operate => EngineMode::Operate,
    }
}

fn channels_values(timer: &MasterTimer, universe: u32, from: u32, count: u32) -> Event {
    Event::ChannelsValues {
        universe,
        from,
        values: timer.output_values(universe as usize, from as usize, count as usize),
    }
}

fn project_state(timer: &MasterTimer) -> Event {
    // O caminho só muda quando o host adota o projeto (sucesso); um pedido que
    // falha não pode deixar a UI apontando para o arquivo que não carregou.
    Event::ProjectState {
        path: timer.project_path().to_string(),
        dirty: timer.project_dirty(),
    }
}

fn state_code(state: ButtonState) -> u8 {
    match state {
        ButtonState::Inactive => 0,
        ButtonState::Monitoring => 127,
        ButtonState::Active => 255,
    }
}

fn slider_state_value(slider: &VcSlider) -> u8 {
    match &slider.mode {
        SliderMode::Level { value, .. } => *value,
        SliderMode::Playback { .. } => slider.playback_value,
        SliderMode::Submaster | SliderMode::GlobalTransition => 0,
    }
}

fn frame_state(timer: &MasterTimer, id: u32) -> Event {
    Event::FrameState {
        id,
        page: timer
            .vc
            .frame(id)
            .map(|frame| frame.current_page)
            .unwrap_or(0),
    }
}

fn engine_state(timer: &MasterTimer) -> Event {
    Event::EngineState {
        mode: engine_mode(timer),
        blackout: timer.blackout,
        grandmaster: timer.doc.universes()[0].grandmaster().value,
        global_transition_ms: timer.doc.global_transition_time(),
        blind: timer.blind,
        bpm: timer.bpm(),
    }
}

/// `commands.jsonl` (spec 06 §2): uma linha por comando aplicado, com o tick.
pub struct CommandLog {
    file: Option<std::fs::File>,
}

impl CommandLog {
    pub fn disabled() -> Self {
        Self { file: None }
    }

    pub fn create(path: &std::path::Path) -> std::io::Result<Self> {
        Ok(Self {
            file: Some(std::fs::File::create(path)?),
        })
    }

    pub fn record(&mut self, tick: u64, command: &Command) {
        let Some(file) = &mut self.file else {
            return;
        };
        let line = serde_json::json!({ "tick": tick, "command": command });
        let _ = writeln!(file, "{line}");
    }
}

/// Lê um `commands.jsonl` para replay no harness.
pub fn read_log(path: &std::path::Path) -> std::io::Result<Vec<(u64, Command)>> {
    let text = std::fs::read_to_string(path)?;
    let mut out = Vec::new();
    for line in text.lines() {
        let value: serde_json::Value = serde_json::from_str(line)
            .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))?;
        let tick = value["tick"].as_u64().unwrap_or(0);
        let command: Command = serde_json::from_value(value["command"].clone())
            .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))?;
        out.push((tick, command));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use openlights_engine::doc::FixtureDefCache;
    use openlights_engine::fixture_def::FixtureDef;
    use openlights_engine::rgbmatrix::ScriptCache;
    use openlights_engine::workspace::Workspace;

    const MINILED: &str = include_str!("../../../packages/engine/testdata/Generic-MiniLED.qxf");
    const FIXTURE: &str = "<Fixture><Manufacturer>Generic</Manufacturer><Model>MiniLED</Model><Mode>6ch</Mode><ID>0</ID><Name>F</Name><Universe>0</Universe><Address>0</Address><Channels>6</Channels></Fixture>";

    fn make_timer(functions: &str, vc: &str) -> MasterTimer {
        let def = FixtureDef::load(MINILED).unwrap();
        let mut defs = FixtureDefCache::new();
        defs.insert(("Generic".to_string(), "MiniLED".to_string()), def);
        let xml = format!(
            "<?xml version=\"1.0\"?>\n<!DOCTYPE Workspace>\n<Workspace xmlns=\"x\"><Engine><InputOutputMap><Universe Name=\"U1\" ID=\"0\"/></InputOutputMap>{FIXTURE}{functions}</Engine><VirtualConsole>{vc}</VirtualConsole></Workspace>"
        );
        let workspace = Workspace::load(&xml).unwrap();
        let mut timer = MasterTimer::new(&workspace, &defs, &ScriptCache::default());
        timer.set_mode(openlights_engine::mastertimer::Mode::Operate);
        timer
    }

    fn toggle_scene_timer() -> MasterTimer {
        make_timer(
            "<Function ID=\"0\" Type=\"Scene\" Name=\"S\"><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"0\"/><FixtureVal ID=\"0\">5,200</FixtureVal></Function>",
            "<Frame><Button ID=\"20\"><Function ID=\"0\"/><Action>Toggle</Action></Button></Frame>",
        )
    }

    #[test]
    fn programmer_set_attribute_percent_and_degrees() {
        // MiniLED: Red é 8-bit; 50 % → 128 e a página Color carrega o valor.
        let mut timer = make_timer(
            "<Function ID=\"0\" Type=\"Scene\" Name=\"S\"><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"0\"/></Function>",
            "",
        );
        let mut context = DispatchContext::default();
        apply_command_ctx(
            &Command::ProgrammerSelect {
                fixtures: vec![0],
                groups: vec![],
                toggle: false,
            },
            &mut timer,
            &mut context,
            0,
        );
        context.request = None;
        let events = apply_command_ctx(
            &Command::ProgrammerSetAttribute {
                attribute: "Red".into(),
                value: 50.0,
            },
            &mut timer,
            &mut context,
            1,
        );
        let state = events
            .iter()
            .rev()
            .find_map(|event| match event {
                Event::ProgrammerState {
                    values,
                    attribute_pages,
                    ..
                } => Some((values.clone(), attribute_pages.clone())),
                _ => None,
            })
            .expect("programmer.state");
        assert!(
            state.0.iter().any(|value| value.value == 128),
            "50 % de Red = 128: {:?}",
            state.0
        );
        let color = state
            .1
            .iter()
            .find(|page| page.group == "Color")
            .expect("página Color");
        let red = color
            .attributes
            .iter()
            .find(|attribute| attribute.attribute == "Red")
            .expect("atributo Red");
        assert_eq!(red.unit, "percent");
        // 128/255 = 50,2 % (arredondamento do DMX).
        assert_eq!(red.values[0].value, 50.2);

        // Atributo que a seleção não tem → erro.
        let events = apply_command_ctx(
            &Command::ProgrammerSetAttribute {
                attribute: "Pan".into(),
                value: 10.0,
            },
            &mut timer,
            &mut context,
            2,
        );
        assert!(
            events
                .iter()
                .any(|event| matches!(event, Event::Error { .. }))
        );
        // Atributo desconhecido → erro.
        let events = apply_command_ctx(
            &Command::ProgrammerSetAttribute {
                attribute: "Nope".into(),
                value: 10.0,
            },
            &mut timer,
            &mut context,
            3,
        );
        assert!(
            events
                .iter()
                .any(|event| matches!(event, Event::Error { .. }))
        );
    }

    #[test]
    fn programmer_set_attribute_degrees_16bit() {
        let def = "<?xml version=\"1.0\"?>\n<!DOCTYPE FixtureDefinition>\n<FixtureDefinition xmlns=\"x\">\
<Manufacturer>Test</Manufacturer><Model>Head</Model><Type>Moving Head</Type>\
<Channel Name=\"Pan\" Preset=\"PositionPan\"/>\
<Channel Name=\"Pan Fine\" Preset=\"PositionPanFine\"/>\
<Channel Name=\"Tilt\" Preset=\"PositionTilt\"/>\
<Mode Name=\"3ch\"><Channel Number=\"0\">Pan</Channel><Channel Number=\"1\">Pan Fine</Channel><Channel Number=\"2\">Tilt</Channel>\
<Head><Channel>0</Channel><Channel>1</Channel><Channel>2</Channel></Head>\
<Physical><Focus Type=\"Fixed\" PanMax=\"360\" TiltMax=\"270\"/></Physical></Mode>\
</FixtureDefinition>";
        let xml = "<?xml version=\"1.0\"?>\n<!DOCTYPE Workspace>\n<Workspace xmlns=\"x\"><Engine>\
<InputOutputMap><Universe Name=\"U1\" ID=\"0\"/></InputOutputMap>\
<Fixture><Manufacturer>Test</Manufacturer><Model>Head</Model><Mode>3ch</Mode><ID>0</ID><Name>H</Name><Universe>0</Universe><Address>0</Address><Channels>3</Channels></Fixture>\
</Engine></Workspace>";
        let workspace = Workspace::load(xml).unwrap();
        let mut defs = FixtureDefCache::new();
        defs.insert(
            ("Test".into(), "Head".into()),
            openlights_engine::fixture_def::FixtureDef::load(def).unwrap(),
        );
        let mut timer = MasterTimer::new(&workspace, &defs, &ScriptCache::default());
        timer.set_mode(openlights_engine::mastertimer::Mode::Operate);
        let mut context = DispatchContext::default();
        apply_command_ctx(
            &Command::ProgrammerSelect {
                fixtures: vec![0],
                groups: vec![],
                toggle: false,
            },
            &mut timer,
            &mut context,
            0,
        );
        let events = apply_command_ctx(
            &Command::ProgrammerSetAttribute {
                attribute: "Pan".into(),
                value: 180.0,
            },
            &mut timer,
            &mut context,
            1,
        );
        let values = events
            .iter()
            .rev()
            .find_map(|event| match event {
                Event::ProgrammerState {
                    values,
                    attribute_pages,
                    ..
                } => Some((values.clone(), attribute_pages.clone())),
                _ => None,
            })
            .expect("programmer.state");
        // 180° de 360° = metade → 32767 (MSB 127, LSB 255).
        assert!(
            values
                .0
                .iter()
                .any(|value| value.channel == 0 && value.value == 127)
        );
        assert!(
            values
                .0
                .iter()
                .any(|value| value.channel == 1 && value.value == 255)
        );
        let position = values
            .1
            .iter()
            .find(|page| page.group == "Position")
            .expect("página Position");
        let pan = position
            .attributes
            .iter()
            .find(|attribute| attribute.attribute == "Pan")
            .expect("atributo Pan");
        assert_eq!(pan.unit, "degrees");
        assert_eq!(pan.values[0].value, 180.0);
    }

    #[test]
    fn efx_query_and_set_property() {
        let mut timer = make_timer(
            "<Function ID=\"7\" Name=\"Mov\" Type=\"EFX\">\
<Speed Duration=\"20000\" FadeIn=\"0\" FadeOut=\"0\"/>\
<PropagationMode>Parallel</PropagationMode>\
<Direction>Forward</Direction>\
<RunOrder>Loop</RunOrder>\
<Algorithm>Circle</Algorithm>\
<Width>127</Width><Height>127</Height><Rotation>0</Rotation>\
<StartOffset>0</StartOffset><IsRelative>0</IsRelative>\
<Axis Name=\"X\"><Offset>127</Offset><Frequency>2</Frequency><Phase>1.57</Phase></Axis>\
<Axis Name=\"Y\"><Offset>127</Offset><Frequency>3</Frequency><Phase>0</Phase></Axis>\
<Fixture><ID>0</ID><Head>0</Head><Mode>0</Mode><Direction>Forward</Direction><StartOffset>0</StartOffset></Fixture>\
</Function>",
            "",
        );
        let mut context = DispatchContext::default();
        let events = apply_command_ctx(&Command::QueryEfx { id: 7 }, &mut timer, &mut context, 0);
        let state = events
            .iter()
            .find_map(|event| match event {
                Event::EfxState {
                    algorithm,
                    fixtures,
                    ..
                } => Some((algorithm.clone(), fixtures.len())),
                _ => None,
            })
            .expect("efx.state");
        assert_eq!(state, ("Circle".into(), 1));
        assert!(Command::QueryEfx { id: 7 }.is_read_only());

        apply_command_ctx(
            &Command::EfxSetProperty {
                id: 7,
                property: "algorithm".into(),
                value: "Leaf".into(),
            },
            &mut timer,
            &mut context,
            1,
        );
        assert_eq!(
            context.request,
            Some(ProjectRequest::Edit(EditRequest::EfxSetProperty {
                id: 7,
                property: "algorithm".into(),
                value: "Leaf".into(),
            }))
        );

        // EFX inexistente → erro, sem pedido.
        context.request = None;
        let events = apply_command_ctx(&Command::QueryEfx { id: 99 }, &mut timer, &mut context, 2);
        assert!(
            events
                .iter()
                .any(|event| matches!(event, Event::Error { .. }))
        );
    }

    #[test]
    fn efx_add_selection_set_member_and_preview() {
        let mut timer = make_timer(
            "<Function ID=\"7\" Type=\"EFX\" Name=\"Mov\">\
<Speed Duration=\"20000\" FadeIn=\"0\" FadeOut=\"0\"/>\
<PropagationMode>Parallel</PropagationMode>\
<Direction>Forward</Direction>\
<RunOrder>Loop</RunOrder>\
<Algorithm>Circle</Algorithm>\
<Width>127</Width><Height>127</Height><Rotation>0</Rotation>\
<StartOffset>0</StartOffset><IsRelative>0</IsRelative>\
<Axis Name=\"X\"><Offset>127</Offset><Frequency>2</Frequency><Phase>1.57</Phase></Axis>\
<Axis Name=\"Y\"><Offset>127</Offset><Frequency>3</Frequency><Phase>0</Phase></Axis>\
<Fixture><ID>0</ID><Head>0</Head><Mode>0</Mode><Direction>Forward</Direction><StartOffset>0</StartOffset></Fixture>\
</Function>",
            "",
        );
        let mut context = DispatchContext::default();

        // Sem seleção → erro e nenhum pedido.
        let events = apply_command_ctx(
            &Command::EfxAddSelection { id: 7 },
            &mut timer,
            &mut context,
            0,
        );
        assert!(
            events
                .iter()
                .any(|event| matches!(event, Event::Error { .. }))
        );
        assert_eq!(context.request, None);

        // Seleção [0] → membros expandidos em heads (MiniLED tem 1 head).
        apply_command_ctx(
            &Command::ProgrammerSelect {
                fixtures: vec![0],
                groups: vec![],
                toggle: false,
            },
            &mut timer,
            &mut context,
            1,
        );
        context.request = None;
        apply_command_ctx(
            &Command::EfxAddSelection { id: 7 },
            &mut timer,
            &mut context,
            2,
        );
        assert_eq!(
            context.request,
            Some(ProjectRequest::Edit(EditRequest::EfxAddSelection {
                id: 7,
                members: vec![(0, 0)],
            }))
        );

        // set_member: direção inválida → erro; válida → pedido.
        context.request = None;
        let events = apply_command_ctx(
            &Command::EfxSetMember {
                id: 7,
                fixture: 0,
                head: 0,
                direction: "Sideways".into(),
                start_offset: 0,
            },
            &mut timer,
            &mut context,
            3,
        );
        assert!(
            events
                .iter()
                .any(|event| matches!(event, Event::Error { .. }))
        );
        assert_eq!(context.request, None);
        apply_command_ctx(
            &Command::EfxSetMember {
                id: 7,
                fixture: 0,
                head: 0,
                direction: "Backward".into(),
                start_offset: 90,
            },
            &mut timer,
            &mut context,
            4,
        );
        assert_eq!(
            context.request,
            Some(ProjectRequest::Edit(EditRequest::EfxSetMember {
                id: 7,
                fixture: 0,
                head: 0,
                direction: "Backward".into(),
                start_offset: 90,
            }))
        );

        // Preview: um ciclo por membro (65 pontos) e consulta read-only.
        let events = apply_command_ctx(
            &Command::QueryEfxPreview { id: 7 },
            &mut timer,
            &mut context,
            5,
        );
        let members = events
            .iter()
            .find_map(|event| match event {
                Event::EfxTrail { members, .. } => Some(members.clone()),
                _ => None,
            })
            .expect("efx.trail");
        assert_eq!(members.len(), 1);
        assert_eq!(members[0].fixture, 0);
        assert_eq!(members[0].points.len(), 65);
        assert!(Command::QueryEfxPreview { id: 7 }.is_read_only());
    }

    #[test]
    fn groups_query_create_set_and_delete() {
        let xml = "<?xml version=\"1.0\"?>\n<!DOCTYPE Workspace>\n<Workspace xmlns=\"x\"><Engine>\
<Fixture><Manufacturer>Generic</Manufacturer><Model>MiniLED</Model><Mode>6ch</Mode><ID>0</ID><Name>F0</Name><Universe>0</Universe><Address>0</Address><Channels>6</Channels></Fixture>\
<Fixture><Manufacturer>Generic</Manufacturer><Model>MiniLED</Model><Mode>6ch</Mode><ID>1</ID><Name>F1</Name><Universe>0</Universe><Address>6</Address><Channels>6</Channels></Fixture>\
<FixtureGroup ID=\"0\"><Name>Frente</Name><Size X=\"3\" Y=\"1\"/><Head X=\"0\" Y=\"0\" Fixture=\"0\">0</Head><Head X=\"1\" Y=\"0\" Fixture=\"1\">0</Head><Head X=\"2\" Y=\"0\" Fixture=\"0\">0</Head></FixtureGroup>\
</Engine></Workspace>";
        let workspace = Workspace::load(xml).unwrap();
        let mut timer =
            MasterTimer::new(&workspace, &FixtureDefCache::new(), &ScriptCache::default());
        let mut context = DispatchContext {
            fixture_groups: workspace.engine.fixture_groups.clone(),
            ..Default::default()
        };

        // Query: fixtures únicas na ordem dos heads.
        let events = apply_command_ctx(&Command::QueryGroups, &mut timer, &mut context, 0);
        let groups = events
            .iter()
            .find_map(|event| match event {
                Event::GroupsList { groups } => Some(groups.clone()),
                _ => None,
            })
            .expect("groups.list");
        assert_eq!(
            groups,
            vec![GroupInfo {
                id: 0,
                name: "Frente".into(),
                fixtures: vec![0, 1],
                size: GroupSize { x: 3, y: 1 },
                heads: vec![
                    GroupHeadInfo {
                        x: 0,
                        y: 0,
                        fixture: 0,
                        head: 0,
                    },
                    GroupHeadInfo {
                        x: 1,
                        y: 0,
                        fixture: 1,
                        head: 0,
                    },
                    GroupHeadInfo {
                        x: 2,
                        y: 0,
                        fixture: 0,
                        head: 0,
                    },
                ],
                master: 255,
                matrix: false,
            }]
        );

        // Create: pedido tipado para o host.
        apply_command_ctx(
            &Command::GroupCreate {
                name: "Palco".into(),
                fixtures: vec![0, 1],
            },
            &mut timer,
            &mut context,
            1,
        );
        assert_eq!(
            context.request,
            Some(ProjectRequest::Edit(EditRequest::GroupCreate {
                name: "Palco".into(),
                fixtures: vec![0, 1]
            }))
        );

        // Grupo inexistente: erro e nenhum pedido.
        context.request = None;
        let events = apply_command_ctx(
            &Command::GroupSetFixtures {
                id: 9,
                fixtures: vec![0],
            },
            &mut timer,
            &mut context,
            2,
        );
        assert!(events.iter().any(|e| matches!(e, Event::Error { .. })));
        assert_eq!(context.request, None);

        apply_command_ctx(
            &Command::GroupSetFixtures {
                id: 0,
                fixtures: vec![0, 1],
            },
            &mut timer,
            &mut context,
            3,
        );
        assert_eq!(
            context.request,
            Some(ProjectRequest::Edit(EditRequest::GroupSetFixtures {
                id: 0,
                fixtures: vec![0, 1]
            }))
        );

        // Grade explícita (X×Y + heads) → pedido tipado; grupo inexistente é erro.
        context.request = None;
        let heads = vec![
            GroupHeadInfo {
                x: 0,
                y: 0,
                fixture: 0,
                head: 0,
            },
            GroupHeadInfo {
                x: 1,
                y: 0,
                fixture: 1,
                head: 0,
            },
        ];
        apply_command_ctx(
            &Command::GroupSetLayout {
                id: 0,
                size: GroupSize { x: 2, y: 1 },
                heads: heads.clone(),
            },
            &mut timer,
            &mut context,
            3,
        );
        assert_eq!(
            context.request,
            Some(ProjectRequest::Edit(EditRequest::GroupSetLayout {
                id: 0,
                size: GroupSize { x: 2, y: 1 },
                heads,
            }))
        );
        context.request = None;
        let events = apply_command_ctx(
            &Command::GroupSetLayout {
                id: 9,
                size: GroupSize { x: 1, y: 1 },
                heads: vec![],
            },
            &mut timer,
            &mut context,
            3,
        );
        assert!(events.iter().any(|e| matches!(e, Event::Error { .. })));
        assert_eq!(context.request, None);

        context.request = None;
        apply_command_ctx(&Command::GroupDelete { id: 0 }, &mut timer, &mut context, 4);
        assert_eq!(
            context.request,
            Some(ProjectRequest::Edit(EditRequest::GroupDelete { id: 0 }))
        );

        // rename → pedido tipado; nome vazio e grupo inexistente são erro (issue 35).
        context.request = None;
        apply_command_ctx(
            &Command::GroupRename {
                id: 0,
                name: "Palco Novo".into(),
            },
            &mut timer,
            &mut context,
            5,
        );
        assert_eq!(
            context.request,
            Some(ProjectRequest::Edit(EditRequest::GroupRename {
                id: 0,
                name: "Palco Novo".into()
            }))
        );
        context.request = None;
        let events = apply_command_ctx(
            &Command::GroupRename {
                id: 0,
                name: "  ".into(),
            },
            &mut timer,
            &mut context,
            6,
        );
        assert!(context.request.is_none());
        assert!(
            events
                .iter()
                .any(|event| matches!(event, Event::Error { .. }))
        );

        // Observadores só leem: as mutações não são `read_only`.
        assert!(Command::QueryGroups.is_read_only());
        assert!(
            !Command::GroupCreate {
                name: "X".into(),
                fixtures: vec![]
            }
            .is_read_only()
        );

        // Master da bancada: fica no engine e emite o evento.
        context.request = None;
        let events = apply_command_ctx(
            &Command::GroupSetMaster { id: 0, value: 128 },
            &mut timer,
            &mut context,
            5,
        );
        assert_eq!(timer.group_master(0), 128);
        assert!(
            events
                .iter()
                .any(|event| matches!(event, Event::GroupMaster { id: 0, value: 128 }))
        );
    }

    #[test]
    fn console_query_set_cell_and_scene_create_binding() {
        let mut timer = toggle_scene_timer();
        let mut page = Element::new("ConsolePage");
        page.attrs.push(("ID".into(), "0".into()));
        let mut cell = Element::new("Cell");
        cell.attrs.push(("Slot".into(), "4".into()));
        cell.attrs.push(("Function".into(), "0".into()));
        page.children
            .push(openlights_engine::xml::Node::Element(cell));
        let mut shortcuts_block = Element::new("ConsoleShortcuts");
        let mut shortcut = Element::new("Shortcut");
        shortcut.attrs.push(("Key".into(), "1".into()));
        shortcut.attrs.push(("Function".into(), "0".into()));
        shortcuts_block
            .children
            .push(openlights_engine::xml::Node::Element(shortcut));
        let mut context = DispatchContext {
            console_pages: vec![page],
            console_shortcuts: Some(shortcuts_block),
            ..Default::default()
        };

        // Query → página tipada (slots 0-based).
        let events = apply_command_ctx(&Command::QueryConsole, &mut timer, &mut context, 0);
        let (pages, shortcuts) = events
            .iter()
            .find_map(|event| match event {
                Event::ConsoleList {
                    pages, shortcuts, ..
                } => Some((pages.clone(), shortcuts.clone())),
                _ => None,
            })
            .expect("console.list");
        assert_eq!(
            shortcuts,
            vec![crate::schema::ConsoleShortcutInfo {
                key: "1".into(),
                function: 0
            }]
        );
        assert_eq!(
            pages,
            vec![ConsolePageInfo {
                id: 0,
                name: String::new(),
                cells: vec![ConsoleCellInfo {
                    slot: 4,
                    function: 0
                }],
            }]
        );
        assert!(Command::QueryConsole.is_read_only());

        // set_cell → pedido tipado (None = limpar o slot).
        apply_command_ctx(
            &Command::ConsoleSetCell {
                page: 0,
                slot: 7,
                function: Some(0),
            },
            &mut timer,
            &mut context,
            1,
        );
        assert_eq!(
            context.request,
            Some(ProjectRequest::Edit(EditRequest::ConsoleSetCell {
                page: 0,
                slot: 7,
                function: Some(0),
            }))
        );
        context.request = None;
        apply_command_ctx(
            &Command::ConsoleSetCell {
                page: 0,
                slot: 7,
                function: None,
            },
            &mut timer,
            &mut context,
            2,
        );
        assert_eq!(
            context.request,
            Some(ProjectRequest::Edit(EditRequest::ConsoleSetCell {
                page: 0,
                slot: 7,
                function: None,
            }))
        );

        // add_page → pedido tipado (issue 34).
        context.request = None;
        apply_command_ctx(&Command::ConsoleAddPage, &mut timer, &mut context, 3);
        assert_eq!(
            context.request,
            Some(ProjectRequest::Edit(EditRequest::ConsoleAddPage))
        );

        // Atalhos: substitui o mapa (pedido tipado).
        context.request = None;
        apply_command_ctx(
            &Command::ConsoleSetShortcuts {
                shortcuts: vec![crate::schema::ConsoleShortcutInfo {
                    key: "2".into(),
                    function: 0,
                }],
            },
            &mut timer,
            &mut context,
            3,
        );
        assert_eq!(
            context.request,
            Some(ProjectRequest::Edit(EditRequest::ConsoleSetShortcuts {
                shortcuts: vec![crate::schema::ConsoleShortcutInfo {
                    key: "2".into(),
                    function: 0
                }]
            }))
        );

        // `scene.create` com célula leva o vínculo no pedido.
        context.request = None;
        apply_command_ctx(
            &Command::SceneCreate {
                name: "Nova".into(),
                page: Some(0),
                slot: Some(2),
            },
            &mut timer,
            &mut context,
            3,
        );
        assert_eq!(
            context.request,
            Some(ProjectRequest::Edit(EditRequest::SceneCreate {
                name: "Nova".into(),
                page: Some(0),
                slot: Some(2),
            }))
        );

        // `console.generate_scenes` → pedido tipado (o host aplica o plano).
        context.request = None;
        let events = apply_command_ctx(
            &Command::ConsoleGenerateScenes {
                groups: vec![0],
                categories: vec![
                    crate::schema::SceneWizardCategory::Dimmer,
                    crate::schema::SceneWizardCategory::Color,
                ],
                matrix_scripts: vec!["Rainbow".into()],
                brighten: true,
                create_groups: false,
            },
            &mut timer,
            &mut context,
            4,
        );
        assert!(
            events
                .iter()
                .any(|event| matches!(event, Event::Ack { .. }))
        );
        assert_eq!(
            context.request,
            Some(ProjectRequest::Edit(EditRequest::SceneWizardGenerate {
                groups: vec![0],
                categories: vec![
                    crate::schema::SceneWizardCategory::Dimmer,
                    crate::schema::SceneWizardCategory::Color,
                ],
                matrix_scripts: vec!["Rainbow".into()],
                brighten: true,
                create_groups: false,
            }))
        );
        assert!(
            !Command::ConsoleGenerateScenes {
                groups: vec![],
                categories: vec![],
                matrix_scripts: vec![],
                brighten: false,
                create_groups: false,
            }
            .is_read_only()
        );

        // Sem categoria nem efeito → erro, sem pedido.
        context.request = None;
        let events = apply_command_ctx(
            &Command::ConsoleGenerateScenes {
                groups: vec![0],
                categories: vec![],
                matrix_scripts: vec![],
                brighten: false,
                create_groups: false,
            },
            &mut timer,
            &mut context,
            5,
        );
        assert!(events.iter().any(|event| matches!(
            event,
            Event::Error { command, .. } if command == "console.generate_scenes"
        )));
        assert_eq!(context.request, None);

        // Só efeitos animados (sem categoria estática) é válido.
        let events = apply_command_ctx(
            &Command::ConsoleGenerateScenes {
                groups: vec![0],
                categories: vec![],
                matrix_scripts: vec!["Rainbow".into()],
                brighten: false,
                create_groups: false,
            },
            &mut timer,
            &mut context,
            6,
        );
        assert!(
            events
                .iter()
                .any(|event| matches!(event, Event::Ack { .. }))
        );
        assert!(context.request.is_some());

        // A consulta do wizard é read-only e vira pedido ao host.
        assert!(Command::QuerySceneWizard.is_read_only());
        let _ = apply_command_ctx(&Command::QuerySceneWizard, &mut timer, &mut context, 6);
        assert_eq!(context.request, Some(ProjectRequest::SceneWizard));
    }

    #[test]
    fn palettes_query_lists_project_palettes() {
        let mut timer = toggle_scene_timer();
        let mut palette = Element::new("Palette");
        palette.attrs.push(("ID".into(), "3".into()));
        palette.attrs.push(("Type".into(), "Color".into()));
        palette.attrs.push(("Name".into(), "Branco Quente".into()));
        palette.attrs.push(("Value".into(), "#FFE9C4".into()));
        let mut context = DispatchContext {
            palettes: vec![palette],
            ..Default::default()
        };
        let events = apply_command_ctx(&Command::QueryPalettes, &mut timer, &mut context, 0);
        let palettes = events
            .iter()
            .find_map(|event| match event {
                Event::PalettesList { palettes } => Some(palettes.clone()),
                _ => None,
            })
            .expect("palettes.list");
        assert_eq!(palettes.len(), 1);
        assert_eq!(palettes[0].id, 3);
        assert_eq!(palettes[0].palette_type, "Color");
        assert_eq!(palettes[0].value, "#FFE9C4");
        assert!(Command::QueryPalettes.is_read_only());
    }

    #[test]
    fn programmer_commands_emit_state_store_and_apply_palette() {
        let mut timer = toggle_scene_timer();
        let mut context = DispatchContext::default();
        let last_state = |events: &[Event]| {
            events
                .iter()
                .find_map(|event| match event {
                    Event::ProgrammerState {
                        selection,
                        values,
                        origin,
                        ..
                    } => Some((selection.clone(), values.clone(), *origin)),
                    _ => None,
                })
                .expect("programmer.state")
        };

        let events = apply_command_ctx(
            &Command::ProgrammerSelect {
                fixtures: vec![0],
                groups: vec![],
                toggle: false,
            },
            &mut timer,
            &mut context,
            0,
        );
        let (selection, values, origin) = last_state(&events);
        assert_eq!(selection, vec![0]);
        assert!(values.is_empty());
        assert_eq!(origin, None);

        let events = apply_command_ctx(
            &Command::ProgrammerSetValue {
                fixture: 0,
                channel: 2,
                value: 255,
            },
            &mut timer,
            &mut context,
            1,
        );
        let (_, values, _) = last_state(&events);
        assert_eq!(
            values,
            vec![ProgrammerValue {
                fixture: 0,
                channel: 2,
                value: 255
            }]
        );

        // Aplica uma paleta Color nos selecionados (MiniLED: 2=R, 3=G, 4=B).
        let mut palette = Element::new("Palette");
        palette.attrs.push(("ID".into(), "0".into()));
        palette.attrs.push(("Type".into(), "Color".into()));
        palette.attrs.push(("Name".into(), "Laranja".into()));
        palette.attrs.push(("Value".into(), "#FF8000".into()));
        context.palettes = vec![palette];
        let events = apply_command_ctx(
            &Command::ProgrammerApplyPalette { id: 0 },
            &mut timer,
            &mut context,
            2,
        );
        let (_, values, _) = last_state(&events);
        assert_eq!(
            values,
            vec![
                ProgrammerValue {
                    fixture: 0,
                    channel: 2,
                    value: 255
                },
                ProgrammerValue {
                    fixture: 0,
                    channel: 3,
                    value: 128
                },
                ProgrammerValue {
                    fixture: 0,
                    channel: 4,
                    value: 0
                },
            ]
        );

        // Edição de paletas do pool (issue 21): pedidos tipados; vazio é erro.
        context.request = None;
        apply_command_ctx(
            &Command::PaletteCreate {
                palette_type: "Color".into(),
                name: "Azul".into(),
                value: "#0000FF".into(),
            },
            &mut timer,
            &mut context,
            3,
        );
        assert_eq!(
            context.request,
            Some(ProjectRequest::Edit(EditRequest::PaletteCreate {
                palette_type: "Color".into(),
                name: "Azul".into(),
                value: "#0000FF".into(),
            }))
        );
        context.request = None;
        apply_command_ctx(
            &Command::PaletteCapture {
                group: "Position".into(),
                name: "Pos 1".into(),
            },
            &mut timer,
            &mut context,
            4,
        );
        assert_eq!(
            context.request,
            Some(ProjectRequest::Edit(EditRequest::PaletteCapture {
                group: "Position".into(),
                name: "Pos 1".into(),
            }))
        );
        context.request = None;
        apply_command_ctx(
            &Command::PaletteSetValue {
                id: 0,
                value: "".into(),
            },
            &mut timer,
            &mut context,
            5,
        );
        assert!(context.request.is_none());

        // STORE → pedido tipado com os valores staged.
        apply_command_ctx(
            &Command::ProgrammerStore {
                name: "Nova".into(),
                page: None,
                slot: None,
                mode: None,
            },
            &mut timer,
            &mut context,
            3,
        );
        assert_eq!(
            context.request,
            Some(ProjectRequest::Edit(EditRequest::ProgrammerStore {
                name: "Nova".into(),
                values: vec![(0, 2, 255), (0, 3, 128), (0, 4, 0)],
                effect: None,
                page: None,
                slot: None,
                mode: ConsoleStoreMode::Overwrite,
            }))
        );

        // CLEAR limpa valores e mantém a seleção; store vazio é erro.
        let events = apply_command_ctx(&Command::ProgrammerClear, &mut timer, &mut context, 4);
        let (selection, values, origin) = last_state(&events);
        assert_eq!(selection, vec![0]);
        assert!(values.is_empty());
        assert_eq!(origin, None);
        context.request = None;
        let events = apply_command_ctx(
            &Command::ProgrammerStore {
                name: "X".into(),
                page: None,
                slot: None,
                mode: None,
            },
            &mut timer,
            &mut context,
            5,
        );
        assert!(
            events
                .iter()
                .any(|event| matches!(event, Event::Error { .. }))
        );
        assert_eq!(context.request, None);

        // Fixture/canal inválidos → error.
        let events = apply_command_ctx(
            &Command::ProgrammerSetValue {
                fixture: 9,
                channel: 0,
                value: 1,
            },
            &mut timer,
            &mut context,
            6,
        );
        assert!(
            events
                .iter()
                .any(|event| matches!(event, Event::Error { .. }))
        );
    }

    #[test]
    fn programmer_load_scene_and_update_request_only_changed() {
        let mut timer = toggle_scene_timer();
        let mut context = DispatchContext::default();
        let state = |events: &[Event]| {
            events
                .iter()
                .find_map(|event| match event {
                    Event::ProgrammerState {
                        selection,
                        values,
                        origin,
                        ..
                    } => Some((selection.clone(), values.clone(), *origin)),
                    _ => None,
                })
                .expect("programmer.state")
        };

        // UPDATE sem cena carregada → error.
        let events = apply_command_ctx(&Command::ProgrammerUpdate, &mut timer, &mut context, 0);
        assert!(
            events
                .iter()
                .any(|event| matches!(event, Event::Error { .. }))
        );
        assert_eq!(context.request, None);

        // Load: valores staged, seleção vira as fixtures da cena, origem rastreada.
        let events = apply_command_ctx(
            &Command::ProgrammerLoadScene { id: 0 },
            &mut timer,
            &mut context,
            1,
        );
        let (selection, values, origin) = state(&events);
        assert_eq!(origin, Some(0));
        assert_eq!(selection, vec![0]);
        assert_eq!(
            values,
            vec![ProgrammerValue {
                fixture: 0,
                channel: 5,
                value: 200
            }]
        );
        assert_eq!(context.request, None); // load não mexe no documento

        // Issue 30: valores semânticos por fixture (canal 5 = White do MiniLED).
        let semantic = events
            .iter()
            .find_map(|event| match event {
                Event::ProgrammerState { fixture_values, .. } => Some(fixture_values.clone()),
                _ => None,
            })
            .expect("programmer.state");
        assert_eq!(semantic.len(), 1);
        assert_eq!(semantic[0].fixture, 0);
        assert_eq!(semantic[0].white, Some(200));
        assert_eq!(semantic[0].dimmer, None);

        // Nada alterado → error (não vira pedido de edição).
        let events = apply_command_ctx(&Command::ProgrammerUpdate, &mut timer, &mut context, 2);
        assert!(
            events
                .iter()
                .any(|event| matches!(event, Event::Error { .. }))
        );
        assert_eq!(context.request, None);

        // Altera um canal → o UPDATE vira pedido tipado com só o alterado.
        apply_command_ctx(
            &Command::ProgrammerSetValue {
                fixture: 0,
                channel: 5,
                value: 255,
            },
            &mut timer,
            &mut context,
            3,
        );
        apply_command_ctx(&Command::ProgrammerUpdate, &mut timer, &mut context, 4);
        assert_eq!(
            context.request,
            Some(ProjectRequest::Edit(EditRequest::ProgrammerUpdate {
                scene: 0,
                values: vec![(0, 5, 255)],
            }))
        );

        // Cena inexistente no load → error.
        let events = apply_command_ctx(
            &Command::ProgrammerLoadScene { id: 9 },
            &mut timer,
            &mut context,
            5,
        );
        assert!(
            events
                .iter()
                .any(|event| matches!(event, Event::Error { .. }))
        );
    }

    /// E1: UPDATE rápido resolve a última cena disparada e o Direct Store vira
    /// pedido tipado (com validação de fader e programmer vazio).
    #[test]
    fn programmer_update_active_and_store_to_fader_requests() {
        let mut timer = make_timer(
            "<Function ID=\"0\" Type=\"Scene\" Name=\"A\"><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"0\"/><FixtureVal ID=\"0\">0,200</FixtureVal></Function>",
            "",
        );
        let mut context = DispatchContext::default();

        // Sem cena ativa e sem programmer → error.
        let events = apply_command_ctx(
            &Command::ProgrammerUpdateActive {
                target_function_id: None,
                merge: true,
            },
            &mut timer,
            &mut context,
            0,
        );
        assert!(
            events
                .iter()
                .any(|event| matches!(event, Event::Error { .. }))
        );
        assert_eq!(context.request, None);

        // Dispara a cena (operador) e stage um valor → o alvo é a cena ativa.
        timer.start_function(0);
        apply_command_ctx(
            &Command::ProgrammerSetValue {
                fixture: 0,
                channel: 0,
                value: 123,
            },
            &mut timer,
            &mut context,
            1,
        );
        context.request = None;
        let events = apply_command_ctx(
            &Command::ProgrammerUpdateActive {
                target_function_id: None,
                merge: true,
            },
            &mut timer,
            &mut context,
            2,
        );
        assert!(events.iter().any(|event| matches!(
            event,
            Event::ProgrammerState {
                active_edit_target: Some(0),
                ..
            }
        )));
        assert_eq!(
            context.request,
            Some(ProjectRequest::Edit(EditRequest::ProgrammerUpdateActive {
                target: 0,
                values: vec![(0, 0, 123)],
                merge: true,
            }))
        );

        // Direct Store com valores staged → pedido tipado.
        context.request = None;
        apply_command_ctx(
            &Command::ConsoleStoreToFader {
                page_id: None,
                fader_index: 0,
                mode: crate::schema::ConsoleStoreMode::CreateNew,
                name_hint: None,
            },
            &mut timer,
            &mut context,
            3,
        );
        assert_eq!(
            context.request,
            Some(ProjectRequest::Edit(EditRequest::ConsoleStoreToFader {
                page_id: None,
                fader_index: 0,
                mode: crate::schema::ConsoleStoreMode::CreateNew,
                name_hint: None,
                values: vec![(0, 0, 123)],
                effect: None,
            }))
        );

        // Fader fora da bancada → error (sem pedido).
        context.request = None;
        let events = apply_command_ctx(
            &Command::ConsoleStoreToFader {
                page_id: None,
                fader_index: 9,
                mode: crate::schema::ConsoleStoreMode::Merge,
                name_hint: None,
            },
            &mut timer,
            &mut context,
            4,
        );
        assert!(
            events
                .iter()
                .any(|event| matches!(event, Event::Error { .. }))
        );
        assert_eq!(context.request, None);
    }

    #[test]
    fn locate_commands_emit_state_and_validate() {
        let mut timer = toggle_scene_timer();
        let mut context = DispatchContext::default();
        let events = apply_command_ctx(
            &Command::FixtureLocate {
                fixtures: vec![0],
                on: true,
            },
            &mut timer,
            &mut context,
            0,
        );
        assert!(
            events.iter().any(
                |event| matches!(event, Event::LocateState { fixtures } if fixtures == &vec![0])
            )
        );
        assert_eq!(timer.locate_fixtures(), vec![0]);

        let events = apply_command_ctx(&Command::QueryLocate, &mut timer, &mut context, 1);
        assert!(
            events.iter().any(
                |event| matches!(event, Event::LocateState { fixtures } if fixtures == &vec![0])
            )
        );
        assert!(Command::QueryLocate.is_read_only());

        let events = apply_command_ctx(
            &Command::FixtureLocate {
                fixtures: vec![99],
                on: true,
            },
            &mut timer,
            &mut context,
            2,
        );
        assert!(
            events
                .iter()
                .any(|event| matches!(event, Event::Error { .. }))
        );

        apply_command_ctx(
            &Command::FixtureLocate {
                fixtures: vec![0],
                on: false,
            },
            &mut timer,
            &mut context,
            3,
        );
        assert!(timer.locate_fixtures().is_empty());
    }

    #[test]
    fn press_acks_and_emits_states() {
        let mut timer = toggle_scene_timer();
        let events = apply_command(&Command::WidgetPress { id: 20 }, &mut timer, 7);
        assert_eq!(
            events[0],
            Event::Ack {
                command: "widget.press".into(),
                tick: 7
            }
        );
        assert!(events.contains(&Event::ButtonState { id: 20, state: 255 }));
        assert!(events.contains(&Event::FunctionState {
            id: 0,
            running: true
        }));

        timer.tick(20);
        assert_eq!(timer.output_for(0)[5], 200);

        let events = apply_command(&Command::WidgetPress { id: 20 }, &mut timer, 8);
        assert!(events.contains(&Event::ButtonState { id: 20, state: 0 }));
        assert!(events.contains(&Event::FunctionState {
            id: 0,
            running: false
        }));
    }

    #[test]
    fn set_value_routes_to_slider_and_speed_dial() {
        let mut timer = make_timer(
            "<Function ID=\"4\" Type=\"Scene\" Name=\"M\"><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"0\"/><FixtureVal ID=\"0\">0,255</FixtureVal></Function>",
            "<Slider ID=\"30\"><SliderMode>Level</SliderMode><Level LowLimit=\"32\" HighLimit=\"224\"><Channel Fixture=\"0\"/></Level></Slider><SpeedDial ID=\"9\"><Time>818</Time><Function ID=\"4\" FadeIn=\"0\" FadeOut=\"0\" Duration=\"6\"/></SpeedDial>",
        );
        let events = apply_command(
            &Command::WidgetSetValue { id: 30, value: 128 },
            &mut timer,
            0,
        );
        assert!(events.contains(&Event::SliderState { id: 30, value: 128 }));
        timer.tick(20);
        assert_eq!(timer.output_for(0)[0], 128);

        let events = apply_command(
            &Command::WidgetSetValue { id: 9, value: 1000 },
            &mut timer,
            1,
        );
        assert!(events.contains(&Event::SpeedDialState {
            id: 9,
            ms: 1000,
            factor: 1
        }));
        assert_eq!(timer.scene_template(4).unwrap().duration, 1000);

        // Widget inexistente → error.
        let events = apply_command(&Command::WidgetPress { id: 99 }, &mut timer, 2);
        assert!(matches!(events[1], Event::Error { .. }));
    }

    #[test]
    fn engine_commands_emit_engine_state() {
        let mut timer = toggle_scene_timer();
        let events = apply_command(&Command::GrandmasterSet { value: 128 }, &mut timer, 0);
        assert!(events.contains(&Event::EngineState {
            mode: EngineMode::Operate,
            blackout: false,
            grandmaster: 128,
            global_transition_ms: 0,
            blind: false,
            bpm: 0,
        }));

        let events = apply_command(&Command::EngineBlackout { on: true }, &mut timer, 0);
        assert!(events.contains(&Event::EngineState {
            mode: EngineMode::Operate,
            blackout: true,
            grandmaster: 128,
            global_transition_ms: 0,
            blind: false,
            bpm: 0,
        }));

        // BPM global (issue 19): liga o gerador de batidas e aparece no estado.
        let events = apply_command(&Command::EngineSetBpm { bpm: 120 }, &mut timer, 0);
        assert!(
            events
                .iter()
                .any(|event| matches!(event, Event::EngineState { bpm: 120, .. }))
        );
        assert_eq!(timer.bpm(), 120);

        apply_command(&Command::WidgetPress { id: 20 }, &mut timer, 0);
        timer.tick(20);
        let events = apply_command(&Command::EngineFadeAndStopAll { ms: 30000 }, &mut timer, 1);
        assert!(events.contains(&Event::FunctionState {
            id: 0,
            running: false
        }));
        timer.tick(20);
        assert_eq!(timer.output_for(0)[5], 0);
    }

    #[test]
    fn mode_design_gates_widgets_and_operate_releases() {
        let mut timer = toggle_scene_timer();
        apply_command(
            &Command::EngineSet {
                mode: EngineMode::Design,
            },
            &mut timer,
            0,
        );
        apply_command(&Command::WidgetPress { id: 20 }, &mut timer, 0);
        assert!(!timer.is_running(0)); // Design: ignorado
        timer.tick(20);
        assert_eq!(timer.output_for(0)[5], 0);

        let events = apply_command(
            &Command::EngineSet {
                mode: EngineMode::Operate,
            },
            &mut timer,
            1,
        );
        assert!(events.iter().any(|event| matches!(
            event,
            Event::EngineState {
                mode: EngineMode::Operate,
                ..
            }
        )));
        apply_command(&Command::WidgetPress { id: 20 }, &mut timer, 1);
        assert!(timer.is_running(0));
        timer.tick(20);
        assert_eq!(timer.output_for(0)[5], 200);
    }

    #[test]
    fn queries_return_state_widgets_functions_and_channels() {
        let mut timer = toggle_scene_timer();
        let mut context = DispatchContext {
            virtual_console: None,
            ..Default::default()
        };
        apply_command(&Command::WidgetPress { id: 20 }, &mut timer, 0);
        timer.tick(20);

        let events = apply_command_ctx(&Command::QueryState, &mut timer, &mut context, 1);
        let state = events
            .iter()
            .find_map(|event| match event {
                Event::State {
                    mode,
                    running,
                    buttons,
                    project,
                    ..
                } => Some((*mode, running.clone(), buttons.clone(), project.clone())),
                _ => None,
            })
            .expect("state");
        assert_eq!(state.0, EngineMode::Operate);
        assert_eq!(state.1, vec![0]);
        assert_eq!(state.2, vec![WidgetValue { id: 20, value: 255 }]);
        assert_eq!(state.3.path, "");

        // Layout: a VC de teste (um botão) vira widgets.list.
        let vc = "<VirtualConsole><Frame><Button Caption=\"B\" ID=\"20\"><WindowState X=\"8\" Y=\"16\" Width=\"80\" Height=\"40\"/><Function ID=\"0\"/><Action>Toggle</Action></Button></Frame></VirtualConsole>";
        context.virtual_console = Some(openlights_engine::xml::parse(vc).unwrap().root);
        let events = apply_command_ctx(&Command::QueryWidgets, &mut timer, &mut context, 2);
        let widgets = events
            .iter()
            .find_map(|event| match event {
                Event::WidgetsList { widgets, .. } => Some(widgets.clone()),
                _ => None,
            })
            .expect("widgets");
        assert_eq!(widgets.len(), 1);
        assert_eq!((widgets[0].id, widgets[0].x, widgets[0].y), (20, 8, 16));
        assert_eq!(widgets[0].function, Some(0));

        let events = apply_command_ctx(&Command::QueryFunctions, &mut timer, &mut context, 3);
        let functions = events
            .iter()
            .find_map(|event| match event {
                Event::FunctionsList { functions } => Some(functions.clone()),
                _ => None,
            })
            .expect("functions");
        assert_eq!(functions.len(), 1);
        assert_eq!(functions[0].id, 0);
        assert_eq!(functions[0].kind, "Scene");
        assert!(functions[0].running);

        let events = apply_command_ctx(
            &Command::QueryChannels {
                universe: 0,
                from: 5,
                count: 2,
            },
            &mut timer,
            &mut context,
            4,
        );
        // A saída termina no último canal usado (6 canais da fixture): o pedido
        // é clampado pela saída.
        assert!(events.contains(&Event::ChannelsValues {
            universe: 0,
            from: 5,
            values: vec![200]
        }));

        // Simple Desk via protocol (o DMX aparece no tick seguinte).
        apply_command_ctx(
            &Command::SimpleDeskSetChannel {
                universe: 0,
                channel: 5,
                value: 77,
            },
            &mut timer,
            &mut context,
            5,
        );
        timer.tick(20);
        assert_eq!(timer.output_for(0)[5], 77);
        let events = apply_command_ctx(
            &Command::QueryChannels {
                universe: 0,
                from: 5,
                count: 1,
            },
            &mut timer,
            &mut context,
            6,
        );
        assert!(events.contains(&Event::ChannelsValues {
            universe: 0,
            from: 5,
            values: vec![77]
        }));
        apply_command_ctx(
            &Command::SimpleDeskReset {
                universe: 0,
                channel: Some(5),
            },
            &mut timer,
            &mut context,
            7,
        );
        timer.tick(20);
        assert_eq!(timer.output_for(0)[5], 200);
    }

    #[test]
    fn console_fader_commands_emit_and_request() {
        let mut timer = make_timer(
            "<Function ID=\"0\" Type=\"Scene\" Name=\"S\"><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"0\"/><FixtureVal ID=\"0\">5,200</FixtureVal></Function>\
             <ConsoleFaders><Fader Slot=\"0\" Function=\"0\" Mode=\"temp\"/></ConsoleFaders>",
            "",
        );
        let mut context = DispatchContext::default();

        let events = apply_command_ctx(&Command::QueryConsole, &mut timer, &mut context, 0);
        let faders = events
            .iter()
            .find_map(|event| match event {
                Event::ConsoleList { faders, .. } => Some(faders.clone()),
                _ => None,
            })
            .expect("console.list");
        assert_eq!(faders.len(), 1);
        assert_eq!(faders[0].value, 0);

        let events = apply_command_ctx(
            &Command::ConsoleFaderValue {
                slot: 0,
                value: 128,
            },
            &mut timer,
            &mut context,
            1,
        );
        assert!(events.iter().any(|event| matches!(
            event,
            Event::ConsoleFader {
                slot: 0,
                value: 128
            }
        )));
        assert_eq!(timer.console_faders()[0].value, 128);

        // Slot vazio é erro; atribuir vira pedido de edição.
        let events = apply_command_ctx(
            &Command::ConsoleFaderValue {
                slot: 3,
                value: 128,
            },
            &mut timer,
            &mut context,
            2,
        );
        assert!(
            events
                .iter()
                .any(|event| matches!(event, Event::Error { .. }))
        );

        context.request = None;
        apply_command_ctx(
            &Command::ConsoleSetFader {
                slot: 1,
                function: Some(0),
                mode: crate::schema::ConsoleFaderMode::Speed,
                group: None,
            },
            &mut timer,
            &mut context,
            3,
        );
        assert_eq!(
            context.request,
            Some(ProjectRequest::Edit(EditRequest::ConsoleSetFader {
                slot: 1,
                function: Some(0),
                mode: crate::schema::ConsoleFaderMode::Speed,
                group: None,
            }))
        );
    }

    #[test]
    fn chaser_query_and_edits_are_typed() {
        let mut timer = make_timer(
            "<Function ID=\"0\" Type=\"Scene\" Name=\"A\"><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"0\"/><FixtureVal ID=\"0\">0,255</FixtureVal></Function>\
             <Function ID=\"10\" Type=\"Chaser\" Name=\"Cue\"><Speed FadeIn=\"1000\" FadeOut=\"0\" Duration=\"2000\"/><Direction>Forward</Direction><RunOrder>Loop</RunOrder><SpeedModes FadeIn=\"Common\" FadeOut=\"Common\" Duration=\"Common\"/><Step Number=\"0\" FadeIn=\"0\" Hold=\"500\" FadeOut=\"0\">0</Step></Function>",
            "",
        );
        let mut context = DispatchContext::default();
        let events = apply_command_ctx(
            &Command::QueryChaser { id: 10 },
            &mut timer,
            &mut context,
            0,
        );
        let state = events
            .iter()
            .find_map(|event| match event {
                Event::ChaserState { steps, .. } => Some(steps.clone()),
                _ => None,
            })
            .expect("chaser.state");
        assert_eq!(state.len(), 1);
        assert_eq!(state[0].scene, 0);
        assert_eq!(state[0].name, "A");
        assert_eq!(state[0].hold, 500);

        context.request = None;
        apply_command_ctx(
            &Command::ChaserSetProperty {
                id: 10,
                property: "direction".into(),
                value: "Backward".into(),
            },
            &mut timer,
            &mut context,
            1,
        );
        assert_eq!(
            context.request,
            Some(ProjectRequest::Edit(EditRequest::ChaserSetProperty {
                id: 10,
                property: "direction".into(),
                value: "Backward".into(),
            }))
        );

        context.request = None;
        apply_command_ctx(
            &Command::ChaserAddStep {
                id: 10,
                scene: 0,
                index: None,
            },
            &mut timer,
            &mut context,
            2,
        );
        assert_eq!(
            context.request,
            Some(ProjectRequest::Edit(EditRequest::ChaserAddStep {
                id: 10,
                scene: 0,
                index: None,
            }))
        );
        context.request = None;
        let events = apply_command_ctx(
            &Command::ChaserGoto { id: 10, index: 0 },
            &mut timer,
            &mut context,
            4,
        );
        assert!(
            events
                .iter()
                .any(|event| matches!(event, Event::ChaserState { lead: 0, .. })),
            "goto reemite chaser.state com o lead: {events:?}"
        );
        assert!(
            events.contains(&Event::FunctionState {
                id: 10,
                running: true
            }),
            "goto liga o cue list na UI: {events:?}"
        );
        assert!(timer.is_running(10));
        assert!(
            apply_command_ctx(
                &Command::ChaserGoto { id: 10, index: 9 },
                &mut timer,
                &mut context,
                5,
            )
            .iter()
            .any(|event| matches!(event, Event::Error { .. }))
        );
        assert!(
            apply_command_ctx(
                &Command::QueryChaser { id: 99 },
                &mut timer,
                &mut context,
                3,
            )
            .iter()
            .any(|event| matches!(event, Event::Error { .. }))
        );
    }

    #[test]
    fn matricks_preview_and_generate_are_typed() {
        use crate::schema::{CueLook, MatricksDirection, MatricksInfo};
        let mut timer = toggle_scene_timer();
        let mut context = DispatchContext::default();
        let matricks = MatricksInfo {
            blocks: 1,
            wings: 0,
            groups: 0,
            interleave: false,
            phase: 0,
            direction: MatricksDirection::Forward,
            steps: 2,
        };
        let events = apply_command_ctx(
            &Command::ConsolePreviewMatricks { count: 4, matricks },
            &mut timer,
            &mut context,
            0,
        );
        let steps = events
            .iter()
            .find_map(|event| match event {
                Event::MatricksPreview { steps } => Some(steps.clone()),
                _ => None,
            })
            .expect("matricks.preview");
        assert_eq!(steps.len(), 2);
        assert_eq!(steps[0], vec![255, 0, 0, 0]);

        context.request = None;
        apply_command_ctx(
            &Command::ConsoleGenerateCueList {
                name: "Cue".into(),
                groups: vec![0],
                look: CueLook::default(),
                matricks,
                fade_in: 300,
                hold: 1000,
                fade_out: 300,
                create_groups: false,
                bind: true,
            },
            &mut timer,
            &mut context,
            1,
        );
        assert!(matches!(
            context.request,
            Some(ProjectRequest::GenerateCueList { .. })
        ));
        assert!(Command::ConsolePreviewMatricks { count: 4, matricks }.is_read_only());

        context.request = None;
        apply_command_ctx(
            &Command::EfxCreate {
                name: "Novo EFX".into(),
            },
            &mut timer,
            &mut context,
            2,
        );
        assert_eq!(
            context.request,
            Some(ProjectRequest::Edit(EditRequest::EfxCreate {
                name: "Novo EFX".into()
            }))
        );
    }

    #[test]
    fn load_and_save_are_requests_to_the_caller() {
        let mut timer = toggle_scene_timer();
        let mut context = DispatchContext::default();
        let events = apply_command_ctx(
            &Command::EngineLoadProject {
                path: "/tmp/show.qxw".into(),
            },
            &mut timer,
            &mut context,
            0,
        );
        assert_eq!(
            context.request,
            Some(ProjectRequest::Load("/tmp/show.qxw".into()))
        );
        // O caminho só muda quando o host adota (sucesso); o pedido não antecipa.
        assert!(
            events
                .iter()
                .any(|event| matches!(event, Event::ProjectState { .. }))
        );

        context.request = None;
        let events = apply_command_ctx(&Command::EngineNewProject, &mut timer, &mut context, 1);
        assert_eq!(context.request, Some(ProjectRequest::New));
        assert!(
            events
                .iter()
                .any(|event| matches!(event, Event::ProjectState { .. }))
        );

        context.request = None;
        apply_command_ctx(
            &Command::EngineSaveProject { path: None },
            &mut timer,
            &mut context,
            2,
        );
        assert_eq!(context.request, Some(ProjectRequest::Save(None)));

        context.request = None;
        apply_command_ctx(
            &Command::EngineSaveProject {
                path: Some("/tmp/outro.qxw".into()),
            },
            &mut timer,
            &mut context,
            3,
        );
        assert_eq!(
            context.request,
            Some(ProjectRequest::Save(Some("/tmp/outro.qxw".into())))
        );
    }

    /// Issue 19: uma cena inválida rejeita o lote inteiro antes de qualquer
    /// escrita (sem gravar metade).
    #[test]
    fn scene_set_values_rejects_any_non_scene_before_writing() {
        let mut timer = toggle_scene_timer();
        let mut context = DispatchContext::default();
        let events = apply_command_ctx(
            &Command::SceneSetValues {
                ids: vec![0, 99],
                values: vec![ProgrammerValue {
                    fixture: 0,
                    channel: 1,
                    value: 10,
                }],
            },
            &mut timer,
            &mut context,
            0,
        );
        assert!(matches!(events[1], Event::Error { .. }));
        assert!(context.request.is_none());
    }

    #[test]
    fn edit_commands_validate_and_request() {
        let mut timer = toggle_scene_timer();
        let mut context = DispatchContext::default();

        // Cena inexistente → error, sem request.
        let events = apply_command_ctx(
            &Command::SceneSetValue {
                id: 99,
                fixture: 0,
                channel: 5,
                value: 10,
            },
            &mut timer,
            &mut context,
            0,
        );
        assert!(matches!(events[1], Event::Error { .. }));
        assert!(context.request.is_none());

        // Cena existente → request tipada.
        apply_command_ctx(
            &Command::SceneSetValue {
                id: 0,
                fixture: 0,
                channel: 5,
                value: 10,
            },
            &mut timer,
            &mut context,
            0,
        );
        assert_eq!(
            context.request,
            Some(ProjectRequest::Edit(EditRequest::SceneSetValue {
                scene: 0,
                fixture: 0,
                channel: 5,
                value: 10
            }))
        );

        // Matriz de 1 grupo sem script → preview funciona? (script do corpus)
        let mut timer = toggle_scene_timer();
        let events = apply_command_ctx(
            &Command::RgbMatrixPreview {
                id: 0,
                phase: 0.5,
                step: None,
            },
            &mut timer,
            &mut context,
            1,
        );
        assert!(matches!(events[1], Event::Error { .. })); // não é matriz

        // Query fixtures funciona.
        let events = apply_command_ctx(&Command::QueryFixtures, &mut timer, &mut context, 2);
        let fixtures = events
            .iter()
            .find_map(|event| match event {
                Event::FixturesList { fixtures } => Some(fixtures.clone()),
                _ => None,
            })
            .expect("fixtures");
        assert_eq!(fixtures.len(), 1);
        assert_eq!(fixtures[0].channels, 6);
        assert_eq!(fixtures[0].mode, "6ch");
    }

    #[test]
    fn matrix_query_and_preview_use_the_script() {
        let workspace = Workspace::load(include_str!("../../engine/testdata/Legacy.qxw")).unwrap();
        let mut timer = MasterTimer::new(
            &workspace,
            &openlights_engine::doc::FixtureDefCache::new(),
            &ScriptCache::load_dirs(&[std::path::PathBuf::from("../engine/testdata")]),
        );
        let mut context = DispatchContext::default();
        let events = apply_command_ctx(
            &Command::QueryRgbMatrix { id: 4 },
            &mut timer,
            &mut context,
            0,
        );
        let matrix = events
            .iter()
            .find_map(|event| match event {
                Event::RgbMatrixState {
                    id,
                    control_mode,
                    blend_mode,
                    properties,
                    colors,
                    ..
                } => Some((
                    *id,
                    control_mode.clone(),
                    blend_mode.clone(),
                    properties.clone(),
                    colors.clone(),
                )),
                _ => None,
            })
            .expect("matriz");
        assert_eq!(matrix.0, 4);
        assert_eq!(matrix.1, "dimmer");
        assert_eq!(matrix.2, "subtractive");
        assert!(
            matrix
                .3
                .iter()
                .any(|property| property.name == "resolution")
        );
        assert_eq!(matrix.4[0].argb, Some(0xFFFF_FFFF));
        assert_eq!(matrix.4[1].argb, None); // corpus não tem cor 1

        // Preview: mapa 8x1 do grupo com a fase do script.
        let events = apply_command_ctx(
            &Command::RgbMatrixPreview {
                id: 4,
                phase: 0.022004889975550123,
                step: None,
            },
            &mut timer,
            &mut context,
            1,
        );
        let map = events
            .iter()
            .find_map(|event| match event {
                Event::RgbMatrixMap {
                    width,
                    height,
                    pixels,
                    ..
                } => Some((*width, *height, pixels.clone())),
                _ => None,
            })
            .expect("map");
        assert_eq!((map.0, map.1, map.2.len()), (8, 1, 8));
        // A cor do script (branca) × a onda: primeiro pixel = cinza 219.
        assert_eq!(map.2[0], 0x00DBDBDB);
    }

    /// Issue 04: `rgbmatrix.state` leva a velocidade efetiva e o freeze do
    /// Speed Master; `speed_multiplier` continua a base editável.
    #[test]
    fn rgbmatrix_state_reports_effective_speed_and_pause() {
        let xml = include_str!("../../engine/testdata/Legacy.qxw").replace(
            "<Engine>",
            "<Engine><ConsoleFaders><Fader Slot=\"0\" Mode=\"speed_master\"/></ConsoleFaders>",
        );
        let workspace = Workspace::load(&xml).unwrap();
        let mut timer = MasterTimer::new(
            &workspace,
            &openlights_engine::doc::FixtureDefCache::new(),
            &ScriptCache::load_dirs(&[std::path::PathBuf::from("../engine/testdata")]),
        );
        let mut context = DispatchContext::default();
        timer.tick(20); // lê o master (128)

        let mut state = |timer: &mut MasterTimer| {
            let events =
                apply_command_ctx(&Command::QueryRgbMatrix { id: 4 }, timer, &mut context, 0);
            events
                .iter()
                .find_map(|event| match event {
                    Event::RgbMatrixState {
                        speed_multiplier,
                        paused,
                        effective_speed,
                        ..
                    } => Some((*speed_multiplier, *paused, *effective_speed)),
                    _ => None,
                })
                .expect("rgbmatrix.state")
        };

        let (base, paused, effective) = state(&mut timer);
        assert_eq!(base, 0.9);
        assert!(!paused);
        assert!(
            (effective - 0.9 * 1.005_45).abs() < 1e-3,
            "efetivo {effective}"
        );

        assert!(timer.console_fader_value(0, 0));
        timer.tick(20);
        timer.tick(20); // o master é lido no fim do tick anterior
        let (_, paused, effective) = state(&mut timer);
        assert!(paused);
        assert_eq!(effective, 0.0);
    }

    #[test]
    fn rgbmatrix_create_and_scripts_request() {
        let workspace = Workspace::load(include_str!("../../engine/testdata/Legacy.qxw")).unwrap();
        let mut timer = MasterTimer::new(
            &workspace,
            &openlights_engine::doc::FixtureDefCache::new(),
            &ScriptCache::load_dirs(&[std::path::PathBuf::from("../engine/testdata")]),
        );
        let mut context = DispatchContext::default();

        // Grupo existente + script: pedido tipado para o host.
        apply_command_ctx(
            &Command::RgbMatrixCreate {
                name: "Piso · Onda".into(),
                group: 0,
                script: "Onda Sine Continua".into(),
            },
            &mut timer,
            &mut context,
            0,
        );
        assert_eq!(
            context.request,
            Some(ProjectRequest::Edit(EditRequest::RgbMatrixCreate {
                name: "Piso · Onda".into(),
                group: 0,
                script: "Onda Sine Continua".into(),
            }))
        );

        // Grupo inexistente / script vazio: erro, sem pedido.
        context.request = None;
        let events = apply_command_ctx(
            &Command::RgbMatrixCreate {
                name: "X".into(),
                group: 99,
                script: "Onda Sine Continua".into(),
            },
            &mut timer,
            &mut context,
            1,
        );
        assert!(matches!(events[1], Event::Error { .. }));
        assert_eq!(context.request, None);

        let events = apply_command_ctx(
            &Command::RgbMatrixCreate {
                name: "X".into(),
                group: 0,
                script: " ".into(),
            },
            &mut timer,
            &mut context,
            2,
        );
        assert!(matches!(events[1], Event::Error { .. }));
        assert_eq!(context.request, None);

        // A galeria é read-only e vira pedido ao host.
        assert!(Command::QueryRgbMatrixScripts.is_read_only());
        apply_command_ctx(&Command::QueryRgbMatrixScripts, &mut timer, &mut context, 3);
        assert_eq!(context.request, Some(ProjectRequest::RgbMatrixScripts));
    }

    #[test]
    fn fixture_commands_validate_and_request() {
        use crate::schema::{FixtureDefInfo, FixtureModeInfo};
        let mut timer = toggle_scene_timer();
        let mut context = DispatchContext::default();

        // Apagar fixture inexistente → error, sem request.
        let events = apply_command_ctx(
            &Command::FixtureDelete { id: 99 },
            &mut timer,
            &mut context,
            0,
        );
        assert!(matches!(events[1], Event::Error { .. }));
        assert!(context.request.is_none());

        // Apagar a existente → request.
        apply_command_ctx(
            &Command::FixtureDelete { id: 0 },
            &mut timer,
            &mut context,
            0,
        );
        assert_eq!(
            context.request,
            Some(ProjectRequest::Edit(EditRequest::FixtureDelete { id: 0 }))
        );

        // Adicionar passa direto (a definição é validada no host); group? vai
        // junto para o host vincular no mesmo pedido (issue 41).
        apply_command_ctx(
            &Command::FixtureAdd {
                manufacturer: "Generic".into(),
                model: "MiniLED".into(),
                mode: "6ch".into(),
                universe: 0,
                address: 100,
                name: "Nova".into(),
                group: Some(2),
            },
            &mut timer,
            &mut context,
            0,
        );
        assert_eq!(
            context.request,
            Some(ProjectRequest::Edit(EditRequest::FixtureAdd {
                manufacturer: "Generic".into(),
                model: "MiniLED".into(),
                mode: "6ch".into(),
                universe: 0,
                address: 100,
                name: "Nova".into(),
                group: Some(2),
            }))
        );

        // Modo: valida a fixture.
        let events = apply_command_ctx(
            &Command::FixtureSetMode {
                id: 99,
                mode: "6ch".into(),
            },
            &mut timer,
            &mut context,
            0,
        );
        assert!(matches!(events[1], Event::Error { .. }));
        apply_command_ctx(
            &Command::FixtureSetMode {
                id: 0,
                mode: "6ch".into(),
            },
            &mut timer,
            &mut context,
            0,
        );
        assert_eq!(
            context.request,
            Some(ProjectRequest::Edit(EditRequest::FixtureSetMode {
                id: 0,
                mode: "6ch".into(),
            }))
        );

        // Substituir: valida a fixture e passa a definição para o host.
        context.request = None;
        let events = apply_command_ctx(
            &Command::FixtureReplace {
                id: 99,
                manufacturer: "China".into(),
                model: "MiniLed RGBW".into(),
                mode: "6ch".into(),
            },
            &mut timer,
            &mut context,
            0,
        );
        assert!(matches!(events[1], Event::Error { .. }));
        assert!(context.request.is_none());
        apply_command_ctx(
            &Command::FixtureReplace {
                id: 0,
                manufacturer: "China".into(),
                model: "MiniLed RGBW".into(),
                mode: "6ch".into(),
            },
            &mut timer,
            &mut context,
            0,
        );
        assert_eq!(
            context.request,
            Some(ProjectRequest::Edit(EditRequest::FixtureReplace {
                id: 0,
                manufacturer: "China".into(),
                model: "MiniLed RGBW".into(),
                mode: "6ch".into(),
            }))
        );

        // Universos: criar/remover viram pedidos tipados (issue 43).
        context.request = None;
        apply_command_ctx(&Command::PatchAddUniverse, &mut timer, &mut context, 0);
        assert_eq!(
            context.request,
            Some(ProjectRequest::Edit(EditRequest::PatchAddUniverse))
        );
        context.request = None;
        apply_command_ctx(
            &Command::PatchRemoveUniverse { universe: 3 },
            &mut timer,
            &mut context,
            0,
        );
        assert_eq!(
            context.request,
            Some(ProjectRequest::Edit(EditRequest::PatchRemoveUniverse {
                universe: 3
            }))
        );

        // As definições do contexto voltam na query.
        context.fixture_defs = vec![FixtureDefInfo {
            manufacturer: "Generic".into(),
            model: "MiniLED".into(),
            modes: vec![FixtureModeInfo {
                name: "6ch".into(),
                channels: 6,
            }],
        }];
        let events = apply_command_ctx(&Command::QueryFixtureDefs, &mut timer, &mut context, 1);
        assert!(events.contains(&Event::FixtureDefsList {
            defs: context.fixture_defs.clone()
        }));
    }

    #[test]
    fn paused_is_an_error_in_v1() {
        let mut timer = toggle_scene_timer();
        let events = apply_command(
            &Command::FunctionSetStatus {
                id: 0,
                status: FunctionStatus::Paused,
            },
            &mut timer,
            0,
        );
        assert!(matches!(events[1], Event::Error { .. }));
    }

    #[test]
    fn json_shape_matches_the_spec() {
        let command: Command =
            serde_json::from_str("{\"cmd\":\"widget.press\",\"id\":20}").unwrap();
        assert_eq!(command, Command::WidgetPress { id: 20 });
        let json = serde_json::to_string(&Command::GrandmasterSet { value: 128 }).unwrap();
        assert!(json.contains("grandmaster.set"));
        let event = serde_json::to_string(&Event::ButtonState { id: 20, state: 255 }).unwrap();
        assert!(event.contains("widget.button") && event.contains("\"state\":255"));
    }

    #[test]
    fn command_log_round_trip() {
        let path = std::env::temp_dir().join("openlights-commands-test.jsonl");
        let mut log = CommandLog::create(&path).unwrap();
        log.record(0, &Command::WidgetPress { id: 20 });
        log.record(3, &Command::GrandmasterSet { value: 200 });
        drop(log);

        let replay = read_log(&path).unwrap();
        assert_eq!(replay.len(), 2);
        assert_eq!(replay[0], (0, Command::WidgetPress { id: 20 }));
        assert_eq!(replay[1], (3, Command::GrandmasterSet { value: 200 }));
        let _ = std::fs::remove_file(&path);
    }
}
