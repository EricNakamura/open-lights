//! WebMIDI Learn (E4): mapeia CC/Note de um controlador físico para faders,
//! flash pads, paletas, funções (GO) e Tap Tempo. Sem dependência de Rust: o
//! manager fala com o engine pelo mesmo `EngineClient` do console.
//!
//! Persistência: `localStorage` por nome do dispositivo. Se o WebView não
//! expõe `navigator.requestMIDIAccess`, `available` fica `false` e a UI mostra
//! o aviso no StatusBar/ErrorToast.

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
  devices: string[] = [];
  /// Contador de mudanças (Learn/limpar/carregar): a UI usa como snapshot do
  /// `useSyncExternalStore` para redesenhar os badges de MIDI.
  version = 0;
  private access: MIDIAccess | null = null;
  private bindings: MidiBinding[] = [];
  private deviceName = "";
  private learnTarget: MidiTarget | null = null;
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
      this.notify();
      return false;
    }
    try {
      this.access = await navigator.requestMIDIAccess();
      this.available = true;
      this.refreshDevices();
      this.access.onstatechange = () => this.refreshDevices();
      this.notify();
      return true;
    } catch {
      this.available = false;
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

  /// Entra em escuta por 5 s; o próximo CC/Note vira o vínculo do alvo.
  learn(target: MidiTarget): boolean {
    if (!this.available) return false;
    this.learnTarget = target;
    if (this.learnTimer) clearTimeout(this.learnTimer);
    this.learnTimer = setTimeout(() => {
      this.learnTarget = null;
      this.notify();
    }, 5000);
    this.notify();
    return true;
  }

  get learning(): MidiTarget | null {
    return this.learnTarget;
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
        if (this.learnTimer) clearTimeout(this.learnTimer);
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

  private save() {
    if (!this.deviceName) return;
    try {
      localStorage.setItem(
        STORAGE_PREFIX + this.deviceName,
        JSON.stringify(this.bindings),
      );
    } catch {
      /* localStorage cheio/indisponível */
    }
  }

  /// Carrega o perfil do dispositivo (chamado quando o primeiro input aparece).
  load(deviceName: string) {
    this.deviceName = deviceName;
    try {
      const raw = localStorage.getItem(STORAGE_PREFIX + deviceName);
      this.bindings = raw ? (JSON.parse(raw) as MidiBinding[]) : [];
    } catch {
      this.bindings = [];
    }
    this.notify();
  }
}
