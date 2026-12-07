//! Agrupamento e ocupação do patch para a tela SIMPLES. Endereços e universos
//! são 1-based, como no visor/design (`A001`, `UNIVERSO 1`); o engine guarda
//! tudo 0-based, então o SETUP soma 1 ao ler e subtrai 1 ao enviar.

import type { FixtureInfo, GroupInfo } from "../protocol";

export interface PatchCard {
  key: string;
  universe: number;
  model: string;
  manufacturer: string;
  mode: string;
  start: number;
  end: number;
  fixtures: FixtureInfo[];
}

/// Agrupa por (fabricante, modelo, modo) e faixa contígua no mesmo universo.
/// Fixtures sobrepostas ou com buraco viram cards separados (o conflito fica
/// visível na régua em vez de escondido no agrupamento).
export function patchCards(fixtures: FixtureInfo[]): PatchCard[] {
  const sorted = [...fixtures].sort(
    (a, b) => a.universe - b.universe || a.address - b.address || a.id - b.id,
  );
  const cards: PatchCard[] = [];
  for (const fixture of sorted) {
    const previous = cards[cards.length - 1];
    const sameBlock =
      previous !== undefined &&
      previous.universe === fixture.universe &&
      previous.manufacturer === fixture.manufacturer &&
      previous.model === fixture.model &&
      previous.mode === fixture.mode &&
      fixture.address === previous.end + 1;
    if (sameBlock) {
      previous.fixtures.push(fixture);
      previous.end = fixture.address + fixture.channels - 1;
    } else {
      cards.push({
        key: `u${fixture.universe}-f${fixture.id}`,
        universe: fixture.universe,
        model: fixture.model,
        manufacturer: fixture.manufacturer,
        mode: fixture.mode,
        start: fixture.address,
        end: fixture.address + fixture.channels - 1,
        fixtures: [fixture],
      });
    }
  }
  return cards;
}

/// Grupo do card: só quando contém todas as unidades (o design mostra um chip
/// por card).
export function cardGroup(card: PatchCard, groups: GroupInfo[]): string | null {
  const ids = card.fixtures.map((fixture) => fixture.id);
  return groups.find((group) => ids.every((id) => group.fixtures.includes(id)))?.name ?? null;
}

export function occupancy(
  fixtures: FixtureInfo[],
  universe: number,
): { used: number; free: number } {
  const used = fixtures
    .filter((fixture) => fixture.universe === universe)
    .reduce((total, fixture) => total + fixture.channels, 0);
  return { used, free: Math.max(0, 512 - used) };
}

/// Primeiro endereço com `channels` canais livres no universo; `null` se não cabe.
export function nextFreeAddress(
  fixtures: FixtureInfo[],
  universe: number,
  channels: number,
): number | null {
  const ranges = fixtures
    .filter((fixture) => fixture.universe === universe)
    .sort((a, b) => a.address - b.address);
  let candidate = 1;
  for (const fixture of ranges) {
    if (candidate + channels - 1 < fixture.address) {
      return candidate;
    }
    candidate = Math.max(candidate, fixture.address + fixture.channels);
  }
  return candidate + channels - 1 <= 512 ? candidate : null;
}

export interface PatchConflict {
  universe: number;
  start: number;
  end: number;
  winner: FixtureInfo;
  loser: FixtureInfo;
  winnerCard: string;
  loserCard: string;
}

/// Interseção de faixas no mesmo universo, por par de unidades. O vencedor é a
/// fixture **primeira na ordem do arquivo** (`order` = a lista na ordem em que
/// o engine emite `fixtures.list`) — a mesma regra da saída DMX ("a primária
/// define o canal", `packages/engine/src/doc.rs`), não o maior endereço.
export function overlaps(cards: PatchCard[], order: FixtureInfo[]): PatchConflict[] {
  const fileOrder = new Map(order.map((fixture, index) => [fixture.id, index]));
  const rank = (id: number) => fileOrder.get(id) ?? Number.MAX_SAFE_INTEGER;
  const conflicts: PatchConflict[] = [];
  for (let i = 0; i < cards.length; i++) {
    for (let j = i + 1; j < cards.length; j++) {
      const first = cards[i];
      const second = cards[j];
      if (first.universe !== second.universe) continue;
      if (Math.max(first.start, second.start) > Math.min(first.end, second.end)) continue;
      for (const a of first.fixtures) {
        for (const b of second.fixtures) {
          const start = Math.max(a.address, b.address);
          const end = Math.min(a.address + a.channels - 1, b.address + b.channels - 1);
          if (start > end) continue;
          const aWins = rank(a.id) <= rank(b.id);
          const [winner, loser] = aWins ? [a, b] : [b, a];
          conflicts.push({
            universe: first.universe,
            start,
            end,
            winner,
            loser,
            winnerCard: aWins ? first.key : second.key,
            loserCard: aWins ? second.key : first.key,
          });
        }
      }
    }
  }
  return conflicts.sort((a, b) => a.universe - b.universe || a.start - b.start);
}

export interface Placement {
  id: number;
  universe: number;
  address: number;
}

/// Reendereça os cards em sequência, a partir do menor endereço de cada
/// universo, na ordem dos cards/unidades.
export function resequence(cards: PatchCard[]): Placement[] {
  const placements: Placement[] = [];
  const universes = [...new Set(cards.map((card) => card.universe))].sort((a, b) => a - b);
  for (const universe of universes) {
    const ordered = cards
      .filter((card) => card.universe === universe)
      .sort(
        (a, b) =>
          a.start - b.start ||
          (a.fixtures[0]?.id ?? 0) - (b.fixtures[0]?.id ?? 0),
      );
    let address = ordered[0]?.start ?? 1;
    for (const card of ordered) {
      for (const fixture of [...card.fixtures].sort(
        (a, b) => a.address - b.address || a.id - b.id,
      )) {
        placements.push({ id: fixture.id, universe, address });
        address += fixture.channels;
      }
    }
  }
  return placements;
}

/// `001–028` (ou `079` para um canal só).
export function channelRange(start: number, end = start): string {
  const from = String(start).padStart(3, "0");
  return end === start ? from : `${from}–${String(end).padStart(3, "0")}`;
}

/// Verde/amarelo/azul/cinza por índice de card (associação livre da v1).
const BLOCK_COLORS = [
  "var(--color-accent)",
  "var(--color-edit)",
  "#2979ff", // azul dos swatches da referência; não há token no @theme
  "var(--color-muted)",
];

export function blockColor(index: number): string {
  return BLOCK_COLORS[index % BLOCK_COLORS.length];
}