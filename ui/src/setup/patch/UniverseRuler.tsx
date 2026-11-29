//! Régua do universo (referência quadro 04): tabs, ocupação, zoom horizontal,
//! ticks a cada 32 canais e blocos dos cards com legenda por grupo.

import { useState } from "react";
import type { EngineClient, FixtureInfo, GroupInfo, UniversePatchInfo } from "../../protocol";
import {
  blockColor,
  cardGroup,
  channelRange,
  occupancy,
  type PatchCard,
  type PatchConflict,
} from "../../lib/patch";

const TICKS = [1, ...Array.from({ length: 15 }, (_, index) => (index + 1) * 32), 512];

function position(channel: number): number {
  return ((channel - 1) / 512) * 100;
}

export function UniverseRuler({
  fixtures,
  cards,
  conflicts,
  groups,
  universes,
  patch,
  client,
}: {
  fixtures: FixtureInfo[];
  cards: PatchCard[];
  conflicts: PatchConflict[];
  groups: GroupInfo[];
  universes: number;
  /// Universos do `patch.list` (nome/ID reais) para o remove (issue 43).
  patch: UniversePatchInfo[];
  client: EngineClient;
}) {
  const [selected, setSelected] = useState(1);
  const [zoom, setZoom] = useState(100);
  const [removing, setRemoving] = useState(false);
  const count = Math.max(1, universes);
  const active = Math.min(selected, count);
  const universeCards = cards
    .map((card, index) => ({ card, index }))
    .filter(({ card }) => card.universe === active);
  const used = occupancy(fixtures, active);
  const conflictCount = conflicts.filter((conflict) => conflict.universe === active).length;
  const conflicted = new Set(conflicts.flatMap((conflict) => [conflict.winnerCard, conflict.loserCard]));
  // Cor por grupo (palco/frente/aéreo/piso como no design); cards sem grupo
  // caem no índice do card.
  const colorFor = (card: PatchCard, index: number) => {
    const group = cardGroup(card, groups);
    const groupIndex = group === null ? -1 : groups.findIndex((item) => item.name === group);
    return blockColor(groupIndex >= 0 ? groupIndex : index);
  };
  const legend = universeCards.reduce<
    { key: string; label: string; start: number; end: number; color: string }[]
  >((entries, { card, index }) => {
    const label = cardGroup(card, groups) ?? `${card.fixtures.length}x ${card.model}`;
    const previous = entries[entries.length - 1];
    if (previous && previous.label === label && card.start === previous.end + 1) {
      previous.end = card.end;
    } else {
      entries.push({
        key: card.key,
        label,
        start: card.start,
        end: card.end,
        color: colorFor(card, index),
      });
    }
    return entries;
  }, []);
  // Rótulos dos blocos em linhas, como no design (Haze/2x Strobo não colidem).
  const labels: { card: PatchCard; row: number }[] = [];
  const rowEnds: number[] = [];
  for (const { card } of universeCards) {
    let row = rowEnds.findIndex((end) => card.start > end);
    if (row === -1) {
      row = rowEnds.length;
      rowEnds.push(0);
    }
    rowEnds[row] = card.start + 24;
    labels.push({ card, row });
  }

  return (
    <section className="shrink-0 border-t border-line px-4 pt-3 pb-4">
      <div className="flex flex-wrap items-center gap-3">
        <div className="flex items-center gap-1.5">
          {Array.from({ length: count }, (_, index) => index + 1).map((universe) => (
            <span key={universe} className="flex items-center gap-1">
              <button
                onClick={() => {
                  setSelected(universe);
                  setRemoving(false);
                }}
                className={`h-8 cursor-pointer rounded-md px-3 text-[10px] font-medium tracking-[0.06em] uppercase ${
                  universe === active ? "bg-track text-ink" : "text-dim hover:text-muted"
                }`}
              >
                Universo {universe}
              </button>
              {count > 1 && universe === active && (
                <button
                  type="button"
                  aria-label={`Remover universo ${universe}`}
                  title="Remover universo (recusa se houver fixtures)"
                  onClick={() => setRemoving(true)}
                  className="h-6 w-6 cursor-pointer rounded border border-danger/50 text-[11px] text-danger hover:bg-danger/10"
                >
                  ×
                </button>
              )}
            </span>
          ))}
          <button
            type="button"
            aria-label="Novo universo"
            title="Criar universo"
            onClick={() => client.send({ cmd: "patch.add_universe" })}
            className="h-8 cursor-pointer px-2 text-[10px] tracking-[0.06em] text-edit uppercase hover:bg-edit/10"
          >
            + Novo universo
          </button>
          {removing && (
            <span className="flex items-center gap-1.5 rounded border border-danger/60 bg-danger/10 px-2 py-1">
              <span className="text-[9px] text-danger">remover universo {active}?</span>
              <button
                type="button"
                aria-label="Confirmar remover universo"
                onClick={() => {
                  const id = patch[active - 1]?.universe ?? active - 1;
                  client.send({ cmd: "patch.remove_universe", universe: id });
                  setRemoving(false);
                  setSelected(Math.max(1, active - 1));
                }}
                className="h-6 cursor-pointer rounded bg-danger px-2 text-[9px] text-app uppercase"
              >
                Remover
              </button>
              <button
                type="button"
                aria-label="Cancelar remover universo"
                onClick={() => setRemoving(false)}
                className="h-6 w-6 cursor-pointer rounded border border-line bg-control text-[9px] text-dim"
              >
                ✕
              </button>
            </span>
          )}
        </div>

        <div className="ml-auto flex items-center gap-4">
          <span className="font-mono text-[9px] tracking-[0.04em] text-muted uppercase">
            Canais usados: {used.used} / 512 ({used.free} livres)
            {conflictCount > 0 && (
              <span className="text-danger"> · {conflictCount} conflito{conflictCount > 1 ? "s" : ""}</span>
            )}
          </span>
          <div className="flex h-7 items-center overflow-hidden rounded-md border border-line bg-control">
            <button
              type="button"
              aria-label="Diminuir zoom"
              disabled={zoom <= 50}
              onClick={() => setZoom((value) => Math.max(50, value - 25))}
              className="h-full cursor-pointer px-2 text-[12px] text-ink-label disabled:cursor-not-allowed disabled:text-dim"
            >
              –
            </button>
            <span className="w-10 text-center font-mono text-[9px] text-ink-label">{zoom}%</span>
            <button
              type="button"
              aria-label="Aumentar zoom"
              disabled={zoom >= 200}
              onClick={() => setZoom((value) => Math.min(200, value + 25))}
              className="h-full cursor-pointer px-2 text-[12px] text-ink-label disabled:cursor-not-allowed disabled:text-dim"
            >
              +
            </button>
          </div>
        </div>
      </div>

      <div className="mt-3 overflow-x-auto">
        <div style={{ width: `${zoom}%` }}>
          <div className="relative h-4 font-mono text-[9px] text-dim">
            {TICKS.map((tick) => (
              <span
                key={tick}
                className="absolute top-0"
                style={{
                  left: `${position(tick)}%`,
                  transform: tick === 512 ? "translateX(-100%)" : undefined,
                }}
              >
                {String(tick).padStart(3, "0")}
              </span>
            ))}
          </div>

          <div className="relative h-3 border-b border-track">
            {TICKS.map((tick) => (
              <span
                key={tick}
                aria-hidden
                className="absolute bottom-0 h-1.5 border-l border-track"
                style={{ left: `${position(tick)}%` }}
              />
            ))}
          </div>

          <div className="relative mt-2 h-7">
            {universeCards.map(({ card, index }) => {
              const isConflicted = conflicted.has(card.key);
              const color = isConflicted ? "var(--color-danger)" : colorFor(card, index);
              const width = ((card.end - card.start + 1) / 512) * 100;
              return (
                <div
                  key={card.key}
                  data-card={card.key}
                  data-conflict={isConflicted}
                  title={`${card.fixtures.length}x ${card.model} · ${channelRange(card.start, card.end)}`}
                  className="absolute top-0 h-7 rounded-[3px] border"
                  style={{
                    left: `${position(card.start)}%`,
                    width: `${width}%`,
                    minWidth: "4px",
                    borderColor: color,
                    backgroundColor: `color-mix(in srgb, ${color} 16%, transparent)`,
                  }}
                />
              );
            })}
          </div>

          <div className="relative mt-1 h-[26px]">
            {labels.map(({ card, row }) => (
              <span
                key={card.key}
                className="absolute text-[9px] whitespace-nowrap text-dim"
                style={{ left: `${position(card.start)}%`, top: `${row * 11}px` }}
              >
                {card.fixtures.length}x {card.model}
              </span>
            ))}
          </div>

          <div className="mt-2 flex flex-wrap gap-x-4 gap-y-1">
            {legend.map((entry) => (
              <span key={entry.key} className="flex items-center gap-1.5 text-[9px]">
                <span className="h-2 w-2 shrink-0 rounded-full" style={{ backgroundColor: entry.color }} />
                <span style={{ color: entry.color }}>{entry.label}</span>
                <span className="text-dim">· {channelRange(entry.start, entry.end)}</span>
              </span>
            ))}
          </div>
        </div>
      </div>
    </section>
  );
}