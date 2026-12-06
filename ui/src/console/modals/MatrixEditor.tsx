//! Editor de matriz RGBMatrix no console (issue 26): modal aberto pelo menu da
//! célula (só RGBMatrix) — porte dos Editores clássicos (quarentena) para o
//! visual do console, com os mesmos comandos: `function.set_speed`,
//! `rgbmatrix.set_option|set_color|set_property|set_speed_multiplier|preview`.

import { useEffect, useRef, useState, useSyncExternalStore } from "react";
import type { EngineClient } from "../../protocol";
import { Modal } from "../../setup/modals/Modal";
import { AppStore } from "../../store";
import { SpeedInput } from "../SpeedInput";
import { convertDuration, previewStep, speedNote } from "../matrixPreview";

export function MatrixEditor({
  id,
  store,
  client,
  onClose,
}: {
  id: number;
  store: AppStore;
  client: EngineClient;
  onClose: () => void;
}) {
  const state = useSyncExternalStore(store.subscribe, store.getSnapshot);
  const matrix = state.matrixStates[id];
  const map = state.matrixMaps[id];
  const [playing, setPlaying] = useState(true);
  const canvas = useRef<HTMLCanvasElement>(null);

  // Estado da matriz (o `rgbmatrix.state` fica cacheado no store). Sem cache
  // — inclusive depois de trocar de projeto — consulta de novo (issue 06).
  useEffect(() => {
    if (!matrix) client.send({ cmd: "query.rgbmatrix", id });
  }, [id, client, matrix]);

  // Preview a 120 ms com o passo do tempo efetivo (issue 02).
  useEffect(() => {
    if (!matrix || !playing) return;
    const timer = setInterval(() => {
      const snapshot = store.getSnapshot();
      const current = snapshot.matrixStates[id];
      if (!current) return;
      const step = previewStep(current, snapshot.bpm);
      if (step <= 0) return;
      const phase = ((snapshot.matrixMaps[id]?.phase ?? 0) + step) % 1;
      client.send({ cmd: "rgbmatrix.preview", id, phase });
    }, 120);
    return () => clearInterval(timer);
    // `map` vai por ref: o preview atualiza o store a cada tick e recriar o
    // intervalo aqui faria o timer reiniciar a cada 120 ms (item 4, issue 38).
  }, [client, id, matrix, playing, store]);

  useEffect(() => {
    const element = canvas.current;
    if (!element || !map) return;
    const cell = Math.max(10, Math.min(28, Math.floor(480 / Math.max(1, map.width))));
    element.width = map.width * cell;
    element.height = Math.max(1, map.height) * cell;
    const context = element.getContext("2d");
    if (!context) return;
    for (let index = 0; index < map.pixels.length; index++) {
      const color = map.pixels[index];
      context.fillStyle = `rgb(${(color >> 16) & 0xff}, ${(color >> 8) & 0xff}, ${color & 0xff})`;
      context.fillRect(
        (index % map.width) * cell,
        Math.floor(index / map.width) * cell,
        cell - 1,
        cell - 1,
      );
    }
  }, [map]);

  const option = (tag: string, value: string) =>
    client.send({ cmd: "rgbmatrix.set_option", id, tag, value });

  return (
    <Modal title={`Matriz · ${matrix?.name ?? `#${id}`}`} width="w-[640px]" onClose={onClose}>
      {!matrix ? (
        <p className="text-[11px] text-dim">carregando matriz…</p>
      ) : (
        <div className="flex flex-col gap-4">
          <div className="flex flex-wrap items-end gap-x-4 gap-y-2">
            {matrix.tempo === "Beats" ? (
              <NumberInput
                label="Duração (batidas)"
                title="Duração do passo em batidas (1 = uma batida do BPM)"
                value={matrix.duration / 1000}
                step={0.25}
                onCommit={(beats) =>
                  client.send({ cmd: "function.set_speed", id, duration: Math.round(beats * 1000) })
                }
              />
            ) : (
              <SpeedInput
                label="Duração"
                title="Duração do passo da matriz"
                value={matrix.duration}
                onCommit={(duration) => client.send({ cmd: "function.set_speed", id, duration })}
              />
            )}
            <SpeedInput
              label="FadeIn"
              title="Fade de entrada da matriz"
              value={matrix.fade_in}
              onCommit={(fade_in) => client.send({ cmd: "function.set_speed", id, fade_in })}
            />
            <SpeedInput
              label="FadeOut"
              title="Fade de saída da matriz"
              value={matrix.fade_out}
              onCommit={(fade_out) => client.send({ cmd: "function.set_speed", id, fade_out })}
            />
            <NumberInput
              label="Velocidade"
              title="Multiplicador de velocidade (×)"
              value={matrix.speed_multiplier}
              step={0.1}
              min={0.1}
              onCommit={(multiplier) =>
                client.send({ cmd: "rgbmatrix.set_speed_multiplier", id, multiplier })
              }
            />
            {speedNote(matrix) && (
              <span className="self-end pb-1 font-mono text-[9px] text-dim">{speedNote(matrix)}</span>
            )}
          </div>
          <div className="flex flex-wrap gap-x-4 gap-y-2">
            <Select
              label="Modo"
              value={matrix.control_mode}
              options={["rgb", "white", "amber", "uv", "dimmer", "shutter"].map((mode) => ({
                value: mode,
                label: mode,
              }))}
              onChange={(mode) => option("ControlMode", controlModeName(mode))}
            />
            <Select
              label="Ordem"
              value={matrix.run_order}
              options={[
                { value: "loop", label: "Loop" },
                { value: "ping_pong", label: "PingPong" },
                { value: "single_shot", label: "SingleShot" },
              ]}
              onChange={(order) => option("RunOrder", runOrderName(order))}
            />
            <Select
              label="Blend"
              value={matrix.blend_mode}
              options={["normal", "mask", "additive", "subtractive"].map((mode) => ({
                value: mode,
                label: mode,
              }))}
              onChange={(mode) => option("BlendMode", capitalize(mode))}
            />
            <Select
              label="Direção"
              value={matrix.backward ? "backward" : "forward"}
              options={[
                { value: "forward", label: "Forward" },
                { value: "backward", label: "Backward" },
              ]}
              onChange={(direction) => option("Direction", capitalize(direction))}
            />
            <Select
              label="Tempo"
              value={matrix.tempo}
              options={[
                { value: "Time", label: "Tempo" },
                { value: "Beats", label: "Batidas" },
              ]}
              onChange={(tempo) => {
                const next = tempo as "Time" | "Beats";
                if (next === matrix.tempo) return;
                const duration = convertDuration(matrix.duration, matrix.tempo, next, state.bpm);
                client.send({ cmd: "rgbmatrix.set_property", id, name: "tempo", value: next });
                client.send({ cmd: "function.set_speed", id, duration });
              }}
            />
            {matrix.tempo === "Beats" && (
              <span className="self-end pb-1 font-mono text-[9px] text-dim">
                BPM {state.bpm || 120}
              </span>
            )}
          </div>
          <div className="flex flex-col gap-1">
            <p className="text-[9px] leading-snug text-dim">
              Cores 0–1: só início e fim entram na animação; 2–4 não são usadas pelos scripts atuais
            </p>
            <div className="flex flex-wrap gap-2">
              {matrix.colors
                .filter((color) => color.index <= 1)
                .map((color) => (
                <div
                  key={color.index}
                  className="flex items-center gap-1.5 rounded border border-line bg-control px-1.5 py-1"
                >
                  <span className="font-mono text-[9px] text-dim">cor {color.index}</span>
                  <input
                    type="color"
                    aria-label={`Cor ${color.index}`}
                    title={
                      color.argb === null
                        ? color.index === 0
                          ? "cor 0 removida: o script usa o vermelho padrão"
                          : "cor 1 removida: o script fica sem cor final"
                        : undefined
                    }
                    value={
                      color.argb === null
                        ? color.index === 0
                          ? "#ff0000"
                          : "#000000"
                        : `#${(color.argb & 0xffffff).toString(16).padStart(6, "0")}`
                    }
                    onChange={(event) =>
                      client.send({
                        cmd: "rgbmatrix.set_color",
                        id,
                        index: color.index,
                        argb: 0xff000000 + parseInt(event.target.value.slice(1), 16),
                      })
                    }
                    className={`h-5 w-8 cursor-pointer rounded border border-line bg-field ${
                      color.argb === null && color.index !== 0 ? "opacity-40" : ""
                    }`}
                  />
                  <button
                    type="button"
                    aria-label={`Remover cor ${color.index}`}
                    title={
                      color.index === 0
                        ? "remover cor 0 (o script usa o vermelho padrão)"
                        : "remover cor 1 (sem cor final)"
                    }
                    onClick={() =>
                      client.send({ cmd: "rgbmatrix.set_color", id, index: color.index, argb: null })
                    }
                    className="h-5 w-5 cursor-pointer rounded text-[11px] text-dim hover:bg-surface hover:text-ink"
                  >
                    ×
                  </button>
                </div>
              ))}
            </div>
          </div>
          {matrix.properties.length > 0 && (
            <div className="flex flex-wrap gap-x-4 gap-y-2">
              {matrix.properties.map((property) => (
                <label
                  key={property.name}
                  className="flex items-center gap-1 text-[9px] tracking-[0.08em] text-dim uppercase"
                >
                  {property.name}
                  <PropertyInput
                    value={property.value}
                    onCommit={(value) =>
                      client.send({ cmd: "rgbmatrix.set_property", id, name: property.name, value })
                    }
                  />
                </label>
              ))}
            </div>
          )}
          <div className="flex items-start gap-4">
            <canvas ref={canvas} className="rounded border border-line bg-app" />
            <div className="flex flex-col gap-2 text-[10px] text-dim">
              <button
                type="button"
                onClick={() => setPlaying(!playing)}
                className="h-6 w-[72px] cursor-pointer rounded border border-line bg-control text-[9px] tracking-[0.08em] text-ink-label uppercase hover:border-hover"
              >
                {playing ? "Pausar" : "Animar"}
              </button>
              <label className="flex items-center gap-2">
                fase
                <input
                  aria-label="Fase"
                  type="range"
                  min={0}
                  max={100}
                  value={Math.round((map?.phase ?? 0) * 100)}
                  onChange={(event) => {
                    setPlaying(false);
                    client.send({
                      cmd: "rgbmatrix.preview",
                      id,
                      phase: Number(event.target.value) / 100,
                    });
                  }}
                  className="accent-edit"
                />
              </label>
              <span className="font-mono">
                {map ? `${map.width}×${map.height} · fase ${map.phase.toFixed(2)}` : "sem preview"}
              </span>
            </div>
          </div>
        </div>
      )}
    </Modal>
  );
}

function Select({
  label,
  value,
  options,
  onChange,
}: {
  label: string;
  value: string;
  options: { value: string; label: string }[];
  onChange: (value: string) => void;
}) {
  return (
    <label className="flex items-center gap-1.5 text-[9px] tracking-[0.08em] text-dim uppercase">
      {label}
      <select
        aria-label={label}
        value={value}
        onChange={(event) => onChange(event.target.value)}
        className="h-6 cursor-pointer rounded border border-line bg-field px-1 text-[10px] text-ink"
      >
        {options.map((option) => (
          <option key={option.value} value={option.value}>
            {option.label}
          </option>
        ))}
      </select>
    </label>
  );
}

/// Numérico solto (ex.: multiplicador de velocidade), commit no blur/Enter.
function NumberInput({
  label,
  title,
  value,
  step,
  min,
  onCommit,
}: {
  label: string;
  title: string;
  value: number;
  step: number;
  min?: number;
  onCommit: (value: number) => void;
}) {
  const [local, setLocal] = useState(String(value));
  useEffect(() => setLocal(String(value)), [value]);
  const commit = () => {
    const floor = min ?? 0;
    const parsed = Math.max(floor, Number(local) || floor);
    if (parsed !== value) onCommit(parsed);
    else setLocal(String(value));
  };
  return (
    <label className="flex items-center gap-1 text-[9px] tracking-[0.08em] text-dim uppercase">
      {label}
      <input
        aria-label={label}
        title={title}
        type="number"
        min={min ?? 0}
        step={step}
        value={local}
        onChange={(event) => setLocal(event.target.value)}
        onBlur={commit}
        onKeyDown={(event) => {
          if (event.key === "Enter") commit();
        }}
        className="h-6 w-[52px] rounded border border-line bg-field px-1 text-right font-mono text-[10px] text-ink"
      />
    </label>
  );
}

/// Propriedade do script Lua (ex.: `M1`, `Angle`), commit no blur.
function PropertyInput({
  value,
  onCommit,
}: {
  value: string;
  onCommit: (value: string) => void;
}) {
  const [local, setLocal] = useState(value);
  useEffect(() => setLocal(value), [value]);
  return (
    <input
      aria-label="Valor da propriedade"
      value={local}
      onChange={(event) => setLocal(event.target.value)}
      onBlur={() => local !== value && onCommit(local)}
      onKeyDown={(event) => {
        if (event.key === "Enter" && local !== value) onCommit(local);
      }}
      className="h-6 w-[120px] rounded border border-line bg-field px-1 font-mono text-[10px] text-ink"
    />
  );
}

function capitalize(value: string): string {
  return value.charAt(0).toUpperCase() + value.slice(1);
}

/// O engine só reconhece `UV` maiúsculo (issue 36); o resto é capitalizado.
function controlModeName(mode: string): string {
  return mode === "uv" ? "UV" : capitalize(mode);
}

function runOrderName(value: string): string {
  return value === "ping_pong" ? "PingPong" : value === "single_shot" ? "SingleShot" : "Loop";
}
