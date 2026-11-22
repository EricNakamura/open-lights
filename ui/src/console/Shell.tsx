//! Shell do console: TopBar + área de trabalho + dock direito. O contexto de
//! UI (LIVE/EDIT, blind, STORE armado) mora aqui.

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
  onLegacy,
  children,
}: {
  store: AppStore;
  client: EngineClient;
  onSetup: () => void;
  onLegacy: () => void;
  children: React.ReactNode;
}) {
  const state = useSyncExternalStore(store.subscribe, store.getSnapshot);
  const [mode, setMode] = useState<ConsoleMode>("live");
  const [blind, setBlind] = useState(false);
  const [storeArmed, setStoreArmed] = useState(false);
  const ui = useMemo(
    () => ({ mode, setMode, blind, setBlind, storeArmed, setStoreArmed }),
    [mode, blind, storeArmed],
  );
  return (
    <ConsoleContext.Provider value={ui}>
      <div className="flex h-full flex-col bg-app font-ui text-ink">
        <TopBar state={state} client={client} onSetup={onSetup} onLegacy={onLegacy} />
        <div className="flex min-h-0 flex-1">
          <main className="min-h-0 min-w-0 flex-1">{children}</main>
          <SideDock />
        </div>
      </div>
    </ConsoleContext.Provider>
  );
}
