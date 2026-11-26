//! Telas clássicas (VC / Simple Desk / Monitor / Editores) com o shell antigo
//! — Design/Operate, Blackout, Panic e GM.
//!
//! **Quarentena (issue 22)**: fora do app — nada monta isto desde o corte da
//! rota interna; não religar sem decisão nova no esforço console-redesign.

import { useState } from "react";
import type { EngineClient } from "../protocol";
import type { AppStore, AppState } from "../store";
import { VirtualConsole } from "../screens/VirtualConsole";
import { SimpleDesk } from "../screens/SimpleDesk";
import { Monitor } from "../screens/Monitor";
import { Editors } from "../screens/Editors";

type Screen = "vc" | "desk" | "monitor" | "editors";

export type LegacyScreen = Screen;

export function LegacyApp({
  store,
  client,
  state,
  onBack,
  only,
}: {
  store: AppStore;
  client: EngineClient;
  state: AppState;
  onBack: () => void;
  /// Rota interna: abre só a tela pedida (sem as abas antigas).
  only?: Screen;
}) {
  const [screen, setScreen] = useState<Screen>(only ?? "vc");
  return (
    <div className="app">
      <header className="bar">
        <button onClick={onBack} title="Voltar ao console">
          ← Console
        </button>
        <span className="brand">
          Open Lights · {only ? "editor" : "clássicas"}
        </span>
        {!only && (
          <nav className="tabs">
            <button className={screen === "vc" ? "on" : ""} onClick={() => setScreen("vc")}>VC</button>
            <button className={screen === "desk" ? "on" : ""} onClick={() => setScreen("desk")}>Simple Desk</button>
            <button className={screen === "monitor" ? "on" : ""} onClick={() => setScreen("monitor")}>Monitor</button>
            <button className={screen === "editors" ? "on" : ""} onClick={() => setScreen("editors")}>Editores</button>
          </nav>
        )}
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
    </div>
  );
}
