//! SETUP › Funções › Matrizes (issue 06): galeria grupo × animação. A matriz é
//! criada aqui (nunca no SHOW) e o script é gravado na criação — por isso
//! escolher grupo + script e aplicar é idempotente (`rgbmatrix.create` reusa a
//! existente). O painel à direita edita a matriz criada com `rgbmatrix.*`.

import { useEffect, useRef, useState, useSyncExternalStore } from "react";
import type { EngineClient } from "../../protocol";
import { AppStore } from "../../store";
import { NumberField, Select } from "../../console/modals/fields";
import { consoleSlots } from "../../console/grid/slots";
import { TOTAL } from "../../console/grid/constants";
import { convertDuration, previewStep, speedNote } from "../../console/matrixPreview";
import { SectionHead } from "../../console/SectionHead";

const TEMPO_OPTIONS: [string, string][] = [
  ["Time", "Tempo"],
  ["Beats", "Batidas"],
];
const CONTROL_OPTIONS: [string, string][] = [
  ["Rgb", "RGB"],
  ["White", "Branco"],
  ["Amber", "Âmbar"],
  ["UV", "UV"],
  ["Dimmer", "Dimmer"],
  ["Shutter", "Shutter"],
];
const RUN_ORDER_OPTIONS: [string, string][] = [
  ["Loop", "Repetir"],
  ["PingPong", "Vai-e-volta"],
  ["SingleShot", "Uma vez"],
];
const BLEND_OPTIONS: [string, string][] = [
  ["Normal", "Normal"],
  ["Mask", "Máscara"],
  ["Additive", "Aditiva"],
  ["Subtractive", "Subtrativa"],
];
const DIRECTION_OPTIONS: [string, string][] = [
  ["Forward", "Frente"],
  ["Backward", "Trás"],
];

type Binding = { page: number; slot: number; pageName: string; already: boolean };

function pageLabel(
  pages: { id: number; name: string }[],
  index: number,
): string {
  return pages[index].name || `Página ${index + 1}`;
}

/// Primeira célula livre na ordem do fill, preferindo a página "Matrizes"
/// (mesmo destino do wizard de cenas). Se a função já aparece na grade —
/// inclusive pelo fill — devolve onde está, para o vínculo não pular célula
/// (issue 10).
function freeCell(
  functions: { id: number; name: string; kind: string; running: boolean }[],
  pages: { id: number; name: string; cells: { slot: number; function: number }[] }[],
  functionId: number | null,
): Binding | null {
  if (pages.length === 0) {
    // shortcut: sem página, o vínculo cria a página 0 sem nome — `console.add_page`
    // não aceita nome; nomear quando o protocolo expuser `name`.
    const visible = functionId === null ? -1 : functions.findIndex((fn) => fn.id === functionId);
    if (visible >= 0 && visible < TOTAL) {
      return { page: 0, slot: visible, pageName: "Página 1", already: true };
    }
    return functions.length < TOTAL
      ? { page: 0, slot: functions.length, pageName: "Página 1", already: false }
      : null;
  }
  const preferred = pages.findIndex((page) => page.name.toLowerCase() === "matrizes");
  const order = preferred >= 0 ? [preferred, ...pages.map((_, index) => index).filter((index) => index !== preferred)] : pages.map((_, index) => index);
  if (functionId !== null) {
    for (const index of order) {
      const slot = consoleSlots(functions, pages, index).findIndex((fn) => fn?.id === functionId);
      if (slot >= 0) {
        return { page: pages[index].id, slot, pageName: pageLabel(pages, index), already: true };
      }
    }
  }
  for (const index of order) {
    const free = consoleSlots(functions, pages, index).findIndex((fn) => fn === undefined);
    if (free >= 0) {
      return { page: pages[index].id, slot: free, pageName: pageLabel(pages, index), already: false };
    }
  }
  return null;
}

export function MatrixGallery({
  store,
  client,
}: {
  store: AppStore;
  client: EngineClient;
}) {
  const state = useSyncExternalStore(store.subscribe, store.getSnapshot);
  const catalog = state.matrixScripts;
  const [group, setGroup] = useState<number | null>(null);
  const [script, setScript] = useState<string | null>(null);
  const [search, setSearch] = useState("");
  const [selected, setSelected] = useState<number | null>(null);
  const [playing, setPlaying] = useState(true);
  const [notice, setNotice] = useState<string | null>(null);
  const canvas = useRef<HTMLCanvasElement>(null);

  const eligible = state.groups.filter((candidate) => candidate.matrix);
  const matrices = catalog?.matrices ?? [];
  const existing = matrices.find(
    (matrix) => matrix.group === group && matrix.script === script,
  );
  const matrix = selected === null ? undefined : state.matrixStates[selected];
  const map = selected === null ? undefined : state.matrixMaps[selected];
  const query = search.trim().toLowerCase();
  const scripts = (catalog?.scripts ?? []).filter(
    (name) => !query || name.toLowerCase().includes(query),
  );
  const target = freeCell(state.functions, state.consolePages, selected);
  const running = selected !== null && state.running.has(selected);

  useEffect(() => {
    store.update((current) => ({ ...current, matrixCreated: null }));
    setSelected(null);
    client.send({ cmd: "query.rgbmatrix_scripts" });
  }, [client, store, state.projectPath]);

  // Grupo + script escolhidos: se já existe matriz do par, ela vira a prévia.
  useEffect(() => {
    if (existing) {
      setSelected(existing.id);
    } else {
      setSelected(null);
    }
  }, [existing?.id, group, script]);

  useEffect(() => {
    if (selected !== null && !state.matrixStates[selected]) {
      client.send({ cmd: "query.rgbmatrix", id: selected });
    }
  }, [client, selected, state.matrixStates]);

  // `rgbmatrix.create`: abre a matriz na prévia e avisa criada/reusada.
  useEffect(() => {
    if (!state.matrixCreated) return;
    const created = state.matrixCreated;
    setSelected(created.id);
    setNotice(
      created.created
        ? `«${created.name}» criada.`
        : `«${created.name}» já existia: reusada, sem duplicar.`,
    );
    store.update((current) => ({ ...current, matrixCreated: null }));
  }, [state.matrixCreated, store]);

  // Preview a 120 ms com o passo do tempo efetivo (issue 02): Velocidade,
  // Duração, Tempo e BPM mudam o ritmo na hora; Duração 0 não anima.
  useEffect(() => {
    if (selected === null || !matrix || !playing) return;
    const id = selected;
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
  }, [client, selected, matrix, playing, store]);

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

  const option = (tag: string, value: string) => {
    if (selected !== null) client.send({ cmd: "rgbmatrix.set_option", id: selected, tag, value });
  };
  const property = (name: string, value: string) => {
    if (selected !== null) {
      client.send({ cmd: "rgbmatrix.set_property", id: selected, name, value });
    }
  };

  const apply = () => {
    if (group === null || script === null) return;
    const name = `${state.groups.find((candidate) => candidate.id === group)?.name ?? `Grupo ${group}`} · ${script}`;
    client.send({ cmd: "rgbmatrix.create", name, group, script });
  };
  const bind = () => {
    if (selected === null || !target) return;
    client.send({ cmd: "console.set_cell", page: target.page, slot: target.slot, function: selected });
    const cell = String(target.slot + 1).padStart(2, "0");
    setNotice(
      target.already
        ? `«${matrix?.name ?? `Matriz ${selected}`}» já está na célula ${cell} (${target.pageName}): vínculo fixado.`
        : `«${matrix?.name ?? `Matriz ${selected}`}» fixada na célula ${cell} (${target.pageName}).`,
    );
  };

  return (
    <div className="flex min-h-0 flex-1">
      <div className="flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto p-4">
        {notice && (
          <p className="rounded-md border border-line bg-field px-3 py-2 text-[10px] text-ink-label">
            {notice}
          </p>
        )}

        <section>
          <SectionHead label="GRUPOS ELEGÍVEIS" meta={String(eligible.length)} />
          <div className="mt-2 flex flex-wrap gap-1.5">
            {eligible.map((candidate) => (
              <button
                key={candidate.id}
                type="button"
                aria-pressed={group === candidate.id}
                onClick={() => setGroup(candidate.id)}
                className={`h-8 cursor-pointer rounded border px-2.5 text-left text-[10px] ${
                  group === candidate.id
                    ? "border-select bg-select/10 text-ink"
                    : "border-line bg-control text-ink-label hover:border-hover"
                }`}
              >
                <span className="font-medium">{candidate.name}</span>
                <span className="ml-1.5 font-mono text-[9px] text-dim">
                  {candidate.size.x}×{candidate.size.y} · {candidate.fixtures.length}
                </span>
              </button>
            ))}
            {eligible.length === 0 && (
              <p className="rounded-lg border border-dashed border-track px-3 py-3 text-[10px] text-dim">
                Nenhum grupo tem geometria (&gt;1 posição) e RGB para uma RGBMatrix.
              </p>
            )}
          </div>
        </section>

        <section>
          <div className="flex items-end justify-between gap-3">
            <SectionHead label="ANIMAÇÕES" meta={String(scripts.length)} />
            <input
              type="search"
              aria-label="Buscar animação"
              placeholder="Buscar animação…"
              value={search}
              onChange={(event) => setSearch(event.target.value)}
              className="h-8 w-[240px] rounded border border-line bg-field px-2 text-[11px] text-ink outline-none placeholder:text-dim"
            />
          </div>
          {catalog === null ? (
            <p className="mt-2 text-[10px] text-dim">lendo os scripts de matriz…</p>
          ) : catalog.scripts.length === 0 ? (
            <p className="mt-2 rounded-lg border border-dashed border-track px-3 py-4 text-[10px] text-dim">
              Nenhum script em --scripts (pasta RGBScripts do QLC+). Os padrões estáticos acima
              continuam disponíveis.
            </p>
          ) : (
            <div className="mt-2 grid gap-1.5 sm:grid-cols-2 xl:grid-cols-3">
              {scripts.map((name) => {
                const already = group !== null && matrices.some(
                  (matrix) => matrix.group === group && matrix.script === name,
                );
                const active = script === name;
                return (
                  <button
                    key={name}
                    type="button"
                    aria-label={`Animação ${name}`}
                    aria-pressed={active}
                    disabled={group === null}
                    onClick={() => setScript(name)}
                    title={group === null ? "escolha um grupo" : already ? "já existe matriz deste grupo com este script" : undefined}
                    className={`flex h-9 items-center gap-2 rounded border px-2.5 text-left text-[10px] disabled:cursor-not-allowed disabled:opacity-50 ${
                      active
                        ? "border-select bg-select/10 text-ink"
                        : "border-line bg-surface text-ink-label hover:border-hover"
                    }`}
                  >
                    <span aria-hidden className={`font-mono text-[11px] ${already ? "text-accent" : "text-transparent"}`}>
                      ✓
                    </span>
                    <span className="min-w-0 flex-1 truncate">{name}</span>
                    {already && (
                      <span className="font-mono text-[8px] tracking-[0.06em] text-accent uppercase">
                        existe
                      </span>
                    )}
                  </button>
                );
              })}
              {scripts.length === 0 && (
                <p className="col-span-full rounded-lg border border-dashed border-track px-3 py-4 text-center text-[10px] text-dim">
                  nenhuma animação encontrada
                </p>
              )}
            </div>
          )}
        </section>

        <div className="flex flex-wrap items-center gap-2 rounded-lg border border-line bg-surface p-3">
          <button
            type="button"
            disabled={group === null || script === null}
            onClick={apply}
            className="h-8 cursor-pointer rounded bg-edit px-4 text-[9px] font-medium tracking-[0.08em] text-app uppercase disabled:cursor-not-allowed disabled:opacity-40"
          >
            {existing ? "Aplicar (reusa)" : "Aplicar"}
          </button>
          <span className="text-[10px] text-dim">
            {group === null
              ? "escolha um grupo e uma animação"
              : script === null
                ? "escolha uma animação"
                : `«${state.groups.find((candidate) => candidate.id === group)?.name} · ${script}»`}
          </span>
        </div>
      </div>

      <aside
        aria-label="Prévia da matriz"
        className="flex h-full w-[400px] shrink-0 flex-col border-l border-line bg-surface"
      >
        <header className="flex shrink-0 items-center gap-2 border-b border-line px-3 py-2">
          <span className="text-[9px] tracking-[0.1em] text-dim uppercase">Matriz</span>
          <span className="min-w-0 flex-1 truncate text-[11px] font-semibold tracking-[0.04em] text-ink uppercase">
            {matrix?.name ?? "—"}
          </span>
          {matrix && (
            <button
              type="button"
              aria-pressed={running}
              onClick={() =>
                client.send({
                  cmd: "function.set_status",
                  id: matrix.id,
                  status: running ? "stopped" : "running",
                })
              }
              className={`h-6 cursor-pointer rounded px-2 text-[9px] font-medium tracking-[0.08em] uppercase ${
                running ? "bg-danger text-app" : "bg-edit text-app"
              }`}
            >
              {running ? "Parar" : "Rodar agora"}
            </button>
          )}
        </header>

        <div className="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto p-3">
          {!matrix ? (
            <p className="rounded border border-dashed border-track px-2 py-3 text-[10px] text-dim">
              {group !== null && script !== null
                ? `«${state.groups.find((candidate) => candidate.id === group)?.name} · ${script}» ainda não existe: Aplicar cria a matriz e a prévia aparece aqui.`
                : "escolha um grupo e uma animação para ver a prévia."}
            </p>
          ) : (
            <>
              <canvas ref={canvas} className="rounded border border-line bg-app" />
              <div className="flex items-center gap-2 text-[9px] text-dim">
                <button
                  type="button"
                  onClick={() => setPlaying(!playing)}
                  className="h-6 w-[72px] cursor-pointer rounded border border-line bg-control text-[9px] tracking-[0.08em] text-ink-label uppercase hover:border-hover"
                >
                  {playing ? "Pausar" : "Animar"}
                </button>
                <label className="flex flex-1 items-center gap-2">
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
                        id: matrix.id,
                        phase: Number(event.target.value) / 100,
                      });
                    }}
                    className="flex-1 accent-edit"
                  />
                </label>
                <span className="font-mono">
                  {map ? `${map.width}×${map.height}` : "sem preview"}
                </span>
              </div>
              <p className="text-[9px] leading-snug text-dim">
                prévia do mapa do script · ControlMode e cor de passo não são simulados
                {matrix.duration <= 0 ? " · Duração 0: prévia parada" : ""}
              </p>

              <section className="flex flex-col gap-2">
                <p className="text-[9px] tracking-[0.08em] text-muted uppercase">Tempo</p>
                <div className="grid grid-cols-2 gap-x-3 gap-y-2">
                  <Select
                    label="Tempo"
                    value={matrix.tempo}
                    options={TEMPO_OPTIONS}
                    onChange={(value) => {
                      const next = value as "Time" | "Beats";
                      if (next === matrix.tempo) return;
                      const duration = convertDuration(matrix.duration, matrix.tempo, next, state.bpm);
                      client.send({ cmd: "rgbmatrix.set_property", id: matrix.id, name: "tempo", value: next });
                      client.send({ cmd: "function.set_speed", id: matrix.id, duration });
                    }}
                  />
                  {matrix.tempo === "Beats" && (
                    <span className="self-end pb-1 font-mono text-[9px] text-dim">
                      BPM {state.bpm || 120}
                    </span>
                  )}
                  <NumberField
                    label="Duração"
                    suffix={matrix.tempo === "Beats" ? "batidas" : "ms"}
                    value={matrix.tempo === "Beats" ? matrix.duration / 1000 : matrix.duration}
                    step={matrix.tempo === "Beats" ? 0.25 : 100}
                    min={0}
                    onCommit={(value) =>
                      client.send({
                        cmd: "function.set_speed",
                        id: matrix.id,
                        duration: matrix.tempo === "Beats" ? Math.round(value * 1000) : value,
                      })
                    }
                  />
                  <NumberField
                    label="Velocidade"
                    suffix="×"
                    value={matrix.speed_multiplier}
                    step={0.1}
                    min={0.1}
                    onCommit={(value) =>
                      client.send({ cmd: "rgbmatrix.set_speed_multiplier", id: matrix.id, multiplier: value })
                    }
                  />
                  {speedNote(matrix) && (
                    <span className="self-end pb-1 font-mono text-[9px] text-dim">
                      {speedNote(matrix)}
                    </span>
                  )}
                </div>
              </section>

              <section className="flex flex-col gap-2">
                <p className="text-[9px] tracking-[0.08em] text-muted uppercase">Execução</p>
                <div className="grid grid-cols-2 gap-x-3 gap-y-2">
                  <Select
                    label="Modo"
                    value={controlMode(matrix.control_mode)}
                    options={CONTROL_OPTIONS}
                    onChange={(value) => option("ControlMode", value)}
                  />
                  <Select
                    label="Ordem"
                    value={runOrder(matrix.run_order)}
                    options={RUN_ORDER_OPTIONS}
                    onChange={(value) => option("RunOrder", value)}
                  />
                  <Select
                    label="Blend"
                    value={capitalize(matrix.blend_mode)}
                    options={BLEND_OPTIONS}
                    onChange={(value) => option("BlendMode", value)}
                  />
                  <Select
                    label="Direção"
                    value={matrix.backward ? "Backward" : "Forward"}
                    options={DIRECTION_OPTIONS}
                    onChange={(value) => option("Direction", value)}
                  />
                </div>
              </section>

              <section className="flex flex-col gap-1.5">
                <p className="text-[9px] tracking-[0.08em] text-muted uppercase">Cores 0–1</p>
                <p className="text-[9px] leading-snug text-dim">
                  só início e fim entram na animação; 2–4 não são usadas pelos scripts atuais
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
                            id: matrix.id,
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
                          client.send({ cmd: "rgbmatrix.set_color", id: matrix.id, index: color.index, argb: null })
                        }
                        className="h-5 w-5 cursor-pointer rounded text-[11px] text-dim hover:bg-surface hover:text-ink"
                      >
                        ×
                      </button>
                    </div>
                  ))}
                </div>
              </section>

              {matrix.properties.length > 0 && (
                <section className="flex flex-col gap-1.5">
                  <p className="text-[9px] tracking-[0.08em] text-muted uppercase">
                    Propriedades do script
                  </p>
                  <div className="flex flex-col gap-1">
                    {matrix.properties.map((entry) => (
                      <label
                        key={entry.name}
                        className="flex items-center gap-2 text-[9px] tracking-[0.08em] text-dim uppercase"
                      >
                        <span className="min-w-0 flex-1 truncate">{entry.name}</span>
                        <PropertyInput
                          value={entry.value}
                          onCommit={(value) => property(entry.name, value)}
                        />
                      </label>
                    ))}
                  </div>
                </section>
              )}
            </>
          )}
        </div>

        <footer className="flex shrink-0 items-center gap-2 border-t border-line px-3 py-2">
          <button
            type="button"
            disabled={selected === null || !target}
            onClick={bind}
            title={
              target
                ? `${target.pageName} · célula ${String(target.slot + 1).padStart(2, "0")}${target.already ? " (já aparece aqui pelo fill)" : ""}`
                : "sem célula livre no console"
            }
            className="h-7 flex-1 cursor-pointer rounded border border-accent/60 bg-accent/10 px-2 text-[9px] font-medium tracking-[0.08em] text-accent uppercase hover:bg-accent/20 disabled:cursor-not-allowed disabled:border-line disabled:text-dim"
          >
            {target
              ? `${target.already ? "Já na" : "Vincular"} célula ${String(target.slot + 1).padStart(2, "0")}`
              : "Sem célula livre"}
          </button>
        </footer>
      </aside>
    </div>
  );
}

function capitalize(value: string): string {
  return value.charAt(0).toUpperCase() + value.slice(1);
}

function controlMode(value: string): string {
  return value === "uv" ? "UV" : capitalize(value);
}

function runOrder(value: string): string {
  return value === "ping_pong" ? "PingPong" : value === "single_shot" ? "SingleShot" : "Loop";
}

/// Propriedade do script Lua (ex.: `M1`, `Angle`), commit no blur.
function PropertyInput({ value, onCommit }: { value: string; onCommit: (value: string) => void }) {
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
