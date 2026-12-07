//! Runner headless do Open Lights: soak do relógio, verificação de projeto e o
//! `run` do harness (carrega o `.qxw`, roda N ticks e captura ArtDmx no formato
//! da PoC do oráculo).

use std::fs::File;
use std::io::{BufWriter, Write};
use std::net::SocketAddr;
use std::process::ExitCode;
use std::time::Instant;

use openlights_artnet::{TransmitMode, UdpSink};
use openlights_cli::{ArtNetOptions, configure_artnet, load_defs_with_library, load_scripts};
use openlights_engine::clock::{RealClock, TickSource};
use openlights_engine::mastertimer::MasterTimer;
use openlights_engine::workspace::Workspace;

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
            eprintln!(
                "  run   --project arquivo.qxw [--fixtures dir] [--fixtures-lib dir] [--scripts dir] [--ticks N] [--mode Full] [--capture arquivo.csv] [--artnet-interface IP]"
            );
            eprintln!(
                "  serve --project arquivo.qxw [--fixtures dir] [--fixtures-lib dir] [--scripts dir] [--port N] [--token T] [--commands commands.jsonl] [--artnet-interface IP] [--operate]"
            );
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
    println!(
        "ticks: {ticks} · duração: {elapsed:.2} s · taxa média: {:.2} Hz",
        ticks as f64 / elapsed
    );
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
    let fixtures_lib = flag(args, "--fixtures-lib");
    let scripts_dir = flag(args, "--scripts");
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
    let defs = load_defs_with_library(fixtures_dir.as_deref(), fixtures_lib.as_deref());
    let scripts = load_scripts(scripts_dir.as_deref());
    let mut timer = MasterTimer::new(&workspace, &defs, &scripts);
    eprintln!(
        "{project}: {} fixtures · {} universos",
        timer.doc.fixtures().len(),
        timer.doc.universes().len()
    );

    // O harness roda como o oráculo com `-p`: Operate (o autostart dispara aqui).
    timer.set_mode(openlights_engine::mastertimer::Mode::Operate);
    if let Some(id) = workspace.engine.autostart {
        eprintln!(
            "autostart: função {id} ({} rodando)",
            timer.running_ids().len()
        );
    }

    let interfaces = openlights_artnet::interface::enumerate();
    let artnet_options = ArtNetOptions {
        interface_ip: flag(args, "--artnet-interface").and_then(|value| value.parse().ok()),
    };
    let (mut controller, patched, selected) = configure_artnet(
        &workspace,
        CsvSink {
            rows: Vec::new(),
            idx: 0,
            host_ns: 0,
        },
        mode,
        &interfaces,
        &artnet_options,
    );
    eprintln!("outputs casados: {:?} · modo {}", patched, mode.name());
    eprintln!(
        "interface: {} {} · broadcast {}",
        selected.interface.name,
        selected.interface.ip,
        selected.interface.broadcast_addr()
    );
    for warning in &selected.warnings {
        eprintln!("aviso Art-Net: {warning}");
    }

    let universe_count = timer.doc.universes().len();

    // Frame 0: estado inicial antes de qualquer tick de universo — o comparador
    // alinha pela primeira mudança; sem isso o nosso capture começa já em movimento.
    for universe in 0..universe_count {
        let output = timer.output_for(universe);
        controller.write_universe(universe as u32, output, true);
    }

    // Relógio virtual: 20 ms por frame, como o harness a 50 Hz.
    for frame in 0..ticks {
        controller.sink_mut().host_ns = (frame as u64 + 1) * 20_000_000;
        let changed = timer.tick(20);
        for universe in 0..universe_count {
            let output = timer.output_for(universe);
            controller.write_universe(universe as u32, output, changed[universe]);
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

/// `serve`: engine a 50 Hz com o protocolo WebSocket — a UI (F1.4) desenvolve
/// contra isto; o app Tauri (F1.6) reusa o mesmo host (`openlights-cli` lib).
fn serve(args: &[String]) -> ExitCode {
    let Some(project) = flag(args, "--project") else {
        eprintln!("serve: falta --project arquivo.qxw");
        return ExitCode::from(2);
    };
    let handle = match openlights_cli::spawn_host(openlights_cli::HostConfig {
        project: project.clone(),
        fixtures_dir: flag(args, "--fixtures"),
        fixtures_lib: flag(args, "--fixtures-lib"),
        scripts_dir: flag(args, "--scripts"),
        port: flag(args, "--port")
            .and_then(|value| value.parse().ok())
            .unwrap_or(openlights_protocol::DEFAULT_PORT),
        token: flag(args, "--token").unwrap_or_else(|| "openlights-dev".to_string()),
        operate: args.iter().any(|arg| arg == "--operate"),
        commands_log: flag(args, "--commands"),
        artnet: ArtNetOptions {
            interface_ip: flag(args, "--artnet-interface").and_then(|value| value.parse().ok()),
        },
    }) {
        Ok(handle) => handle,
        Err(error) => {
            eprintln!("serve: {error}");
            return ExitCode::FAILURE;
        }
    };
    eprintln!("{project}: servindo em ws://127.0.0.1:{}", handle.port());
    // O host roda na thread dele; o CLI só espera (Ctrl+C mata o processo).
    loop {
        std::thread::sleep(std::time::Duration::from_secs(3600));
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
