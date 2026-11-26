//! Rota do console: SHOW (LIVE/EDIT) ⇄ SETUP. As telas clássicas saíram da
//! navegação e do app (issue 22 — quarentena em `ui/src/screens`).

import { useState } from "react";
import type { EngineClient } from "../protocol";
import { AppStore } from "../store";
import { SetupScreen } from "../setup/SetupScreen";
import { Shell } from "./Shell";
import { ShowScreen } from "./ShowScreen";

export function ConsoleApp({
  store,
  client,
}: {
  store: AppStore;
  client: EngineClient;
}) {
  const [view, setView] = useState<"show" | "setup">("show");
  if (view === "setup") {
    return <SetupScreen store={store} client={client} onBack={() => setView("show")} />;
  }
  return (
    <Shell store={store} client={client} onSetup={() => setView("setup")}>
      <ShowScreen store={store} client={client} />
    </Shell>
  );
}