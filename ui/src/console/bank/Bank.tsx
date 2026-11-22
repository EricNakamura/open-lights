//! Bancadas do console (referência quadro 01): uma coluna por widget `slider`
//! do `.qxw`, na ordem do id. Trilho + level + thumb da referência; o input
//! nativo (invisível) por cima dá drag/teclado. Botão por `slider_mode`
//! (FLASH/GO/TOGGLE) — aproximação da v1, semântica real na issue 15.

import { useRef } from "react";
import type { EngineClient, WidgetInfo } from "../../protocol";
import { faderAction } from "../../lib/kinds";
import { SectionHead } from "../SectionHead";

export function Bank({
  widgets,
  sliders,
  client,
}: {
  widgets: WidgetInfo[];
  sliders: Record<number, number>;
  client: EngineClient;
}) {
  const faders = widgets.filter((widget) => widget.kind === "slider").sort((a, b) => a.id - b.id);
  return (
    <div className="shrink-0 px-4 pt-4 pb-4">
      <SectionHead
        label="BANCADAS · FADERS"
        meta={`${faders.length} ${faders.length === 1 ? "BANCADA" : "BANCADAS"}`}
      />
      {faders.length === 0 ? (
        <p className="mt-3 rounded-md border border-dashed border-track px-3 py-2 text-[10px] text-dim">
          sem bancadas no show
        </p>
      ) : (
        <div className="mt-3 flex gap-3 overflow-x-auto pb-1">
          {faders.map((widget) => (
            <BankFader
              key={widget.id}
              widget={widget}
              value={sliders[widget.id] ?? 0}
              client={client}
            />
          ))}
        </div>
      )}
    </div>
  );
}

function BankFader({
  widget,
  value,
  client,
}: {
  widget: WidgetInfo;
  value: number;
  client: EngineClient;
}) {
  const previous = useRef(value);
  const percent = Math.round((value / 255) * 100);
  const dim = value === 0;
  const action = faderAction(widget.slider_mode);
  const set = (next: number) =>
    client.send({ cmd: "widget.set_value", id: widget.id, value: next });

  const press = () => {
    if (action === "FLASH") {
      previous.current = value;
      set(255);
      return;
    }
    if (action === "GO") {
      set(255);
      return;
    }
    if (action === "TOGGLE") {
      set(value ? 0 : 255);
    }
  };
  const release = () => {
    if (action === "FLASH") {
      set(previous.current);
    }
  };

  return (
    <div className="flex w-[181px] shrink-0 flex-col gap-2 pb-1">
      <div
        className={`truncate text-[10px] tracking-[0.06em] uppercase ${dim ? "text-dim" : "text-ink"}`}
      >
        {widget.caption || `Fader ${widget.id}`}
      </div>
      <div className={`text-center font-mono text-[11px] ${dim ? "text-dim" : "text-accent"}`}>
        {percent}%
      </div>
      <div className="relative mx-auto h-[240px] w-7">
        <div className="absolute inset-y-0 left-1/2 w-1.5 -translate-x-1/2 rounded-full border border-line bg-field" />
        <div
          className="absolute bottom-0 left-1/2 w-1.5 -translate-x-1/2 rounded-full bg-accent"
          style={{ height: `${percent}%` }}
        />
        <div
          className="absolute left-1/2 h-4 w-[26px] -translate-x-1/2 rounded-[3px] border border-app bg-ink"
          style={{ bottom: `calc(${percent}% - 8px)` }}
        />
        <input
          type="range"
          min={0}
          max={255}
          value={value}
          aria-label={`${widget.caption || `Fader ${widget.id}`} nível`}
          onChange={(event) => set(Number(event.target.value))}
          style={{ writingMode: "vertical-lr", direction: "rtl" }}
          className="absolute inset-0 h-full w-full cursor-pointer opacity-0"
        />
      </div>
      {action && (
        <button
          onPointerDown={press}
          onPointerUp={release}
          onPointerLeave={release}
          onClick={action === "TOGGLE" || action === "GO" ? press : undefined}
          className={`h-[30px] w-full rounded-md border text-[9px] tracking-[0.1em] uppercase ${
            dim
              ? "border-track bg-transparent text-dim"
              : "border-line bg-control text-ink-label hover:border-hover"
          }`}
        >
          {action}
        </button>
      )}
    </div>
  );
}
