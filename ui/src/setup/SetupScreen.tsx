//! SETUP · SIMPLES (referência quadro 04): Library, aparelhos patchados com
//! guia/DIP, régua do universo e resolução de conflito. O modo TÉCNICO e os
//! modais chegam na issue 09.

import { useMemo, useState, useSyncExternalStore } from "react";
import type { EngineClient } from "../protocol";
import { AppStore } from "../store";
import { overlaps, patchCards, resequence } from "../lib/patch";
import { Library } from "./Library";
import { SetupHeader, type SetupMode } from "./SetupHeader";
import { PatchArea } from "./patch/PatchArea";
import { UniverseRuler } from "./patch/UniverseRuler";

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
  const conflicts = useMemo(() => overlaps(cards), [cards]);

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

  return (
    <div className="flex h-full min-h-0 flex-col bg-app font-ui text-ink">
      <SetupHeader
        projectName={projectName(state.projectPath)}
        dirty={state.projectDirty}
        mode={mode}
        onMode={setMode}
        onBack={onBack}
      />

      {mode === "tecnico" ? (
        <div className="flex min-h-0 flex-1 items-center justify-center">
          <p className="rounded-lg border border-dashed border-track px-6 py-4 text-[11px] text-dim uppercase">
            tabela técnica chega na issue 09
          </p>
        </div>
      ) : (
        <div className="flex min-h-0 flex-1">
          <Library fixtures={state.fixtures} defs={state.fixtureDefs} />
          <div className="flex min-w-0 flex-1 flex-col">
            <PatchArea
              cards={cards}
              groups={state.groups}
              conflicts={conflicts}
              universes={state.universes}
              onResolve={resolve}
            />
            <UniverseRuler
              fixtures={displayFixtures}
              cards={cards}
              conflicts={conflicts}
              groups={state.groups}
              universes={state.universes}
            />
          </div>
        </div>
      )}
    </div>
  );
}

function projectName(path: string): string {
  const file = path.split(/[\\/]/).pop() ?? "";
  return file.replace(/\.qxw$/i, "") || "SEM PROJETO";
}