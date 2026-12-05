//! Bancadas do console (referência quadro 01). No modo **GRUPOS** é um fader
//! por grupo (master dimmer, issue 15); no modo **PLAYBACK** são 8 faders
//! atribuíveis a funções com modo Intensidade/Temp/Velocidade (`console-ajustes`
//! #04) ou Group Master (E1).
//! Drag → `group.set_master`/`console.fader_value`; FLASH sobe o grupo a 100%
//! momentaneamente e restaura no release (ponteiro ou teclado).
//!
//! E1: arrastar uma célula de função ou um grupo para um fader vincula direto
//! (sem `FaderConfigModal`) e, com STORE armado, clicar num fader grava o
//! programmer nele (`console.store_to_fader`).

import { useEffect, useRef, useState } from "react";
import type {
  ConsoleFaderInfo,
  ConsoleFaderMode,
  ConsoleStoreMode,
  EngineClient,
  FunctionInfo,
  GroupInfo,
} from "../../protocol";
import { SectionHead } from "../SectionHead";
import { FUNCTION_MIME, GROUP_MIME, PALETTE_MIME, dragId, hasDragType } from "../grid/drag";
import { FaderConfigModal } from "./FaderConfigModal";
import { ContextMenu, useContextMenu } from "@openlights/context-menu";
import { useConsole } from "../ConsoleContext";
import { SliderInput } from "../SliderInput";

const FADER_SLOTS = 8;

const MODE_LABEL: Record<ConsoleFaderMode, string> = {
  intensity: "INT",
  temp: "TEMP",
  speed: "VEL",
  group: "GRP",
  speed_master: "SPD",
  size_master: "SZE",
};

export function Bank({
  groups,
  altered,
  faders,
  functions,
  client,
  height,
  storeArmed,
  hasProgrammer,
  onStored,
}: {
  groups: GroupInfo[];
  /// Ids de grupos com alguma fixture com valor staged no programmer.
  altered: Set<number>;
  faders: ConsoleFaderInfo[];
  functions: FunctionInfo[];
  client: EngineClient;
  height: number;
  /// STORE armado: clicar num fader grava o programmer nele (E1).
  storeArmed: boolean;
  hasProgrammer: boolean;
  onStored: () => void;
}) {
  const [view, setView] = useState<"groups" | "playback">(
    faders.length > 0 ? "playback" : "groups",
  );
  const [configSlot, setConfigSlot] = useState<number | null>(null);
  const [confirmSlot, setConfirmSlot] = useState<number | null>(null);
  const [dragOver, setDragOver] = useState<number | null>(null);
  const { midi } = useConsole();
  const [faderMenu, openFaderMenu, closeFaderMenu] = useContextMenu<{
    slot: number;
    fader?: ConsoleFaderInfo;
  }>();
  const bySlot = new Map(faders.map((fader) => [fader.slot, fader]));
  const configuring = configSlot === null ? undefined : bySlot.get(configSlot);
  const meta =
    view === "groups"
      ? `${groups.length} ${groups.length === 1 ? "BANCADA" : "BANCADAS"}`
      : `${faders.length} ${faders.length === 1 ? "FADER" : "FADERS"}`;

  const nameOf = (fader: ConsoleFaderInfo) => {
    if (fader.mode === "speed_master") return "Speed Master";
    if (fader.mode === "size_master") return "Size Master";
    return fader.group !== null
      ? (groups.find((group) => group.id === fader.group)?.name ?? `Grupo ${fader.group}`)
      : (functions.find((fn) => fn.id === fader.function)?.name ??
        `Função ${fader.function}`);
  };

  const dropOn = (slot: number, event: React.DragEvent) => {
    setDragOver(null);
    const group = dragId(event, GROUP_MIME);
    if (group !== null) {
      event.preventDefault();
      client.send({
        cmd: "console.set_fader",
        slot,
        function: null,
        mode: "group",
        group,
      });
      return;
    }
    const fn = dragId(event, FUNCTION_MIME);
    if (fn !== null) {
      event.preventDefault();
      client.send({
        cmd: "console.set_fader",
        slot,
        function: fn,
        mode: "intensity",
        group: null,
      });
      return;
    }
    // Paleta no fader (issue 03): aplica no programmer e grava como cena nova
    // vinculada ao fader (o host nomeia). Sem seleção o engine recusa.
    const palette = dragId(event, PALETTE_MIME);
    if (palette !== null) {
      event.preventDefault();
      client.send({ cmd: "programmer.apply_palette", id: palette });
      client.send({ cmd: "console.store_to_fader", fader_index: slot, mode: "create_new" });
    }
  };

  const allowDrop = (slot: number, event: React.DragEvent) => {
    if (
      hasDragType(event, GROUP_MIME) ||
      hasDragType(event, FUNCTION_MIME) ||
      hasDragType(event, PALETTE_MIME)
    ) {
      event.preventDefault();
      event.dataTransfer.dropEffect = "copy";
      setDragOver(slot);
    }
  };

  // STORE armado sobre um fader: cena já vinculada pede Merge/Overwrite; os
  // demais casos criam uma cena nova e vinculam.
  const storeOn = (slot: number) => {
    if (!hasProgrammer) return;
    const fader = bySlot.get(slot);
    const scene =
      fader?.function != null &&
      functions.find((fn) => fn.id === fader.function)?.kind === "Scene";
    if (scene) {
      setConfirmSlot(slot);
      return;
    }
    client.send({
      cmd: "console.store_to_fader",
      fader_index: slot,
      mode: "create_new",
    });
    onStored();
  };

  const confirmStore = (slot: number, mode: ConsoleStoreMode) => {
    client.send({ cmd: "console.store_to_fader", fader_index: slot, mode });
    setConfirmSlot(null);
    onStored();
  };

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
            const dropProps = {
              onDragOver: (event: React.DragEvent) => allowDrop(slot, event),
              onDragLeave: () => setDragOver((current) => (current === slot ? null : current)),
              onDrop: (event: React.DragEvent) => dropOn(slot, event),
              "data-drag-over": dragOver === slot,
            };
            if (confirmSlot === slot) {
              return (
                <StoreConfirm
                  key={slot}
                  slot={slot}
                  scene={
                    fader?.function != null &&
                    functions.find((fn) => fn.id === fader.function)?.kind === "Scene"
                  }
                  onConfirm={(mode) => confirmStore(slot, mode)}
                  onCancel={() => setConfirmSlot(null)}
                />
              );
            }
            return fader ? (
              <PlaybackFader
                key={slot}
                fader={fader}
                name={nameOf(fader)}
                client={client}
                onConfig={() => setConfigSlot(slot)}
                onStore={() => storeOn(slot)}
                onMenu={(event) => openFaderMenu(event, { slot, fader })}
                storeArmed={storeArmed}
                dropProps={dropProps}
              />
            ) : (
              <EmptyFader
                key={slot}
                slot={slot}
                onConfig={() => setConfigSlot(slot)}
                onStore={() => storeOn(slot)}
                onMenu={(event) => openFaderMenu(event, { slot })}
                storeArmed={storeArmed}
                hasProgrammer={hasProgrammer}
                dropProps={dropProps}
              />
            );
          })}
        </div>
      )}

      {faderMenu && (
        <ContextMenu
          x={faderMenu.point.x}
          y={faderMenu.point.y}
          label={`Fader ${faderMenu.payload.slot + 1}`}
          items={[
            {
              label: "Configurar Fader…",
              onSelect: () => setConfigSlot(faderMenu.payload.slot),
            },
            {
              label: "MIDI Learn (fader)…",
              disabled: !midi?.available,
              onSelect: () => midi?.learn({ kind: "fader", slot: faderMenu.payload.slot }),
            },
            {
              label: "MIDI Learn (flash)…",
              disabled: !midi?.available,
              onSelect: () => midi?.learn({ kind: "flash", slot: faderMenu.payload.slot }),
            },
            {
              label: "Limpar MIDI",
              danger: true,
              disabled: !midi?.available,
              onSelect: () => {
                midi?.clear({ kind: "fader", slot: faderMenu.payload.slot });
                midi?.clear({ kind: "flash", slot: faderMenu.payload.slot });
              },
            },
          ]}
          onClose={closeFaderMenu}
        />
      )}

      {configSlot !== null && (
        <FaderConfigModal
          slot={configSlot}
          fader={configuring}
          functions={functions}
          groups={groups}
          onSave={(functionId, mode, group) => {
            client.send({
              cmd: "console.set_fader",
              slot: configSlot,
              function: functionId,
              mode,
              group,
            });
            setConfigSlot(null);
          }}
          onRemove={() => {
            client.send({
              cmd: "console.set_fader",
              slot: configSlot,
              function: null,
              mode: configuring?.mode ?? "intensity",
              group: null,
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

type DropProps = {
  onDragOver: (event: React.DragEvent) => void;
  onDragLeave: () => void;
  onDrop: (event: React.DragEvent) => void;
  "data-drag-over": boolean;
};

function PlaybackFader({
  fader,
  name,
  client,
  onConfig,
  onStore,
  onMenu,
  storeArmed,
  dropProps,
}: {
  fader: ConsoleFaderInfo;
  name: string;
  client: EngineClient;
  onConfig: () => void;
  onStore: () => void;
  onMenu: (event: React.MouseEvent) => void;
  storeArmed: boolean;
  dropProps: DropProps;
}) {
  const percent = Math.round((fader.value / 255) * 100);
  // Mesmo mapa do engine: 128 = 1×, 0 = 0,25×, 255 ≈ 3,94×.
  const factor = 2 ** ((fader.value - 128) / 64);
  const masterFactor = fader.value === 0 ? 0 : 4 ** (2 * (fader.value / 255) - 1);
  const value =
    fader.mode === "speed"
      ? `${factor.toFixed(2)}×`
      : fader.mode === "speed_master"
        ? `${masterFactor.toFixed(2)}×`
        : `${percent}%`;
  const color = fader.mode === "temp" ? "text-edit" : "text-accent";
  const bar = fader.mode === "temp" ? "bg-edit" : "bg-accent";
  const grip = fader.mode === "temp" ? "border-edit bg-edit" : "border-app bg-ink";
  const flashing = useRef(false);
  const flash = (active: boolean) => {
    if (flashing.current === active) return;
    flashing.current = active;
    client.send({ cmd: "console.fader_flash", slot: fader.slot, active });
  };
  // Release de emergência (issue 02): Alt-Tab/blur perde o pointerup.
  useEffect(() => {
    const release = () => flash(false);
    const onVisibility = () => {
      if (document.hidden) release();
    };
    window.addEventListener("blur", release);
    document.addEventListener("visibilitychange", onVisibility);
    return () => {
      release();
      window.removeEventListener("blur", release);
      document.removeEventListener("visibilitychange", onVisibility);
    };
  }, [client, fader.slot]);

  return (
    <div
      {...dropProps}
      data-store-armed={storeArmed}
      className={`flex h-full w-[181px] shrink-0 flex-col gap-2 rounded-md pb-1 ${
        dropProps["data-drag-over"] ? "ring-1 ring-accent" : ""
      }`}
    >
      <button
        type="button"
        onClick={storeArmed ? onStore : onConfig}
        onContextMenu={onMenu}
        title={
          storeArmed
            ? `${name} — gravar o programmer neste fader`
            : `${name} — configurar fader (clique direito)`
        }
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
        {fader.mode === "speed_master" && (
          <div
            aria-hidden
            title="50% = 1×"
            className="absolute top-1/2 left-1/2 h-px w-4 -translate-x-1/2 -translate-y-1/2 bg-dim"
          />
        )}
        <div
          className={`absolute bottom-0 left-1/2 w-1.5 -translate-x-1/2 rounded-full ${bar}`}
          style={{ height: `${percent}%` }}
        />
        <div
          className={`absolute left-1/2 h-4 w-[26px] -translate-x-1/2 rounded-[3px] border ${grip}`}
          style={{ bottom: `calc(${percent}% - 8px)` }}
        />
        <SliderInput
          value={fader.value}
          label={`Fader ${fader.slot + 1} ${name} nível`}
          onChange={(value) =>
            client.send({ cmd: "console.fader_value", slot: fader.slot, value })
          }
          orientation="vertical"
          style={{ writingMode: "vertical-lr", direction: "rtl" }}
          className="absolute inset-0 h-full w-full cursor-pointer opacity-0"
        />
      </div>
      <button
        type="button"
        data-console-control
        onPointerDown={(event) => {
          event.preventDefault();
          try {
            event.currentTarget.setPointerCapture(event.pointerId);
          } catch {
            /* jsdom não implementa */
          }
          flash(true);
        }}
        onPointerUp={() => flash(false)}
        onPointerCancel={() => flash(false)}
        onPointerLeave={() => flash(false)}
        className="h-[24px] w-full cursor-pointer rounded-md border border-line bg-control text-[9px] tracking-[0.1em] text-ink-label uppercase hover:border-hover"
      >
        Flash
      </button>
      <button
        type="button"
        onClick={onConfig}
        className="h-[24px] w-full cursor-pointer rounded-md border border-line bg-control text-[9px] tracking-[0.1em] text-ink-label uppercase hover:border-hover"
      >
        Configurar
      </button>
    </div>
  );
}

function EmptyFader({
  slot,
  onConfig,
  onStore,
  onMenu,
  storeArmed,
  hasProgrammer,
  dropProps,
}: {
  slot: number;
  onConfig: () => void;
  onStore: () => void;
  onMenu: (event: React.MouseEvent) => void;
  storeArmed: boolean;
  hasProgrammer: boolean;
  dropProps: DropProps;
}) {
  const storing = storeArmed && hasProgrammer;
  return (
    <button
      type="button"
      {...dropProps}
      onClick={storing ? onStore : onConfig}
      onContextMenu={onMenu}
      aria-label={`Adicionar fader ${slot + 1}`}
      className={`group flex h-full w-[181px] shrink-0 flex-col items-center justify-center gap-2 rounded-md border border-dashed text-dim hover:border-hover hover:text-ink-label ${
        storing ? "border-edit/70 text-edit" : "border-track"
      } ${dropProps["data-drag-over"] ? "ring-1 ring-accent" : ""}`}
    >
      <span className="text-[9px] tracking-[0.08em] uppercase">Fader {slot + 1}</span>
      <span aria-hidden className="text-[18px] text-track group-hover:text-dim">
        +
      </span>
      <span className="text-[9px] tracking-[0.08em] uppercase">
        {storing ? "Gravar aqui" : "Atribuir função"}
      </span>
    </button>
  );
}

/// Confirmação inline do STORE sobre um fader ocupado (E1): Merge (Enter),
/// Overwrite ou Cancelar.
function StoreConfirm({
  slot,
  scene,
  onConfirm,
  onCancel,
}: {
  slot: number;
  scene: boolean;
  onConfirm: (mode: ConsoleStoreMode) => void;
  onCancel: () => void;
}) {
  return (
    <div
      role="dialog"
      aria-label={`Gravar no fader ${slot + 1}`}
      className="flex h-full w-[181px] shrink-0 flex-col justify-center gap-2 rounded-md border border-edit bg-field p-2"
    >
      <span className="text-[9px] tracking-[0.08em] text-edit uppercase">
        Fader {slot + 1} ocupado
      </span>
      {scene ? (
        <>
          <button
            type="button"
            autoFocus
            onClick={() => onConfirm("merge")}
            className="h-7 cursor-pointer rounded bg-edit text-[9px] font-medium tracking-[0.08em] text-app uppercase"
          >
            Merge
          </button>
          <button
            type="button"
            onClick={() => onConfirm("overwrite")}
            className="h-7 cursor-pointer rounded border border-danger/60 text-[9px] font-medium tracking-[0.08em] text-danger uppercase hover:bg-danger/10"
          >
            Overwrite
          </button>
        </>
      ) : (
        <button
          type="button"
          autoFocus
          onClick={() => onConfirm("create_new")}
          className="h-7 cursor-pointer rounded bg-edit text-[9px] font-medium tracking-[0.08em] text-app uppercase"
        >
          Substituir
        </button>
      )}
      <button
        type="button"
        onClick={onCancel}
        className="h-7 cursor-pointer rounded border border-line text-[9px] font-medium tracking-[0.08em] text-ink-label uppercase hover:border-hover"
      >
        Cancelar
      </button>
    </div>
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
  const flashing = useRef(false);
  const percent = Math.round((group.master / 255) * 100);
  const dim = group.master === 0;
  const set = (value: number) =>
    client.send({ cmd: "group.set_master", id: group.id, value });

  // Um snapshot por gesto (issue 02): o repeat do teclado não regrava 255.
  const flashOn = () => {
    if (flashing.current) return;
    flashing.current = true;
    previous.current = group.master;
    set(255);
  };
  const flashOff = () => {
    if (!flashing.current) return;
    flashing.current = false;
    set(previous.current);
  };
  // Release de emergência (issue 02): Alt-Tab/blur perde o keyup/pointerup.
  useEffect(() => {
    const release = () => flashOff();
    const onVisibility = () => {
      if (document.hidden) release();
    };
    window.addEventListener("blur", release);
    document.addEventListener("visibilitychange", onVisibility);
    return () => {
      release();
      window.removeEventListener("blur", release);
      document.removeEventListener("visibilitychange", onVisibility);
    };
  }, [client, group.id]);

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
        <SliderInput
          value={group.master}
          label={`${group.name || `Grupo ${group.id}`} nível`}
          onChange={set}
          orientation="vertical"
          style={{ writingMode: "vertical-lr", direction: "rtl" }}
          className="absolute inset-0 h-full w-full cursor-pointer opacity-0"
        />
      </div>
      <button
        type="button"
        data-console-control
        onPointerDown={(event) => {
          event.preventDefault();
          try {
            event.currentTarget.setPointerCapture(event.pointerId);
          } catch {
            /* jsdom não implementa */
          }
          flashOn();
        }}
        onPointerUp={flashOff}
        onPointerCancel={flashOff}
        onPointerLeave={flashOff}
        onKeyDown={(event) => {
          if (event.key !== "Enter" && event.key !== " ") return;
          event.preventDefault();
          if (event.repeat) return;
          flashOn();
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
