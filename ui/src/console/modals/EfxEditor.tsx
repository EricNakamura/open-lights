//! Editor do EFX (efeito de movimento, F3): algoritmo, geometria, velocidades,
//! propagação e a lista de fixtures do efeito. O estado vem de `efx.state`
//! (cacheado no store); as edições vão por `efx.set_property` e o host reemite.

import { useEffect, useState, useSyncExternalStore } from "react";
import type { EngineClient } from "../../protocol";
import type { AppStore } from "../../store";
import { Modal } from "../../setup/modals/Modal";

const ALGORITHMS = [
  "Circle",
  "Eight",
  "Line",
  "Line2",
  "Diamond",
  "Square",
  "SquareChoppy",
  "SquareTrue",
  "Leaf",
  "Lissajous",
];

export function EfxEditor({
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
  const efx = state.efxStates[id];
  useEffect(() => {
    if (!efx) client.send({ cmd: "query.efx", id });
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [id, client]);
  const set = (property: string, value: string | number | boolean) =>
    client.send({
      cmd: "efx.set_property",
      id,
      property,
      value: typeof value === "boolean" ? (value ? "1" : "0") : String(value),
    });

  return (
    <Modal title={`EFX · ${efx?.name ?? `#${id}`}`} width="w-[600px]" onClose={onClose}>
      {!efx ? (
        <p className="text-[11px] text-dim">carregando efeito…</p>
      ) : (
        <div className="flex flex-col gap-4">
          <div className="grid grid-cols-3 gap-x-4 gap-y-2">
            <Select
              label="Algoritmo"
              value={efx.algorithm}
              options={ALGORITHMS.map((algorithm) => [algorithm, algorithm])}
              onChange={(value) => set("algorithm", value)}
            />
            <Select
              label="Direção"
              value={efx.direction}
              options={[
                ["Forward", "Forward"],
                ["Backward", "Backward"],
              ]}
              onChange={(value) => set("direction", value)}
            />
            <Select
              label="Run order"
              value={efx.run_order}
              options={[
                ["Loop", "Loop"],
                ["PingPong", "PingPong"],
                ["SingleShot", "SingleShot"],
              ]}
              onChange={(value) => set("run_order", value)}
            />
            <Select
              label="Propagação"
              value={efx.propagation}
              options={[
                ["Parallel", "Parallel"],
                ["Serial", "Serial"],
                ["Asymmetric", "Asymmetric"],
              ]}
              onChange={(value) => set("propagation", value)}
            />
            <label className="flex items-end gap-2 text-[9px] tracking-[0.08em] text-dim uppercase">
              <input
                type="checkbox"
                aria-label="Relativo"
                checked={efx.is_relative}
                onChange={(event) => set("is_relative", event.target.checked)}
                className="h-3.5 w-3.5 accent-edit"
              />
              Relativo
            </label>
          </div>

          <div className="flex flex-wrap gap-x-4 gap-y-2">
            <NumberField label="Width" value={efx.width} min={0} max={127} onCommit={(value) => set("width", value)} />
            <NumberField label="Height" value={efx.height} min={0} max={127} onCommit={(value) => set("height", value)} />
            <NumberField label="Rotação" value={efx.rotation} min={0} max={359} onCommit={(value) => set("rotation", value)} />
            <NumberField label="Start offset" value={efx.start_offset} min={0} max={359} onCommit={(value) => set("start_offset", value)} />
            <NumberField label="Offset X" value={efx.x_offset} min={0} max={255} onCommit={(value) => set("x_offset", value)} />
            <NumberField label="Offset Y" value={efx.y_offset} min={0} max={255} onCommit={(value) => set("y_offset", value)} />
            {efx.algorithm === "Lissajous" && (
              <>
                <NumberField label="Freq X" value={efx.x_frequency} min={0} max={5} step={0.1} onCommit={(value) => set("x_frequency", value)} />
                <NumberField label="Freq Y" value={efx.y_frequency} min={0} max={5} step={0.1} onCommit={(value) => set("y_frequency", value)} />
                <NumberField label="Fase X" value={efx.x_phase} step={0.1} onCommit={(value) => set("x_phase", value)} />
                <NumberField label="Fase Y" value={efx.y_phase} step={0.1} onCommit={(value) => set("y_phase", value)} />
              </>
            )}
          </div>

          <div className="flex flex-wrap gap-x-4 gap-y-2">
            <NumberField label="Duração" suffix="ms" value={efx.duration} step={100} onCommit={(value) => set("duration", value)} />
            <NumberField label="FadeIn" suffix="ms" value={efx.fade_in} step={100} onCommit={(value) => set("fade_in", value)} />
            <NumberField label="FadeOut" suffix="ms" value={efx.fade_out} step={100} onCommit={(value) => set("fade_out", value)} />
          </div>

          <div>
            <p className="text-[9px] tracking-[0.08em] text-muted uppercase">Fixtures do efeito</p>
            {efx.fixtures.length === 0 ? (
              <p className="mt-1 text-[10px] text-dim">
                nenhuma fixture — edite o <code>.qxw</code> (o editor de membros não entrou no v1)
              </p>
            ) : (
              <div className="mt-1 flex flex-col gap-1">
                {efx.fixtures.map((fixture) => (
                  <span key={`${fixture.fixture}-${fixture.head}`} className="font-mono text-[10px] text-ink-label">
                    fixt {fixture.fixture} · head {fixture.head} · {fixture.mode} · {fixture.direction} · offset {fixture.start_offset}
                  </span>
                ))}
              </div>
            )}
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
  options: [string, string][];
  onChange: (value: string) => void;
}) {
  return (
    <label className="flex flex-col gap-1 text-[9px] tracking-[0.08em] text-dim uppercase">
      {label}
      <select
        aria-label={label}
        value={value}
        onChange={(event) => onChange(event.target.value)}
        className="h-7 rounded border border-line bg-field px-1.5 text-[10px] text-ink"
      >
        {options.map(([option, text]) => (
          <option key={option} value={option}>
            {text}
          </option>
        ))}
      </select>
    </label>
  );
}

/// Campo numérico com commit no blur/Enter e Esc para reverter (padrão do console).
function NumberField({
  label,
  suffix,
  value,
  min,
  max,
  step = 1,
  onCommit,
}: {
  label: string;
  suffix?: string;
  value: number;
  min?: number;
  max?: number;
  step?: number;
  onCommit: (value: number) => void;
}) {
  const [local, setLocal] = useState(String(value));
  useEffect(() => setLocal(String(value)), [value]);
  const commit = () => {
    const parsed = Number(local);
    if (!Number.isFinite(parsed)) {
      setLocal(String(value));
      return;
    }
    const bounded = Math.min(max ?? parsed, Math.max(min ?? parsed, parsed));
    if (bounded !== value) onCommit(bounded);
    else setLocal(String(value));
  };
  return (
    <label className="flex items-center gap-1 text-[9px] tracking-[0.08em] text-dim uppercase">
      {label}
      <input
        aria-label={label}
        type="number"
        min={min}
        max={max}
        step={step}
        value={local}
        onChange={(event) => setLocal(event.target.value)}
        onBlur={commit}
        onKeyDown={(event) => {
          if (event.key === "Enter") commit();
          if (event.key === "Escape") setLocal(String(value));
        }}
        className="h-6 w-[64px] rounded border border-line bg-field px-1 text-right font-mono text-[10px] text-ink"
      />
      {suffix && <span className="font-mono text-[9px]">{suffix}</span>}
    </label>
  );
}
