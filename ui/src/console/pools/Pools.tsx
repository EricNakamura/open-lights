//! Pools do console (referência quadro 01): GRUPOS, CORES e POSIÇÕES & EFEITOS.
//! GRUPOS vem de `groups.list`; CORES/POSIÇÕES das paletas do `.qxw`
//! (`palettes.list`). O grupo fica aceso quando todas as fixtures dele estão na
//! seleção do programmer; clicar alterna a seleção (E2b) e clicar numa paleta
//! aplica nos selecionados.
//!
//! Gerenciar grupos (issue 35): menu de contexto no botão — Renomear… (input
//! inline, como a criação), Editar fixtures… (modal com toggle por fixture) e
//! Apagar (confirmação em 2 toques, como a célula).

import { useState } from "react";
import type { FixtureInfo, GroupInfo, PaletteInfo } from "../../protocol";
import { useContextMenu, ContextMenu } from "@openlights/context-menu";
import { SectionHead } from "../SectionHead";

export function Pools({
  groups,
  fixtures,
  selection,
  onToggleGroup,
  onAddGroup,
  onRenameGroup,
  onDeleteGroup,
  onSetGroupFixtures,
  palettes,
  onApplyPalette,
}: {
  groups: GroupInfo[];
  /// Catálogo do show para o modal "Editar fixtures…" (issue 35).
  fixtures: FixtureInfo[];
  selection: number[];
  onToggleGroup: (id: number) => void;
  onAddGroup: (name: string) => void;
  onRenameGroup: (id: number, name: string) => void;
  onDeleteGroup: (id: number) => void;
  onSetGroupFixtures: (id: number, fixtures: number[]) => void;
  palettes: PaletteInfo[];
  onApplyPalette: (id: number) => void;
}) {
  const [naming, setNaming] = useState(false);
  const [name, setName] = useState("");
  const [menu, openMenu, closeMenu] = useContextMenu<GroupInfo>();
  const [renaming, setRenaming] = useState<{ id: number; name: string } | null>(null);
  const [deleting, setDeleting] = useState<GroupInfo | null>(null);
  const [editing, setEditing] = useState<GroupInfo | null>(null);
  const [draft, setDraft] = useState<Set<number>>(new Set());
  const colors = palettes.filter((palette) => palette.type === "Color");
  const positions = palettes.filter((palette) => palette.type !== "Color");
  const selected = new Set(selection);

  const openNaming = () => {
    setName(`Grupo ${groups.length + 1}`);
    setRenaming(null);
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
        {renaming && (
          <form
            aria-label="Renomear grupo"
            onSubmit={(event) => {
              event.preventDefault();
              const trimmed = renaming.name.trim();
              if (!trimmed) return;
              onRenameGroup(renaming.id, trimmed);
              setRenaming(null);
            }}
            className="flex flex-col gap-1.5 rounded-md border border-edit bg-field p-1.5"
          >
            <input
              autoFocus
              value={renaming.name}
              aria-label="Nome do grupo"
              onChange={(event) => setRenaming({ ...renaming, name: event.target.value })}
              onKeyDown={(event) => {
                if (event.key === "Escape") setRenaming(null);
              }}
              className="w-full rounded border border-line bg-control px-1.5 py-1 text-[10px] text-ink"
            />
            <div className="flex gap-1">
              <button
                type="submit"
                className="h-6 flex-1 rounded bg-edit text-[9px] font-medium text-app uppercase"
              >
                Renomear
              </button>
              <button
                type="button"
                aria-label="Cancelar renomear"
                onClick={() => setRenaming(null)}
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
              if (deleting?.id === group.id) {
                // Apagar em 2 toques (issue 35) — sem `confirm` do WebView2.
                return (
                  <div
                    key={group.id}
                    aria-label={`Apagar ${group.name}`}
                    className="flex h-8 items-center justify-between gap-1 rounded-md border border-danger bg-field px-1.5"
                  >
                    <span className="truncate text-[9px] text-danger">apagar?</span>
                    <button
                      type="button"
                      onClick={() => {
                        onDeleteGroup(group.id);
                        setDeleting(null);
                      }}
                      className="h-5 cursor-pointer rounded bg-danger px-1.5 text-[8px] font-medium text-app uppercase"
                    >
                      Apagar
                    </button>
                    <button
                      type="button"
                      aria-label="Cancelar apagar"
                      onClick={() => setDeleting(null)}
                      className="h-5 w-5 cursor-pointer rounded border border-line bg-control text-[8px] text-dim"
                    >
                      ✕
                    </button>
                  </div>
                );
              }
              return (
                <button
                  key={group.id}
                  onClick={() => onToggleGroup(group.id)}
                  disabled={group.fixtures.length === 0}
                  title={
                    group.fixtures.length === 0
                      ? `${group.name} · sem fixtures`
                      : `${group.name} · ${group.fixtures.length} aparelhos`
                  }
                  onContextMenu={(event) => openMenu(event, group)}
                  className={`h-8 truncate rounded-md border px-2 text-[10px] tracking-[0.06em] uppercase disabled:cursor-not-allowed disabled:opacity-50 ${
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
        {menu && (
          <ContextMenu
            x={menu.point.x}
            y={menu.point.y}
            label={`Grupo ${menu.payload.name}`}
            items={[
              {
                label: "Renomear…",
                onSelect: () => {
                  setNaming(false);
                  setRenaming({ id: menu.payload.id, name: menu.payload.name });
                },
              },
              {
                label: "Editar fixtures…",
                onSelect: () => {
                  setEditing(menu.payload);
                  setDraft(new Set(menu.payload.fixtures));
                },
              },
              { label: "Apagar", danger: true, onSelect: () => setDeleting(menu.payload) },
            ]}
            onClose={closeMenu}
          />
        )}
        {editing && (
          <div
            className="fixed inset-0 z-50 flex items-center justify-center bg-app/70"
            onClick={() => setEditing(null)}
          >
            <div
              role="dialog"
              aria-label={`Editar fixtures de ${editing.name}`}
              className="flex max-h-[70vh] w-[420px] flex-col rounded-lg border border-line bg-surface p-3"
              onClick={(event) => event.stopPropagation()}
            >
              <p className="text-[10px] tracking-[0.08em] text-muted uppercase">
                Fixtures · {editing.name}
              </p>
              <div className="mt-2 min-h-0 flex-1 overflow-y-auto">
                {fixtures.map((fixture) => (
                  <label
                    key={fixture.id}
                    className="flex h-8 cursor-pointer items-center gap-2 rounded px-2 hover:bg-field"
                  >
                    <input
                      type="checkbox"
                      checked={draft.has(fixture.id)}
                      onChange={() =>
                        setDraft((current) => {
                          const next = new Set(current);
                          if (next.has(fixture.id)) next.delete(fixture.id);
                          else next.add(fixture.id);
                          return next;
                        })
                      }
                      aria-label={`Incluir ${fixture.name}`}
                      className="h-3.5 w-3.5 accent-edit"
                    />
                    <span className="min-w-0 flex-1 truncate text-[11px] text-ink">
                      {fixture.name}
                    </span>
                    <span className="font-mono text-[9px] text-dim">{fixture.model}</span>
                  </label>
                ))}
              </div>
              <div className="mt-2 flex gap-2">
                <button
                  type="button"
                  onClick={() => {
                    onSetGroupFixtures(editing.id, [...draft]);
                    setEditing(null);
                  }}
                  className="h-7 flex-1 cursor-pointer rounded bg-edit text-[10px] font-medium text-app uppercase"
                >
                  Aplicar
                </button>
                <button
                  type="button"
                  onClick={() => setEditing(null)}
                  className="h-7 cursor-pointer rounded border border-line bg-control px-3 text-[10px] text-dim"
                >
                  Cancelar
                </button>
              </div>
            </div>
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
