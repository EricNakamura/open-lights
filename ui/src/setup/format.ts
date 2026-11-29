//! Formato `u.aaa` do patch na UI técnica (1-based; o engine é 0-based).

/// `1`, `22` → `1.022`.
export function formatPatch(universe: number, address: number): string {
  return `${universe}.${String(address).padStart(3, "0")}`;
}

/// Aceita `1.001`, `1.22` e espaços; devolve `null` fora de 1–512.
export function parsePatch(value: string): { universe: number; address: number } | null {
  const match = /^\s*(\d+)\s*\.\s*(\d{1,3})\s*$/.exec(value);
  if (!match) return null;
  const universe = Number(match[1]);
  const address = Number(match[2]);
  if (universe < 1 || address < 1 || address > 512) return null;
  return { universe, address };
}

/// Conjunto de universos existentes (1-based, como a tela) a partir do
/// `patch.list` (issue 45): valida o destino antes de enviar ao engine.
export function knownUniverses(patch: { universe: number }[]): Set<number> {
  return new Set(patch.map((row) => row.universe + 1));
}