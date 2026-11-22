//! Rota do console: SHOW (LIVE/EDIT) ⇄ SETUP. As telas clássicas saíram da
//! navegação (issue 22); os editores abrem numa rota interna pelo menu de
//! contexto da célula.

import { useState } from "react";
import type { EngineClient } from "../protocol";
import { AppStore } from "../store";
import { SetupScreen } from "../setup/SetupScreen";
import { Shell } from "./Shell";
import { ShowScreen } from "./ShowScreen";

export function ConsoleApp({
  store,
  client,
  onEditFunction,
}: {
  store: AppStore;
  client: EngineClient;
  onEditFunction: () => void;
}) {
  const [view, setView] = useState<"show" | "setup">("show");
  if (view === "setup") {
    return <SetupScreen store={store} client={client} onBack={() => setView("show")} />;
  }
  return (
    <Shell store={store} client={client} onSetup={() => setView("setup")}>
      <ShowScreen store={store} client={client} onEditFunction={onEditFunction} />
    </Shell>
  );
}