//! Modal SAÍDAS DMX / REDE (referência quadro 06): uma linha por universo do
//! `patch.list`; o STATUS usa o `output.state` real (issue 18). Na v1 só
//! Art-Net está habilitado.

import { useEffect, useState } from "react";
import type { EngineClient, UniversePatchInfo } from "../../protocol";
import type { AppState } from "../../store";
import { Modal } from "./Modal";

interface Draft {
  ip: string;
  uni: string;
  mode: string;
}

function initialDrafts(patch: UniversePatchInfo[]): Record<number, Draft> {
  return Object.fromEntries(
    patch.map((row) => [
      row.universe,
      {
        ip: row.output_ip ?? "",
        uni: row.output_uni === null ? "" : String(row.output_uni),
        mode: row.transmit_mode ?? "Full",
      },
    ]),
  );
}

export function OutputsModal({
  patch,
  outputs,
  client,
  onClose,
}: {
  patch: UniversePatchInfo[];
  outputs: AppState["outputStates"];
  client: EngineClient;
  onClose: () => void;
}) {
  const [drafts, setDrafts] = useState(() => initialDrafts(patch));
  // patch.list pode mudar com o modal aberto (criar/remover universo) — resync.
  useEffect(() => setDrafts(initialDrafts(patch)), [patch]);

  const update = (universe: number, change: Partial<Draft>) =>
    setDrafts((current) => ({
      ...current,
      [universe]: { ...current[universe], ...change },
    }));

  const apply = () => {
    for (const row of patch) {
      const draft = drafts[row.universe];
      const original = initialDrafts([row])[row.universe];
      // Só o que mudou; campo vazio = remover o destino (issue 47).
      const changes: { cmd: "patch.set_output"; universe: number; output_ip?: string; output_uni?: number; transmit_mode?: string } = {
        cmd: "patch.set_output",
        universe: row.universe,
      };
      if (draft.ip !== original.ip) changes.output_ip = draft.ip.trim();
      if (draft.uni !== original.uni && draft.uni.trim() !== "") {
        const uni = Number(draft.uni);
        if (Number.isFinite(uni)) changes.output_uni = uni;
      }
      if (draft.mode !== original.mode) changes.transmit_mode = draft.mode;
      if (changes.output_ip === undefined && changes.output_uni === undefined && changes.transmit_mode === undefined) continue;
      client.send(changes);
    }
    client.send({ cmd: "query.patch" });
    onClose();
  };

  return (
    <Modal
      title="Saídas DMX / Rede"
      width="w-[760px]"
      onClose={onClose}
      footer={
        <>
          <button
            type="button"
            onClick={onClose}
            className="h-8 cursor-pointer rounded-md border border-line px-4 text-[9px] font-medium tracking-[0.08em] text-ink-label uppercase hover:border-hover"
          >
            Fechar
          </button>
          <button
            type="button"
            onClick={apply}
            className="h-8 cursor-pointer rounded-md bg-accent px-4 text-[9px] font-medium tracking-[0.08em] text-app uppercase hover:bg-accent/90"
          >
            Aplicar
          </button>
        </>
      }
    >
      <p className="text-[10px] text-muted">
        Cada universo interno do show é enviado para uma saída física ou de rede.
      </p>

      {patch.length === 0 ? (
        <p className="mt-3 rounded-md border border-dashed border-track px-3 py-4 text-[10px] text-dim">
          sem universos no patch do show
        </p>
      ) : (
        <div className="mt-3 overflow-hidden rounded-md border border-line">
          <div className="grid grid-cols-[130px_110px_1fr_96px] gap-3 bg-control px-3 py-2 text-[8px] tracking-[0.06em] text-muted uppercase">
            <span className="whitespace-nowrap">Universo interno</span>
            <span>Protocolo</span>
            <span>Destino / Interface</span>
            <span>Status</span>
          </div>
          {patch.map((row) => {
            const draft = drafts[row.universe];
            const live = outputs[row.universe];
            const transmitting = live?.transmitting ?? false;
            const protocol = row.plugin === "ArtNet" ? "ArtNet" : (row.plugin ?? "");
            const unknown = protocol !== "" && !["ArtNet", "Auto USB-DMX", "Enttec Open DMX"].includes(protocol);
            return (
              <div
                key={row.universe}
                className="grid grid-cols-[130px_110px_1fr_96px] items-center gap-3 border-t border-line px-3 py-2"
              >
                <div className="min-w-0">
                  <p className="font-mono text-[10px] text-ink">Univ {row.universe + 1}</p>
                  <p className="truncate text-[9px] text-dim">{row.name || "—"}</p>
                </div>

                <select
                  aria-label={`Protocolo do universo ${row.universe + 1}`}
                  defaultValue={protocol}
                  title="Só Art-Net nesta versão (issue 18)"
                  className="h-7 w-full rounded border border-line bg-field px-1.5 text-[10px] text-ink-label"
                >
                  <option value="">—</option>
                  <option value="ArtNet">Art-Net</option>
                  <option value="Auto USB-DMX" disabled>
                    Auto USB-DMX
                  </option>
                  <option value="Enttec Open DMX" disabled>
                    Enttec Open DMX
                  </option>
                  {unknown && (
                    <option value={protocol} disabled>
                      {protocol}
                    </option>
                  )}
                </select>

                <div className="flex min-w-0 flex-wrap items-center gap-x-1.5 gap-y-1">
                  <input
                    aria-label={`IP do universo ${row.universe + 1}`}
                    value={draft.ip}
                    placeholder="2.255.255.255"
                    onChange={(event) => update(row.universe, { ip: event.target.value })}
                    className="h-7 w-[110px] rounded border border-line bg-field px-1.5 font-mono text-[10px] text-ink outline-none placeholder:text-dim"
                  />
                  <span className="text-[9px] text-dim">Sub-Net 0</span>
                  <span className="text-[9px] text-dim">·</span>
                  <label className="flex items-center gap-1 text-[9px] text-dim">
                    Univ
                    <input
                      aria-label={`Universo de saída do universo ${row.universe + 1}`}
                      value={draft.uni}
                      placeholder="0"
                      onChange={(event) => update(row.universe, { uni: event.target.value })}
                      className="h-7 w-12 rounded border border-line bg-field px-1.5 font-mono text-[10px] text-ink outline-none placeholder:text-dim"
                    />
                  </label>
                  <select
                    aria-label={`Modo de transmissão do universo ${row.universe + 1}`}
                    value={draft.mode}
                    onChange={(event) => update(row.universe, { mode: event.target.value })}
                    className="h-7 rounded border border-line bg-field px-1 text-[10px] text-ink-label"
                  >
                    {["Full", "Partial", "Standard"].map((mode) => (
                      <option key={mode} value={mode}>
                        {mode}
                      </option>
                    ))}
                  </select>
                </div>

                <span
                  className={`flex items-center gap-1.5 font-mono text-[9px] uppercase ${
                    transmitting ? "text-accent" : "text-dim"
                  }`}
                >
                  <span aria-hidden>{transmitting ? "●" : "○"}</span>
                  {transmitting
                    ? `Transmitindo ${Math.max(1, Math.round(live?.hz ?? 0))}Hz`
                    : "Offline"}
                </span>
              </div>
            );
          })}
        </div>
      )}
    </Modal>
  );
}