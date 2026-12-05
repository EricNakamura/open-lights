//! Regressão dos aceites de interação segura (issues 01/02/04): hotkeys com o
//! foco nos ranges, Espaço em célula rodando, flash preso e o MASTER sem salto.

import { afterEach, describe, expect, it, vi } from "vitest";
import { act } from "react";
import { createRoot } from "react-dom/client";
import type { Command, EngineClient, FixtureInfo } from "../protocol";
import { AppStore } from "../store";
import { ConsoleApp } from "./ConsoleApp";
import { FixtureCard } from "../setup/patch/FixtureCard";
import type { PatchCard } from "../lib/patch";

const roots: Array<ReturnType<typeof createRoot>> = [];

afterEach(() => {
  for (const root of roots.splice(0)) act(() => root.unmount());
  document.body.innerHTML = "";
  vi.restoreAllMocks();
});

function setup() {
  localStorage.clear();
  const sent: Command[] = [];
  const client = { send: (command: Command) => sent.push(command) } as unknown as EngineClient;
  const store = new AppStore();
  store.apply({
    event: "state",
    mode: "operate",
    blackout: false,
    grandmaster: 128,
    global_transition_ms: 0,
    blind: false,
    bpm: 0,
    universes: 1,
    running: [4],
    buttons: [],
    sliders: [{ id: 10, value: 0 }],
    speed_dials: [],
    frames: [],
    project: { path: "", dirty: false },
  });
  store.apply({
    event: "functions.list",
    functions: [
      { id: 0, name: "ABERTURA", kind: "Scene", running: false },
      { id: 4, name: "PISCO A", kind: "RGBMatrix", running: true },
      { id: 7, name: "CUE", kind: "Chaser", running: false },
    ],
  });
  store.apply({
    event: "fixtures.list",
    fixtures: [
      { id: 0, name: "Par 01", universe: 0, address: 0, channels: 7, mode: "7ch", manufacturer: "G", model: "Par" },
      { id: 1, name: "Par 02", universe: 0, address: 7, channels: 7, mode: "7ch", manufacturer: "G", model: "Par" },
    ],
  });
  store.apply({
    event: "groups.list",
    groups: [{ id: 0, name: "FRONTAL", fixtures: [0, 1], size: { x: 2, y: 1 }, master: 255 }],
  });
  store.apply({
    event: "scene.state",
    id: 0,
    name: "ABERTURA",
    fade_in: 3500,
    fade_out: 0,
    duration: 0,
    values: [],
  });
  const container = document.createElement("div");
  document.body.append(container);
  const root = createRoot(container);
  roots.push(root);
  act(() => root.render(<ConsoleApp store={store} client={client} />));
  return { container, sent, store };
}

function button(container: HTMLElement, text: string): HTMLElement {
  const found = [...container.querySelectorAll("button")].find(
    (item) => item.textContent === text,
  );
  if (!found) throw new Error(`botão não encontrado: ${text}`);
  return found as HTMLElement;
}

function key(target: EventTarget, value: string, init: KeyboardEventInit = {}) {
  const event = new KeyboardEvent("keydown", {
    key: value,
    bubbles: true,
    cancelable: true,
    ...init,
  });
  act(() => target.dispatchEvent(event));
  return event;
}

function rect(width: number, height: number): DOMRect {
  return {
    left: 0,
    top: 0,
    right: width,
    bottom: height,
    width,
    height,
    x: 0,
    y: 0,
    toJSON: () => ({}),
  } as DOMRect;
}

function pointer(
  target: EventTarget,
  type: string,
  init: { clientX?: number; clientY?: number } = {},
) {
  act(() =>
    target.dispatchEvent(
      new PointerEvent(type, { bubbles: true, cancelable: true, pointerId: 1, ...init }),
    ),
  );
}

describe("interação segura · hotkeys (issue 01)", () => {
  it("STORE armado: Esc desarma e o banner do LIVE some (issue 11)", () => {
    const { container } = setup();
    act(() => key(document.body, "s"));
    expect(button(container, "Store").className).toContain("border-edit");
    const banner = container.querySelector('[aria-label="STORE armado"]');
    expect(banner).not.toBeNull();
    act(() => key(document.body, "Escape"));
    expect(container.querySelector('[aria-label="STORE armado"]')).toBeNull();
    expect(button(container, "Store").className).not.toContain("border-edit");
  });

  it("foco no range do MASTER não mata s/1/F1 e Espaço não ativa botão focado", () => {
    const { container, sent } = setup();
    const master = container.querySelector('input[aria-label="Master"]') as HTMLInputElement;
    act(() => master.focus());

    act(() => key(master, "s"));
    expect(button(container, "Store").className).toContain("border-edit");

    act(() => key(master, "1"));
    expect(sent).toContainEqual({ cmd: "programmer.select", groups: [0], toggle: false });

    act(() => key(master, "F1"));
    expect(sent).toContainEqual({ cmd: "console.fader_flash", slot: 0, active: true });
    act(() =>
      master.dispatchEvent(new KeyboardEvent("keyup", { key: "F1", bubbles: true })),
    );
    expect(sent).toContainEqual({ cmd: "console.fader_flash", slot: 0, active: false });
  });

  it("célula rodando focada: Espaço é Tap Tempo e não desliga a cena", () => {
    const { container, sent } = setup();
    const cell = container.querySelector('[aria-label="Função 02 PISCO A"]') as HTMLElement;
    act(() => cell.focus());
    const now = vi.spyOn(performance, "now").mockReturnValue(1000);

    const first = key(cell, " ");
    expect(first.defaultPrevented).toBe(true);
    expect(sent).not.toContainEqual({ cmd: "function.set_status", id: 4, status: "stopped" });

    now.mockReturnValue(1500);
    act(() => key(cell, " "));
    expect(sent).toContainEqual({ cmd: "engine.set_bpm", bpm: 120 });
    expect(sent).not.toContainEqual({ cmd: "function.set_status", id: 4, status: "stopped" });
  });

  it("cue list focada continua dando GO no Espaço (prioridade)", () => {
    const { container, sent } = setup();
    const cue = container.querySelector('[aria-label="Função 03 CUE"]') as HTMLElement;
    act(() => cue.focus());
    act(() => key(cue, " "));
    expect(sent).toContainEqual({ cmd: "function.set_status", id: 7, status: "running" });
  });

  it("digitar em campo de texto continua bloqueando os verbos", () => {
    const { container, sent } = setup();
    const bpm = container.querySelector('input[aria-label="BPM"]') as HTMLInputElement;
    act(() => bpm.focus());
    act(() => key(bpm, "s"));
    act(() => key(bpm, "1"));
    expect(button(container, "Store").className).not.toContain("border-edit");
    expect(sent).not.toContainEqual({ cmd: "programmer.select", groups: [0], toggle: false });
  });
});

describe("interação segura · flash preso (issue 02)", () => {
  it("repeat no FLASH de grupo não regrava 255 como valor anterior", () => {
    const { container, sent, store } = setup();
    act(() => store.apply({ event: "group.master", id: 0, value: 128 }));
    const flash = button(container, "Flash");

    act(() => key(flash, "Enter"));
    // O engine echo do primeiro toque re-renderiza o grupo em 255.
    act(() => store.apply({ event: "group.master", id: 0, value: 255 }));
    act(() => key(flash, "Enter", { repeat: true }));
    act(() =>
      flash.dispatchEvent(new KeyboardEvent("keyup", { key: "Enter", bubbles: true })),
    );

    const values = sent
      .filter((command) => command.cmd === "group.set_master")
      .map((command) => (command as { value: number }).value);
    expect(values).toEqual([255, 128]);
  });

  it("blur no meio do gesto libera o FLASH de grupo e zera a guarda", () => {
    const { container, sent, store } = setup();
    act(() => store.apply({ event: "group.master", id: 0, value: 128 }));
    const flash = button(container, "Flash");

    act(() => key(flash, "Enter"));
    act(() => window.dispatchEvent(new Event("blur")));
    expect(sent).toContainEqual({ cmd: "group.set_master", id: 0, value: 128 });

    // Guarda zerada: o próximo gesto sobe de novo.
    act(() => key(flash, "Enter"));
    expect(sent).toContainEqual({ cmd: "group.set_master", id: 0, value: 255 });
    act(() =>
      flash.dispatchEvent(new KeyboardEvent("keyup", { key: "Enter", bubbles: true })),
    );
  });

  it("blur libera o FLASH de fader e o locate do Testar", () => {
    const { container, sent, store } = setup();
    act(() =>
      store.apply({
        event: "console.list",
        pages: [],
        shortcuts: [],
        faders: [{ slot: 0, function: 0, group: null, mode: "intensity", value: 0 }],
      }),
    );
    act(() => button(container, "Playback").click());
    const flash = button(container, "Flash");

    pointer(flash, "pointerdown");
    expect(sent).toContainEqual({ cmd: "console.fader_flash", slot: 0, active: true });
    act(() => window.dispatchEvent(new Event("blur")));
    expect(sent).toContainEqual({ cmd: "console.fader_flash", slot: 0, active: false });

    // Guarda zerada: o próximo pointerdown volta a acender.
    pointer(flash, "pointerdown");
    expect(
      sent.filter((command) => command.cmd === "console.fader_flash" && command.active),
    ).toHaveLength(2);
  });

  it("blur no meio do Testar do SETUP desliga o fixture.locate", () => {
    const sent: Command[] = [];
    const client = { send: (command: Command) => sent.push(command) } as unknown as EngineClient;
    const fixture: FixtureInfo = {
      id: 0,
      name: "Par 01",
      universe: 0,
      address: 0,
      channels: 7,
      mode: "7ch",
      manufacturer: "G",
      model: "Par",
    };
    const card: PatchCard = {
      key: "u0-f0",
      universe: 0,
      model: "Par",
      manufacturer: "G",
      mode: "7ch",
      start: 0,
      end: 6,
      fixtures: [fixture],
    };
    const container = document.createElement("div");
    document.body.append(container);
    const root = createRoot(container);
    roots.push(root);
    act(() =>
      root.render(
        <FixtureCard
          card={card}
          group={null}
          expanded
          conflicted={false}
          onToggle={() => {}}
          onDip={() => {}}
          onReplace={() => {}}
          locate={[]}
          client={client}
        />,
      ),
    );
    const test = container.querySelector('[aria-label="Testar unidade 1"]') as HTMLElement;

    pointer(test, "pointerdown");
    expect(sent).toContainEqual({ cmd: "fixture.locate", fixtures: [0], on: true });
    act(() => window.dispatchEvent(new Event("blur")));
    expect(sent).toContainEqual({ cmd: "fixture.locate", fixtures: [0], on: false });

    pointer(test, "pointerdown");
    expect(
      sent.filter((command) => command.cmd === "fixture.locate" && command.on),
    ).toHaveLength(2);
  });
});

describe("interação segura · MASTER sem salto (issue 04)", () => {
  it("clique no trilho não emite; arrastar o thumb e o teclado emitem", () => {
    const { container, sent } = setup();
    const master = container.querySelector('input[aria-label="Master"]') as HTMLInputElement;
    master.getBoundingClientRect = () => rect(200, 34);

    // Centro do thumb em 50% (grandmaster 128) = x 100; o trilho em x 10 não move.
    pointer(master, "pointerdown", { clientX: 10, clientY: 17 });
    pointer(master, "pointerup", { clientX: 10, clientY: 17 });
    expect(sent).not.toContainEqual({ cmd: "grandmaster.set", value: expect.anything() });

    // Pegou o thumb e arrastou +50 px num trilho de 200 px → 128 + 63,75.
    pointer(master, "pointerdown", { clientX: 100, clientY: 17 });
    pointer(master, "pointermove", { clientX: 150, clientY: 17 });
    pointer(master, "pointerup", { clientX: 150, clientY: 17 });
    expect(sent).toContainEqual({ cmd: "grandmaster.set", value: 192 });

    // Teclado/acessibilidade continua passando pelo onChange nativo.
    const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
    act(() => {
      setter.call(master, "64");
      master.dispatchEvent(new Event("input", { bubbles: true }));
    });
    expect(sent).toContainEqual({ cmd: "grandmaster.set", value: 64 });
  });

  it("fader de playback não salta no clique do trilho; arraste emite", () => {
    const { container, sent, store } = setup();
    act(() =>
      store.apply({
        event: "console.list",
        pages: [],
        shortcuts: [],
        faders: [{ slot: 0, function: 0, group: null, mode: "intensity", value: 0 }],
      }),
    );
    act(() => button(container, "Playback").click());
    const fader = container.querySelector(
      'input[aria-label="Fader 1 ABERTURA nível"]',
    ) as HTMLInputElement;
    fader.getBoundingClientRect = () => rect(28, 200);

    // Valor 0 → thumb no fundo (y 200); clique no topo do trilho não move.
    pointer(fader, "pointerdown", { clientX: 14, clientY: 20 });
    pointer(fader, "pointerup", { clientX: 14, clientY: 20 });
    expect(sent).not.toContainEqual({ cmd: "console.fader_value", slot: 0, value: 255 });

    pointer(fader, "pointerdown", { clientX: 14, clientY: 200 });
    pointer(fader, "pointermove", { clientX: 14, clientY: 100 });
    pointer(fader, "pointerup", { clientX: 14, clientY: 100 });
    expect(sent).toContainEqual({ cmd: "console.fader_value", slot: 0, value: 128 });
  });
});
