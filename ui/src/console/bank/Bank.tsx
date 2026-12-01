//! Bancadas do console (referência quadro 01). No modo **GRUPOS** é um fader
//! por grupo (master dimmer, issue 15); no modo **PLAYBACK** são 8 faders
//! atribuíveis a funções com modo Intensidade/Temp/Velocidade (`console-ajustes`
//! #04).
//! Drag → `group.set_master`/`console.fader_value`; FLASH sobe o grupo a 100%
//! momentaneamente e restaura no release (ponteiro ou teclado).

import { useRef, useState } from "react";
import type {
  ConsoleFaderInfo,
  ConsoleFaderMode,
  EngineClient,
  FunctionInfo,
  GroupInfo,
} from "../../protocol";
import { SectionHead } from "../SectionHead";
import { FaderConfigModal } from "./FaderConfigModal";

const FADER_SLOTS = 8;

const MODE_LABEL: Record<ConsoleFaderMode, string> = {
  intensity: "INT",
  temp: "TEMP",
  speed: "VEL",
};

export function Bank({
  groups,
  altered,
  faders,
  functions,
  client,
  height,
}: {
  groups: GroupInfo[];
  /// Ids de grupos com alguma fixture com valor staged no programmer.
  altered: Set<number>;
  faders: ConsoleFaderInfo[];
  functions: FunctionInfo[];
  client: EngineClient;
  height: number;
}) {
  const [view, setView] = useState<"groups" | "playback">(
    faders.length > 0 ? "playback" : "groups",
  );
  const [configSlot, setConfigSlot] = useState<number | null>(null);
  const bySlot = new Map(faders.map((fader) => [fader.slot, fader]));
  const configuring = configSlot === null ? undefined : bySlot.get(configSlot);
  const meta =
    view === "groups"
      ? `${groups.length} ${groups.length === 1 ? "BANCADA" : "BANCADAS"}`
      : `${faders.length} ${faders.length === 1 ? "FADER" : "FADERS"}`;

  return (
    <section
      aria-label="Bancadas"
      style={{ height }}
      className="flex shrink-0 flex-col px-4 pt-4 pb-3"
    >
      <div className="flex items-center gap-3">
        <div className="min-w-0 flex-1">
          <SectionHead label="BANCADAS · FADERS" meta={meta} />
        </div>
        <div className="flex items-center gap-[3px] rounded-lg border border-line bg-field p-[3px]">
          <ViewPill active={view === "groups"} onClick={() => setView("groups")}>
            Grupos
          </ViewPill>
          <ViewPill active={view === "playback"} onClick={() => setView("playback")}>
            Playback
          </ViewPill>
        </div>
      </div>

      {view === "groups" ? (
        groups.length === 0 ? (
          <p className="mt-3 rounded-md border border-dashed border-track px-3 py-2 text-[10px] text-dim">
            sem bancadas no show
          </p>
        ) : (
          <div className="mt-3 flex min-h-0 flex-1 gap-3 overflow-x-auto pb-1">
            {groups.map((group) => (
              <BankFader
                key={group.id}
                group={group}
                altered={altered.has(group.id)}
                client={client}
              />
            ))}
          </div>
        )
      ) : (
        <div className="mt-3 flex min-h-0 flex-1 gap-3 overflow-x-auto pb-1">
          {Array.from({ length: FADER_SLOTS }, (_, slot) => {
            const fader = bySlot.get(slot);
            return fader ? (
              <PlaybackFader
                key={slot}
                fader={fader}
                name={
                  functions.find((fn) => fn.id === fader.function)?.name ??
                  `Função ${fader.function}`
                }
                client={client}
                onConfig={() => setConfigSlot(slot)}
              />
            ) : (
              <EmptyFader key={slot} slot={slot} onConfig={() => setConfigSlot(slot)} />
            );
          })}
        </div>
      )}

      {configSlot !== null && (
        <FaderConfigModal
          slot={configSlot}
          fader={configuring}
          functions={functions}
          onSave={(functionId, mode) => {
            client.send({
              cmd: "console.set_fader",
              slot: configSlot,
              function: functionId,
              mode,
            });
            setConfigSlot(null);
          }}
          onRemove={() => {
            client.send({
              cmd: "console.set_fader",
              slot: configSlot,
              function: null,
              mode: configuring?.mode ?? "intensity",
            });
            setConfigSlot(null);
          }}
          onClose={() => setConfigSlot(null)}
        />
      )}
    </section>
  );
}

function ViewPill({
  active,
  onClick,
  children,
}: {
  active: boolean;
  onClick: () => void;
  children: React.ReactNode;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      className={`h-[24px] cursor-pointer rounded-md px-3 text-[9px] font-medium tracking-[0.08em] uppercase ${
        active ? "bg-track text-ink" : "text-dim hover:text-muted"
      }`}
    >
      {children}
    </button>
  );
}

function PlaybackFader({
  fader,
  name,
  client,
  onConfig,
}: {
  fader: ConsoleFaderInfo;
  name: string;
  client: EngineClient;
  onConfig: () => void;
}) {
  const percent = Math.round((fader.value / 255) * 100);
  // Mesmo mapa do engine: 128 = 1×, 0 = 0,25×, 255 ≈ 3,94×.
  const factor = 2 ** ((fader.value - 128) / 64);
  const value = fader.mode === "speed" ? `${factor.toFixed(2)}×` : `${percent}%`;
  const color = fader.mode === "temp" ? "text-edit" : "text-accent";
  const bar = fader.mode === "temp" ? "bg-edit" : "bg-accent";
  const grip = fader.mode === "temp" ? "border-edit bg-edit" : "border-app bg-ink";

  return (
    <div className="flex h-full w-[181px] shrink-0 flex-col gap-2 pb-1">
      <button
        type="button"
        onClick={onConfig}
        title={`${name} — configurar fader`}
        className="flex w-full items-start gap-1 text-left"
      >
        <span className="line-clamp-2 min-w-0 flex-1 break-words text-[10px] leading-tight tracking-[0.06em] text-ink uppercase">
          {name}
        </span>
        <span
          className={`rounded bg-track px-1 font-mono text-[8px] uppercase ${
            fader.mode === "temp" ? "text-edit" : "text-accent"
          }`}
        >
          {MODE_LABEL[fader.mode]}
        </span>
        <span aria-hidden className="text-[9px] text-dim">
          ⚙
        </span>
      </button>
      <div className={`text-center font-mono text-[11px] ${color}`}>{value}</div>
      <div className="relative mx-auto min-h-[40px] w-7 flex-1">
        <div className="absolute inset-y-0 left-1/2 w-1.5 -translate-x-1/2 rounded-full border border-line bg-field" />
        <div
          className={`absolute bottom-0 left-1/2 w-1.5 -translate-x-1/2 rounded-full ${bar}`}
          style={{ height: `${percent}%` }}
        />
        <div
          className={`absolute left-1/2 h-4 w-[26px] -translate-x-1/2 rounded-[3px] border ${grip}`}
          style={{ bottom: `calc(${percent}% - 8px)` }}
        />
        <input
          type="range"
          min={0}
          max={255}
          value={fader.value}
          aria-label={`Fader ${fader.slot + 1} ${name} nível`}
          onChange={(event) =>
            client.send({
              cmd: "console.fader_value",
              slot: fader.slot,
              value: Number(event.target.value),
            })
          }
          style={{ writingMode: "vertical-lr", direction: "rtl" }}
          className="absolute inset-0 h-full w-full cursor-pointer opacity-0"
        />
      </div>
      <button
        type="button"
        onClick={onConfig}
        className="h-[30px] w-full cursor-pointer rounded-md border border-line bg-control text-[9px] tracking-[0.1em] text-ink-label uppercase hover:border-hover"
      >
        Configurar
      </button>
    </div>
  );
}

function EmptyFader({ slot, onConfig }: { slot: number; onConfig: () => void }) {
  return (
    <button
      type="button"
      onClick={onConfig}
      aria-label={`Adicionar fader ${slot + 1}`}
      className="group flex h-full w-[181px] shrink-0 flex-col items-center justify-center gap-2 rounded-md border border-dashed border-track text-dim hover:border-hover hover:text-ink-label"
    >
      <span className="text-[9px] tracking-[0.08em] uppercase">Fader {slot + 1}</span>
      <span aria-hidden className="text-[18px] text-track group-hover:text-dim">
        +
      </span>
      <span className="text-[9px] tracking-[0.08em] uppercase">Atribuir função</span>
    </button>
  );
}

function BankFader({
  group,
  altered,
  client,
}: {
  group: GroupInfo;
  altered: boolean;
  client: EngineClient;
}) {
  const previous = useRef(group.master);
  const percent = Math.round((group.master / 255) * 100);
  const dim = group.master === 0;
  const set = (value: number) =>
    client.send({ cmd: "group.set_master", id: group.id, value });

  const flashOn = () => {
    previous.current = group.master;
    set(255);
  };
  const flashOff = () => set(previous.current);

  return (
    <div
      data-altered={altered}
      className="flex h-full w-[181px] shrink-0 flex-col gap-2 pb-1"
    >
      <div
        className={`truncate text-[10px] tracking-[0.06em] uppercase ${
          altered ? "text-danger" : dim ? "text-dim" : "text-ink"
        }`}
      >
        {group.name || `Grupo ${group.id}`}
      </div>
      <div
        className={`text-center font-mono text-[11px] ${
          altered ? "text-danger" : dim ? "text-dim" : "text-accent"
        }`}
      >
        {percent}%
      </div>
      <div className="relative mx-auto min-h-[40px] w-7 flex-1">
        <div className="absolute inset-y-0 left-1/2 w-1.5 -translate-x-1/2 rounded-full border border-line bg-field" />
        <div
          className={`absolute bottom-0 left-1/2 w-1.5 -translate-x-1/2 rounded-full ${
            altered ? "bg-danger" : "bg-accent"
          }`}
          style={{ height: `${percent}%` }}
        />
        <div
          className={`absolute left-1/2 h-4 w-[26px] -translate-x-1/2 rounded-[3px] border ${
            altered ? "border-danger bg-danger" : "border-app bg-ink"
          }`}
          style={{ bottom: `calc(${percent}% - 8px)` }}
        />
        <input
          type="range"
          min={0}
          max={255}
          value={group.master}
          aria-label={`${group.name || `Grupo ${group.id}`} nível`}
          onChange={(event) => set(Number(event.target.value))}
          style={{ writingMode: "vertical-lr", direction: "rtl" }}
          className="absolute inset-0 h-full w-full cursor-pointer opacity-0"
        />
      </div>
      <button
        onPointerDown={flashOn}
        onPointerUp={flashOff}
        onPointerCancel={flashOff}
        onPointerLeave={flashOff}
        onKeyDown={(event) => {
          if (event.key === "Enter" || event.key === " ") {
            event.preventDefault();
            flashOn();
          }
        }}
        onKeyUp={(event) => {
          if (event.key === "Enter" || event.key === " ") flashOff();
        }}
        className={`h-[30px] w-full rounded-md border text-[9px] tracking-[0.1em] uppercase ${
          dim
            ? "border-track bg-transparent text-dim"
            : "border-line bg-control text-ink-label hover:border-hover"
        }`}
      >
        Flash
      </button>
    </div>
  );
}
