//! Shell do console: TopBar + área de trabalho + dock direito. O contexto de
//! UI (LIVE/EDIT, STORE armado) mora aqui; blind/programmer vêm do engine.

import { useMemo, useState, useSyncExternalStore } from "react";
import type { EngineClient } from "../protocol";
import { AppStore } from "../store";
import { ConsoleContext, type ConsoleMode } from "./ConsoleContext";
import { SideDock } from "./SideDock";
import { TopBar } from "./TopBar";

export function Shell({
  store,
  client,
  onSetup,
  children,
}: {
  store: AppStore;
  client: EngineClient;
  onSetup: () => void;
  children: React.ReactNode;
}) {
  const state = useSyncExternalStore(store.subscribe, store.getSnapshot);
  const [mode, setMode] = useState<ConsoleMode>("live");
  const [storeArmed, setStoreArmed] = useState(false);
  const ui = useMemo(
    () => ({ mode, setMode, storeArmed, setStoreArmed }),
    [mode, storeArmed],
  );
  return (
    <ConsoleContext.Provider value={ui}>
      <div className="flex h-full flex-col bg-app font-ui text-ink">
        <TopBar state={state} client={client} onSetup={onSetup} />
        <div className="flex min-h-0 flex-1">
          <main className="min-h-0 min-w-0 flex-1">{children}</main>
          <SideDock
            client={client}
            blind={state.blind}
            blindProgrammer={state.programmer.blind}
            origin={state.programmer.origin}
            originName={
              state.functions.find((fn) => fn.id === state.programmer.origin)?.name
            }
          />
        </div>
      </div>
    </ConsoleContext.Provider>
  );
}