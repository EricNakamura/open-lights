//! Campos pequenos compartilhados pelos editores de funções do console
//! (EFX/cue list): select e número com commit no blur/Enter e Esc para reverter.

import { useEffect, useState } from "react";

/// Rodapé "Cancelar + ação primária" dos modais de lote (issue 24).
/// `danger` troca o accent do botão primário (apagar).
export function ModalFooter({
  onCancel,
  label,
  onApply,
  disabled,
  danger,
}: {
  onCancel: () => void;
  label: string;
  onApply: () => void;
  disabled?: boolean;
  danger?: boolean;
}) {
  return (
    <>
      <button
        type="button"
        onClick={onCancel}
        className="h-8 cursor-pointer rounded border border-line px-3 text-[9px] font-medium tracking-[0.08em] text-ink-label uppercase hover:border-hover"
      >
        Cancelar
      </button>
      <button
        type="button"
        disabled={disabled}
        onClick={onApply}
        className={`h-8 cursor-pointer rounded px-4 text-[9px] font-medium tracking-[0.08em] text-app uppercase disabled:cursor-not-allowed disabled:opacity-40 ${
          danger ? "bg-danger" : "bg-edit"
        }`}
      >
        {label}
      </button>
    </>
  );
}

export function Select({
  label,
  value,
  options,
  onChange,
}: {
  label: string;
  value: string;
  options: [string, string][];
  onChange: (value: string) => void;
}) {
  return (
    <label className="flex flex-col gap-1 text-[9px] tracking-[0.08em] text-dim uppercase">
      {label}
      <select
        aria-label={label}
        value={value}
        onChange={(event) => onChange(event.target.value)}
        className="h-7 rounded border border-line bg-field px-1.5 text-[10px] text-ink"
      >
        {options.map(([option, text]) => (
          <option key={option} value={option}>
            {text}
          </option>
        ))}
      </select>
    </label>
  );
}

/// Campo numérico com commit no blur/Enter e Esc para reverter (padrão do console).
export function NumberField({
  label,
  suffix,
  value,
  min,
  max,
  step = 1,
  hideLabel,
  onCommit,
}: {
  label: string;
  suffix?: string;
  value: number;
  min?: number;
  max?: number;
  step?: number;
  /// O rótulo fica só no `aria-label` (tabelas com cabeçalho de coluna).
  hideLabel?: boolean;
  onCommit: (value: number) => void;
}) {
  const [local, setLocal] = useState(String(value));
  useEffect(() => setLocal(String(value)), [value]);
  const commit = () => {
    const parsed = Number(local);
    if (!Number.isFinite(parsed)) {
      setLocal(String(value));
      return;
    }
    const bounded = Math.min(max ?? parsed, Math.max(min ?? parsed, parsed));
    if (bounded !== value) onCommit(bounded);
    else setLocal(String(value));
  };
  return (
    <label className="flex items-center gap-1 text-[9px] tracking-[0.08em] text-dim uppercase">
      {!hideLabel && label}
      <input
        aria-label={label}
        type="number"
        min={min}
        max={max}
        step={step}
        value={local}
        onChange={(event) => setLocal(event.target.value)}
        onBlur={commit}
        onKeyDown={(event) => {
          if (event.key === "Enter") commit();
          if (event.key === "Escape") setLocal(String(value));
        }}
        className="h-6 w-[64px] rounded border border-line bg-field px-1 text-right font-mono text-[10px] text-ink"
      />
      {suffix && <span className="font-mono text-[9px]">{suffix}</span>}
    </label>
  );
}
