//! Editor do cue list (Chaser): tempos comuns, direção/run order/tempo, modos
//! de velocidade e a lista de passos. A paleta de cenas fica à esquerda: clique
//! adiciona ao fim, arraste para o fim ou para uma posição entre os passos.

import { useEffect, useState, useSyncExternalStore } from "react";
import type { EngineClient } from "../../protocol";
import type { AppStore } from "../../store";
import { Modal } from "../../setup/modals/Modal";
import { NumberField, Select } from "./fields";

const SPEED_MODES: [string, string][] = [
  ["Default", "Default"],
  ["Common", "Common"],
  ["PerStep", "Por passo"],
];

const SCENE_MIME = "application/x-openlights-scene";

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
  const scenes = state.functions.filter((fn) => fn.kind === "Scene");
  const [search, setSearch] = useState("");
  const [name, setName] = useState(chaser?.name ?? "");
  // `null` = sem drag em andamento; `steps.length` = soltar no fim.
  const [dropIndex, setDropIndex] = useState<number | null>(null);
  useEffect(() => {
    if (!chaser) client.send({ cmd: "query.chaser", id });
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [id, client]);
  useEffect(() => {
    if (chaser) setName(chaser.name);
  }, [chaser?.name]);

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
    if (Array.from(event.dataTransfer.types).includes(SCENE_MIME)) {
      event.preventDefault();
      event.dataTransfer.dropEffect = "copy";
    }
  };
  const dropScene = (event: React.DragEvent, index: number) => {
    if (!Array.from(event.dataTransfer.types).includes(SCENE_MIME)) return;
    event.preventDefault();
    const scene = Number(event.dataTransfer.getData(SCENE_MIME));
    setDropIndex(null);
    if (scene) addScene(scene, index);
  };

  return (
    <Modal
      title={`Cue list · ${chaser?.name ?? `#${id}`}`}
      width="w-[960px] max-w-[calc(100vw-48px)]"
      onClose={onClose}
    >
      {!chaser ? (
        <p className="text-[11px] text-dim">carregando cue list…</p>
      ) : (
        <div className="flex h-[600px] max-h-[70vh] gap-4">
          <aside className="flex w-[270px] shrink-0 flex-col gap-2 border-r border-line pr-3">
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
            <div className="grid min-h-0 flex-1 grid-cols-2 content-start gap-1 overflow-y-auto pb-1">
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
                  onDragEnd={() => setDropIndex(null)}
                  onClick={() => addScene(scene.id)}
                  className="flex min-h-[50px] cursor-grab flex-col justify-between rounded border border-line bg-control p-1.5 text-left hover:border-accent/60 active:cursor-grabbing"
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
          </aside>

          <div className="flex min-w-0 flex-1 flex-col gap-3 overflow-y-auto pr-1">
            <div className="flex items-end gap-3">
              <label className="flex min-w-0 flex-1 flex-col gap-1 text-[9px] tracking-[0.08em] text-dim uppercase">
                Nome
                <input
                  aria-label="Nome do cue list"
                  value={name}
                  onChange={(event) => setName(event.target.value)}
                  onBlur={commitName}
                  onKeyDown={(event) => {
                    if (event.key === "Enter") commitName();
                    if (event.key === "Escape") setName(chaser.name);
                  }}
                  className="h-7 rounded border border-line bg-field px-2 text-[11px] text-ink"
                />
              </label>
              <span className="pb-1 font-mono text-[9px] text-dim">
                {chaser.steps.length} {chaser.steps.length === 1 ? "PASSO" : "PASSOS"}
              </span>
            </div>

            <div className="flex flex-wrap items-end gap-x-4 gap-y-2">
              <NumberField
                label="FadeIn"
                suffix="ms"
                value={chaser.fade_in}
                min={0}
                step={100}
                onCommit={(value) => set("fade_in", value)}
              />
              <NumberField
                label="FadeOut"
                suffix="ms"
                value={chaser.fade_out}
                min={0}
                step={100}
                onCommit={(value) => set("fade_out", value)}
              />
              <NumberField
                label="Duração"
                suffix="ms"
                value={chaser.duration}
                min={0}
                step={100}
                onCommit={(value) => set("duration", value)}
              />
              <Select
                label="Direção"
                value={chaser.direction}
                options={[
                  ["Forward", "Forward"],
                  ["Backward", "Backward"],
                ]}
                onChange={(value) => set("direction", value)}
              />
              <Select
                label="Run order"
                value={chaser.run_order}
                options={[
                  ["Loop", "Loop"],
                  ["PingPong", "PingPong"],
                  ["SingleShot", "SingleShot"],
                  ["Random", "Random"],
                ]}
                onChange={(value) => set("run_order", value)}
              />
              <Select
                label="Tempo"
                value={chaser.tempo}
                options={[
                  ["Time", "Tempo"],
                  ["Beats", "Batidas"],
                ]}
                onChange={(value) => set("tempo", value)}
              />
            </div>

            <div className="flex flex-wrap items-end gap-x-4 gap-y-2">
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

            <div className="flex min-h-0 flex-1 flex-col">
              <div className="flex items-center justify-between">
                <p className="text-[9px] tracking-[0.08em] text-muted uppercase">Passos</p>
                <span className="text-[8px] text-dim">↓ solte uma cena entre os passos</span>
              </div>
              {chaser.steps.length === 0 ? (
                <div
                  onDragOver={(event) => {
                    allowDrop(event);
                    setDropIndex(0);
                  }}
                  onDragLeave={() => setDropIndex(null)}
                  onDrop={(event) => dropScene(event, 0)}
                  aria-label="Soltar cena no fim"
                  className={`mt-2 flex min-h-[120px] items-center justify-center rounded border border-dashed px-3 py-4 text-center text-[10px] ${
                    dropIndex === 0
                      ? "border-accent bg-accent/10 text-accent"
                      : "border-track text-dim"
                  }`}
                >
                  arraste uma cena da esquerda ou clique nela para criar o primeiro passo
                </div>
              ) : (
                <div className="mt-2 flex flex-col gap-1">
                  <div className="grid grid-cols-[24px_minmax(0,1fr)_70px_70px_70px_84px] gap-2 px-1 text-[8px] tracking-[0.08em] text-dim uppercase">
                    <span>#</span>
                    <span>Cena</span>
                    <span>FadeIn</span>
                    <span>Hold</span>
                    <span>FadeOut</span>
                    <span />
                  </div>
                  {chaser.steps.map((step, index) => (
                    <div
                      key={index}
                      onDragOver={(event) => {
                        allowDrop(event);
                        setDropIndex(index);
                      }}
                      onDragLeave={() => setDropIndex(null)}
                      onDrop={(event) => dropScene(event, index)}
                      className={`grid grid-cols-[24px_minmax(0,1fr)_70px_70px_70px_84px] items-center gap-2 rounded px-1 py-1 ${
                        dropIndex === index
                          ? "bg-accent/10 ring-1 ring-accent/60"
                          : "bg-field/60"
                      }`}
                    >
                      <span className="font-mono text-[9px] text-dim">
                        {String(index + 1).padStart(2, "0")}
                      </span>
                      <select
                        aria-label={`Cena do passo ${index + 1}`}
                        value={step.scene}
                        onChange={(event) =>
                          client.send({
                            cmd: "chaser.set_step",
                            id,
                            index,
                            scene: Number(event.target.value),
                          })
                        }
                        className="h-7 min-w-0 rounded border border-line bg-field px-1.5 text-[10px] text-ink"
                      >
                        {scenes.map((scene) => (
                          <option key={scene.id} value={scene.id}>
                            {scene.name}
                          </option>
                        ))}
                      </select>
                      <NumberField
                        label={`FadeIn do passo ${index + 1}`}
                        hideLabel
                        value={step.fade_in}
                        min={0}
                        step={100}
                        onCommit={(value) =>
                          client.send({ cmd: "chaser.set_step", id, index, fade_in: value })
                        }
                      />
                      <NumberField
                        label={`Hold do passo ${index + 1}`}
                        hideLabel
                        value={step.hold}
                        min={0}
                        step={100}
                        onCommit={(value) =>
                          client.send({ cmd: "chaser.set_step", id, index, hold: value })
                        }
                      />
                      <NumberField
                        label={`FadeOut do passo ${index + 1}`}
                        hideLabel
                        value={step.fade_out}
                        min={0}
                        step={100}
                        onCommit={(value) =>
                          client.send({ cmd: "chaser.set_step", id, index, fade_out: value })
                        }
                      />
                      <div className="flex gap-1">
                        <button
                          type="button"
                          aria-label={`Subir passo ${index + 1}`}
                          disabled={index === 0}
                          onClick={() =>
                            client.send({
                              cmd: "chaser.move_step",
                              id,
                              from: index,
                              to: index - 1,
                            })
                          }
                          className="h-6 w-6 cursor-pointer rounded border border-line text-[9px] text-dim hover:border-hover disabled:cursor-not-allowed disabled:opacity-30"
                        >
                          ↑
                        </button>
                        <button
                          type="button"
                          aria-label={`Descer passo ${index + 1}`}
                          disabled={index === chaser.steps.length - 1}
                          onClick={() =>
                            client.send({
                              cmd: "chaser.move_step",
                              id,
                              from: index,
                              to: index + 1,
                            })
                          }
                          className="h-6 w-6 cursor-pointer rounded border border-line text-[9px] text-dim hover:border-hover disabled:cursor-not-allowed disabled:opacity-30"
                        >
                          ↓
                        </button>
                        <button
                          type="button"
                          aria-label={`Remover passo ${index + 1}`}
                          onClick={() =>
                            client.send({ cmd: "chaser.remove_step", id, index })
                          }
                          className="h-6 w-6 cursor-pointer rounded border border-line text-[9px] text-dim hover:border-danger hover:text-danger"
                        >
                          ✕
                        </button>
                      </div>
                    </div>
                  ))}
                  <div
                    onDragOver={(event) => {
                      allowDrop(event);
                      setDropIndex(chaser.steps.length);
                    }}
                    onDragLeave={() => setDropIndex(null)}
                    onDrop={(event) => dropScene(event, chaser.steps.length)}
                    aria-label="Soltar cena no fim"
                    className={`mt-1 flex min-h-[44px] items-center justify-center rounded border border-dashed px-3 text-[10px] ${
                      dropIndex === chaser.steps.length
                        ? "border-accent bg-accent/10 text-accent"
                        : "border-track text-dim"
                    }`}
                  >
                    {dropIndex === chaser.steps.length
                      ? "solte para adicionar ao fim"
                      : "arraste uma cena aqui para adicionar ao fim"}
                  </div>
                </div>
              )}
            </div>
          </div>
        </div>
      )}
    </Modal>
  );
}
