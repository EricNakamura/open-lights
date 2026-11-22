//! DIP switch do endereçamento físico (Easy Art-Net): dips 1–9 = endereço
//! binário, dip 10 = modo. Endereços 1–511 cabem em 9 bits; A512 não tem
//! representação nos dips 1–9 (o bit 512 seria o próprio dip 10).

/// Endereço do visor: `1` → `A001`.
export function formatAddress(address: number): string {
  return `A${String(Math.max(0, Math.trunc(address))).padStart(3, "0")}`;
}

/// Dips 1–9 ligados para o endereço (bit 0 = dip 1).
export function dipOn(address: number): Set<number> {
  const switches = new Set<number>();
  for (let bit = 0; bit < 9; bit++) {
    if ((address & (1 << bit)) !== 0) {
      switches.add(bit + 1);
    }
  }
  return switches;
}

/// Menor dip ligado (`A001` → 1); `null` se nenhum dip 1–9 está ligado.
export function lowestOnDip(address: number): number | null {
  for (let bit = 0; bit < 9; bit++) {
    if ((address & (1 << bit)) !== 0) {
      return bit + 1;
    }
  }
  return null;
}

/// Texto do design: `A001 = DIP 1 ON` (menor bit ligado).
export function dipSummary(address: number): string {
  const lowest = lowestOnDip(address);
  return `${formatAddress(address)} = ${lowest === null ? "DIP 1–9 OFF" : `DIP ${lowest} ON`}`;
}