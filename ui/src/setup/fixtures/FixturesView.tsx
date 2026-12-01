//! SETUP › FIXTURES: criar/editar definições `.qxf` (o equivalente ao Fixture
//! Editor do QLC+). O host grava no diretório `--fixtures` com o mesmo formato
//! do fork (DOCTYPE, Creator, canais com preset/custom + capabilities, modos
//! com heads e Focus PanMax/TiltMax) e recarrega o catálogo + runtime.
//!
//! O editor edita o DTO (`fixture_def.state`); salvar vai por
//! `fixture_def.save`. Canais com preset gravam só Name/Default/Preset (o fork
//! sintetiza grupo/cor/capabilities); canais custom gravam Group/Colour/
//! Capability. O teste de canais escreve no Simple Desk no endereço da fixture
//! patchada (prioridade máxima) e solta tudo ao trocar de alvo ou sair.

import { useEffect, useRef, useState, useSyncExternalStore } from "react";
import type {
  EngineClient,
  FixtureChannelEdit,
  FixtureDefEdit,
  FixtureDefInfo,
  FixtureInfo,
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

type ShowOnlyEntry = {
  manufacturer: string;
  model: string;
  modes: { name: string; channels: number }[];
};

/// Rascunho de definição a partir de um tipo que está no show mas não tem
/// `.qxf` na pasta: preserva fabricante/modelo e os modos/contagem de canais;
/// os nomes/presets dos canais são placeholders para o usuário completar.
function draftFromShow(entry: ShowOnlyEntry): FixtureDefEdit {
  const count = Math.max(1, ...entry.modes.map((mode) => mode.channels));
  const channels: FixtureChannelEdit[] = Array.from({ length: count }, (_, index) => ({
    ...emptyChannel(`Canal ${index + 1}`),
    preset: null,
    group: "Nothing",
    colour: null,
    byte: 0,
    capabilities: [],
    channel_type: null,
    modifiers: [],
  }));
  const names = channels.map((channel) => channel.name);
  const modes = (entry.modes.length
    ? entry.modes
    : [{ name: "1ch", channels: 1 }]
  ).map((mode) => {
    const used = Math.max(1, Math.min(mode.channels, names.length));
    return {
      name: mode.name,
      channels: names.slice(0, used),
      heads: [Array.from({ length: used }, (_, index) => index)],
      pan_max: null,
      tilt_max: null,
    };
  });
  return {
    source: null,
    manufacturer: entry.manufacturer,
    model: entry.model,
    type_name: "Other",
    channels,
    modes,
  };
}

export function FixturesView({ store, client }: { store: AppStore; client: EngineClient }) {
  const state = useSyncExternalStore(store.subscribe, store.getSnapshot);
  const meta = state.fixtureDefMeta;
  const [draft, setDraft] = useState<FixtureDefEdit>(() => emptyDef());
  const [creating, setCreating] = useState(true);
  const [search, setSearch] = useState("");
  const [deleteArmed, setDeleteArmed] = useState(false);
  const [testFixture, setTestFixture] = useState<number | null>(null);
  const [testValues, setTestValues] = useState<Record<number, number>>({});

  useEffect(() => {
    if (!meta) client.send({ cmd: "query.fixture_def_meta" });
  }, [meta, client]);
  useEffect(() => {
    if (state.fixtureDefEdit && !creating) setDraft(state.fixtureDefEdit);
  }, [state.fixtureDefEdit, creating]);

  const folderDefs = state.fixtureDefs;
  const showFixtures = state.fixtures;
  const inShow = (manufacturer: string, model: string) =>
    showFixtures.some(
      (fixture) => fixture.manufacturer === manufacturer && fixture.model === model,
    );
  const folderKeys = new Set(
    folderDefs.map((def) => `${def.manufacturer}|${def.model}`),
  );
  const showOnlyMap = new Map<string, ShowOnlyEntry>();
  for (const fixture of showFixtures) {
    const key = `${fixture.manufacturer}|${fixture.model}`;
    if (folderKeys.has(key)) continue;
    let entry = showOnlyMap.get(key);
    if (!entry) {
      entry = {
        manufacturer: fixture.manufacturer,
        model: fixture.model,
        modes: [],
      };
      showOnlyMap.set(key, entry);
    }
    if (!entry.modes.some((mode) => mode.name === fixture.mode)) {
      entry.modes.push({ name: fixture.mode, channels: fixture.channels });
    }
  }
  const showOnly = [...showOnlyMap.values()].sort((a, b) =>
    `${a.manufacturer} ${a.model}`.localeCompare(`${b.manufacturer} ${b.model}`),
  );
  const matches = (manufacturer: string, model: string) =>
    !search.trim() ||
    `${manufacturer} ${model}`.toLowerCase().includes(search.trim().toLowerCase());
  const defs = folderDefs.filter((def) => matches(def.manufacturer, def.model));
  const showDefs = showOnly.filter((entry) => matches(entry.manufacturer, entry.model));
  // Prioridade: show sem definição, show com definição, restantes (a ordem
  // alfabética dentro de cada grupo vem do engine).
  const defsInShow = defs.filter((def) => inShow(def.manufacturer, def.model));
  const defsRest = defs.filter((def) => !inShow(def.manufacturer, def.model));
  const activeShowOnly =
    creating &&
    showOnly.some(
      (entry) =>
        entry.manufacturer === draft.manufacturer && entry.model === draft.model,
    );
  // Teste de canais: escreve no Simple Desk no endereço da fixture patchada.
  const testTarget =
    testFixture === null
      ? null
      : showFixtures.find((fixture) => fixture.id === testFixture) ?? null;
  const testMode = testTarget
    ? draft.modes.find((mode) => mode.name === testTarget.mode) ?? draft.modes[0]
    : undefined;
  const releaseTest = (fixture: FixtureInfo) => {
    for (let index = 0; index < fixture.channels; index += 1) {
      client.send({
        cmd: "simpledesk.reset",
        universe: fixture.universe,
        channel: fixture.address + index,
      });
    }
  };
  const chooseTestFixture = (id: number | null) => {
    if (testTarget) releaseTest(testTarget);
    setTestFixture(id);
    setTestValues({});
  };
  const releaseTestAll = () => {
    if (!testTarget) return;
    releaseTest(testTarget);
    setTestValues({});
  };
  const setTestChannel = (channel: number, value: number) => {
    if (!testTarget) return;
    client.send({
      cmd: "simpledesk.set_channel",
      universe: testTarget.universe,
      channel: testTarget.address + channel,
      value,
    });
    setTestValues((current) => ({ ...current, [channel]: value }));
  };
  const resetTestChannel = (channel: number) => {
    if (!testTarget) return;
    client.send({
      cmd: "simpledesk.reset",
      universe: testTarget.universe,
      channel: testTarget.address + channel,
    });
    setTestValues((current) => {
      const next = { ...current };
      delete next[channel];
      return next;
    });
  };
  // Sair do editor solta os canais testados (o Simple Desk tem prioridade).
  const testTargetRef = useRef(testTarget);
  testTargetRef.current = testTarget;
  useEffect(
    () => () => {
      if (testTargetRef.current) releaseTest(testTargetRef.current);
    },
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [client],
  );

  const open = (manufacturer: string, model: string) => {
    chooseTestFixture(
      showFixtures.find(
        (fixture) => fixture.manufacturer === manufacturer && fixture.model === model,
      )?.id ?? null,
    );
    setCreating(false);
    client.send({ cmd: "query.fixture_def", manufacturer, model });
  };
  const openShow = (entry: ShowOnlyEntry) => {
    chooseTestFixture(
      showFixtures.find(
        (fixture) =>
          fixture.manufacturer === entry.manufacturer && fixture.model === entry.model,
      )?.id ?? null,
    );
    setCreating(true);
    setDeleteArmed(false);
    setDraft(draftFromShow(entry));
  };
  const newDef = () => {
    chooseTestFixture(null);
    setCreating(true);
    setDraft(emptyDef());
  };
  const save = () => {
    releaseTestAll();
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
        <div className="flex flex-col gap-3">
          {defs.length === 0 && showDefs.length === 0 && (
            <p className="text-[10px] text-dim">
              {search.trim()
                ? "nenhuma definição encontrada"
                : "nenhuma definição na pasta nem no show"}
            </p>
          )}
          {showDefs.length > 0 && (
            <div className="flex flex-col gap-1">
              <span className="text-[8px] tracking-[0.1em] text-dim uppercase">
                No show · sem .qxf
              </span>
              {showDefs.map((entry) => (
                <button
                  key={`${entry.manufacturer}|${entry.model}`}
                  type="button"
                  aria-label={`Usar do show ${entry.manufacturer} ${entry.model}`}
                  title="Não há .qxf na pasta; clique para criar a definição a partir do show"
                  onClick={() => openShow(entry)}
                  className="flex flex-col rounded border border-edit/40 bg-control px-2 py-1 text-left hover:border-edit"
                >
                  <span className="flex items-center gap-1">
                    <span className="min-w-0 flex-1 truncate text-[10px] text-ink">
                      {entry.model}
                    </span>
                    <Badge>SHOW</Badge>
                  </span>
                  <span className="truncate text-[9px] text-dim">
                    {entry.manufacturer} ·{" "}
                    {entry.modes.map((mode) => `${mode.name} (${mode.channels}ch)`).join(", ")}
                  </span>
                </button>
              ))}
            </div>
          )}
          {defsInShow.length > 0 && (
            <div className="flex flex-col gap-1">
              <span className="text-[8px] tracking-[0.1em] text-dim uppercase">
                No show · carregadas
              </span>
              {defsInShow.map((def) => (
                <DefButton
                  key={`${def.manufacturer}|${def.model}`}
                  def={def}
                  onOpen={() => open(def.manufacturer, def.model)}
                />
              ))}
            </div>
          )}
          {defsRest.length > 0 && (
            <div className="flex flex-col gap-1">
              <span className="text-[8px] tracking-[0.1em] text-dim uppercase">
                Restantes
              </span>
              {defsRest.map((def) => (
                <DefButton
                  key={`${def.manufacturer}|${def.model}`}
                  def={def}
                  onOpen={() => open(def.manufacturer, def.model)}
                />
              ))}
            </div>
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
                    chooseTestFixture(null);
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

        {activeShowOnly && (
          <p className="mt-2 rounded border border-edit/40 bg-edit/10 px-2 py-1.5 text-[10px] text-ink-label">
            Definição usada no show, mas sem `.qxf` na pasta. Os canais estão como
            placeholders — use <b>Testar no show</b> para descobrir o que cada um faz,
            ajuste nomes/presets e clique em <b>Salvar .qxf</b> para criar o arquivo e
            carregar a definição.
          </p>
        )}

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
          <div className="mt-1 flex flex-wrap items-center gap-2 rounded border border-line bg-field px-2 py-1.5">
            <span className="text-[8px] tracking-[0.08em] text-dim uppercase">
              Testar no show
            </span>
            <select
              aria-label="Fixture para testar canais"
              value={testFixture ?? ""}
              onChange={(event) =>
                chooseTestFixture(event.target.value === "" ? null : Number(event.target.value))
              }
              className="h-6 min-w-0 flex-1 rounded border border-line bg-field px-1 text-[10px] text-ink"
            >
              <option value="">—</option>
              {showFixtures.map((fixture) => (
                <option key={fixture.id} value={fixture.id}>
                  {fixture.name} · U{fixture.universe + 1} A
                  {String(fixture.address + 1).padStart(3, "0")} · {fixture.mode}
                </option>
              ))}
            </select>
            {testTarget ? (
              <>
                <span className="font-mono text-[9px] text-dim">
                  {testTarget.channels}ch · {testMode?.name ?? testTarget.mode}
                </span>
                <button
                  type="button"
                  onClick={releaseTestAll}
                  className="h-6 cursor-pointer rounded border border-line px-2 text-[9px] text-ink-label uppercase hover:border-hover"
                >
                  Soltar todos
                </button>
              </>
            ) : (
              <span className="text-[9px] text-dim">
                {showFixtures.length > 0
                  ? "selecione a fixture patchada para testar os canais"
                  : "nenhuma fixture patchada no show"}
              </span>
            )}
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
                  {(() => {
                    const dmx = testMode?.channels.indexOf(channel.name) ?? -1;
                    if (
                      !testTarget ||
                      dmx < 0 ||
                      dmx >= testTarget.channels ||
                      testTarget.address + dmx >= 512
                    )
                      return null;
                    return (
                      <div className="mt-1 flex items-center gap-1.5 pl-1">
                        <span className="text-[8px] tracking-[0.08em] text-dim uppercase">
                          Teste
                        </span>
                        <span className="font-mono text-[8px] text-dim">
                          U{testTarget.universe + 1}{" "}
                          {String(testTarget.address + dmx + 1).padStart(3, "0")}
                        </span>
                        <input
                          type="range"
                          min={0}
                          max={255}
                          value={testValues[dmx] ?? 0}
                          aria-label={`Testar canal ${index}`}
                          onChange={(event) => setTestChannel(dmx, Number(event.target.value))}
                          className="h-1 min-w-0 flex-1 accent-edit"
                        />
                        <span className="w-7 text-right font-mono text-[9px] text-ink">
                          {testValues[dmx] ?? 0}
                        </span>
                        <button
                          type="button"
                          aria-label={`Soltar teste do canal ${index}`}
                          onClick={() => resetTestChannel(dmx)}
                          className="cursor-pointer text-[11px] text-dim hover:text-ink"
                        >
                          ⟲
                        </button>
                      </div>
                    );
                  })()}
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

function DefButton({ def, onOpen }: { def: FixtureDefInfo; onOpen: () => void }) {
  return (
    <button
      type="button"
      aria-label={`Editar ${def.manufacturer} ${def.model}`}
      onClick={onOpen}
      className="flex flex-col rounded border border-line bg-control px-2 py-1 text-left hover:border-hover"
    >
      <span className="min-w-0 truncate text-[10px] text-ink">{def.model}</span>
      <span className="truncate text-[9px] text-dim">
        {def.manufacturer} · {def.modes.length} modo
        {def.modes.length > 1 ? "s" : ""}
      </span>
    </button>
  );
}

function Badge({ children }: { children: React.ReactNode }) {
  return (
    <span className="shrink-0 rounded bg-track px-1 font-mono text-[7px] tracking-[0.08em] text-ink-label">
      {children}
    </span>
  );
}

function Field({ label, children }: { label: string; children: React.ReactNode }) {  return (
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
