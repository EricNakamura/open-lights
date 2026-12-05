//! Editor do EFX (F3/issue 04): **painel lateral** com o palco/grade visíveis.
//! Algoritmo, geometria (em %), velocidades, trajetória e membros editáveis
//! (direção/offset inline). O estado vem de `efx.state` e a trajetória de
//! `efx.trail` (`query.efx_preview`); as edições vão por `efx.set_property`,
//! `efx.set_member`, `efx.add_selection` e `efx.remove_fixture`.

import { useEffect, useState, useSyncExternalStore } from "react";
import type { EfxTrailEvent, EngineClient } from "../../protocol";
import type { AppStore } from "../../store";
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

const DIRECTION_OPTIONS: [string, string][] = [
  ["Forward", "Frente"],
  ["Backward", "Trás"],
];

const RUN_ORDER_OPTIONS: [string, string][] = [
  ["Loop", "Repetir"],
  ["PingPong", "Vai-e-volta"],
  ["SingleShot", "Uma vez"],
];

const PROPAGATION_OPTIONS: [string, string][] = [
  ["Parallel", "Paralela"],
  ["Serial", "Serial"],
  ["Asymmetric", "Assimétrica"],
];

const TEMPO_OPTIONS: [string, string][] = [
  ["Time", "Tempo"],
  ["Beats", "Batidas"],
];

/// Cores das trajetórias (uma por membro, na ordem da lista).
const TRAIL_COLORS = ["#ffd23f", "#00e5a0", "#ffb020", "#ff4d4d", "#7aa2ff", "#c084fc"];

/// Width/Height do fork são DMX 0–127; o operador pensa em %.
const SIZE_MAX = 127;
/// Offset X/Y do fork são DMX 0–255.
const OFFSET_MAX = 255;

function toPercent(value: number, max: number): number {
  return Math.round((value / max) * 100);
}

function fromPercent(value: number, max: number): number {
  return Math.round((value / 100) * max);
}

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
  const trail = state.efxTrails[id];
  const running = state.running.has(id);

  useEffect(() => {
    if (!efx) client.send({ cmd: "query.efx", id });
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [id, client]);

  // A trajetória depende da geometria e dos membros: reconsulta a cada estado.
  useEffect(() => {
    if (!efx) return;
    client.send({ cmd: "query.efx_preview", id });
  }, [efx, id, client]);

  const [name, setName] = useState("");
  useEffect(() => setName(efx?.name ?? ""), [efx?.name]);
  const commitName = () => {
    const trimmed = name.trim();
    if (!efx || !trimmed || trimmed === efx.name) return;
    client.send({ cmd: "function.rename", id, name: trimmed });
  };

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

  const fixtureName = (fixture: number) =>
    state.fixtures.find((candidate) => candidate.id === fixture)?.name ?? `Aparelho ${fixture}`;
  const memberName = (member: { fixture: number; head: number }) =>
    member.head > 0 ? `${fixtureName(member.fixture)} · H${member.head + 1}` : fixtureName(member.fixture);

  return (
    <aside
      aria-label={`EFX ${efx?.name ?? id}`}
      className="flex h-full w-[400px] shrink-0 flex-col border-l border-line bg-surface"
    >
      <header className="flex shrink-0 items-center gap-2 border-b border-line px-3 py-2">
        <span className="text-[9px] tracking-[0.1em] text-dim uppercase">EFX</span>
        <input
          aria-label="Nome do efeito"
          value={name}
          onChange={(event) => setName(event.target.value)}
          onBlur={commitName}
          onKeyDown={(event) => {
            if (event.key === "Enter") commitName();
            if (event.key === "Escape") setName(efx?.name ?? "");
          }}
          className="min-w-0 flex-1 rounded border border-transparent bg-transparent px-1 text-[11px] font-semibold tracking-[0.04em] text-ink uppercase hover:border-line focus:border-edit focus:outline-none"
        />
        {efx && (
          <select
            aria-label="Tempo do efeito"
            value={efx.tempo}
            onChange={(event) => set("tempo", event.target.value)}
            className="h-6 rounded border border-line bg-field px-1 text-[9px] text-ink"
          >
            {TEMPO_OPTIONS.map(([value, label]) => (
              <option key={value} value={value}>
                {label}
              </option>
            ))}
          </select>
        )}
        <button
          type="button"
          aria-pressed={running}
          disabled={!efx}
          onClick={() =>
            client.send({
              cmd: "function.set_status",
              id,
              status: running ? "stopped" : "running",
            })
          }
          className={`h-6 cursor-pointer rounded px-2 text-[9px] font-medium tracking-[0.08em] uppercase disabled:cursor-not-allowed disabled:opacity-40 ${
            running ? "bg-danger text-app" : "bg-edit text-app"
          }`}
        >
          {running ? "Parar" : "Rodar"}
        </button>
        <button
          type="button"
          aria-label="Fechar painel do EFX"
          onClick={onClose}
          className="h-6 w-6 cursor-pointer rounded border border-line text-[10px] text-dim hover:text-ink"
        >
          ✕
        </button>
      </header>

      <div className="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto p-3">
        {!efx ? (
          <p className="text-[11px] text-dim">carregando efeito…</p>
        ) : (
          <>
            <section className="flex flex-col gap-1.5">
              <p className="text-[9px] tracking-[0.08em] text-muted uppercase">Trajetória</p>
              <TrailPreview trail={trail} nameOf={memberName} />
            </section>

            <section className="flex flex-col gap-2">
              <p className="text-[9px] tracking-[0.08em] text-muted uppercase">Movimento</p>
              <div className="grid grid-cols-2 gap-x-3 gap-y-2">
                <Select
                  label="Algoritmo"
                  value={efx.algorithm}
                  options={ALGORITHMS.map((algorithm) => [algorithm, algorithm])}
                  onChange={(value) => set("algorithm", value)}
                />
                <Select
                  label="Direção"
                  value={efx.direction}
                  options={DIRECTION_OPTIONS}
                  onChange={(value) => set("direction", value)}
                />
                <Select
                  label="Ordem de execução"
                  value={efx.run_order}
                  options={RUN_ORDER_OPTIONS}
                  onChange={(value) => set("run_order", value)}
                />
                <Select
                  label="Propagação"
                  value={efx.propagation}
                  options={PROPAGATION_OPTIONS}
                  onChange={(value) => set("propagation", value)}
                />
              </div>
              <label className="flex items-center gap-2 text-[9px] tracking-[0.08em] text-dim uppercase">
                <input
                  type="checkbox"
                  aria-label="Relativo"
                  checked={efx.is_relative}
                  onChange={(event) => set("is_relative", event.target.checked)}
                  className="h-3.5 w-3.5 accent-edit"
                />
                Relativo
              </label>
            </section>

            <section className="flex flex-col gap-2">
              <p className="text-[9px] tracking-[0.08em] text-muted uppercase">Geometria</p>
              <div className="flex flex-wrap gap-x-3 gap-y-2">
                <NumberField
                  label="Largura"
                  suffix="%"
                  value={toPercent(efx.width, SIZE_MAX)}
                  min={0}
                  max={100}
                  onCommit={(value) => set("width", fromPercent(value, SIZE_MAX))}
                />
                <NumberField
                  label="Altura"
                  suffix="%"
                  value={toPercent(efx.height, SIZE_MAX)}
                  min={0}
                  max={100}
                  onCommit={(value) => set("height", fromPercent(value, SIZE_MAX))}
                />
                <NumberField
                  label="Rotação"
                  suffix="°"
                  value={efx.rotation}
                  min={0}
                  max={359}
                  onCommit={(value) => set("rotation", value)}
                />
                <NumberField
                  label="Offset inicial"
                  suffix="°"
                  value={efx.start_offset}
                  min={0}
                  max={359}
                  onCommit={(value) => set("start_offset", value)}
                />
                <NumberField
                  label="Offset X"
                  suffix="%"
                  value={toPercent(efx.x_offset, OFFSET_MAX)}
                  min={0}
                  max={100}
                  onCommit={(value) => set("x_offset", fromPercent(value, OFFSET_MAX))}
                />
                <NumberField
                  label="Offset Y"
                  suffix="%"
                  value={toPercent(efx.y_offset, OFFSET_MAX)}
                  min={0}
                  max={100}
                  onCommit={(value) => set("y_offset", fromPercent(value, OFFSET_MAX))}
                />
                {efx.algorithm === "Lissajous" && (
                  <>
                    <NumberField
                      label="Freq. X"
                      value={efx.x_frequency}
                      min={0}
                      max={5}
                      step={0.1}
                      onCommit={(value) => set("x_frequency", value)}
                    />
                    <NumberField
                      label="Freq. Y"
                      value={efx.y_frequency}
                      min={0}
                      max={5}
                      step={0.1}
                      onCommit={(value) => set("y_frequency", value)}
                    />
                    <NumberField
                      label="Fase X"
                      suffix="°"
                      value={Math.round((efx.x_phase * 180) / Math.PI)}
                      step={5}
                      onCommit={(value) => set("x_phase", (value * Math.PI) / 180)}
                    />
                    <NumberField
                      label="Fase Y"
                      suffix="°"
                      value={Math.round((efx.y_phase * 180) / Math.PI)}
                      step={5}
                      onCommit={(value) => set("y_phase", (value * Math.PI) / 180)}
                    />
                  </>
                )}
              </div>
            </section>

            <section className="flex flex-col gap-2">
              <p className="text-[9px] tracking-[0.08em] text-muted uppercase">Tempos</p>
              <div className="flex flex-wrap gap-x-3 gap-y-2">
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
                <NumberField
                  label="Entrada"
                  suffix="ms"
                  value={efx.fade_in}
                  step={100}
                  min={0}
                  onCommit={(value) => set("fade_in", value)}
                />
                <NumberField
                  label="Saída"
                  suffix="ms"
                  value={efx.fade_out}
                  step={100}
                  min={0}
                  onCommit={(value) => set("fade_out", value)}
                />
              </div>
            </section>

            <section className="flex flex-col gap-1.5">
              <div className="flex items-center justify-between gap-2">
                <p className="text-[9px] tracking-[0.08em] text-muted uppercase">
                  Membros · {efx.fixtures.length}
                </p>
                <button
                  type="button"
                  disabled={state.programmer.selection.length === 0}
                  onClick={() => client.send({ cmd: "efx.add_selection", id })}
                  title={
                    state.programmer.selection.length === 0
                      ? "selecione aparelhos no programmer"
                      : "Adiciona a seleção do programmer (todos os heads)"
                  }
                  className="h-6 cursor-pointer rounded border border-edit px-2 text-[9px] font-medium tracking-[0.06em] text-edit uppercase disabled:cursor-not-allowed disabled:border-line disabled:text-dim"
                >
                  + Seleção
                </button>
              </div>
              {efx.fixtures.length === 0 ? (
                <p className="text-[10px] text-dim">nenhum aparelho no efeito</p>
              ) : (
                <div className="flex flex-col gap-1">
                  {efx.fixtures.map((member) => {
                    const label = memberName(member);
                    return (
                      <div
                        key={`${member.fixture}-${member.head}`}
                        className="flex items-center gap-1.5 rounded border border-line bg-control px-1.5 py-1"
                      >
                        <span className="min-w-0 flex-1 truncate text-[10px] text-ink">
                          {label}
                        </span>
                        <select
                          aria-label={`Direção de ${label}`}
                          value={member.direction}
                          onChange={(event) =>
                            client.send({
                              cmd: "efx.set_member",
                              id,
                              fixture: member.fixture,
                              head: member.head,
                              direction: event.target.value,
                              start_offset: member.start_offset,
                            })
                          }
                          className="h-6 rounded border border-line bg-field px-1 text-[9px] text-ink"
                        >
                          {DIRECTION_OPTIONS.map(([value, text]) => (
                            <option key={value} value={value}>
                              {text}
                            </option>
                          ))}
                        </select>
                        <NumberField
                          label={`Offset de ${label}`}
                          suffix="°"
                          hideLabel
                          value={member.start_offset}
                          min={0}
                          max={359}
                          onCommit={(value) =>
                            client.send({
                              cmd: "efx.set_member",
                              id,
                              fixture: member.fixture,
                              head: member.head,
                              direction: member.direction,
                              start_offset: value,
                            })
                          }
                        />
                        <button
                          type="button"
                          aria-label={`Remover ${label} do efeito`}
                          onClick={() =>
                            client.send({
                              cmd: "efx.remove_fixture",
                              id,
                              fixture: member.fixture,
                              head: member.head,
                            })
                          }
                          className="h-6 w-6 cursor-pointer rounded border border-line text-[9px] text-dim hover:border-danger hover:text-danger"
                        >
                          ✕
                        </button>
                      </div>
                    );
                  })}
                </div>
              )}
              <div className="mt-1 flex items-end gap-2">
                <label className="flex min-w-0 flex-1 flex-col gap-1 text-[9px] tracking-[0.08em] text-dim uppercase">
                  Aparelho ou grupo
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
                            {group.name} · {group.fixtures.length} aparelhos
                          </option>
                        ))}
                      </optgroup>
                    )}
                    <optgroup label="Aparelhos">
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
            </section>
          </>
        )}
      </div>
    </aside>
  );
}

/// Trajetória 2D dos membros (issue 04). Sem `efx.trail` não há desenho: só o
/// aviso — nada de inventar curva.
function TrailPreview({
  trail,
  nameOf,
}: {
  trail: EfxTrailEvent | undefined;
  nameOf: (member: { fixture: number; head: number }) => string;
}) {
  if (!trail) {
    return (
      <p className="rounded border border-dashed border-track px-2 py-3 text-[10px] text-dim">
        lendo a trajetória…
      </p>
    );
  }
  const points = trail.members.flatMap((member) => member.points);
  if (points.length === 0) {
    return (
      <p className="rounded border border-dashed border-track px-2 py-3 text-[10px] text-dim">
        sem membros: adicione aparelhos para ver a trajetória
      </p>
    );
  }
  const xs = points.map(([x]) => x);
  const ys = points.map(([, y]) => y);
  const minX = Math.min(...xs);
  const maxX = Math.max(...xs);
  const minY = Math.min(...ys);
  const maxY = Math.max(...ys);
  const spanX = Math.max(1e-6, maxX - minX);
  const spanY = Math.max(1e-6, maxY - minY);
  // Escala uniforme (círculo continua círculo) e centralizada no quadro.
  const scale = Math.min(100 / spanX, 100 / spanY);
  const offsetX = (100 - spanX * scale) / 2;
  const offsetY = (100 - spanY * scale) / 2;
  const map = ([x, y]: [number, number]) =>
    `${(offsetX + (x - minX) * scale).toFixed(2)},${(offsetY + (y - minY) * scale).toFixed(2)}`;
  return (
    <div className="flex flex-col gap-1.5">
      <svg
        viewBox="0 0 100 100"
        aria-label="Trajetória do efeito"
        className="h-[180px] w-full rounded border border-line bg-app"
      >
        {trail.members.map((member, index) => (
          <polyline
            key={`${member.fixture}-${member.head}`}
            points={member.points.map(map).join(" ")}
            fill="none"
            stroke={TRAIL_COLORS[index % TRAIL_COLORS.length]}
            strokeWidth={1.5}
            vectorEffect="non-scaling-stroke"
          />
        ))}
      </svg>
      <div className="flex flex-wrap gap-x-3 gap-y-1">
        {trail.members.map((member, index) => (
          <span
            key={`${member.fixture}-${member.head}`}
            className="flex items-center gap-1 text-[9px] text-ink-label"
          >
            <span
              aria-hidden
              className="h-2 w-2 rounded-full"
              style={{ backgroundColor: TRAIL_COLORS[index % TRAIL_COLORS.length] }}
            />
            {nameOf(member)}
          </span>
        ))}
      </div>
    </div>
  );
}
