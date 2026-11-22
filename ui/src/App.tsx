//! App: conexão com o engine + barra do operador + as telas (VC, Simple Desk,
//! Monitor). O token vem do shell (query string na v1; o Tauri injeta depois).

import { useEffect, useMemo, useState, useSyncExternalStore } from "react";
import { EngineClient } from "./protocol";
import { AppStore } from "./store";
import { VirtualConsole } from "./screens/VirtualConsole";
import { SimpleDesk } from "./screens/SimpleDesk";
import { Monitor } from "./screens/Monitor";
import { Editors } from "./screens/Editors";
import ContextMenuRenderer from "./ContextMenus/ContextMenuRenderer";

type Screen = "vc" | "desk" | "monitor" | "editors";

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
  const [screen, setScreen] = useState<Screen>("vc");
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
    }
  }, onStatus: (status) => store.update((s) => ({ ...s, status })) }), [url, token, store]);

  useEffect(() => {
    client.connect();
    return () => client.close();
  }, [client]);

  return (
    <div className="app">
      <header className="bar">
        <span className="brand">Open Lights</span>
        <nav className="tabs">
          <button className={screen === "vc" ? "on" : ""} onClick={() => setScreen("vc")}>VC</button>
          <button className={screen === "desk" ? "on" : ""} onClick={() => setScreen("desk")}>Simple Desk</button>
          <button className={screen === "monitor" ? "on" : ""} onClick={() => setScreen("monitor")}>Monitor</button>
          <button className={screen === "editors" ? "on" : ""} onClick={() => setScreen("editors")}>Editores</button>
        </nav>
        <span className={`status ${state.status}`}>{state.status}</span>
        <span className="project" title={state.projectPath}>
          {state.projectPath ? state.projectPath.split("/").pop() : "sem projeto"}
          {state.projectDirty ? " •" : ""}
        </span>
        <div className="spacer" />
        <div className="mode">
          <button
            className={state.mode === "design" ? "on" : ""}
            onClick={() => client.send({ cmd: "engine.set", mode: "design" })}
          >
            Design
          </button>
          <button
            className={state.mode === "operate" ? "on" : ""}
            onClick={() => client.send({ cmd: "engine.set", mode: "operate" })}
          >
            Operate
          </button>
        </div>
        <button
          className={`blackout ${state.blackout ? "on" : ""}`}
          onClick={() => client.send({ cmd: "engine.blackout", on: !state.blackout })}
        >
          Blackout
        </button>
        <button className="panic" onClick={() => client.send({ cmd: "engine.stop_all" })}>
          Panic
        </button>
        <label className="gm">
          GM
          <input
            type="range"
            min={0}
            max={255}
            value={state.grandmaster}
            onChange={(event) => client.send({ cmd: "grandmaster.set", value: Number(event.target.value) })}
          />
        </label>
      </header>
      <main>
        {screen === "vc" && <VirtualConsole store={store} client={client} />}
        {screen === "desk" && <SimpleDesk client={client} state={state} />}
        {screen === "monitor" && <Monitor client={client} state={state} />}
        {screen === "editors" && <Editors client={client} state={state} />}
      </main>
      <ContextMenuRenderer client={client} />
    </div>
  );
}
