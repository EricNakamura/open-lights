//! Substituir fixture: troca fabricante/modelo/modo mantendo ID, nome e patch.
//! O host resolve a definição e remapeia os valores das cenas por grupo/cor.

import { useMemo, useState } from "react";
import type { EngineClient, FixtureDefInfo, FixtureInfo } from "../../protocol";
import { Modal } from "./Modal";

type Row = {
  key: string;
  manufacturer: string;
  model: string;
  mode: string;
  channels: number;
};

export function ReplaceFixtureModal({
  fixtures,
  defs,
  client,
  onClose,
}: {
  fixtures: FixtureInfo[];
  defs: FixtureDefInfo[];
  client: EngineClient;
  onClose: () => void;
}) {
  const current = fixtures[0];
  const [query, setQuery] = useState("");
  const [selected, setSelected] = useState<Row | null>(null);
  const search = query.trim().toLowerCase();
  const rows = useMemo(() => {
    const list: Row[] = [];
    for (const def of defs) {
      for (const mode of def.modes) {
        if (
          search &&
          !`${def.manufacturer} ${def.model} ${mode.name} ${mode.channels}ch`
            .toLowerCase()
            .includes(search)
        ) {
          continue;
        }
        list.push({
          key: `${def.manufacturer}|${def.model}|${mode.name}`,
          manufacturer: def.manufacturer,
          model: def.model,
          mode: mode.name,
          channels: mode.channels,
        });
      }
    }
    return list;
  }, [defs, search]);

  const unchanged =
    selected !== null &&
    fixtures.every(
      (fixture) =>
        fixture.manufacturer === selected.manufacturer &&
        fixture.model === selected.model &&
        fixture.mode === selected.mode,
    );

  const replace = () => {
    if (!selected || unchanged) return;
    for (const fixture of fixtures) {
      client.send({
        cmd: "fixture.replace",
        id: fixture.id,
        manufacturer: selected.manufacturer,
        model: selected.model,
        mode: selected.mode,
      });
    }
    onClose();
  };

  return (
    <Modal
      title="Substituir fixture"
      width="w-[620px]"
      onClose={onClose}
      footer={
        <>
          <button
            type="button"
            onClick={onClose}
            className="h-8 cursor-pointer rounded border border-line px-3 text-[9px] font-medium tracking-[0.08em] text-ink-label uppercase hover:border-hover"
          >
            Cancelar
          </button>
          <button
            type="button"
            disabled={!selected || unchanged}
            onClick={replace}
            className="h-8 cursor-pointer rounded bg-edit px-4 text-[9px] font-medium tracking-[0.08em] text-app uppercase disabled:cursor-not-allowed disabled:opacity-40"
          >
            Substituir
          </button>
        </>
      }
    >
      <p className="text-[10px] text-ink-label">
        Atual:{" "}
        <span className="font-mono text-ink">
          {current.manufacturer} {current.model} · {current.mode}
        </span>
        {fixtures.length > 1 ? ` · ${fixtures.length} unidades` : ""}
      </p>
      <p className="mt-1 text-[9px] text-dim">
        Mantém ID, nome e patch; as cenas são remapeadas por grupo/cor de canal.
      </p>

      <input
        type="search"
        aria-label="Buscar modelo para substituir"
        placeholder="Buscar fabricante, modelo, modo…"
        value={query}
        onChange={(event) => {
          setQuery(event.target.value);
          setSelected(null);
        }}
        className="mt-3 h-8 w-full rounded border border-line bg-field px-2 text-[11px] text-ink outline-none placeholder:text-dim"
      />

      <div className="mt-2 max-h-[40vh] overflow-y-auto rounded border border-line">
        {rows.length === 0 ? (
          <p className="px-2 py-3 text-[10px] text-dim">nenhum modelo encontrado</p>
        ) : (
          rows.map((row) => (
            <button
              key={row.key}
              type="button"
              aria-pressed={selected?.key === row.key}
              aria-label={`Substituir por ${row.manufacturer} ${row.model} ${row.mode}`}
              onClick={() => setSelected(row)}
              className={`flex w-full items-center gap-2 border-b border-line px-2 py-1.5 text-left last:border-b-0 ${
                selected?.key === row.key ? "bg-edit/15" : "hover:bg-control"
              }`}
            >
              <span className="min-w-0 flex-1">
                <span className="block truncate text-[10px] text-ink">{row.model}</span>
                <span className="block truncate text-[9px] text-dim">
                  {row.manufacturer} · {row.mode}
                </span>
              </span>
              <span className="shrink-0 rounded bg-track px-1.5 py-0.5 font-mono text-[9px] text-ink-label">
                {row.channels} ch
              </span>
            </button>
          ))
        )}
      </div>
    </Modal>
  );
}
