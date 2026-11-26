//! Editores (F2): cenas (valores/velocidades/dump), matrizes (opções, cores,
//! propriedades e preview por fase) e visão de patch. Tudo pelo protocolo.
//!
//! **Quarentena (issue 22)**: fora do app; renomear/apagar foram migrados para
//! o menu da célula. As lacunas viraram as issues 25 (velocidades) e 26
//! (editor de matriz).

import { useEffect, useRef, useState } from "react";
import type { EngineClient } from "../protocol";
import type { AppState } from "../store";

type Tab = "scene" | "matrix" | "patch";

export function Editors({ client, state }: { client: EngineClient; state: AppState }) {
  const [tab, setTab] = useState<Tab>("scene");
  const scenes = state.functions.filter((fn) => fn.kind === "Scene");
  const matrices = state.functions.filter((fn) => fn.kind === "RGBMatrix");
  return (
    <div className="editors">
      <div className="desk-bar">
        <div className="tabs">
          <button className={tab === "scene" ? "on" : ""} onClick={() => setTab("scene")}>Cenas</button>
          <button className={tab === "matrix" ? "on" : ""} onClick={() => setTab("matrix")}>Matrizes</button>
          <button className={tab === "patch" ? "on" : ""} onClick={() => setTab("patch")}>Patch</button>
        </div>
        <span className="monitor-hint">
          edite à vontade; `Operate` testa e o salvar grava o `.qxw`
        </span>
      </div>
      {tab === "scene" && <SceneEditor client={client} state={state} scenes={scenes} />}
      {tab === "matrix" && <MatrixEditor client={client} state={state} matrices={matrices} />}
      {tab === "patch" && <PatchView client={client} state={state} />}
    </div>
  );
}

// ── Cenas ───────────────────────────────────────────────────────────────────

function SceneEditor({
  client,
  state,
  scenes,
}: {
  client: EngineClient;
  state: AppState;
  scenes: { id: number; name: string }[];
}) {
  const [selected, setSelected] = useState<number | null>(null);
  const [newName, setNewName] = useState("");
  const scene = selected !== null ? state.sceneStates[selected] : undefined;

  useEffect(() => {
    if (selected !== null && !state.sceneStates[selected]) {
      client.send({ cmd: "query.scene", id: selected });
    }
  }, [client, selected, state.sceneStates]);

  const valueOf = (fixture: number, channel: number): number | null => {
    const value = scene?.values.find((v) => v.fixture === fixture && v.channel === channel);
    return value ? value.value : null;
  };

  return (
    <div className="editor-body">
      <div className="editor-side">
        <div className="editor-row">
          <input
            placeholder="nova cena"
            value={newName}
            onChange={(event) => setNewName(event.target.value)}
          />
          <button onClick={() => { client.send({ cmd: "scene.create", name: newName }); setNewName(""); }}>
            criar
          </button>
        </div>
        <ul className="function-list">
          {scenes.map((info) => (
            <li key={info.id} className={info.id === selected ? "on" : ""} onClick={() => setSelected(info.id)}>
              <span>{info.name}</span>
              <span className="dim">{info.id}</span>
            </li>
          ))}
        </ul>
        <button
          className="dump-button"
          title="grava o DMX corrente (Simple Desk/cenas) numa cena nova"
          onClick={() => client.send({ cmd: "dmxdump.to_scene", name: `${scene?.name ?? "Cena"} (dump)`, nonzero_only: true, universe: 0 })}
        >
          Dump do DMX → cena
        </button>
      </div>
      <div className="editor-main">
        {!scene ? (
          <p className="dim">selecione uma cena</p>
        ) : (
          <>
            <div className="editor-row">
              <NameField
                value={scene.name}
                onCommit={(name) => client.send({ cmd: "function.rename", id: scene.id, name })}
              />
              <SpeedField label="FadeIn" value={scene.fade_in}
                onCommit={(fade_in) => client.send({ cmd: "function.set_speed", id: scene.id, fade_in })} />
              <SpeedField label="FadeOut" value={scene.fade_out}
                onCommit={(fade_out) => client.send({ cmd: "function.set_speed", id: scene.id, fade_out })} />
              <button
                className="panic"
                onClick={() => {
                  if (confirm(`apagar "${scene.name}"?`)) {
                    client.send({ cmd: "function.delete", id: scene.id });
                    setSelected(null);
                  }
                }}
              >
                apagar
              </button>
            </div>
            <div className="scene-grid">
              {state.fixtures.map((fixture) => (
                <div className="scene-fixture" key={fixture.id}>
                  <span className="fixture-name" title={`universo ${fixture.universe + 1} · endereço ${fixture.address + 1}`}>
                    {fixture.name} #{fixture.id}
                  </span>
                  <div className="scene-channels">
                    {Array.from({ length: fixture.channels }, (_, channel) => {
                      const value = valueOf(fixture.id, channel);
                      return (
                        <label key={channel} className={`scene-channel ${value === null ? "off" : ""}`}>
                          <span className="channel-tag">{channel}</span>
                          <input
                            type="range"
                            min={0}
                            max={255}
                            value={value ?? 0}
                            onChange={(event) =>
                              client.send({
                                cmd: "scene.set_value",
                                id: scene.id,
                                fixture: fixture.id,
                                channel,
                                value: Number(event.target.value),
                              })
                            }
                            title="arraste para gravar; duplo clique remove"
                          />
                          <span className="channel-value">{value ?? "–"}</span>
                          <button
                            title="remover o valor"
                            onClick={() => client.send({ cmd: "scene.remove_value", id: scene.id, fixture: fixture.id, channel })}
                          >
                            ×
                          </button>
                        </label>
                      );
                    })}
                  </div>
                </div>
              ))}
            </div>
          </>
        )}
      </div>
    </div>
  );
}

function NameField({ value, onCommit }: { value: string; onCommit: (name: string) => void }) {
  const [local, setLocal] = useState(value);
  useEffect(() => setLocal(value), [value]);
  return (
    <input
      value={local}
      onChange={(event) => setLocal(event.target.value)}
      onBlur={() => local.trim() && local !== value && onCommit(local)}
    />
  );
}

function SpeedField({ label, value, onCommit }: { label: string; value: number; onCommit: (value: number) => void }) {
  const [local, setLocal] = useState(value);
  useEffect(() => setLocal(value), [value]);
  return (
    <label className="speed-field">
      {label}
      <input
        type="number"
        min={0}
        value={local}
        onChange={(event) => setLocal(Number(event.target.value))}
        onBlur={() => local !== value && onCommit(Math.max(0, local))}
      />
    </label>
  );
}

// ── Matrizes ────────────────────────────────────────────────────────────────

function MatrixEditor({
  client,
  state,
  matrices,
}: {
  client: EngineClient;
  state: AppState;
  matrices: { id: number; name: string }[];
}) {
  const [selected, setSelected] = useState<number | null>(null);
  const matrix = selected !== null ? state.matrixStates[selected] : undefined;
  const map = selected !== null ? state.matrixMaps[selected] : undefined;
  const [playing, setPlaying] = useState(true);
  const canvas = useRef<HTMLCanvasElement>(null);

  useEffect(() => {
    if (selected !== null && !state.matrixStates[selected]) {
      client.send({ cmd: "query.rgbmatrix", id: selected });
    }
  }, [client, selected, state.matrixStates]);

  // Preview animado: pede a fase seguinte a cada 120 ms.
  useEffect(() => {
    if (selected === null || !matrix || !playing) return;
    const timer = setInterval(() => {
      const phase = ((state.matrixMaps[selected]?.phase ?? 0) + 0.03) % 1;
      client.send({ cmd: "rgbmatrix.preview", id: selected, phase });
    }, 120);
    return () => clearInterval(timer);
  }, [client, selected, matrix, playing, state.matrixMaps]);

  useEffect(() => {
    const element = canvas.current;
    if (!element || !map) return;
    const cell = Math.max(10, Math.min(28, Math.floor(480 / Math.max(1, map.width))));
    element.width = map.width * cell;
    element.height = Math.max(1, map.height) * cell;
    const context = element.getContext("2d");
    if (!context) return;
    for (let index = 0; index < map.pixels.length; index++) {
      const x = index % map.width;
      const y = Math.floor(index / map.width);
      const color = map.pixels[index];
      context.fillStyle = `rgb(${(color >> 16) & 0xff}, ${(color >> 8) & 0xff}, ${color & 0xff})`;
      context.fillRect(x * cell, y * cell, cell - 1, cell - 1);
    }
  }, [map]);

  const option = (tag: string, value: string) => client.send({ cmd: "rgbmatrix.set_option", id: matrix!.id, tag, value });

  return (
    <div className="editor-body">
      <div className="editor-side">
        <ul className="function-list">
          {matrices.map((info) => (
            <li key={info.id} className={info.id === selected ? "on" : ""} onClick={() => setSelected(info.id)}>
              <span>{info.name}</span>
              <span className="dim">{info.id}</span>
            </li>
          ))}
        </ul>
      </div>
      <div className="editor-main">
        {!matrix ? (
          <p className="dim">selecione uma matriz</p>
        ) : (
          <div className="matrix-editor">
            <div className="editor-row">
              <NameField value={matrix.name} onCommit={(name) => client.send({ cmd: "function.rename", id: matrix.id, name })} />
              <SpeedField label="Duração" value={matrix.duration}
                onCommit={(duration) => client.send({ cmd: "function.set_speed", id: matrix.id, duration })} />
              <SpeedField label="FadeIn" value={matrix.fade_in}
                onCommit={(fade_in) => client.send({ cmd: "function.set_speed", id: matrix.id, fade_in })} />
              <SpeedField label="FadeOut" value={matrix.fade_out}
                onCommit={(fade_out) => client.send({ cmd: "function.set_speed", id: matrix.id, fade_out })} />
              <SpeedLabel label="Velocidade" value={matrix.speed_multiplier}
                onCommit={(multiplier) => client.send({ cmd: "rgbmatrix.set_speed_multiplier", id: matrix.id, multiplier })} />
            </div>
            <div className="editor-row">
              <label>
                Modo
                <select value={matrix.control_mode} onChange={(event) => option("ControlMode", capitalize(event.target.value))}>
                  {["rgb", "white", "amber", "uv", "dimmer", "shutter"].map((mode) => (
                    <option key={mode} value={mode}>{mode}</option>
                  ))}
                </select>
              </label>
              <label>
                Ordem
                <select value={matrix.run_order} onChange={(event) => option("RunOrder", runOrderName(event.target.value))}>
                  <option value="loop">Loop</option>
                  <option value="ping_pong">PingPong</option>
                  <option value="single_shot">SingleShot</option>
                </select>
              </label>
              <label>
                Blend
                <select value={matrix.blend_mode} onChange={(event) => option("BlendMode", capitalize(event.target.value))}>
                  {["normal", "mask", "additive", "subtractive"].map((mode) => (
                    <option key={mode} value={mode}>{mode}</option>
                  ))}
                </select>
              </label>
              <label>
                Direção
                <select value={matrix.backward ? "backward" : "forward"} onChange={(event) => option("Direction", capitalize(event.target.value))}>
                  <option value="forward">Forward</option>
                  <option value="backward">Backward</option>
                </select>
              </label>
            </div>
            <div className="editor-row colors">
              {matrix.colors.map((color) => (
                <label key={color.index} className={color.argb === null ? "off" : ""}>
                  <span>cor {color.index}</span>
                  <input
                    type="color"
                    value={color.argb === null ? "#000000" : `#${(color.argb & 0xffffff).toString(16).padStart(6, "0")}`}
                    onChange={(event) =>
                      client.send({
                        cmd: "rgbmatrix.set_color",
                        id: matrix.id,
                        index: color.index,
                        argb: 0xff000000 + parseInt(event.target.value.slice(1), 16),
                      })
                    }
                  />
                  <button
                    title="remover cor (volta a inválida, como no fork)"
                    onClick={() => client.send({ cmd: "rgbmatrix.set_color", id: matrix.id, index: color.index, argb: null })}
                  >
                    ×
                  </button>
                </label>
              ))}
            </div>
            <div className="editor-row properties">
              {matrix.properties.map((property) => (
                <label key={property.name}>
                  <span>{property.name}</span>
                  <PropertyField
                    value={property.value}
                    onCommit={(value) => client.send({ cmd: "rgbmatrix.set_property", id: matrix.id, name: property.name, value })}
                  />
                </label>
              ))}
            </div>
            <div className="editor-row preview-row">
              <canvas ref={canvas} className="matrix-preview" />
              <div className="preview-controls">
                <button onClick={() => setPlaying(!playing)}>{playing ? "pausar" : "animar"}</button>
                <label>
                  fase
                  <input
                    type="range"
                    min={0}
                    max={100}
                    value={Math.round((map?.phase ?? 0) * 100)}
                    onChange={(event) => {
                      setPlaying(false);
                      client.send({ cmd: "rgbmatrix.preview", id: matrix.id, phase: Number(event.target.value) / 100 });
                    }}
                  />
                </label>
                <span className="dim">{map ? `${map.width}×${map.height} · fase ${(map.phase).toFixed(2)}` : "sem preview"}</span>
              </div>
            </div>
          </div>
        )}
      </div>
    </div>
  );
}

function PropertyField({ value, onCommit }: { value: string; onCommit: (value: string) => void }) {
  const [local, setLocal] = useState(value);
  useEffect(() => setLocal(value), [value]);
  return (
    <input
      value={local}
      onChange={(event) => setLocal(event.target.value)}
      onBlur={() => local !== value && onCommit(local)}
    />
  );
}

function SpeedLabel({ label, value, onCommit }: { label: string; value: number; onCommit: (value: number) => void }) {
  const [local, setLocal] = useState(value);
  useEffect(() => setLocal(value), [value]);
  return (
    <label className="speed-field">
      {label}
      <input
        type="number"
        step={0.1}
        min={0}
        value={local}
        onChange={(event) => setLocal(Number(event.target.value))}
        onBlur={() => local !== value && onCommit(Math.max(0, local))}
      />
    </label>
  );
}

function capitalize(value: string): string {
  return value.charAt(0).toUpperCase() + value.slice(1);
}

function runOrderName(value: string): string {
  return value === "ping_pong" ? "PingPong" : value === "single_shot" ? "SingleShot" : "Loop";
}

// ── Patch ───────────────────────────────────────────────────────────────────

function PatchView({ client, state }: { client: EngineClient; state: AppState }) {
  useEffect(() => {
    client.send({ cmd: "query.patch" });
    client.send({ cmd: "query.fixture_defs" });
  }, [client]);
  const universes = new Map<number, typeof state.fixtures>();
  for (const fixture of state.fixtures) {
    universes.set(fixture.universe, [...(universes.get(fixture.universe) ?? []), fixture]);
  }
  const addressCount = (universe: number) => universes.get(universe)?.length ?? 0;
  const modesOf = (manufacturer: string, model: string) =>
    state.fixtureDefs.find((def) => def.manufacturer === manufacturer && def.model === model)?.modes ?? [];

  return (
    <div className="patch">
      <h4>Saída (Art-Net)</h4>
      <table>
        <thead>
          <tr><th>universo</th><th>nome</th><th>plugin</th><th>IP de saída</th><th>universo Art-Net</th><th>modo</th><th>fixtures</th></tr>
        </thead>
        <tbody>
          {state.patch.map((entry) => (
            <tr key={entry.universe}>
              <td>{entry.universe + 1}</td>
              <td>{entry.name}</td>
              <td>
                {entry.plugin ?? (
                  <button onClick={() => client.send({ cmd: "patch.set_output", universe: entry.universe })}>
                    patch Art-Net
                  </button>
                )}
              </td>
              <td>
                <PatchField
                  value={entry.output_ip ?? ""}
                  placeholder="127.0.0.1"
                  onCommit={(value) => client.send({ cmd: "patch.set_output", universe: entry.universe, output_ip: value || undefined })}
                />
              </td>
              <td>
                <PatchField
                  value={entry.output_uni === null ? "" : String(entry.output_uni)}
                  placeholder={String(entry.universe)}
                  onCommit={(value) =>
                    client.send({
                      cmd: "patch.set_output",
                      universe: entry.universe,
                      output_uni: value === "" ? undefined : Number(value),
                    })
                  }
                />
              </td>
              <td>
                <select
                  value={entry.transmit_mode ?? "Full"}
                  onChange={(event) =>
                    client.send({ cmd: "patch.set_output", universe: entry.universe, transmit_mode: event.target.value })
                  }
                >
                  {["Full", "Partial", "Standard"].map((mode) => (
                    <option key={mode} value={mode}>{mode}</option>
                  ))}
                </select>
              </td>
              <td className="dim">{addressCount(entry.universe)}</td>
            </tr>
          ))}
        </tbody>
      </table>

      <h4>Fixtures</h4>
      <table>
        <thead>
          <tr><th>#</th><th>nome</th><th>modo</th><th>universo</th><th>endereço</th><th>canais</th></tr>
        </thead>
        <tbody>
          {state.fixtures.map((fixture) => (
            <tr key={fixture.id}>
              <td>{fixture.id}</td>
              <td>
                <PatchField
                  value={fixture.name}
                  onCommit={(value) => value && client.send({ cmd: "fixture.set_patch", id: fixture.id, name: value })}
                />
              </td>
              <td>
                <select
                  className="fixture-mode"
                  value={fixture.mode}
                  onChange={(event) => client.send({ cmd: "fixture.set_mode", id: fixture.id, mode: event.target.value })}
                >
                  {modesOf(fixture.manufacturer, fixture.model).map((mode) => (
                    <option key={mode.name} value={mode.name}>
                      {mode.name} ({mode.channels}ch)
                    </option>
                  ))}
                  {!modesOf(fixture.manufacturer, fixture.model).some((mode) => mode.name === fixture.mode) && (
                    <option value={fixture.mode}>{fixture.mode}</option>
                  )}
                </select>
              </td>
              <td>
                <PatchField
                  value={String(fixture.universe + 1)}
                  onCommit={(value) =>
                    client.send({ cmd: "fixture.set_patch", id: fixture.id, universe: Math.max(1, Number(value)) - 1 })
                  }
                />
              </td>
              <td>
                <PatchField
                  value={String(fixture.address + 1)}
                  onCommit={(value) => {
                    const address = Math.min(511, Math.max(0, Number(value) - 1));
                    client.send({ cmd: "fixture.set_patch", id: fixture.id, address });
                  }}
                />
              </td>
              <td>{fixture.channels}</td>
              <td>
                <button
                  title="apagar (limpa os valores de cena e heads dela)"
                  onClick={() => {
                    if (confirm(`apagar a fixture "${fixture.name}"?`)) {
                      client.send({ cmd: "fixture.delete", id: fixture.id });
                    }
                  }}
                >
                  ×
                </button>
              </td>
            </tr>
          ))}
        </tbody>
      </table>
      <FixtureAddRow client={client} state={state} />

      <h4>Mapa do universo</h4>
      <PatchMap fixtures={state.fixtures} />
      {state.fixtures.length === 0 && <p className="dim">sem fixtures (abra um projeto)</p>}
    </div>
  );
}

/// Diálogo de adicionar fixture: definições do `--fixtures` do engine.
function FixtureAddRow({ client, state }: { client: EngineClient; state: AppState }) {
  const manufacturers = [...new Set(state.fixtureDefs.map((def) => def.manufacturer))].sort();
  const [chosenManufacturer, setChosenManufacturer] = useState<string | null>(null);
  const manufacturer = chosenManufacturer ?? manufacturers[0] ?? "";
  const models = state.fixtureDefs.filter((def) => def.manufacturer === manufacturer).map((def) => def.model);
  const [chosenModel, setChosenModel] = useState<string | null>(null);
  const model = chosenModel ?? models[0] ?? "";
  const modes = state.fixtureDefs.find((def) => def.manufacturer === manufacturer && def.model === model)?.modes ?? [];
  const [chosenMode, setChosenMode] = useState<string | null>(null);
  const mode = chosenMode ?? modes[0]?.name ?? "";
  const [universe, setUniverse] = useState(0);
  const [address, setAddress] = useState(1);
  const [name, setName] = useState("");
  const ready = manufacturer !== "" && model !== "" && mode !== "";

  return (
    <div className="editor-row add-fixture">
      <strong>Adicionar fixture</strong>
      <select value={manufacturer} onChange={(event) => { setChosenManufacturer(event.target.value); setChosenModel(null); setChosenMode(null); }}>
        {manufacturers.map((entry) => <option key={entry} value={entry}>{entry}</option>)}
      </select>
      <select value={model} onChange={(event) => { setChosenModel(event.target.value); setChosenMode(null); }}>
        {models.map((entry) => <option key={entry} value={entry}>{entry}</option>)}
      </select>
      <select value={mode} onChange={(event) => setChosenMode(event.target.value)}>
        {modes.map((entry) => <option key={entry.name} value={entry.name}>{entry.name} ({entry.channels}ch)</option>)}
      </select>
      <label>universo <input type="number" min={1} value={universe + 1}
        onChange={(event) => setUniverse(Math.max(1, Number(event.target.value)) - 1)} /></label>
      <label>endereço <input type="number" min={1} max={512} value={address}
        onChange={(event) => setAddress(Number(event.target.value))} /></label>
      <input placeholder="nome (opcional)" value={name} onChange={(event) => setName(event.target.value)} />
      <button
        disabled={!ready}
        onClick={() => client.send({
          cmd: "fixture.add", manufacturer, model, mode, universe, address: Math.max(0, address - 1), name,
        })}
      >
        adicionar
      </button>
    </div>
  );
}

/// Matriz visual de 512 canais por universo; sobreposição em vermelho.
function PatchMap({ fixtures }: { fixtures: AppState["fixtures"] }) {
  const universes = [...new Set(fixtures.map((fixture) => fixture.universe))].sort();
  if (universes.length === 0) return null;
  return (
    <>
      {universes.map((universe) => {
        const inside = fixtures.filter((fixture) => fixture.universe === universe);
        return (
          <div key={universe}>
            <h4>
              Universo {universe + 1} <span className="dim">{inside.length} fixtures</span>
            </h4>
            <div className="patch-grid">
              {Array.from({ length: 512 }, (_, channel) => {
                const owners = inside.filter(
                  (fixture) => channel >= fixture.address && channel < fixture.address + fixture.channels,
                );
                const classes = ["patch-cell"];
                if (owners.length > 0) classes.push("used");
                if (owners.length > 1) classes.push("overlap");
                const title = owners.length
                  ? owners
                      .map((owner) => `${owner.name} #${owner.id} · canal ${channel - owner.address}`)
                      .join(" + ")
                  : `canal ${channel}`;
                return <span key={channel} className={classes.join(" ")} title={title} />;
              })}
            </div>
          </div>
        );
      })}
    </>
  );
}

function PatchField({ value, placeholder, onCommit }: { value: string; placeholder?: string; onCommit: (value: string) => void }) {
  const [local, setLocal] = useState(value);
  useEffect(() => setLocal(value), [value]);
  return (
    <input
      className="patch-field"
      value={local}
      placeholder={placeholder}
      onChange={(event) => setLocal(event.target.value)}
      onBlur={() => local !== value && onCommit(local.trim())}
    />
  );
}
