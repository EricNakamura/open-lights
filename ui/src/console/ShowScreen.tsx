//! SHOW · LIVE (referência quadro 01): pools à esquerda, workspace com a grade
//! de cenas e as bancadas, barra de status (drawer colapsado). O modo EDIT
//! (drawer do programmer) chega no S2.

import { useEffect, useState, useSyncExternalStore } from "react";
import type { EngineClient } from "../protocol";
import { AppStore } from "../store";
import { Bank } from "./bank/Bank";
import { useConsole } from "./ConsoleContext";
import { PlaybackGrid } from "./grid/PlaybackGrid";
import { Pools } from "./pools/Pools";
import { StatusBar } from "./StatusBar";

export function ShowScreen({ store, client }: { store: AppStore; client: EngineClient }) {
  const state = useSyncExternalStore(store.subscribe, store.getSnapshot);
  const { blind, storeArmed } = useConsole();
  const [selectedGroups, setSelectedGroups] = useState<Set<number>>(new Set());
  const [selectedPalettes, setSelectedPalettes] = useState<Set<number>>(new Set());

  // `fade_in` das cenas da grade (o `scene.state` fica cacheado no store).
  // Só quando a lista de funções muda: depender de `sceneStates` aqui faria
  // cada resposta re-disparar as queries ainda pendentes (herd O(n²)).
  useEffect(() => {
    for (const fn of state.functions) {
      if (fn.kind === "Scene" && !state.sceneStates[fn.id]) {
        client.send({ cmd: "query.scene", id: fn.id });
      }
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [state.functions, client]);

  const toggleGroup = (id: number) => {
    setSelectedGroups((current) => {
      const next = new Set(current);
      if (next.has(id)) {
        next.delete(id);
      } else {
        next.add(id);
      }
      return next;
    });
  };

  const togglePalette = (id: number) => {
    setSelectedPalettes((current) => {
      const next = new Set(current);
      if (next.has(id)) {
        next.delete(id);
      } else {
        next.add(id);
      }
      return next;
    });
  };

  return (
    <div className="flex h-full min-h-0">
      <Pools
        groups={state.groups}
        selectedGroups={selectedGroups}
        onToggleGroup={toggleGroup}
        palettes={state.palettes}
        selectedPalettes={selectedPalettes}
        onTogglePalette={togglePalette}
      />
      <section className="flex min-w-0 flex-1 flex-col">
        <div className="min-h-0 flex-1 overflow-y-auto">
          <PlaybackGrid
            functions={state.functions}
            running={state.running}
            sceneStates={state.sceneStates}
            storeArmed={storeArmed}
            client={client}
          />
        </div>
        <Bank widgets={state.widgets} sliders={state.sliders} client={client} />
        <StatusBar
          message={
            blind ? "BLIND ATIVO · NADA VAI PARA A SAÍDA DMX" : "NENHUM APARELHO SELECIONADO"
          }
          count={blind ? "SAÍDA CONGELADA" : "0 SELECIONADOS"}
          tone={blind ? "blind" : "normal"}
        />
      </section>
    </div>
  );
}