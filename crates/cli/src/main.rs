//! Runner headless do Open Lights: soak do relógio de 50 Hz e verificação de projeto.

use std::fs::File;
use std::io::{BufWriter, Write};
use std::process::ExitCode;
use std::time::Instant;

use openlights_engine::clock::{RealClock, TickSource};
use openlights_engine::workspace::Workspace;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("soak") => soak(&args[1..]),
        Some("check") => check(&args[1..]),
        _ => {
            eprintln!("uso: openlights <soak|check> [opções]");
            eprintln!("  soak  [--ticks N] [--capture arquivo.csv]   mede o relógio de 50 Hz");
            eprintln!("  check --project arquivo.qxw                 carrega e resume um projeto");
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
