//! Drawer do PROGRAMMER (referência quadro 02, 220px): selecionados, dimmer,
//! pan/tilt (read-only até a 21), color·rgbw, tempo (read-only até a 19),
//! DMX OUT (stream do universo 0) e o chip STORE ARMADO.
//!
//! DIMMER/COLOR usam os setters semânticos do engine (`programmer.set_dimmer` /
//! `programmer.set_color`) — o front não conhece o índice dos canais.

import { useEffect, useRef, useState, useSyncExternalStore } from "react";
import type { EngineClient } from "../../protocol";
import { AppStore } from "../../store";
import { tapBpm } from "../../lib/tap";
import { useConsole } from "../ConsoleContext";

export function ProgrammerDrawer({
  store,
  client,
}: {
  store: AppStore;
  client: EngineClient;
}) {
  const state = useSyncExternalStore(store.subscribe, store.getSnapshot);
  const { storeArmed } = useConsole();
  const selection = state.programmer.selection;
  const [dimmer, setDimmer] = useState(0);
  const [rgbw, setRgbw] = useState({ r: 255, g: 255, b: 255, w: 0 });
  const [panTilt, setPanTilt] = useState({ pan: 180, tilt: 135 });
  const taps = useRef<number[]>([]);

  // Stream dos primeiros canais do universo 0 para o DMX OUT (12 Hz).
  useEffect(() => {
    client.send({ cmd: "subscribe", channels: [0], channels_hz: 12 });
  }, [client]);

  const setColor = (next: typeof rgbw) => {
    setRgbw(next);
    client.send({
      cmd: "programmer.set_color",
      red: next.r,
      green: next.g,
      blue: next.b,
      white: next.w,
    });
  };
  const applyDimmer = (value: number) => {
    setDimmer(value);
    client.send({ cmd: "programmer.set_dimmer", value });
  };
  const applyPanTilt = (next: typeof panTilt) => {
    setPanTilt(next);
    client.send({ cmd: "programmer.set_pan_tilt", pan: next.pan, tilt: next.tilt });
  };
  const tap = () => {
    const result = tapBpm(taps.current, performance.now());
    taps.current = result.taps;
    if (result.bpm > 0) {
      client.send({ cmd: "engine.set_bpm", bpm: result.bpm });
    }
  };
  const clearBpm = () => {
    taps.current = [];
    client.send({ cmd: "engine.set_bpm", bpm: 0 });
  };

  const names = selection.map(
    (id) => state.fixtures.find((fixture) => fixture.id === id)?.name ?? `Fixture ${id}`,
  );
  // TEMPO (issue 25): FADE/DELAY editam a cena carregada no programmer (origem
  // do UPDATE) — FADE = FadeIn, DELAY = FadeOut (o engine não tem "delay").
  const origin = state.programmer.origin;
  const originScene = origin !== null ? state.sceneStates[origin] : undefined;
  const originName =
    origin !== null
      ? (state.functions.find((fn) => fn.id === origin)?.name ?? `cena ${origin}`)
      : null;
  const setSpeed = (speed: { fade_in?: number; fade_out?: number }) => {
    if (origin === null) return;
    client.send({ cmd: "function.set_speed", id: origin, ...speed });
  };
  const hex = `#${[rgbw.r, rgbw.g, rgbw.b]
    .map((channel) => channel.toString(16).padStart(2, "0"))
    .join("")}`;
  const dmx = state.channels?.values ?? [];

  return (
    <div className="flex h-[220px] shrink-0 gap-3 overflow-x-auto border-t border-line bg-surface px-4 py-3">
      <section className="flex w-[190px] shrink-0 flex-col gap-1">
        <SectionLabel>SELECIONADOS · {selection.length}</SectionLabel>
        <div className="flex flex-col gap-0.5 overflow-y-auto">
          {names.length === 0 ? (
            <p className="text-[10px] text-dim">nenhum aparelho selecionado</p>
          ) : (
            names.map((name, index) => (
              <button
                key={`${selection[index]}-${name}`}
                onClick={() =>
                  client.send({
                    cmd: "programmer.select",
                    fixtures: [selection[index]],
                    toggle: true,
                  })
                }
                className="flex h-6 items-center justify-between rounded border border-line bg-control px-2 text-left text-[10px] text-ink-label hover:border-hover"
              >
                <span className="truncate">{name}</span>
                <span className="font-mono text-[9px] text-edit">P</span>
              </button>
            ))
          )}
        </div>
      </section>

      <section className="flex w-[130px] shrink-0 flex-col gap-1">
        <SectionLabel>DIMMER</SectionLabel>
        <div className="flex items-center gap-2">
          <Dial value={dimmer} onChange={applyDimmer} />
          <input
            aria-label="Dimmer"
            type="number"
            min={0}
            max={255}
            value={dimmer}
            onChange={(event) => applyDimmer(Number(event.target.value) || 0)}
            className="h-7 w-[46px] rounded border border-line bg-field px-1 text-center font-mono text-[11px] text-danger"
          />
        </div>
        <p className="font-mono text-[9px] text-dim">{Math.round((dimmer / 255) * 100)}% · 0-255</p>
      </section>

      <section className="flex w-[150px] shrink-0 flex-col gap-1">
        <SectionLabel>PAN / TILT</SectionLabel>
        <button
          type="button"
          aria-label="Pad pan/tilt"
          title="Clique para posicionar (graus)"
          onClick={(event) => {
            const rect = event.currentTarget.getBoundingClientRect();
            const x = (event.clientX - rect.left) / rect.width;
            const y = (event.clientY - rect.top) / rect.height;
            applyPanTilt({
              pan: Math.round(Math.max(0, Math.min(1, x)) * 360),
              tilt: Math.round((1 - Math.max(0, Math.min(1, y))) * 270),
            });
          }}
          className="relative h-[72px] w-full rounded border border-line bg-field"
        >
          <span
            className="absolute h-2 w-2 -translate-x-1/2 -translate-y-1/2 rounded-full bg-edit"
            style={{
              left: `${(panTilt.pan / 360) * 100}%`,
              top: `${(1 - panTilt.tilt / 270) * 100}%`,
            }}
          />
        </button>
        <div className="flex items-center gap-1">
          <input
            aria-label="Pan"
            type="number"
            min={0}
            max={360}
            value={panTilt.pan}
            onChange={(event) =>
              applyPanTilt({ ...panTilt, pan: Number(event.target.value) || 0 })
            }
            className="h-6 min-w-0 flex-1 rounded border border-line bg-field px-1 text-center font-mono text-[10px] text-ink"
          />
          <input
            aria-label="Tilt"
            type="number"
            min={0}
            max={270}
            value={panTilt.tilt}
            onChange={(event) =>
              applyPanTilt({ ...panTilt, tilt: Number(event.target.value) || 0 })
            }
            className="h-6 min-w-0 flex-1 rounded border border-line bg-field px-1 text-center font-mono text-[10px] text-ink"
          />
        </div>
      </section>

      <section className="flex w-[200px] shrink-0 flex-col gap-1">
        <SectionLabel>COLOR · RGBW</SectionLabel>
        <div className="flex items-center gap-2">
          <button
            aria-label="Roda de cor"
            title="cor (matiz)"
            onClick={(event) => {
              const rect = event.currentTarget.getBoundingClientRect();
              const angle =
                (Math.atan2(
                  event.clientY - (rect.top + rect.height / 2),
                  event.clientX - (rect.left + rect.width / 2),
                ) *
                  180) /
                Math.PI;
              const [r, g, b] = hueToRgb((angle + 360) % 360);
              setColor({ r, g, b, w: 0 });
            }}
            className="h-[64px] w-[64px] shrink-0 rounded-full"
            style={{
              background:
                "conic-gradient(red, yellow, lime, cyan, blue, magenta, red)",
            }}
          />
          <span
            className="h-8 w-8 shrink-0 rounded border border-line"
            style={{ backgroundColor: hex }}
            title={hex}
          />
          <div className="flex w-0 min-w-0 flex-1 flex-col gap-0.5">
            {(["r", "g", "b", "w"] as const).map((channel) => (
              <label key={channel} className="flex items-center gap-1">
                <span className="w-2 font-mono text-[9px] text-dim uppercase">{channel}</span>
                <input
                  type="range"
                  min={0}
                  max={255}
                  value={rgbw[channel]}
                  aria-label={`Cor ${channel.toUpperCase()}`}
                  onChange={(event) =>
                    setColor({ ...rgbw, [channel]: Number(event.target.value) })
                  }
                  className="h-1 min-w-0 flex-1 accent-edit"
                />
                <span className="w-6 text-right font-mono text-[9px] text-ink">
                  {rgbw[channel]}
                </span>
              </label>
            ))}
          </div>
        </div>
      </section>

      <section className="flex w-[150px] shrink-0 flex-col gap-1">
        <SectionLabel>TEMPO</SectionLabel>
        <SpeedInput
          label="FADE"
          title={
            originName ? `FadeIn de «${originName}»` : "carregue uma cena no programmer"
          }
          value={originScene?.fade_in}
          onCommit={(ms) => setSpeed({ fade_in: ms })}
        />
        <SpeedInput
          label="DELAY"
          title={
            originName ? `FadeOut de «${originName}»` : "carregue uma cena no programmer"
          }
          value={originScene?.fade_out}
          onCommit={(ms) => setSpeed({ fade_out: ms })}
        />
        <div className="flex gap-1">
          <button
            type="button"
            onClick={tap}
            aria-label="Tap tempo"
            title="Tap tempo (BPM global)"
            className="h-6 flex-1 rounded border border-line bg-control text-[9px] tracking-[0.08em] text-ink-label uppercase hover:border-hover"
          >
            Tap
          </button>
          <button
            type="button"
            onClick={clearBpm}
            aria-label="Limpar BPM"
            title="Limpar o BPM"
            className="h-6 w-7 rounded border border-line bg-control text-[9px] text-dim hover:text-ink"
          >
            C
          </button>
        </div>
      </section>

      <section className="flex w-[150px] shrink-0 flex-col gap-1">
        <SectionLabel>DMX OUT · UNIV 1</SectionLabel>
        <div className="grid grid-cols-2 gap-x-3 font-mono text-[10px] leading-4">
          {Array.from({ length: 6 }, (_, index) => (
            <span key={index} className="flex justify-between">
              <span className="text-dim">{String(index + 1).padStart(3, "0")}</span>
              <span className="text-ink">{String(dmx[index] ?? 0).padStart(3, "0")}</span>
            </span>
          ))}
        </div>
      </section>

      <div className="flex-1" />

      {!storeArmed && state.programmer.origin !== null && (
        <div className="flex h-[76px] w-[200px] shrink-0 flex-col justify-center gap-1 rounded-lg border border-edit bg-edit/10 px-3">
          <span className="text-[10px] font-medium tracking-[0.08em] text-edit uppercase">
            Editando «
            {state.functions.find((fn) => fn.id === state.programmer.origin)?.name ??
              `cena ${state.programmer.origin}`}
            »
          </span>
          <span className="text-[10px] leading-tight text-edit/80">
            UPDATE grava só os canais alterados
          </span>
        </div>
      )}

      {storeArmed && (
        <div className="flex h-[76px] w-[200px] shrink-0 flex-col justify-center gap-1 rounded-lg border border-edit bg-edit/10 px-3">
          <span className="text-[10px] font-medium tracking-[0.08em] text-edit uppercase">
            Store armado
          </span>
          <span className="text-[10px] leading-tight text-edit/80">
            clique numa célula do console para gravar
          </span>
        </div>
      )}
    </div>
  );
}

function SectionLabel({ children }: { children: React.ReactNode }) {
  return (
    <span className="text-[10px] tracking-[0.1em] text-muted uppercase">{children}</span>
  );
}

/// Tempo da cena em segundos (1 casa; ms no protocolo), commit no blur/Enter —
/// digitar não dispara comando a cada tecla. Sem `value` fica desabilitado
/// (nenhuma cena carregada).
function SpeedInput({
  label,
  title,
  value,
  onCommit,
}: {
  label: string;
  title: string;
  value?: number;
  onCommit: (ms: number) => void;
}) {
  const [local, setLocal] = useState("0.0");
  const disabled = value === undefined;
  useEffect(() => {
    if (value !== undefined) setLocal((value / 1000).toFixed(1));
  }, [value]);
  const commit = () => {
    if (value === undefined) return;
    const ms = Math.round(Math.max(0, Number(local) || 0) * 1000);
    if (ms !== value) onCommit(ms);
    else setLocal((value / 1000).toFixed(1));
  };
  return (
    <label className="flex items-center gap-1 text-[9px] text-dim">
      {label}
      <span className="flex items-center gap-0.5">
        <input
          aria-label={label}
          title={title}
          type="number"
          min={0}
          step={0.1}
          disabled={disabled}
          value={local}
          onChange={(event) => setLocal(event.target.value)}
          onBlur={commit}
          onKeyDown={(event) => {
            if (event.key === "Enter") commit();
          }}
          className={`h-6 w-[52px] rounded border border-line bg-field px-1 text-right font-mono text-[10px] ${
            disabled ? "text-dim" : "text-ink"
          }`}
        />
        <span className="font-mono text-[9px]">s</span>
      </span>
    </label>
  );
}

/// Gauge de 270° (track em `--color-track`, valor em âmbar) + slider nativo.
function Dial({ value, onChange }: { value: number; onChange: (value: number) => void }) {
  const percent = value / 255;
  const start = -225;
  const track = arc(start, start + 270);
  const level = percent > 0 ? arc(start, start + 270 * percent) : null;
  return (
    <div className="flex flex-col items-center">
      <svg width="64" height="64" viewBox="0 0 64 64" aria-hidden>
        <path d={track} fill="none" stroke="var(--color-track)" strokeWidth="4" strokeLinecap="round" />
        {level && (
          <path d={level} fill="none" stroke="var(--color-edit)" strokeWidth="4" strokeLinecap="round" />
        )}
        <circle cx="32" cy="32" r="18" fill="var(--color-control)" stroke="var(--color-line)" />
        <text
          x="32"
          y="36"
          textAnchor="middle"
          fill="var(--color-ink)"
          fontFamily="var(--font-mono)"
          fontSize="11"
        >
          {value}
        </text>
      </svg>
      <input
        aria-label="Dimmer dial"
        type="range"
        min={0}
        max={255}
        value={value}
        onChange={(event) => onChange(Number(event.target.value))}
        className="h-1 w-[64px] accent-edit"
      />
    </div>
  );
}

function arc(fromDegrees: number, toDegrees: number): string {
  const point = (degrees: number) => {
    const radians = (degrees * Math.PI) / 180;
    return { x: 32 + 26 * Math.cos(radians), y: 32 + 26 * Math.sin(radians) };
  };
  const start = point(fromDegrees);
  const end = point(toDegrees);
  const large = toDegrees - fromDegrees > 180 ? 1 : 0;
  return `M ${start.x} ${start.y} A 26 26 0 ${large} 1 ${end.x} ${end.y}`;
}

/// Matiz (0–360) em RGB pleno (mesma matemática do `QColor::fromHsv`).
function hueToRgb(hue: number): [number, number, number] {
  const channel = (offset: number) => {
    const k = (offset + hue / 60) % 6;
    return Math.round(255 * (1 - Math.max(0, Math.min(k, 4 - k, 1))));
  };
  return [channel(5), channel(3), channel(1)];
}