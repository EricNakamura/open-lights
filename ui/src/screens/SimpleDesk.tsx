//! Simple Desk (v1): override por canal do universo selecionado, em bancos de
//! 64 canais. Lê os valores DMX do stream do Monitor e escreve por
//! `simpledesk.set_channel` (o engine aplica na prioridade máxima).
//!
//! **Quarentena (issue 22)**: fora do app; o destino do desk é a issue 27
//! (DESK no SETUP técnico).

import { useEffect, useState } from "react";
import type { EngineClient } from "../protocol";
import type { AppState } from "../store";

export const BANK = 64;

export function channelValue(state: AppState, universe: number, channel: number): number | null {
  const stream = state.channels;
  if (!stream || stream.universe !== universe) return null;
  const index = channel - stream.from;
  if (index < 0 || index >= stream.values.length) return null;
  return stream.values[index];
}

export function SimpleDesk({ client, state }: { client: EngineClient; state: AppState }) {
  const [universe, setUniverse] = useState(0);
  const [bank, setBank] = useState(0);
  const banks = Math.ceil(512 / BANK);

  // Assina os canais do universo na tela (spec 06 §3).
  useEffect(() => {
    client.send({ cmd: "subscribe", channels: [universe], channels_hz: 25 });
  }, [client, universe]);

  const rows = [];
  for (let channel = bank * BANK; channel < Math.min((bank + 1) * BANK, 512); channel++) {
    const value = channelValue(state, universe, channel) ?? 0;
    rows.push(
      <div className="channel" key={channel}>
        <span className="channel-number">{channel}</span>
        <input
          type="range"
          min={0}
          max={255}
          value={value}
          onChange={(event) =>
            client.send({
              cmd: "simpledesk.set_channel",
              universe,
              channel,
              value: Number(event.target.value),
            })
          }
        />
        <span className="channel-value">{value}</span>
        <button
          className="channel-reset"
          title="soltar o canal"
          onClick={() => client.send({ cmd: "simpledesk.reset", universe, channel })}
        >
          ⟲
        </button>
      </div>,
    );
  }

  return (
    <div className="desk">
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
        <label>
          Banco
          <select value={bank} onChange={(event) => setBank(Number(event.target.value))}>
            {Array.from({ length: banks }, (_, index) => (
              <option key={index} value={index}>
                {index * BANK}–{index * BANK + BANK - 1}
              </option>
            ))}
          </select>
        </label>
        <button
          className="panic"
          title="restaura os defaults do universo e solta o Simple Desk"
          onClick={() => client.send({ cmd: "simpledesk.reset", universe })}
        >
          Reset universo
        </button>
      </div>
      <div className="channels">{rows}</div>
    </div>
  );
}
