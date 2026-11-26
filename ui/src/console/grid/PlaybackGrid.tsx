//! Grade PLAYBACK do console (referência quadro 01): células = funções do
//! projeto, em ordem. Vazias até 33 slots (3 linhas × 11 colunas), com `+`
//! para criar cena. STORE armado grava o output atual numa célula vazia
//! (`dmxdump.to_scene`); sem STORE, `+` cria cena vazia (`scene.create`).
//!
//! Com uma página de console (issue 12) o slot de cada função vem do `.qxw`;
//! funções sem vínculo preenchem as lacunas, então nada some ao migrar um show
//! sequencial. Cada célula criada vincula a cena ao slot (page/slot no comando).
//!
//! O menu da célula é a casa das ações por função (issue 22): carregar no
//! programmer (UPDATE), renomear e apagar — sem `prompt`/`confirm` (não existem
//! no WebView2): renomear é input inline e apagar pede um segundo toque.

import type { ConsolePageInfo, EngineClient, FunctionInfo, SceneStateEvent } from "../../protocol";
import { useState } from "react";
import { kindTone, toneColor } from "../../lib/kinds";
import { SectionHead } from "../SectionHead";

const SLOTS = 33;
const TOTAL = 48;

/// Slot → função da página. Sem página, é o sequencial de hoje. Com página, os
/// vinculados ficam no slot e as funções soltas preenchem as lacunas na ordem.
function consoleSlots(
  functions: FunctionInfo[],
  page?: ConsolePageInfo,
): (FunctionInfo | undefined)[] {
  if (!page) {
    const count = Math.max(SLOTS, functions.length);
    return Array.from({ length: count }, (_, index) => functions[index]);
  }
  const byId = new Map(functions.map((fn) => [fn.id, fn]));
  const bound = new Map<number, FunctionInfo>();
  for (const cell of page.cells) {
    const fn = byId.get(cell.function);
    if (fn && cell.slot < TOTAL && !bound.has(cell.slot)) bound.set(cell.slot, fn);
  }
  const used = new Set([...bound.values()].map((fn) => fn.id));
  let cursor = 0;
  for (const fn of functions) {
    if (used.has(fn.id)) continue;
    while (bound.has(cursor)) cursor += 1;
    if (cursor >= TOTAL) break;
    bound.set(cursor, fn);
    used.add(fn.id);
    cursor += 1;
  }
  const count = Math.max(SLOTS, ...[...bound.keys()].map((slot) => slot + 1));
  return Array.from({ length: Math.min(count, TOTAL) }, (_, index) => bound.get(index));
}

export function PlaybackGrid({
  functions,
  pages,
  running,
  sceneStates,
  storeArmed,
  hasProgrammer,
  client,
  onEditMatrix,
}: {
  functions: FunctionInfo[];
  pages: ConsolePageInfo[];
  running: Set<number>;
  sceneStates: Record<number, SceneStateEvent>;
  storeArmed: boolean;
  hasProgrammer: boolean;
  client: EngineClient;
  onEditMatrix: (id: number) => void;
}) {
  const [menu, setMenu] = useState<{ x: number; y: number; fn: FunctionInfo } | null>(null);
  const [editing, setEditing] = useState<{ id: number; mode: CellEdit } | null>(null);
  const page = pages[0];
  const slots = consoleSlots(functions, page);
  const openEdit = (fn: FunctionInfo, mode: CellEdit) => {
    setMenu(null);
    setEditing({ id: fn.id, mode });
  };
  return (
    <div className="flex min-h-0 flex-col px-4 pt-4">
      <SectionHead
        label={`PLAYBACK · PÁGINA ${(page?.id ?? 0) + 1}`}
        meta={`${functions.length}/${TOTAL} CENAS`}
      />
      <div className="mt-3 grid grid-cols-11 items-start gap-x-[7.6px] auto-rows-[190px]">
        {slots.map((fn, index) =>
          fn ? (
            <SceneCell
              key={fn.id}
              index={index}
              fn={fn}
              running={running.has(fn.id)}
              fadeIn={fn.kind === "Scene" ? sceneStates[fn.id]?.fade_in : undefined}
              page={page?.id ?? 0}
              storeArmed={storeArmed}
              hasProgrammer={hasProgrammer}
              client={client}
              editing={editing?.id === fn.id ? editing.mode : null}
              onEdit={(mode) => (mode ? openEdit(fn, mode) : setEditing(null))}
              onContext={(event) => {
                event.preventDefault();
                setMenu({
                  x: Math.min(event.clientX, window.innerWidth - 200),
                  y: Math.min(event.clientY, window.innerHeight - 80),
                  fn,
                });
              }}
            />
          ) : (
            <EmptyCell
              key={`empty-${index}`}
              index={index}
              page={page?.id ?? 0}
              storeArmed={storeArmed}
              hasProgrammer={hasProgrammer}
              client={client}
            />
          ),
        )}
      </div>
      {menu && (
        <>
          <div
            className="fixed inset-0 z-40"
            onClick={() => setMenu(null)}
            onContextMenu={(event) => {
              event.preventDefault();
              setMenu(null);
            }}
          />
          <div
            role="menu"
            className="fixed z-50 min-w-[180px] rounded-lg border border-line bg-surface p-1 shadow-lg"
            style={{ left: menu.x, top: menu.y }}
          >
            {menu.fn.kind === "Scene" && (
              <button
                role="menuitem"
                onClick={() => {
                  setMenu(null);
                  client.send({ cmd: "programmer.load_scene", id: menu.fn.id });
                }}
                className="w-full rounded px-2 py-1.5 text-left text-[11px] text-ink-label hover:bg-control"
              >
                Carregar no programmer
              </button>
            )}
            {menu.fn.kind === "RGBMatrix" && (
              <button
                role="menuitem"
                onClick={() => {
                  setMenu(null);
                  onEditMatrix(menu.fn.id);
                }}
                className="w-full rounded px-2 py-1.5 text-left text-[11px] text-ink-label hover:bg-control"
              >
                Editar matriz…
              </button>
            )}
            <button
              role="menuitem"
              onClick={() => openEdit(menu.fn, "rename")}
              className="w-full rounded px-2 py-1.5 text-left text-[11px] text-ink-label hover:bg-control"
            >
              Renomear…
            </button>
            <button
              role="menuitem"
              onClick={() => openEdit(menu.fn, "delete")}
              className="w-full rounded px-2 py-1.5 text-left text-[11px] text-danger hover:bg-control"
            >
              Apagar
            </button>
          </div>
        </>
      )}
    </div>
  );
}

type CellEdit = "rename" | "delete";

function SceneCell({
  index,
  fn,
  running,
  fadeIn,
  page,
  storeArmed,
  hasProgrammer,
  client,
  editing,
  onEdit,
  onContext,
}: {
  index: number;
  fn: FunctionInfo;
  running: boolean;
  fadeIn?: number;
  page: number;
  storeArmed: boolean;
  hasProgrammer: boolean;
  client: EngineClient;
  editing: CellEdit | null;
  onEdit: (mode: CellEdit | null) => void;
  onContext: (event: React.MouseEvent) => void;
}) {
  const tone = kindTone(fn.kind);
  const color = toneColor(tone);
  const number = String(index + 1).padStart(2, "0");
  // STORE armado sobre uma cena ocupada reescreve a cena vinculada (issue 13).
  const storeIntoCell = storeArmed && hasProgrammer && fn.kind === "Scene";

  if (editing === "rename") {
    return <RenameForm fn={fn} client={client} onClose={() => onEdit(null)} />;
  }
  if (editing === "delete") {
    return <DeleteConfirm fn={fn} client={client} onClose={() => onEdit(null)} />;
  }
  return (
    <button
      data-tone={tone}
      data-kind={fn.kind}
      data-running={running}
      aria-label={`Cena ${number} ${fn.name}`}
      title={`${fn.name} · ${fn.kind} · ${storeIntoCell ? "STORE" : running ? "rodando" : "parada"}`}
      onContextMenu={onContext}
      onClick={() => {
        if (storeIntoCell) {
          client.send({ cmd: "programmer.store", name: fn.name, page, slot: index });
          return;
        }
        client.send({
          cmd: "function.set_status",
          id: fn.id,
          status: running ? "stopped" : "running",
        });
      }}
      style={{
        borderColor: color,
        backgroundColor: `color-mix(in srgb, ${color} ${running ? "20%" : "10%"}, transparent)`,
      }}
      className="flex h-20 w-full flex-col justify-between rounded-lg border p-2 text-left"
    >
      <span className="font-mono text-[9px]" style={{ color }}>
        {number}
      </span>
      <span className="min-w-0">
        <span className="block truncate text-[11px] text-ink uppercase">{fn.name}</span>
        {fadeIn !== undefined && (
          <span className="block font-mono text-[9px]" style={{ color }}>
            {(fadeIn / 1000).toFixed(1)}s
          </span>
        )}
      </span>
    </button>
  );
}

/// Renomear inline (issue 22): o WebView2 não tem `prompt`; o input entra na
/// própria célula, como a nomeação das células vazias.
function RenameForm({
  fn,
  client,
  onClose,
}: {
  fn: FunctionInfo;
  client: EngineClient;
  onClose: () => void;
}) {
  const [name, setName] = useState(fn.name);
  return (
    <form
      onSubmit={(event) => {
        event.preventDefault();
        const trimmed = name.trim();
        if (!trimmed) return;
        client.send({ cmd: "function.rename", id: fn.id, name: trimmed });
        onClose();
      }}
      aria-label={`Renomear ${fn.name}`}
      className="flex h-20 w-full flex-col justify-between rounded-lg border border-edit bg-field p-1.5"
    >
      <input
        autoFocus
        value={name}
        aria-label="Nome da função"
        onChange={(event) => setName(event.target.value)}
        onKeyDown={(event) => {
          if (event.key === "Escape") onClose();
        }}
        className="w-full rounded border border-line bg-control px-1 py-0.5 text-[10px] text-ink"
      />
      <div className="flex gap-1">
        <button
          type="submit"
          className="h-5 flex-1 rounded bg-edit text-[9px] font-medium text-app uppercase"
        >
          Renomear
        </button>
        <button
          type="button"
          aria-label="Cancelar"
          onClick={onClose}
          className="h-5 w-6 rounded border border-line bg-control text-[9px] text-dim"
        >
          ✕
        </button>
      </div>
    </form>
  );
}

/// Apagar com confirmação em dois toques (issue 22) — sem `confirm` do
/// WebView2; substitui o apagar direto dos editores clássicos.
function DeleteConfirm({
  fn,
  client,
  onClose,
}: {
  fn: FunctionInfo;
  client: EngineClient;
  onClose: () => void;
}) {
  return (
    <div
      aria-label={`Apagar ${fn.name}`}
      className="flex h-20 w-full flex-col justify-between rounded-lg border border-danger bg-field p-1.5"
    >
      <span className="min-w-0 truncate text-[10px] text-danger">
        apagar «{fn.name}»?
      </span>
      <div className="flex gap-1">
        <button
          type="button"
          onClick={() => {
            client.send({ cmd: "function.delete", id: fn.id });
            onClose();
          }}
          className="h-5 flex-1 rounded bg-danger text-[9px] font-medium text-app uppercase"
        >
          Apagar
        </button>
        <button
          type="button"
          aria-label="Cancelar"
          onClick={onClose}
          className="h-5 w-6 rounded border border-line bg-control text-[9px] text-dim"
        >
          ✕
        </button>
      </div>
    </div>
  );
}

function EmptyCell({
  index,
  page,
  storeArmed,
  hasProgrammer,
  client,
}: {
  index: number;
  page: number;
  storeArmed: boolean;
  hasProgrammer: boolean;
  client: EngineClient;
}) {
  const number = String(index + 1).padStart(2, "0");
  const [naming, setNaming] = useState(false);
  const [name, setName] = useState(`Cena ${number}`);

  const submit = () => {
    const trimmed = name.trim();
    if (!trimmed) return;
    // `page`/`slot` vinculam a cena criada a esta célula (issue 12).
    if (storeArmed && hasProgrammer) {
      client.send({ cmd: "programmer.store", name: trimmed, page, slot: index });
    } else if (storeArmed) {
      client.send({
        cmd: "dmxdump.to_scene",
        name: trimmed,
        nonzero_only: true,
        page,
        slot: index,
      });
    } else {
      client.send({ cmd: "scene.create", name: trimmed, page, slot: index });
    }
    setNaming(false);
  };

  if (naming) {
    return (
      <form
        onSubmit={(event) => {
          event.preventDefault();
          submit();
        }}
        aria-label={`Nome da célula ${number}`}
        className="flex h-20 w-full flex-col justify-between rounded-lg border border-edit bg-field p-1.5"
      >
        <input
          autoFocus
          value={name}
          aria-label="Nome da cena"
          onChange={(event) => setName(event.target.value)}
          onKeyDown={(event) => {
            if (event.key === "Escape") setNaming(false);
          }}
          className="w-full rounded border border-line bg-control px-1 py-0.5 text-[10px] text-ink"
        />
        <div className="flex gap-1">
          <button
            type="submit"
            className="h-5 flex-1 rounded bg-edit text-[9px] font-medium text-app uppercase"
          >
            {storeArmed ? "Gravar" : "Criar"}
          </button>
          <button
            type="button"
            aria-label="Cancelar"
            onClick={() => setNaming(false)}
            className="h-5 w-6 rounded border border-line bg-control text-[9px] text-dim"
          >
            ✕
          </button>
        </div>
      </form>
    );
  }

  return (
    <button
      aria-label={`Célula ${number} vazia`}
      title={storeArmed ? "Gravar cena aqui" : "Criar cena"}
      onClick={() => setNaming(true)}
      className={`group flex h-20 w-full items-center justify-center rounded-lg border border-dashed ${
        storeArmed ? "border-edit/60" : "border-track hover:border-hover"
      }`}
    >
      {storeArmed ? (
        <span className="text-[9px] font-medium tracking-[0.08em] text-edit uppercase">
          Gravar aqui
        </span>
      ) : (
        <span className="text-[18px] text-track opacity-0 transition-opacity group-hover:opacity-100">
          +
        </span>
      )}
    </button>
  );
}
