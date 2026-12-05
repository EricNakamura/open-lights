//! Slider do console (issue 04): o `<input type="range">` fica só para teclado e
//! acessibilidade. O ponteiro só move o valor ao pegar o thumb (captura
//! relativa, sem salto); clicar no trilho apenas foca o controle.

import { useRef } from "react";

/// Metade da área de pega do thumb, em px — generoso para o show no escuro.
const THUMB_TOLERANCE = 11;

export function SliderInput({
  value,
  min = 0,
  max = 255,
  label,
  onChange,
  orientation,
  className,
  style,
}: {
  value: number;
  min?: number;
  max?: number;
  label: string;
  onChange: (value: number) => void;
  orientation: "horizontal" | "vertical";
  className?: string;
  style?: React.CSSProperties;
}) {
  const drag = useRef<{ pointer: number; start: number; value: number } | null>(null);
  const fraction = max === min ? 0 : (value - min) / (max - min);
  const clamp = (next: number) => Math.min(max, Math.max(min, Math.round(next)));

  const onPointerDown = (event: React.PointerEvent<HTMLInputElement>) => {
    const rect = event.currentTarget.getBoundingClientRect();
    const size = orientation === "vertical" ? rect.height : rect.width;
    // Clique no trilho só foca; sem medidas (jsdom) não há como pegar o thumb.
    event.preventDefault();
    event.currentTarget.focus();
    if (size === 0) return;
    const center =
      orientation === "vertical"
        ? rect.bottom - fraction * rect.height
        : rect.left + fraction * rect.width;
    const position = orientation === "vertical" ? event.clientY : event.clientX;
    if (Math.abs(position - center) > THUMB_TOLERANCE) return;
    try {
      event.currentTarget.setPointerCapture(event.pointerId);
    } catch {
      /* jsdom não implementa; o arraste ainda vale dentro do trilho */
    }
    drag.current = { pointer: position, start: value, value };
  };

  const onPointerMove = (event: React.PointerEvent<HTMLInputElement>) => {
    const current = drag.current;
    if (!current) return;
    const rect = event.currentTarget.getBoundingClientRect();
    const size = orientation === "vertical" ? rect.height : rect.width;
    if (size === 0) return;
    const delta =
      orientation === "vertical"
        ? (current.pointer - event.clientY) / size
        : (event.clientX - current.pointer) / size;
    const next = clamp(current.start + delta * (max - min));
    if (next === current.value) return;
    current.value = next;
    onChange(next);
  };

  const endDrag = (event: React.PointerEvent<HTMLInputElement>) => {
    if (!drag.current) return;
    drag.current = null;
    try {
      event.currentTarget.releasePointerCapture(event.pointerId);
    } catch {
      /* sem captura */
    }
  };

  return (
    <input
      type="range"
      min={min}
      max={max}
      value={value}
      aria-label={label}
      data-console-control
      onChange={(event) => {
        // Durante o arraste o valor vem do ponteiro; o `change` nativo do range
        // (com o salto do clique) fica de fora.
        if (drag.current) return;
        onChange(Number(event.target.value));
      }}
      onPointerDown={onPointerDown}
      onPointerMove={onPointerMove}
      onPointerUp={endDrag}
      onPointerCancel={endDrag}
      onLostPointerCapture={() => {
        drag.current = null;
      }}
      onMouseDown={(event) => event.preventDefault()}
      className={className}
      style={style}
    />
  );
}
