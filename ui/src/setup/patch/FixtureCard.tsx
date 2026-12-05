//! Card de aparelhos patchados (referência quadro 04): unidades agrupadas,
//! guia de endereçamento físico e painel DIP da unidade selecionada.

import { useEffect, useRef, useState } from "react";
import type { EngineClient } from "../../protocol";
import { dipOn, dipSummary, formatAddress } from "../../lib/dip";
import { channelRange, type PatchCard } from "../../lib/patch";

export function FixtureCard({
  card,
  group,
  expanded,
  conflicted,
  onToggle,
  onDip,
  onReplace,
  locate,
  client,
}: {
  card: PatchCard;
  group: string | null;
  expanded: boolean;
  conflicted: boolean;
  onToggle: () => void;
  onDip: () => void;
  onReplace: () => void;
  locate: number[];
  client: EngineClient;
}) {
  const [selected, setSelected] = useState(0);
  const unit = card.fixtures[Math.min(selected, card.fixtures.length - 1)];
  const bits = dipOn(unit.address);
  const cardIds = card.fixtures.map((fixture) => fixture.id);
  const located = cardIds.every((id) => locate.includes(id));
  const locateOn = () =>
    client.send({ cmd: "fixture.locate", fixtures: cardIds, on: !located });

  return (
    <article
      className={`rounded-lg border bg-surface ${conflicted ? "border-danger" : "border-line"}`}
    >
      <div className="flex min-h-[58px] items-center gap-3 px-4 py-2">
        <span className="rounded bg-track px-2 py-1 font-mono text-[10px] text-ink-label">
          {card.fixtures.length}x
        </span>
        <span className="min-w-0 truncate text-[12px] text-ink">
          {card.model || card.mode}
        </span>
        {group && (
          <span className="rounded bg-edit/20 px-2 py-1 text-[9px] tracking-[0.06em] text-edit uppercase">
            Grupo: {group}
          </span>
        )}
        <span className="font-mono text-[10px] text-dim">
          Univ {card.universe} • Canais {channelRange(card.start, card.end)}
        </span>

        <div className="ml-auto flex shrink-0 items-center gap-2">
          <button
            type="button"
            onClick={locateOn}
            title={located ? "Desligar o locate do card" : "Locate a 100% no card"}
            className={`h-8 rounded-md border px-3 text-[9px] font-medium tracking-[0.08em] uppercase ${
              located
                ? "border-accent bg-accent/15 text-accent"
                : "border-accent/40 text-accent/70 hover:bg-accent/10"
            }`}
          >
            {located ? "● Locate ativo" : "○ Locate"}
          </button>
          <button
            type="button"
            onClick={onDip}
            className="h-8 cursor-pointer rounded-md border border-edit/60 px-3 text-[9px] font-medium tracking-[0.08em] text-edit uppercase hover:bg-edit/10"
          >
            Dip switch
          </button>
          <button
            type="button"
            onClick={onToggle}
            aria-expanded={expanded}
            className="h-8 cursor-pointer rounded-md border border-line px-3 text-[9px] font-medium tracking-[0.08em] text-ink-label uppercase hover:border-hover hover:text-ink"
          >
            Ajustar {expanded ? "▲" : "▼"}
          </button>
        </div>
      </div>

      {expanded && (
        <div className="flex flex-col gap-3 border-t border-line px-4 pt-3 pb-4">
          <div className="flex items-center gap-2">
            <p className="text-[9px] tracking-[0.1em] text-muted uppercase">
              Guia de endereçamento físico
            </p>
            <button
              type="button"
              onClick={onReplace}
              title="Trocar fabricante/modelo/modo de todas as unidades mantendo nome e patch"
              className="ml-auto h-7 cursor-pointer rounded border border-line px-2.5 text-[9px] tracking-[0.08em] text-ink-label uppercase hover:border-hover hover:text-ink"
            >
              Substituir modelo…
            </button>
          </div>

          <div className="grid grid-cols-4 gap-2.5">
            {card.fixtures.map((fixture, index) => (
              <div
                key={fixture.id}
                className={`flex flex-col gap-2 rounded-md border px-3 py-2.5 ${
                  index === selected
                    ? "border-accent/60 bg-control/70"
                    : "border-line bg-control/40"
                }`}
              >
                <button
                  type="button"
                  onClick={() => setSelected(index)}
                  aria-label={`Unidade ${index + 1}`}
                  className="text-left"
                >
                  <span className="block font-mono text-[10px] text-ink-label">#{index + 1}</span>
                  <span className="mt-1 block text-[10px] text-muted">
                    Visor:{" "}
                    <span className="font-mono text-[17px] text-accent">
                      {formatAddress(fixture.address)}
                    </span>
                  </span>
                </button>
                <TestButton fixture={fixture.id} index={index} client={client} />
              </div>
            ))}
          </div>

          <div className="flex flex-wrap items-center gap-6 rounded-md border border-line bg-control/40 px-5 py-4">
            <div className="w-[250px]">
              <p className="text-[10px] tracking-[0.08em] text-ink-label uppercase">
                Dip switch · Unidade #{selected + 1}
              </p>
              <p className="mt-1 text-[9px] text-dim">dip 1–9 = endereço binário · dip 10 = modo</p>
            </div>

            <div className="flex flex-1 items-end justify-center gap-6">
              {Array.from({ length: 10 }, (_, index) => index + 1).map((number) => {
                const on = number <= 9 && bits.has(number);
                return (
                  <div key={number} className="flex flex-col items-center gap-1.5">
                    <span
                      data-dip={number}
                      data-on={on}
                      title={`DIP ${number} ${on ? "ON" : "OFF"}`}
                      className={`h-8 w-3.5 rounded-[3px] ${on ? "bg-accent" : "bg-track"} ${
                        number === 10 ? "opacity-60" : ""
                      }`}
                    />
                    <span className="font-mono text-[9px] text-dim">{number}</span>
                  </div>
                );
              })}
            </div>

            <p className="font-mono text-[10px] whitespace-nowrap text-accent">
              {dipSummary(unit.address)}
            </p>
          </div>
        </div>
      )}
    </article>
  );
}

/// "Testar" segura o locate da unidade (issue 02). O release é garantido no
/// pointerup, no cancel e numa perda de foco da janela (Alt-Tab) — sem listener
/// global novo.
function TestButton({
  fixture,
  index,
  client,
}: {
  fixture: number;
  index: number;
  client: EngineClient;
}) {
  const active = useRef(false);
  const set = (on: boolean) => {
    if (active.current === on) return;
    active.current = on;
    client.send({ cmd: "fixture.locate", fixtures: [fixture], on });
  };
  useEffect(() => {
    const release = () => set(false);
    const onVisibility = () => {
      if (document.hidden) release();
    };
    window.addEventListener("blur", release);
    document.addEventListener("visibilitychange", onVisibility);
    return () => {
      release();
      window.removeEventListener("blur", release);
      document.removeEventListener("visibilitychange", onVisibility);
    };
  }, [client, fixture]);
  return (
    <button
      type="button"
      data-console-control
      onPointerDown={(event) => {
        event.preventDefault();
        try {
          event.currentTarget.setPointerCapture(event.pointerId);
        } catch {
          /* jsdom não implementa */
        }
        set(true);
      }}
      onPointerUp={() => set(false)}
      onPointerCancel={() => set(false)}
      onPointerLeave={() => set(false)}
      onLostPointerCapture={() => set(false)}
      onKeyDown={(event) => {
        if (event.key !== "Enter" && event.key !== " ") return;
        event.preventDefault();
        if (event.repeat) return;
        set(true);
      }}
      onKeyUp={(event) => {
        if (event.key !== "Enter" && event.key !== " ") return;
        set(false);
      }}
      aria-label={`Testar unidade ${index + 1}`}
      className="h-7 w-fit rounded border border-accent/40 px-2 text-[9px] tracking-[0.06em] text-accent uppercase hover:bg-accent/10"
    >
      Testar
    </button>
  );
}
