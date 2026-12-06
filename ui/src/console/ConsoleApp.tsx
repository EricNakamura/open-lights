//! Rota do console: SHOW (LIVE/EDIT) ⇄ SETUP. As telas clássicas saíram da
//! navegação e do app (issue 22 — quarentena em `ui/src/screens`).
//! Aqui mora o toast de erro (issue 32) e o atalho de salvar (issue 44).

import { useEffect, useRef, useState, useSyncExternalStore } from "react";
import type { EngineClient } from "../protocol";
import { AppStore } from "../store";
import { saveProject } from "../projectFiles";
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
  const state = useSyncExternalStore(store.subscribe, store.getSnapshot);
  // O boot já consulta tudo no `welcome` (App); aqui só recarregamos quando o
  // projeto **muda** (Abrir), inclusive o `console.list` com os atalhos.
  const queriedPath = useRef<string | null>(null);
  const booted = useRef(false);

  useEffect(() => {
    // O `welcome` já consulta tudo no boot (App); aqui só recarregamos quando o
    // projeto muda — inclusive para um show novo sem arquivo (`""`).
    if (!booted.current) {
      if (!state.projectPath) return;
      booted.current = true;
      queriedPath.current = state.projectPath;
      return;
    }
    if (queriedPath.current === state.projectPath) return;
    queriedPath.current = state.projectPath;
    for (const cmd of [
      "query.state",
      "query.functions",
      "query.fixtures",
      "query.patch",
      "query.fixture_defs",
      "query.groups",
      "query.palettes",
      "query.console",
      "query.locate",
      "query.rgbmatrix_scripts",
    ] as const) {
      client.send({ cmd });
    }
  }, [state.projectPath, client]);

  // F9 alterna SHOW ⇄ SETUP (issue 01): F1–F8 são Flash dos faders, então o
  // F9 fica livre. Ignora digitação e modais abertos.
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== "F9") return;
      if (event.metaKey || event.ctrlKey || event.altKey) return;
      const target = event.target as HTMLElement | null;
      if (target && ["INPUT", "TEXTAREA", "SELECT"].includes(target.tagName)) return;
      if (document.querySelector("[data-modal]")) return;
      event.preventDefault();
      setView((current) => (current === "setup" ? "show" : "setup"));
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);

  // Ctrl/Cmd+S salva o projeto (issue 44) — vale nas duas telas. Projeto novo
  // sem arquivo usa o diálogo nativo; sem shell (dev) o botão Salvar cobre.
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (!(event.metaKey || event.ctrlKey) || event.key.toLowerCase() !== "s") return;
      event.preventDefault();
      void saveProject(client, state.projectPath, () => {});
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [client, state.projectPath]);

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
