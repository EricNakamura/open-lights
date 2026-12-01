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
import { GROUP_MIME } from "../grid/drag";
import { useConsole } from "../ConsoleContext";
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
  onCreatePalette,
  onCapturePalette,
  onRenamePalette,
  onSetPaletteValue,
  onDeletePalette,
}: {
  groups: GroupInfo[];
  /// Catálogo do show para o modal "Editar fixtures…" (issue 35).
  fixtures: FixtureInfo[];
  selection: number[];
  onToggleGroup: (id: number, additive: boolean) => void;
  onAddGroup: (name: string, fixtures: number[]) => void;
  onRenameGroup: (id: number, name: string) => void;
  onDeleteGroup: (id: number) => void;
  onSetGroupFixtures: (id: number, fixtures: number[]) => void;
  palettes: PaletteInfo[];
  /// `shift` força o modo Programmer (edição) mesmo no busk (E2).
  onApplyPalette: (id: number, shift: boolean) => void;
  /// Edição de paletas no pool (issue 21).
  onCreatePalette: (kind: string, name: string, value: string) => void;
  onCapturePalette: (group: string, name: string) => void;
  onRenamePalette: (id: number, name: string) => void;
  onSetPaletteValue: (id: number, value: string) => void;
  onDeletePalette: (id: number) => void;
}) {
  const { midi } = useConsole();
  const [naming, setNaming] = useState(false);
  const [name, setName] = useState("");
  const [newGroupFixtures, setNewGroupFixtures] = useState<Set<number>>(new Set());
  const [menu, openMenu, closeMenu] = useContextMenu<GroupInfo>();
  const [paletteMenu, openPaletteMenu, closePaletteMenu] = useContextMenu<PaletteInfo>();
  const [editingPalette, setEditingPalette] = useState<PaletteInfo | null>(null);
  const [paletteGroup, setPaletteGroup] = useState("Color");
  const [deletingPalette, setDeletingPalette] = useState<PaletteInfo | null>(null);
  const [renaming, setRenaming] = useState<{ id: number; name: string } | null>(null);
  const [deleting, setDeleting] = useState<GroupInfo | null>(null);
  const [editing, setEditing] = useState<GroupInfo | null>(null);
  const [draft, setDraft] = useState<Set<number>>(new Set());
  const colors = palettes.filter((palette) => palette.type === "Color");
  const positions = palettes.filter((palette) => palette.type !== "Color");
  const selected = new Set(selection);

  const openNaming = () => {
    setName(`Grupo ${groups.length + 1}`);
    setNewGroupFixtures(new Set());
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
              if (!trimmed || newGroupFixtures.size === 0) return;
              onAddGroup(trimmed, [...newGroupFixtures]);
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
            <div className="flex items-center justify-between">
              <span className="text-[9px] tracking-[0.06em] text-dim uppercase">
                Fixtures do grupo · {newGroupFixtures.size}
              </span>
              <span className="flex gap-1">
                <button
                  type="button"
                  onClick={() =>
                    setNewGroupFixtures(new Set(fixtures.map((fixture) => fixture.id)))
                  }
                  className="text-[9px] text-edit uppercase hover:underline"
                >
                  todas
                </button>
                <button
                  type="button"
                  onClick={() => setNewGroupFixtures(new Set())}
                  className="text-[9px] text-dim uppercase hover:underline"
                >
                  nenhuma
                </button>
              </span>
            </div>
            <div className="max-h-[132px] overflow-y-auto rounded border border-line bg-control/40 p-1">
              {fixtures.length === 0 ? (
                <p className="px-1 py-0.5 text-[9px] text-dim">
                  nenhuma fixture patchada — adicione na Library
                </p>
              ) : (
                fixtures.map((fixture) => (
                  <label
                    key={fixture.id}
                    className="flex h-6 cursor-pointer items-center gap-1.5 rounded px-1 hover:bg-field"
                  >
                    <input
                      type="checkbox"
                      checked={newGroupFixtures.has(fixture.id)}
                      onChange={() =>
                        setNewGroupFixtures((current) => {
                          const next = new Set(current);
                          if (next.has(fixture.id)) next.delete(fixture.id);
                          else next.add(fixture.id);
                          return next;
                        })
                      }
                      aria-label={`Incluir ${fixture.name}`}
                      className="h-3 w-3 accent-edit"
                    />
                    <span className="min-w-0 flex-1 truncate text-[10px] text-ink">
                      {fixture.name}
                    </span>
                  </label>
                ))
              )}
            </div>
            <div className="flex gap-1">
              <button
                type="submit"
                disabled={newGroupFixtures.size === 0 || !name.trim()}
                title={
                  newGroupFixtures.size === 0
                    ? "escolha ao menos uma fixture para o grupo"
                    : undefined
                }
                className="h-6 flex-1 rounded bg-edit text-[9px] font-medium text-app uppercase disabled:cursor-not-allowed disabled:bg-control disabled:text-dim"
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
                  draggable={group.fixtures.length > 0}
                  onDragStart={(event) => {
                    // E1: arrastar o grupo para um fader cria um Group Master.
                    event.dataTransfer.setData(GROUP_MIME, String(group.id));
                    event.dataTransfer.effectAllowed = "copy";
                  }}
                  onClick={(event) =>
                    onToggleGroup(
                      group.id,
                      event.shiftKey || event.metaKey || event.ctrlKey,
                    )
                  }
                  disabled={group.fixtures.length === 0}
                  title={
                    group.fixtures.length === 0
                      ? `${group.name} · sem fixtures`
                      : `${group.name} · ${group.fixtures.length} aparelhos`
                  }
                  onContextMenu={(event) => openMenu(event, group)}
                  className={`flex h-8 items-center justify-between gap-1 rounded-md border px-2 text-[10px] tracking-[0.06em] uppercase disabled:cursor-not-allowed disabled:opacity-50 ${
                    active
                      ? "border-edit bg-edit/20 text-edit"
                      : "border-line bg-control text-ink-label hover:border-hover"
                  }`}
                >
                  <span className="min-w-0 truncate">{group.name}</span>
                  <span className="shrink-0 font-mono text-[8px] text-dim">
                    {group.fixtures.length}
                  </span>
                </button>
              );
            })}
            <Empty label="+" callback={openNaming} />
          </div>
        )}
        <p className="text-[9px] leading-tight text-dim">
          clique seleciona o grupo · shift soma · botão direito edita
        </p>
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
        <SectionHead
          label="CORES"
          meta={`${colors.length}`}
          onAdd={() => {
            setPaletteGroup("Color");
            setEditingPalette({ id: -1, name: "", type: "Color", value: "#FFFFFF" });
          }}
        />
        {colors.length === 0 ? (
          <Empty label="sem paletas no show" />
        ) : (
          <div className="grid grid-cols-6 gap-x-[7.6px] gap-y-2.5">
            {colors.map((palette) => (
              <button
                key={palette.id}
                onClick={(event) => onApplyPalette(palette.id, event.shiftKey)}
                onContextMenu={(event) => openPaletteMenu(event, palette)}
                title={`${palette.name || "cor"} (aplicar nos selecionados) · clique direito para ações`}
                aria-label={`Cor ${palette.name || palette.id}`}
                data-palette-id={palette.id}
                className="h-9 w-9 rounded-[4px] border border-line hover:border-edit"
                style={{ backgroundColor: swatch(palette.value) }}
              />
            ))}
          </div>
        )}
      </section>

      <section className="flex flex-col gap-2">
        <SectionHead
          label="POSIÇÕES & EFEITOS"
          meta={`${positions.length}`}
          onAdd={() => {
            setPaletteGroup("Position");
            setEditingPalette({ id: -1, name: "", type: "Dimmer", value: "0" });
          }}
        />
        {positions.length === 0 ? (
          <Empty label="sem paletas no show" />
        ) : (
          <div className="flex flex-col gap-1.5">
            {positions.map((palette) => (
              <button
                key={palette.id}
                onClick={(event) => onApplyPalette(palette.id, event.shiftKey)}
                onContextMenu={(event) => openPaletteMenu(event, palette)}
                title={`${palette.type} · aplicar nos selecionados · clique direito para ações`}
                className="h-[30px] truncate rounded-md border border-line bg-control px-2.5 text-left text-[10px] tracking-[0.06em] text-ink-label uppercase hover:border-hover"
              >
                {deletingPalette?.id === palette.id ? (
                  <span className="flex items-center gap-1">
                    <span className="text-danger">apagar?</span>
                    <span
                      role="button"
                      tabIndex={0}
                      aria-label={`Confirmar apagar paleta ${palette.id}`}
                      onClick={(event) => {
                        event.stopPropagation();
                        onDeletePalette(palette.id);
                        setDeletingPalette(null);
                      }}
                      onKeyDown={(event) => {
                        if (event.key === "Enter") onDeletePalette(palette.id);
                      }}
                      className="rounded bg-danger px-1 text-danger text-app"
                    >
                      Sim
                    </span>
                    <span
                      role="button"
                      tabIndex={0}
                      aria-label="Cancelar apagar paleta"
                      onClick={(event) => {
                        event.stopPropagation();
                        setDeletingPalette(null);
                      }}
                      className="text-dim"
                    >
                      ✕
                    </span>
                  </span>
                ) : (
                  palette.name || palette.type
                )}
              </button>
            ))}
          </div>
        )}
      </section>

      {paletteMenu && (
        <ContextMenu
          x={paletteMenu.point.x}
          y={paletteMenu.point.y}
          label={`Paleta ${paletteMenu.payload.name || paletteMenu.payload.id}`}
          items={[
            { label: "Editar…", onSelect: () => setEditingPalette(paletteMenu.payload) },
            {
              label: "MIDI Learn…",
              disabled: !midi?.available,
              onSelect: () =>
                midi?.learn({ kind: "palette", id: paletteMenu.payload.id }),
            },
            {
              label: "Limpar MIDI",
              disabled: !midi?.available,
              onSelect: () => midi?.clear({ kind: "palette", id: paletteMenu.payload.id }),
            },
            {
              label: "Apagar",
              danger: true,
              onSelect: () => setDeletingPalette(paletteMenu.payload),
            },
          ]}
          onClose={closePaletteMenu}
        />
      )}
      {editingPalette && (
        <PaletteForm
          palette={editingPalette}
          defaultGroup={paletteGroup}
          onCapture={onCapturePalette}
          onSave={(name, value) => {
            if (editingPalette.id < 0) {
              onCreatePalette(editingPalette.type, name, value);
            } else {
              onRenamePalette(editingPalette.id, name);
              if (value !== editingPalette.value) onSetPaletteValue(editingPalette.id, value);
            }
            setEditingPalette(null);
          }}
          onClose={() => setEditingPalette(null)}
        />
      )}
    </aside>
  );
}

/// Formulário inline de criação/edição de paleta (issue 21).
const PALETTE_GROUPS = [
  "Dimmer",
  "Position",
  "Color",
  "Gobo",
  "Beam",
  "Focus",
  "Control",
] as const;

function PaletteForm({
  palette,
  defaultGroup,
  onCapture,
  onSave,
  onClose,
}: {
  palette: PaletteInfo;
  defaultGroup: string;
  onCapture: (group: string, name: string) => void;
  onSave: (name: string, value: string) => void;
  onClose: () => void;
}) {
  const [name, setName] = useState(palette.name);
  const [value, setValue] = useState(palette.value);
  const [group, setGroup] = useState(() =>
    PALETTE_GROUPS.includes(defaultGroup as (typeof PALETTE_GROUPS)[number])
      ? defaultGroup
      : "Color",
  );
  const captured = palette.value === ""; // preset com <AttributeValues>
  return (
    <form
      aria-label="Editar paleta"
      onSubmit={(event) => {
        event.preventDefault();
        if (name.trim() && value.trim()) onSave(name.trim(), value.trim());
      }}
      className="fixed inset-0 z-50 flex items-center justify-center bg-app/70"
      onClick={(event) => {
        if (event.target === event.currentTarget) onClose();
      }}
    >
      <div
        role="dialog"
        className="flex w-[280px] flex-col gap-2 rounded-lg border border-line bg-surface p-3"
        onClick={(event) => event.stopPropagation()}
      >
        <p className="text-[10px] tracking-[0.08em] text-muted uppercase">
          {palette.id < 0 ? "Nova paleta" : `Paleta · ${palette.type}`}
        </p>
        <input
          autoFocus
          aria-label="Nome da paleta"
          value={name}
          onChange={(event) => setName(event.target.value)}
          className="h-7 rounded border border-line bg-field px-2 text-[10px] text-ink"
        />
        {palette.id < 0 ? (
          <select
            aria-label="Grupo do preset"
            value={group}
            onChange={(event) => setGroup(event.target.value)}
            className="h-7 rounded border border-line bg-field px-2 text-[10px] text-ink"
          >
            {PALETTE_GROUPS.map((option) => (
              <option key={option} value={option}>
                {option}
              </option>
            ))}
          </select>
        ) : null}
        {!captured && (
          <input
            aria-label="Valor da paleta"
            value={value}
            onChange={(event) => setValue(event.target.value)}
            className="h-7 rounded border border-line bg-field px-2 font-mono text-[10px] text-ink"
          />
        )}
        <div className="flex gap-2">
          {palette.id < 0 && (
            <button
              type="button"
              disabled={!name.trim()}
              onClick={() => {
                onCapture(group, name.trim());
                onClose();
              }}
              title="Captura os atributos do grupo na seleção do programmer"
              className="h-7 flex-1 cursor-pointer rounded border border-edit text-[10px] font-medium text-edit uppercase disabled:cursor-not-allowed disabled:border-line disabled:text-dim"
            >
              Capturar
            </button>
          )}
          <button
            type="submit"
            disabled={!name.trim() || (!captured && !value.trim())}
            className="h-7 flex-1 cursor-pointer rounded bg-edit text-[10px] font-medium text-app uppercase disabled:cursor-not-allowed disabled:bg-control disabled:text-dim"
          >
            {captured ? "Renomear" : "Salvar"}
          </button>
          <button
            type="button"
            onClick={onClose}
            className="h-7 cursor-pointer rounded border border-line bg-control px-3 text-[10px] text-dim"
          >
            Cancelar
          </button>
        </div>
      </div>
    </form>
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
