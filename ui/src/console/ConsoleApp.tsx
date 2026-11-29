//! Rota do console: SHOW (LIVE/EDIT) ⇄ SETUP. As telas clássicas saíram da
//! navegação e do app (issue 22 — quarentena em `ui/src/screens`).
//! Aqui mora o toast de erro (issue 32) e o atalho de salvar (issue 44).

import { useEffect, useState } from "react";
import type { EngineClient } from "../protocol";
import { AppStore } from "../store";
import { SetupScreen } from "../setup/SetupScreen";
import { ErrorToast } from "./ErrorToast";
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

  // Ctrl/Cmd+S salva o projeto (issue 44) — vale nas duas telas.
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (!(event.metaKey || event.ctrlKey) || event.key.toLowerCase() !== "s") return;
      event.preventDefault();
      client.send({ cmd: "engine.save_project" });
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [client]);

  return (
    <>
      {view === "setup" ? (
        <SetupScreen store={store} client={client} onBack={() => setView("show")} />
      ) : (
        <Shell store={store} client={client} onSetup={() => setView("setup")}>
          <ShowScreen store={store} client={client} />
        </Shell>
      )}
      <ErrorToast store={store} />
    </>
  );
}
