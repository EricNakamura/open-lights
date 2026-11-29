//! Alerta de conflito do patch (referência quadro 05): interseção de faixas no
//! mesmo universo + resolução automática (reendereça em sequência).

import { useState } from "react";
import type { PatchConflict } from "../../lib/patch";
import { channelRange } from "../../lib/patch";

function fixtureName(fixture: PatchConflict["winner"]): string {
  return fixture.name || fixture.model || `Fixture ${fixture.id}`;
}

export function ConflictAlert({
  conflicts,
  onResolve,
}: {
  conflicts: PatchConflict[];
  onResolve: () => void;
}) {
  const first = conflicts[0];
  // Resolver em 2 toques (issue 40): reendereça TODAS as fixtures do show.
  const [armed, setArmed] = useState(false);
  return (
    <section
      aria-label="Conflito DMX"
      className="mt-3 flex items-center justify-between gap-4 rounded-md border border-danger/60 bg-danger/10 px-4 py-3"
    >
      <div className="min-w-0">
        <p className="text-[10px] font-medium tracking-[0.08em] text-danger uppercase">
          Conflito DMX detectado nos canais {channelRange(first.start, first.end)}.
        </p>
        {conflicts.map((conflict) => (
          <p
            key={`${conflict.winner.id}-${conflict.loser.id}-${conflict.start}`}
            className="mt-1 text-[10px] text-danger/90"
          >
            {fixtureName(conflict.winner)} sobrescreve {fixtureName(conflict.loser)}.
          </p>
        ))}
      </div>
      {armed ? (
        <span className="flex shrink-0 items-center gap-2">
          <span className="text-[9px] text-danger">reendereça todas as fixtures do show</span>
          <button
            onClick={() => {
              onResolve();
              setArmed(false);
            }}
            className="h-8 cursor-pointer rounded border border-danger bg-danger/20 px-3 text-[9px] font-medium tracking-[0.08em] text-danger uppercase hover:bg-danger/30"
          >
            Resolver
          </button>
          <button
            type="button"
            aria-label="Cancelar resolução"
            onClick={() => setArmed(false)}
            className="h-8 w-8 cursor-pointer rounded border border-line bg-control text-[10px] text-dim"
          >
            ✕
          </button>
        </span>
      ) : (
        <button
          onClick={() => setArmed(true)}
          className="h-8 shrink-0 cursor-pointer rounded border border-danger bg-danger/20 px-3 text-[9px] font-medium tracking-[0.08em] text-danger uppercase hover:bg-danger/30"
        >
          Resolver automaticamente
        </button>
      )}
    </section>
  );
}