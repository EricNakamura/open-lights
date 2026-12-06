//! Painel do cue list (issue 05): transporte com lead real, arraste para
//! reordenar, drop de cena substituindo, barra de tempos, batidas e captura do
//! programmer — montado direto, sem o SETUP.

import { describe, expect, it } from "vitest";
import { act } from "react";
import { createRoot } from "react-dom/client";
import type { Command, EngineClient, FunctionInfo, ProgrammerValue } from "../../protocol";
import { AppStore } from "../../store";
import { ChaserEditor } from "./ChaserEditor";

const FUNCTIONS: FunctionInfo[] = [
  { id: 2, name: "Cena A", kind: "Scene", running: false },
  { id: 3, name: "Cena B", kind: "Scene", running: false },
  { id: 10, name: "Cue", kind: "Chaser", running: false },
];

function setup({
  tempo = "Time",
  lead = -1,
  running = false,
  bpm = 0,
  values = [],
  steps = [
    { scene: 2, name: "Cena A", fade_in: 250, hold: 500, fade_out: 250 },
    { scene: 3, name: "Cena B", fade_in: 0, hold: 1000, fade_out: 0 },
  ],
}: {
  tempo?: "Time" | "Beats";
  lead?: number;
  running?: boolean;
  bpm?: number;
  values?: ProgrammerValue[];
  steps?: { scene: number; name: string; fade_in: number; hold: number; fade_out: number }[];
} = {}) {
  const sent: Command[] = [];
  const client = { send: (command: Command) => sent.push(command) } as unknown as EngineClient;
  const store = new AppStore();
  store.apply({
    event: "state",
    mode: "operate",
    blackout: false,
    grandmaster: 255,
    global_transition_ms: 0,
    blind: false,
    bpm,
    universes: 1,
    running: running ? [10] : [],
    buttons: [],
    sliders: [],
    speed_dials: [],
    frames: [],
    project: { path: "", dirty: false },
  });
  store.apply({
    event: "functions.list",
    functions: FUNCTIONS.map((fn) => (fn.id === 10 ? { ...fn, running } : fn)),
  });
  if (values.length > 0) {
    store.apply({
      event: "programmer.state",
      selection: [],
      values,
      origin: null,
      blind: false,
      fixture_values: [],
    });
  }
  store.apply({
    event: "chaser.state",
    id: 10,
    name: "Cue",
    fade_in: 0,
    fade_out: 0,
    duration: 1000,
    fade_in_mode: "Common",
    fade_out_mode: "Common",
    duration_mode: "Common",
    direction: "Forward",
    run_order: "Loop",
    tempo,
    lead,
    steps,
  });
  const container = document.createElement("div");
  document.body.append(container);
  const root = createRoot(container);
  act(() => root.render(<ChaserEditor id={10} store={store} client={client} onClose={() => {}} />));
  return { container, sent, store, root };
}

function click(container: HTMLElement, label: string) {
  const element = container.querySelector(`[aria-label="${label}"]`) as HTMLElement | null;
  if (!element) throw new Error(`não encontrado: ${label}`);
  act(() => element.click());
}

function drop(container: HTMLElement, label: string, types: string[], data: string) {
  const event = new Event("drop", { bubbles: true, cancelable: true });
  Object.defineProperty(event, "dataTransfer", {
    value: { types, getData: () => data, dropEffect: "copy" },
  });
  const target = container.querySelector(`[aria-label="${label}"]`) as HTMLElement | null;
  if (!target) throw new Error(`não encontrado: ${label}`);
  act(() => target.dispatchEvent(event));
}

function setNumber(container: HTMLElement, label: string, value: string) {
  const input = container.querySelector(`[aria-label="${label}"]`) as HTMLInputElement | null;
  if (!input) throw new Error(`não encontrado: ${label}`);
  const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
  act(() => {
    input.focus();
    setter.call(input, value);
    input.dispatchEvent(new Event("input", { bubbles: true }));
    input.blur();
  });
}

describe("cue list em painel", () => {
  it("transporte usa o lead real e envia chaser.goto", () => {
    const { container, sent, root } = setup({ lead: 0, running: true });
    expect(container.textContent).toContain("PASSO 01 / 02");
    expect(container.querySelector('[aria-label="Passo atual"]')).not.toBeNull();

    click(container, "GO");
    expect(sent).toContainEqual({ cmd: "chaser.goto", id: 10, index: 0 });
    click(container, "Passo anterior");
    expect(sent).toContainEqual({ cmd: "chaser.goto", id: 10, index: 0 });
    click(container, "Próximo passo");
    expect(sent).toContainEqual({ cmd: "chaser.goto", id: 10, index: 1 });
    click(container, "Parar cue list");
    expect(sent).toContainEqual({ cmd: "function.set_status", id: 10, status: "stopped" });

    root.unmount();
  });

  it("parado mostra PARADO; arrastar um passo reordena via chaser.move_step", () => {
    const { container, sent, root } = setup();
    expect(container.textContent).toContain("PARADO");
    expect(container.textContent).not.toContain("PASSO 01 / 02");

    drop(container, "Passo 2", ["application/x-openlights-chaser-step"], "0");
    expect(sent).toContainEqual({ cmd: "chaser.move_step", id: 10, from: 0, to: 1 });

    root.unmount();
  });

  it("soltar uma cena sobre um passo substitui a cena (sem select)", () => {
    const { container, sent, root } = setup();
    drop(container, "Passo 1", ["application/x-openlights-scene"], "3");
    expect(sent).toContainEqual({ cmd: "chaser.set_step", id: 10, index: 0, scene: 3 });

    // Soltar no vão antes do passo 2 continua inserindo (índice).
    drop(container, "Inserir cena no passo 2", ["application/x-openlights-scene"], "3");
    expect(sent).toContainEqual({ cmd: "chaser.add_step", id: 10, scene: 3, index: 1 });

    root.unmount();
  });

  it("barra proporcional aos tempos e duração efetiva em Batidas", () => {
    const { container, root } = setup({ tempo: "Beats", bpm: 120 });
    const bar = container.querySelector('[aria-label="Tempos do passo 1"]')!;
    const widths = [...bar.querySelectorAll("[data-part]")].map(
      (part) => (part as HTMLElement).style.width,
    );
    expect(widths).toEqual(["25%", "50%", "25%"]);
    // 1000 milésimos de batida a 120 BPM = 500 ms; Hold 500 = 250 ms.
    expect(container.textContent).toContain("Duração efetiva ≈ 500 ms");
    expect(container.textContent).toContain("Hold ≈ 250 ms");

    root.unmount();
  });

  it("em Batidas os campos comuns e do passo mostram e enviam batidas (issue 10)", () => {
    const { container, sent, root } = setup({
      tempo: "Beats",
      bpm: 120,
      steps: [{ scene: 2, name: "Cena A", fade_in: 250, hold: 500, fade_out: 250 }],
    });
    expect(container.textContent).toContain("batidas");

    setNumber(container, "FadeIn do passo 1", "2");
    expect(sent).toContainEqual({
      cmd: "chaser.set_step",
      id: 10,
      index: 0,
      fade_in: 2000,
    });
    setNumber(container, "Hold do passo 1", "2");
    expect(sent).toContainEqual({
      cmd: "chaser.set_step",
      id: 10,
      index: 0,
      hold: 2000,
    });
    setNumber(container, "FadeOut do passo 1", "0.5");
    expect(sent).toContainEqual({
      cmd: "chaser.set_step",
      id: 10,
      index: 0,
      fade_out: 500,
    });

    setNumber(container, "FadeIn", "1");
    expect(sent).toContainEqual({
      cmd: "chaser.set_property",
      id: 10,
      property: "fade_in",
      value: "1000",
    });
    setNumber(container, "Duração", "2");
    expect(sent).toContainEqual({
      cmd: "chaser.set_property",
      id: 10,
      property: "duration",
      value: "2000",
    });
    setNumber(container, "FadeOut", "0.5");
    expect(sent).toContainEqual({
      cmd: "chaser.set_property",
      id: 10,
      property: "fade_out",
      value: "500",
    });

    root.unmount();
  });

  it("em Tempo os campos continuam em ms (issue 10)", () => {
    const { container, sent, root } = setup({ tempo: "Time" });
    expect(container.textContent).toContain("ms");
    setNumber(container, "FadeIn do passo 1", "300");
    expect(sent).toContainEqual({
      cmd: "chaser.set_step",
      id: 10,
      index: 0,
      fade_in: 300,
    });
    setNumber(container, "FadeIn", "400");
    expect(sent).toContainEqual({
      cmd: "chaser.set_property",
      id: 10,
      property: "fade_in",
      value: "400",
    });
    root.unmount();
  });

  it("captura do programmer: STORE e o passo entra no fim no próximo functions.list", () => {
    const { container, sent, store, root } = setup({
      values: [{ fixture: 0, channel: 1, value: 255 }],
    });
    click(container, "Capturar do programmer");
    expect(sent).toContainEqual({ cmd: "programmer.store", name: "Captura 03" });

    act(() =>
      store.apply({
        event: "functions.list",
        functions: [...FUNCTIONS, { id: 7, name: "Captura 03", kind: "Scene", running: false }],
      }),
    );
    expect(sent).toContainEqual({ cmd: "chaser.add_step", id: 10, scene: 7 });

    root.unmount();
  });

  it("captura fica desabilitada com o programmer vazio", () => {
    const { container, root } = setup();
    const capture = container.querySelector(
      '[aria-label="Capturar do programmer"]',
    ) as HTMLButtonElement;
    expect(capture.disabled).toBe(true);
    root.unmount();
  });
});
