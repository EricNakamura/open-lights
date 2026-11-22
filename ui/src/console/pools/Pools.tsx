//! Pools do console (referência quadro 01): GRUPOS, CORES e POSIÇÕES & EFEITOS.
//! GRUPOS vem de `groups.list`; CORES/POSIÇÕES das paletas do `.qxw`
//! (`palettes.list`, E2a). Aplicar paleta nos selecionados chega na E2b.

import type { GroupInfo, PaletteInfo } from "../../protocol";
import { SectionHead } from "../SectionHead";

export function Pools({
  groups,
  selectedGroups,
  onToggleGroup,
  palettes,
  selectedPalettes,
  onTogglePalette,
}: {
  groups: GroupInfo[];
  selectedGroups: Set<number>;
  onToggleGroup: (id: number) => void;
  palettes: PaletteInfo[];
  selectedPalettes: Set<number>;
  onTogglePalette: (id: number) => void;
}) {
  const colors = palettes.filter((palette) => palette.type === "Color");
  const positions = palettes.filter((palette) => palette.type !== "Color");
  return (
    <aside className="flex w-[280px] shrink-0 flex-col gap-3 overflow-y-auto border-r border-line bg-surface px-[13px] py-[13px]">
      <section className="flex flex-col gap-2">
        <SectionHead label="GRUPOS" meta={`${groups.length}`} />
        {groups.length === 0 ? (
          <Empty label="sem grupos no show" />
        ) : (
          <div className="grid grid-cols-2 gap-x-1.5 gap-y-2.5">
            {groups.map((group) => {
              const active = selectedGroups.has(group.id);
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
          </div>
        )}
      </section>

      <section className="flex flex-col gap-2">
        <SectionHead label="CORES" meta={`${colors.length}`} />
        {colors.length === 0 ? (
          <Empty label="sem paletas no show" />
        ) : (
          <div className="grid grid-cols-6 gap-x-[7.6px] gap-y-2.5">
            {colors.map((palette) => {
              const active = selectedPalettes.has(palette.id);
              return (
                <button
                  key={palette.id}
                  onClick={() => onTogglePalette(palette.id)}
                  title={palette.name || "cor"}
                  aria-label={`Cor ${palette.name || palette.id}`}
                  className={`h-9 w-9 rounded-[4px] border ${
                    active ? "border-edit ring-1 ring-edit" : "border-line"
                  }`}
                  style={{ backgroundColor: swatch(palette.value) }}
                />
              );
            })}
          </div>
        )}
      </section>

      <section className="flex flex-col gap-2">
        <SectionHead label="POSIÇÕES & EFEITOS" meta={`${positions.length}`} />
        {positions.length === 0 ? (
          <Empty label="sem paletas no show" />
        ) : (
          <div className="flex flex-col gap-1.5">
            {positions.map((palette) => {
              const active = selectedPalettes.has(palette.id);
              return (
                <button
                  key={palette.id}
                  onClick={() => onTogglePalette(palette.id)}
                  title={`${palette.type} · ${palette.name || palette.id}`}
                  className={`h-[30px] truncate rounded-md border px-2.5 text-left text-[10px] tracking-[0.06em] uppercase ${
                    active
                      ? "border-edit bg-edit/20 text-edit"
                      : "border-line bg-control text-ink-label hover:border-hover"
                  }`}
                >
                  {palette.name || palette.type}
                </button>
              );
            })}
          </div>
        )}
      </section>
    </aside>
  );
}

/// `#rrggbb` ou `#rrggbbwwaauv` → cor do swatch (só o RGB).
function swatch(value: string): string {
  return /^#[0-9a-fA-F]{6}/.test(value) ? value.slice(0, 7) : "var(--color-track)";
}

function Empty({ label }: { label: string }) {
  return (
    <p className="rounded-md border border-dashed border-track px-3 py-2 text-[10px] text-dim">
      {label}
    </p>
  );
}