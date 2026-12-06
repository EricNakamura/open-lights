//! Tempo da prévia da matriz (issue 02) e conversão de Duração ao trocar
//! Tempo (issue 09). A prévia do engine só desenha a fase que a UI manda; o
//! passo por tick de 120 ms vem do tempo efetivo da matriz, não de 0,03 fixo.

import type { RgbMatrixStateEvent } from "../protocol";

type Timing = Pick<
  RgbMatrixStateEvent,
  "tempo" | "duration" | "speed_multiplier"
> & {
  paused?: boolean;
  /// base × Speed Master; quando ausente (show antigo) usa a base.
  effective_speed?: number;
};

/// Duração efetiva do passo em ms: em Batidas, `duration` é em milésimos de
/// batida (`× 60000/BPM`, BPM 0 = 120); em Tempo, já é ms.
export function effectiveDurationMs(
  matrix: Pick<RgbMatrixStateEvent, "tempo" | "duration">,
  bpm: number,
): number {
  return matrix.tempo === "Beats"
    ? Math.max(1, Math.round((matrix.duration / 1000) * (60000 / (bpm || 120))))
    : Math.max(1, matrix.duration);
}

/// Passo da fase por `elapsedMs` medido (padrão: tick antigo de 120 ms),
/// fiel ao palco: usa o `effective_speed` (Speed Master/fader) e para quando
/// `paused` ou Duração 0. O clamp de 0,5 só protege contra um tick atrasado.
export function previewStep(
  matrix: Timing,
  bpm: number,
  elapsedMs = 120,
): number {
  if (matrix.duration <= 0 || matrix.paused) return 0;
  const speed = matrix.effective_speed ?? matrix.speed_multiplier;
  const step = (elapsedMs / effectiveDurationMs(matrix, bpm)) * speed;
  return Math.max(0, Math.min(0.5, step));
}

/// Texto do valor efetivo perto de "Velocidade ×" (issue 04): o campo segue
/// editável com a base; o master só aparece ao lado. `null` = show antigo sem
/// os campos, mantém o comportamento atual.
export function speedNote(
  matrix: Pick<RgbMatrixStateEvent, "paused" | "effective_speed">,
): string | null {
  if (matrix.paused) return "congelada (Speed Master 0%)";
  if (matrix.effective_speed === undefined) return null;
  return `→ ${matrix.effective_speed.toFixed(2).replace(".", ",")}× efetivo`;
}

/// Troca de unidade preservando a duração física (issue 09), com BPM 0 = 120.
export function convertDuration(
  duration: number,
  from: "Time" | "Beats",
  to: "Time" | "Beats",
  bpm: number,
): number {
  if (from === to) return duration;
  const beatMs = 60000 / (bpm || 120);
  return from === "Time"
    ? Math.round((duration / beatMs) * 1000)
    : Math.round((duration / 1000) * beatMs);
}
