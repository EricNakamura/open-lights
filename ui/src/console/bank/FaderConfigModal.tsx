//! Configuração de um fader de playback da bancada: função alvo e modo
//! (intensidade/Master, Temp = mistura de todos os canais, velocidade).
//! Temp só aceita cena e velocidade só cena/matriz — mesma regra do engine.

import { useState } from "react";
import type { ConsoleFaderInfo, ConsoleFaderMode, FunctionInfo } from "../../protocol";
import { Modal } from "../../setup/modals/Modal";

const MODES: { value: ConsoleFaderMode; label: string; hint: string }[] = [
  {
    value: "intensity",
    label: "Intensidade",
    hint: "Master: o fader escala só o dimmer; 0 para a função.",
  },
  {
    value: "temp",
    label: "Temp",
    hint: "Mistura todos os canais entre o palco atual e a cena (crossfade).",
  },
  {
    value: "speed",
    label: "Velocidade",
    hint: "Escala o fade/tempo da cena ou matriz (0,25× a 4×).",
  },
];

export function FaderConfigModal({
  slot,
  fader,
  functions,
  onSave,
  onRemove,
  onClose,
}: {
  slot: number;
  fader?: ConsoleFaderInfo;
  functions: FunctionInfo[];
  onSave: (functionId: number, mode: ConsoleFaderMode) => void;
  onRemove: () => void;
  onClose: () => void;
}) {
  const [mode, setMode] = useState<ConsoleFaderMode>(fader?.mode ?? "intensity");
  const [functionId, setFunctionId] = useState<number | null>(fader?.function ?? null);
  const allowed = functions.filter((fn) =>
    mode === "temp"
      ? fn.kind === "Scene"
      : mode === "speed"
        ? fn.kind === "Scene" || fn.kind === "RGBMatrix"
        : true,
  );
  const selected = allowed.some((fn) => fn.id === functionId)
    ? functionId
    : allowed[0]?.id ?? null;
  const hint = MODES.find((entry) => entry.value === mode)?.hint;

  return (
    <Modal title={`Fader ${slot + 1}`} width="w-[460px]" onClose={onClose}>
      <div className="flex flex-col gap-3">
        <label className="flex flex-col gap-1 text-[9px] tracking-[0.08em] text-dim uppercase">
          Modo
          <select
            aria-label="Modo do fader"
            value={mode}
            onChange={(event) => setMode(event.target.value as ConsoleFaderMode)}
            className="h-8 rounded border border-line bg-field px-2 text-[11px] text-ink"
          >
            {MODES.map((entry) => (
              <option key={entry.value} value={entry.value}>
                {entry.label}
              </option>
            ))}
          </select>
        </label>
        {hint && <p className="text-[10px] leading-snug text-dim">{hint}</p>}

        <label className="flex flex-col gap-1 text-[9px] tracking-[0.08em] text-dim uppercase">
          Função
          <select
            aria-label="Função do fader"
            value={selected ?? ""}
            onChange={(event) => setFunctionId(Number(event.target.value))}
            className="h-8 rounded border border-line bg-field px-2 text-[11px] text-ink"
          >
            {allowed.length === 0 && <option value="">sem função compatível</option>}
            {allowed.map((fn) => (
              <option key={fn.id} value={fn.id}>
                {fn.name} · {fn.kind}
              </option>
            ))}
          </select>
        </label>

        <div className="mt-2 flex items-center justify-between gap-2">
          {fader ? (
            <button
              type="button"
              onClick={onRemove}
              className="h-8 cursor-pointer rounded border border-danger/60 px-3 text-[9px] font-medium tracking-[0.08em] text-danger uppercase hover:bg-danger/10"
            >
              Remover
            </button>
          ) : (
            <span />
          )}
          <div className="flex gap-2">
            <button
              type="button"
              onClick={onClose}
              className="h-8 cursor-pointer rounded border border-line px-3 text-[9px] font-medium tracking-[0.08em] text-ink-label uppercase hover:border-hover"
            >
              Cancelar
            </button>
            <button
              type="button"
              disabled={selected === null}
              onClick={() => {
                if (selected !== null) onSave(selected, mode);
              }}
              className="h-8 cursor-pointer rounded bg-edit px-4 text-[9px] font-medium tracking-[0.08em] text-app uppercase disabled:cursor-not-allowed disabled:opacity-40"
            >
              Salvar
            </button>
          </div>
        </div>
      </div>
    </Modal>
  );
}
