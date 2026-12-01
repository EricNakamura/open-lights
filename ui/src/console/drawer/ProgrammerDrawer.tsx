//! Drawer do PROGRAMMER (referência quadro 02): selecionados, **páginas de
//! atributos** (feature groups à la grandMA3), tempo, DMX OUT e os chips de
//! STORE/edição.
//!
//! As páginas vêm de `programmer.state.attribute_pages` — só os atributos que a
//! seleção tem. Escrever um encoder vai por `programmer.set_attribute` (graus
//! para Pan/Tilt, % para o resto); o engine converte para DMX por fixture. O
//! valor exibido é o primeiro da seleção e mexer aplica a todos (uniforme).
//!
//! O pad Pan/Tilt saiu do drawer e vive em `tools/PositionPad.tsx` (ferramenta
//! guardada, não montada).

import { useEffect, useRef, useState, useSyncExternalStore } from "react";
import type { AttributeInfo, EngineClient } from "../../protocol";
import { AppStore } from "../../store";
import { tapBpm } from "../../lib/tap";
import { SpeedInput } from "../SpeedInput";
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
  const pages = state.programmer.attributePages;
  const [activeGroup, setActiveGroup] = useState<string | null>(null);
  const taps = useRef<number[]>([]);

  const active = pages.find((page) => page.group === activeGroup) ?? pages[0];

  // Stream dos primeiros canais do universo 0 para o DMX OUT (12 Hz); sair do
  // EDIT cancela a assinatura (canais vazias = sem stream).
  useEffect(() => {
    client.send({ cmd: "subscribe", channels: [0], channels_hz: 12 });
    return () => client.send({ cmd: "subscribe", channels: [], channels_hz: 12 });
  }, [client]);

  const writeAttribute = (attribute: AttributeInfo, value: number) =>
    client.send({
      cmd: "programmer.set_attribute",
      attribute: attribute.attribute,
      value,
    });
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
  const dmx = state.channels?.values ?? [];

  return (
    <div className="flex h-[220px] shrink-0 gap-3 overflow-x-auto border-t border-line bg-surface px-4 py-3">
      <section className="flex w-[190px] shrink-0 flex-col gap-1">
        <SectionLabel>SELECIONADOS · {selection.length}</SectionLabel>
        <div className="flex flex-col gap-0.5 overflow-y-auto">
          {names.length === 0 ? (
            <div className="flex flex-col gap-1">
              <p className="text-[10px] text-dim">nenhum grupo selecionado</p>
              <p className="text-[9px] leading-tight text-dim">
                selecione um grupo no pool à esquerda para trazer as fixtures
              </p>
              {state.groups.length === 0 && (
                <p className="text-[9px] leading-tight text-edit">
                  crie um grupo no + de GRUPOS
                </p>
              )}
            </div>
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

      <section className="flex min-h-0 w-[470px] shrink-0 flex-col gap-1">
        <div className="flex items-center gap-1 overflow-x-auto">
          <SectionLabel>ATRIBUTOS</SectionLabel>
          {pages.map((page) => (
            <button
              key={page.group}
              type="button"
              aria-label={`Página ${page.group}`}
              aria-pressed={active?.group === page.group}
              onClick={() => setActiveGroup(page.group)}
              className={`h-[18px] shrink-0 cursor-pointer rounded px-1.5 text-[9px] tracking-[0.06em] uppercase ${
                active?.group === page.group
                  ? "bg-track text-ink"
                  : "text-dim hover:text-muted"
              }`}
            >
              {page.group}
            </button>
          ))}
        </div>
        {pages.length === 0 || !active ? (
          <p className="text-[10px] text-dim">
            sem atributos controláveis — selecione aparelhos
          </p>
        ) : (
          <div className="flex min-h-0 flex-1 items-stretch gap-2 overflow-x-auto overflow-y-hidden">
            {active.group === "Color" && <ColorWheel client={client} />}
            <div className="flex h-full min-h-0 flex-row items-stretch gap-x-3">
              {active.attributes.map((attribute) => (
                <AttributeRow
                  key={attribute.attribute}
                  attribute={attribute}
                  onWrite={(value) => writeAttribute(attribute, value)}
                />
              ))}
            </div>
          </div>
        )}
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

      {selection.length > 0 && (
        <EffectSection store={store} client={client} />
      )}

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

/// Efeito inline do programmer (E7): gera um EFX junto com a cena no STORE.
const EFFECTS: { kind: string; label: string }[] = [
  { kind: "circle", label: "Circle" },
  { kind: "figure8", label: "Figure 8" },
  { kind: "tilt_sine", label: "Tilt Sine" },
  { kind: "pan_sweep", label: "Pan Sweep" },
  { kind: "dimmer_sine", label: "Dimmer Sine" },
  { kind: "random_sparkle", label: "Sparkle" },
  { kind: "color_pulse", label: "Color Pulse" },
];

function EffectSection({ store, client }: { store: AppStore; client: EngineClient }) {
  const state = useSyncExternalStore(store.subscribe, store.getSnapshot);
  const effect = state.programmer.effect;
  const [size, setSize] = useState(effect?.size ?? 100);
  const [speed, setSpeed] = useState(effect?.speed ?? 1);
  const [phase, setPhase] = useState(effect?.phase ?? 0);
  const [direction, setDirection] = useState(effect?.direction ?? "Forward");

  useEffect(() => {
    if (!effect) return;
    setSize(effect.size);
    setSpeed(effect.speed);
    setPhase(effect.phase);
    setDirection(effect.direction);
  }, [effect]);

  const apply = (kind: string, overrides: Partial<{ size: number; speed: number; phase: number; direction: string }> = {}) =>
    client.send({
      cmd: "programmer.set_effect",
      kind,
      size,
      speed,
      phase,
      direction,
      ...overrides,
    });

  return (
    <section className="flex w-[260px] shrink-0 flex-col gap-1">
      <SectionLabel>+ MOVIMENTO / EFEITO</SectionLabel>
      <div className="grid grid-cols-2 gap-1">
        {EFFECTS.map((entry) => (
          <button
            key={entry.kind}
            type="button"
            aria-pressed={effect?.kind === entry.kind}
            onClick={() => apply(entry.kind)}
            className={`h-6 cursor-pointer rounded border px-1 text-[9px] tracking-[0.04em] uppercase ${
              effect?.kind === entry.kind
                ? "border-edit bg-edit/20 text-edit"
                : "border-line bg-control text-ink-label hover:border-hover"
            }`}
          >
            {entry.label}
          </button>
        ))}
      </div>
      <label className="flex items-center gap-1 text-[9px] text-dim uppercase">
        Size
        <input
          type="range"
          min={0}
          max={100}
          value={size}
          aria-label="Tamanho do efeito"
          onChange={(event) => {
            const value = Number(event.target.value);
            setSize(value);
            if (effect) apply(effect.kind, { size: value });
          }}
          className="h-1 flex-1 accent-edit"
        />
        <span className="w-8 text-right font-mono text-[9px] text-ink">{size}%</span>
      </label>
      <label className="flex items-center gap-1 text-[9px] text-dim uppercase">
        Speed
        <input
          type="number"
          min={0.25}
          max={4}
          step={0.25}
          value={speed}
          aria-label="Velocidade do efeito"
          onChange={(event) => {
            const value = Number(event.target.value) || 1;
            setSpeed(value);
            if (effect) apply(effect.kind, { speed: value });
          }}
          className="h-6 w-14 rounded border border-line bg-control px-1 font-mono text-[10px] text-ink"
        />
        <span className="text-[9px] text-dim">×</span>
      </label>
      <div className="flex items-center gap-1">
        <span className="text-[9px] text-dim uppercase">Phase</span>
        {[0, 90, 180, 360].map((value) => (
          <button
            key={value}
            type="button"
            aria-pressed={phase === value}
            onClick={() => {
              setPhase(value);
              if (effect) apply(effect.kind, { phase: value });
            }}
            className={`h-5 cursor-pointer rounded px-1 text-[8px] ${
              phase === value ? "bg-track text-ink" : "text-dim hover:text-muted"
            }`}
          >
            {value}°
          </button>
        ))}
      </div>
      <div className="flex items-center gap-1">
        <button
          type="button"
          onClick={() => {
            const next = direction === "Forward" ? "Backward" : "Forward";
            setDirection(next);
            if (effect) apply(effect.kind, { direction: next });
          }}
          className="h-5 flex-1 cursor-pointer rounded border border-line bg-control text-[8px] tracking-[0.06em] text-ink-label uppercase"
        >
          {direction === "Forward" ? "→ Forward" : "← Backward"}
        </button>
        {effect && (
          <button
            type="button"
            onClick={() => client.send({ cmd: "programmer.clear_effect" })}
            className="h-5 cursor-pointer rounded border border-danger/60 px-1 text-[8px] tracking-[0.06em] text-danger uppercase"
          >
            Remover
          </button>
        )}
      </div>
    </section>
  );
}

/// Um encoder: rótulo, slider e número na unidade do atributo (%, graus).
function AttributeRow({
  attribute,
  onWrite,
}: {
  attribute: AttributeInfo;
  onWrite: (value: number) => void;
}) {
  const value = attribute.values[0]?.value ?? 0;
  const unit = attribute.unit === "degrees" ? "°" : "%";
  return (
    <label
      className="flex h-full w-[64px] shrink-0 flex-col items-center justify-between gap-1 text-center"
      title={`${attribute.label} (${unit})`}
    >
      <span className="block h-6 w-full truncate text-[9px] leading-3 tracking-[0.04em] text-dim uppercase">
        {attribute.label}
      </span>
      <input
        type="range"
        min={0}
        max={attribute.max}
        style={{ writingMode: "vertical-lr", direction: "rtl" }}
        step={0.1}
        value={value}
        aria-label={attribute.label}
        onChange={(event) => onWrite(Number(event.target.value))}
        className="min-h-0 w-[18px] flex-1 accent-edit"
      />
      <input
        type="number"
        min={0}
        max={attribute.max}
        step={0.1}
        value={value}
        aria-label={`${attribute.label} valor`}
        onChange={(event) => onWrite(Number(event.target.value) || 0)}
        className="h-6 w-[46px] rounded border border-line bg-field px-1 text-center font-mono text-[10px] text-ink"
      />
      <span className="w-2 font-mono text-[9px] text-dim">{unit}</span>
    </label>
  );
}

/// Atalho de matiz na página Color: escreve RGB (W = 0) pelo `set_color`.
function ColorWheel({ client }: { client: EngineClient }) {
  const [rgb, setRgb] = useState({ r: 255, g: 255, b: 255 });
  const setColor = (next: typeof rgb) => {
    setRgb(next);
    client.send({ cmd: "programmer.set_color", red: next.r, green: next.g, blue: next.b, white: 0 });
  };
  const hex = `#${[rgb.r, rgb.g, rgb.b].map((c) => c.toString(16).padStart(2, "0")).join("")}`;
  return (
    <div className="flex w-[74px] shrink-0 flex-col items-center justify-center gap-1">
      <button
        type="button"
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
          setColor({ r, g, b });
        }}
        className="h-[58px] w-[58px] rounded-full"
        style={{ background: "conic-gradient(red, yellow, lime, cyan, blue, magenta, red)" }}
      />
      <span className="h-4 w-12 rounded border border-line" style={{ backgroundColor: hex }} title={hex} />
    </div>
  );
}

function SectionLabel({ children }: { children: React.ReactNode }) {
  return (
    <span className="text-[10px] tracking-[0.1em] text-muted uppercase">{children}</span>
  );
}

/// Matiz (0–360) em RGB pleno (mesma matemática do `QColor::fromHsv`).
function hueToRgb(hue: number): [number, number, number] {
  const channel = (offset: number) => {
    const k = (offset + hue / 60) % 6;
    return Math.round(255 * (1 - Math.max(0, Math.min(k, 4 - k, 1))));
  };
  return [channel(5), channel(3), channel(1)];
}
