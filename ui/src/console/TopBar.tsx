//! TopBar do console (quadro 01 da referência): SETUP · LIVE/EDIT · BPM ·
//! MASTER · BLACKOUT. MASTER/BLACKOUT já operam o engine; BPM espera a
//! issue 19.

import type { EngineClient } from "../protocol";
import type { AppState } from "../store";
import { useConsole } from "./ConsoleContext";

export function TopBar({
  state,
  client,
  onSetup,
  onLegacy,
}: {
  state: AppState;
  client: EngineClient;
  onSetup: () => void;
  onLegacy: () => void;
}) {
  const { mode, setMode, blind } = useConsole();
  return (
    <header
      className={`flex h-[60px] shrink-0 items-center gap-3 border-b bg-surface px-4 ${
        blind ? "border-danger" : "border-line"
      }`}
    >
      <div className="flex flex-1 items-center gap-2">
        <button
          onClick={onSetup}
          className="h-[34px] cursor-pointer rounded-md border border-line bg-control px-4 text-[10.5px] font-medium tracking-[0.08em] text-ink-label uppercase hover:border-hover"
        >
          Setup
        </button>
        {/* TODO issue 22: atalho temporário para as telas clássicas; some no S5. */}
        <button
          onClick={onLegacy}
          title="Telas clássicas (temporário até o S5)"
          className="h-[34px] cursor-pointer rounded-md border border-line bg-control px-3 text-[10.5px] tracking-[0.08em] text-dim uppercase hover:text-muted"
        >
          Clássicas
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

      <div className="flex flex-1 items-center justify-end gap-3">
        <div
          title="BPM (TODO issue 19)"
          className="flex h-[34px] items-center gap-1.5 rounded-md border border-line bg-control px-3"
        >
          <span className="text-[9px] tracking-[0.1em] text-dim">BPM</span>
          <span className="font-mono text-sm text-dim">—</span>
        </div>
        <Master
          value={state.grandmaster}
          onChange={(value) => client.send({ cmd: "grandmaster.set", value })}
        />
        <button
          onClick={() => client.send({ cmd: "engine.blackout", on: !state.blackout })}
          className={`h-[58px] cursor-pointer px-5 text-[10.5px] font-medium tracking-[0.08em] uppercase ${
            state.blackout ? "bg-danger text-app" : "bg-control text-ink-label hover:text-ink"
          }`}
        >
          Blackout
        </button>
      </div>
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
