//! Tempos em lote (issue 15): FadeIn/FadeOut/Duração aplicados a todas as
//! funções selecionadas. Campo em branco mantém o valor atual de cada uma.

import { useState } from "react";
import type { EngineClient } from "../../protocol";
import { Modal } from "../../setup/modals/Modal";

function OptionalSeconds({
  label,
  value,
  onChange,
}: {
  label: string;
  value: string;
  onChange: (value: string) => void;
}) {
  return (
    <label className="flex flex-col gap-1 text-[9px] tracking-[0.08em] text-dim uppercase">
      {label}
      <span className="flex items-center gap-1">
        <input
          aria-label={label}
          type="number"
          min={0}
          step={0.1}
          placeholder="manter"
          value={value}
          onChange={(event) => onChange(event.target.value)}
          className="h-7 w-[88px] rounded border border-line bg-field px-1.5 text-right font-mono text-[10px] text-ink"
        />
        <span className="font-mono text-[9px]">s</span>
      </span>
    </label>
  );
}

export function BatchTimesModal({
  ids,
  client,
  onClose,
}: {
  ids: number[];
  client: EngineClient;
  onClose: () => void;
}) {
  const [fadeIn, setFadeIn] = useState("");
  const [fadeOut, setFadeOut] = useState("");
  const [duration, setDuration] = useState("");
  const parse = (raw: string): number | undefined => {
    if (raw.trim() === "") return undefined;
    const seconds = Number(raw);
    return Number.isFinite(seconds) && seconds >= 0 ? Math.round(seconds * 1000) : undefined;
  };
  const fade_in = parse(fadeIn);
  const fade_out = parse(fadeOut);
  const dur = parse(duration);
  const any = fade_in !== undefined || fade_out !== undefined || dur !== undefined;
  const apply = () => {
    for (const id of ids) {
      client.send({
        cmd: "function.set_speed",
        id,
        ...(fade_in !== undefined ? { fade_in } : {}),
        ...(fade_out !== undefined ? { fade_out } : {}),
        ...(dur !== undefined ? { duration: dur } : {}),
      });
    }
    onClose();
  };
  return (
    <Modal
      title={`Tempos · ${ids.length} ${ids.length === 1 ? "função" : "funções"}`}
      width="w-[420px]"
      onClose={onClose}
      footer={
        <>
          <button
            type="button"
            onClick={onClose}
            className="h-8 cursor-pointer rounded border border-line px-3 text-[9px] font-medium tracking-[0.08em] text-ink-label uppercase hover:border-hover"
          >
            Cancelar
          </button>
          <button
            type="button"
            disabled={!any}
            onClick={apply}
            className="h-8 cursor-pointer rounded bg-edit px-4 text-[9px] font-medium tracking-[0.08em] text-app uppercase disabled:cursor-not-allowed disabled:opacity-40"
          >
            Aplicar
          </button>
        </>
      }
    >
      <p className="text-[11px] text-dim">
        Campo em branco mantém o valor atual de cada função.
      </p>
      <div className="mt-3 flex flex-wrap gap-4">
        <OptionalSeconds label="FadeIn" value={fadeIn} onChange={setFadeIn} />
        <OptionalSeconds label="FadeOut" value={fadeOut} onChange={setFadeOut} />
        <OptionalSeconds label="Duração" value={duration} onChange={setDuration} />
      </div>
    </Modal>
  );
}
