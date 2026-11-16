//! Aplicação de comandos na borda do tick + log `commands.jsonl` (spec 06 §2).

use std::io::Write;

use openlights_engine::mastertimer::{MasterTimer, Mode};
use openlights_engine::vc::{ButtonState, SliderMode, VcSlider};
use openlights_engine::xml::Element;

use crate::layout;
use crate::schema::{
    Command, DialValue, EngineMode, Event, FrameValue, FunctionInfo, FunctionStatus, ProjectInfo,
    SpeeddialAction, WidgetValue,
};

/// Contexto de projeto do despachante: o layout cru (só a UI lê) e o caminho.
#[derive(Default)]
pub struct DispatchContext {
    /// `<VirtualConsole>` cru do projeto.
    pub virtual_console: Option<Element>,
    /// Pedido ao chamador (o loop do app/serve executa — precisa de filesystem).
    pub request: Option<ProjectRequest>,
    /// Projeto pronto para ser descrito nas respostas (`query.state`).
    pub project_ready: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ProjectRequest {
    Load(String),
    Save,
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
            events.push(project_state(timer, context));
        }
        Command::EngineSaveProject => {
            context.request = Some(ProjectRequest::Save);
            events.push(project_state(timer, context));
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
    }
    events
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

fn project_state(timer: &MasterTimer, context: &DispatchContext) -> Event {
    let mut event = Event::ProjectState {
        path: timer.project_path().to_string(),
        dirty: timer.project_dirty(),
    };
    if let Event::ProjectState { path, .. } = &mut event {
        if let Some(ProjectRequest::Load(requested)) = &context.request {
            *path = requested.clone();
        }
    }
    event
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

    const MINILED: &str = include_str!("../../../crates/engine/testdata/Generic-MiniLED.qxf");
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
            global_transition_ms: 0
        }));

        let events = apply_command(&Command::EngineBlackout { on: true }, &mut timer, 0);
        assert!(events.contains(&Event::EngineState {
            mode: EngineMode::Operate,
            blackout: true,
            grandmaster: 128,
            global_transition_ms: 0
        }));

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
        assert!(events.contains(&Event::ProjectState {
            path: "/tmp/show.qxw".into(),
            dirty: false
        }));

        context.request = None;
        apply_command_ctx(&Command::EngineSaveProject, &mut timer, &mut context, 1);
        assert_eq!(context.request, Some(ProjectRequest::Save));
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
