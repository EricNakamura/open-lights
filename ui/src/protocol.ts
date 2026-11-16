//! Cliente do protocolo UI↔engine (spec 06): WebSocket local + token, JSON,
//! comandos com `ack` e eventos coalescidos.

export type EngineMode = "design" | "operate";

export interface WidgetInfo {
  id: number;
  kind: string;
  caption: string;
  parent: number | null;
  x: number;
  y: number;
  width: number;
  height: number;
  visible: boolean;
  frame_style: string;
  background: string;
  foreground: string;
  font: string;
  action: string | null;
  function: number | null;
  slider_mode: string | null;
  widget_style: string | null;
  inverted: boolean | null;
  low_limit: number | null;
  high_limit: number | null;
  pages: number | null;
  page: number | null;
  disabled: boolean | null;
  allow_children: boolean | null;
  show_header: boolean | null;
  key: string | null;
  presets: { id: number; name: string; factor: number }[];
}

export interface FunctionInfo {
  id: number;
  name: string;
  kind: string;
  running: boolean;
}

export type Event =
  | { event: "welcome"; protocol: number; role: string }
  | { event: "ack"; command: string; tick: number }
  | { event: "error"; command?: string; reason: string }
  | { event: "state"; mode: EngineMode; blackout: boolean; grandmaster: number; global_transition_ms: number; universes: number; running: number[]; buttons: { id: number; value: number }[]; sliders: { id: number; value: number }[]; speed_dials: { id: number; ms: number; factor: number }[]; frames: { id: number; page: number }[]; project: { path: string; dirty: boolean } }
  | { event: "engine.state"; mode: EngineMode; blackout: boolean; grandmaster: number; global_transition_ms: number }
  | { event: "widgets.list"; width: number; height: number; widgets: WidgetInfo[] }
  | { event: "functions.list"; functions: FunctionInfo[] }
  | { event: "function.state"; id: number; running: boolean }
  | { event: "widget.button"; id: number; state: number }
  | { event: "widget.slider"; id: number; value: number }
  | { event: "widget.speed_dial"; id: number; ms: number; factor: number }
  | { event: "widget.frame"; id: number; page: number }
  | { event: "channels.values"; universe: number; from: number; values: number[] }
  | { event: "project.state"; path: string; dirty: boolean };

export type Command =
  | { cmd: "hello"; token: string; protocol: number }
  | { cmd: "subscribe"; channels: number[]; channels_hz?: number }
  | { cmd: "function.set_status"; id: number; status: "running" | "stopped" | "paused" }
  | { cmd: "widget.press"; id: number }
  | { cmd: "widget.release"; id: number }
  | { cmd: "widget.set_value"; id: number; value: number }
  | { cmd: "widget.preset"; id: number; preset_id: number }
  | { cmd: "widget.speed_dial"; id: number; action: "tap" | "apply" }
  | { cmd: "frame.set_page"; id: number; page: number }
  | { cmd: "grandmaster.set"; value: number }
  | { cmd: "engine.blackout"; on: boolean }
  | { cmd: "engine.stop_all" }
  | { cmd: "engine.set"; mode: EngineMode }
  | { cmd: "engine.load_project"; path: string }
  | { cmd: "engine.save_project" }
  | { cmd: "simpledesk.set_channel"; universe: number; channel: number; value: number }
  | { cmd: "simpledesk.reset"; universe: number; channel?: number }
  | { cmd: "query.state" }
  | { cmd: "query.widgets" }
  | { cmd: "query.functions" }
  | { cmd: "query.channels"; universe: number; from: number; count: number };

export interface ClientHandlers {
  onEvent: (event: Event) => void;
  onStatus: (status: "connecting" | "open" | "closed") => void;
}

/// Conexão com reconexão automática (a UI é a parte frágil; o engine manda).
export class EngineClient {
  private socket: WebSocket | null = null;
  private closed = false;

  constructor(
    private url: string,
    private token: string,
    private handlers: ClientHandlers,
  ) {}

  connect() {
    this.handlers.onStatus("connecting");
    const socket = new WebSocket(this.url);
    this.socket = socket;
    socket.onopen = () => {
      this.handlers.onStatus("open");
      this.send({ cmd: "hello", token: this.token, protocol: 1 });
    };
    socket.onmessage = (message) => {
      try {
        this.handlers.onEvent(JSON.parse(message.data as string) as Event);
      } catch {
        // mensagem inválida: ignora (o servidor só manda JSON).
      }
    };
    socket.onclose = () => {
      this.handlers.onStatus("closed");
      if (!this.closed) {
        setTimeout(() => this.connect(), 1000);
      }
    };
    socket.onerror = () => socket.close();
  }

  send(command: Command) {
    if (this.socket?.readyState === WebSocket.OPEN) {
      this.socket.send(JSON.stringify(command));
    }
  }

  close() {
    this.closed = true;
    this.socket?.close();
  }
}
