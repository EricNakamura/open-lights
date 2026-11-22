//! Grade PLAYBACK do console (referência quadro 01): células = funções do
//! projeto, em ordem. Vazias até 33 slots (3 linhas × 11 colunas), com `+`
//! para criar cena. STORE armado grava o output atual numa célula vazia
//! (`dmxdump.to_scene`); sem STORE, `+` cria cena vazia (`scene.create`).

import type { EngineClient, FunctionInfo, SceneStateEvent } from "../../protocol";
import { useState } from "react";
import { kindTone, toneColor } from "../../lib/kinds";
import { SectionHead } from "../SectionHead";

const SLOTS = 33;
const TOTAL = 48;

export function PlaybackGrid({
  functions,
  running,
  sceneStates,
  storeArmed,
  hasProgrammer,
  client,
  onEditFunction,
}: {
  functions: FunctionInfo[];
  running: Set<number>;
  sceneStates: Record<number, SceneStateEvent>;
  storeArmed: boolean;
  hasProgrammer: boolean;
  client: EngineClient;
  onEditFunction: () => void;
}) {
  const [menu, setMenu] = useState<{ x: number; y: number; fn: FunctionInfo } | null>(null);
  const slots = Math.max(SLOTS, functions.length);
  return (
    <div className="flex min-h-0 flex-col px-4 pt-4">
      <SectionHead label="PLAYBACK · PÁGINA 1" meta={`${functions.length}/${TOTAL} CENAS`} />
      <div className="mt-3 grid grid-cols-11 items-start gap-x-[7.6px] auto-rows-[190px]">
        {Array.from({ length: slots }, (_, index) => {
          const fn = functions[index];
          return fn ? (
            <SceneCell
              key={fn.id}
              index={index}
              fn={fn}
              running={running.has(fn.id)}
              fadeIn={fn.kind === "Scene" ? sceneStates[fn.id]?.fade_in : undefined}
              client={client}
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
              storeArmed={storeArmed}
              hasProgrammer={hasProgrammer}
              client={client}
            />
          );
        })}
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
            <button
              role="menuitem"
              onClick={() => {
                setMenu(null);
                onEditFunction();
              }}
              className="w-full rounded px-2 py-1.5 text-left text-[11px] text-ink-label hover:bg-control"
            >
              {menu.fn.kind === "RGBMatrix" ? "Editar matriz (F2)" : "Editar cena (F2)"}
            </button>
          </div>
        </>
      )}
    </div>
  );
}

function SceneCell({
  index,
  fn,
  running,
  fadeIn,
  client,
  onContext,
}: {
  index: number;
  fn: FunctionInfo;
  running: boolean;
  fadeIn?: number;
  client: EngineClient;
  onContext: (event: React.MouseEvent) => void;
}) {
  const tone = kindTone(fn.kind);
  const color = toneColor(tone);
  const number = String(index + 1).padStart(2, "0");
  return (
    <button
      data-tone={tone}
      data-kind={fn.kind}
      data-running={running}
      aria-label={`Cena ${number} ${fn.name}`}
      title={`${fn.name} · ${fn.kind} · ${running ? "rodando" : "parada"}`}
      onContextMenu={onContext}
      onClick={() =>
        client.send({
          cmd: "function.set_status",
          id: fn.id,
          status: running ? "stopped" : "running",
        })
      }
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

function EmptyCell({
  index,
  storeArmed,
  hasProgrammer,
  client,
}: {
  index: number;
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
    if (storeArmed && hasProgrammer) {
      client.send({ cmd: "programmer.store", name: trimmed });
    } else if (storeArmed) {
      client.send({ cmd: "dmxdump.to_scene", name: trimmed, nonzero_only: true });
    } else {
      client.send({ cmd: "scene.create", name: trimmed });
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
