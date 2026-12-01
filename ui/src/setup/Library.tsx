//! Library do SETUP (referência quadro 04): busca client-side, importação
//! (issue 17: `.qxf` pelo seletor de arquivo; GDTF pendente) e os genéricos
//! rápidos filtrados pelas definições disponíveis.
//! O `+` abre o popover de adicionar da issue 09.

import { useMemo, useRef, useState } from "react";
import type { EngineClient, FixtureDefInfo, FixtureInfo } from "../protocol";
import { SectionHead } from "../console/SectionHead";

interface GenericRow {
  key: string;
  label: string;
  channels: number;
  manufacturer: string;
  model: string;
  mode: string;
}

export interface AddTarget {
  manufacturer: string;
  model: string;
  mode: string;
  channels: number;
}

const GENERICS: {
  key: string;
  label: string;
  channels: number;
  match: (name: string) => boolean;
}[] = [
  {
    key: "rgb-3",
    label: "Par LED RGB",
    channels: 3,
    match: (name) => name.includes("par") && name.includes("rgb") && !name.includes("rgbw"),
  },
  {
    key: "rgbw-4",
    label: "Par LED RGBW",
    channels: 4,
    match: (name) => name.includes("par") && name.includes("rgbw"),
  },
  {
    key: "rgbw-7",
    label: "Par LED RGBW",
    channels: 7,
    match: (name) => name.includes("par") && name.includes("rgbw"),
  },
  {
    key: "dimmer-1",
    label: "Dimmer/Fresnel",
    channels: 1,
    match: (name) => name.includes("dimmer") || name.includes("fresnel"),
  },
  {
    key: "fog-1",
    label: "Máquina de Fumaça",
    channels: 1,
    match: (name) => name.includes("fuma") || name.includes("haze") || name.includes("smoke"),
  },
  {
    key: "strobo-2",
    label: "Strobo",
    channels: 2,
    match: (name) => name.includes("strobo") || name.includes("strobe"),
  },
];

/// Genéricos do design que existem em `fixture_defs` (nome/modelo + canais).
function genericRows(defs: FixtureDefInfo[]): GenericRow[] {
  const rows: GenericRow[] = [];
  for (const spec of GENERICS) {
    for (const def of defs) {
      const name = `${def.manufacturer} ${def.model}`.toLowerCase();
      if (!spec.match(name)) continue;
      const mode = def.modes.find((item) => item.channels === spec.channels);
      if (!mode) continue;
      rows.push({
        key: spec.key,
        label: spec.label,
        channels: spec.channels,
        manufacturer: def.manufacturer,
        model: def.model,
        mode: mode.name,
      });
      break;
    }
  }
  return rows;
}

interface LibraryRow {
  key: string;
  model: string;
  manufacturer: string;
  mode: string;
  channels: number;
  /// Show sem definição (0), show (1), restante da biblioteca (2).
  status: "missing" | "show" | "other";
}

/// Biblioteca: **todas as definições** disponíveis (uma linha por modo), mais
/// os tipos patchados sem definição carregada (arquivo legado). Antes ela
/// listava só o que já estava patchado — uma definição importada/criada não
/// aparecia para ser adicionada (QA do SETUP).
function libraryRows(defs: FixtureDefInfo[], fixtures: FixtureInfo[]): LibraryRow[] {
  const rows: LibraryRow[] = [];
  const seen = new Set<string>();
  for (const def of defs) {
    for (const mode of def.modes) {
      const key = `${def.manufacturer}|${def.model}|${mode.name}`;
      if (seen.has(key)) continue;
      seen.add(key);
      rows.push({
        key,
        model: def.model,
        manufacturer: def.manufacturer,
        mode: mode.name,
        channels: mode.channels,
        status: fixtures.some(
          (fixture) =>
            fixture.manufacturer === def.manufacturer && fixture.model === def.model,
        )
          ? "show"
          : "other",
      });
    }
  }
  for (const fixture of fixtures) {
    const key = `${fixture.manufacturer}|${fixture.model}|${fixture.mode}`;
    if (seen.has(key)) continue;
    seen.add(key);
    rows.push({
      key,
      model: fixture.model,
      manufacturer: fixture.manufacturer,
      mode: fixture.mode,
      channels: fixture.channels,
      status: "missing",
    });
  }
  const rank = { missing: 0, show: 1, other: 2 };
  rows.sort(
    (a, b) =>
      rank[a.status] - rank[b.status] ||
      a.manufacturer.localeCompare(b.manufacturer) ||
      a.model.localeCompare(b.model) ||
      a.mode.localeCompare(b.mode),
  );
  return rows;
}

export function Library({
  fixtures,
  defs,
  client,
  onAdd,
}: {
  fixtures: FixtureInfo[];
  defs: FixtureDefInfo[];
  client: EngineClient;
  onAdd: (target: AddTarget) => void;
}) {
  const [query, setQuery] = useState("");
  const fileInput = useRef<HTMLInputElement>(null);
  const search = query.trim().toLowerCase();
  const allGenerics = useMemo(() => genericRows(defs), [defs]);
  const allLibrary = useMemo(() => libraryRows(defs, fixtures), [defs, fixtures]);
  const matches = (row: { label?: string; model: string; manufacturer: string; mode: string; channels: number }) => {
    if (!search) return true;
    const text = `${row.label ?? ""} ${row.model} ${row.manufacturer} ${row.mode} ${row.channels}ch`.toLowerCase();
    return text.includes(search);
  };
  const generics = allGenerics.filter(matches);
  const library = allLibrary.filter(matches);

  return (
    <aside className="flex w-[320px] shrink-0 flex-col gap-4 overflow-y-auto border-r border-line bg-surface px-[13px] py-[13px]">
      <div className="flex h-10 items-center gap-2 rounded-md border border-line bg-field px-3">
        <span aria-hidden className="text-[12px] text-dim">
          ⌕
        </span>
        <input
          type="search"
          aria-label="Buscar fixture"
          value={query}
          onChange={(event) => setQuery(event.target.value)}
          placeholder="Buscar fixture, fabricante ou canais..."
          className="min-w-0 flex-1 bg-transparent text-[11px] text-ink outline-none placeholder:text-dim"
        />
      </div>

      <button
        type="button"
        onClick={() => fileInput.current?.click()}
        title="Importa um `.qxf` para o catálogo (o host grava e recarrega). GDTF fora do v1 (issue 17)"
        className="flex cursor-pointer flex-col items-center gap-1 rounded-lg border border-dashed border-track px-3 py-3 hover:border-edit"
      >
        <span className="text-[10.5px] font-medium tracking-[0.08em] text-ink-label uppercase">
          + Importar .QXF
        </span>
        <span className="text-[10px] text-dim">toque para escolher um arquivo .qxf</span>
      </button>
      <input
        ref={fileInput}
        type="file"
        accept=".qxf"
        aria-label="Importar definição .qxf"
        className="hidden"
        onChange={async (event) => {
          const file = event.target.files?.[0];
          if (!file) return;
          const content = await file.text();
          client.send({ cmd: "fixture_def.import", filename: file.name, content });
          event.target.value = "";
        }}
      />

      <section className="flex flex-col gap-2">
        <SectionHead label="GENÉRICOS RÁPIDOS" meta={`${generics.length}`} />
        {generics.length === 0 ? (
          <p className="px-1 text-[10px] text-dim">sem genéricos disponíveis</p>
        ) : (
          <div className="flex flex-col gap-1.5">
            {generics.map((row) => (
              <div
                key={row.key}
                title={`${row.manufacturer} ${row.model} · ${row.mode}`}
                className="flex h-8 items-center gap-2 rounded-md border border-line bg-control px-2.5"
              >
                <span className="min-w-0 flex-1 truncate text-[11px] text-ink">{row.label}</span>
                <span className="font-mono text-[10px] text-dim">{row.channels} ch</span>
                <button
                  type="button"
                  onClick={() =>
                    onAdd({
                      manufacturer: row.manufacturer,
                      model: row.model,
                      mode: row.mode,
                      channels: row.channels,
                    })
                  }
                  aria-label={`Adicionar ${row.label} ${row.channels}ch`}
                  title={`Adicionar ${row.label} · ${row.channels} ch`}
                  className="flex h-5 w-5 cursor-pointer items-center justify-center rounded border border-line text-[13px] text-dim hover:border-edit hover:text-edit"
                >
                  +
                </button>
              </div>
            ))}
          </div>
        )}
      </section>

      <section className="flex flex-col gap-2">
        <SectionHead label="BIBLIOTECA DE FIXTURES" meta={`${library.length}`} />
        {library.length === 0 ? (
          <p className="px-1 text-[10px] text-dim">nenhum fixture encontrado</p>
        ) : (
          <div className="flex flex-col gap-1.5">
            {library.map((row) => (
              <div
                key={row.key}
                className="flex items-center gap-2 rounded-md border border-line bg-control px-2.5 py-2"
              >
                <div className="min-w-0 flex-1">
                  <p className="truncate text-[11px] text-ink">{row.model || "Sem modelo"}</p>
                  <p className="truncate text-[9px] text-dim">{row.manufacturer || "Genérico"}</p>
                </div>
                {row.status === "missing" && (
                  <span
                    title="Sem definição carregada: crie em SETUP › FIXTURES"
                    className="shrink-0 rounded border border-edit/50 px-1 font-mono text-[8px] text-edit"
                  >
                    SEM DEF
                  </span>
                )}
                {row.status === "show" && (
                  <span className="shrink-0 rounded bg-track px-1 font-mono text-[8px] text-ink-label">
                    SHOW
                  </span>
                )}
                <span className="shrink-0 rounded bg-track px-1.5 py-0.5 font-mono text-[9px] text-ink-label">
                  {row.channels} ch
                </span>
                <button
                  type="button"
                  disabled={row.status === "missing"}
                  onClick={() =>
                    onAdd({
                      manufacturer: row.manufacturer,
                      model: row.model,
                      mode: row.mode,
                      channels: row.channels,
                    })
                  }
                  aria-label={`Adicionar ${row.model} ${row.mode}`}
                  title={
                    row.status === "missing"
                      ? "Sem definição: crie em SETUP › FIXTURES"
                      : `Adicionar ${row.model} · ${row.mode}`
                  }
                  className="flex h-6 w-6 cursor-pointer items-center justify-center rounded border border-line text-[14px] text-dim hover:border-edit hover:text-edit disabled:cursor-not-allowed disabled:opacity-40 disabled:hover:border-line disabled:hover:text-dim"
                >
                  +
                </button>
              </div>
            ))}
          </div>
        )}
      </section>
    </aside>
  );
}