//! Tela da VC: renderiza o layout (geometria do .qxw) escalado para a janela e
//! opera por `widget.press`/`set_value`/`preset`.

import { useEffect, useMemo, useRef, useState } from "react";
import type { EngineClient, WidgetInfo } from "../protocol";
import { AppStore, type AppState } from "../store";
import { useSyncExternalStore } from "react";

export function VirtualConsole({ store, client }: { store: AppStore; client: EngineClient }) {
  const state = useSyncExternalStore(store.subscribe, store.getSnapshot);
  const container = useRef<HTMLDivElement>(null);
  const [scale, setScale] = useState(1);

  useEffect(() => {
    const update = () => {
      const element = container.current;
      if (!element) return;
      const { width, height } = element.getBoundingClientRect();
      setScale(Math.min(width / state.canvas.width, height / state.canvas.height));
    };
    update();
    window.addEventListener("resize", update);
    return () => window.removeEventListener("resize", update);
  }, [state.canvas]);

  const children = useMemo(() => {
    const map = new Map<number | null, WidgetInfo[]>();
    for (const widget of state.widgets) {
      const list = map.get(widget.parent) ?? [];
      list.push(widget);
      map.set(widget.parent, list);
    }
    return map;
  }, [state.widgets]);

  const render = (parent: number | null) =>
    (children.get(parent) ?? []).map((widget) => (
      <Widget key={widget.id} widget={widget} state={state} client={client} render={render} />
    ));

  return (
    <div className="vc" ref={container}>
      <div
        className="canvas"
        style={{
          width: state.canvas.width,
          height: state.canvas.height,
          transform: `scale(${scale})`,
        }}
      >
        {render(null)}
      </div>
    </div>
  );
}

function Widget({
  widget,
  state,
  client,
  render,
}: {
  widget: WidgetInfo;
  state: AppState;
  client: EngineClient;
  render: (parent: number | null) => React.ReactNode;
}) {
  if (!widget.visible) return null;
  const style: React.CSSProperties = {
    left: widget.x,
    top: widget.y,
    width: widget.width,
    height: widget.height,
  };
  switch (widget.kind) {
    case "frame":
    case "soloframe":
      return (
        <div className={`frame ${widget.frame_style.toLowerCase()}`} style={style}>
          {widget.show_header && <div className="frame-caption">{widget.caption}</div>}
          {render(widget.id)}
        </div>
      );
    case "button":
      return <Button widget={widget} state={state} client={client} style={style} />;
    case "slider":
      return <Slider widget={widget} state={state} client={client} style={style} />;
    case "speeddial":
      return <SpeedDial widget={widget} state={state} client={client} style={style} />;
    case "label":
      return <div className="label" style={style}>{widget.caption}</div>;
    default:
      return (
        <div className="frame none other" style={style} title={`${widget.kind} (fora do v1)`}>
          {widget.caption}
        </div>
      );
  }
}

function background(style: string): string | undefined {
  if (style === "Default") return undefined;
  const value = Number(style);
  if (Number.isNaN(value)) return undefined;
  return `#${(value & 0xffffff).toString(16).padStart(6, "0")}`;
}

function Button({
  widget,
  state,
  client,
  style,
}: {
  widget: WidgetInfo;
  state: AppState;
  client: EngineClient;
  style: React.CSSProperties;
}) {
  const value = state.buttons[widget.id] ?? 0;
  const classes = ["button", `value-${value === 255 ? "active" : value === 127 ? "monitor" : "inactive"}`];
  return (
    <button
      className={classes.join(" ")}
      style={{ ...style, background: background(widget.background) }}
      title={`${widget.caption} (${widget.action ?? "?"}${widget.function ? ` → função ${widget.function}` : ""})`}
      onPointerDown={() => client.send({ cmd: "widget.press", id: widget.id })}
      onPointerUp={() => client.send({ cmd: "widget.release", id: widget.id })}
      onPointerLeave={() => client.send({ cmd: "widget.release", id: widget.id })}
    >
      <span>{widget.caption}</span>
    </button>
  );
}

function Slider({
  widget,
  state,
  client,
  style,
}: {
  widget: WidgetInfo;
  state: AppState;
  client: EngineClient;
  style: React.CSSProperties;
}) {
  const value = state.sliders[widget.id] ?? 0;
  return (
    <div className="slider" style={style}>
      <input
        type="range"
        min={0}
        max={255}
        value={value}
        title={`${widget.caption} (${widget.slider_mode ?? "level"})`}
        onChange={(event) => client.send({ cmd: "widget.set_value", id: widget.id, value: Number(event.target.value) })}
      />
      <span className="slider-value">{value}</span>
      <span className="slider-caption">{widget.caption}</span>
    </div>
  );
}

function SpeedDial({
  widget,
  state,
  client,
  style,
}: {
  widget: WidgetInfo;
  state: AppState;
  client: EngineClient;
  style: React.CSSProperties;
}) {
  const dial = state.dials[widget.id] ?? { ms: 0, factor: 1 };
  return (
    <div className="dial" style={style}>
      <div className="dial-head">
        <span className="dial-value">{dial.ms} ms</span>
        <span className="dial-factor">×{dial.factor}</span>
      </div>
      <input
        type="range"
        min={0}
        max={10000}
        value={dial.ms}
        title={widget.caption}
        onChange={(event) => client.send({ cmd: "widget.set_value", id: widget.id, value: Number(event.target.value) })}
      />
      <div className="dial-presets">
        {widget.presets.map((preset) => (
          <button key={preset.id} onClick={() => client.send({ cmd: "widget.preset", id: widget.id, preset_id: preset.id })}>
            {preset.name || (preset.factor > 0 ? `×${preset.factor}` : preset.factor < 0 ? `÷${-preset.factor}` : preset.id)}
          </button>
        ))}
      </div>
    </div>
  );
}
