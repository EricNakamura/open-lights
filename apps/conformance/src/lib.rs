//! Comparador do harness de conformidade (SPEC.md §Verificação).
//!
//! Regras do contrato (`research/02-oraculo-de-conformidade.md` §4.3, refinado
//! pelo gate da F0 — ver `.scratch/construcao/notes/gate-f0/README.md`):
//! - platôs (valor repetindo com os **dois** vizinhos): **igualdade exata**;
//! - chegada de rampa (o valor-alvo aparece neste índice): **exata**;
//! - início e meio de rampa: `|Δ| ≤ max(1, ceil(LSB_por_ms × 15 ms))` — os 15 ms
//!   calibram os ~4 LSB medidos num fade de 1 s (dt real do fork: 14–25 ms);
//! - taxa/jitter e perdas de frame (`seq`) são **métricas**, não veredito — mas
//!   perda de frame em qualquer captura torna a comparação inconclusiva.

/// Um pacote ArtDmx capturado (formato da PoC: `capture.py`).
#[derive(Debug, Clone, PartialEq)]
pub struct Frame {
    pub host_ns: u64,
    pub seq: u32,
    pub data: Vec<u8>,
}

/// Lê uma captura CSV (`idx,host_ns,universe,seq,len,data_hex`), filtrando o universo.
pub fn parse_capture(input: &str, universe: u32) -> Result<Vec<Frame>, String> {
    let mut frames = Vec::new();
    let mut lines = input.lines();
    let header = lines.next().unwrap_or_default().trim();
    if header != "idx,host_ns,universe,seq,len,data_hex" {
        return Err(format!("cabeçalho inesperado: {header:?}"));
    }
    for (number, line) in lines.enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let fields: Vec<&str> = line.split(',').collect();
        if fields.len() != 6 {
            return Err(format!(
                "linha {}: {} campos (esperado 6)",
                number + 2,
                fields.len()
            ));
        }
        let parsed_universe: u32 = fields[2]
            .parse()
            .map_err(|_| format!("linha {}: universo inválido", number + 2))?;
        if parsed_universe != universe {
            continue;
        }
        let host_ns: u64 = fields[1]
            .parse()
            .map_err(|_| format!("linha {}: host_ns inválido", number + 2))?;
        let seq: u32 = fields[3]
            .parse()
            .map_err(|_| format!("linha {}: seq inválido", number + 2))?;
        let len: usize = fields[4]
            .parse()
            .map_err(|_| format!("linha {}: len inválido", number + 2))?;
        let data = decode_hex(fields[5]).map_err(|e| format!("linha {}: {e}", number + 2))?;
        if data.len() != len {
            return Err(format!(
                "linha {}: len={} mas data_hex tem {} bytes",
                number + 2,
                len,
                data.len()
            ));
        }
        frames.push(Frame { host_ns, seq, data });
    }
    Ok(frames)
}

fn decode_hex(input: &str) -> Result<Vec<u8>, String> {
    let bytes = input.as_bytes();
    if bytes.len() % 2 != 0 {
        return Err("data_hex com tamanho ímpar".into());
    }
    let mut out = Vec::with_capacity(bytes.len() / 2);
    for pair in bytes.chunks(2) {
        let hi = (pair[0] as char)
            .to_digit(16)
            .ok_or("data_hex não-hexadecimal")?;
        let lo = (pair[1] as char)
            .to_digit(16)
            .ok_or("data_hex não-hexadecimal")?;
        out.push((hi * 16 + lo) as u8);
    }
    Ok(out)
}

/// Primeiro índice cujo dado difere do primeiro frame (marcador de início).
pub fn first_change(frames: &[Frame]) -> Option<usize> {
    let first = frames.first()?;
    frames
        .iter()
        .position(|frame| frame.data != first.data)
        .filter(|&index| index > 0)
}

/// Perdas de frame pela sequência (1..255 com volta pra 1; 0 = sem índice).
pub fn seq_gaps(frames: &[Frame]) -> usize {
    let mut gaps = 0;
    let mut previous: Option<u32> = None;
    for frame in frames {
        if frame.seq == 0 {
            continue; // universos ≥ 4 usam 0 como "sem índice" (quirk do fork)
        }
        if let Some(prev) = previous {
            let expected = if prev >= 255 { 1 } else { prev + 1 };
            if frame.seq != expected {
                gaps += 1;
            }
        }
        previous = Some(frame.seq);
    }
    gaps
}

#[derive(Debug, Clone, PartialEq)]
pub struct Divergence {
    /// Índice do frame na captura A (original, anterior ao alinhamento).
    pub frame: usize,
    pub channel: usize,
    pub a: u8,
    pub b: u8,
    pub allowed: u8,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Verdict {
    Pass,
    Fail,
    /// Perda de frame em alguma captura — refazer a captura.
    Inconclusive,
}

#[derive(Debug, Clone)]
pub struct Report {
    pub frames_a: usize,
    pub frames_b: usize,
    pub aligned_a: usize,
    pub aligned_b: usize,
    pub compared: usize,
    pub seq_gaps_a: usize,
    pub seq_gaps_b: usize,
    pub len_mismatch_frames: usize,
    pub max_delta: u8,
    pub rate_hz_a: Option<f64>,
    pub rate_hz_b: Option<f64>,
    /// Contagem total; `divergences` guarda só as primeiras.
    pub divergence_count: usize,
    pub divergences: Vec<Divergence>,
}

impl Report {
    pub fn verdict(&self) -> Verdict {
        if self.seq_gaps_a > 0 || self.seq_gaps_b > 0 {
            Verdict::Inconclusive
        } else if self.divergence_count == 0 {
            Verdict::Pass
        } else {
            Verdict::Fail
        }
    }
}

const MAX_DIVERGENCES: usize = 50;

/// Compara duas capturas do mesmo universo. `align` desloca ambas pelo primeiro
/// frame em que os dados mudam (o oráculo C++ tem 2–4 frames de latência de comando).
pub fn compare(a: &[Frame], b: &[Frame], align: bool) -> Report {
    let (aligned_a, aligned_b) = if align {
        (first_change(a).unwrap_or(0), first_change(b).unwrap_or(0))
    } else {
        (0, 0)
    };

    let comparable = (a.len() - aligned_a).min(b.len() - aligned_b);
    let mut report = Report {
        frames_a: a.len(),
        frames_b: b.len(),
        aligned_a,
        aligned_b,
        compared: comparable,
        seq_gaps_a: seq_gaps(a),
        seq_gaps_b: seq_gaps(b),
        len_mismatch_frames: 0,
        max_delta: 0,
        rate_hz_a: rate_hz(a),
        rate_hz_b: rate_hz(b),
        divergence_count: 0,
        divergences: Vec::new(),
    };

    for k in 0..comparable {
        let ia = aligned_a + k;
        let ib = aligned_b + k;
        let fa = &a[ia];
        let fb = &b[ib];
        let channels = fa.data.len().min(fb.data.len());
        if fa.data.len() != fb.data.len() {
            report.len_mismatch_frames += 1;
        }
        for channel in 0..channels {
            let va = fa.data[channel];
            let vb = fb.data[channel];
            let delta = va.abs_diff(vb);
            report.max_delta = report.max_delta.max(delta);
            let allowed = allowed_delta(a, ia, channel, delta == 0);
            if delta > allowed {
                report.divergence_count += 1;
                if report.divergences.len() < MAX_DIVERGENCES {
                    report.divergences.push(Divergence {
                        frame: ia,
                        channel,
                        a: va,
                        b: vb,
                        allowed,
                    });
                }
            }
        }
    }

    report
}

/// Platô e chegada de rampa: **exatos** (é o que pega diferença real de engine
/// em cenário estático). Um valor que repete 2–3 frames num sinal em movimento
/// (o topo da senoide) **não** é platô — o dt medido do fork (19–21 ms) desloca
/// 1–4 LSB ali; exigimos constância numa janela de ±3 frames.
const PLATEAU_HALF: usize = 3;

fn allowed_delta(a: &[Frame], ia: usize, channel: usize, equal: bool) -> u8 {
    if equal {
        return 0;
    }
    let value = a[ia].data[channel];
    let previous = ia.checked_sub(1).map(|index| a[index].data[channel]);
    let next = a.get(ia + 1).map(|frame| frame.data[channel]);

    let complete_window = ia >= PLATEAU_HALF && ia + PLATEAU_HALF < a.len();
    let plateau = complete_window
        && (ia - PLATEAU_HALF..=ia + PLATEAU_HALF).all(|index| a[index].data[channel] == value);
    // Chegada de rampa: o alvo aparece **e permanece** na janela à frente (a
    // crista da onda chega e já vai embora — não é chegada).
    let landing = previous != Some(value)
        && complete_window
        && (ia..=ia + PLATEAU_HALF).all(|index| a[index].data[channel] == value);
    if plateau || landing {
        return 0; // platô ou chegada de rampa: exato
    }

    // Inclinação local (LSB/ms) = **maior** das duas diferenças de 1 frame sobre
    // o seu próprio dt: num ponto de virada (crista/vale da onda) a diferença de
    // 2 frames subestima o movimento (a derivada troca de sinal).
    let one_frame = |from: &Frame, to: &Frame| -> Option<f64> {
        let dt = to.host_ns.saturating_sub(from.host_ns);
        if dt == 0 {
            return None;
        }
        Some(from.data[channel].abs_diff(to.data[channel]) as f64 / (dt as f64 / 1e6))
    };
    let forward = next.map(|_| one_frame(&a[ia], &a[ia + 1])).flatten();
    let backward = previous.map(|_| one_frame(&a[ia - 1], &a[ia])).flatten();
    let lsb_per_ms = match (forward, backward) {
        (Some(forward), Some(backward)) => forward.max(backward),
        (Some(only), None) | (None, Some(only)) => only,
        (None, None) => return 1,
    };
    let tolerance = (lsb_per_ms * 15.0).ceil().max(1.0);
    tolerance.min(255.0) as u8
}

fn rate_hz(frames: &[Frame]) -> Option<f64> {
    if frames.len() < 2 {
        return None;
    }
    let span = frames.last()?.host_ns.saturating_sub(frames[0].host_ns);
    if span == 0 {
        return None;
    }
    Some((frames.len() - 1) as f64 * 1e9 / span as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Monta um CSV no formato da PoC: (seq, canal0 valor) — 8 canais, 20 ms/frame.
    fn capture(values: &[u8], seq_skip: Option<usize>) -> String {
        let mut out = String::from("idx,host_ns,universe,seq,len,data_hex\n");
        let mut seq = 0u32;
        let mut written = 0usize;
        for (index, value) in values.iter().enumerate() {
            seq += 1;
            if seq_skip == Some(index) {
                continue; // frame perdido: o número de sequência pula
            }
            let mut data = [0u8; 8];
            data[0] = *value;
            let hex: String = data.iter().map(|byte| format!("{byte:02x}")).collect();
            out.push_str(&format!(
                "{written},{},0,{seq},8,{}\n",
                index as u64 * 20_000_000,
                hex
            ));
            written += 1;
        }
        out
    }

    fn load(values: &[u8]) -> Vec<Frame> {
        parse_capture(&capture(values, None), 0).unwrap()
    }

    #[test]
    fn identical_captures_pass() {
        let values: Vec<u8> = (0..40).map(|_| 100).collect();
        let report = compare(&load(&values), &load(&values), true);
        assert_eq!(report.verdict(), Verdict::Pass);
        assert_eq!(report.max_delta, 0);
    }

    #[test]
    fn plateau_mismatch_fails() {
        // Um degrau no começo (para o alinhamento ancorar os dois) e um platô longo.
        let mut a: Vec<u8> = vec![0, 0, 0];
        a.extend(std::iter::repeat(100).take(37));
        let mut b = a.clone();
        b[20] = 101; // meio de um platô: exato
        let report = compare(&load(&a), &load(&b), true);
        assert_eq!(report.verdict(), Verdict::Fail);
        let divergence = &report.divergences[0];
        assert_eq!(divergence.channel, 0);
        assert_eq!(divergence.a, 100);
        assert_eq!(divergence.b, 101);
        assert_eq!(divergence.allowed, 0);
    }

    /// Repetição curta (o topo da senoide) não é platô: a janela de ±3 frames
    /// não é constante ⇒ tolerância de rampa.
    #[test]
    fn short_repetition_is_not_a_plateau() {
        // 250, 250, 250 no meio de uma rampa lenta (1 LSB/frame).
        let a: Vec<u8> = (0..40u32)
            .map(|index| (200 + index.saturating_sub(5).min(10)) as u8)
            .collect();
        let mut b = a.clone();
        b[12] = b[12].saturating_add(1);
        let report = compare(&load(&a), &load(&b), true);
        assert_eq!(report.verdict(), Verdict::Pass, "{:?}", report.divergences);
        assert_eq!(report.divergences.len(), 0);

        // Já um platô longo segue exato.
        let mut b = a.clone();
        b[30] = b[30].saturating_add(1);
        let report = compare(&load(&a), &load(&b), true);
        assert_eq!(report.verdict(), Verdict::Fail);
        assert_eq!(report.divergences[0].allowed, 0);
    }

    #[test]
    fn ramp_within_tolerance_passes() {
        // Rampa 0→255 em 26 frames (10 LSB/frame ≈ 0,5 LSB/ms ⇒ tolerância 5).
        let mut a: Vec<u8> = vec![0];
        for step in 1..=25 {
            a.push(step * 10);
        }
        a.extend(std::iter::repeat(255).take(10));
        let mut b = a.clone();
        for index in 2..a.len() - 10 {
            b[index] = b[index].saturating_add(2); // dentro da tolerância
        }
        let report = compare(&load(&a), &load(&b), true);
        assert_eq!(report.verdict(), Verdict::Pass, "{:?}", report.divergences);
    }

    #[test]
    fn ramp_outside_tolerance_fails() {
        let mut a: Vec<u8> = vec![0];
        for step in 1..=25 {
            a.push(step * 10);
        }
        a.extend(std::iter::repeat(255).take(10));
        let mut b = a.clone();
        b[5] = b[5].saturating_add(9); // 9 > ceil(0,5 × 15) = 8
        let report = compare(&load(&a), &load(&b), true);
        assert_eq!(report.verdict(), Verdict::Fail);
        assert!(
            report
                .divergences
                .iter()
                .any(|d| d.frame == 5 && d.allowed == 8)
        );
    }

    /// Monta um CSV forçando um universo (idx/host_ns de 20 ms) com 8 canais,
    /// os dois primeiros vindos de duas trajetórias.
    fn capture_two(fast: &[u8], slow: &[u8]) -> String {
        let mut out = String::from("idx,host_ns,universe,seq,len,data_hex\n");
        let mut seq = 0u32;
        for (index, (&f, &s)) in fast.iter().zip(slow).enumerate() {
            seq += 1;
            let mut data = [0u8; 8];
            data[0] = f;
            data[1] = s;
            let hex: String = data.iter().map(|byte| format!("{byte:02x}")).collect();
            out.push_str(&format!(
                "{index},{},0,{seq},8,{}\n",
                index as u64 * 20_000_000,
                hex
            ));
        }
        out
    }

    /// O frame de **início de rampa** (A ainda no valor antigo, B já andou 1 LSB
    /// porque começou um frame antes) tolera — é a borda que o gate da F0 pegou.
    #[test]
    fn ramp_start_frame_gets_tolerance() {
        let fast: Vec<u8> = (0..26).map(|index| (index * 10) as u8).collect();
        let slow_a: Vec<u8> = (0..26)
            .map(|index| (((index as i32 - 2).max(0) / 4) as u8).min(6))
            .collect();
        let slow_b: Vec<u8> = (0..26)
            .map(|index| (((index as i32 - 1).max(0) / 4) as u8).min(6))
            .collect();
        let a = parse_capture(&capture_two(&fast, &slow_a), 0).unwrap();
        let b = parse_capture(&capture_two(&fast, &slow_b), 0).unwrap();
        let report = compare(&a, &b, true);
        assert_eq!(report.verdict(), Verdict::Pass, "{:?}", report.divergences);
    }

    #[test]
    fn landing_frame_must_match_exactly() {
        let mut a: Vec<u8> = vec![0];
        for step in 1..=5 {
            a.push(step * 50);
        }
        a.extend(std::iter::repeat(250).take(5));
        let mut b = a.clone();
        b[5] = 255; // valor-alvo no mesmo índice mas errado ⇒ exato falha
        let report = compare(&load(&a), &load(&b), true);
        assert_eq!(report.verdict(), Verdict::Fail);
        assert_eq!(report.divergences[0].allowed, 0);
    }

    #[test]
    fn seq_gap_is_inconclusive() {
        let values: Vec<u8> = (0..40).map(|_| 100).collect();
        let a = load(&values);
        let b = parse_capture(&capture(&values, Some(20)), 0).unwrap();
        let report = compare(&a, &b, true);
        assert_eq!(report.seq_gaps_b, 1);
        assert_eq!(report.verdict(), Verdict::Inconclusive);
    }

    #[test]
    fn align_offsets_first_change() {
        // A muda no frame 3; B muda no frame 6 — o mesmo platô depois.
        let mut a: Vec<u8> = vec![0, 0, 0];
        a.extend(std::iter::repeat(200).take(20));
        let mut b: Vec<u8> = vec![0; 6];
        b.extend(std::iter::repeat(200).take(20));

        let aligned = compare(&load(&a), &load(&b), true);
        assert_eq!(aligned.verdict(), Verdict::Pass);
        assert_eq!((aligned.aligned_a, aligned.aligned_b), (3, 6));

        let unaligned = compare(&load(&a), &load(&b), false);
        assert_eq!(unaligned.verdict(), Verdict::Fail);
    }

    #[test]
    fn rate_is_computed_from_timestamps() {
        let values: Vec<u8> = (0..40).map(|_| 100).collect();
        let report = compare(&load(&values), &load(&values), true);
        let rate = report.rate_hz_a.unwrap();
        assert!((rate - 50.0).abs() < 0.5, "rate={rate}");
    }
}
