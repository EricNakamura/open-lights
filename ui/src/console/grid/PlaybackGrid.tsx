//! Grade PLAYBACK do console (referência quadro 01): células = funções do
//! projeto, em ordem. Vazias até 33 slots (3 linhas × 11 colunas), com `+`
//! para criar cena. STORE armado grava o output atual numa célula vazia
//! (`dmxdump.to_scene`); sem STORE, `+` cria cena vazia (`scene.create`).

import type { EngineClient, FunctionInfo, SceneStateEvent } from "../../protocol";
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
}: {
  functions: FunctionInfo[];
  running: Set<number>;
  sceneStates: Record<number, SceneStateEvent>;
  storeArmed: boolean;
  hasProgrammer: boolean;
  client: EngineClient;
}) {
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
    </div>
  );
}

function SceneCell({
  index,
  fn,
  running,
  fadeIn,
  client,
}: {
  index: number;
  fn: FunctionInfo;
  running: boolean;
  fadeIn?: number;
  client: EngineClient;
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
  const create = () => {
    if (storeArmed && hasProgrammer) {
      const name = window.prompt("Nome da cena", `Cena ${number}`);
      if (name) client.send({ cmd: "programmer.store", name });
      return;
    }
    const name = window.prompt("Nome da cena", `Cena ${number}`);
    if (!name) return;
    if (storeArmed) {
      client.send({ cmd: "dmxdump.to_scene", name, nonzero_only: true });
    } else {
      client.send({ cmd: "scene.create", name });
    }
  };
  return (
    <button
      aria-label={`Célula ${number} vazia`}
      title={storeArmed ? "Gravar cena aqui" : "Criar cena"}
      onClick={create}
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
