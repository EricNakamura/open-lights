//! Tempos musicais do busk (E2): presets de divisão de batida convertidos em
//! milissegundos pelo BPM global. BPM 0 cai em 500 ms por batida (120 BPM).

export type BuskTiming = "snap" | "half" | "beat" | "two" | "bar" | "two_bars" | "manual";

export const BUSK_TIMINGS: { value: BuskTiming; label: string; beats: number | null }[] = [
  { value: "snap", label: "Snap", beats: 0 },
  { value: "half", label: "1/2 Beat", beats: 0.5 },
  { value: "beat", label: "1 Beat", beats: 1 },
  { value: "two", label: "2 Beats", beats: 2 },
  { value: "bar", label: "1 Bar", beats: 4 },
  { value: "two_bars", label: "2 Bars", beats: 8 },
  { value: "manual", label: "Manual", beats: null },
];

/// Duração de uma batida em ms (`T_beat = 60000 / BPM`).
export function beatMs(bpm: number): number {
  return bpm > 0 ? 60000 / bpm : 500;
}

/// Fade efetivo do preset (ms). `manual` usa o valor digitado.
export function buskFadeMs(timing: BuskTiming, bpm: number, manualMs: number): number {
  const entry = BUSK_TIMINGS.find((candidate) => candidate.value === timing);
  if (!entry || entry.beats === null) return Math.max(0, Math.round(manualMs));
  return Math.round(entry.beats * beatMs(bpm));
}
