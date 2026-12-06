//! Input de uma propriedade de script RGBMatrix: dropdown para `list`, campo
//! numérico para `range`/`float` e texto para o resto. Compartilhado pela
//! galeria (SETUP) e pelo editor modal.

import { useEffect, useState } from "react";
import type { PropertyInfo } from "../protocol";

export function MatrixPropertyInput({
  property,
  onCommit,
}: {
  property: PropertyInfo;
  onCommit: (value: string) => void;
}) {
  const { name, value, kind, values } = property;
  const [local, setLocal] = useState(value);
  useEffect(() => setLocal(value), [value]);

  if (kind === "list" && values && values.length > 0) {
    return (
      <select
        aria-label={`Valor de ${name}`}
        value={value}
        onChange={(event) => onCommit(event.target.value)}
        className="h-6 w-[140px] cursor-pointer rounded border border-line bg-field px-1 text-[10px] text-ink"
      >
        {!values.includes(value) && <option value={value}>{value || "—"}</option>}
        {values.map((option) => (
          <option key={option} value={option}>
            {option}
          </option>
        ))}
      </select>
    );
  }

  const numeric = kind === "range" || kind === "float";
  return (
    <input
      aria-label="Valor da propriedade"
      type={numeric ? "number" : "text"}
      value={local}
      onChange={(event) => setLocal(event.target.value)}
      onBlur={() => local !== value && onCommit(local)}
      onKeyDown={(event) => {
        if (event.key === "Enter" && local !== value) onCommit(local);
      }}
      className="h-6 w-[120px] rounded border border-line bg-field px-1 font-mono text-[10px] text-ink"
    />
  );
}
