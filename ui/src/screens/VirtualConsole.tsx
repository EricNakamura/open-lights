//! Tela da VC: renderiza o layout (geometria do .qxw) escalado para a janela e
//! opera por `widget.press`/`set_value`/`preset`.
//!
//! **Quarentena (issue 22)**: fora do app; o destino da edição de layout é do
//! esforço `.scratch/virtual-console` (ver issues/22 do console-redesign).

import { useEffect, useMemo, useRef, useState } from "react";
import type { EngineClient, WidgetInfo } from "../protocol";
import { AppStore, type AppState } from "../store";
import { useSyncExternalStore } from "react";
import openContextMenu from "../ContextMenus/openContextMenu";

export function VirtualConsole({ store, client }: { store: AppStore; client: EngineClient }) {
  const state = useSyncExternalStore(store.subscribe, store.getSnapshot);
  const container = useRef<HTMLDivElement>(null);
  const [scale, setScale] = useState(1);
  const [editing, setEditing] = useState(false);
  const [drag, setDrag] = useState<{ id: number; dx: number; dy: number } | null>(null);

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
      <Widget
        key={widget.id}
        widget={widget}
        state={state}
        client={client}
        render={render}
        editing={editing}
        onDragStart={(event) => {
          event.stopPropagation();
          event.preventDefault();
          const rect = (event.currentTarget as HTMLElement).getBoundingClientRect();
          setDrag({
            id: widget.id,
            dx: (event.clientX - rect.left) / scale,
            dy: (event.clientY - rect.top) / scale,
          });
        }}
      />
    ));

  const onMove = (event: React.PointerEvent) => {
    if (!drag) return;
    const bounds = container.current?.getBoundingClientRect();
    if (!bounds) return;
    const x = Math.round((event.clientX - bounds.left) / scale - drag.dx);
    const y = Math.round((event.clientY - bounds.top) / scale - drag.dy);
    const widget = state.widgets.find((candidate) => candidate.id === drag.id);
    if (!widget) return;
    client.send({
      cmd: "vc.set_geometry",
      id: drag.id,
      x: Math.max(0, x),
      y: Math.max(0, y),
      width: widget.width,
      height: widget.height,
    });
  };

  const openMenu = (event: React.MouseEvent<HTMLDivElement>) => {
    const target = (event.target as HTMLElement).closest<HTMLElement>("[data-widget-id]");
    const id = target ? Number(target.dataset.widgetId) : null;
    const widget = id == null ? null : (state.widgets.find((candidate) => candidate.id === id) ?? null);
    openContextMenu("VC_MENU", event, { widget });
  };

  return (
    <div className="vc" ref={container} onPointerMove={onMove} onPointerUp={() => setDrag(null)}>
      <div className="vc-bar">
        <button className={editing ? "on" : ""} onClick={() => setEditing(!editing)}>
          {editing ? "editando (arraste para mover)" : "editar VC"}
        </button>
      </div>
      <div
        className="canvas"
        style={{
          width: state.canvas.width,
          height: state.canvas.height,
          transform: `scale(100%)`,
          overflow: "scroll"
        }}
        onContextMenu={editing ? openMenu : undefined}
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
  editing,
  onDragStart,
}: {
  widget: WidgetInfo;
  state: AppState;
  client: EngineClient;
  render: (parent: number | null) => React.ReactNode;
  editing?: boolean;
  onDragStart?: (event: React.PointerEvent) => void;
}) {
  if (!widget.visible) return null;
  const style: React.CSSProperties = {
    left: widget.x,
    top: widget.y,
    width: widget.width,
    height: widget.height,
  };
  const rename = () => {
    const caption = prompt("legenda:", widget.caption);
    if (caption !== null) client.send({ cmd: "vc.set_caption", id: widget.id, caption });
  };
  const editProps: EditProps = editing
    ? { onPointerDown: onDragStart, onDoubleClick: rename }
    : undefined;
  const editClass = editing ? " editable" : "";
  switch (widget.kind) {
    case "frame":
    case "soloframe":
      return (
        <div
          className={`frame ${widget.frame_style.toLowerCase()}${editClass}`}
          style={style}
          data-widget-id={widget.id}
          {...editProps}
        >
          {widget.show_header && <div className="frame-caption">{widget.caption}</div>}
          {render(widget.id)}
        </div>
      );
    case "button":
      return <Button widget={widget} state={state} client={client} style={style} editProps={editProps} />;
    case "slider":
      return <Slider widget={widget} state={state} client={client} style={style} editProps={editProps} />;
    case "speeddial":
      return <SpeedDial widget={widget} state={state} client={client} style={style} editProps={editProps} />;
    case "label":
      return <div className={`label${editClass}`} style={style} data-widget-id={widget.id} {...editProps}>{widget.caption}</div>;
    default:
      return (
        <div className={`frame none other${editClass}`} style={style} data-widget-id={widget.id} {...editProps}>
          {widget.caption}
        </div>
      );
  }
}

/// Props de edição (arrastar/renomear) que os renderers repassam.
type EditProps =
  | { onPointerDown?: (event: React.PointerEvent) => void; onDoubleClick?: () => void }
  | undefined;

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
  editProps,
}: {
  widget: WidgetInfo;
  state: AppState;
  client: EngineClient;
  style: React.CSSProperties;
  editProps?: EditProps;
}) {
  const value = state.buttons[widget.id] ?? 0;
  const classes = ["button", `value-${value === 255 ? "active" : value === 127 ? "monitor" : "inactive"}`];
  if (editProps) classes.push("editable");
  return (
    <button
      className={classes.join(" ")}
      style={{ ...style, background: background(widget.background) }}
      data-widget-id={widget.id}
      title={`${widget.caption} (${widget.action ?? "?"}${widget.function ? ` → função ${widget.function}` : ""})`}
      onPointerDown={
        editProps?.onPointerDown ??
        ((event) => {
          if (event.button === 0) client.send({ cmd: "widget.press", id: widget.id });
        })
      }
      onPointerUp={editProps ? undefined : () => client.send({ cmd: "widget.release", id: widget.id })}
      onPointerLeave={editProps ? undefined : () => client.send({ cmd: "widget.release", id: widget.id })}
      onDoubleClick={editProps?.onDoubleClick}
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
  editProps,
}: {
  widget: WidgetInfo;
  state: AppState;
  client: EngineClient;
  style: React.CSSProperties;
  editProps?: EditProps;
}) {
  const value = state.sliders[widget.id] ?? 0;
  return (
    <div className={`slider${editProps ? " editable" : ""}`} style={style} data-widget-id={widget.id} {...editProps}>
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
  editProps,
}: {
  widget: WidgetInfo;
  state: AppState;
  client: EngineClient;
  style: React.CSSProperties;
  editProps?: EditProps;
}) {
  const dial = state.dials[widget.id] ?? { ms: 0, factor: 1 };
  return (
    <div className={`dial${editProps ? " editable" : ""}`} style={style} data-widget-id={widget.id} {...editProps}>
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
