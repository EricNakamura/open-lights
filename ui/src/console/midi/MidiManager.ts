//! WebMIDI Learn (E4): mapeia CC/Note de um controlador físico para faders,
//! flash pads, paletas, funções (GO) e Tap Tempo. Sem dependência de Rust: o
//! manager fala com o engine pelo mesmo `EngineClient` do console.
//!
//! Persistência: `localStorage` por **projeto e dispositivo**
//! (`openlights.midi.<projeto>.<device>`), para o mapa de um show não disparar
//! IDs de outro (issue 13). Se o WebView não expõe
//! `navigator.requestMIDIAccess`, `available` fica `false` depois de `init` e a
//! UI explica no StatusBar.

import type { EngineClient } from "../../protocol";

export type MidiTarget =
  | { kind: "fader"; slot: number }
  | { kind: "flash"; slot: number }
  | { kind: "palette"; id: number }
  | { kind: "function"; id: number }
  | { kind: "tap" };

export interface MidiBinding {
  channel: number;
  type: "cc" | "note";
  number: number;
  target: MidiTarget;
}

type LearnResult = Omit<MidiBinding, "target">;

const STORAGE_PREFIX = "openlights.midi.";
/// Janela do Learn: o próximo CC/Note vira o vínculo.
export const LEARN_MS = 5000;

function targetKey(target: MidiTarget): string {
  switch (target.kind) {
    case "fader":
      return `fader:${target.slot}`;
    case "flash":
      return `flash:${target.slot}`;
    case "palette":
      return `palette:${target.id}`;
    case "function":
      return `function:${target.id}`;
    case "tap":
      return "tap";
  }
}

export class MidiManager {
  available = false;
  /// `init` terminou (WebMIDI existe ou foi negado) — evita o aviso de
  /// "indisponível" enquanto o acesso ainda está sendo pedido.
  ready = false;
  devices: string[] = [];
  /// Contador de mudanças (Learn/limpar/carregar): a UI usa como snapshot do
  /// `useSyncExternalStore` para redesenhar os badges de MIDI.
  version = 0;
  /// Learn expirado sem vínculo (aviso na UI, issue 13).
  learnExpired: MidiTarget | null = null;
  /// Mapa antigo (chave por dispositivo, sem projeto) encontrado no aparelho.
  foreignMap = false;
  /// Vínculos removidos por apontar para função/paleta inexistente no show.
  reconcileRemoved = 0;
  private access: MIDIAccess | null = null;
  private bindings: MidiBinding[] = [];
  private deviceName = "";
  private project = "";
  private learnTarget: MidiTarget | null = null;
  private learnDeadline = 0;
  private learnTimer: ReturnType<typeof setTimeout> | null = null;
  private listeners = new Set<() => void>();

  constructor(
    private client: EngineClient,
    private onTap: () => void,
  ) {}

  subscribe = (listener: () => void) => {
    this.listeners.add(listener);
    return () => this.listeners.delete(listener);
  };

  private notify() {
    this.version += 1;
    for (const listener of this.listeners) listener();
  }

  async init(): Promise<boolean> {
    if (!("requestMIDIAccess" in navigator)) {
      this.available = false;
      this.ready = true;
      this.notify();
      return false;
    }
    try {
      this.access = await navigator.requestMIDIAccess();
      this.available = true;
      this.refreshDevices();
      this.access.onstatechange = () => this.refreshDevices();
      this.ready = true;
      this.notify();
      return true;
    } catch {
      this.available = false;
      this.ready = true;
      this.notify();
      return false;
    }
  }

  private refreshDevices() {
    if (!this.access) return;
    this.devices = [...this.access.inputs.values()].map((input) => input.name ?? "MIDI");
    for (const input of this.access.inputs.values()) {
      input.onmidimessage = (event) => this.handle(event);
    }
    if (!this.deviceName && this.devices.length > 0) {
      this.load(this.devices[0]);
    }
    this.notify();
  }

  /// Escopa o mapa no projeto aberto; trocar de show recarrega o mapa dele.
  setProject(project: string) {
    if (this.project === project) return;
    this.project = project;
    this.readBindings();
    this.notify();
  }

  /// Entra em escuta por 5 s; o próximo CC/Note vira o vínculo do alvo.
  learn(target: MidiTarget): boolean {
    if (!this.available) return false;
    this.learnTarget = target;
    this.learnExpired = null;
    this.learnDeadline = Date.now() + LEARN_MS;
    if (this.learnTimer) clearTimeout(this.learnTimer);
    this.learnTimer = setTimeout(() => {
      this.learnTimer = null;
      this.learnTarget = null;
      this.learnDeadline = 0;
      this.learnExpired = target;
      this.notify();
    }, LEARN_MS);
    this.notify();
    return true;
  }

  get learning(): MidiTarget | null {
    return this.learnTarget;
  }

  /// Tempo restante do Learn em ms (a UI mostra a contagem).
  get learnRemainingMs(): number {
    return this.learnDeadline === 0 ? 0 : Math.max(0, this.learnDeadline - Date.now());
  }

  cancelLearn() {
    if (this.learnTimer) clearTimeout(this.learnTimer);
    this.learnTimer = null;
    this.learnTarget = null;
    this.learnDeadline = 0;
    this.notify();
  }

  dismissNotice() {
    this.learnExpired = null;
    this.foreignMap = false;
    this.reconcileRemoved = 0;
    this.notify();
  }

  /// Vínculo de um alvo, se houver.
  bindingFor(target: MidiTarget): MidiBinding | undefined {
    const key = targetKey(target);
    return this.bindings.find((binding) => targetKey(binding.target) === key);
  }

  clear(target: MidiTarget) {
    const key = targetKey(target);
    this.bindings = this.bindings.filter((binding) => targetKey(binding.target) !== key);
    this.save();
    this.notify();
  }

  /// Remove vínculos que apontam para funções/paletas ausentes no show atual.
  reconcile(functionIds: number[], paletteIds: number[]): number {
    const functions = new Set(functionIds);
    const palettes = new Set(paletteIds);
    const before = this.bindings.length;
    this.bindings = this.bindings.filter((binding) => {
      if (binding.target.kind === "function") return functions.has(binding.target.id);
      if (binding.target.kind === "palette") return palettes.has(binding.target.id);
      return true;
    });
    const removed = before - this.bindings.length;
    if (removed > 0) {
      this.reconcileRemoved += removed;
      this.save();
      this.notify();
    }
    return removed;
  }

  /// Entrada de teste/uso externo (o WebMIDI chama `handle`).
  handleMessage(data: Uint8Array | number[]) {
    this.handle({ data: Uint8Array.from(data) } as MIDIMessageEvent);
  }

  private handle(event: MIDIMessageEvent) {
    const data = event.data;
    if (!data || data.length < 3) return;
    const status = data[0] & 0xf0;
    const channel = data[0] & 0x0f;
    const number = data[1];
    const value = data[2];

    if (this.learnTarget) {
      if (status === 0x90 || status === 0xb0) {
        const type: LearnResult["type"] = status === 0x90 && value > 0 ? "note" : "cc";
        this.bindings = this.bindings.filter(
          (binding) => targetKey(binding.target) !== targetKey(this.learnTarget!),
        );
        this.bindings.push({ channel, type, number, target: this.learnTarget });
        this.learnTarget = null;
        this.learnDeadline = 0;
        this.learnExpired = null;
        if (this.learnTimer) clearTimeout(this.learnTimer);
        this.learnTimer = null;
        this.save();
        this.notify();
        return;
      }
    }

    const binding = this.bindings.find(
      (candidate) => candidate.channel === channel && candidate.number === number,
    );
    if (!binding) return;
    const isNote = status === 0x90 || status === 0x80;
    if (binding.type === "note" && !isNote) return;
    if (binding.type === "cc" && status !== 0xb0) return;
    this.apply(binding.target, value, status === 0x80 || (status === 0x90 && value === 0));
  }

  private apply(target: MidiTarget, value: number, off: boolean) {
    switch (target.kind) {
      case "fader":
        this.client.send({
          cmd: "console.fader_value",
          slot: target.slot,
          value: Math.round((value / 127) * 255),
        });
        return;
      case "flash":
        this.client.send({
          cmd: "console.fader_flash",
          slot: target.slot,
          active: !off,
        });
        return;
      case "palette":
        this.client.send({
          cmd: "palette.apply",
          palette_id: target.id,
          fade_ms: 0,
        });
        return;
      case "function":
        this.client.send({
          cmd: "function.set_status",
          id: target.id,
          status: off ? "stopped" : "running",
        });
        return;
      case "tap":
        if (!off) this.onTap();
        return;
    }
  }

  /// `openlights.midi.<projeto>.<device>` — o mapa é do show, não do aparelho.
  private storageKey(): string {
    return `${STORAGE_PREFIX}${this.project || "default"}.${this.deviceName}`;
  }

  private readBindings() {
    this.reconcileRemoved = 0;
    this.foreignMap = false;
    if (!this.deviceName) {
      this.bindings = [];
      return;
    }
    try {
      const raw = localStorage.getItem(this.storageKey());
      this.bindings = raw ? (JSON.parse(raw) as MidiBinding[]) : [];
      if (!raw) {
        // Chave antiga (só dispositivo): o mapa veio de outro show; não aplica.
        const legacy = localStorage.getItem(STORAGE_PREFIX + this.deviceName);
        const parsed = legacy ? (JSON.parse(legacy) as MidiBinding[]) : [];
        this.foreignMap = parsed.length > 0;
      }
    } catch {
      this.bindings = [];
    }
  }

  private save() {
    if (!this.deviceName) return;
    try {
      localStorage.setItem(this.storageKey(), JSON.stringify(this.bindings));
    } catch {
      /* localStorage cheio/indisponível */
    }
  }

  /// Carrega o perfil do dispositivo no projeto atual.
  load(deviceName: string) {
    this.deviceName = deviceName;
    this.readBindings();
    this.notify();
  }
}
