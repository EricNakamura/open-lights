//! Mapeamentos de apresentação do console (fora do engine): kind de função →
//! tom, `slider_mode` → rótulo do botão da bancada. Determinístico e testável.

export type Tone = "accent" | "danger" | "edit";

const TONE_COLORS: Record<Tone, string> = {
  accent: "var(--color-accent)",
  danger: "var(--color-danger)",
  edit: "var(--color-edit)",
};

/// Cor por kind de função: Scene verde, RGBMatrix vermelho, o resto âmbar.
export function kindTone(kind: string): Tone {
  if (kind === "Scene") return "accent";
  if (kind === "RGBMatrix") return "danger";
  return "edit";
}

export function toneColor(tone: Tone): string {
  return TONE_COLORS[tone];
}

/// Rótulo do botão da bancada por `slider_mode`; `null` = sem botão (ex.:
/// `global_transition`, que só ajusta o tempo global).
export function faderAction(mode: string | null): "FLASH" | "GO" | "TOGGLE" | null {
  if (mode === "submaster") return "FLASH";
  if (mode === "playback") return "GO";
  if (mode === "level") return "TOGGLE";
  return null;
}
