//! TopBar do console (quadro 01 da referência): SETUP · LIVE/EDIT · BPM ·
//! MASTER · BLACKOUT. MASTER/BLACKOUT operam o engine; o BPM commita no
//! blur/Enter; a barra mostra o estado da conexão e o botão de salvar
//! (issues 37/44).

import { useEffect, useState } from "react";
import type { EngineClient } from "../protocol";
import type { AppState } from "../store";
import { NEW_SHOW_FILE, saveProject } from "../projectFiles";
import { ProjectPathModal } from "../setup/modals/ProjectPathModal";
import { useConsole } from "./ConsoleContext";

export function TopBar({
  state,
  client,
  onSetup,
}: {
  state: AppState;
  client: EngineClient;
  onSetup: () => void;
}) {
  const { mode, setMode, walkActive, setWalkActive } = useConsole();
  // BPM: digitar não dispara por tecla (issue 38); commit no blur/Enter.
  const [bpm, setBpm] = useState(state.bpm ? String(state.bpm) : "");
  useEffect(() => setBpm(state.bpm ? String(state.bpm) : ""), [state.bpm]);
  const commitBpm = () => {
    const parsed = Math.max(0, Math.min(300, Number(bpm) || 0));
    setBpm(parsed ? String(parsed) : "");
    if (parsed !== state.bpm) client.send({ cmd: "engine.set_bpm", bpm: parsed });
  };
  // PANIC (issue 49): para todas as funções — confirmação em 2 toques, como o
  // apagar da célula (issue 22); BLACKOUT zera a saída, mas não para funções.
  const [panicArmed, setPanicArmed] = useState(false);
  const [saveAsOpen, setSaveAsOpen] = useState(false);
  const connected = state.status === "open";
  return (
    <header
      className={`flex h-[60px] shrink-0 items-center gap-3 border-b bg-surface px-4 ${
        state.blind ? "border-danger" : "border-line"
      }`}
    >
      <div className="flex flex-1 items-center gap-2">
        <button
          onClick={onSetup}
          title="SETUP · instalação e funções (F9)"
          className="h-[34px] cursor-pointer rounded-md border border-line bg-control px-4 text-[10.5px] font-medium tracking-[0.08em] text-ink-label uppercase hover:border-hover"
        >
          Setup
        </button>
        <button
          onClick={() =>
            void saveProject(client, state.projectPath, () => setSaveAsOpen(true))
          }
          disabled={!state.projectDirty}
          title={
            state.projectDirty
              ? "Salvar o projeto (Ctrl+S)"
              : "Projeto sem alterações"
          }
          className="h-[34px] cursor-pointer rounded-md border border-line bg-control px-4 text-[10.5px] font-medium tracking-[0.08em] text-ink-label uppercase hover:border-hover disabled:cursor-not-allowed disabled:text-dim"
        >
          Salvar
        </button>
      </div>

      <div className="flex items-center gap-[3px] rounded-lg border border-line bg-field p-[3px]">
        <ModePill active={mode === "live"} tone="live" onClick={() => setMode("live")}>
          Live
        </ModePill>
        <ModePill active={mode === "edit"} tone="edit" onClick={() => setMode("edit")}>
          Edit
        </ModePill>
      </div>
      <button
        onClick={() => setWalkActive(!walkActive)}
        disabled={state.programmer.selection.length === 0}
        title="Walk: acende um aparelho por vez para conferir o rig"
        className={`h-[34px] cursor-pointer rounded-md border px-3 text-[10.5px] font-medium tracking-[0.08em] uppercase disabled:cursor-not-allowed disabled:opacity-40 ${
          walkActive
            ? "border-edit bg-edit/20 text-edit"
            : "border-line bg-control text-ink-label hover:border-hover"
        }`}
      >
        Walk
      </button>

      <div className="flex flex-1 items-center justify-end gap-3">
        {!connected && (
          <span
            role="status"
            className={`flex h-[34px] items-center gap-1.5 rounded-md border px-3 text-[9px] tracking-[0.1em] uppercase ${
              state.status === "closed" ? "border-danger/60 text-danger" : "border-line text-dim"
            }`}
          >
            <span aria-hidden>{state.status === "closed" ? "●" : "○"}</span>
            {state.status === "closed" ? "Engine offline · reconectando" : "Conectando…"}
          </span>
        )}
        <div
          title="BPM do gerador de batidas (tap no EDIT)"
          className="flex h-[34px] items-center gap-1.5 rounded-md border border-line bg-control px-3"
        >
          <span className="text-[9px] tracking-[0.1em] text-dim">BPM</span>
          <input
            aria-label="BPM"
            type="number"
            min={0}
            max={300}
            value={bpm}
            placeholder="—"
            onChange={(event) => setBpm(event.target.value)}
            onBlur={commitBpm}
            onKeyDown={(event) => {
              if (event.key === "Enter") commitBpm();
            }}
            className="w-[44px] bg-transparent font-mono text-sm text-ink outline-none placeholder:text-dim"
          />
        </div>
        <Master
          value={state.grandmaster}
          onChange={(value) => client.send({ cmd: "grandmaster.set", value })}
        />
        {panicArmed ? (
          <div
            aria-label="Confirmar panic"
            className="flex h-[58px] items-center gap-2 rounded-md border border-danger bg-danger/10 px-3"
          >
            <span className="text-[9px] tracking-[0.1em] text-danger uppercase">
              Parar tudo?
            </span>
            <button
              onClick={() => {
                client.send({ cmd: "engine.stop_all" });
                setPanicArmed(false);
              }}
              className="h-[34px] cursor-pointer rounded bg-danger px-3 text-[10.5px] font-medium tracking-[0.08em] text-app uppercase"
            >
              Parar
            </button>
            <button
              type="button"
              aria-label="Cancelar panic"
              onClick={() => setPanicArmed(false)}
              className="h-[34px] w-[34px] cursor-pointer rounded border border-line bg-control text-[10px] text-dim"
            >
              ✕
            </button>
          </div>
        ) : (
          <button
            onClick={() => setPanicArmed(true)}
            title="Para todas as funções rodando (confirma em 2 toques)"
            className="h-[58px] cursor-pointer border border-danger/60 px-4 text-[10.5px] font-medium tracking-[0.08em] text-danger uppercase hover:bg-danger/10"
          >
            Panic
          </button>
        )}
        <button
          onClick={() => client.send({ cmd: "engine.blackout", on: !state.blackout })}
          className={`h-[58px] cursor-pointer px-5 text-[10.5px] font-medium tracking-[0.08em] uppercase ${
            state.blackout ? "bg-danger text-app" : "bg-control text-ink-label hover:text-ink"
          }`}
        >
          Blackout
        </button>
      </div>

      {saveAsOpen && (
        <ProjectPathModal
          title="Salvar show"
          inputLabel="Caminho do arquivo"
          submitLabel="Salvar"
          initial={NEW_SHOW_FILE}
          onSubmit={(path) => client.send({ cmd: "engine.save_project", path })}
          onClose={() => setSaveAsOpen(false)}
        />
      )}
    </header>
  );
}

function ModePill({
  active,
  tone,
  onClick,
  children,
}: {
  active: boolean;
  tone: "live" | "edit";
  onClick: () => void;
  children: React.ReactNode;
}) {
  const activeClass =
    tone === "live" ? "bg-accent/20 text-accent" : "bg-edit/20 text-edit";
  return (
    <button
      onClick={onClick}
      className={`h-[26px] cursor-pointer rounded-md px-4 text-[10.5px] font-medium tracking-[0.08em] uppercase ${
        active ? activeClass : "text-dim hover:text-muted"
      }`}
    >
      {children}
    </button>
  );
}

/// MASTER: trilho 6px + thumb 14×18 sobre um input range invisível (como na
/// referência). O value é o grandmaster 0–255.
function Master({ value, onChange }: { value: number; onChange: (value: number) => void }) {
  const percent = Math.round((value / 255) * 100);
  return (
    <div className="flex h-[58px] items-center gap-2">
      <span className="text-[9px] tracking-[0.1em] text-dim">MASTER</span>
      <div className="relative h-[34px] w-[140px]">
        <div className="absolute inset-x-0 top-1/2 h-[6px] -translate-y-1/2 rounded bg-track" />
        <div
          className="absolute top-1/2 left-0 h-[6px] -translate-y-1/2 rounded bg-accent"
          style={{ width: `${percent}%` }}
        />
        <div
          className="absolute top-1/2 h-[18px] w-[14px] -translate-y-1/2 rounded-[3px] bg-ink"
          style={{ left: `calc(${percent}% - 7px)` }}
        />
        <input
          type="range"
          min={0}
          max={255}
          value={value}
          aria-label="Master"
          onChange={(event) => onChange(Number(event.target.value))}
          className="absolute inset-0 w-full cursor-pointer opacity-0"
        />
      </div>
      <span className="w-[38px] text-right font-mono text-[15px] text-accent">{percent}%</span>
    </div>
  );
}
