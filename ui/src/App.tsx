//! App: conexão com o engine + rota principal (console ⇄ telas clássicas). O
//! token vem do shell (query string na v1; o Tauri injeta depois).

import { useEffect, useMemo, useState, useSyncExternalStore } from "react";
import { EngineClient } from "./protocol";
import { AppStore } from "./store";
import { ConsoleApp } from "./console/ConsoleApp";
import { LegacyApp, type LegacyScreen } from "./legacy/LegacyApp";
import ContextMenuRenderer from "./ContextMenus/ContextMenuRenderer";

/// O shell (Tauri) injeta `window.__OPENLIGHTS__` antes da página; no dev o
/// token/porta vêm da query string.
declare global {
  interface Window {
    __OPENLIGHTS__?: { port: number; token: string; project?: string };
  }
}

function connectionParams() {
  const injected = window.__OPENLIGHTS__;
  if (injected) {
    return { url: `ws://127.0.0.1:${injected.port}`, token: injected.token };
  }
  const params = new URLSearchParams(window.location.search);
  const port = params.get("port") ?? "9765";
  const token = params.get("token") ?? "openlights-dev";
  return { url: `ws://127.0.0.1:${port}`, token };
}

export function App() {
  const { url, token } = useMemo(connectionParams, []);
  const store = useMemo(() => new AppStore(), []);
  const [legacy, setLegacy] = useState<LegacyScreen | null>(null);
  const state = useSyncExternalStore(store.subscribe, store.getSnapshot);
  const client = useMemo(() => new EngineClient(url, token, { onEvent: (event) => {
    store.apply(event);
    if (event.event === "welcome") {
      client.send({ cmd: "query.state" });
      client.send({ cmd: "query.widgets" });
      client.send({ cmd: "query.functions" });
      client.send({ cmd: "query.fixtures" });
      client.send({ cmd: "query.patch" });
      client.send({ cmd: "query.fixture_defs" });
      client.send({ cmd: "query.groups" });
      client.send({ cmd: "query.palettes" });
      client.send({ cmd: "query.console" });
      client.send({ cmd: "query.locate" });
    }
  }, onStatus: (status) => store.update((s) => ({ ...s, status })) }), [url, token, store]);

  useEffect(() => {
    client.connect();
    return () => client.close();
  }, [client]);

  return (
    <>
      {legacy !== null ? (
        <LegacyApp
          store={store}
          client={client}
          state={state}
          onBack={() => setLegacy(null)}
          only={legacy}
        />
      ) : (
        <ConsoleApp store={store} client={client} onEditFunction={() => setLegacy("editors")} />
      )}
      <ContextMenuRenderer client={client} />
    </>
  );
}
