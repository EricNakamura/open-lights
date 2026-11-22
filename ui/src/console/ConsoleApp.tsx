//! Rota do console: SHOW (LIVE/EDIT) ⇄ SETUP. As telas clássicas ficam fora da
//! navegação ("Clássicas" no TopBar) até a issue 22.

import { useState } from "react";
import type { EngineClient } from "../protocol";
import { AppStore } from "../store";
import { SetupScreen } from "../setup/SetupScreen";
import { Shell } from "./Shell";
import { ShowScreen } from "./ShowScreen";

export function ConsoleApp({
  store,
  client,
  onLegacy,
}: {
  store: AppStore;
  client: EngineClient;
  onLegacy: () => void;
}) {
  const [view, setView] = useState<"show" | "setup">("show");
  if (view === "setup") {
    return <SetupScreen store={store} client={client} onBack={() => setView("show")} />;
  }
  return (
    <Shell
      store={store}
      client={client}
      onSetup={() => setView("setup")}
      onLegacy={onLegacy}
    >
      <ShowScreen store={store} client={client} />
    </Shell>
  );
}
