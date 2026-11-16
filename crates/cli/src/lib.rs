//! Host do engine: `MasterTimer` a 50 Hz + protocolo WebSocket + saída Art-Net
//! do patch, num processo só. O `serve` do CLI e o app Tauri (F1.6) usam isto.
//!
//! O `MasterTimer` (com as VMs Lua do RGBMatrix) **não é `Send`** — ele é
//! construído dentro da thread do engine; o chamador só recebe a porta e o
//! controle de parada.

use std::net::Ipv4Addr;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use openlights_artnet::{LineController, TransmitMode, UdpSink};
use openlights_engine::clock::{RealClock, TickSource};
use openlights_engine::doc::FixtureDefCache;
use openlights_engine::fixture_def::FixtureDef;
use openlights_engine::mastertimer::{MasterTimer, Mode};
use openlights_engine::rgbmatrix::ScriptCache;
use openlights_engine::workspace::Workspace;
use openlights_protocol::{
    CommandLog, DispatchContext, Event, ProjectRequest, ProtocolServer, apply_command_ctx,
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
    let defs = load_defs(config.fixtures_dir.as_deref());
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
        &defs,
        &scripts,
        workspace,
        timer,
        context,
        &server,
        &mut command_log,
        &stop,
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
        ..Default::default()
    };
    Ok((workspace, timer, context))
}

#[allow(clippy::too_many_arguments)]
fn run_loop(
    project: &mut String,
    defs: &FixtureDefCache,
    scripts: &ScriptCache,
    mut workspace: Workspace,
    mut timer: MasterTimer,
    mut context: DispatchContext,
    server: &ProtocolServer,
    command_log: &mut CommandLog,
    stop: &AtomicBool,
) {
    // Saída Art-Net do patch (o app/venue precisa; o harness captura no 6454).
    let socket = match std::net::UdpSocket::bind("0.0.0.0:0") {
        Ok(socket) => socket,
        Err(error) => {
            eprintln!("não consegui abrir o socket UDP: {error}");
            return;
        }
    };
    let (mut controller, patched) = configure_artnet(&workspace, socket, TransmitMode::Full);
    controller.open();
    eprintln!("outputs Art-Net: {:?}", patched);

    let mut clock = RealClock::new();
    let mut tick_index: u64 = 0;
    while !stop.load(Ordering::SeqCst) {
        // Comandos aplicados na borda do tick (spec 06 §2).
        while let Some(command) = server.try_next_command() {
            command_log.record(tick_index, &command);
            let mut events = apply_command_ctx(&command, &mut timer, &mut context, tick_index);
            events.extend(run_project_request(
                context.request.take(),
                &mut workspace,
                &mut timer,
                defs,
                scripts,
                project,
            ));
            server.broadcast(&events);
        }
        let tick = clock.next_tick();
        let changed = timer.tick(tick.frame_dt_ms.round() as u32);
        tick_index += 1;
        // DMX no fio (o patch do .qxw manda no universo).
        for &universe in &patched {
            let changed = changed.get(universe as usize).copied().unwrap_or(false);
            let output = timer.output_for(universe as usize);
            controller.write_universe(universe, output, changed);
        }
        controller.tick();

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
    }
}

/// Pedidos de projeto precisam de filesystem (o despachante não tem I/O).
fn run_project_request(
    request: Option<ProjectRequest>,
    workspace: &mut Workspace,
    timer: &mut MasterTimer,
    defs: &FixtureDefCache,
    scripts: &ScriptCache,
    project: &mut String,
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
        None => Vec::new(),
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
            Some(def) => {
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

/// Patch Art-Net do `.qxw` → controller: `PluginParameters.outputIP` (ou o
/// `Name` quando é um IP) vira destino fixo; `outputUni`/`transmitMode` vêm do
/// arquivo (fallback: o modo do CLI). Autoconfig por ArtPoll fica fora do v1.
pub fn configure_artnet<S: UdpSink>(
    workspace: &Workspace,
    sink: S,
    mode: TransmitMode,
) -> (LineController<S>, Vec<u32>) {
    let mut controller = LineController::new(
        sink,
        "0.0.0.0".parse().expect("ip fixo"),
        "255.255.255.255:6454".parse().expect("socket fixo"),
        false,
    );
    let mut patched = Vec::new();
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
            let output_ip: Option<Ipv4Addr> = params
                .and_then(|params| params.attr("outputIP"))
                .and_then(|ip| ip.parse().ok())
                .or_else(|| {
                    output
                        .attr("Name")
                        .and_then(|name| name.parse::<Ipv4Addr>().ok())
                });
            let artnet_universe = params
                .and_then(|params| params.attr("outputUni"))
                .and_then(|value| value.parse().ok())
                .unwrap_or(id as u16);
            let universe_mode = params
                .and_then(|params| params.attr("transmitMode"))
                .and_then(TransmitMode::from_name)
                .unwrap_or(mode);
            controller.add_output(id, artnet_universe, universe_mode, output_ip);
            patched.push(id);
        }
    }
    (controller, patched)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PROJECT: &str = "../engine/testdata/Legacy.qxw";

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
        })
        .err()
        .expect("erro esperado");
        assert!(error.contains("não consegui ler"), "{error}");
    }
}
