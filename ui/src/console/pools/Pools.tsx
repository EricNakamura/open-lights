//! Pools do console (referência quadro 01): GRUPOS, CORES e POSIÇÕES & EFEITOS.
//! GRUPOS vem de `groups.list`; CORES/POSIÇÕES das paletas do `.qxw`
//! (`palettes.list`). O grupo fica aceso quando todas as fixtures dele estão na
//! seleção do programmer; clicar alterna a seleção (E2b) e clicar numa paleta
//! aplica nos selecionados.
//!
//! O `+` de GRUPOS nomeia antes de criar: não há `group.rename` no protocolo
//! (e `window.prompt` não existe no WebView2), então o nome se define na criação
//! — mesmo padrão da célula vazia da grade.

import { useState } from "react";
import type { GroupInfo, PaletteInfo } from "../../protocol";
import { SectionHead } from "../SectionHead";

export function Pools({
  groups,
  selection,
  onToggleGroup,
  onAddGroup,
  palettes,
  onApplyPalette,
}: {
  groups: GroupInfo[];
  selection: number[];
  onToggleGroup: (id: number) => void;
  onAddGroup: (name: string) => void;
  palettes: PaletteInfo[];
  onApplyPalette: (id: number) => void;
}) {
  const [naming, setNaming] = useState(false);
  const [name, setName] = useState("");
  const colors = palettes.filter((palette) => palette.type === "Color");
  const positions = palettes.filter((palette) => palette.type !== "Color");
  const selected = new Set(selection);

  const openNaming = () => {
    setName(`Grupo ${groups.length + 1}`);
    setNaming(true);
  };

  return (
    <aside className="flex w-[280px] shrink-0 flex-col gap-3 overflow-y-auto border-r border-line bg-surface px-[13px] py-[13px]">
      <section className="flex flex-col gap-2">
        <SectionHead label="GRUPOS" meta={`${groups.length}`} onAdd={openNaming} />
        {naming && (
          <form
            aria-label="Criar grupo"
            onSubmit={(event) => {
              event.preventDefault();
              const trimmed = name.trim();
              if (!trimmed) return;
              onAddGroup(trimmed);
              setNaming(false);
            }}
            className="flex flex-col gap-1.5 rounded-md border border-edit bg-field p-1.5"
          >
            <input
              autoFocus
              value={name}
              aria-label="Nome do grupo"
              onChange={(event) => setName(event.target.value)}
              onKeyDown={(event) => {
                if (event.key === "Escape") setNaming(false);
              }}
              className="w-full rounded border border-line bg-control px-1.5 py-1 text-[10px] text-ink"
            />
            <div className="flex gap-1">
              <button
                type="submit"
                className="h-6 flex-1 rounded bg-edit text-[9px] font-medium text-app uppercase"
              >
                Criar
              </button>
              <button
                type="button"
                aria-label="Cancelar"
                onClick={() => setNaming(false)}
                className="h-6 w-7 rounded border border-line bg-control text-[9px] text-dim"
              >
                ✕
              </button>
            </div>
          </form>
        )}
        {groups.length === 0 ? (
          <Empty label="+" callback={openNaming} />
        ) : (
          <div className="grid grid-cols-2 gap-x-1.5 gap-y-2.5">
            {groups.map((group) => {
              const active =
                group.fixtures.length > 0 &&
                group.fixtures.every((id) => selected.has(id));
              return (
                <button
                  key={group.id}
                  onClick={() => onToggleGroup(group.id)}
                  title={`${group.name} · ${group.fixtures.length} aparelhos`}
                  className={`h-8 truncate rounded-md border px-2 text-[10px] tracking-[0.06em] uppercase ${
                    active
                      ? "border-edit bg-edit/20 text-edit"
                      : "border-line bg-control text-ink-label hover:border-hover"
                  }`}
                >
                  {group.name}
                </button>
              );
            })}
            <Empty label="+" callback={openNaming} />
          </div>
        )}
      </section>

      <section className="flex flex-col gap-2">
        <SectionHead label="CORES" meta={`${colors.length}`} />
        {colors.length === 0 ? (
          <Empty label="sem paletas no show" />
        ) : (
          <div className="grid grid-cols-6 gap-x-[7.6px] gap-y-2.5">
            {colors.map((palette) => (
              <button
                key={palette.id}
                onClick={() => onApplyPalette(palette.id)}
                title={`${palette.name || "cor"} (aplicar nos selecionados)`}
                aria-label={`Cor ${palette.name || palette.id}`}
                className="h-9 w-9 rounded-[4px] border border-line hover:border-edit"
                style={{ backgroundColor: swatch(palette.value) }}
              />
            ))}
          </div>
        )}
      </section>

      <section className="flex flex-col gap-2">
        <SectionHead label="POSIÇÕES & EFEITOS" meta={`${positions.length}`} />
        {positions.length === 0 ? (
          <Empty label="sem paletas no show" />
        ) : (
          <div className="flex flex-col gap-1.5">
            {positions.map((palette) => (
              <button
                key={palette.id}
                onClick={() => onApplyPalette(palette.id)}
                title={`${palette.type} · aplicar nos selecionados`}
                className="h-[30px] truncate rounded-md border border-line bg-control px-2.5 text-left text-[10px] tracking-[0.06em] text-ink-label uppercase hover:border-hover"
              >
                {palette.name || palette.type}
              </button>
            ))}
          </div>
        )}
      </section>
    </aside>
  );
}

/// `#rrggbb` ou `#rrggbbwwaauv` → cor do swatch (só o RGB).
function swatch(value: string): string {
  return /^#[0-9a-fA-F]{6}/.test(value)
    ? value.slice(0, 7)
    : "var(--color-track)";
}

function Empty({ label, callback }: { label: string; callback?: () => void }) {
  return callback ? (
    <button
      onClick={callback}
      className="rounded-md border border-dashed border-track px-3 py-2 text-[10px] text-dim"
    >
      {label}
    </button>
  ) : (
    <p className="rounded-md border border-dashed border-track px-3 py-2 text-[10px] text-dim">
      {label}
    </p>
  );
}
