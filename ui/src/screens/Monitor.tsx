//! Monitor (v1): valores DMX (pós-GM) por universo, em bancos de 64 canais,
//! atualizados pelo stream a 25 Hz.
//!
//! **Quarentena (issue 22)**: fora do app — a régua do SETUP e o DMX OUT do
//! drawer cobrem o papel.

import { useEffect } from "react";
import { useState } from "react";
import type { EngineClient } from "../protocol";
import type { AppState } from "../store";
import { channelValue } from "./SimpleDesk";

export function Monitor({ client, state }: { client: EngineClient; state: AppState }) {
  const [universe, setUniverse] = useState(0);

  useEffect(() => {
    client.send({ cmd: "subscribe", channels: [universe], channels_hz: 25 });
  }, [client, universe]);

  const cells = [];
  for (let channel = 0; channel < 512; channel++) {
    const value = channelValue(state, universe, channel);
    const tone = value === null ? "none" : value > 200 ? "high" : value > 60 ? "mid" : value > 0 ? "low" : "zero";
    cells.push(
      <div className={`monitor-cell ${tone}`} key={channel} title={`canal ${channel}`}>
        <span className="cell-number">{channel}</span>
        <span className="cell-value">{value ?? "–"}</span>
      </div>,
    );
  }

  return (
    <div className="monitor">
      <div className="desk-bar">
        <label>
          Universo
          <select value={universe} onChange={(event) => setUniverse(Number(event.target.value))}>
            {Array.from({ length: Math.max(state.universes, 1) }, (_, index) => (
              <option key={index} value={index}>
                {index + 1}
              </option>
            ))}
          </select>
        </label>
        <span className="monitor-hint">valores DMX (pós-GM) · 25 Hz</span>
      </div>
      <div className="monitor-grid">{cells}</div>
    </div>
  );
}
