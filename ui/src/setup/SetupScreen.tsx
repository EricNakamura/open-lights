//! SETUP: SIMPLES (quadro 04) e TÉCNICO (quadro 05), com os modais do quadro
//! 06 (saídas, adicionar fixture e assistente de primeira abertura).

import { useEffect, useMemo, useState, useSyncExternalStore } from "react";
import type { EngineClient } from "../protocol";
import { AppStore } from "../store";
import { overlaps, patchCards, resequence } from "../lib/patch";
import { Library, type AddTarget } from "./Library";
import { SetupHeader, type SetupMode } from "./SetupHeader";
import { DeskView } from "./desk/DeskView";
import { FixturesView } from "./fixtures/FixturesView";
import { AddFixtureModal } from "./modals/AddFixtureModal";
import { FirstRunModal } from "./modals/FirstRunModal";
import { OutputsModal } from "./modals/OutputsModal";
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

  useEffect(() => {
    if (firstRunShownFor === state.projectPath || state.projectPath === "") return;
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

  const modalOpen = outputsOpen || addTarget !== null || firstRunOpen;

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
        onSave={() => client.send({ cmd: "engine.save_project" })}
        onOpen={() => setOpenProject(true)}
      />

      <div className="flex min-h-0 flex-1">
        {mode === "fixtures" ? (
          <FixturesView store={store} client={client} />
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
        <OpenProjectModal
          current={state.projectPath}
          client={client}
          onClose={() => setOpenProject(false)}
        />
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
      {firstRunOpen && <FirstRunModal client={client} onClose={() => setFirstRunOpen(false)} />}
    </div>
  );
}

function projectName(path: string): string {
  const file = path.split(/[\\/]/).pop() ?? "";
  return file.replace(/\.qxw$/i, "") || "SEM PROJETO";
}

/// Abrir projeto pelo caminho (o engine carrega do disco; o WebView não expõe
/// o caminho de um `<input type=file>`, então o campo é o caminho local).
function OpenProjectModal({
  current,
  client,
  onClose,
}: {
  current: string;
  client: EngineClient;
  onClose: () => void;
}) {
  const [path, setPath] = useState(current);
  return (
    <Modal title="Abrir projeto" width="w-[520px]" onClose={onClose}>
      <form
        onSubmit={(event) => {
          event.preventDefault();
          const trimmed = path.trim();
          if (!trimmed) return;
          client.send({ cmd: "engine.load_project", path: trimmed });
          onClose();
        }}
        className="flex flex-col gap-2"
      >
        <label className="flex flex-col gap-1 text-[9px] tracking-[0.08em] text-dim uppercase">
          Caminho do .qxw
          <input
            autoFocus
            aria-label="Caminho do projeto"
            value={path}
            onChange={(event) => setPath(event.target.value)}
            placeholder="/Users/…/Show.qxw"
            className="h-8 rounded border border-line bg-field px-2 font-mono text-[10px] text-ink"
          />
        </label>
        <div className="mt-2 flex justify-end gap-2">
          <button
            type="button"
            onClick={onClose}
            className="h-8 cursor-pointer rounded border border-line px-3 text-[9px] font-medium tracking-[0.08em] text-ink-label uppercase hover:border-hover"
          >
            Cancelar
          </button>
          <button
            type="submit"
            className="h-8 cursor-pointer rounded bg-edit px-4 text-[9px] font-medium tracking-[0.08em] text-app uppercase"
          >
            Abrir
          </button>
        </div>
      </form>
    </Modal>
  );
}
