//! Runner headless do Open Lights: soak do relógio, verificação de projeto e o
//! `run` do harness (carrega o `.qxw`, roda N ticks e captura ArtDmx no formato
//! da PoC do oráculo).

use std::fs::File;
use std::io::{BufWriter, Write};
use std::net::SocketAddr;
use std::process::ExitCode;
use std::time::Instant;

use openlights_artnet::{LineController, TransmitMode, UdpSink};
use openlights_engine::clock::{RealClock, TickSource};
use openlights_engine::doc::{Doc, FixtureDefCache};
use openlights_engine::fixture_def::FixtureDef;
use openlights_engine::mastertimer::MasterTimer;
use openlights_engine::scene::Scene;
use openlights_engine::workspace::Workspace;
use openlights_protocol::{CommandLog, ProtocolServer, apply_command};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("soak") => soak(&args[1..]),
        Some("check") => check(&args[1..]),
        Some("run") => run(&args[1..]),
        Some("serve") => serve(&args[1..]),
        _ => {
            eprintln!("uso: openlights <soak|check|run|serve> [opções]");
            eprintln!("  soak  [--ticks N] [--capture arquivo.csv]   mede o relógio de 50 Hz");
            eprintln!("  check --project arquivo.qxw                 carrega e resume um projeto");
            eprintln!("  run   --project arquivo.qxw [--fixtures dir] [--ticks N] [--mode Full] [--capture arquivo.csv]");
            eprintln!("  serve --project arquivo.qxw [--fixtures dir] [--port N] [--token T] [--commands commands.jsonl]");
            ExitCode::from(2)
        }
    }
}

fn flag(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|arg| arg == name)
        .and_then(|index| args.get(index + 1))
        .cloned()
}

fn soak(args: &[String]) -> ExitCode {
    let ticks: usize = flag(args, "--ticks")
        .and_then(|value| value.parse().ok())
        .unwrap_or(3000);
    if ticks == 0 {
        eprintln!("soak: --ticks precisa ser > 0");
        return ExitCode::from(2);
    }
    let capture = flag(args, "--capture");

    let mut clock = RealClock::new();
    let start = Instant::now();
    let mut dts = Vec::with_capacity(ticks);
    for _ in 0..ticks {
        dts.push(clock.next_tick().frame_dt_ms);
    }
    let elapsed = start.elapsed().as_secs_f64();

    let mut sorted = dts.clone();
    sorted.sort_by(f64::total_cmp);
    println!("ticks: {ticks} · duração: {elapsed:.2} s · taxa média: {:.2} Hz", ticks as f64 / elapsed);
    println!(
        "dt ms — min {:.1} · p50 {:.1} · p95 {:.1} · p99 {:.1} · max {:.1}",
        sorted[0],
        percentile(&sorted, 0.50),
        percentile(&sorted, 0.95),
        percentile(&sorted, 0.99),
        sorted[sorted.len() - 1],
    );

    if let Some(path) = capture {
        match write_capture(&path, &dts) {
            Ok(()) => println!("captura: {path}"),
            Err(error) => {
                eprintln!("erro ao gravar captura: {error}");
                return ExitCode::FAILURE;
            }
        }
    }
    ExitCode::SUCCESS
}

fn write_capture(path: &str, dts: &[f64]) -> std::io::Result<()> {
    let mut writer = BufWriter::new(File::create(path)?);
    writeln!(writer, "index,frame_dt_ms")?;
    for (index, dt) in dts.iter().enumerate() {
        writeln!(writer, "{},{}", index + 1, dt)?;
    }
    writer.flush()
}

fn check(args: &[String]) -> ExitCode {
    let Some(path) = flag(args, "--project") else {
        eprintln!("check: falta --project arquivo.qxw");
        return ExitCode::from(2);
    };
    let source = match std::fs::read_to_string(&path) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("não consegui ler {path}: {error}");
            return ExitCode::FAILURE;
        }
    };
    match Workspace::load(&source) {
        Ok(workspace) => {
            let universes = workspace
                .engine
                .input_output_map
                .as_ref()
                .map(|map| map.children_named("Universe").count())
                .unwrap_or(0);
            println!("{path}: ok");
            println!(
                "  fixtures: {} · funções: {} · universos: {}",
                workspace.engine.fixtures.len(),
                workspace.engine.functions.len(),
                universes,
            );
            println!(
                "  VC: {} · SimpleDesk: {} · Monitor: {}",
                presence(workspace.virtual_console.is_some()),
                presence(workspace.simple_desk.is_some()),
                presence(workspace.engine.monitor.is_some()),
            );
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{path}: inválido — {error}");
            ExitCode::FAILURE
        }
    }
}

fn presence(value: bool) -> &'static str {
    if value { "sim" } else { "não" }
}

fn percentile(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let index = (((sorted.len() - 1) as f64) * p).round() as usize;
    sorted[index]
}

/// `run` do harness: mesmo `.qxw` nos dois engines; captura em CSV no formato
/// da PoC (`idx,host_ns,universe,seq,len,data_hex`) a partir dos pacotes ArtDmx.
fn run(args: &[String]) -> ExitCode {
    let Some(project) = flag(args, "--project") else {
        eprintln!("run: falta --project arquivo.qxw");
        return ExitCode::from(2);
    };
    let fixtures_dir = flag(args, "--fixtures");
    let ticks: usize = flag(args, "--ticks")
        .and_then(|value| value.parse().ok())
        .unwrap_or(300);
    let capture = flag(args, "--capture");
    let mode = flag(args, "--mode")
        .as_deref()
        .and_then(TransmitMode::from_name)
        .unwrap_or(TransmitMode::Full);

    let source = match std::fs::read_to_string(&project) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("não consegui ler {project}: {error}");
            return ExitCode::FAILURE;
        }
    };
    let workspace = match Workspace::load(&source) {
        Ok(workspace) => workspace,
        Err(error) => {
            eprintln!("{project}: inválido — {error}");
            return ExitCode::FAILURE;
        }
    };
    let defs = load_defs(fixtures_dir.as_deref());
    let mut doc = Doc::from_workspace(&workspace, &defs);
    eprintln!(
        "{project}: {} fixtures · {} universos",
        doc.fixtures().len(),
        doc.universes().len()
    );

    // Autostart de cena (o `<Engine Autostart>` do fork; só cenas no v1).
    if let Some(id) = workspace.engine.autostart {
        let function = workspace.engine.functions.iter().find(|f| f.id() == id);
        match function {
            Some(function) if function.element.attr("Type") == Some("Scene") => {
                if let Some(mut scene) = Scene::from_element(&function.element) {
                    scene.write(&mut doc);
                    eprintln!(
                        "autostart: cena \"{}\" ({} valores)",
                        scene.name,
                        scene.values().len()
                    );
                }
            }
            Some(function) => {
                eprintln!("aviso: autostart tipo {:?} fora do v1", function.element.attr("Type"));
            }
            None => eprintln!("aviso: autostart id {id} não encontrado"),
        }
    }

    let patched = patched_universes(&workspace);
    let mut controller = LineController::new(
        CsvSink {
            rows: Vec::new(),
            idx: 0,
            host_ns: 0,
        },
        "127.0.0.1".parse().expect("ip fixo"),
        "127.0.0.1:6454".parse().expect("socket fixo"),
        false,
    );
    for &universe in &patched {
        controller.add_output(universe, universe as u16, mode, None);
    }
    eprintln!("outputs casados: {:?} · modo {}", patched, mode.name());

    // Relógio virtual: 20 ms por frame, como o harness a 50 Hz.
    let universe_count = doc.universes().len();

    // Frame 0: estado inicial antes de qualquer tick de universo — o comparador
    // alinha pela primeira mudança; sem isso o nosso capture começa já em movimento.
    for universe in 0..universe_count {
        controller.write_universe(universe as u32, doc.universes()[universe].output(), true);
    }

    for frame in 0..ticks {
        controller.sink_mut().host_ns = (frame as u64 + 1) * 20_000_000;
        for universe in 0..universe_count {
            let changed = doc.universes_mut()[universe].process_faders(20);
            controller.write_universe(universe as u32, doc.universes()[universe].output(), changed);
        }
        controller.tick();
    }

    if let Some(path) = capture {
        let sink = controller.sink();
        let mut out = String::from("idx,host_ns,universe,seq,len,data_hex\n");
        for row in &sink.rows {
            out.push_str(row);
            out.push('\n');
        }
        match std::fs::write(&path, out) {
            Ok(()) => eprintln!("captura: {path} ({} pacotes)", sink.idx),
            Err(error) => {
                eprintln!("erro ao gravar captura: {error}");
                return ExitCode::FAILURE;
            }
        }
    }
    ExitCode::SUCCESS
}

/// Sink que grava os ArtDmx enviados no CSV da PoC (host_ns = relógio virtual).
struct CsvSink {
    rows: Vec<String>,
    idx: usize,
    host_ns: u64,
}

impl UdpSink for CsvSink {
    fn send_to(&mut self, datagram: &[u8], _destination: SocketAddr) -> std::io::Result<usize> {
        let is_dmx = datagram.len() >= 18
            && &datagram[0..8] == b"Art-Net\0"
            && &datagram[8..10] == &[0x00, 0x50];
        if is_dmx {
            let universe = u16::from_le_bytes([datagram[14], datagram[15]]);
            let sequence = datagram[12];
            let len = u16::from_be_bytes([datagram[16], datagram[17]]) as usize;
            let available = datagram.len() - 18;
            let payload = &datagram[18..18 + len.min(available)];
            let hex: String = payload.iter().map(|byte| format!("{byte:02x}")).collect();
            self.rows.push(format!(
                "{},{},{},{},{},{}",
                self.idx, self.host_ns, universe, sequence, len, hex
            ));
            self.idx += 1;
        }
        Ok(datagram.len())
    }
}

fn load_defs(dir: Option<&str>) -> FixtureDefCache {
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

/// Universos do `.qxw` que têm patch de saída (`<Output>`), com o `ID` do arquivo.
fn patched_universes(workspace: &Workspace) -> Vec<u32> {
    workspace
        .engine
        .input_output_map
        .as_ref()
        .map(|map| {
            map.children_named("Universe")
                .enumerate()
                .filter(|(_, universe)| universe.children_named("Output").next().is_some())
                .map(|(index, universe)| {
                    universe
                        .attr("ID")
                        .and_then(|value| value.parse().ok())
                        .unwrap_or(index as u32)
                })
                .collect()
        })
        .unwrap_or_default()
}

/// `serve`: engine a 50 Hz com o protocolo WebSocket — a UI (F1.4) desenvolve
/// contra isto; o app Tauri (F1.6) reusa o mesmo loop.
fn serve(args: &[String]) -> ExitCode {
    let Some(project) = flag(args, "--project") else {
        eprintln!("serve: falta --project arquivo.qxw");
        return ExitCode::from(2);
    };
    let fixtures_dir = flag(args, "--fixtures");
    let port: u16 = flag(args, "--port")
        .and_then(|value| value.parse().ok())
        .unwrap_or(openlights_protocol::DEFAULT_PORT);
    let token = flag(args, "--token").unwrap_or_else(|| "openlights-dev".to_string());

    let source = match std::fs::read_to_string(&project) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("não consegui ler {project}: {error}");
            return ExitCode::FAILURE;
        }
    };
    let workspace = match Workspace::load(&source) {
        Ok(workspace) => workspace,
        Err(error) => {
            eprintln!("{project}: inválido — {error}");
            return ExitCode::FAILURE;
        }
    };
    let defs = load_defs(fixtures_dir.as_deref());
    let mut timer = MasterTimer::new(&workspace, &defs);

    let server = match ProtocolServer::start(port, token.clone()) {
        Ok(server) => server,
        Err(error) => {
            eprintln!("não consegui abrir a porta {port}: {error}");
            return ExitCode::FAILURE;
        }
    };
    let mut command_log = match flag(args, "--commands") {
        Some(path) => match CommandLog::create(std::path::Path::new(&path)) {
            Ok(log) => log,
            Err(error) => {
                eprintln!("não consegui abrir {path}: {error}");
                return ExitCode::FAILURE;
            }
        },
        None => CommandLog::disabled(),
    };
    eprintln!(
        "{}: servindo em ws://127.0.0.1:{} (token: {})",
        project,
        server.port(),
        token
    );

    let mut clock = RealClock::new();
    let mut tick_index: u64 = 0;
    loop {
        // Comandos aplicados na borda do tick (spec 06 §2).
        while let Some(command) = server.try_next_command() {
            command_log.record(tick_index, &command);
            let events = apply_command(&command, &mut timer, tick_index);
            server.broadcast(&events);
        }
        let tick = clock.next_tick();
        timer.tick(tick.frame_dt_ms.round() as u32);
        tick_index += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentile_bounds() {
        let values = [1.0, 2.0, 3.0, 4.0, 5.0];
        assert_eq!(percentile(&values, 0.0), 1.0);
        assert_eq!(percentile(&values, 1.0), 5.0);
        assert_eq!(percentile(&values, 0.5), 3.0);
        assert_eq!(percentile(&[], 0.5), 0.0);
    }

    #[test]
    fn flag_parsing() {
        let args: Vec<String> = ["--ticks", "10", "--capture", "x.csv"]
            .iter()
            .map(|value| value.to_string())
            .collect();
        assert_eq!(flag(&args, "--ticks"), Some("10".to_string()));
        assert_eq!(flag(&args, "--capture"), Some("x.csv".to_string()));
        assert_eq!(flag(&args, "--missing"), None);
    }
}
