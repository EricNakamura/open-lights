//! Campo de tempo em segundos (1 casa; ms no protocolo) — usado pelo TEMPO do
//! drawer (issue 25) e pelo editor de matriz (issue 26). Digitar não dispara
//! comando por tecla: commita no blur/Enter. Sem `value` fica desabilitado.

import { useEffect, useRef, useState } from "react";

export function SpeedInput({
  label,
  title,
  value,
  onCommit,
}: {
  label: string;
  title: string;
  value?: number;
  onCommit: (ms: number) => void;
}) {
  const [local, setLocal] = useState("0.0");
  const cancelled = useRef(false);
  const disabled = value === undefined;
  useEffect(() => {
    if (value !== undefined) setLocal((value / 1000).toFixed(1));
  }, [value]);
  const commit = () => {
    if (cancelled.current) {
      cancelled.current = false;
      return;
    }
    if (value === undefined) return;
    const ms = Math.round(Math.max(0, Number(local) || 0) * 1000);
    if (ms !== value) onCommit(ms);
    else setLocal((value / 1000).toFixed(1));
  };
  return (
    <label className="flex items-center gap-1 text-[9px] tracking-[0.08em] text-dim uppercase">
      {label}
      <span className="flex items-center gap-0.5">
        <input
          aria-label={label}
          title={title}
          type="number"
          min={0}
          step={0.1}
          disabled={disabled}
          value={local}
          onChange={(event) => setLocal(event.target.value)}
          onBlur={commit}
          onKeyDown={(event) => {
            if (event.key === "Enter") commit();
            if (event.key === "Escape" && value !== undefined) {
              // Esc cancela a edição e reverte (item 3, issue 38).
              cancelled.current = true;
              setLocal((value / 1000).toFixed(1));
              event.currentTarget.blur();
            }
          }}
          className={`h-6 w-[52px] rounded border border-line bg-field px-1 text-right font-mono text-[10px] ${
            disabled ? "text-dim" : "text-ink"
          }`}
        />
        <span className="font-mono text-[9px]">s</span>
      </span>
    </label>
  );
}
