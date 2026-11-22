//! Tap tempo: BPM a partir dos últimos toques (até 4 intervalos, janela de 3 s).

export const TAP_WINDOW_MS = 3000;
export const TAP_MAX = 5;

/// Recebe os toques anteriores e o novo; devolve o BPM e a lista a manter.
/// Menos de 2 toques (ou tudo fora da janela) → `bpm: 0` (só acumula).
export function tapBpm(taps: number[], now: number): { bpm: number; taps: number[] } {
  const recent = [...taps, now].filter((tap) => now - tap <= TAP_WINDOW_MS).slice(-TAP_MAX);
  if (recent.length < 2) {
    return { bpm: 0, taps: recent };
  }
  const intervals = recent.slice(1).map((tap, index) => tap - recent[index]);
  const average = intervals.reduce((total, interval) => total + interval, 0) / intervals.length;
  return {
    bpm: average > 0 ? Math.max(1, Math.round(60000 / average)) : 0,
    taps: recent,
  };
}