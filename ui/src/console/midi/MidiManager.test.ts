//! E4: WebMIDI Learn — vínculo, aplicação e persistência por dispositivo.

import { describe, expect, it } from "vitest";
import type { Command, EngineClient } from "../../protocol";
import { MidiManager } from "./MidiManager";

function setup() {
  localStorage.clear();
  const sent: Command[] = [];
  let taps = 0;
  const client = { send: (command: Command) => sent.push(command) } as unknown as EngineClient;
  const midi = new MidiManager(client, () => {
    taps += 1;
  });
  midi.available = true;
  return { sent, midi, taps: () => taps };
}

describe("MidiManager", () => {
  it("aprende CC e mapeia 0..127 → 0..255 no fader", () => {
    const { sent, midi } = setup();
    expect(midi.learn({ kind: "fader", slot: 2 })).toBe(true);
    midi.handleMessage([0xb0, 7, 64]);
    expect(midi.bindingFor({ kind: "fader", slot: 2 })).toMatchObject({
      channel: 0,
      type: "cc",
      number: 7,
    });
    midi.handleMessage([0xb0, 7, 127]);
    expect(sent).toContainEqual({ cmd: "console.fader_value", slot: 2, value: 255 });
  });

  it("Note On/Off aciona o flash e o GO", () => {
    const { sent, midi } = setup();
    midi.learn({ kind: "flash", slot: 0 });
    midi.handleMessage([0x90, 36, 127]); // aprende
    midi.handleMessage([0x90, 36, 127]); // liga
    midi.handleMessage([0x80, 36, 0]); // desliga
    expect(sent).toContainEqual({ cmd: "console.fader_flash", slot: 0, active: true });
    expect(sent).toContainEqual({ cmd: "console.fader_flash", slot: 0, active: false });

    midi.learn({ kind: "function", id: 4 });
    midi.handleMessage([0x90, 40, 127]); // aprende
    midi.handleMessage([0x90, 40, 127]); // GO
    expect(sent).toContainEqual({ cmd: "function.set_status", id: 4, status: "running" });
  });

  it("paleta e tap tempo", () => {
    const { sent, midi, taps } = setup();
    midi.learn({ kind: "palette", id: 3 });
    midi.handleMessage([0xb0, 10, 100]); // aprende
    midi.handleMessage([0xb0, 10, 100]); // aplica
    expect(sent).toContainEqual({ cmd: "palette.apply", palette_id: 3, fade_ms: 0 });

    midi.learn({ kind: "tap" });
    midi.handleMessage([0x90, 50, 127]); // aprende
    midi.handleMessage([0x90, 50, 127]); // tap
    expect(taps()).toBe(1);
  });

  it("limpar remove o vínculo e persiste por dispositivo", () => {
    const { midi } = setup();
    midi.load("nanoKONTROL");
    midi.learn({ kind: "fader", slot: 1 });
    midi.handleMessage([0xb0, 1, 10]);
    expect(midi.bindingFor({ kind: "fader", slot: 1 })).toBeTruthy();
    midi.clear({ kind: "fader", slot: 1 });
    expect(midi.bindingFor({ kind: "fader", slot: 1 })).toBeUndefined();

    // Recarregar o perfil do dispositivo mantém o que foi salvo.
    midi.learn({ kind: "fader", slot: 1 });
    midi.handleMessage([0xb0, 2, 10]);
    const reloaded = new MidiManager({ send: () => {} } as unknown as EngineClient, () => {});
    reloaded.available = true;
    reloaded.load("nanoKONTROL");
    expect(reloaded.bindingFor({ kind: "fader", slot: 1 })).toMatchObject({ number: 2 });
  });
});
