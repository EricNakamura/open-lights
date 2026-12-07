//! CLI do comparador: `conformance diff A.csv B.csv [--universe N] [--no-align]`.

use std::process::ExitCode;

use openlights_conformance::{Frame, Verdict, compare, parse_capture};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("diff") => diff(&args[1..]),
        _ => {
            eprintln!("uso: conformance diff A.csv B.csv [--universe N] [--no-align]");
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

fn positionals(args: &[String]) -> Vec<&str> {
    let mut out = Vec::new();
    let mut skip_value = false;
    for arg in args {
        if skip_value {
            skip_value = false;
            continue;
        }
        if arg.starts_with("--") {
            if arg == "--universe" {
                skip_value = true;
            }
            continue;
        }
        out.push(arg.as_str());
    }
    out
}

fn diff(args: &[String]) -> ExitCode {
    let positional = positionals(args);
    if positional.len() != 2 {
        eprintln!("diff: preciso de dois arquivos CSV (A e B)");
        return ExitCode::from(2);
    }
    let universe: u32 = flag(args, "--universe")
        .and_then(|value| value.parse().ok())
        .unwrap_or(0);
    let align = !args.iter().any(|arg| arg == "--no-align");

    let load = |path: &str| -> Result<Vec<Frame>, String> {
        let text = std::fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))?;
        parse_capture(&text, universe)
    };
    let a = match load(positional[0]) {
        Ok(frames) => frames,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };
    let b = match load(positional[1]) {
        Ok(frames) => frames,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };

    let report = compare(&a, &b, align);
    println!(
        "universo {universe} · frames A={} B={} · alinhamento {} / {}",
        report.frames_a, report.frames_b, report.aligned_a, report.aligned_b
    );
    if let (Some(rate_a), Some(rate_b)) = (report.rate_hz_a, report.rate_hz_b) {
        println!("taxa: A {rate_a:.2} Hz · B {rate_b:.2} Hz (métrica)");
    }
    if report.seq_gaps_a > 0 || report.seq_gaps_b > 0 {
        println!(
            "gaps de sequência: A {} · B {} (captura não confiável)",
            report.seq_gaps_a, report.seq_gaps_b
        );
    }
    if report.len_mismatch_frames > 0 {
        println!(
            "frames com tamanho de dados diferente: {}",
            report.len_mismatch_frames
        );
    }
    println!(
        "comparados {} · delta máximo {} · divergências {}",
        report.compared, report.max_delta, report.divergence_count
    );
    for divergence in &report.divergences {
        println!(
            "  frame {} canal {}: A={} B={} (tolerado ≤{})",
            divergence.frame, divergence.channel, divergence.a, divergence.b, divergence.allowed
        );
    }

    match report.verdict() {
        Verdict::Pass => {
            println!("veredito: PASSOU");
            ExitCode::SUCCESS
        }
        Verdict::Fail => {
            println!("veredito: FALHOU");
            ExitCode::FAILURE
        }
        Verdict::Inconclusive => {
            println!("veredito: INCONCLUSIVO");
            ExitCode::from(3)
        }
    }
}
