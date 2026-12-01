//! Wizard do gerador de cue list com Matricks: grupos → look base →
//! Blocks/Wings/Groups/Interleave/Phase → preview → gerar. O engine resolve os
//! valores e devolve `matricks.preview`/`cue.generated`; a UI só apresenta.

import { useEffect, useMemo, useState, useSyncExternalStore } from "react";
import type {
  CueLook,
  EngineClient,
  MatricksDirection,
  MatricksInfo,
  SceneWizardCategory,
} from "../../protocol";
import type { AppStore } from "../../store";
import { Modal } from "../modals/Modal";
import { NumberField, Select } from "../../console/modals/fields";

type LookCategory = "Dimmer" | "Color" | "Move" | "Strobe";

const LOOK_CATEGORIES: {
  key: LookCategory;
  field: keyof CueLook;
  label: string;
  report: SceneWizardCategory;
}[] = [
  { key: "Dimmer", field: "dimmer", label: "Dimmer", report: "dimmer" },
  { key: "Color", field: "color", label: "Cor", report: "color" },
  { key: "Move", field: "position", label: "Posição", report: "move" },
  { key: "Strobe", field: "strobe", label: "Strobo", report: "strobe" },
];

const DIRECTIONS: [MatricksDirection, string][] = [
  ["forward", "Forward"],
  ["backward", "Backward"],
];

export function CueGeneratorModal({
  store,
  client,
  onClose,
}: {
  store: AppStore;
  client: EngineClient;
  onClose: () => void;
}) {
  const state = useSyncExternalStore(store.subscribe, store.getSnapshot);
  const report = state.sceneWizard;
  const [selectedGroups, setSelectedGroups] = useState<Set<number>>(new Set());
  const [look, setLook] = useState<CueLook>({ dimmer: "DIM 100%" });
  const [blocks, setBlocks] = useState(1);
  const [wings, setWings] = useState(0);
  const [groups, setGroups] = useState(0);
  const [interleave, setInterleave] = useState(false);
  const [phase, setPhase] = useState(0);
  const [direction, setDirection] = useState<MatricksDirection>("forward");
  const [steps, setSteps] = useState(8);
  const [fadeIn, setFadeIn] = useState(300);
  const [hold, setHold] = useState(1000);
  const [fadeOut, setFadeOut] = useState(300);
  const [bind, setBind] = useState(true);
  const [name, setName] = useState(() => uniqueCueName(state.functions.map((fn) => fn.name)));
  const [initialized, setInitialized] = useState(false);

  useEffect(() => {
    store.update((current) => ({ ...current, matricksPreview: null }));
    client.send({ cmd: "query.scene_wizard" });
  }, [client, store]);

  const suggested = report !== null && report.groups.length === 0 && report.suggested_groups.length > 0;
  const available = report
    ? report.groups.length > 0
      ? report.groups
      : report.suggested_groups
    : [];
  const createGroups = suggested;

  useEffect(() => {
    if (!report || initialized) return;
    setInitialized(true);
    setSelectedGroups(new Set(available.map((group) => group.id)));
  }, [report, initialized, available]);

  const selected = available.filter((group) => selectedGroups.has(group.id));
  const lookNames = useMemo(() => {
    const names: Record<LookCategory, string[]> = {
      Dimmer: [],
      Color: [],
      Move: [],
      Strobe: [],
    };
    for (const group of selected) {
      for (const entry of LOOK_CATEGORIES) {
        for (const wizardLook of group.looks) {
          if (wizardLook.category === entry.report && !names[entry.key].includes(wizardLook.name)) {
            names[entry.key].push(wizardLook.name);
          }
        }
      }
    }
    return names;
  }, [selected]);

  // Se o look padrão não existe (grupo sem dimmer), limpa a seleção. Antes de
  // os grupos/report chegarem, não mexe (senão o "DIM 100%" padrão some).
  useEffect(() => {
    if (selected.length === 0) return;
    if (look.dimmer && !lookNames.Dimmer.includes(look.dimmer)) {
      setLook((current) => ({ ...current, dimmer: undefined }));
    }
  }, [selected.length, lookNames.Dimmer, look.dimmer]);

  const fixtureIds = useMemo(() => {
    if (!createGroups) {
      const ids: number[] = [];
      for (const groupId of selectedGroups) {
        const group = state.groups.find((candidate) => candidate.id === groupId);
        if (!group) continue;
        for (const fixture of group.fixtures) {
          if (!ids.includes(fixture)) ids.push(fixture);
        }
      }
      return ids;
    }
    return [];
  }, [createGroups, selectedGroups, state.groups]);
  const previewCount = createGroups
    ? selected.reduce((total, group) => total + group.fixtures, 0)
    : fixtureIds.length;
  const previewFixtures = createGroups
    ? Array.from({ length: previewCount }, (_, index) => `Fixture ${index + 1}`)
    : fixtureIds.map(
        (id) =>
          state.fixtures.find((fixture) => fixture.id === id)?.name ?? `Fixture ${id + 1}`,
      );

  const matricks: MatricksInfo = {
    blocks,
    wings,
    groups,
    interleave,
    phase,
    direction,
    steps,
  };

  useEffect(() => {
    if (previewCount === 0) return;
    client.send({
      cmd: "console.preview_matricks",
      count: previewCount,
      matricks,
    });
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [
    previewCount,
    blocks,
    wings,
    groups,
    interleave,
    phase,
    direction,
    steps,
    client,
  ]);

  const setLookName = (field: keyof CueLook, value: string) =>
    setLook((current) => ({ ...current, [field]: value || undefined }));
  const hasLook = Boolean(look.dimmer || look.color || look.position || look.strobe);

  const generate = () => {
    const trimmed = name.trim();
    if (!trimmed || !(createGroups || selectedGroups.size > 0)) return;
    client.send({
      cmd: "console.generate_cue_list",
      name: trimmed,
      groups: createGroups ? [] : [...selectedGroups],
      look,
      matricks,
      fade_in: fadeIn,
      hold,
      fade_out: fadeOut,
      create_groups: createGroups,
      bind,
    });
    onClose();
  };

  const preview = state.matricksPreview ?? [];

  return (
    <Modal title="Gerar cue list com Matricks" width="w-[900px]" onClose={onClose}>
      {!report ? (
        <p className="text-[11px] text-dim">lendo os grupos e atributos do palco…</p>
      ) : (
        <div className="flex flex-col gap-4">
          <div className="grid grid-cols-2 gap-4">
            <section>
              <p className="text-[9px] tracking-[0.08em] text-muted uppercase">Grupos</p>
              <div className="mt-2 flex flex-wrap gap-2">
                {available.map((group) => (
                  <label
                    key={group.id}
                    className="flex cursor-pointer items-center gap-2 rounded border border-line bg-field px-2 py-1 text-[10px] text-ink-label"
                  >
                    <input
                      type="checkbox"
                      aria-label={`Grupo ${group.name}`}
                      checked={selectedGroups.has(group.id)}
                      disabled={createGroups}
                      onChange={() =>
                        setSelectedGroups((current) => {
                          const next = new Set(current);
                          if (next.has(group.id)) next.delete(group.id);
                          else next.add(group.id);
                          return next;
                        })
                      }
                      className="h-3.5 w-3.5 accent-edit"
                    />
                    {group.name}
                    <span className="font-mono text-[9px] text-dim">{group.fixtures}</span>
                  </label>
                ))}
              </div>
              {createGroups && (
                <p className="mt-2 text-[9px] text-dim">
                  sem grupos: serão criados os grupos sugeridos do palco.
                </p>
              )}
            </section>

            <section>
              <p className="text-[9px] tracking-[0.08em] text-muted uppercase">Look base</p>
              <div className="mt-2 grid grid-cols-2 gap-2">
                {LOOK_CATEGORIES.map((entry) => (
                  <Select
                    key={entry.key}
                    label={entry.label}
                    value={look[entry.field] ?? ""}
                    options={[
                      ["", "—"],
                      ...lookNames[entry.key].map((name) => [name, name] as [string, string]),
                    ]}
                    onChange={(value) => setLookName(entry.field, value)}
                  />
                ))}
              </div>
            </section>
          </div>

          <section>
            <p className="text-[9px] tracking-[0.08em] text-muted uppercase">Matricks</p>
            <div className="mt-2 grid grid-cols-[repeat(4,minmax(0,1fr))_auto] items-end gap-3">
              <NumberField label="Blocks" value={blocks} min={0} onCommit={setBlocks} />
              <NumberField label="Wings" value={wings} min={0} onCommit={setWings} />
              <NumberField label="Groups" value={groups} min={0} onCommit={setGroups} />
              <NumberField label="Phase" suffix="°" value={phase} min={0} max={360} onCommit={setPhase} />
              <label className="flex items-center gap-2 pb-1 text-[9px] tracking-[0.08em] text-dim uppercase">
                <input
                  type="checkbox"
                  aria-label="Interleave"
                  checked={interleave}
                  onChange={(event) => setInterleave(event.target.checked)}
                  className="h-3.5 w-3.5 accent-edit"
                />
                Interleave
              </label>
            </div>
            <div className="mt-2 flex items-end gap-3">
              <Select
                label="Direção"
                value={direction}
                options={DIRECTIONS}
                onChange={(value) => setDirection(value as MatricksDirection)}
              />
              <NumberField label="Passos" value={steps} min={1} max={64} onCommit={setSteps} />
              <span className="pb-1 text-[9px] text-dim">
                {previewCount} fixtures · {steps} passos
              </span>
            </div>
            <p className="mt-1 text-[9px] text-dim">
              Blocks = fixtures acesas por passo; Phase suaviza a borda da janela
              (0 = corte seco).
            </p>
          </section>

          <section>
            <p className="text-[9px] tracking-[0.08em] text-muted uppercase">Tempos e destino</p>
            <div className="mt-2 flex flex-wrap items-end gap-3">
              <NumberField label="FadeIn" suffix="ms" value={fadeIn} min={0} step={100} onCommit={setFadeIn} />
              <NumberField label="Hold" suffix="ms" value={hold} min={0} step={100} onCommit={setHold} />
              <NumberField label="FadeOut" suffix="ms" value={fadeOut} min={0} step={100} onCommit={setFadeOut} />
              <label className="flex min-w-[220px] flex-1 flex-col gap-1 text-[9px] tracking-[0.08em] text-dim uppercase">
                Nome
                <input
                  aria-label="Nome do cue list gerado"
                  value={name}
                  onChange={(event) => setName(event.target.value)}
                  className="h-7 rounded border border-line bg-field px-2 text-[11px] text-ink"
                />
              </label>
              <label className="flex items-center gap-2 pb-1 text-[9px] tracking-[0.08em] text-dim uppercase">
                <input
                  type="checkbox"
                  aria-label="Vincular à primeira célula livre"
                  checked={bind}
                  onChange={(event) => setBind(event.target.checked)}
                  className="h-3.5 w-3.5 accent-edit"
                />
                Vincular à célula livre
              </label>
            </div>
          </section>

          <section>
            <p className="text-[9px] tracking-[0.08em] text-muted uppercase">Preview</p>
            {preview.length === 0 || previewFixtures.length === 0 ? (
              <p className="mt-2 text-[10px] text-dim">ajuste os parâmetros para ver os passos.</p>
            ) : (
              <div className="mt-2 max-h-[210px] overflow-auto rounded border border-line">
                <div
                  className="grid gap-px bg-line p-px"
                  style={{
                    gridTemplateColumns: `120px repeat(${preview[0].length}, minmax(14px, 1fr))`,
                  }}
                >
                  <span className="bg-surface px-2 py-1 text-[8px] text-dim">FIXTURE</span>
                  {preview.map((_, step) => (
                    <span
                      key={step}
                      className="bg-surface px-1 py-1 text-center font-mono text-[8px] text-dim"
                    >
                      {step + 1}
                    </span>
                  ))}
                  {previewFixtures.map((fixture, fixtureIndex) => (
                    <PreviewRow
                      key={fixtureIndex}
                      name={fixture}
                      levels={preview.map((step) => step[fixtureIndex] ?? 0)}
                    />
                  ))}
                </div>
              </div>
            )}
          </section>

          <div className="flex items-center justify-between gap-2">
            <span className="text-[9px] text-dim">
              {!hasLook
                ? "escolha ao menos um look base"
                : selectedGroups.size > 0 || createGroups
                  ? selected.length > 0
                    ? "será criado/atualizado um cue list com uma cena por passo"
                    : "selecione ao menos um grupo"
                  : "selecione ao menos um grupo"}
            </span>
            <div className="flex gap-2">
              <button
                type="button"
                onClick={onClose}
                className="h-8 cursor-pointer rounded border border-line px-3 text-[9px] font-medium tracking-[0.08em] text-ink-label uppercase hover:border-hover"
              >
                Cancelar
              </button>
              <button
                type="button"
                onClick={generate}
                disabled={!name.trim() || !hasLook || !(createGroups || selectedGroups.size > 0)}
                className="h-8 cursor-pointer rounded bg-edit px-4 text-[9px] font-medium tracking-[0.08em] text-app uppercase disabled:cursor-not-allowed disabled:opacity-40"
              >
                Gerar cue list
              </button>
            </div>
          </div>
        </div>
      )}
    </Modal>
  );
}

function PreviewRow({ name, levels }: { name: string; levels: number[] }) {
  return (
    <>
      <span className="truncate bg-surface px-2 py-0.5 text-[9px] text-ink-label" title={name}>
        {name}
      </span>
      {levels.map((level, step) => (
        <span
          key={step}
          className="bg-surface"
          title={`${name} · passo ${step + 1} · ${Math.round((level / 255) * 100)}%`}
        >
          <span
            className="block h-full min-h-[14px]"
            style={{ backgroundColor: `rgba(0,229,160,${(level / 255) * 0.9})` }}
          />
        </span>
      ))}
    </>
  );
}

function uniqueCueName(existing: string[]): string {
  let name = "Cue Matricks";
  for (let index = 2; existing.includes(name); index += 1) {
    name = `Cue Matricks ${index}`;
  }
  return name;
}
