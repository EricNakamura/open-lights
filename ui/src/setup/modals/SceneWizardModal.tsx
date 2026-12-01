//! Wizard de cenas do SETUP (esforço gerador-cenas): passo 1 escolhe os
//! grupos do palco; passo 2 as categorias, os padrões de matriz e os efeitos
//! animados. O relatório vem do host (`query.scene_wizard`); a UI só apresenta
//! e envia a seleção — os valores são resolvidos no engine.

import { useEffect, useMemo, useRef, useState } from "react";
import type {
  EngineClient,
  SceneWizardCategory,
  SceneWizardGroupInfo,
  SceneWizardStateEvent,
} from "../../protocol";
import { Modal } from "./Modal";

const CATEGORIES: { key: SceneWizardCategory; label: string; page: string }[] = [
  { key: "dimmer", label: "Dimmer", page: "Dimmer" },
  { key: "color", label: "Cores", page: "Cores" },
  { key: "move", label: "Moves", page: "Moves" },
  { key: "strobe", label: "Strobo", page: "Strobo" },
  { key: "matrix", label: "Matrizes (padrões)", page: "Matrizes" },
];

export function SceneWizardModal({
  report,
  client,
  onClose,
}: {
  report: SceneWizardStateEvent | null;
  client: EngineClient;
  onClose: () => void;
}) {
  const [step, setStep] = useState<1 | 2>(1);
  const [selectedGroups, setSelectedGroups] = useState<Set<number>>(new Set());
  const [selectedCategories, setSelectedCategories] = useState<Set<SceneWizardCategory>>(
    new Set(),
  );
  const [selectedScripts, setSelectedScripts] = useState<Set<string>>(new Set());
  const [brighten, setBrighten] = useState(false);
  const [createGroups, setCreateGroups] = useState(false);
  const initialized = useRef(false);

  useEffect(() => {
    client.send({ cmd: "query.scene_wizard" });
  }, [client]);

  const suggested = report !== null && report.groups.length === 0 && report.suggested_groups.length > 0;
  const available: SceneWizardGroupInfo[] = report
    ? report.groups.length > 0
      ? report.groups
      : report.suggested_groups
    : [];

  useEffect(() => {
    if (!report || initialized.current) return;
    initialized.current = true;
    setCreateGroups(report.groups.length === 0 && report.suggested_groups.length > 0);
    const groups = report.groups.length > 0 ? report.groups : report.suggested_groups;
    setSelectedGroups(new Set(groups.filter((group) => group.looks.length > 0).map((group) => group.id)));
    const categories = new Set<SceneWizardCategory>();
    for (const group of groups) {
      for (const look of group.looks) categories.add(look.category);
    }
    setSelectedCategories(categories);
  }, [report]);

  const availableCounts = useMemo(() => {
    const counts: Record<SceneWizardCategory, number> = {
      dimmer: 0,
      color: 0,
      move: 0,
      strobe: 0,
      matrix: 0,
    };
    for (const group of available) {
      if (!selectedGroups.has(group.id)) continue;
      for (const look of group.looks) counts[look.category] += 1;
    }
    return counts;
  }, [available, selectedGroups]);

  const lookNames = useMemo(() => {
    const names: Record<SceneWizardCategory, string[]> = {
      dimmer: [],
      color: [],
      move: [],
      strobe: [],
      matrix: [],
    };
    for (const group of available) {
      if (!selectedGroups.has(group.id)) continue;
      for (const look of group.looks) {
        if (!names[look.category].includes(look.name)) names[look.category].push(look.name);
      }
    }
    return names;
  }, [available, selectedGroups]);

  const matrixGroups = available.filter(
    (group) => selectedGroups.has(group.id) && group.matrix,
  ).length;
  // O total conta só as categorias marcadas; a linha mostra o disponível (para
  // desmarcar e remarcar sem a categoria sumir).
  const staticScenes = [...selectedCategories].reduce(
    (total, category) => total + availableCounts[category],
    0,
  );
  const animatedScenes = matrixGroups * selectedScripts.size;
  const total = staticScenes + animatedScenes;
  const hasGroups = suggested ? createGroups : selectedGroups.size > 0;
  const canGenerate = hasGroups && total > 0;

  const toggleGroup = (id: number) => {
    setSelectedGroups((current) => {
      const next = new Set(current);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  };

  const toggleCategory = (category: SceneWizardCategory) => {
    setSelectedCategories((current) => {
      const next = new Set(current);
      if (next.has(category)) next.delete(category);
      else next.add(category);
      return next;
    });
  };

  const toggleScript = (script: string) => {
    setSelectedScripts((current) => {
      const next = new Set(current);
      if (next.has(script)) next.delete(script);
      else next.add(script);
      return next;
    });
  };

  const generate = () => {
    client.send({
      cmd: "console.generate_scenes",
      groups: createGroups ? [] : [...selectedGroups],
      categories: [...selectedCategories],
      matrix_scripts: [...selectedScripts],
      brighten,
      create_groups: createGroups,
    });
    onClose();
  };

  const footer =
    step === 1 ? (
      <>
        <button
          type="button"
          onClick={onClose}
          className="h-8 cursor-pointer rounded border border-line px-3 text-[9px] font-medium tracking-[0.08em] text-ink-label uppercase hover:border-hover"
        >
          Cancelar
        </button>
        <button
          type="button"
          disabled={available.length === 0}
          onClick={() => setStep(2)}
          className="h-8 cursor-pointer rounded bg-edit px-4 text-[9px] font-medium tracking-[0.08em] text-app uppercase disabled:cursor-not-allowed disabled:opacity-40"
        >
          Avançar →
        </button>
      </>
    ) : (
      <>
        <button
          type="button"
          onClick={() => setStep(1)}
          className="h-8 cursor-pointer rounded border border-line px-3 text-[9px] font-medium tracking-[0.08em] text-ink-label uppercase hover:border-hover"
        >
          ← Voltar
        </button>
        <button
          type="button"
          onClick={onClose}
          className="h-8 cursor-pointer rounded border border-line px-3 text-[9px] font-medium tracking-[0.08em] text-ink-label uppercase hover:border-hover"
        >
          Cancelar
        </button>
        <button
          type="button"
          disabled={!canGenerate}
          onClick={generate}
          className="h-8 cursor-pointer rounded bg-edit px-4 text-[9px] font-medium tracking-[0.08em] text-app uppercase disabled:cursor-not-allowed disabled:opacity-40"
        >
          Gerar {total} {total === 1 ? "cena" : "cenas"}
        </button>
      </>
    );

  return (
    <Modal title="Assistente de cenas" width="w-[760px]" onClose={onClose} footer={footer}>
      <div className="mb-3 flex items-center gap-3 text-[9px] tracking-[0.1em] uppercase">
        <span className={step === 1 ? "text-edit" : "text-dim"}>1 · Palco</span>
        <span aria-hidden className="text-track">—</span>
        <span className={step === 2 ? "text-edit" : "text-dim"}>2 · Cenas</span>
        <span className="ml-auto text-[9px] tracking-normal text-dim normal-case">
          páginas separadas por categoria
        </span>
      </div>

      {!report ? (
        <p className="py-8 text-center text-[11px] text-dim">lendo os atributos do palco…</p>
      ) : step === 1 ? (
        <StepGroups
          report={report}
          available={available}
          suggested={suggested}
          createGroups={createGroups}
          onCreateGroups={setCreateGroups}
          selectedGroups={selectedGroups}
          onToggleGroup={toggleGroup}
        />
      ) : (
        <StepScenes
          report={report}
          categoryCounts={availableCounts}
          lookNames={lookNames}
          selectedCategories={selectedCategories}
          onToggleCategory={toggleCategory}
          selectedScripts={selectedScripts}
          onToggleScript={toggleScript}
          matrixGroups={matrixGroups}
          brighten={brighten}
          onBrighten={setBrighten}
        />
      )}
    </Modal>
  );
}

function StepGroups({
  report,
  available,
  suggested,
  createGroups,
  onCreateGroups,
  selectedGroups,
  onToggleGroup,
}: {
  report: SceneWizardStateEvent;
  available: SceneWizardGroupInfo[];
  suggested: boolean;
  createGroups: boolean;
  onCreateGroups: (value: boolean) => void;
  selectedGroups: Set<number>;
  onToggleGroup: (id: number) => void;
}) {
  return (
    <div className="flex flex-col gap-3">
      <div className="flex flex-wrap items-center gap-x-3 gap-y-1 text-[10px] text-ink-label">
        <span>{report.fixtures} fixtures</span>
        <span className="text-track">·</span>
        <span>{report.groups.length} grupos</span>
        {report.without_def.length > 0 && (
          <>
            <span className="text-track">·</span>
            <span className="text-danger">{report.without_def.length} sem definição</span>
          </>
        )}
        {report.ungrouped.length > 0 && (
          <>
            <span className="text-track">·</span>
            <span className="text-danger">{report.ungrouped.length} fora de grupos</span>
          </>
        )}
      </div>

      {report.fixtures === 0 && (
        <p className="rounded-md border border-dashed border-track px-3 py-4 text-[10px] text-dim">
          Nenhuma fixture patchada. Patcheie o palco no SETUP para o wizard ler os atributos.
        </p>
      )}

      {report.without_def.length > 0 && (
        <p className="rounded-md border border-danger/50 bg-danger/10 px-3 py-2 text-[10px] text-danger">
          Sem definição: {report.without_def.join(", ")}. Importe o .QXF no SETUP; elas ficam
          fora das cenas.
        </p>
      )}
      {report.ungrouped.length > 0 && (
        <p className="rounded-md border border-line px-3 py-2 text-[10px] text-dim">
          Fora de grupos: {report.ungrouped.join(", ")}. Crie um grupo para incluí-las.
        </p>
      )}

      {suggested && (
        <label className="flex items-start gap-2 rounded-md border border-edit/60 bg-edit/10 px-3 py-2 text-[10px] text-ink-label">
          <input
            type="checkbox"
            checked={createGroups}
            onChange={(event) => onCreateGroups(event.target.checked)}
            className="mt-0.5 h-3.5 w-3.5 accent-edit"
          />
          <span>
            <span className="block text-[10px] font-medium tracking-[0.06em] text-edit uppercase">
              Criar grupos por região
            </span>
            Palco, Frente, Aéreo e Piso pela palavra-chave no nome das fixtures.
          </span>
        </label>
      )}

      <div className="grid grid-cols-2 gap-2">
        {available.map((group) => {
          const disabled = group.looks.length === 0 || suggested;
          const checked = suggested
            ? createGroups && group.looks.length > 0
            : selectedGroups.has(group.id);
          return (
            <label
              key={group.id}
              className={`flex items-start gap-2 rounded-md border px-3 py-2 text-[10px] ${
                disabled ? "border-line/60 text-dim" : "border-line text-ink-label"
              }`}
            >
              <input
                type="checkbox"
                checked={checked}
                disabled={disabled}
                onChange={() => onToggleGroup(group.id)}
                aria-label={`Grupo ${group.name}`}
                className="mt-0.5 h-3.5 w-3.5 accent-edit"
              />
              <span className="min-w-0">
                <span className="block truncate font-medium text-ink">{group.name}</span>
                <span className="block text-[9px] text-dim">
                  {group.fixtures} fixtures
                  {group.without_def.length > 0 && ` · ${group.without_def.length} sem def`}
                </span>
                <span className="mt-1 flex flex-wrap gap-1">
                  {capabilities(group).map((capability) => (
                    <span
                      key={capability}
                      className="rounded-sm bg-control px-1.5 py-0.5 text-[8px] tracking-[0.08em] text-ink-label uppercase"
                    >
                      {capability}
                    </span>
                  ))}
                  {group.matrix && (
                    <span className="rounded-sm bg-edit/20 px-1.5 py-0.5 text-[8px] tracking-[0.08em] text-edit uppercase">
                      Animada
                    </span>
                  )}
                  {group.looks.length === 0 && (
                    <span className="text-[8px] tracking-[0.08em] uppercase">sem atributos</span>
                  )}
                </span>
              </span>
            </label>
          );
        })}
      </div>
    </div>
  );
}

function StepScenes({
  report,
  categoryCounts,
  lookNames,
  selectedCategories,
  onToggleCategory,
  selectedScripts,
  onToggleScript,
  matrixGroups,
  brighten,
  onBrighten,
}: {
  report: SceneWizardStateEvent;
  categoryCounts: Record<SceneWizardCategory, number>;
  lookNames: Record<SceneWizardCategory, string[]>;
  selectedCategories: Set<SceneWizardCategory>;
  onToggleCategory: (category: SceneWizardCategory) => void;
  selectedScripts: Set<string>;
  onToggleScript: (script: string) => void;
  matrixGroups: number;
  brighten: boolean;
  onBrighten: (value: boolean) => void;
}) {
  return (
    <div className="flex flex-col gap-3">
      <div className="flex flex-col gap-2">
        {CATEGORIES.map((category) => {
          const count = categoryCounts[category.key];
          const names = lookNames[category.key];
          const disabled = count === 0;
          return (
            <label
              key={category.key}
              className={`flex items-start gap-2 rounded-md border px-3 py-2 text-[10px] ${
                disabled ? "border-line/60 text-dim" : "border-line text-ink-label"
              }`}
            >
              <input
                type="checkbox"
                checked={selectedCategories.has(category.key) && !disabled}
                disabled={disabled}
                onChange={() => onToggleCategory(category.key)}
                aria-label={category.label}
                className="mt-0.5 h-3.5 w-3.5 accent-edit"
              />
              <span className="min-w-0 flex-1">
                <span className="flex items-baseline justify-between gap-3">
                  <span className="font-medium text-ink">{category.label}</span>
                  <span className="shrink-0 font-mono text-[9px] text-dim">
                    {count} {count === 1 ? "cena" : "cenas"} · página {category.page}
                  </span>
                </span>
                {names.length > 0 && (
                  <span className="mt-0.5 block truncate text-[9px] text-dim">
                    {names.join(" · ")}
                  </span>
                )}
              </span>
            </label>
          );
        })}
      </div>

      <div className="rounded-md border border-line px-3 py-2">
        <div className="flex items-baseline justify-between gap-3">
          <span className="text-[10px] font-medium text-ink">Matrizes animadas</span>
          <span className="font-mono text-[9px] text-dim">
            {matrixGroups} {matrixGroups === 1 ? "grupo" : "grupos"} com geometria
          </span>
        </div>
        {matrixGroups === 0 ? (
          <p className="mt-1 text-[9px] text-dim">
            Nenhum grupo selecionado tem geometria e RGB para uma RGBMatrix.
          </p>
        ) : report.scripts.length === 0 ? (
          <p className="mt-1 text-[9px] text-dim">
            Nenhum script em --scripts (pasta RGBScripts do QLC+). Os padrões estáticos acima
            continuam disponíveis.
          </p>
        ) : (
          <div className="mt-2 grid max-h-[140px] grid-cols-2 gap-x-3 gap-y-1 overflow-y-auto">
            {report.scripts.map((script) => (
              <label key={script} className="flex items-center gap-2 text-[10px] text-ink-label">
                <input
                  type="checkbox"
                  checked={selectedScripts.has(script)}
                  onChange={() => onToggleScript(script)}
                  aria-label={`Efeito ${script}`}
                  className="h-3.5 w-3.5 accent-edit"
                />
                <span className="truncate">{script}</span>
              </label>
            ))}
          </div>
        )}
      </div>

      <label className="flex items-center gap-2 text-[10px] text-ink-label">
        <input
          type="checkbox"
          checked={brighten}
          onChange={(event) => onBrighten(event.target.checked)}
          className="h-3.5 w-3.5 accent-edit"
        />
        Acender o dimmer junto (100%) nas cenas de cor, strobo e padrões de matriz
      </label>
    </div>
  );
}

function capabilities(group: SceneWizardGroupInfo): string[] {
  const found = new Set(group.looks.map((look) => look.category));
  const labels: { key: SceneWizardCategory; label: string }[] = [
    { key: "dimmer", label: "Dim" },
    { key: "color", label: "Cor" },
    { key: "move", label: "Move" },
    { key: "strobe", label: "Str" },
    { key: "matrix", label: "Mat" },
  ];
  return labels.filter((item) => found.has(item.key)).map((item) => item.label);
}
