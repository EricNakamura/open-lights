//! SETUP › FIXTURES: criar/editar definições `.qxf` (o equivalente ao Fixture
//! Editor do QLC+). O host grava no diretório `--fixtures` com o mesmo formato
//! do fork (DOCTYPE, Creator, canais com preset/custom + capabilities, modos
//! com heads e Focus PanMax/TiltMax) e recarrega o catálogo + runtime.
//!
//! O editor edita o DTO (`fixture_def.state`); salvar vai por
//! `fixture_def.save`. Canais com preset gravam só Name/Default/Preset (o fork
//! sintetiza grupo/cor/capabilities); canais custom gravam Group/Colour/
//! Capability.

import { useEffect, useState, useSyncExternalStore } from "react";
import type {
  EngineClient,
  FixtureChannelEdit,
  FixtureDefEdit,
  FixtureModeEdit,
} from "../../protocol";
import type { AppStore } from "../../store";

function emptyChannel(name = "Dimmer"): FixtureChannelEdit {
  return {
    name,
    preset: "IntensityDimmer",
    default: null,
    group: null,
    colour: null,
    byte: null,
    capabilities: [],
    channel_type: null,
    modifiers: [],
  };
}

function emptyDef(): FixtureDefEdit {
  return {
    source: null,
    manufacturer: "",
    model: "",
    type_name: "Other",
    channels: [emptyChannel()],
    modes: [{ name: "1ch", channels: ["Dimmer"], heads: [[0]], pan_max: null, tilt_max: null }],
  };
}

export function FixturesView({ store, client }: { store: AppStore; client: EngineClient }) {
  const state = useSyncExternalStore(store.subscribe, store.getSnapshot);
  const meta = state.fixtureDefMeta;
  const [draft, setDraft] = useState<FixtureDefEdit>(() => emptyDef());
  const [creating, setCreating] = useState(true);
  const [search, setSearch] = useState("");
  const [deleteArmed, setDeleteArmed] = useState(false);

  useEffect(() => {
    if (!meta) client.send({ cmd: "query.fixture_def_meta" });
  }, [meta, client]);
  useEffect(() => {
    if (state.fixtureDefEdit && !creating) setDraft(state.fixtureDefEdit);
  }, [state.fixtureDefEdit, creating]);

  const defs = state.fixtureDefs.filter((def) => {
    const text = `${def.manufacturer} ${def.model}`.toLowerCase();
    return !search.trim() || text.includes(search.trim().toLowerCase());
  });
  const open = (manufacturer: string, model: string) => {
    setCreating(false);
    client.send({ cmd: "query.fixture_def", manufacturer, model });
  };
  const newDef = () => {
    setCreating(true);
    setDraft(emptyDef());
  };
  const save = () => {
    setCreating(false);
    client.send({ cmd: "fixture_def.save", def: draft });
  };

  const patchChannel = (index: number, patch: Partial<FixtureChannelEdit>) =>
    setDraft((current) => ({
      ...current,
      channels: current.channels.map((channel, i) =>
        i === index ? { ...channel, ...patch } : channel,
      ),
    }));
  const renameChannel = (index: number, name: string) =>
    setDraft((current) => {
      const old = current.channels[index].name;
      return {
        ...current,
        channels: current.channels.map((channel, i) =>
          i === index ? { ...channel, name } : channel,
        ),
        modes: current.modes.map((mode) => ({
          ...mode,
          channels: mode.channels.map((entry) => (entry === old ? name : entry)),
        })),
      };
    });
  const addChannel = () =>
    setDraft((current) => ({
      ...current,
      channels: [...current.channels, emptyChannel(`Canal ${current.channels.length + 1}`)],
    }));
  const removeChannel = (index: number) =>
    setDraft((current) => {
      const name = current.channels[index].name;
      return {
        ...current,
        channels: current.channels.filter((_, i) => i !== index),
        modes: current.modes.map((mode) => {
          const position = mode.channels.indexOf(name);
          return {
            ...mode,
            channels: mode.channels.filter((entry) => entry !== name),
            heads:
              position < 0
                ? mode.heads
                : mode.heads
                    .map((head) =>
                      head
                        .filter((i) => i !== position)
                        .map((i) => (i > position ? i - 1 : i)),
                    )
                    .filter((head) => head.length > 0),
          };
        }),
      };
    });

  const patchMode = (index: number, patch: Partial<FixtureModeEdit>) =>
    setDraft((current) => ({
      ...current,
      modes: current.modes.map((mode, i) => (i === index ? { ...mode, ...patch } : mode)),
    }));
  const addMode = () =>
    setDraft((current) => ({
      ...current,
      modes: [
        ...current.modes,
        {
          name: `Modo ${current.modes.length + 1}`,
          channels: current.channels.map((channel) => channel.name),
          heads: [current.channels.map((_, i) => i)],
          pan_max: null,
          tilt_max: null,
        },
      ],
    }));
  const removeMode = (index: number) =>
    setDraft((current) => ({ ...current, modes: current.modes.filter((_, i) => i !== index) }));
  const moveModeChannel = (modeIndex: number, channelIndex: number, direction: -1 | 1) =>
    setDraft((current) => {
      const mode = current.modes[modeIndex];
      const target = channelIndex + direction;
      if (target < 0 || target >= mode.channels.length) return current;
      const channels = [...mode.channels];
      [channels[channelIndex], channels[target]] = [channels[target], channels[channelIndex]];
      const heads = mode.heads.map((head) =>
        head.map((i) => (i === channelIndex ? target : i === target ? channelIndex : i)),
      );
      return {
        ...current,
        modes: current.modes.map((entry, i) =>
          i === modeIndex ? { ...entry, channels, heads } : entry,
        ),
      };
    });
  const removeModeChannel = (modeIndex: number, channelIndex: number) =>
    setDraft((current) => ({
      ...current,
      modes: current.modes.map((mode, i) =>
        i === modeIndex
          ? {
              ...mode,
              channels: mode.channels.filter((_, j) => j !== channelIndex),
              heads: mode.heads
                .map((head) =>
                  head
                    .filter((j) => j !== channelIndex)
                    .map((j) => (j > channelIndex ? j - 1 : j)),
                )
                .filter((head) => head.length > 0),
            }
          : mode,
      ),
    }));
  const addModeChannel = (modeIndex: number, name: string) =>
    setDraft((current) => ({
      ...current,
      modes: current.modes.map((mode, i) => {
        if (i !== modeIndex || mode.channels.includes(name)) return mode;
        const index = mode.channels.length;
        const heads = mode.heads.length === 0 ? [[index]] : mode.heads.map((head, h) => (h === 0 ? [...head, index] : head));
        return { ...mode, channels: [...mode.channels, name], heads };
      }),
    }));
  const toggleHeadChannel = (modeIndex: number, headIndex: number, channelIndex: number) =>
    setDraft((current) => ({
      ...current,
      modes: current.modes.map((mode, i) =>
        i === modeIndex
          ? {
              ...mode,
              heads: mode.heads.map((head, h) => {
                if (h !== headIndex) return head;
                return head.includes(channelIndex)
                  ? head.filter((j) => j !== channelIndex)
                  : [...head, channelIndex].sort((a, b) => a - b);
              }),
            }
          : mode,
      ),
    }));
  const addHead = (modeIndex: number) =>
    patchMode(modeIndex, {
      heads: [...(draft.modes[modeIndex]?.heads ?? []), []],
    });
  const removeHead = (modeIndex: number, headIndex: number) =>
    patchMode(modeIndex, {
      heads: draft.modes[modeIndex].heads.filter((_, h) => h !== headIndex),
    });

  return (
    <div className="flex min-h-0 flex-1">
      <aside className="flex w-[260px] shrink-0 flex-col gap-2 overflow-y-auto border-r border-line bg-surface p-3">
        <input
          type="search"
          aria-label="Buscar definição"
          placeholder="Buscar fabricante ou modelo…"
          value={search}
          onChange={(event) => setSearch(event.target.value)}
          className="h-7 rounded border border-line bg-field px-2 text-[10px] text-ink outline-none placeholder:text-dim"
        />
        <button
          type="button"
          onClick={newDef}
          className="h-7 cursor-pointer rounded border border-edit text-[9px] font-medium tracking-[0.08em] text-edit uppercase hover:bg-edit/10"
        >
          + Nova definição
        </button>
        <div className="flex flex-col gap-1">
          {defs.length === 0 ? (
            <p className="text-[10px] text-dim">nenhuma definição no diretório</p>
          ) : (
            defs.map((def) => (
              <button
                key={`${def.manufacturer}|${def.model}`}
                type="button"
                aria-label={`Editar ${def.manufacturer} ${def.model}`}
                onClick={() => open(def.manufacturer, def.model)}
                className="flex flex-col rounded border border-line bg-control px-2 py-1 text-left hover:border-hover"
              >
                <span className="truncate text-[10px] text-ink">{def.model}</span>
                <span className="truncate text-[9px] text-dim">
                  {def.manufacturer} · {def.modes.length} modo{def.modes.length > 1 ? "s" : ""}
                </span>
              </button>
            ))
          )}
        </div>
      </aside>

      <div className="flex min-h-0 flex-1 flex-col overflow-y-auto p-4">
        <div className="flex items-center gap-2">
          <span className="text-[10px] tracking-[0.1em] text-muted uppercase">FIXTURE</span>
          <span className="font-mono text-[9px] text-dim">
            {draft.source ?? "novo arquivo"}
            {meta?.fixturesDir ? ` · ${meta.fixturesDir}` : ""}
          </span>
          {draft.source &&
            (deleteArmed ? (
              <span className="ml-auto flex items-center gap-1">
                <button
                  type="button"
                  aria-label="Confirmar exclusão do .qxf"
                  onClick={() => {
                    client.send({
                      cmd: "fixture_def.delete",
                      manufacturer: draft.manufacturer,
                      model: draft.model,
                    });
                    setDeleteArmed(false);
                    setCreating(true);
                    setDraft(emptyDef());
                  }}
                  className="h-8 cursor-pointer rounded bg-danger px-3 text-[9px] font-medium tracking-[0.08em] text-app uppercase"
                >
                  Excluir mesmo
                </button>
                <button
                  type="button"
                  aria-label="Cancelar exclusão do .qxf"
                  onClick={() => setDeleteArmed(false)}
                  className="h-8 w-8 cursor-pointer rounded border border-line bg-control text-[10px] text-dim"
                >
                  ✕
                </button>
              </span>
            ) : (
              <button
                type="button"
                aria-label="Excluir .qxf"
                title="Apaga o arquivo (recusa se houver fixtures patchadas)"
                onClick={() => setDeleteArmed(true)}
                className="ml-auto h-8 cursor-pointer rounded border border-danger/60 px-3 text-[9px] font-medium tracking-[0.08em] text-danger uppercase hover:bg-danger/10"
              >
                Excluir .qxf
              </button>
            ))}
          <button
            type="button"
            onClick={save}
            className={`${draft.source ? "" : "ml-auto"} h-8 cursor-pointer rounded bg-edit px-4 text-[9px] font-medium tracking-[0.08em] text-app uppercase`}
          >
            Salvar .qxf
          </button>
        </div>

        <div className="mt-3 grid grid-cols-3 gap-x-3 gap-y-2">
          <Field label="Fabricante">
            <input
              aria-label="Fabricante"
              value={draft.manufacturer}
              onChange={(event) => setDraft({ ...draft, manufacturer: event.target.value })}
              className="h-7 w-full rounded border border-line bg-field px-2 text-[10px] text-ink"
            />
          </Field>
          <Field label="Modelo">
            <input
              aria-label="Modelo"
              value={draft.model}
              onChange={(event) => setDraft({ ...draft, model: event.target.value })}
              className="h-7 w-full rounded border border-line bg-field px-2 text-[10px] text-ink"
            />
          </Field>
          <Field label="Tipo">
            <select
              aria-label="Tipo"
              value={draft.type_name}
              onChange={(event) => setDraft({ ...draft, type_name: event.target.value })}
              className="h-7 w-full rounded border border-line bg-field px-1 text-[10px] text-ink"
            >
              {(meta?.types ?? ["Other"]).map((type) => (
                <option key={type} value={type}>
                  {type}
                </option>
              ))}
            </select>
          </Field>
        </div>

        <section className="mt-4">
          <div className="flex items-center gap-2">
            <span className="text-[10px] tracking-[0.1em] text-muted uppercase">
              CANAIS · {draft.channels.length}
            </span>
            <button
              type="button"
              onClick={addChannel}
              className="h-6 cursor-pointer rounded border border-line px-2 text-[9px] text-ink-label uppercase hover:border-hover"
            >
              + Canal
            </button>
          </div>
          <div className="mt-1 flex flex-col gap-1">
            {draft.channels.map((channel, index) => {
              const custom = !channel.preset;
              return (
                <div key={index} className="rounded border border-line bg-control/40 p-1.5">
                  <div className="flex items-center gap-1.5">
                    <input
                      aria-label={`Nome do canal ${index}`}
                      value={channel.name}
                      onChange={(event) => renameChannel(index, event.target.value)}
                      className="h-6 w-[180px] rounded border border-line bg-field px-1.5 text-[10px] text-ink"
                    />
                    <select
                      aria-label={`Preset do canal ${index}`}
                      value={channel.preset ?? ""}
                      onChange={(event) =>
                        patchChannel(index, {
                          preset: event.target.value || null,
                          ...(event.target.value
                            ? { group: null, colour: null, byte: null }
                            : { group: channel.group ?? "Nothing", byte: channel.byte ?? 0 }),
                        })
                      }
                      className="h-6 min-w-0 flex-1 rounded border border-line bg-field px-1 text-[10px] text-ink"
                    >
                      <option value="">— custom —</option>
                      {(meta?.presets ?? []).map((preset) => (
                        <option key={preset.name} value={preset.name}>
                          {preset.name}
                        </option>
                      ))}
                    </select>
                    <input
                      aria-label={`Default do canal ${index}`}
                      type="number"
                      min={0}
                      max={255}
                      value={channel.default ?? ""}
                      onChange={(event) =>
                        patchChannel(index, {
                          default:
                            event.target.value === "" ? null : Number(event.target.value),
                        })
                      }
                      placeholder="0"
                      className="h-6 w-[52px] rounded border border-line bg-field px-1 text-center font-mono text-[10px] text-ink"
                    />
                    <button
                      type="button"
                      aria-label={`Remover canal ${index}`}
                      onClick={() => removeChannel(index)}
                      className="h-6 w-6 cursor-pointer rounded border border-danger/50 text-[9px] text-danger hover:bg-danger/10"
                    >
                      ✕
                    </button>
                  </div>
                  <div className="mt-1 flex items-center gap-1.5 pl-1">
                    <span className="text-[8px] tracking-[0.08em] text-dim uppercase">
                      Modificadores
                    </span>
                    {(["Invert", "Swap", "Curve"] as const).map((modifier) => {
                      const active = channel.modifiers.includes(modifier);
                      return (
                        <button
                          key={modifier}
                          type="button"
                          aria-pressed={active}
                          aria-label={`${modifier} do canal ${index}`}
                          onClick={() =>
                            patchChannel(index, {
                              modifiers: active
                                ? channel.modifiers.filter((entry) => entry !== modifier)
                                : [...channel.modifiers, modifier],
                            })
                          }
                          className={`h-5 cursor-pointer rounded border px-1.5 text-[8px] uppercase ${
                            active
                              ? "border-edit bg-edit/20 text-edit"
                              : "border-line text-dim hover:text-muted"
                          }`}
                        >
                          {modifier === "Invert" ? "INV" : modifier}
                        </button>
                      );
                    })}
                  </div>
                  {custom && (
                    <div className="mt-1 flex flex-wrap items-center gap-1.5 pl-1">
                      <select
                        aria-label={`Grupo do canal ${index}`}
                        value={channel.group ?? "Nothing"}
                        onChange={(event) => patchChannel(index, { group: event.target.value })}
                        className="h-6 rounded border border-line bg-field px-1 text-[9px] text-ink"
                      >
                        {(meta?.groups ?? ["Nothing"]).map((group) => (
                          <option key={group} value={group}>
                            {group}
                          </option>
                        ))}
                      </select>
                      <select
                        aria-label={`Cor do canal ${index}`}
                        value={channel.colour ?? ""}
                        onChange={(event) =>
                          patchChannel(index, { colour: event.target.value || null })
                        }
                        className="h-6 rounded border border-line bg-field px-1 text-[9px] text-ink"
                      >
                        <option value="">sem cor</option>
                        {(meta?.colours ?? []).map((colour) => (
                          <option key={colour} value={colour}>
                            {colour}
                          </option>
                        ))}
                      </select>
                      <select
                        aria-label={`Byte do canal ${index}`}
                        value={String(channel.byte ?? 0)}
                        onChange={(event) =>
                          patchChannel(index, { byte: Number(event.target.value) })
                        }
                        className="h-6 rounded border border-line bg-field px-1 text-[9px] text-ink"
                      >
                        <option value="0">MSB</option>
                        <option value="1">LSB</option>
                      </select>
                      <button
                        type="button"
                        onClick={() =>
                          patchChannel(index, {
                            capabilities: [
                              ...channel.capabilities,
                              { name: "", preset: null, min: 0, max: 255 },
                            ],
                          })
                        }
                        className="h-6 cursor-pointer rounded border border-line px-2 text-[9px] text-ink-label uppercase hover:border-hover"
                      >
                        + Capability
                      </button>
                      {channel.capabilities.map((capability, capIndex) => (
                        <div key={capIndex} className="flex w-full items-center gap-1.5">
                          <span className="w-10 text-right font-mono text-[8px] text-dim">
                            cap {capIndex + 1}
                          </span>
                          <input
                            aria-label={`Nome da capability ${index}-${capIndex}`}
                            value={capability.name}
                            onChange={(event) =>
                              patchChannel(index, {
                                capabilities: channel.capabilities.map((entry, c) =>
                                  c === capIndex ? { ...entry, name: event.target.value } : entry,
                                ),
                              })
                            }
                            placeholder="nome"
                            className="h-6 w-[140px] rounded border border-line bg-field px-1.5 text-[9px] text-ink"
                          />
                          <select
                            aria-label={`Preset da capability ${index}-${capIndex}`}
                            value={capability.preset ?? ""}
                            onChange={(event) =>
                              patchChannel(index, {
                                capabilities: channel.capabilities.map((entry, c) =>
                                  c === capIndex
                                    ? { ...entry, preset: event.target.value || null }
                                    : entry,
                                ),
                              })
                            }
                            className="h-6 min-w-0 flex-1 rounded border border-line bg-field px-1 text-[9px] text-ink"
                          >
                            <option value="">—</option>
                            {(meta?.capabilityPresets ?? []).map((preset) => (
                              <option key={preset} value={preset}>
                                {preset}
                              </option>
                            ))}
                          </select>
                          <input
                            aria-label={`Min da capability ${index}-${capIndex}`}
                            type="number"
                            min={0}
                            max={255}
                            value={capability.min}
                            onChange={(event) =>
                              patchChannel(index, {
                                capabilities: channel.capabilities.map((entry, c) =>
                                  c === capIndex
                                    ? { ...entry, min: Number(event.target.value) }
                                    : entry,
                                ),
                              })
                            }
                            className="h-6 w-[46px] rounded border border-line bg-field px-1 text-center font-mono text-[9px] text-ink"
                          />
                          <input
                            aria-label={`Max da capability ${index}-${capIndex}`}
                            type="number"
                            min={0}
                            max={255}
                            value={capability.max}
                            onChange={(event) =>
                              patchChannel(index, {
                                capabilities: channel.capabilities.map((entry, c) =>
                                  c === capIndex
                                    ? { ...entry, max: Number(event.target.value) }
                                    : entry,
                                ),
                              })
                            }
                            className="h-6 w-[46px] rounded border border-line bg-field px-1 text-center font-mono text-[9px] text-ink"
                          />
                          <button
                            type="button"
                            aria-label="Remover capability"
                            onClick={() =>
                              patchChannel(index, {
                                capabilities: channel.capabilities.filter((_, c) => c !== capIndex),
                              })
                            }
                            className="h-6 w-6 cursor-pointer rounded border border-danger/50 text-[9px] text-danger"
                          >
                            ✕
                          </button>
                        </div>
                      ))}
                    </div>
                  )}
                </div>
              );
            })}
          </div>
        </section>

        <section className="mt-4">
          <div className="flex items-center gap-2">
            <span className="text-[10px] tracking-[0.1em] text-muted uppercase">
              MODOS · {draft.modes.length}
            </span>
            <button
              type="button"
              onClick={addMode}
              className="h-6 cursor-pointer rounded border border-line px-2 text-[9px] text-ink-label uppercase hover:border-hover"
            >
              + Modo
            </button>
          </div>
          <div className="mt-1 flex flex-col gap-2">
            {draft.modes.map((mode, modeIndex) => (
              <div key={modeIndex} className="rounded border border-line bg-control/40 p-2">
                <div className="flex items-center gap-2">
                  <input
                    aria-label={`Nome do modo ${modeIndex}`}
                    value={mode.name}
                    onChange={(event) => patchMode(modeIndex, { name: event.target.value })}
                    className="h-6 w-[160px] rounded border border-line bg-field px-1.5 text-[10px] text-ink"
                  />
                  <NullableNumber
                    label={`PanMax do modo ${modeIndex}`}
                    value={mode.pan_max}
                    onChange={(value) => patchMode(modeIndex, { pan_max: value })}
                  />
                  <NullableNumber
                    label={`TiltMax do modo ${modeIndex}`}
                    value={mode.tilt_max}
                    onChange={(value) => patchMode(modeIndex, { tilt_max: value })}
                  />
                  <button
                    type="button"
                    aria-label={`Remover modo ${modeIndex}`}
                    onClick={() => removeMode(modeIndex)}
                    className="ml-auto h-6 cursor-pointer rounded border border-danger/50 px-2 text-[9px] text-danger uppercase"
                  >
                    Remover
                  </button>
                </div>

                <div className="mt-1.5 flex flex-wrap items-center gap-1">
                  {mode.channels.map((name, channelIndex) => (
                    <span
                      key={`${name}-${channelIndex}`}
                      className="flex items-center gap-1 rounded border border-line bg-field px-1.5 py-0.5 text-[9px] text-ink-label"
                    >
                      <span className="font-mono text-[8px] text-dim">{channelIndex}</span>
                      {name}
                      <button
                        type="button"
                        aria-label={`Mover ${name} para cima`}
                        onClick={() => moveModeChannel(modeIndex, channelIndex, -1)}
                        className="cursor-pointer text-dim hover:text-ink"
                      >
                        ↑
                      </button>
                      <button
                        type="button"
                        aria-label={`Mover ${name} para baixo`}
                        onClick={() => moveModeChannel(modeIndex, channelIndex, 1)}
                        className="cursor-pointer text-dim hover:text-ink"
                      >
                        ↓
                      </button>
                      <button
                        type="button"
                        aria-label={`Tirar ${name} do modo`}
                        onClick={() => removeModeChannel(modeIndex, channelIndex)}
                        className="cursor-pointer text-danger"
                      >
                        ✕
                      </button>
                    </span>
                  ))}
                  <select
                    aria-label={`Adicionar canal ao modo ${modeIndex}`}
                    value=""
                    onChange={(event) => addModeChannel(modeIndex, event.target.value)}
                    className="h-6 rounded border border-line bg-field px-1 text-[9px] text-ink"
                  >
                    <option value="">+ canal…</option>
                    {draft.channels
                      .map((channel) => channel.name)
                      .filter((name) => !mode.channels.includes(name))
                      .map((name) => (
                        <option key={name} value={name}>
                          {name}
                        </option>
                      ))}
                  </select>
                </div>

                <div className="mt-1.5 flex flex-col gap-1">
                  {mode.heads.map((head, headIndex) => (
                    <div key={headIndex} className="flex flex-wrap items-center gap-1">
                      <span className="w-12 text-[9px] text-dim uppercase">Head {headIndex + 1}</span>
                      {mode.channels.map((name, channelIndex) => (
                        <button
                          key={channelIndex}
                          type="button"
                          aria-pressed={head.includes(channelIndex)}
                          onClick={() => toggleHeadChannel(modeIndex, headIndex, channelIndex)}
                          className={`h-5 cursor-pointer rounded border px-1.5 text-[8px] ${
                            head.includes(channelIndex)
                              ? "border-edit bg-edit/20 text-edit"
                              : "border-line text-dim hover:text-muted"
                          }`}
                        >
                          {name}
                        </button>
                      ))}
                      <button
                        type="button"
                        aria-label={`Remover head ${headIndex + 1}`}
                        onClick={() => removeHead(modeIndex, headIndex)}
                        className="h-5 w-5 cursor-pointer rounded border border-danger/50 text-[8px] text-danger"
                      >
                        ✕
                      </button>
                    </div>
                  ))}
                  <button
                    type="button"
                    onClick={() => addHead(modeIndex)}
                    className="h-5 w-fit cursor-pointer rounded border border-line px-2 text-[8px] text-ink-label uppercase hover:border-hover"
                  >
                    + Head
                  </button>
                </div>
              </div>
            ))}
          </div>
        </section>
      </div>
    </div>
  );
}

function Field({ label, children }: { label: string; children: React.ReactNode }) {
  return (
    <label className="flex flex-col gap-1 text-[9px] tracking-[0.08em] text-dim uppercase">
      {label}
      {children}
    </label>
  );
}

function NullableNumber({
  label,
  value,
  onChange,
}: {
  label: string;
  value: number | null;
  onChange: (value: number | null) => void;
}) {
  return (
    <label className="flex items-center gap-1 text-[9px] text-dim">
      <span className="uppercase">{label.split(" ")[0]}</span>
      <input
        aria-label={label}
        type="number"
        min={0}
        value={value ?? ""}
        onChange={(event) =>
          onChange(event.target.value === "" ? null : Number(event.target.value))
        }
        placeholder="—"
        className="h-6 w-[64px] rounded border border-line bg-field px-1 text-center font-mono text-[10px] text-ink"
      />
    </label>
  );
}
