//! Editor do EFX (efeito de movimento, F3): algoritmo, geometria, velocidades,
//! propagação e a lista de fixtures do efeito. O estado vem de `efx.state`
//! (cacheado no store); as edições vão por `efx.set_property` e o host reemite.

import { useEffect, useState, useSyncExternalStore } from "react";
import type { EngineClient } from "../../protocol";
import type { AppStore } from "../../store";
import { Modal } from "../../setup/modals/Modal";
import { NumberField, Select } from "./fields";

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
  const [targetToAdd, setTargetToAdd] = useState(
    state.fixtures[0] ? `fixture:${state.fixtures[0].id}` : "",
  );
  const [headToAdd, setHeadToAdd] = useState(0);
  const addTarget = () => {
    if (!efx || !targetToAdd) return;
    const [kind, raw] = targetToAdd.split(":");
    const target = Number(raw);
    if (kind === "group") {
      const group = state.groups.find((candidate) => candidate.id === target);
      // Grupo expande nas fixtures; o head escolhido vale para todas.
      for (const fixture of group?.fixtures ?? []) {
        const exists = efx.fixtures.some(
          (member) => member.fixture === fixture && member.head === headToAdd,
        );
        if (!exists) client.send({ cmd: "efx.add_fixture", id, fixture, head: headToAdd });
      }
      return;
    }
    client.send({ cmd: "efx.add_fixture", id, fixture: target, head: headToAdd });
  };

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
              label="Tempo"
              value={efx.tempo}
              options={[
                ["Time", "Tempo"],
                ["Beats", "Batidas"],
              ]}
              onChange={(value) => set("tempo", value)}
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
            <NumberField
              label="Duração"
              suffix={efx.tempo === "Beats" ? "batidas" : "ms"}
              value={efx.tempo === "Beats" ? efx.duration / 1000 : efx.duration}
              step={efx.tempo === "Beats" ? 0.25 : 100}
              min={0}
              onCommit={(value) =>
                set("duration", efx.tempo === "Beats" ? Math.round(value * 1000) : value)
              }
            />
            <NumberField label="FadeIn" suffix="ms" value={efx.fade_in} step={100} onCommit={(value) => set("fade_in", value)} />
            <NumberField label="FadeOut" suffix="ms" value={efx.fade_out} step={100} onCommit={(value) => set("fade_out", value)} />
          </div>

          <div>
            <p className="text-[9px] tracking-[0.08em] text-muted uppercase">Fixtures do efeito</p>
            {efx.fixtures.length === 0 ? (
              <p className="mt-1 text-[10px] text-dim">nenhuma fixture no efeito</p>
            ) : (
              <div className="mt-1 flex flex-col gap-1">
                {efx.fixtures.map((fixture) => (
                  <span
                    key={`${fixture.fixture}-${fixture.head}`}
                    className="flex items-center gap-2 font-mono text-[10px] text-ink-label"
                  >
                    <span className="min-w-0 flex-1">
                      fixt {fixture.fixture} · head {fixture.head} · {fixture.mode} ·{" "}
                      {fixture.direction} · offset {fixture.start_offset}
                    </span>
                    <button
                      type="button"
                      aria-label={`Remover fixture ${fixture.fixture} head ${fixture.head}`}
                      onClick={() =>
                        client.send({
                          cmd: "efx.remove_fixture",
                          id,
                          fixture: fixture.fixture,
                          head: fixture.head,
                        })
                      }
                      className="cursor-pointer rounded border border-line px-1 text-[9px] text-dim hover:border-danger hover:text-danger"
                    >
                      remover
                    </button>
                  </span>
                ))}
              </div>
            )}
            <div className="mt-2 flex items-end gap-2">
              <label className="flex min-w-0 flex-1 flex-col gap-1 text-[9px] tracking-[0.08em] text-dim uppercase">
                Adicionar fixture ou grupo
                <select
                  aria-label="Fixture ou grupo do efeito"
                  value={targetToAdd}
                  onChange={(event) => setTargetToAdd(event.target.value)}
                  className="h-7 rounded border border-line bg-field px-1.5 text-[10px] text-ink"
                >
                  <option value="">—</option>
                  {state.groups.length > 0 && (
                    <optgroup label="Grupos">
                      {state.groups.map((group) => (
                        <option key={`group-${group.id}`} value={`group:${group.id}`}>
                          {group.name} · {group.fixtures.length} fixtures
                        </option>
                      ))}
                    </optgroup>
                  )}
                  <optgroup label="Fixtures">
                    {state.fixtures.map((fixture) => (
                      <option key={`fixture-${fixture.id}`} value={`fixture:${fixture.id}`}>
                        {fixture.name} · {fixture.manufacturer} {fixture.model}
                      </option>
                    ))}
                  </optgroup>
                </select>
              </label>
              <NumberField
                label="Head"
                value={headToAdd}
                min={0}
                max={255}
                onCommit={setHeadToAdd}
              />
              <button
                type="button"
                disabled={!targetToAdd}
                onClick={addTarget}
                className="h-7 cursor-pointer rounded bg-edit px-3 text-[9px] font-medium tracking-[0.08em] text-app uppercase disabled:cursor-not-allowed disabled:opacity-40"
              >
                Adicionar
              </button>
            </div>
          </div>
        </div>
      )}
    </Modal>
  );
}
