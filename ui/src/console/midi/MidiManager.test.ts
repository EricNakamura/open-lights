//! E4: WebMIDI Learn — vínculo, aplicação e persistência por projeto (issue 13).

import { describe, expect, it, vi } from "vitest";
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

  it("Learn expira em 5 s, avisa e expõe o tempo restante (issue 13)", () => {
    vi.useFakeTimers();
    try {
      const { midi } = setup();
      let notifications = 0;
      midi.subscribe(() => {
        notifications += 1;
      });

      expect(midi.learn({ kind: "fader", slot: 2 })).toBe(true);
      expect(midi.learning).toEqual({ kind: "fader", slot: 2 });
      expect(midi.learnRemainingMs).toBeGreaterThan(0);

      vi.advanceTimersByTime(5000);
      expect(midi.learning).toBeNull();
      expect(midi.learnExpired).toEqual({ kind: "fader", slot: 2 });
      expect(midi.learnRemainingMs).toBe(0);
      expect(notifications).toBeGreaterThanOrEqual(2);

      midi.dismissNotice();
      expect(midi.learnExpired).toBeNull();
    } finally {
      vi.useRealTimers();
    }
  });

  it("o mapa é do projeto: trocar de show não herda os vínculos", () => {
    const { midi } = setup();
    midi.setProject("/shows/Culto.qxw");
    midi.load("nanoKONTROL");
    midi.learn({ kind: "palette", id: 3 });
    midi.handleMessage([0xb0, 10, 100]);
    expect(midi.bindingFor({ kind: "palette", id: 3 })).toBeTruthy();
    expect(localStorage.getItem("openlights.midi./shows/Culto.qxw.nanoKONTROL")).toContain(
      "palette",
    );

    // Outro show: nenhum vínculo carregado (nem dispara ID antigo).
    midi.setProject("/shows/Ensaio.qxw");
    expect(midi.bindingFor({ kind: "palette", id: 3 })).toBeUndefined();

    // Voltar ao primeiro show devolve o mapa dele.
    midi.learn({ kind: "fader", slot: 0 });
    midi.handleMessage([0xb0, 7, 64]);
    expect(midi.bindingFor({ kind: "fader", slot: 0 })).toBeTruthy();
    midi.setProject("/shows/Culto.qxw");
    expect(midi.bindingFor({ kind: "palette", id: 3 })).toBeTruthy();
    expect(midi.bindingFor({ kind: "fader", slot: 0 })).toBeUndefined();
  });

  it("vínculos órfãos são filtrados e avisados (issue 13)", () => {
    const { midi } = setup();
    midi.setProject("/shows/Culto.qxw");
    midi.load("nanoKONTROL");
    midi.learn({ kind: "palette", id: 3 });
    midi.handleMessage([0xb0, 10, 100]);
    midi.learn({ kind: "function", id: 9 });
    midi.handleMessage([0xb0, 11, 100]);
    midi.learn({ kind: "fader", slot: 1 });
    midi.handleMessage([0xb0, 12, 100]);

    // O show atual só tem a função 4 e a paleta 2 → remove os dois órfãos.
    expect(midi.reconcile([4], [2])).toBe(2);
    expect(midi.reconcileRemoved).toBe(2);
    expect(midi.bindingFor({ kind: "palette", id: 3 })).toBeUndefined();
    expect(midi.bindingFor({ kind: "function", id: 9 })).toBeUndefined();
    expect(midi.bindingFor({ kind: "fader", slot: 1 })).toBeTruthy();
    midi.dismissNotice();
    expect(midi.reconcileRemoved).toBe(0);
  });

  it("mapa antigo (só dispositivo) é sinalizado como de outro show", () => {
    const { midi } = setup();
    localStorage.setItem(
      "openlights.midi.nanoKONTROL",
      JSON.stringify([
        { channel: 0, type: "cc", number: 7, target: { kind: "fader", slot: 0 } },
      ]),
    );
    midi.setProject("/shows/Novo.qxw");
    midi.load("nanoKONTROL");
    expect(midi.bindingFor({ kind: "fader", slot: 0 })).toBeUndefined();
    expect(midi.foreignMap).toBe(true);
    midi.dismissNotice();
    expect(midi.foreignMap).toBe(false);
  });
});
