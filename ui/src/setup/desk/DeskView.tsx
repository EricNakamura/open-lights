//! DESK do SETUP (issue 27): override por canal do universo selecionado, em
//! bancos de 64 canais — porte do Simple Desk clássico (quarentena) para o
//! visual do console. Os valores vêm do stream do Monitor (~25 Hz) e a escrita
//! vai por `simpledesk.set_channel`/`simpledesk.reset` (prioridade máxima).

import { useEffect, useState } from "react";
import type { EngineClient } from "../../protocol";
import type { AppState } from "../../store";

const BANK = 64;
const CHANNELS = 512;

export function DeskView({ client, state }: { client: EngineClient; state: AppState }) {
  const [universe, setUniverse] = useState(0);
  const [bank, setBank] = useState(0);
  const banks = Math.ceil(CHANNELS / BANK);
  // Reset universo em 2 toques (issue 40): solta todos os canais de uma vez.
  const [resetArmed, setResetArmed] = useState(false);

  // Assina os canais do universo na tela (spec 06 §3); sair do DESK cancela a
  // assinatura (canais vazias = sem stream).
  useEffect(() => {
    client.send({ cmd: "subscribe", channels: [universe], channels_hz: 25 });
    return () => client.send({ cmd: "subscribe", channels: [], channels_hz: 25 });
  }, [client, universe]);

  const valueOf = (channel: number): number => {
    const stream = state.channels;
    if (!stream || stream.universe !== universe) return 0;
    const index = channel - stream.from;
    return index >= 0 && index < stream.values.length ? stream.values[index] : 0;
  };

  const rows = [];
  for (let channel = bank * BANK; channel < Math.min((bank + 1) * BANK, CHANNELS); channel++) {
    const value = valueOf(channel);
    rows.push(
      <div key={channel} className="grid grid-cols-[34px_1fr_32px_24px] items-center gap-1.5">
        <span className="text-right font-mono text-[10px] text-dim">{channel}</span>
        <input
          type="range"
          min={0}
          max={255}
          value={value}
          aria-label={`Canal ${channel}`}
          onChange={(event) =>
            client.send({
              cmd: "simpledesk.set_channel",
              universe,
              channel,
              value: Number(event.target.value),
            })
          }
          className="h-1 accent-edit"
        />
        <span className="text-right font-mono text-[10px] text-ink">{value}</span>
        <button
          type="button"
          title="soltar o canal"
          aria-label={`Soltar canal ${channel}`}
          onClick={() => client.send({ cmd: "simpledesk.reset", universe, channel })}
          className="cursor-pointer text-[11px] text-dim hover:text-ink"
        >
          ⟲
        </button>
      </div>,
    );
  }

  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <div className="flex h-[44px] shrink-0 items-center gap-4 border-b border-line bg-surface px-4 text-[10px] tracking-[0.08em] text-dim uppercase">
        <label className="flex items-center gap-1.5">
          Universo
          <select
            aria-label="Universo"
            value={universe}
            onChange={(event) => setUniverse(Number(event.target.value))}
            className="h-6 cursor-pointer rounded border border-line bg-field px-1 text-[10px] text-ink"
          >
            {Array.from({ length: Math.max(state.universes, 1) }, (_, index) => (
              <option key={index} value={index}>
                {index + 1}
              </option>
            ))}
          </select>
        </label>
        <label className="flex items-center gap-1.5">
          Banco
          <select
            aria-label="Banco"
            value={bank}
            onChange={(event) => setBank(Number(event.target.value))}
            className="h-6 cursor-pointer rounded border border-line bg-field px-1 text-[10px] text-ink"
          >
            {Array.from({ length: banks }, (_, index) => (
              <option key={index} value={index}>
                {index * BANK}–{index * BANK + BANK - 1}
              </option>
            ))}
          </select>
        </label>
        {resetArmed ? (
          <span className="ml-auto flex items-center gap-2">
            <span className="text-[9px] text-danger uppercase">soltar todos os canais?</span>
            <button
              type="button"
              aria-label="Confirmar reset"
              onClick={() => {
                client.send({ cmd: "simpledesk.reset", universe });
                setResetArmed(false);
              }}
              className="h-6 cursor-pointer rounded bg-danger px-3 text-[10px] text-app uppercase"
            >
              Reset
            </button>
            <button
              type="button"
              aria-label="Cancelar reset"
              onClick={() => setResetArmed(false)}
              className="h-6 w-6 cursor-pointer rounded border border-line bg-control text-[10px] text-dim"
            >
              ✕
            </button>
          </span>
        ) : (
          <button
            type="button"
            title="restaura os defaults do universo e solta o Simple Desk"
            onClick={() => setResetArmed(true)}
            className="ml-auto h-6 cursor-pointer rounded border border-danger/60 px-3 text-[10px] tracking-[0.08em] text-danger uppercase hover:bg-danger/10"
          >
            Reset universo
          </button>
        )}
      </div>
      <div className="min-h-0 flex-1 overflow-y-auto px-4 py-3">
        <div className="grid grid-cols-4 gap-x-6 gap-y-1">{rows}</div>
      </div>
    </div>
  );
}
