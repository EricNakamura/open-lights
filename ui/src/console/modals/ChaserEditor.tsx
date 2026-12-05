//! Editor do cue list (Chaser) em **painel lateral** (issue 05): a grade
//! continua visível. Cabeçalho com transporte (⏮ ⏭ ⏹ GO) e o lead real do
//! runner (`chaser.goto` → `chaser.state.lead`), lista de passos com barra
//! proporcional aos tempos, arraste para reordenar (`chaser.move_step`), drop
//! de cena sobre um passo substituindo a cena (`chaser.set_step`), captura do
//! programmer (`programmer.store` + `chaser.add_step`) e paleta de cenas.

import { useEffect, useState, useSyncExternalStore } from "react";
import type { EngineClient } from "../../protocol";
import type { AppStore } from "../../store";
import { NumberField, Select } from "./fields";

const SPEED_MODES: [string, string][] = [
  ["Default", "Padrão"],
  ["Common", "Comum"],
  ["PerStep", "Por passo"],
];

const DIRECTION_OPTIONS: [string, string][] = [
  ["Forward", "Frente"],
  ["Backward", "Trás"],
];

const RUN_ORDER_OPTIONS: [string, string][] = [
  ["Loop", "Repetir"],
  ["PingPong", "Vai-e-volta"],
  ["SingleShot", "Uma vez"],
  ["Random", "Aleatório"],
];

const TEMPO_OPTIONS: [string, string][] = [
  ["Time", "Tempo"],
  ["Beats", "Batidas"],
];

const SCENE_MIME = "application/x-openlights-scene";
const STEP_MIME = "application/x-openlights-chaser-step";

const pad = (index: number) => String(index).padStart(2, "0");

/// Milésimos de batida → ms (`× 60000/BPM`); BPM 0 cai em 120, como o busk.
function effectiveMs(millibeats: number, bpm: number): number {
  return Math.round((millibeats * 60000) / ((bpm > 0 ? bpm : 120) * 1000));
}

export function ChaserEditor({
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
  const chaser = state.chaserStates[id];
  const running = state.running.has(id);
  const scenes = state.functions.filter((fn) => fn.kind === "Scene");
  const [search, setSearch] = useState("");
  const [name, setName] = useState(chaser?.name ?? "");
  const [advanced, setAdvanced] = useState(false);
  // `null` = sem drag em andamento; `steps.length` = soltar no fim.
  const [gapDrop, setGapDrop] = useState<number | null>(null);
  // Passo sob uma cena/outro passo sendo arrastado.
  const [overStep, setOverStep] = useState<number | null>(null);
  // Cenas existentes antes do STORE: a nova aparece no `functions.list` e vira
  // o passo do fim (2 comandos existentes + um refresh).
  const [captureFrom, setCaptureFrom] = useState<number[] | null>(null);

  useEffect(() => {
    if (!chaser) client.send({ cmd: "query.chaser", id });
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [id, client]);
  useEffect(() => {
    if (chaser) setName(chaser.name);
  }, [chaser?.name]);
  // O lead vem do runner: consulta enquanto toca (o engine não empurra passo).
  useEffect(() => {
    if (!running) return;
    const timer = setInterval(() => client.send({ cmd: "query.chaser", id }), 250);
    return () => clearInterval(timer);
  }, [running, id, client]);
  useEffect(() => {
    if (!captureFrom) return;
    const created = state.functions.find(
      (fn) => fn.kind === "Scene" && !captureFrom.includes(fn.id),
    );
    if (!created) return;
    setCaptureFrom(null);
    client.send({ cmd: "chaser.add_step", id, scene: created.id });
  }, [state.functions, captureFrom, id, client]);

  const filteredScenes = scenes.filter((scene) =>
    !search.trim() || scene.name.toLowerCase().includes(search.trim().toLowerCase()),
  );
  const set = (property: string, value: string | number) =>
    client.send({
      cmd: "chaser.set_property",
      id,
      property,
      value: String(value),
    });
  const commitName = () => {
    const trimmed = name.trim();
    if (chaser && trimmed && trimmed !== chaser.name) {
      client.send({ cmd: "function.rename", id, name: trimmed });
    } else if (chaser) {
      setName(chaser.name);
    }
  };
  const addScene = (scene: number, index?: number) =>
    client.send({ cmd: "chaser.add_step", id, scene, ...(index === undefined ? {} : { index }) });
  const allowDrop = (event: React.DragEvent) => {
    const types = Array.from(event.dataTransfer.types);
    if (types.includes(SCENE_MIME) || types.includes(STEP_MIME)) {
      event.preventDefault();
      event.dataTransfer.dropEffect = types.includes(STEP_MIME) ? "move" : "copy";
    }
  };
  // Gap entre passos = inserir a cena ali; sobre um passo = substituir.
  const dropScene = (event: React.DragEvent, index: number, replace: boolean) => {
    if (!Array.from(event.dataTransfer.types).includes(SCENE_MIME)) return;
    event.preventDefault();
    const scene = Number(event.dataTransfer.getData(SCENE_MIME));
    setGapDrop(null);
    setOverStep(null);
    if (!scene) return;
    if (replace) client.send({ cmd: "chaser.set_step", id, index, scene });
    else addScene(scene, index);
  };
  const dropOnStep = (event: React.DragEvent, index: number) => {
    if (Array.from(event.dataTransfer.types).includes(STEP_MIME)) {
      event.preventDefault();
      const from = Number(event.dataTransfer.getData(STEP_MIME));
      setOverStep(null);
      if (Number.isInteger(from) && from !== index) {
        client.send({ cmd: "chaser.move_step", id, from, to: index });
      }
      return;
    }
    dropScene(event, index, true);
  };

  const total = chaser?.steps.length ?? 0;
  const lead = chaser?.lead ?? -1;
  const goto = (index: number) => client.send({ cmd: "chaser.goto", id, index });
  const go = () => goto(0);
  const previous = () => goto(Math.max(0, lead > 0 ? lead - 1 : 0));
  const next = () => goto(Math.min(total - 1, lead < 0 ? 0 : lead + 1));
  const stop = () => client.send({ cmd: "function.set_status", id, status: "stopped" });
  const capture = () => {
    if (!chaser || state.programmer.values.length === 0) return;
    setCaptureFrom(scenes.map((scene) => scene.id));
    client.send({ cmd: "programmer.store", name: `Captura ${pad(total + 1)}` });
  };

  const beats = chaser?.tempo === "Beats";
  const bpm = state.bpm > 0 ? state.bpm : 120;

  return (
    <aside
      aria-label={`Cue list ${chaser?.name ?? id}`}
      className="flex h-full w-[400px] shrink-0 flex-col border-l border-line bg-surface"
    >
      <header className="flex shrink-0 items-center gap-2 border-b border-line px-3 py-2">
        <span className="text-[9px] tracking-[0.1em] text-dim uppercase">Cue list</span>
        <input
          aria-label="Nome do cue list"
          value={name}
          onChange={(event) => setName(event.target.value)}
          onBlur={commitName}
          onKeyDown={(event) => {
            if (event.key === "Enter") commitName();
            if (event.key === "Escape") setName(chaser?.name ?? "");
          }}
          className="min-w-0 flex-1 rounded border border-transparent bg-transparent px-1 text-[11px] font-semibold tracking-[0.04em] text-ink uppercase hover:border-line focus:border-edit focus:outline-none"
        />
        <button
          type="button"
          aria-label="Fechar painel do cue list"
          onClick={onClose}
          className="h-6 w-6 cursor-pointer rounded border border-line text-[10px] text-dim hover:text-ink"
        >
          ✕
        </button>
      </header>

      {!chaser ? (
        <p className="p-3 text-[11px] text-dim">carregando cue list…</p>
      ) : (
        <>
          <div className="flex shrink-0 items-center gap-1 border-b border-line px-3 py-2">
            <button
              type="button"
              aria-label="Passo anterior"
              disabled={total === 0}
              onClick={previous}
              className="h-7 w-8 cursor-pointer rounded border border-line bg-control text-[10px] text-ink-label hover:border-hover disabled:cursor-not-allowed disabled:opacity-30"
            >
              ⏮
            </button>
            <button
              type="button"
              aria-label="Próximo passo"
              disabled={total === 0}
              onClick={next}
              className="h-7 w-8 cursor-pointer rounded border border-line bg-control text-[10px] text-ink-label hover:border-hover disabled:cursor-not-allowed disabled:opacity-30"
            >
              ⏭
            </button>
            <button
              type="button"
              aria-label="Parar cue list"
              onClick={stop}
              className="h-7 w-8 cursor-pointer rounded border border-line bg-control text-[10px] text-ink-label hover:border-hover"
            >
              ⏹
            </button>
            <button
              type="button"
              aria-label="GO"
              disabled={total === 0}
              onClick={go}
              className="h-7 cursor-pointer rounded bg-accent px-3 text-[9px] font-semibold tracking-[0.08em] text-app uppercase disabled:cursor-not-allowed disabled:opacity-40"
            >
              GO
            </button>
            <span
              aria-live="polite"
              className="ml-auto font-mono text-[9px] tracking-[0.06em] text-dim"
            >
              {running
                ? lead >= 0
                  ? `PASSO ${pad(lead + 1)} / ${pad(total)}`
                  : `PASSO — / ${pad(total)}`
                : "PARADO"}
            </span>
          </div>

          <div className="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto p-3">
            <section className="flex flex-col gap-1.5">
              <div className="flex items-center justify-between gap-2">
                <p className="text-[9px] tracking-[0.08em] text-muted uppercase">
                  Passos · {total}
                </p>
                <button
                  type="button"
                  aria-label="Capturar do programmer"
                  disabled={state.programmer.values.length === 0}
                  title={
                    state.programmer.values.length === 0
                      ? "nada staged no programmer"
                      : "Grava uma cena nova e adiciona ao fim da cue list"
                  }
                  onClick={capture}
                  className="h-6 cursor-pointer rounded border border-edit px-2 text-[9px] font-medium tracking-[0.06em] text-edit uppercase disabled:cursor-not-allowed disabled:border-line disabled:text-dim"
                >
                  + Capturar do programmer
                </button>
              </div>

              {total === 0 ? (
                <div
                  onDragOver={(event) => {
                    allowDrop(event);
                    setGapDrop(0);
                  }}
                  onDragLeave={() => setGapDrop(null)}
                  onDrop={(event) => dropScene(event, 0, false)}
                  aria-label="Soltar cena no fim"
                  className={`flex min-h-[120px] items-center justify-center rounded border border-dashed px-3 py-4 text-center text-[10px] ${
                    gapDrop === 0
                      ? "border-accent bg-accent/10 text-accent"
                      : "border-track text-dim"
                  }`}
                >
                  arraste uma cena ou capture do programmer para criar o primeiro passo
                </div>
              ) : (
                <div className="flex flex-col gap-1">
                  {chaser.steps.map((step, index) => (
                    <div key={index} className="flex flex-col gap-1">
                      <div
                        onDragOver={(event) => {
                          allowDrop(event);
                          setGapDrop(index);
                        }}
                        onDragLeave={() => setGapDrop(null)}
                        onDrop={(event) => dropScene(event, index, false)}
                        aria-label={`Inserir cena no passo ${index + 1}`}
                        className={`h-1.5 rounded-full ${
                          gapDrop === index ? "bg-accent" : "bg-transparent"
                        }`}
                      />
                      <div
                        onDragOver={(event) => {
                          allowDrop(event);
                          setOverStep(index);
                        }}
                        onDragLeave={() => setOverStep(null)}
                        onDrop={(event) => dropOnStep(event, index)}
                        aria-label={`Passo ${index + 1}`}
                        className={`flex flex-col gap-1 rounded border px-1.5 py-1.5 ${
                          overStep === index
                            ? "border-accent bg-accent/10"
                            : lead === index
                              ? "border-accent/60 bg-accent/5"
                              : "border-line bg-control"
                        }`}
                      >
                        <div className="flex items-center gap-1">
                          <button
                            type="button"
                            draggable
                            aria-label={`Arrastar passo ${index + 1}`}
                            title="Arraste para reordenar"
                            onDragStart={(event) => {
                              event.dataTransfer.setData(STEP_MIME, String(index));
                              event.dataTransfer.effectAllowed = "move";
                            }}
                            onDragEnd={() => setOverStep(null)}
                            className="h-5 w-4 cursor-grab text-[10px] leading-none text-dim active:cursor-grabbing"
                          >
                            ⠿
                          </button>
                          <span className="w-5 font-mono text-[9px] text-dim">
                            {pad(index + 1)}
                          </span>
                          {lead === index && (
                            <span aria-label="Passo atual" className="text-[9px] text-accent">
                              ▶
                            </span>
                          )}
                          <span
                            className="min-w-0 flex-1 truncate text-[10px] text-ink"
                            title={step.name || `Cena ${step.scene}`}
                          >
                            {step.name || `Cena ${step.scene}`}
                          </span>
                          <button
                            type="button"
                            aria-label={`Remover passo ${index + 1}`}
                            onClick={() => client.send({ cmd: "chaser.remove_step", id, index })}
                            className="h-5 w-5 cursor-pointer rounded border border-line text-[9px] text-dim hover:border-danger hover:text-danger"
                          >
                            ✕
                          </button>
                        </div>
                        <StepBar
                          index={index}
                          fadeIn={step.fade_in}
                          hold={step.hold}
                          fadeOut={step.fade_out}
                        />
                        <div className="grid grid-cols-3 gap-1 text-[8px] tracking-[0.06em] text-dim uppercase">
                          <span>FadeIn</span>
                          <span>Hold</span>
                          <span>FadeOut</span>
                        </div>
                        <div className="grid grid-cols-3 gap-1">
                          <NumberField
                            label={`FadeIn do passo ${index + 1}`}
                            hideLabel
                            suffix={beats ? "batidas" : undefined}
                            value={beats ? step.fade_in / 1000 : step.fade_in}
                            min={0}
                            step={beats ? 0.25 : 100}
                            onCommit={(value) =>
                              client.send({
                                cmd: "chaser.set_step",
                                id,
                                index,
                                fade_in: beats ? Math.round(value * 1000) : value,
                              })
                            }
                          />
                          <NumberField
                            label={`Hold do passo ${index + 1}`}
                            hideLabel
                            suffix={beats ? "batidas" : undefined}
                            value={beats ? step.hold / 1000 : step.hold}
                            min={0}
                            step={beats ? 0.25 : 100}
                            onCommit={(value) =>
                              client.send({
                                cmd: "chaser.set_step",
                                id,
                                index,
                                hold: beats ? Math.round(value * 1000) : value,
                              })
                            }
                          />
                          <NumberField
                            label={`FadeOut do passo ${index + 1}`}
                            hideLabel
                            suffix={beats ? "batidas" : undefined}
                            value={beats ? step.fade_out / 1000 : step.fade_out}
                            min={0}
                            step={beats ? 0.25 : 100}
                            onCommit={(value) =>
                              client.send({
                                cmd: "chaser.set_step",
                                id,
                                index,
                                fade_out: beats ? Math.round(value * 1000) : value,
                              })
                            }
                          />
                        </div>
                        {beats && (
                          <p className="text-right font-mono text-[8px] text-dim">
                            Hold ≈ {effectiveMs(step.hold, bpm)} ms
                          </p>
                        )}
                      </div>
                    </div>
                  ))}
                  <div
                    onDragOver={(event) => {
                      allowDrop(event);
                      setGapDrop(total);
                    }}
                    onDragLeave={() => setGapDrop(null)}
                    onDrop={(event) => dropScene(event, total, false)}
                    aria-label="Soltar cena no fim"
                    className={`mt-1 flex min-h-[40px] items-center justify-center rounded border border-dashed px-3 text-[10px] ${
                      gapDrop === total
                        ? "border-accent bg-accent/10 text-accent"
                        : "border-track text-dim"
                    }`}
                  >
                    {gapDrop === total
                      ? "solte para adicionar ao fim"
                      : "arraste uma cena aqui para adicionar ao fim"}
                  </div>
                </div>
              )}
            </section>

            <section className="flex flex-col gap-2">
              <p className="text-[9px] tracking-[0.08em] text-muted uppercase">Tempos</p>
              <div className="flex flex-wrap gap-x-3 gap-y-2">
                <NumberField
                  label="FadeIn"
                  suffix={beats ? "batidas" : "ms"}
                  value={beats ? chaser.fade_in / 1000 : chaser.fade_in}
                  min={0}
                  step={beats ? 0.25 : 100}
                  onCommit={(value) =>
                    set("fade_in", beats ? Math.round(value * 1000) : value)
                  }
                />
                <NumberField
                  label="Duração"
                  suffix={beats ? "batidas" : "ms"}
                  value={beats ? chaser.duration / 1000 : chaser.duration}
                  min={0}
                  step={beats ? 0.25 : 100}
                  onCommit={(value) =>
                    set("duration", beats ? Math.round(value * 1000) : value)
                  }
                />
                <NumberField
                  label="FadeOut"
                  suffix={beats ? "batidas" : "ms"}
                  value={beats ? chaser.fade_out / 1000 : chaser.fade_out}
                  min={0}
                  step={beats ? 0.25 : 100}
                  onCommit={(value) =>
                    set("fade_out", beats ? Math.round(value * 1000) : value)
                  }
                />
              </div>
              {beats && (
                <p className="font-mono text-[8px] text-dim">
                  Duração efetiva ≈ {effectiveMs(chaser.duration, bpm)} ms · {bpm} BPM
                </p>
              )}
            </section>

            <section className="flex flex-col gap-2">
              <button
                type="button"
                aria-expanded={advanced}
                onClick={() => setAdvanced(!advanced)}
                className="flex cursor-pointer items-center gap-1 text-[9px] tracking-[0.08em] text-muted uppercase hover:text-ink"
              >
                <span aria-hidden>{advanced ? "▾" : "▸"}</span> Avançado
              </button>
              {advanced && (
                <div className="flex flex-wrap gap-x-3 gap-y-2">
                  <Select
                    label="Direção"
                    value={chaser.direction}
                    options={DIRECTION_OPTIONS}
                    onChange={(value) => set("direction", value)}
                  />
                  <Select
                    label="Ordem de execução"
                    value={chaser.run_order}
                    options={RUN_ORDER_OPTIONS}
                    onChange={(value) => set("run_order", value)}
                  />
                  <Select
                    label="Tempo"
                    value={chaser.tempo}
                    options={TEMPO_OPTIONS}
                    onChange={(value) => set("tempo", value)}
                  />
                  <Select
                    label="Modo FadeIn"
                    value={chaser.fade_in_mode}
                    options={SPEED_MODES}
                    onChange={(value) => set("fade_in_mode", value)}
                  />
                  <Select
                    label="Modo FadeOut"
                    value={chaser.fade_out_mode}
                    options={SPEED_MODES}
                    onChange={(value) => set("fade_out_mode", value)}
                  />
                  <Select
                    label="Modo Duração"
                    value={chaser.duration_mode}
                    options={SPEED_MODES}
                    onChange={(value) => set("duration_mode", value)}
                  />
                </div>
              )}
            </section>

            <section className="flex flex-col gap-1.5">
              <div className="flex items-center justify-between">
                <span className="text-[9px] tracking-[0.08em] text-muted uppercase">
                  Cenas · {scenes.length}
                </span>
                <span className="text-[8px] text-dim">clique ou arraste</span>
              </div>
              <input
                type="search"
                aria-label="Buscar cena"
                placeholder="Buscar cena…"
                value={search}
                onChange={(event) => setSearch(event.target.value)}
                className="h-7 rounded border border-line bg-field px-2 text-[10px] text-ink outline-none placeholder:text-dim"
              />
              <div className="grid grid-cols-2 content-start gap-1">
                {filteredScenes.map((scene) => (
                  <button
                    key={scene.id}
                    type="button"
                    draggable
                    aria-label={`Adicionar cena ${scene.name}`}
                    title={`${scene.name} — clique para adicionar ou arraste para os passos`}
                    onDragStart={(event) => {
                      event.dataTransfer.setData(SCENE_MIME, String(scene.id));
                      event.dataTransfer.effectAllowed = "copy";
                    }}
                    onDragEnd={() => {
                      setGapDrop(null);
                      setOverStep(null);
                    }}
                    onClick={() => addScene(scene.id)}
                    className="flex min-h-[46px] cursor-grab flex-col justify-between rounded border border-line bg-control p-1.5 text-left hover:border-accent/60 active:cursor-grabbing"
                  >
                    <span className="line-clamp-2 break-words text-[10px] leading-tight text-ink">
                      {scene.name}
                    </span>
                    <span className="mt-1 font-mono text-[8px] text-dim">#{scene.id}</span>
                  </button>
                ))}
                {filteredScenes.length === 0 && (
                  <p className="col-span-2 py-2 text-[10px] text-dim">nenhuma cena encontrada</p>
                )}
              </div>
            </section>
          </div>
        </>
      )}
    </aside>
  );
}

/// Barra proporcional a FadeIn/Hold/FadeOut — lê o ritmo da cue list de relance.
function StepBar({
  index,
  fadeIn,
  hold,
  fadeOut,
}: {
  index: number;
  fadeIn: number;
  hold: number;
  fadeOut: number;
}) {
  const total = fadeIn + hold + fadeOut;
  const width = (value: number) => (total > 0 ? `${(value / total) * 100}%` : "0%");
  return (
    <div
      role="img"
      aria-label={`Tempos do passo ${index + 1}`}
      title={`FadeIn ${fadeIn} · Hold ${hold} · FadeOut ${fadeOut}`}
      className="flex h-1.5 overflow-hidden rounded bg-track"
    >
      <span data-part="fade_in" style={{ width: width(fadeIn) }} className="bg-accent" />
      <span data-part="hold" style={{ width: width(hold) }} className="bg-hover" />
      <span data-part="fade_out" style={{ width: width(fadeOut) }} className="bg-edit" />
    </div>
  );
}
