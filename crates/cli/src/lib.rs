//! Host do engine: `MasterTimer` a 50 Hz + protocolo WebSocket + saída Art-Net
//! do patch, num processo só. O `serve` do CLI e o app Tauri (F1.6) usam isto.
//!
//! O `MasterTimer` (com as VMs Lua do RGBMatrix) **não é `Send`** — ele é
//! construído dentro da thread do engine; o chamador só recebe a porta e o
//! controle de parada.

use std::net::{IpAddr, Ipv4Addr};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use openlights_artnet::{LineController, TransmitMode, UdpSink};
use openlights_engine::clock::{RealClock, TickSource};
use openlights_engine::doc::FixtureDefCache;
use openlights_engine::fixture_def::FixtureDef;
use openlights_engine::mastertimer::{MasterTimer, Mode};
use openlights_engine::rgbmatrix::ScriptCache;
use openlights_engine::workspace::Workspace;
use openlights_protocol::dispatch::{EditRequest, programmer_state};
use openlights_protocol::schema::{FixtureCapabilityEdit, FixtureChannelEdit, FixtureDefEdit, FixtureModeEdit};
use openlights_protocol::{
    dispatch::patch_universes_info, CommandLog, DispatchContext, Event, ProjectRequest,
    ProtocolServer, apply_command_ctx,
};

#[derive(Debug, Clone)]
pub struct HostConfig {
    pub project: String,
    pub fixtures_dir: Option<String>,
    pub scripts_dir: Option<String>,
    /// `0` = porta efêmera (o `HostHandle` publica a porta real).
    pub port: u16,
    pub token: String,
    pub operate: bool,
    pub commands_log: Option<String>,
    /// Rede do Art-Net (`--artnet-interface`).
    pub artnet: ArtNetOptions,
}

pub struct HostHandle {
    port: u16,
    stop: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl HostHandle {
    pub fn port(&self) -> u16 {
        self.port
    }

    /// Pede a parada do loop (o host para no próximo tick).
    pub fn stop(mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Sobe o host: valida o projeto, abre o WebSocket e o Art-Net, e roda o loop
/// de 50 Hz numa thread. Devolve quando a porta já está escutando.
pub fn spawn_host(config: HostConfig) -> Result<HostHandle, String> {
    // Valida antes de subir a thread (erro síncrono para o chamador).
    let source = std::fs::read_to_string(&config.project)
        .map_err(|error| format!("não consegui ler {}: {error}", config.project))?;
    Workspace::load(&source).map_err(|error| format!("{}: inválido — {error}", config.project))?;

    let server = ProtocolServer::start(config.port, config.token.clone())
        .map_err(|error| format!("não consegui abrir a porta {}: {error}", config.port))?;
    let port = server.port();

    let stop = Arc::new(AtomicBool::new(false));
    let stop_thread = Arc::clone(&stop);
    let thread = std::thread::Builder::new()
        .name("openlights-engine".into())
        .spawn(move || engine_thread(config, server, stop_thread))
        .map_err(|error| format!("não consegui criar a thread do engine: {error}"))?;

    Ok(HostHandle {
        port,
        stop,
        thread: Some(thread),
    })
}

fn engine_thread(config: HostConfig, server: ProtocolServer, stop: Arc<AtomicBool>) {
    let mut project = config.project.clone();
    let mut defs = load_defs(config.fixtures_dir.as_deref());
    let scripts = load_scripts(config.scripts_dir.as_deref());
    let (workspace, timer, context) = match setup(&project, &defs, &scripts, config.operate) {
        Ok(setup) => setup,
        Err(error) => {
            eprintln!("engine: {error}");
            return;
        }
    };
    let mut command_log = match config.commands_log.as_deref() {
        Some(path) => match CommandLog::create(std::path::Path::new(path)) {
            Ok(log) => log,
            Err(error) => {
                eprintln!("não consegui abrir {path}: {error}");
                return;
            }
        },
        None => CommandLog::disabled(),
    };
    run_loop(
        &mut project,
        &mut defs,
        &scripts,
        workspace,
        timer,
        context,
        &server,
        &mut command_log,
        &stop,
        &config.artnet,
        config.fixtures_dir.as_deref(),
    );
}

type Setup = (Workspace, MasterTimer, DispatchContext);

fn setup(
    project: &str,
    defs: &FixtureDefCache,
    scripts: &ScriptCache,
    operate: bool,
) -> Result<Setup, String> {
    let source = std::fs::read_to_string(project)
        .map_err(|error| format!("não consegui ler {project}: {error}"))?;
    let workspace =
        Workspace::load(&source).map_err(|error| format!("{project}: inválido — {error}"))?;
    let mut timer = MasterTimer::new(&workspace, defs, scripts);
    timer.set_project_path(project);
    if operate {
        timer.set_mode(Mode::Operate);
    }
    let context = DispatchContext {
        virtual_console: workspace.virtual_console.clone(),
        input_output_map: workspace.engine.input_output_map.clone(),
        fixture_groups: workspace.engine.fixture_groups.clone(),
        palettes: workspace.engine.palettes.clone(),
        console_pages: workspace.engine.console_pages.clone(),
        console_shortcuts: workspace.engine.console_shortcuts.clone(),
        fixture_defs: fixture_def_infos(defs),
        ..Default::default()
    };
    Ok((workspace, timer, context))
}

/// Resumo das definições carregadas (`--fixtures`), ordenado para o diálogo.
fn fixture_def_infos(defs: &FixtureDefCache) -> Vec<openlights_protocol::schema::FixtureDefInfo> {
    use openlights_protocol::schema::{FixtureDefInfo, FixtureModeInfo};
    let mut infos: Vec<FixtureDefInfo> = defs
        .values()
        .map(|def| FixtureDefInfo {
            manufacturer: def.manufacturer.clone(),
            model: def.model.clone(),
            modes: def
                .modes
                .iter()
                .map(|mode| FixtureModeInfo {
                    name: mode.name.clone(),
                    channels: mode.channels.len() as u32,
                })
                .collect(),
        })
        .collect();
    infos.sort_by(|a, b| (&a.manufacturer, &a.model).cmp(&(&b.manufacturer, &b.model)));
    infos
}

// ── Editor de fixtures (SETUP › FIXTURES) ──────────────────────────────────

/// Cria um `<Creator>` padrão para definições novas (o fork só lê o Author).
fn default_creator() -> openlights_engine::xml::Element {
    use openlights_engine::xml::{Element, Node};
    let mut creator = Element::new("Creator");
    for (tag, text) in [
        ("Name", "Open Lights"),
        ("Version", "0.1"),
        ("Author", "Open Lights"),
    ] {
        let mut child = Element::new(tag);
        child.children.push(Node::Text(text.into()));
        creator.children.push(Node::Element(child));
    }
    creator
}

fn sanitize_filename(value: &str) -> String {
    let name: String = value
        .chars()
        .map(|c| {
            if matches!(c, '/' | '\\' | ':' | '\0') {
                '-'
            } else {
                c
            }
        })
        .collect();
    let name = name.trim().to_string();
    if name.is_empty() {
        "fixture".to_string()
    } else {
        name
    }
}

fn set_element_attr(element: &mut openlights_engine::xml::Element, name: &str, value: &str) {
    if let Some(pair) = element.attrs.iter_mut().find(|(key, _)| key == name) {
        pair.1 = value.to_string();
    } else {
        element.attrs.push((name.to_string(), value.to_string()));
    }
}

/// `FixtureDef` → DTO do editor (canais com grupo/cor/capabilities parseados).
fn fixture_def_edit(def: &openlights_engine::fixture_def::FixtureDef) -> FixtureDefEdit {
    use openlights_engine::xml::Node;
    FixtureDefEdit {
        source: def.source.clone(),
        manufacturer: def.manufacturer.clone(),
        model: def.model.clone(),
        type_name: def.type_name.clone(),
        channels: def
            .channels
            .iter()
            .map(|channel| {
                let mut group = None;
                let mut colour = None;
                let mut byte = None;
                let mut capabilities = Vec::new();
                let mut modifiers = Vec::new();
                for node in &channel.children {
                    let Node::Element(element) = node else {
                        continue;
                    };
                    match element.name.as_str() {
                        "Group" => {
                            group = Some(element.text().trim().to_string());
                            byte = element
                                .attr("Byte")
                                .and_then(|value| value.parse().ok());
                        }
                        "Colour" => colour = Some(element.text().trim().to_string()),
                        "Capability" => capabilities.push(FixtureCapabilityEdit {
                            name: element.text().trim().to_string(),
                            preset: element.attr("Preset").map(str::to_string),
                            min: element
                                .attr("Min")
                                .and_then(|value| value.parse().ok())
                                .unwrap_or(0),
                            max: element
                                .attr("Max")
                                .and_then(|value| value.parse().ok())
                                .unwrap_or(0),
                        }),
                        "ChannelModifier" => {
                            if let Some(modifier) = element
                                .attr("Modifier")
                                .or_else(|| element.attr("Type"))
                            {
                                modifiers.push(modifier.to_string());
                            }
                        }
                        _ => {}
                    }
                }
                FixtureChannelEdit {
                    name: channel.name.clone(),
                    preset: channel.preset.clone(),
                    default: channel.default.as_deref().and_then(|value| value.parse().ok()),
                    group,
                    colour,
                    byte,
                    capabilities,
                    channel_type: channel.channel_type.clone(),
                    modifiers,
                }
            })
            .collect(),
        modes: def
            .modes
            .iter()
            .map(|mode| {
                let focus = mode.physical.as_ref().and_then(|physical| physical.child("Focus"));
                FixtureModeEdit {
                    name: mode.name.clone(),
                    channels: mode.channels.iter().map(|(_, name)| name.clone()).collect(),
                    heads: mode.heads.clone(),
                    pan_max: focus
                        .and_then(|focus| focus.attr("PanMax"))
                        .and_then(|value| value.parse().ok()),
                    tilt_max: focus
                        .and_then(|focus| focus.attr("TiltMax"))
                        .and_then(|value| value.parse().ok()),
                }
            })
            .collect(),
    }
}

/// DTO do editor → `FixtureDef` (valida e preserva creator/physical/modifiers
/// da definição original).
fn fixture_def_build(
    edit: &FixtureDefEdit,
    original: Option<&openlights_engine::fixture_def::FixtureDef>,
) -> Result<openlights_engine::fixture_def::FixtureDef, String> {
    use openlights_engine::channel_preset::{colour_from_name, group_from_name};
    use openlights_engine::fixture_def::{Channel, FixtureDef, Mode};
    use openlights_engine::xml::{Element, Node};

    let manufacturer = edit.manufacturer.trim();
    let model = edit.model.trim();
    let type_name = edit.type_name.trim();
    if manufacturer.is_empty() || model.is_empty() {
        return Err("fabricante e modelo são obrigatórios".into());
    }
    if edit.channels.is_empty() {
        return Err("a definição precisa de pelo menos um canal".into());
    }
    if edit.modes.is_empty() {
        return Err("a definição precisa de pelo menos um modo".into());
    }
    let mut names: Vec<String> = Vec::new();
    for channel in &edit.channels {
        let name = channel.name.trim().to_string();
        if name.is_empty() {
            return Err("canal sem nome".into());
        }
        if names.contains(&name) {
            return Err(format!("canal duplicado: {name}"));
        }
        names.push(name);
    }
    let mut channels = Vec::new();
    for channel in &edit.channels {
        let name = channel.name.trim().to_string();
        let preset = channel
            .preset
            .as_deref()
            .map(str::trim)
            .filter(|preset| !preset.is_empty() && *preset != "Custom")
            .map(str::to_string);
        if let Some(preset) = &preset {
            if openlights_engine::channel_preset::preset(preset).is_none() {
                return Err(format!("preset desconhecido: {preset}"));
            }
        }
        let mut children: Vec<Node> = Vec::new();
        if preset.is_none() {
            let group = channel
                .group
                .as_deref()
                .unwrap_or("Nothing");
            let group = group_from_name(group)
                .ok_or_else(|| format!("grupo desconhecido: {group}"))?;
            let mut element = Element::new("Group");
            element
                .attrs
                .push(("Byte".into(), channel.byte.unwrap_or(0).to_string()));
            element.children.push(Node::Text(group.as_str().into()));
            children.push(Node::Element(element));
            if let Some(colour) = channel.colour.as_deref().and_then(colour_from_name) {
                if let Some(text) = colour.as_str() {
                    let mut element = Element::new("Colour");
                    element.children.push(Node::Text(text.into()));
                    children.push(Node::Element(element));
                }
            }
            for capability in &channel.capabilities {
                if capability.min > capability.max {
                    return Err(format!(
                        "capability com Min > Max no canal {name}: {}–{}",
                        capability.min, capability.max
                    ));
                }
                let mut element = Element::new("Capability");
                element
                    .attrs
                    .push(("Min".into(), capability.min.to_string()));
                element
                    .attrs
                    .push(("Max".into(), capability.max.to_string()));
                if let Some(preset) = capability.preset.as_deref().filter(|preset| !preset.is_empty()) {
                    element.attrs.push(("Preset".into(), preset.to_string()));
                }
                element.children.push(Node::Text(capability.name.clone()));
                children.push(Node::Element(element));
            }
        }
        for modifier in &channel.modifiers {
            let modifier = modifier.trim();
            if modifier.is_empty() {
                continue;
            }
            let mut element = Element::new("ChannelModifier");
            element.attrs.push(("Modifier".into(), modifier.to_string()));
            children.push(Node::Element(element));
        }
        channels.push(Channel {
            name,
            preset,
            default: channel.default.map(|value| value.to_string()),
            channel_type: channel.channel_type.clone(),
            children,
        });
    }
    let mut modes = Vec::new();
    for mode in &edit.modes {
        let name = mode.name.trim().to_string();
        if name.is_empty() {
            return Err("modo sem nome".into());
        }
        if modes.iter().any(|existing: &Mode| existing.name == name) {
            return Err(format!("modo duplicado: {name}"));
        }
        if mode.channels.is_empty() {
            return Err(format!("modo «{name}» sem canais"));
        }
        let mode_channels: Vec<(u32, String)> = mode
            .channels
            .iter()
            .enumerate()
            .map(|(index, channel)| (index as u32, channel.trim().to_string()))
            .collect();
        for (_, channel) in &mode_channels {
            if !names.contains(channel) {
                return Err(format!("modo «{name}» cita canal inexistente: {channel}"));
            }
        }
        for head in &mode.heads {
            for index in head {
                if *index as usize >= mode_channels.len() {
                    return Err(format!("modo «{name}»: head fora da lista de canais"));
                }
            }
        }
        let original_mode = original.and_then(|def| {
            def.modes.iter().find(|original| original.name == name)
        });
        let mut physical = original_mode.and_then(|mode| mode.physical.clone());
        if original_mode.is_none() || mode.pan_max.is_some() || mode.tilt_max.is_some() {
            let mut element = physical.take().unwrap_or_else(|| Element::new("Physical"));
            let position = element
                .children
                .iter()
                .position(|node| matches!(node, Node::Element(child) if child.name == "Focus"));
            let focus = match position {
                Some(index) => match &mut element.children[index] {
                    Node::Element(focus) => focus,
                    _ => unreachable!(),
                },
                None => {
                    let mut focus = Element::new("Focus");
                    focus.attrs.push(("Type".into(), "Fixed".into()));
                    element.children.push(Node::Element(focus));
                    match element.children.last_mut() {
                        Some(Node::Element(focus)) => focus,
                        _ => unreachable!(),
                    }
                }
            };
            if let Some(pan_max) = mode.pan_max {
                set_element_attr(focus, "PanMax", &pan_max.to_string());
            }
            if let Some(tilt_max) = mode.tilt_max {
                set_element_attr(focus, "TiltMax", &tilt_max.to_string());
            }
            physical = Some(element);
        }
        modes.push(Mode {
            name,
            channels: mode_channels,
            heads: mode.heads.clone(),
            physical,
        });
    }
    Ok(FixtureDef {
        manufacturer: manufacturer.to_string(),
        model: model.to_string(),
        type_name: if type_name.is_empty() {
            "Other".to_string()
        } else {
            type_name.to_string()
        },
        creator: original
            .and_then(|def| def.creator.clone())
            .or_else(|| Some(default_creator())),
        channels,
        modes,
        physical: original.and_then(|def| def.physical.clone()),
        source: edit.source.clone(),
    })
}

fn fixture_def_save(
    defs: &mut FixtureDefCache,
    workspace: &Workspace,
    timer: &mut MasterTimer,
    scripts: &ScriptCache,
    fixtures_dir: Option<&str>,
    edit: &FixtureDefEdit,
) -> Vec<Event> {
    let error = |reason: String| {
        vec![Event::Error {
            command: "fixture_def.save".into(),
            reason,
        }]
    };
    let Some(dir) = fixtures_dir else {
        return error("sem diretório de definições: rode o engine com --fixtures".into());
    };
    let original = edit
        .source
        .as_deref()
        .and_then(|source| defs.values().find(|def| def.source.as_deref() == Some(source)))
        .or_else(|| defs.get(&(edit.manufacturer.clone(), edit.model.clone())));
    if let Some(((manufacturer, model), existing)) = defs
        .iter()
        .find(|((manufacturer, model), _)| {
            *manufacturer == edit.manufacturer && *model == edit.model
        })
    {
        if original.map(|def| def.source.as_deref())
            != Some(existing.source.as_deref())
        {
            return error(format!(
                "já existe uma definição {manufacturer}/{model} (edite a existente)"
            ));
        }
    }
    let mut def = match fixture_def_build(edit, original) {
        Ok(def) => def,
        Err(reason) => return error(reason),
    };
    let filename = original
        .and_then(|def| def.source.clone())
        .unwrap_or_else(|| {
            format!(
                "{} - {}.qxf",
                sanitize_filename(&def.manufacturer),
                sanitize_filename(&def.model)
            )
        });
    def.source = Some(filename.clone());
    let path = std::path::Path::new(dir).join(&filename);
    if let Err(cause) = std::fs::write(&path, def.save()) {
        return error(format!("não consegui gravar {}: {cause}", path.display()));
    }
    *defs = load_defs(Some(dir));
    reload_timer(workspace, defs, scripts, timer);
    timer.set_project_dirty(true);
    vec![
        Event::FixtureDefState {
            def: fixture_def_edit(&def),
        },
        Event::FixtureDefsList {
            defs: fixture_def_infos(defs),
        },
        fixtures_list(timer),
    ]
}

fn fixture_def_delete(
    defs: &mut FixtureDefCache,
    workspace: &Workspace,
    timer: &mut MasterTimer,
    scripts: &ScriptCache,
    fixtures_dir: Option<&str>,
    manufacturer: &str,
    model: &str,
) -> Vec<Event> {
    let error = |reason: String| {
        vec![Event::Error {
            command: "fixture_def.delete".into(),
            reason,
        }]
    };
    if workspace
        .engine
        .fixtures
        .iter()
        .any(|fixture| fixture.manufacturer() == manufacturer && fixture.model() == model)
    {
        return error(format!(
            "há fixtures patchadas com {manufacturer}/{model}; apague-as antes"
        ));
    }
    let Some(def) = defs.get(&(manufacturer.to_string(), model.to_string())) else {
        return error(format!("definição {manufacturer}/{model} não encontrada"));
    };
    let Some(source) = def.source.clone() else {
        return error("definição sem arquivo de origem".into());
    };
    let Some(dir) = fixtures_dir else {
        return error("sem diretório de definições: rode o engine com --fixtures".into());
    };
    let path = std::path::Path::new(dir).join(&source);
    if let Err(cause) = std::fs::remove_file(&path) {
        return error(format!("não consegui apagar {}: {cause}", path.display()));
    }
    *defs = load_defs(Some(dir));
    reload_timer(workspace, defs, scripts, timer);
    vec![Event::FixtureDefsList {
        defs: fixture_def_infos(defs),
    }]
}

fn fixture_def_meta(fixtures_dir: Option<&str>) -> Event {
    use openlights_engine::channel_preset::PRESETS;
    Event::FixtureDefMeta {
        types: [
            "Other",
            "Color Changer",
            "Dimmer",
            "Effect",
            "Fan",
            "Flower",
            "Hazer",
            "Laser",
            "Moving Head",
            "Scanner",
            "Smoke",
            "Strobe",
            "LED Bar (Beams)",
            "LED Bar (Pixels)",
        ]
        .map(String::from)
        .to_vec(),
        presets: PRESETS
            .iter()
            .map(|preset| openlights_protocol::schema::FixturePresetInfo {
                name: preset.name.to_string(),
                group: preset.group.as_str().to_string(),
                colour: preset.colour.and_then(|colour| colour.as_str()).map(String::from),
            })
            .collect(),
        groups: [
            "Intensity",
            "Colour",
            "Gobo",
            "Speed",
            "Pan",
            "Tilt",
            "Shutter",
            "Prism",
            "Beam",
            "Effect",
            "Maintenance",
            "Nothing",
        ]
        .map(String::from)
        .to_vec(),
        colours: [
            "Red", "Green", "Blue", "Cyan", "Magenta", "Yellow", "Amber", "White", "UV",
            "Lime", "Indigo",
        ]
        .map(String::from)
        .to_vec(),
        capability_presets: openlights_engine::palette::CAPABILITY_PRESETS
            .iter()
            .map(|preset| preset.to_string())
            .collect(),
        fixtures_dir: fixtures_dir.map(str::to_string),
    }
}


#[allow(clippy::too_many_arguments)]
fn run_loop(
    project: &mut String,
    defs: &mut FixtureDefCache,
    scripts: &ScriptCache,
    mut workspace: Workspace,
    mut timer: MasterTimer,
    mut context: DispatchContext,
    server: &ProtocolServer,
    command_log: &mut CommandLog,
    stop: &AtomicBool,
    artnet: &ArtNetOptions,
    fixtures_dir: Option<&str>,
) {
    // Saída Art-Net do patch (o app/venue precisa; o harness captura no 6454).
    let socket = match std::net::UdpSocket::bind("0.0.0.0:0") {
        Ok(socket) => socket,
        Err(error) => {
            eprintln!("não consegui abrir o socket UDP: {error}");
            return;
        }
    };
    // Sem `SO_BROADCAST` o kernel recusa o broadcast dirigido (10.0.0.255).
    if let Err(error) = socket.set_broadcast(true) {
        eprintln!("aviso: não consegui habilitar broadcast no socket: {error}");
    }
    let interfaces = openlights_artnet::interface::enumerate();
    let (mut controller, patched, selected) =
        configure_artnet(&workspace, socket, TransmitMode::Full, &interfaces, artnet);
    controller.open();
    log_artnet_plan(&selected, &patched, &controller);

    // Log verboso: ligado por padrão no build de debug (`tauri dev`), sem
    // mudar o comando. `OPENLIGHTS_LOG=0` silencia; `OPENLIGHTS_LOG=1` liga no
    // release. Imprime comando aplicado, eventos (menos o stream de canais) e
    // ticks lentos.
    let verbose = std::env::var("OPENLIGHTS_LOG")
        .map(|value| value != "0")
        .unwrap_or(cfg!(debug_assertions));
    if verbose {
        eprintln!("openlights: log verboso ativo (OPENLIGHTS_LOG=0 silencia)");
    }

    let mut clock = RealClock::new();
    let mut tick_index: u64 = 0;
    // Status real das saídas (issue 18): contadores de ArtDmx por universo.
    let mut tx_previous: Vec<(u32, u64)> = Vec::new();
    let mut tx_last_seen: std::collections::HashMap<u32, u64> = std::collections::HashMap::new();
    let mut tx_instant = std::time::Instant::now();
    while !stop.load(Ordering::SeqCst) {
        // Comandos aplicados na borda do tick (spec 06 §2).
        while let Some(command) = server.try_next_command() {
            command_log.record(tick_index, &command);
            if verbose {
                eprintln!("[cmd] {} (tick {tick_index})", command.name());
            }
            let mut events = apply_command_ctx(&command, &mut timer, &mut context, tick_index);
            events.extend(run_project_request(
                context.request.take(),
                &mut workspace,
                &mut timer,
                &mut context,
                defs,
                scripts,
                project,
                fixtures_dir,
            ));
            if verbose {
                for event in &events {
                    // O stream de canais (até 512 valores por universo) polui o
                    // terminal; os demais eventos saem truncados em 400 chars.
                    if matches!(event, Event::ChannelsValues { .. }) {
                        continue;
                    }
                    let text = serde_json::to_string(event).unwrap_or_default();
                    let short: String = text.chars().take(400).collect();
                    let ellipsis = if text.chars().count() > 400 { "…" } else { "" };
                    eprintln!("[event] {short}{ellipsis}");
                }
            }
            server.broadcast(&events);
        }
        let tick = clock.next_tick();
        let work_started = std::time::Instant::now();
        let changed = timer.tick(tick.frame_dt_ms.round() as u32);
        tick_index += 1;
        // DMX no fio (o patch do .qxw manda no universo); blind congela.
        transmit(&timer, &patched, &changed, &mut controller);

        // Status por universo a ~1 Hz: Hz medidos entre janelas; "transmitindo"
        // segura por 3 s para o refresh do modo Standard não piscar (issue 18).
        if tick_index % 50 == 0 {
            let stats = controller.output_frames();
            let elapsed = tx_instant.elapsed().as_secs_f64().max(0.001);
            let outputs: Vec<openlights_protocol::schema::OutputStatusInfo> = stats
                .iter()
                .map(|(universe, frames)| {
                    let delta = frames.saturating_sub(
                        tx_previous
                            .iter()
                            .find(|(id, _)| id == universe)
                            .map(|(_, frames)| *frames)
                            .unwrap_or(0),
                    );
                    if delta > 0 {
                        tx_last_seen.insert(*universe, tick_index);
                    }
                    let transmitting = tx_last_seen
                        .get(universe)
                        .map(|seen| tick_index.saturating_sub(*seen) < 150)
                        .unwrap_or(false);
                    openlights_protocol::schema::OutputStatusInfo {
                        universe: *universe,
                        transmitting,
                        hz: delta as f64 / elapsed,
                    }
                })
                .collect();
            tx_previous = stats;
            tx_instant = std::time::Instant::now();
            server.broadcast(&[Event::OutputState { outputs }]);
        }

        // Monitor: stream dos universos assinados (spec 06 §3; default 25 Hz).
        let subscribed = server.subscription();
        if !subscribed.is_empty() {
            let every = (50 / server.channels_hz()).max(1) as u64;
            if tick_index % every == 0 {
                let mut events = Vec::new();
                for universe in subscribed {
                    events.push(Event::ChannelsValues {
                        universe,
                        from: 0,
                        values: timer.output_values(universe as usize, 0, 512),
                    });
                }
                server.broadcast(&events);
            }
        }
        // Tick lento = trabalho de função/edição passou do orçamento de 20 ms.
        if verbose && work_started.elapsed().as_millis() >= 10 {
            eprintln!(
                "[tick] lento: {} ms (tick {tick_index})",
                work_started.elapsed().as_millis()
            );
        }
    }
}

/// DMX no fio por tick. Com o blind ligado nada é transmitido — o nó Art-Net
/// segura o último frame ("SAÍDA CONGELADA") e o engine segue calculando.
fn transmit<S: UdpSink>(
    timer: &MasterTimer,
    patched: &[u32],
    changed: &[bool],
    controller: &mut LineController<S>,
) {
    if timer.blind {
        return;
    }
    for &universe in patched {
        let changed = changed.get(universe as usize).copied().unwrap_or(false);
        let output = timer.output_for(universe as usize);
        controller.write_universe(universe, output, changed);
    }
    controller.tick();
}

/// Pedidos de projeto precisam de filesystem (o despachante não tem I/O).
fn run_project_request(
    request: Option<ProjectRequest>,
    workspace: &mut Workspace,
    timer: &mut MasterTimer,
    context: &mut DispatchContext,
    defs: &mut FixtureDefCache,
    scripts: &ScriptCache,
    project: &mut String,
    fixtures_dir: Option<&str>,
) -> Vec<Event> {
    match request {
        Some(ProjectRequest::Load(path)) => match reload_project(&path, defs, scripts) {
            Ok((new_workspace, mut new_timer)) => {
                let was_operate = timer.mode() == Mode::Operate;
                new_timer.set_project_path(&path);
                if was_operate {
                    new_timer.set_mode(Mode::Operate);
                }
                *workspace = new_workspace;
                *timer = new_timer;
                context.virtual_console = workspace.virtual_console.clone();
                context.input_output_map = workspace.engine.input_output_map.clone();
                context.fixture_groups = workspace.engine.fixture_groups.clone();
                context.palettes = workspace.engine.palettes.clone();
                context.console_pages = workspace.engine.console_pages.clone();
                *project = path.clone();
                eprintln!("projeto carregado: {path}");
                vec![Event::ProjectState { path, dirty: false }]
            }
            Err(error) => {
                eprintln!("falha ao carregar {path}: {error}");
                vec![Event::Error {
                    command: "engine.load_project".into(),
                    reason: error,
                }]
            }
        },
        Some(ProjectRequest::Save) => {
            let path = timer.project_path().to_string();
            match std::fs::write(&path, workspace.save()).map_err(|error| error.to_string()) {
                Ok(()) => {
                    timer.set_project_dirty(false);
                    eprintln!("projeto gravado: {path}");
                    vec![Event::ProjectState { path, dirty: false }]
                }
                Err(error) => {
                    eprintln!("falha ao gravar {path}: {error}");
                    vec![Event::Error {
                        command: "engine.save_project".into(),
                        reason: error,
                    }]
                }
            }
        }
        Some(ProjectRequest::FixtureDefState {
            manufacturer,
            model,
        }) => match defs.get(&(manufacturer.clone(), model.clone())) {
            Some(def) => vec![Event::FixtureDefState {
                def: fixture_def_edit(def),
            }],
            None => vec![Event::Error {
                command: "query.fixture_def".into(),
                reason: format!("definição {manufacturer}/{model} não encontrada"),
            }],
        },
        Some(ProjectRequest::FixtureDefMeta) => vec![fixture_def_meta(fixtures_dir)],
        Some(ProjectRequest::Edit(edit)) => {
            let events = apply_edit(edit, workspace, timer, defs, scripts, fixtures_dir);
            if timer.project_dirty() {
                let mut events = events;
                events.push(Event::ProjectState {
                    path: timer.project_path().to_string(),
                    dirty: true,
                });
                context.virtual_console = workspace.virtual_console.clone();
                context.input_output_map = workspace.engine.input_output_map.clone();
                context.fixture_groups = workspace.engine.fixture_groups.clone();
                context.palettes = workspace.engine.palettes.clone();
                context.console_pages = workspace.engine.console_pages.clone();
                context.console_shortcuts = workspace.engine.console_shortcuts.clone();
                context.fixture_defs = fixture_def_infos(defs);
                return events;
            }
            events
        }
        None => Vec::new(),
    }
}

/// Aplica uma edição no `Workspace` e recarrega o runtime afetado.
fn apply_edit(
    edit: EditRequest,
    workspace: &mut Workspace,
    timer: &mut MasterTimer,
    defs: &mut FixtureDefCache,
    scripts: &ScriptCache,
    fixtures_dir: Option<&str>,
) -> Vec<Event> {
    use openlights_engine::edit;
    let error = |reason: String| {
        vec![Event::Error {
            command: "edit".into(),
            reason,
        }]
    };
    match edit {
        EditRequest::SceneCreate { name, page, slot } => {
            let id = edit::scene_create(workspace, &name);
            let element = function_element(workspace, id);
            timer.reload_scene(&element);
            // `+` de uma célula: a cena nasce vinculada ao slot (issue 12).
            let bound = bind_console_cell(workspace, page, slot, id);
            timer.set_project_dirty(true);
            let mut events = vec![
                functions_list(timer),
                Event::SceneState {
                    id,
                    name: function_name(workspace, id),
                    fade_in: 0,
                    fade_out: 0,
                    duration: 0,
                    values: Vec::new(),
                },
            ];
            if bound {
                events.push(console_list(workspace));
            }
            events
        }
        EditRequest::SceneSetValue {
            scene,
            fixture,
            channel,
            value,
        } => match edit::scene_set_value(workspace, scene, fixture, channel, value) {
            Ok(()) => {
                timer.reload_scene(&function_element(workspace, scene));
                timer.set_project_dirty(true);
                vec![scene_state(timer, scene)]
            }
            Err(edit_error) => error(edit_error.to_string()),
        },
        EditRequest::SceneRemoveValue {
            scene,
            fixture,
            channel,
        } => match edit::scene_remove_value(workspace, scene, fixture, channel) {
            Ok(()) => {
                timer.reload_scene(&function_element(workspace, scene));
                timer.set_project_dirty(true);
                vec![scene_state(timer, scene)]
            }
            Err(edit_error) => error(edit_error.to_string()),
        },
        EditRequest::FunctionDelete { id } => match edit::function_delete(workspace, id) {
            Ok(()) => {
                timer.forget_function(id);
                timer.set_project_dirty(true);
                vec![functions_list(timer), console_list(workspace)]
            }
            Err(edit_error) => error(edit_error.to_string()),
        },
        EditRequest::FunctionRename { id, name } => {
            match edit::function_rename(workspace, id, &name) {
                Ok(()) => {
                    let element = function_element(workspace, id);
                    if timer.scene_template(id).is_some() {
                        timer.reload_scene(&element);
                    }
                    if timer.matrix_template(id).is_some() {
                        timer.reload_matrix(&element, scripts);
                    }
                    timer.set_project_dirty(true);
                    vec![functions_list(timer)]
                }
                Err(edit_error) => error(edit_error.to_string()),
            }
        }
        EditRequest::FunctionSetSpeed {
            id,
            fade_in,
            fade_out,
            duration,
        } => match edit::function_set_speed(workspace, id, fade_in, fade_out, duration) {
            Ok(()) => {
                let element = function_element(workspace, id);
                if timer.scene_template(id).is_some() {
                    timer.reload_scene(&element);
                }
                if timer.matrix_template(id).is_some() {
                    timer.reload_matrix(&element, scripts);
                }
                if timer.efx_template(id).is_some() {
                    timer.reload_efx(&element);
                }
                timer.set_project_dirty(true);
                vec![function_speed_state(timer, id)]
            }
            Err(edit_error) => error(edit_error.to_string()),
        },
        EditRequest::RgbMatrixSetProperty { id, name, value } => {
            match edit::rgbmatrix_set_property(workspace, id, &name, &value) {
                Ok(()) => {
                    timer.reload_matrix(&function_element(workspace, id), scripts);
                    timer.set_project_dirty(true);
                    vec![matrix_state_event(timer, id)]
                }
                Err(edit_error) => error(edit_error.to_string()),
            }
        }
        EditRequest::EfxSetProperty { id, property, value } => {
            match edit::efx_set_property(workspace, id, &property, &value) {
                Ok(()) => {
                    timer.reload_efx(&function_element(workspace, id));
                    timer.set_project_dirty(true);
                    vec![openlights_protocol::dispatch::efx_state(
                        timer.efx_template(id).expect("EFX recém-carregado"),
                    )]
                }
                Err(edit_error) => error(edit_error.to_string()),
            }
        }
        EditRequest::RgbMatrixSetColor { id, index, argb } => {
            match edit::rgbmatrix_set_color(workspace, id, index, argb) {
                Ok(()) => {
                    timer.reload_matrix(&function_element(workspace, id), scripts);
                    timer.set_project_dirty(true);
                    vec![matrix_state_event(timer, id)]
                }
                Err(edit_error) => error(edit_error.to_string()),
            }
        }
        EditRequest::RgbMatrixSetSpeedMultiplier { id, multiplier } => {
            match edit::rgbmatrix_set_speed_multiplier(workspace, id, multiplier) {
                Ok(()) => {
                    timer.reload_matrix(&function_element(workspace, id), scripts);
                    timer.set_project_dirty(true);
                    vec![matrix_state_event(timer, id)]
                }
                Err(edit_error) => error(edit_error.to_string()),
            }
        }
        EditRequest::RgbMatrixSetOption { id, tag, value } => {
            // `BlendMode` é atributo do `<Function>`; os demais são filhos.
            let result = if tag == "BlendMode" {
                match workspace.engine.functions.iter_mut().find(|f| f.id() == id) {
                    Some(function) => {
                        edit::set_attr(&mut function.element, "BlendMode", &value);
                        Ok(())
                    }
                    None => Err(edit::EditError::FunctionNotFound(id)),
                }
            } else {
                edit::rgbmatrix_set_option(workspace, id, &tag, &value)
            };
            match result {
                Ok(()) => {
                    timer.reload_matrix(&function_element(workspace, id), scripts);
                    timer.set_project_dirty(true);
                    vec![matrix_state_event(timer, id)]
                }
                Err(edit_error) => error(edit_error.to_string()),
            }
        }
        EditRequest::VcSetGeometry {
            id,
            x,
            y,
            width,
            height,
        } => match edit::vc_set_geometry(workspace, id, x, y, width, height) {
            Ok(()) => {
                timer.set_project_dirty(true);
                vec![widgets_list(workspace)]
            }
            Err(edit_error) => error(edit_error.to_string()),
        },
        EditRequest::VcSetCaption { id, caption } => {
            match edit::vc_set_caption(workspace, id, &caption) {
                Ok(()) => {
                    timer.set_project_dirty(true);
                    vec![widgets_list(workspace)]
                }
                Err(edit_error) => error(edit_error.to_string()),
            }
        }
        EditRequest::VcSetFunction { id, function } => {
            match edit::vc_set_function(workspace, id, function) {
                Ok(()) => {
                    timer.vc_set_widget_function(id, function);
                    timer.set_project_dirty(true);
                    vec![widgets_list(workspace)]
                }
                Err(edit_error) => error(edit_error.to_string()),
            }
        }
        EditRequest::FixtureSetPatch {
            id,
            universe,
            address,
            name,
        } => match edit::fixture_set_patch(workspace, id, universe, address, name.as_deref()) {
            Ok(()) => {
                // O patch muda as máscaras/endereços do `Doc`: re-instancia.
                reload_timer(workspace, defs, scripts, timer);
                timer.set_project_dirty(true);
                vec![fixtures_list(timer)]
            }
            Err(edit_error) => error(edit_error.to_string()),
        },
        EditRequest::FixtureAdd {
            manufacturer,
            model,
            mode,
            universe,
            address,
            name,
            group,
        } => {
            let Some(def) = defs.get(&(manufacturer.clone(), model.clone())) else {
                return error(format!("definição {manufacturer}/{model} não encontrada"));
            };
            let Some(mode_def) = def.modes.iter().find(|candidate| candidate.name == mode) else {
                return error(format!("modo {mode} não existe em {manufacturer}/{model}"));
            };
            let channels = mode_def.channels.len() as u32;
            let has_universe = workspace
                .engine
                .input_output_map
                .as_ref()
                .map(|map| {
                    openlights_protocol::dispatch::patch_universes_info(map)
                        .iter()
                        .any(|row| row.universe == universe)
                })
                .unwrap_or(false);
            if !has_universe {
                return error(format!("universo {} não existe", universe + 1));
            }
            match edit::fixture_add(
                workspace,
                &manufacturer,
                &model,
                &mode,
                universe,
                address,
                &name,
                channels,
            ) {
                Ok(new_id) => {
                    // Vínculo no mesmo EditRequest (issue 41): o host appenda a
                    // fixture criada ao grupo, preservando os membros atuais.
                    if let Some(group_id) = group {
                        let current = workspace
                            .engine
                            .fixture_groups
                            .iter()
                            .find(|element| {
                                element.attr("ID").and_then(|v| v.parse::<u32>().ok()) == Some(group_id)
                            })
                            .map(openlights_engine::doc::fixture_group_from_element)
                            .map(|typed| {
                                typed.heads.iter().map(|head| head.fixture).collect::<Vec<u32>>()
                            });
                        match current {
                            Some(mut ids) => {
                                ids.push(new_id);
                                if let Err(edit_error) =
                                    edit::group_set_fixtures(workspace, group_id, &ids)
                                {
                                    return error(edit_error.to_string());
                                }
                            }
                            None => return error(format!("grupo {group_id} não existe")),
                        }
                    }
                    reload_timer(workspace, defs, scripts, timer);
                    timer.set_project_dirty(true);
                    let mut events = vec![fixtures_list(timer)];
                    if group.is_some() {
                        events.push(groups_list(timer, workspace));
                    }
                    events
                }
                Err(edit_error) => error(edit_error.to_string()),
            }
        }
        EditRequest::FixtureDelete { id } => match edit::fixture_delete(workspace, id) {
            Ok(()) => {
                reload_timer(workspace, defs, scripts, timer);
                timer.set_project_dirty(true);
                vec![fixtures_list(timer)]
            }
            Err(edit_error) => error(edit_error.to_string()),
        },
        EditRequest::FixtureSetMode { id, mode } => {
            let Some(fixture) = workspace.engine.fixtures.iter().find(|f| f.id() == id) else {
                return error(format!("fixture {id} não existe"));
            };
            let manufacturer = fixture.manufacturer();
            let model = fixture.model();
            let Some(def) = defs.get(&(manufacturer.clone(), model.clone())) else {
                return error(format!("definição {manufacturer}/{model} não encontrada"));
            };
            let Some(mode_def) = def.modes.iter().find(|candidate| candidate.name == mode) else {
                return error(format!("modo {mode} não existe em {manufacturer}/{model}"));
            };
            let channels = mode_def.channels.len() as u32;
            match edit::fixture_set_mode(workspace, id, &mode, channels) {
                Ok(()) => {
                    reload_timer(workspace, defs, scripts, timer);
                    timer.set_project_dirty(true);
                    vec![fixtures_list(timer)]
                }
                Err(edit_error) => error(edit_error.to_string()),
            }
        }
        EditRequest::GroupCreate { name, fixtures } => {
            let id = edit::group_create(workspace, &name);
            if !fixtures.is_empty() {
                if let Err(edit_error) = edit::group_set_fixtures(workspace, id, &fixtures) {
                    return error(edit_error.to_string());
                }
            }
            timer.reload_fixture_groups(workspace);
            timer.set_project_dirty(true);
            vec![groups_list(timer, workspace)]
        }
        EditRequest::GroupSetFixtures { id, fixtures } => {
            match edit::group_set_fixtures(workspace, id, &fixtures) {
                Ok(()) => {
                    timer.reload_fixture_groups(workspace);
                    timer.set_project_dirty(true);
                    vec![groups_list(timer, workspace)]
                }
                Err(edit_error) => error(edit_error.to_string()),
            }
        }
        EditRequest::GroupDelete { id } => match edit::group_delete(workspace, id) {
            Ok(()) => {
                timer.reload_fixture_groups(workspace);
                timer.set_project_dirty(true);
                vec![groups_list(timer, workspace)]
            }
            Err(edit_error) => error(edit_error.to_string()),
        },
        EditRequest::GroupRename { id, name } => match edit::group_rename(workspace, id, &name) {
            Ok(()) => {
                timer.reload_fixture_groups(workspace);
                timer.set_project_dirty(true);
                vec![groups_list(timer, workspace)]
            }
            Err(edit_error) => error(edit_error.to_string()),
        },
        EditRequest::PaletteCreate {
            palette_type,
            name,
            value,
        } => {
            edit::palette_create(workspace, &palette_type, &name, &value);
            timer.set_project_dirty(true);
            vec![palettes_list(workspace)]
        }
        EditRequest::PaletteCapture { group, name } => {
            palette_capture(workspace, timer, &group, &name)
        }
        EditRequest::PaletteRename { id, name } => match edit::palette_rename(workspace, id, &name) {
            Ok(()) => {
                timer.set_project_dirty(true);
                vec![palettes_list(workspace)]
            }
            Err(edit_error) => error(edit_error.to_string()),
        },
        EditRequest::PaletteSetValue { id, value } => {
            match edit::palette_set_value(workspace, id, &value) {
                Ok(()) => {
                    timer.set_project_dirty(true);
                    vec![palettes_list(workspace)]
                }
                Err(edit_error) => error(edit_error.to_string()),
            }
        }
        EditRequest::PaletteDelete { id } => match edit::palette_delete(workspace, id) {
            Ok(()) => {
                timer.set_project_dirty(true);
                vec![palettes_list(workspace)]
            }
            Err(edit_error) => error(edit_error.to_string()),
        },
        EditRequest::ConsoleSetCell {
            page,
            slot,
            function,
        } => match edit::console_set_cell(workspace, page, slot, function) {
            Ok(()) => {
                timer.set_project_dirty(true);
                vec![console_list(workspace)]
            }
            Err(edit_error) => error(edit_error.to_string()),
        },
        EditRequest::ConsoleAddPage => {
            edit::console_add_page(workspace);
            timer.set_project_dirty(true);
            vec![console_list(workspace)]
        }
        EditRequest::ConsoleSetShortcuts { shortcuts } => {
            match edit::console_set_shortcuts(
                workspace,
                &shortcuts
                    .iter()
                    .map(|shortcut| (shortcut.key.clone(), shortcut.function))
                    .collect::<Vec<_>>(),
            ) {
                Ok(()) => {
                    timer.set_project_dirty(true);
                    vec![console_list(workspace)]
                }
                Err(edit_error) => error(edit_error.to_string()),
            }
        }
        EditRequest::ProgrammerStore {
            name,
            values,
            page,
            slot,
        } => {
            // STORE sobre célula ocupada (issue 13): reescreve a cena vinculada em
            // vez de criar outra (sem órfãs). Célula vazia/outro tipo → cena nova.
            let existing = page
                .zip(slot)
                .and_then(|(page, slot)| edit::console_cell_scene(workspace, page, slot));
            let id = match existing {
                Some(id) => {
                    let _ = edit::scene_clear_values(workspace, id);
                    id
                }
                None => edit::scene_create(workspace, &name),
            };
            for (fixture, channel, value) in values {
                let _ = edit::scene_set_value(workspace, id, fixture, channel, value);
            }
            let bound = existing.is_none() && bind_console_cell(workspace, page, slot, id);
            timer.reload_scene(&function_element(workspace, id));
            timer.programmer_clear_values();
            timer.set_project_dirty(true);
            let mut events = vec![functions_list(timer), scene_state(timer, id)];
            if bound {
                events.push(console_list(workspace));
            }
            // O STORE esvazia o programmer: a UI precisa do estado novo (antes
            // ela ficava com os valores velhos até o próximo comando).
            events.push(programmer_state(timer));
            events
        }
        // UPDATE do console (issue 13): grava na cena carregada só os canais
        // alterados; a cena segue carregada (nova base) e o programmer esvazia.
        EditRequest::ProgrammerUpdate { scene, values } => {
            for &(fixture, channel, value) in &values {
                let _ = edit::scene_set_value(workspace, scene, fixture, channel, value);
            }
            timer.reload_scene(&function_element(workspace, scene));
            timer.programmer_commit(&values);
            timer.set_project_dirty(true);
            vec![
                functions_list(timer),
                scene_state(timer, scene),
                programmer_state(timer),
            ]
        }
        EditRequest::PatchSetOutput {
            universe,
            output_ip,
            output_uni,
            transmit_mode,
        } => match edit::patch_set_output(
            workspace,
            universe,
            output_ip.as_deref(),
            output_uni,
            transmit_mode.as_deref(),
        ) {
            Ok(()) => {
                timer.set_project_dirty(true);
                vec![Event::ProjectState {
                    path: timer.project_path().to_string(),
                    dirty: true,
                }]
            }
            Err(edit_error) => error(edit_error.to_string()),
        },
        EditRequest::PatchAddUniverse => match edit::patch_add_universe(workspace) {
            Ok(_) => {
                // O universo novo tem que existir no timer (saída/stream).
                reload_timer(workspace, defs, scripts, timer);
                timer.set_project_dirty(true);
                vec![patch_list_event(workspace)]
            }
            Err(edit_error) => error(edit_error.to_string()),
        },
        EditRequest::PatchRemoveUniverse { universe } => {
            match edit::patch_remove_universe(workspace, universe) {
                Ok(()) => {
                    reload_timer(workspace, defs, scripts, timer);
                    timer.set_project_dirty(true);
                    vec![patch_list_event(workspace)]
                }
                Err(edit_error) => error(edit_error.to_string()),
            }
        }
        EditRequest::DmxDump {
            name,
            nonzero_only,
            universe,
            page,
            slot,
        } => dmx_dump(workspace, timer, &name, nonzero_only, universe, page, slot),
        EditRequest::ConsoleGenerate => console_generate(workspace, timer),
        EditRequest::FixtureDefSave { def } => {
            fixture_def_save(defs, workspace, timer, scripts, fixtures_dir, &def)
        }
        EditRequest::FixtureDefDelete {
            manufacturer,
            model,
        } => fixture_def_delete(
            defs,
            workspace,
            timer,
            scripts,
            fixtures_dir,
            &manufacturer,
            &model,
        ),
        EditRequest::FixtureDefImport { filename, content } => fixture_def_import(
            workspace,
            timer,
            defs,
            scripts,
            fixtures_dir,
            &filename,
            &content,
        ),
    }
}

/// Re-instancia o runtime do `Workspace` (patch mudou; modo/path preservados).
fn reload_timer(
    workspace: &Workspace,
    defs: &FixtureDefCache,
    scripts: &ScriptCache,
    timer: &mut MasterTimer,
) {
    let was_operate = timer.mode() == Mode::Operate;
    let path = timer.project_path().to_string();
    let mut new_timer = MasterTimer::new(workspace, defs, scripts);
    new_timer.set_project_path(&path);
    if was_operate {
        new_timer.set_mode(Mode::Operate);
    }
    *timer = new_timer;
}

/// Captura um preset do programmer para o grupo de atributos (M4, ADR-0005):
/// usa a codificação nativa do fork quando o grupo cabe nela (PanTilt, Color,
/// Dimmer, Gobo, Zoom) e `<AttributeValues>` quando não (Focus/Beam/Control e
/// grupos com múltiplos atributos sem codificação).
fn palette_capture(
    workspace: &mut Workspace,
    timer: &mut MasterTimer,
    group: &str,
    name: &str,
) -> Vec<Event> {
    use openlights_engine::edit;
    use openlights_engine::fixture_features::{Attribute, FeatureGroup};
    let error = |reason: String| {
        vec![Event::Error {
            command: "edit".into(),
            reason,
        }]
    };
    if name.trim().is_empty() {
        return error("nome vazio".to_string());
    }
    let pages = timer.programmer_attribute_pages();
    let Some(page) = pages.iter().find(|page| page.group.as_str() == group) else {
        return error(format!("nenhum atributo de {group} na seleção"));
    };
    let value_of = |attribute: Attribute| -> Option<f64> {
        page.attributes
            .iter()
            .find(|entry| entry.attribute == attribute)
            .and_then(|entry| entry.values.first().map(|(_, _, value)| *value))
    };
    let percent_to_dmx = |value: f64| (value.clamp(0.0, 100.0) / 100.0 * 255.0).round() as u32;

    let mut native: Option<(&str, String)> = None;
    match page.group {
        FeatureGroup::Position => {
            let pan = value_of(Attribute::Pan);
            let tilt = value_of(Attribute::Tilt);
            if pan.is_some() || tilt.is_some() {
                native = Some((
                    "PanTilt",
                    format!(
                        "{},{}",
                        pan.unwrap_or(0.0).round() as i32,
                        tilt.unwrap_or(0.0).round() as i32
                    ),
                ));
            }
        }
        FeatureGroup::Color => {
            let rgbw = [
                value_of(Attribute::Red),
                value_of(Attribute::Green),
                value_of(Attribute::Blue),
                value_of(Attribute::White),
            ];
            if rgbw.iter().any(Option::is_some) {
                let channel = |value: Option<f64>| -> u32 {
                    (value.unwrap_or(0.0).clamp(0.0, 100.0) / 100.0 * 255.0).round() as u32
                };
                let (red, green, blue, white) = (
                    channel(rgbw[0]),
                    channel(rgbw[1]),
                    channel(rgbw[2]),
                    channel(rgbw[3]),
                );
                let extra = [
                    white,
                    channel(value_of(Attribute::Amber)),
                    channel(value_of(Attribute::Uv)),
                ];
                let value = if extra.iter().any(|value| *value > 0) {
                    format!(
                        "#{red:02X}{green:02X}{blue:02X}{:02X}{:02X}{:02X}",
                        extra[0], extra[1], extra[2]
                    )
                } else {
                    format!("#{red:02X}{green:02X}{blue:02X}")
                };
                native = Some(("Color", value));
            }
        }
        FeatureGroup::Dimmer => {
            let only_dimmer = page.attributes.iter().all(|entry| {
                matches!(entry.attribute, Attribute::Dimmer | Attribute::MasterDimmer)
            });
            let level =
                value_of(Attribute::Dimmer).or_else(|| value_of(Attribute::MasterDimmer));
            if only_dimmer {
                if let Some(level) = level {
                    native = Some(("Dimmer", percent_to_dmx(level).to_string()));
                }
            }
        }
        FeatureGroup::Gobo => {
            let only_wheel = page
                .attributes
                .iter()
                .all(|entry| entry.attribute == Attribute::GoboWheel);
            if only_wheel {
                if let Some(value) = value_of(Attribute::GoboWheel) {
                    native = Some(("Gobo", percent_to_dmx(value).to_string()));
                }
            }
        }
        FeatureGroup::Beam => {
            let only_zoom = page
                .attributes
                .iter()
                .all(|entry| entry.attribute == Attribute::Zoom);
            if only_zoom {
                if let Some(value) = value_of(Attribute::Zoom) {
                    native = Some(("Zoom", percent_to_dmx(value).to_string()));
                }
            }
        }
        _ => {}
    }

    match native {
        Some((kind, value)) => {
            edit::palette_create(workspace, kind, name, &value);
        }
        None => {
            let attributes: Vec<(String, f64)> = page
                .attributes
                .iter()
                .filter_map(|entry| {
                    entry
                        .values
                        .first()
                        .map(|(_, _, value)| (entry.attribute.as_str().to_string(), *value))
                })
                .collect();
            if attributes.is_empty() {
                return error("sem valores para capturar".to_string());
            }
            edit::palette_create_with_attributes(workspace, group, name, &attributes);
        }
    }
    timer.set_project_dirty(true);
    vec![palettes_list(workspace)]
}

/// Paletas do **workspace** (o runtime só aplica; a UI edita via comandos).
fn palettes_list(workspace: &Workspace) -> Event {
    Event::PalettesList {
        palettes: workspace
            .engine
            .palettes
            .iter()
            .filter_map(openlights_engine::palette::Palette::from_element)
            .map(|palette| openlights_protocol::schema::PaletteInfo {
                id: palette.id,
                palette_type: palette.kind.as_type().to_string(),
                name: palette.name,
                value: palette.value,
            })
            .collect(),
    }
}

/// Grupos do **workspace** (o runtime não precisa deles; igual ao patch, o
/// contexto da UI guarda os elementos crus e o host reemite depois de editar).
fn groups_list(timer: &MasterTimer, workspace: &Workspace) -> Event {
    Event::GroupsList {
        groups: workspace
            .engine
            .fixture_groups
            .iter()
            .map(|element| {
                let mut info = openlights_protocol::dispatch::group_info(element);
                info.master = timer.group_master(info.id);
                info
            })
            .collect(),
    }
}

/// Páginas de console do workspace (a UI guarda os elementos crus, como grupos).
/// `patch.list` reemitido depois de criar/remover universo (issue 43).
fn patch_list_event(workspace: &Workspace) -> Event {
    let universes = workspace
        .engine
        .input_output_map
        .as_ref()
        .map(patch_universes_info)
        .unwrap_or_default();
    Event::PatchList { universes }
}

fn console_list(workspace: &Workspace) -> Event {
    Event::ConsoleList {
        pages: openlights_protocol::dispatch::console_pages_info(&workspace.engine.console_pages),
        shortcuts: openlights_protocol::dispatch::console_shortcuts_info(
            workspace.engine.console_shortcuts.as_ref(),
        ),
    }
}

fn fixtures_list(timer: &MasterTimer) -> Event {
    Event::FixturesList {
        fixtures: timer
            .doc
            .fixtures()
            .iter()
            .map(|fixture| openlights_protocol::schema::FixtureInfo {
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
            })
            .collect(),
    }
}

/// DMX dump (`dmxdumpfactory.cpp:213-290`): os valores correntes (pre-GM) dos
/// canais das fixtures viram uma cena nova. `nonzero_only` pula zeros.
fn dmx_dump(
    workspace: &mut Workspace,
    timer: &mut MasterTimer,
    name: &str,
    nonzero_only: bool,
    universe: Option<u32>,
    page: Option<u32>,
    slot: Option<u32>,
) -> Vec<Event> {
    use openlights_engine::edit;
    let mut dump: Vec<(u32, u32, u8)> = Vec::new();
    for fixture in timer.doc.fixtures() {
        if let Some(universe) = universe {
            if fixture.universe != universe {
                continue;
            }
        }
        for channel in 0..fixture.channels as u32 {
            let address = (fixture.address + channel) as usize % 512;
            let value = timer.doc.universes()[fixture.universe as usize].pre_gm_value(address);
            if nonzero_only && value == 0 {
                continue;
            }
            dump.push((fixture.id, channel, value));
        }
    }
    let id = edit::scene_create(workspace, name);
    for (fixture, channel, value) in dump {
        let _ = edit::scene_set_value(workspace, id, fixture, channel, value);
    }
    let bound = bind_console_cell(workspace, page, slot, id);
    timer.reload_scene(&function_element(workspace, id));
    timer.set_project_dirty(true);
    let mut events = vec![functions_list(timer), scene_state(timer, id)];
    if bound {
        events.push(console_list(workspace));
    }
    events
}

/// Console automático (issue 14): a partir das fixtures patchadas —
/// 1) grupos por heurística de nome (Palco/Frente/Aéreo/Piso; reaproveita grupo
///    de mesmo nome);
/// 2) 4 cenas prontas: 3 looks de cor (dimmer 255 + cor) e "Strobo Rápido"
///    (dimmer + canais de strobo a 255), valores por paletas temporárias;
/// 3) vínculo das cenas novas nos primeiros slots vazios da página 0.
fn console_generate(workspace: &mut Workspace, timer: &mut MasterTimer) -> Vec<Event> {
    use openlights_engine::channel_preset::Group;
    use openlights_engine::edit;
    use openlights_engine::palette::{Palette, PaletteKind};

    let error = |reason: String| {
        vec![Event::Error {
            command: "console.generate".into(),
            reason,
        }]
    };
    let ids: Vec<u32> = timer
        .doc
        .fixtures()
        .iter()
        .map(|fixture| fixture.id)
        .collect();
    if ids.is_empty() {
        return error("sem fixtures patchadas: patcheie o palco antes de gerar".into());
    }

    let mut buckets: Vec<(&str, Vec<u32>)> = vec![
        ("Palco", Vec::new()),
        ("Frente", Vec::new()),
        ("Aéreo", Vec::new()),
        ("Piso", Vec::new()),
    ];
    for fixture in timer.doc.fixtures() {
        let name = fold_accents(&fixture.name.to_lowercase());
        let index = if name.contains("frente") || name.contains("front") {
            1
        } else if name.contains("aereo") || name.contains("lateral") {
            2
        } else if name.contains("piso") || name.contains("chao") || name.contains("floor") {
            3
        } else {
            0
        };
        buckets[index].1.push(fixture.id);
    }
    for (name, fixtures) in buckets {
        if fixtures.is_empty() {
            continue;
        }
        let id = match group_id_by_name(workspace, name) {
            Some(id) => id,
            None => edit::group_create(workspace, name),
        };
        let _ = edit::group_set_fixtures(workspace, id, &fixtures);
    }

    let dimmer = Palette::temporary(PaletteKind::Dimmer, "255");
    let dim = |doc: &openlights_engine::doc::Doc| -> Vec<(u32, u32, u8)> {
        dimmer
            .values_from_fixtures(doc, &ids)
            .iter()
            .map(|value| (value.fixture, value.channel, value.value))
            .collect()
    };
    let mut scenes: Vec<u32> = Vec::new();
    for (name, colour) in [
        ("Branco Quente", "#FFE9C4"),
        ("Azul Culto", "#1E40FF"),
        ("Roxo/Magenta", "#A020F0"),
    ] {
        let scene = edit::scene_create(workspace, name);
        let mut values = dim(&timer.doc);
        values.extend(
            Palette::temporary(PaletteKind::Color, colour)
                .values_from_fixtures(&timer.doc, &ids)
                .iter()
                .map(|value| (value.fixture, value.channel, value.value)),
        );
        for (fixture, channel, value) in values {
            let _ = edit::scene_set_value(workspace, scene, fixture, channel, value);
        }
        timer.reload_scene(&function_element(workspace, scene));
        scenes.push(scene);
    }

    let scene = edit::scene_create(workspace, "Strobo Rápido");
    let mut values = dim(&timer.doc);
    for fixture in timer.doc.fixtures() {
        for (channel, info) in fixture.channel_info.iter().enumerate() {
            if info.group == Group::Shutter {
                values.push((fixture.id, channel as u32, 255));
            }
        }
    }
    for (fixture, channel, value) in values {
        let _ = edit::scene_set_value(workspace, scene, fixture, channel, value);
    }
    timer.reload_scene(&function_element(workspace, scene));
    scenes.push(scene);

    let mut slot = 0;
    for &scene in &scenes {
        while slot < 48 && edit::console_cell_function(workspace, 0, slot).is_some() {
            slot += 1;
        }
        if slot >= 48 {
            break;
        }
        let _ = edit::console_set_cell(workspace, 0, slot, Some(scene));
        slot += 1;
    }

    timer.set_project_dirty(true);
    vec![
        groups_list(timer, workspace),
        functions_list(timer),
        console_list(workspace),
    ]
}

/// Minúsculas sem acento (heurística de nome dos grupos do `console.generate`).
fn fold_accents(value: &str) -> String {
    value
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            other => other,
        })
        .collect()
}

/// Id do `<FixtureGroup>` pelo `<Name>` (o gerador reaproveita grupos por nome).
fn group_id_by_name(workspace: &Workspace, name: &str) -> Option<u32> {
    workspace
        .engine
        .fixture_groups
        .iter()
        .find(|element| element.child("Name").map(|child| child.text()).as_deref() == Some(name))
        .and_then(|element| element.attr("ID")?.parse().ok())
}

/// Importa uma definição `.qxf` (issue 17): valida o conteúdo, grava no
/// diretório de definições (`--fixtures`), recarrega o catálogo e re-instancia
/// o runtime (uma def recém-chegada passa a resolver fixtures sem def).
fn fixture_def_import(
    workspace: &mut Workspace,
    timer: &mut MasterTimer,
    defs: &mut FixtureDefCache,
    scripts: &ScriptCache,
    fixtures_dir: Option<&str>,
    filename: &str,
    content: &str,
) -> Vec<Event> {
    use openlights_engine::fixture_def::FixtureDef;

    let error = |reason: String| {
        vec![Event::Error {
            command: "fixture_def.import".into(),
            reason,
        }]
    };
    let Some(dir) = fixtures_dir else {
        return error("sem diretório de definições: rode o engine com --fixtures".into());
    };
    let def = match FixtureDef::load(content) {
        Ok(def) => def,
        Err(load_error) => return error(format!("definição inválida: {load_error}")),
    };
    // Nome seguro: só o basename (sem diretórios), extensão `.qxf`; sem nome
    // útil vira "<fabricante> - <modelo>.qxf".
    let mut name = std::path::Path::new(filename)
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_default();
    if !name.to_ascii_lowercase().ends_with(".qxf") {
        name.push_str(".qxf");
    }
    if std::path::Path::new(&name)
        .file_stem()
        .is_none_or(|stem| stem.is_empty())
    {
        name = format!("{} - {}.qxf", def.manufacturer, def.model);
    }
    let path = std::path::Path::new(dir).join(&name);
    if let Err(fs_error) = std::fs::write(&path, content) {
        return error(format!(
            "não consegui gravar {}: {fs_error}",
            path.display()
        ));
    }
    *defs = load_defs(Some(dir));
    reload_timer(workspace, defs, scripts, timer);
    timer.set_project_dirty(true);
    vec![
        Event::FixtureDefsList {
            defs: fixture_def_infos(defs),
        },
        fixtures_list(timer),
    ]
}

/// Vincula a cena recém-criada à célula do console, quando o comando trouxe
/// `page`+`slot` (issue 12). `false` = nada a reemitir.
fn bind_console_cell(
    workspace: &mut Workspace,
    page: Option<u32>,
    slot: Option<u32>,
    function: u32,
) -> bool {
    match (page, slot) {
        (Some(page), Some(slot)) => {
            openlights_engine::edit::console_set_cell(workspace, page, slot, Some(function)).is_ok()
        }
        _ => false,
    }
}

fn function_element(workspace: &Workspace, id: u32) -> openlights_engine::xml::Element {
    workspace
        .engine
        .functions
        .iter()
        .find(|function| function.id() == id)
        .map(|function| function.element.clone())
        .unwrap_or_else(|| openlights_engine::xml::Element::new("Function"))
}

fn function_name(workspace: &Workspace, id: u32) -> String {
    workspace
        .engine
        .functions
        .iter()
        .find(|function| function.id() == id)
        .and_then(|function| function.element.attr("Name"))
        .unwrap_or_default()
        .to_string()
}

fn functions_list(timer: &MasterTimer) -> Event {
    Event::FunctionsList {
        functions: timer
            .function_info()
            .iter()
            .map(
                |(id, name, kind)| openlights_protocol::schema::FunctionInfo {
                    id: *id,
                    name: name.clone(),
                    kind: kind.clone(),
                    running: timer.is_running(*id),
                },
            )
            .collect(),
    }
}

fn scene_state(timer: &MasterTimer, id: u32) -> Event {
    let scene = timer.scene_template(id).expect("cena recém-carregada");
    Event::SceneState {
        id,
        name: scene.name.clone(),
        fade_in: scene.fade_in,
        fade_out: scene.fade_out,
        duration: scene.duration,
        values: scene
            .values()
            .iter()
            .map(|value| openlights_protocol::schema::SceneValueInfo {
                fixture: value.fixture,
                channel: value.channel,
                value: value.value,
            })
            .collect(),
    }
}

fn function_speed_state(timer: &MasterTimer, id: u32) -> Event {
    if timer.matrix_template(id).is_some() {
        matrix_state_event(timer, id)
    } else {
        scene_state(timer, id)
    }
}

fn matrix_state_event(timer: &MasterTimer, id: u32) -> Event {
    use openlights_engine::rgbmatrix::{ControlMode, RunOrder};
    use openlights_engine::universe::BlendMode;
    let matrix = timer.matrix_template(id).expect("matriz recém-carregada");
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
        id,
        name: matrix.name.clone(),
        fade_in: matrix.fade_in,
        fade_out: matrix.fade_out,
        duration: matrix.duration,
        speed_multiplier: matrix.speed_multiplier,
        blend_mode: blend_mode.to_string(),
        control_mode: control_mode.to_string(),
        fixture_group: matrix.fixture_group,
        run_order: run_order.to_string(),
        backward: matrix.backward,
        colors: (0..5)
            .map(|index| openlights_protocol::schema::ColorInfo {
                index: index as u32,
                argb: matrix.color_argb(index as usize),
            })
            .collect(),
        properties: matrix
            .properties()
            .iter()
            .map(|(name, value)| openlights_protocol::schema::PropertyInfo {
                name: name.clone(),
                value: value.clone(),
            })
            .collect(),
    }
}

fn widgets_list(workspace: &Workspace) -> Event {
    let layout = workspace
        .virtual_console
        .as_ref()
        .map(openlights_protocol::layout::parse)
        .unwrap_or(openlights_protocol::VcLayout {
            width: 1920,
            height: 1080,
            widgets: Vec::new(),
        });
    Event::WidgetsList {
        width: layout.width,
        height: layout.height,
        widgets: layout.widgets,
    }
}

/// Recarrega um `.qxw` do disco e reconstrói o timer (defs/scripts correntes).
pub fn reload_project(
    path: &str,
    defs: &FixtureDefCache,
    scripts: &ScriptCache,
) -> Result<(Workspace, MasterTimer), String> {
    let source = std::fs::read_to_string(path)
        .map_err(|error| format!("não consegui ler {path}: {error}"))?;
    let workspace =
        Workspace::load(&source).map_err(|error| format!("{path}: inválido — {error}"))?;
    let timer = MasterTimer::new(&workspace, defs, scripts);
    Ok((workspace, timer))
}

pub fn load_defs(dir: Option<&str>) -> FixtureDefCache {
    let mut cache = FixtureDefCache::new();
    let Some(dir) = dir else {
        return cache;
    };
    let Ok(entries) = std::fs::read_dir(dir) else {
        eprintln!("--fixtures {dir}: não consegui ler o diretório");
        return cache;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("qxf") {
            continue;
        }
        let parsed = std::fs::read_to_string(&path)
            .ok()
            .and_then(|source| FixtureDef::load(&source).ok());
        match parsed {
            Some(mut def) => {
                def.source = path
                    .file_name()
                    .map(|name| name.to_string_lossy().to_string());
                cache.insert((def.manufacturer.clone(), def.model.clone()), def);
            }
            None => eprintln!("aviso: não carreguei {}", path.display()),
        }
    }
    cache
}

/// Scripts Lua do RGBMatrix (cache por nome declarado; `name = "..."`).
pub fn load_scripts(dir: Option<&str>) -> ScriptCache {
    let Some(dir) = dir else {
        return ScriptCache::default();
    };
    ScriptCache::load_dirs(&[std::path::PathBuf::from(dir)])
}

/// Opções de rede do Art-Net (CLI/shell).
#[derive(Debug, Clone, Default)]
pub struct ArtNetOptions {
    /// `--artnet-interface <ip>`: força a interface (vence a `Line` do projeto).
    pub interface_ip: Option<Ipv4Addr>,
}

/// Patch Art-Net do `.qxw` → controller. Semântica do fork
/// (`plugins/artnet/src/artnetplugin.cpp`):
///
/// - a interface vem da `<Output Line="N">` (índice na lista de IPs ordenada
///   lexicalmente) — o `Name` é **rótulo**, nunca destino;
/// - o destino default de cada universo é o **broadcast da interface**
///   (10.0.0.2/24 → 10.0.0.255), não `255.255.255.255`;
/// - `PluginParameters.outputIP` manda unicast (estilo legado "x.y" incluso);
///   `outputUni`/`transmitMode` vêm do arquivo (fallback: o modo do CLI).
///
/// Autoconfig por ArtPoll fica fora do v1; `ArtSync` idem.
pub fn configure_artnet<S: UdpSink>(
    workspace: &Workspace,
    sink: S,
    mode: TransmitMode,
    interfaces: &[openlights_artnet::Interface],
    options: &ArtNetOptions,
) -> (LineController<S>, Vec<u32>, openlights_artnet::Selected) {
    // Universos com saída Art-Net, na ordem do arquivo.
    let mut outputs: Vec<(u32, u16, TransmitMode, Option<String>, Option<usize>)> = Vec::new();
    if let Some(map) = &workspace.engine.input_output_map {
        for (index, universe) in map.children_named("Universe").enumerate() {
            let id = universe
                .attr("ID")
                .and_then(|value| value.parse().ok())
                .unwrap_or(index as u32);
            let Some(output) = universe.children_named("Output").next() else {
                continue;
            };
            if output.attr("Plugin") != Some("ArtNet") {
                continue;
            }
            let params = output.child("PluginParameters");
            let output_ip = params
                .and_then(|params| params.attr("outputIP"))
                .map(str::to_string);
            let artnet_universe = params
                .and_then(|params| params.attr("outputUni"))
                .and_then(|value| value.parse().ok())
                .unwrap_or(id as u16);
            let universe_mode = params
                .and_then(|params| params.attr("transmitMode"))
                .and_then(TransmitMode::from_name)
                .unwrap_or(mode);
            let line = output.attr("Line").and_then(|value| value.parse().ok());
            outputs.push((id, artnet_universe, universe_mode, output_ip, line));
        }
    }

    // Interface: `Line` do primeiro output (v1 = uma interface; divergência avisa).
    let line = outputs.first().and_then(|output| output.4);
    let mut warnings = Vec::new();
    if outputs.iter().any(|output| output.4 != line) {
        warnings
            .push("patch com mais de uma Line: a interface veio do primeiro output".to_string());
    }
    let mut selected = openlights_artnet::select(interfaces, line, options.interface_ip)
        .unwrap_or_else(|| openlights_artnet::Selected {
            interface: openlights_artnet::Interface {
                name: "loopback".into(),
                ip: Ipv4Addr::LOCALHOST,
                netmask: Ipv4Addr::new(255, 0, 0, 0),
                broadcast: Some(Ipv4Addr::LOCALHOST),
                loopback: true,
            },
            warnings: Vec::new(),
        });
    warnings.extend(selected.warnings.drain(..));
    if selected.interface.loopback && interfaces.iter().any(|entry| entry.is_auto_candidate()) {
        warnings.push(
            "a interface escolhida é a loopback (sem saída de rede); use --artnet-interface <ip do rig>"
                .to_string(),
        );
    }

    let broadcast = std::net::SocketAddr::new(
        IpAddr::V4(selected.interface.broadcast_addr()),
        openlights_artnet::ARTNET_PORT,
    );
    let mut controller = LineController::new(sink, selected.interface.ip, broadcast, false);
    let mut patched = Vec::new();
    for (id, artnet_universe, universe_mode, output_ip, _line) in outputs {
        let (destination, warning) =
            openlights_artnet::destination(output_ip.as_deref(), &selected.interface);
        if let Some(warning) = warning {
            warnings.push(warning);
        }
        let user_output_ip = match destination {
            openlights_artnet::Destination::Unicast(ip) => Some(ip),
            openlights_artnet::Destination::Broadcast(_) => None,
        };
        controller.add_output(id, artnet_universe, universe_mode, user_output_ip);
        patched.push(id);
    }
    selected.warnings = warnings;
    (controller, patched, selected)
}

/// Linha de log do operador com o plano de rede do Art-Net.
pub fn log_artnet_plan(
    selected: &openlights_artnet::Selected,
    patched: &[u32],
    controller: &LineController<impl UdpSink>,
) {
    eprintln!(
        "Art-Net: interface {} {} · broadcast {} · universos {:?}",
        selected.interface.name,
        selected.interface.ip,
        selected.interface.broadcast_addr(),
        patched
    );
    for output in controller.outputs() {
        eprintln!(
            "  universo {} → Art-Net {} · {} · destino {}",
            output.qxw_universe + 1,
            output.artnet_universe,
            output.mode.name(),
            output.destination()
        );
    }
    for warning in &selected.warnings {
        eprintln!("aviso Art-Net: {warning}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openlights_artnet::controller::UdpSink;
    use openlights_engine::edit;

    const PROJECT: &str = "../engine/testdata/Legacy.qxw";

    /// Sink que só grava os datagramas (destino incluído).
    #[derive(Default)]
    struct RecordingSink {
        datagrams: std::cell::RefCell<Vec<(Vec<u8>, std::net::SocketAddr)>>,
    }

    impl UdpSink for RecordingSink {
        fn send_to(
            &mut self,
            datagram: &[u8],
            destination: std::net::SocketAddr,
        ) -> std::io::Result<usize> {
            self.datagrams
                .borrow_mut()
                .push((datagram.to_vec(), destination));
            Ok(datagram.len())
        }
    }

    fn interface(
        name: &str,
        ip: &str,
        mask: &str,
        broadcast: Option<&str>,
    ) -> openlights_artnet::Interface {
        openlights_artnet::Interface {
            name: name.into(),
            ip: ip.parse().unwrap(),
            netmask: mask.parse().unwrap(),
            broadcast: broadcast.map(|value| value.parse().unwrap()),
            loopback: ip.starts_with("127."),
        }
    }

    /// A rede do rig (10.0.0.2/24, gateway 10.0.0.1) + loopback, na ordem do fork.
    fn venue_interfaces() -> Vec<openlights_artnet::Interface> {
        let mut entries = vec![
            interface("en0", "10.0.0.2", "255.255.255.0", Some("10.0.0.255")),
            interface("lo0", "127.0.0.1", "255.0.0.0", None),
        ];
        openlights_artnet::sort_like_fork(&mut entries);
        entries
    }

    /// `.qxw` mínimo com o patch pedido (o resto é vazio).
    fn workspace_with_patch(output: &str) -> Workspace {
        let xml = format!(
            "<?xml version=\"1.0\"?>\n<!DOCTYPE Workspace>\n<Workspace xmlns=\"x\"><Engine><InputOutputMap><Universe Name=\"U1\" ID=\"0\">{output}</Universe></InputOutputMap></Engine></Workspace>"
        );
        Workspace::load(&xml).unwrap()
    }

    /// Corpus real (`Legacy.qxw`) como `Workspace` (fonte embutida, como o engine).
    fn legacy_workspace() -> Workspace {
        Workspace::load(include_str!("../../engine/testdata/Legacy.qxw")).unwrap()
    }

    fn destinations(sink: &RecordingSink) -> Vec<std::net::SocketAddr> {
        sink.datagrams
            .borrow()
            .iter()
            .filter(|(data, _)| data.starts_with(b"Art-Net\0\0P"))
            .map(|(_, destination)| *destination)
            .collect()
    }

    /// Regressão da venue: sem `outputIP`, o destino é o **broadcast da
    /// interface** da Line — o `Name` do `<Output>` é rótulo, nunca destino.
    #[test]
    fn artnet_name_is_not_a_destination() {
        let workspace = workspace_with_patch(
            r#"<Output Plugin="ArtNet" Name="192.168.0.101" UID="" Line="0"/>"#,
        );
        let interfaces = venue_interfaces();
        let (mut controller, patched, selected) = configure_artnet(
            &workspace,
            RecordingSink::default(),
            TransmitMode::Full,
            &interfaces,
            &ArtNetOptions::default(),
        );
        assert_eq!(patched, vec![0]);
        assert_eq!(
            selected.interface.ip,
            "10.0.0.2".parse::<std::net::Ipv4Addr>().unwrap()
        );
        assert!(selected.warnings.is_empty());
        controller.write_universe(0, &[7, 0, 0], true);
        let sent = destinations(controller.sink());
        assert_eq!(sent.len(), 1);
        assert_eq!(
            sent[0].ip().to_string(),
            "10.0.0.255",
            "broadcast da interface"
        );
        assert_eq!(sent[0].port(), openlights_artnet::ARTNET_PORT);
    }

    /// `outputIP` continua unicast — e o estilo legado do fork vale.
    #[test]
    fn artnet_output_ip_unicast_and_legacy() {
        let workspace = workspace_with_patch(
            r#"<Output Plugin="ArtNet" Name="rig" UID="" Line="0"><PluginParameters outputIP="10.0.0.99" outputUni="3" transmitMode="Full"/></Output>"#,
        );
        let (mut controller, _, _) = configure_artnet(
            &workspace,
            RecordingSink::default(),
            TransmitMode::Standard,
            &venue_interfaces(),
            &ArtNetOptions::default(),
        );
        controller.write_universe(0, &[1, 0, 0], true);
        assert_eq!(
            destinations(controller.sink())[0].to_string(),
            "10.0.0.99:6454"
        );

        let legacy = workspace_with_patch(
            r#"<Output Plugin="ArtNet" UID="" Line="0"><PluginParameters outputIP="0.10" transmitMode="Full"/></Output>"#,
        );
        let (mut controller, _, _) = configure_artnet(
            &legacy,
            RecordingSink::default(),
            TransmitMode::Standard,
            &venue_interfaces(),
            &ArtNetOptions::default(),
        );
        controller.write_universe(0, &[1, 0, 0], true);
        assert_eq!(
            destinations(controller.sink())[0].to_string(),
            "10.0.0.10:6454"
        );
    }

    /// O override do CLI (`--artnet-interface`) vence a Line do projeto.
    #[test]
    fn artnet_cli_interface_overrides_line() {
        let workspace =
            workspace_with_patch(r#"<Output Plugin="ArtNet" Name="rig" UID="" Line="1"/>"#);
        let interfaces = venue_interfaces();
        // Line=1 = loopback (lista lexical: 10.0.0.2, 127.0.0.1).
        let (_, _, selected) = configure_artnet(
            &workspace,
            RecordingSink::default(),
            TransmitMode::Full,
            &interfaces,
            &ArtNetOptions::default(),
        );
        assert_eq!(selected.interface.ip.to_string(), "127.0.0.1");

        let (_, _, selected) = configure_artnet(
            &workspace,
            RecordingSink::default(),
            TransmitMode::Full,
            &interfaces,
            &ArtNetOptions {
                interface_ip: Some("10.0.0.2".parse().unwrap()),
            },
        );
        assert_eq!(selected.interface.ip.to_string(), "10.0.0.2");
    }

    /// Aviso quando a Line escolhe uma interface sem saída de rede (loopback).
    #[test]
    fn artnet_warns_when_line_picks_loopback() {
        let workspace =
            workspace_with_patch(r#"<Output Plugin="ArtNet" Name="rig" UID="" Line="1"/>"#);
        let (_, _, selected) = configure_artnet(
            &workspace,
            RecordingSink::default(),
            TransmitMode::Full,
            &venue_interfaces(),
            &ArtNetOptions::default(),
        );
        assert!(
            selected
                .warnings
                .iter()
                .any(|warning| warning.contains("loopback")),
            "esperava aviso de loopback: {:?}",
            selected.warnings
        );
    }

    /// Sobe o host numa porta efêmera e derruba — o smoke de verdade é o
    /// `serve` com o cliente WebSocket (notes/f14/smoke-serve.mjs).
    #[test]
    fn host_starts_on_ephemeral_port_and_stops() {
        let handle = spawn_host(HostConfig {
            project: PROJECT.into(),
            fixtures_dir: Some("../engine/testdata".into()),
            scripts_dir: Some("../engine/testdata".into()),
            port: 0,
            token: "test".into(),
            operate: false,
            commands_log: None,
            artnet: ArtNetOptions::default(),
        })
        .expect("host");
        assert!(handle.port() > 0);
        handle.stop();
    }

    #[test]
    fn missing_project_is_an_error() {
        let error = spawn_host(HostConfig {
            project: "/definitely/not/here.qxw".into(),
            fixtures_dir: None,
            scripts_dir: None,
            port: 0,
            token: "t".into(),
            operate: false,
            commands_log: None,
            artnet: ArtNetOptions::default(),
        })
        .err()
        .expect("erro esperado");
        assert!(error.contains("não consegui ler"), "{error}");
    }

    /// E3: com o blind ligado nenhum ArtDmx vai para o fio; desligado volta.
    #[test]
    fn blind_freezes_artdmx() {
        let workspace = workspace_with_patch(r#"<Output Plugin="ArtNet" UID="" Line="0"/>"#);
        let mut timer =
            MasterTimer::new(&workspace, &FixtureDefCache::new(), &ScriptCache::default());
        let (mut controller, patched, _selected) = configure_artnet(
            &workspace,
            RecordingSink::default(),
            TransmitMode::Full,
            &venue_interfaces(),
            &ArtNetOptions::default(),
        );
        let changed = vec![true; 4];

        timer.set_blind(true);
        transmit(&timer, &patched, &changed, &mut controller);
        assert!(
            destinations(controller.sink()).is_empty(),
            "blind deveria congelar"
        );

        timer.set_blind(false);
        transmit(&timer, &patched, &changed, &mut controller);
        assert!(
            !destinations(controller.sink()).is_empty(),
            "sem blind transmite"
        );
    }

    /// Issue 13: STORE sobre célula ocupada reescreve a cena vinculada — sem órfã.
    #[test]
    fn programmer_store_over_occupied_cell_replaces_the_scene() {
        let mut workspace = legacy_workspace();
        let mut defs = FixtureDefCache::new();
        let scripts = ScriptCache::default();
        let mut timer = MasterTimer::new(&workspace, &defs, &scripts);

        // Cena alvo vinculada ao slot 3, com um valor antigo.
        let scene = edit::scene_create(&mut workspace, "Alvo");
        edit::scene_set_value(&mut workspace, scene, 0, 1, 10).unwrap();
        edit::console_set_cell(&mut workspace, 0, 3, Some(scene)).unwrap();
        let before = workspace.engine.functions.len();

        let events = apply_edit(
            EditRequest::ProgrammerStore {
                name: "Outro nome".into(),
                values: vec![(0, 1, 250), (0, 2, 30)],
                page: Some(0),
                slot: Some(3),
            },
            &mut workspace,
            &mut timer,
            &mut defs,
            &scripts,
            None,
        );

        // O STORE esvazia o programmer: a UI recebe o estado novo (senão ficava
        // com os valores velhos e um clique seguinte re-gravava o que não existe).
        assert!(events.iter().any(|event| matches!(
            event,
            Event::ProgrammerState { values, origin: None, .. } if values.is_empty()
        )));

        // Sem órfã: a contagem não muda e o slot continua na mesma cena.
        assert_eq!(workspace.engine.functions.len(), before);
        assert_eq!(edit::console_cell_scene(&workspace, 0, 3), Some(scene));
        // Valores substituídos (o antigo canal 1=10 sumiu).
        let element = workspace
            .engine
            .functions
            .iter()
            .find(|function| function.id() == scene)
            .map(|function| function.element.clone())
            .expect("cena");
        let fixture_val = element
            .children_named("FixtureVal")
            .find(|node| node.attr("ID") == Some("0"))
            .expect("FixtureVal");
        assert_eq!(fixture_val.text(), "1,250,2,30");
    }

    /// Atalhos do console persistem no `.qxw` (`<ConsoleShortcuts>`) e voltam
    /// no `console.list`.
    #[test]
    fn console_shortcuts_are_saved_in_the_project() {
        let mut workspace = legacy_workspace();
        let mut defs = FixtureDefCache::new();
        let scripts = ScriptCache::default();
        let mut timer = MasterTimer::new(&workspace, &defs, &scripts);
        let events = apply_edit(
            EditRequest::ConsoleSetShortcuts {
                shortcuts: vec![openlights_protocol::schema::ConsoleShortcutInfo {
                    key: "1".into(),
                    function: 0,
                }],
            },
            &mut workspace,
            &mut timer,
            &mut defs,
            &scripts,
            None,
        );
        let shortcuts = events
            .iter()
            .find_map(|event| match event {
                Event::ConsoleList { shortcuts, .. } => Some(shortcuts.clone()),
                _ => None,
            })
            .expect("console.list");
        assert_eq!(shortcuts.len(), 1);
        assert_eq!(shortcuts[0].key, "1");

        let saved = workspace.save();
        assert!(saved.contains("<ConsoleShortcuts>"));
        assert!(saved.contains("<Shortcut Key=\"1\" Function=\"0\"/>"));
        assert_eq!(Workspace::load(&saved).unwrap().save(), saved); // R1
    }

    /// QA: criar/editar grupo recarrega o `Doc` do timer — selecionar o grupo
    /// pelo `programmer.select` resolve os heads (antes o Doc ficava velho).
    #[test]
    fn group_edits_refresh_the_timer_for_selection() {
        let mut workspace = legacy_workspace();
        let mut defs = FixtureDefCache::new();
        let scripts = ScriptCache::default();
        let mut timer = MasterTimer::new(&workspace, &defs, &scripts);

        apply_edit(
            EditRequest::GroupCreate {
                name: "Selecionável".into(),
                fixtures: vec![0, 1],
            },
            &mut workspace,
            &mut timer,
            &mut defs,
            &scripts,
            None,
        );
        let id = workspace
            .engine
            .fixture_groups
            .iter()
            .find(|element| {
                element
                    .child("Name")
                    .is_some_and(|name| name.text() == "Selecionável")
            })
            .and_then(|element| element.attr("ID"))
            .and_then(|value| value.parse::<u32>().ok())
            .expect("grupo criado");

        timer
            .programmer_select(&[], &[id], false)
            .expect("o grupo deveria existir no Doc do timer");
        assert_eq!(timer.programmer().selection(), &[0, 1]);

        // set_fixtures também atualiza o Doc.
        apply_edit(
            EditRequest::GroupSetFixtures {
                id,
                fixtures: vec![2],
            },
            &mut workspace,
            &mut timer,
            &mut defs,
            &scripts,
            None,
        );
        timer.programmer_clear_selection();
        timer.programmer_select(&[], &[id], false).unwrap();
        assert_eq!(timer.programmer().selection(), &[2]);
    }

    /// SETUP › FIXTURES: cria/edita a definição e o `.qxf` resultante é válido
    /// para o loader do QLC+ (DOCTYPE, ≥1 modo, canais e heads coerentes).
    #[test]
    fn fixture_def_save_creates_a_qlc_compatible_file_and_edits_it() {
        use openlights_protocol::schema::{
            FixtureCapabilityEdit, FixtureChannelEdit, FixtureDefEdit, FixtureModeEdit,
        };
        let dir = std::env::temp_dir().join(format!("openlights-fixtures-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let dir_str = dir.to_str().unwrap().to_string();
        let workspace = Workspace::load(
            "<?xml version=\"1.0\"?>\n<!DOCTYPE Workspace>\n<Workspace xmlns=\"x\"><Engine/></Workspace>",
        )
        .unwrap();
        let mut defs = FixtureDefCache::new();
        let mut timer = MasterTimer::new(&workspace, &defs, &ScriptCache::default());

        let edit = FixtureDefEdit {
            source: None,
            manufacturer: "Open".into(),
            model: "Test Head".into(),
            type_name: "Moving Head".into(),
            channels: vec![
                FixtureChannelEdit {
                    name: "Pan".into(),
                    preset: Some("PositionPan".into()),
                    default: None,
                    group: None,
                    colour: None,
                    byte: None,
                    capabilities: vec![],
                    channel_type: None,
                    modifiers: vec![],
                },
                FixtureChannelEdit {
                    name: "Tilt".into(),
                    preset: Some("PositionTilt".into()),
                    default: None,
                    group: None,
                    colour: None,
                    byte: None,
                    capabilities: vec![],
                    channel_type: None,
                    modifiers: vec![],
                },
                FixtureChannelEdit {
                    name: "Dimmer".into(),
                    preset: Some("IntensityDimmer".into()),
                    default: Some(255),
                    group: None,
                    colour: None,
                    byte: None,
                    capabilities: vec![],
                    channel_type: None,
                    modifiers: vec![],
                },
                FixtureChannelEdit {
                    name: "Shutter".into(),
                    preset: None,
                    default: None,
                    group: Some("Shutter".into()),
                    colour: None,
                    byte: Some(0),
                    capabilities: vec![
                        FixtureCapabilityEdit {
                            name: "Open".into(),
                            preset: Some("ShutterOpen".into()),
                            min: 0,
                            max: 10,
                        },
                        FixtureCapabilityEdit {
                            name: "Strobe".into(),
                            preset: Some("StrobeSlowToFast".into()),
                            min: 11,
                            max: 255,
                        },
                    ],
                    channel_type: None,
                    modifiers: vec![],
                },
            ],
            modes: vec![
                FixtureModeEdit {
                    name: "3ch".into(),
                    channels: vec!["Pan".into(), "Tilt".into(), "Dimmer".into()],
                    heads: vec![vec![0, 1, 2]],
                    pan_max: Some(540.0),
                    tilt_max: Some(270.0),
                },
                FixtureModeEdit {
                    name: "4ch".into(),
                    channels: vec!["Pan".into(), "Tilt".into(), "Dimmer".into(), "Shutter".into()],
                    heads: vec![vec![0, 1, 2, 3]],
                    pan_max: Some(540.0),
                    tilt_max: Some(270.0),
                },
            ],
        };
        let events = fixture_def_save(
            &mut defs,
            &workspace,
            &mut timer,
            &ScriptCache::default(),
            Some(&dir_str),
            &edit,
        );
        assert!(
            !events.iter().any(|event| matches!(event, Event::Error { .. })),
            "{events:?}"
        );
        let path = dir.join("Open - Test Head.qxf");
        let content = std::fs::read_to_string(&path).unwrap();
        assert!(content.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>"));
        assert!(content.contains("<!DOCTYPE FixtureDefinition>"));
        assert!(content.contains("<Creator>"));
        assert!(content.contains("<Manufacturer>Open</Manufacturer>"));
        assert!(content.contains("<Channel Name=\"Pan\" Preset=\"PositionPan\"/>"));
        assert!(content.contains("<Channel Name=\"Shutter\">"));
        assert!(content.contains("<Group Byte=\"0\">Shutter</Group>"));
        assert!(content.contains("<Capability Min=\"11\" Max=\"255\" Preset=\"StrobeSlowToFast\">Strobe</Capability>"));
        assert!(content.contains("<Mode Name=\"4ch\">"));
        let compact: String = content.split_whitespace().collect();
        assert!(compact.contains("<Head><Channel>0</Channel><Channel>1</Channel><Channel>2</Channel><Channel>3</Channel></Head>"));
        assert!(content.contains("<Focus Type=\"Fixed\" PanMax=\"540\" TiltMax=\"270\"/>"));

        // O nosso loader (porte do fork) abre o arquivo com 2 modos.
        let loaded = FixtureDef::load(&content).unwrap();
        assert_eq!(loaded.manufacturer, "Open");
        assert_eq!(loaded.model, "Test Head");
        assert_eq!(loaded.modes.len(), 2);
        assert_eq!(loaded.channels.len(), 4);
        // O diretório recarregado encontra a definição (com o source).
        let reloaded = load_defs(Some(&dir_str));
        let source = reloaded
            .get(&("Open".to_string(), "Test Head".to_string()))
            .unwrap();
        assert_eq!(source.source.as_deref(), Some("Open - Test Head.qxf"));

        // Editar: novo DTO a partir da definição carregada, sem `source` do DTO
        // antigo (o host acha pelo par) e com o modelo alterado.
        let mut edited = fixture_def_edit(source);
        edited.model = "Test Head 2".into();
        let events = fixture_def_save(
            &mut defs,
            &workspace,
            &mut timer,
            &ScriptCache::default(),
            Some(&dir_str),
            &edited,
        );
        assert!(!events.iter().any(|event| matches!(event, Event::Error { .. })));
        // Sobrescreve o mesmo arquivo (source preservado), não cria duplicata.
        let content = std::fs::read_to_string(&path).unwrap();
        assert!(content.contains("<Model>Test Head 2</Model>"));
        assert_eq!(
            std::fs::read_dir(&dir).unwrap().count(),
            1,
            "não deveria criar um segundo .qxf"
        );

        // Apagar com fixture patchada é recusado.
        let patched = Workspace::load(
            "<?xml version=\"1.0\"?>\n<!DOCTYPE Workspace>\n<Workspace xmlns=\"x\"><Engine>\
<Fixture><Manufacturer>Open</Manufacturer><Model>Test Head 2</Model><Mode>4ch</Mode><ID>0</ID><Name>H</Name><Universe>0</Universe><Address>0</Address><Channels>4</Channels></Fixture>\
</Engine></Workspace>",
        )
        .unwrap();
        let events = fixture_def_delete(
            &mut defs,
            &patched,
            &mut timer,
            &ScriptCache::default(),
            Some(&dir_str),
            "Open",
            "Test Head 2",
        );
        assert!(events.iter().any(|event| matches!(event, Event::Error { .. })));

        // Sem fixture patchada, apaga o arquivo e recarrega o catálogo.
        let events = fixture_def_delete(
            &mut defs,
            &workspace,
            &mut timer,
            &ScriptCache::default(),
            Some(&dir_str),
            "Open",
            "Test Head 2",
        );
        assert!(!events.iter().any(|event| matches!(event, Event::Error { .. })), "{events:?}");
        assert!(!path.exists(), "o .qxf deveria ter sido apagado");
        assert!(defs.is_empty(), "o catálogo deveria estar vazio");

        // Validação: definição sem modo é recusada.
        let mut invalid = edited.clone();
        invalid.modes.clear();
        let events = fixture_def_save(
            &mut defs,
            &workspace,
            &mut timer,
            &ScriptCache::default(),
            Some(&dir_str),
            &invalid,
        );
        assert!(events.iter().any(|event| matches!(event, Event::Error { .. })));

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// M4: captura de preset por grupo (nativo para Position; extensão para Focus).
    #[test]
    fn palette_capture_uses_native_and_attribute_values() {
        use openlights_engine::edit;
        let def = "<?xml version=\"1.0\"?>\n<!DOCTYPE FixtureDefinition>\n<FixtureDefinition xmlns=\"x\">\
<Manufacturer>Test</Manufacturer><Model>Head</Model><Type>Moving Head</Type>\
<Channel Name=\"Pan\" Preset=\"PositionPan\"/>\
<Channel Name=\"Pan Fine\" Preset=\"PositionPanFine\"/>\
<Channel Name=\"Tilt\" Preset=\"PositionTilt\"/>\
<Channel Name=\"Focus\" Preset=\"BeamFocusNearFar\"/>\
<Mode Name=\"4ch\"><Channel Number=\"0\">Pan</Channel><Channel Number=\"1\">Pan Fine</Channel><Channel Number=\"2\">Tilt</Channel><Channel Number=\"3\">Focus</Channel>\
<Head><Channel>0</Channel><Channel>1</Channel><Channel>2</Channel><Channel>3</Channel></Head>\
<Physical><Focus Type=\"Fixed\" PanMax=\"360\" TiltMax=\"270\"/></Physical></Mode>\
</FixtureDefinition>";
        let xml = "<?xml version=\"1.0\"?>\n<!DOCTYPE Workspace>\n<Workspace xmlns=\"x\"><Engine>\
<InputOutputMap><Universe Name=\"U1\" ID=\"0\"/></InputOutputMap>\
<Fixture><Manufacturer>Test</Manufacturer><Model>Head</Model><Mode>4ch</Mode><ID>0</ID><Name>H</Name><Universe>0</Universe><Address>0</Address><Channels>4</Channels></Fixture>\
</Engine></Workspace>";
        let mut workspace = Workspace::load(xml).unwrap();
        let mut defs = FixtureDefCache::new();
        defs.insert(
            ("Test".into(), "Head".into()),
            FixtureDef::load(def).unwrap(),
        );
        let mut timer = MasterTimer::new(&workspace, &defs, &ScriptCache::default());
        timer.programmer_select(&[0], &[], false).unwrap();
        // Pan 180° de 360°, Tilt 90° de 270°, Focus 128 (~50 %).
        for (channel, value) in [(0, 127), (1, 255), (2, 85), (3, 128)] {
            timer.programmer_set_value(0, channel, value).unwrap();
        }

        let events = palette_capture(&mut workspace, &mut timer, "Position", "Posição 1");
        assert!(events.iter().any(|event| matches!(event, Event::PalettesList { .. })));
        let position = workspace
            .engine
            .palettes
            .iter()
            .find(|element| element.attr("Name") == Some("Posição 1"))
            .expect("paleta Position");
        assert_eq!(position.attr("Type"), Some("PanTilt"));
        assert_eq!(position.attr("Value"), Some("180,90"));

        palette_capture(&mut workspace, &mut timer, "Focus", "Foco 1");
        let focus = workspace
            .engine
            .palettes
            .iter()
            .find(|element| element.attr("Name") == Some("Foco 1"))
            .expect("paleta Focus");
        assert_eq!(focus.attr("Type"), Some("Focus"));
        let block = focus.child("AttributeValues").expect("AttributeValues");
        let attribute = block.children_named("Attribute").next().expect("Attribute");
        assert_eq!(attribute.attr("Name"), Some("Focus"));
        assert_eq!(attribute.attr("Value"), Some("50.2"));

        // Aplicar a paleta capturada resolve o atributo (Focus 128).
        let values =
            openlights_engine::palette::Palette::from_element(focus)
                .unwrap()
                .values_from_fixtures(&timer.doc, &[0]);
        assert!(values.iter().any(|value| value.channel == 3 && value.value == 128));

        // Round-trip do bloco.
        let saved = workspace.save();
        assert!(saved.contains("<AttributeValues>"));
        assert_eq!(Workspace::load(&saved).unwrap().save(), saved);
        let _ = edit::palette_delete(&mut workspace, 9999); // no-op silencioso
    }

    /// Issue 13: STORE em célula vazia cria a cena e vincula.
    #[test]
    fn programmer_store_on_empty_cell_creates_and_binds() {
        let mut workspace = legacy_workspace();
        let mut defs = FixtureDefCache::new();
        let scripts = ScriptCache::default();
        let mut timer = MasterTimer::new(&workspace, &defs, &scripts);
        let before = workspace.engine.functions.len();

        apply_edit(
            EditRequest::ProgrammerStore {
                name: "Nova".into(),
                values: vec![(0, 1, 200)],
                page: Some(0),
                slot: Some(2),
            },
            &mut workspace,
            &mut timer,
            &mut defs,
            &scripts,
            None,
        );

        assert_eq!(workspace.engine.functions.len(), before + 1);
        assert!(edit::console_cell_scene(&workspace, 0, 2).is_some());
    }

    /// Issue 13: UPDATE grava só os canais alterados e mantém a cena carregada.
    #[test]
    fn programmer_update_writes_changed_values_and_keeps_origin() {
        let mut workspace = legacy_workspace();
        let mut defs = FixtureDefCache::new();
        let scripts = ScriptCache::default();
        let mut timer = MasterTimer::new(&workspace, &defs, &scripts);

        let scene = edit::scene_create(&mut workspace, "Alvo");
        edit::scene_set_value(&mut workspace, scene, 0, 1, 10).unwrap();
        edit::scene_set_value(&mut workspace, scene, 0, 2, 20).unwrap();
        timer.reload_scene(&function_element(&workspace, scene));

        timer.programmer_load_scene(scene).unwrap();
        timer.programmer_set_value(0, 1, 250).unwrap();

        let events = apply_edit(
            EditRequest::ProgrammerUpdate {
                scene,
                values: vec![(0, 1, 250)],
            },
            &mut workspace,
            &mut timer,
            &mut defs,
            &scripts,
            None,
        );

        // O canal 2 da cena ficou intacto; o 1 virou 250.
        let element = function_element(&workspace, scene);
        let fixture_val = element
            .children_named("FixtureVal")
            .find(|node| node.attr("ID") == Some("0"))
            .expect("FixtureVal");
        assert_eq!(fixture_val.text(), "1,250,2,20");

        // Programmer esvaziou; a cena segue carregada com a base nova.
        assert!(timer.programmer_values().is_empty());
        assert_eq!(timer.programmer().origin(), Some(scene));
        assert!(timer.programmer_update().is_err());
        // A UI recebe o estado do programmer e o da cena editada.
        assert!(events.iter().any(|event| matches!(
            event,
            Event::ProgrammerState { values, origin: Some(id), .. } if values.is_empty() && *id == scene
        )));
        assert!(
            events
                .iter()
                .any(|event| matches!(event, Event::SceneState { id, .. } if *id == scene))
        );
    }

    /// Issue 14: o gerador cria grupos por nome, as 4 cenas e vincula na página.
    #[test]
    fn console_generate_groups_scenes_and_cells() {
        let xml = "<?xml version=\"1.0\"?>\n<!DOCTYPE Workspace>\n<Workspace xmlns=\"x\"><Engine>\
<InputOutputMap><Universe Name=\"U1\" ID=\"0\"/></InputOutputMap>\
<Fixture><Manufacturer>Generic</Manufacturer><Model>MiniLED</Model><Mode>6ch</Mode><ID>0</ID><Name>Frente 1</Name><Universe>0</Universe><Address>0</Address><Channels>6</Channels></Fixture>\
<Fixture><Manufacturer>Generic</Manufacturer><Model>MiniLED</Model><Mode>6ch</Mode><ID>1</ID><Name>Aéreo 1</Name><Universe>0</Universe><Address>6</Address><Channels>6</Channels></Fixture>\
<Fixture><Manufacturer>Generic</Manufacturer><Model>MiniLED</Model><Mode>6ch</Mode><ID>2</ID><Name>Piso Par</Name><Universe>0</Universe><Address>12</Address><Channels>6</Channels></Fixture>\
<Fixture><Manufacturer>Generic</Manufacturer><Model>MiniLED</Model><Mode>6ch</Mode><ID>3</ID><Name>MiniLED 4</Name><Universe>0</Universe><Address>18</Address><Channels>6</Channels></Fixture>\
</Engine></Workspace>";
        let mut workspace = Workspace::load(xml).unwrap();
        let mut defs = FixtureDefCache::new();
        defs.insert(
            ("Generic".into(), "MiniLED".into()),
            FixtureDef::load(include_str!("../../engine/testdata/Generic-MiniLED.qxf")).unwrap(),
        );
        let scripts = ScriptCache::default();
        let mut timer = MasterTimer::new(&workspace, &defs, &scripts);

        let events = apply_edit(
            EditRequest::ConsoleGenerate,
            &mut workspace,
            &mut timer,
            &mut defs,
            &scripts,
            None,
        );

        // Grupos por nome (o sem palavra-chave cai em Palco).
        let groups: Vec<(String, Vec<u32>)> = workspace
            .engine
            .fixture_groups
            .iter()
            .map(|element| {
                let group = openlights_engine::doc::fixture_group_from_element(element);
                (
                    group.name,
                    group.heads.iter().map(|head| head.fixture).collect(),
                )
            })
            .collect();
        assert_eq!(
            groups,
            vec![
                ("Palco".to_string(), vec![3]),
                ("Frente".to_string(), vec![0]),
                ("Aéreo".to_string(), vec![1]),
                ("Piso".to_string(), vec![2]),
            ]
        );

        // As 4 cenas, com os valores (dimmer 255 + cor) e o strobo nos canais.
        let scene_ids: Vec<u32> = workspace
            .engine
            .functions
            .iter()
            .map(|function| function.id())
            .collect();
        assert_eq!(scene_ids.len(), 4);
        let function_by_name = |name: &str| {
            workspace
                .engine
                .functions
                .iter()
                .find(|function| function.element.attr("Name") == Some(name))
                .map(|function| function.element.clone())
                .unwrap()
        };
        let warm = function_by_name("Branco Quente");
        let fixture_val = warm
            .children_named("FixtureVal")
            .find(|node| node.attr("ID") == Some("0"))
            .expect("FixtureVal");
        assert_eq!(fixture_val.text(), "0,255,2,255,3,233,4,196"); // dimmer + Branco Quente
        let strobo = function_by_name("Strobo Rápido");
        let fixture_val = strobo
            .children_named("FixtureVal")
            .find(|node| node.attr("ID") == Some("0"))
            .expect("FixtureVal");
        assert_eq!(fixture_val.text(), "0,255,1,255"); // dimmer + strobe

        // Página 0: as cenas novas nos primeiros slots, na ordem.
        for (slot, scene) in scene_ids.iter().enumerate() {
            assert_eq!(
                edit::console_cell_function(&workspace, 0, slot as u32),
                Some(*scene)
            );
        }

        // Eventos para a UI.
        assert!(
            events
                .iter()
                .any(|event| matches!(event, Event::FunctionsList { .. }))
        );
        assert!(
            events
                .iter()
                .any(|event| matches!(event, Event::ConsoleList { .. }))
        );
        assert!(
            events
                .iter()
                .any(|event| matches!(event, Event::GroupsList { .. }))
        );
    }

    /// Sem fixtures patchadas o gerador responde erro.
    /// Issue 41: `fixture.add {group}` vincula no mesmo EditRequest — o grupo
    /// contém exatamente as fixtures criadas (sem previsão de id no cliente).
    #[test]
    fn fixture_add_binds_the_created_ids_to_the_group() {
        let mut workspace = Workspace::load(
            "<?xml version=\"1.0\"?>\n<!DOCTYPE Workspace>\n<Workspace xmlns=\"x\"><Engine><InputOutputMap><Universe Name=\"Universe 1\" ID=\"0\"/></InputOutputMap></Engine></Workspace>",
        )
        .unwrap();
        let mut defs = FixtureDefCache::new();
        defs.insert(
            ("Generic".into(), "MiniLED".into()),
            FixtureDef::load(include_str!("../../engine/testdata/Generic-MiniLED.qxf")).unwrap(),
        );
        let scripts = ScriptCache::default();
        let mut timer = MasterTimer::new(&workspace, &defs, &scripts);
        let group = edit::group_create(&mut workspace, "Palco");

        for index in 0..3 {
            let events = apply_edit(
                EditRequest::FixtureAdd {
                    manufacturer: "Generic".into(),
                    model: "MiniLED".into(),
                    mode: "6ch".into(),
                    universe: 0,
                    address: index * 6,
                    name: format!("Par 0{index}"),
                    group: Some(group),
                },
                &mut workspace,
                &mut timer,
                &mut defs,
                &scripts,
                None,
            );
            // O grupo atualizado vai para a UI junto do fixtures.list.
            assert!(
                events
                    .iter()
                    .any(|event| matches!(event, Event::GroupsList { .. }))
            );
        }

        let typed = openlights_engine::doc::fixture_group_from_element(
            workspace
                .engine
                .fixture_groups
                .iter()
                .find(|element| {
                    element.attr("ID").and_then(|v| v.parse::<u32>().ok()) == Some(group)
                })
                .expect("grupo"),
        );
        let members: Vec<u32> = typed.heads.iter().map(|head| head.fixture).collect();
        // Sem fixtures antes: ids 0, 1, 2 — exatamente as criadas, sem previsão.
        assert_eq!(members, vec![0, 1, 2]);
    }

    /// Issue 43: criar/remover universo reemite `patch.list` com o estado novo.
    #[test]
    fn universe_lifecycle_reemits_patch_list() {
        let mut workspace = legacy_workspace();
        let mut defs = FixtureDefCache::new();
        let scripts = ScriptCache::default();
        let mut timer = MasterTimer::new(&workspace, &defs, &scripts);
        let before = workspace
            .engine
            .input_output_map
            .as_ref()
            .unwrap()
            .children_named("Universe")
            .count();

        let added = apply_edit(
            EditRequest::PatchAddUniverse,
            &mut workspace,
            &mut timer,
            &mut defs,
            &scripts,
            None,
        );
        let event = added.iter().find_map(|event| match event {
            Event::PatchList { universes } => Some(universes.len()),
            _ => None,
        });
        assert_eq!(event, Some(before + 1));

        let removed = apply_edit(
            EditRequest::PatchRemoveUniverse {
                universe: before as u32,
            },
            &mut workspace,
            &mut timer,
            &mut defs,
            &scripts,
            None,
        );
        let event = removed.iter().find_map(|event| match event {
            Event::PatchList { universes } => Some(universes.len()),
            _ => None,
        });
        assert_eq!(event, Some(before));
    }

    #[test]
    fn console_generate_without_fixtures_is_an_error() {        let mut workspace = Workspace::load(
            "<?xml version=\"1.0\"?>\n<!DOCTYPE Workspace>\n<Workspace xmlns=\"x\"><Engine/></Workspace>",
        )
        .unwrap();
        let mut defs = FixtureDefCache::new();
        let scripts = ScriptCache::default();
        let mut timer = MasterTimer::new(&workspace, &defs, &scripts);
        let events = apply_edit(
            EditRequest::ConsoleGenerate,
            &mut workspace,
            &mut timer,
            &mut defs,
            &scripts,
            None,
        );
        assert!(
            events
                .iter()
                .any(|event| matches!(event, Event::Error { .. }))
        );
    }

    /// Issue 17: importa um `.qxf` para o diretório de definições e recarrega.
    #[test]
    fn fixture_def_import_writes_and_reloads() {
        let mut workspace = legacy_workspace();
        let mut defs = FixtureDefCache::new();
        let scripts = ScriptCache::default();
        let mut timer = MasterTimer::new(&workspace, &defs, &scripts);

        // Diretório próprio do teste (paralelo entre testes não colide).
        let dir = std::env::temp_dir().join(format!("openlights-import-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let dir_string = dir.to_string_lossy().to_string();
        let content = include_str!("../../engine/testdata/Generic-MiniLED.qxf");

        let events = apply_edit(
            EditRequest::FixtureDefImport {
                // Só o basename do que veio vale (sem diretórios).
                filename: "../qualquer/MiniLED.qxf".into(),
                content: content.into(),
            },
            &mut workspace,
            &mut timer,
            &mut defs,
            &scripts,
            Some(&dir_string),
        );

        assert!(dir.join("MiniLED.qxf").exists());
        assert!(defs.contains_key(&("Generic".to_string(), "MiniLED".to_string())));
        assert!(
            events
                .iter()
                .any(|event| matches!(event, Event::FixtureDefsList { .. }))
        );
        assert!(
            events
                .iter()
                .any(|event| matches!(event, Event::FixturesList { .. }))
        );

        // Conteúdo inválido e falta de diretório são erros.
        let events = apply_edit(
            EditRequest::FixtureDefImport {
                filename: "x.qxf".into(),
                content: "não é uma def".into(),
            },
            &mut workspace,
            &mut timer,
            &mut defs,
            &scripts,
            Some(&dir_string),
        );
        assert!(
            events
                .iter()
                .any(|event| matches!(event, Event::Error { .. }))
        );
        let events = apply_edit(
            EditRequest::FixtureDefImport {
                filename: "x.qxf".into(),
                content: content.into(),
            },
            &mut workspace,
            &mut timer,
            &mut defs,
            &scripts,
            None,
        );
        assert!(
            events
                .iter()
                .any(|event| matches!(event, Event::Error { .. }))
        );

        let _ = std::fs::remove_dir_all(&dir);
    }
}
