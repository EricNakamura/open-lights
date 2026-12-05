//! SETUP: SIMPLES (quadro 04) e TÉCNICO (quadro 05), com os modais do quadro
//! 06 (saídas, adicionar fixture), o assistente de primeira abertura e o
//! wizard de cenas.

import { useEffect, useMemo, useRef, useState, useSyncExternalStore } from "react";
import type { EngineClient } from "../protocol";
import { AppStore } from "../store";
import { overlaps, patchCards, resequence } from "../lib/patch";
import {
  NEW_SHOW_FILE,
  openProject as openProjectFile,
  saveProject as saveProjectFile,
} from "../projectFiles";
import { Library, type AddTarget } from "./Library";
import { SetupHeader, type SetupMode } from "./SetupHeader";
import { DeskView } from "./desk/DeskView";
import { FixturesView } from "./fixtures/FixturesView";
import { FunctionsView } from "./functions/FunctionsView";
import { AddFixtureModal } from "./modals/AddFixtureModal";
import { FirstRunModal } from "./modals/FirstRunModal";
import { OutputsModal } from "./modals/OutputsModal";
import { ProjectPathModal } from "./modals/ProjectPathModal";
import { SceneWizardModal } from "./modals/SceneWizardModal";
import { Modal } from "./modals/Modal";
import { PatchArea } from "./patch/PatchArea";
import { UniverseRuler } from "./patch/UniverseRuler";
import { TechView } from "./tech/TechView";

/// O assistente abre uma vez por projeto, mesmo que o SETUP seja remontado;
/// trocar de projeto na mesma sessão abre de novo (item 8, issue 42).
let firstRunShownFor: string | null = null;

/// Só para testes: reabre a possibilidade do assistente na sessão.
export function resetFirstRun() {
  firstRunShownFor = null;
}

export function SetupScreen({
  store,
  client,
  onBack,
}: {
  store: AppStore;
  client: EngineClient;
  onBack: () => void;
}) {
  const state = useSyncExternalStore(store.subscribe, store.getSnapshot);
  const [mode, setMode] = useState<SetupMode>("simples");
  const [outputsOpen, setOutputsOpen] = useState(false);
  const [addTarget, setAddTarget] = useState<AddTarget | null>(null);
  const [firstRunOpen, setFirstRunOpen] = useState(false);
  const [openProject, setOpenProject] = useState(false);
  const [saveAsOpen, setSaveAsOpen] = useState(false);
  const [newConfirmOpen, setNewConfirmOpen] = useState(false);
  const [sceneWizardOpen, setSceneWizardOpen] = useState(false);

  // O engine guarda universo/endereço 0-based; a tela usa 1-based (A001).
  const displayFixtures = useMemo(
    () =>
      state.fixtures.map((fixture) => ({
        ...fixture,
        universe: fixture.universe + 1,
        address: fixture.address + 1,
      })),
    [state.fixtures],
  );
  const cards = useMemo(() => patchCards(displayFixtures), [displayFixtures]);
  const conflicts = useMemo(() => overlaps(cards, displayFixtures), [cards, displayFixtures]);

  // Sair do SETUP solta o Locate (issue 03): é override de teste e vence as
  // cenas no SHOW. O ref evita mandar o estado do render de montagem.
  const locateRef = useRef(state.locate);
  locateRef.current = state.locate;
  useEffect(
    () => () => {
      if (locateRef.current.length === 0) return;
      client.send({ cmd: "fixture.locate", fixtures: locateRef.current, on: false });
    },
    [client],
  );

  useEffect(() => {
    if (firstRunShownFor === state.projectPath) return;
    // "Seu palco está pronto!" (quadro 06/issue 14): palco patchado e console
    // ainda vazio — o assistente propõe gerar ou começar limpo.
    if (state.fixtures.length === 0 || state.functions.length > 0) return;
    firstRunShownFor = state.projectPath;
    setFirstRunOpen(true);
  }, [state.fixtures.length, state.functions.length, state.projectPath]);

  const resolve = () => {
    for (const placement of resequence(cards)) {
      client.send({
        cmd: "fixture.set_patch",
        id: placement.id,
        universe: placement.universe - 1,
        address: placement.address - 1,
      });
    }
    client.send({ cmd: "query.fixtures" });
  };

  const openSceneWizard = () => {
    // Relatório velho não vale: o modal espera o `scene_wizard.state` fresco.
    store.update((current) => ({ ...current, sceneWizard: null }));
    setSceneWizardOpen(true);
  };

  const newShow = () => {
    if (state.projectDirty) {
      setNewConfirmOpen(true);
      return;
    }
    client.send({ cmd: "engine.new_project" });
  };

  const modalOpen =
    outputsOpen || addTarget !== null || firstRunOpen || sceneWizardOpen;

  return (
    <div className="flex h-full min-h-0 flex-col bg-app font-ui text-ink">
      <SetupHeader
        projectName={projectName(state.projectPath)}
        dirty={state.projectDirty}
        mode={mode}
        online={Object.values(state.outputStates).some((output) => output.transmitting)}
        connected={state.status === "open"}
        onMode={setMode}
        onBack={onBack}
        onOutputs={() => setOutputsOpen(true)}
        onSave={() => void saveProjectFile(client, state.projectPath, () => setSaveAsOpen(true))}
        onOpen={() => void openProjectFile(client, state.projectPath, () => setOpenProject(true))}
        onNew={newShow}
        onScenes={openSceneWizard}
        onBootstrap={() => client.send({ cmd: "console.bootstrap" })}
      />

      <div className="flex min-h-0 flex-1">
        {mode === "fixtures" ? (
          <FixturesView store={store} client={client} />
        ) : mode === "funcoes" ? (
          <FunctionsView store={store} client={client} />
        ) : (
          <>
        <Library fixtures={state.fixtures} defs={state.fixtureDefs} client={client} onAdd={setAddTarget} />
        <div className="flex min-w-0 flex-1 flex-col">
          {mode === "tecnico" ? (
            <TechView
              fixtures={displayFixtures}
              defs={state.fixtureDefs}
              conflicts={conflicts}
              client={client}
              onResolve={resolve}
              escEnabled={!modalOpen}
              locate={state.locate}
              patch={state.patch}
            />
          ) : mode === "desk" ? (
            <DeskView client={client} state={state} />
          ) : (
            <PatchArea
              cards={cards}
              groups={state.groups}
              defs={state.fixtureDefs}
              conflicts={conflicts}
              universes={state.universes}
              onResolve={resolve}
              locate={state.locate}
              client={client}
            />
          )}
          {mode !== "desk" && (
            <UniverseRuler
              fixtures={displayFixtures}
              cards={cards}
              conflicts={conflicts}
              groups={state.groups}
              universes={state.universes}
              patch={state.patch}
              client={client}
            />
          )}
        </div>
          </>
        )}
      </div>

      {openProject && (
        <ProjectPathModal
          title="Abrir projeto"
          inputLabel="Caminho do projeto"
          submitLabel="Abrir"
          initial={state.projectPath}
          onSubmit={(path) => client.send({ cmd: "engine.load_project", path })}
          onClose={() => setOpenProject(false)}
        />
      )}

      {saveAsOpen && (
        <ProjectPathModal
          title="Salvar show"
          inputLabel="Caminho do arquivo"
          submitLabel="Salvar"
          initial={NEW_SHOW_FILE}
          onSubmit={(path) => client.send({ cmd: "engine.save_project", path })}
          onClose={() => setSaveAsOpen(false)}
        />
      )}

      {newConfirmOpen && (
        <Modal
          title="Novo show"
          width="w-[420px]"
          onClose={() => setNewConfirmOpen(false)}
        >
          <p className="text-[11px] text-ink-label">
            As alterações não salvas do show atual serão perdidas.
          </p>
          <div className="mt-4 flex justify-end gap-2">
            <button
              type="button"
              onClick={() => setNewConfirmOpen(false)}
              className="h-8 cursor-pointer rounded border border-line px-3 text-[9px] font-medium tracking-[0.08em] text-ink-label uppercase hover:border-hover"
            >
              Cancelar
            </button>
            <button
              type="button"
              onClick={() => {
                setNewConfirmOpen(false);
                client.send({ cmd: "engine.new_project" });
              }}
              className="h-8 cursor-pointer rounded bg-edit px-4 text-[9px] font-medium tracking-[0.08em] text-app uppercase"
            >
              Criar show
            </button>
          </div>
        </Modal>
      )}

      {outputsOpen && (
        <OutputsModal
          patch={state.patch}
          outputs={state.outputStates}
          client={client}
          onClose={() => setOutputsOpen(false)}
        />
      )}
      {addTarget && (
        <AddFixtureModal
          choice={addTarget}
          fixtures={displayFixtures}
          groups={state.groups}
          universes={state.universes}
          patch={state.patch}
          client={client}
          onClose={() => setAddTarget(null)}
        />
      )}
      {firstRunOpen && (
        <FirstRunModal
          onOpenWizard={() => {
            setFirstRunOpen(false);
            openSceneWizard();
          }}
          onClose={() => setFirstRunOpen(false)}
        />
      )}

      {sceneWizardOpen && (
        <SceneWizardModal
          report={state.sceneWizard}
          client={client}
          onClose={() => setSceneWizardOpen(false)}
        />
      )}
    </div>
  );
}

function projectName(path: string): string {
  const file = path.split(/[\\/]/).pop() ?? "";
  return file.replace(/\.qxw$/i, "") || "Novo show";
}
