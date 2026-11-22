import { describe, expect, it } from "vitest";
import { act } from "react";
import { createRoot } from "react-dom/client";
import layout from "../fixtures/legacy-layout.json";
import type { Command, EngineClient } from "../protocol";
import { AppStore } from "../store";
import { VirtualConsole } from "./VirtualConsole";
import { SimpleDesk } from "./SimpleDesk";
import { Monitor } from "./Monitor";

function render(element: React.ReactElement) {
  const container = document.createElement("div");
  document.body.append(container);
  const root = createRoot(container);
  act(() => root.render(element));
  return container;
}

function corpusStore() {
  const store = new AppStore();
  store.apply({
    event: "widgets.list",
    width: layout.width,
    height: layout.height,
    widgets: layout.widgets as never,
  });
  store.apply({
    event: "state",
    mode: "operate",
    blackout: false,
    grandmaster: 255,
    global_transition_ms: 0,
    blind: false, bpm: 0,
    universes: 4,
    running: [5],
    buttons: [{ id: 2, value: 255 }],
    sliders: [{ id: 10, value: 127 }],
    speed_dials: [{ id: 9, ms: 818, factor: 1 }],
    frames: [],
    project: { path: "/Users/eric/open-lights/Legacy.qxw", dirty: false },
  });
  return store;
}

describe("VC real do corpus (fixture vinda do engine)", () => {
  it("renderiza 24 widgets com as legendas reais", () => {
    const store = corpusStore();
    const client = { send: () => {} } as unknown as EngineClient;
    const container = render(<VirtualConsole store={store} client={client} />);
    expect(container.querySelectorAll(".button").length).toBe(18);
    expect(container.querySelectorAll(".frame").length).toBe(2);
    expect(container.querySelectorAll(".dial").length).toBe(3);
    expect(container.querySelectorAll(".slider").length).toBe(1);
    const captions = [...container.querySelectorAll(".button")].map((element) => element.textContent);
    expect(captions).toContain("MiniLED ON");
    expect(captions).toContain("White pulse");
    const active = [...container.querySelectorAll(".button")].find(
      (element) => element.textContent === "MiniLED ON",
    )!;
    expect(active.className).toContain("value-active");
    expect(container.querySelector(".dial-value")!.textContent).toBe("818 ms");
    // Corpus real: dial 9 tem 6 presets, dial 20 tem 4 e dial 23 nenhum.
    expect(container.querySelectorAll(".dial-presets button").length).toBe(10);
    const sineDial = container.querySelectorAll(".dial")[0]; // dial 9 vem primeiro
    expect(sineDial.querySelectorAll(".dial-presets button").length).toBe(6);
    expect(sineDial.querySelector("input")!.getAttribute("title")).toBe("Sine");
  });
});

describe("Simple Desk", () => {
  it("assina o universo e escreve por canal", () => {
    const sent: Command[] = [];
    const client = { send: (command: Command) => sent.push(command) } as unknown as EngineClient;
    const store = corpusStore();
    store.apply({ event: "channels.values", universe: 0, from: 0, values: [0, 5, 200] });
    const container = render(<SimpleDesk client={client} state={store.getSnapshot()} />);
    // A tela assina o universo corrente.
    expect(sent[0]).toEqual({ cmd: "subscribe", channels: [0], channels_hz: 25 });
    expect(container.querySelectorAll(".channel").length).toBe(64);

    const range = container.querySelectorAll(".channel input")[2] as HTMLInputElement;
    expect(range.value).toBe("200"); // veio do stream
    const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
    act(() => {
      setter.call(range, "128");
      range.dispatchEvent(new Event("input", { bubbles: true }));
    });
    expect(sent[1]).toEqual({ cmd: "simpledesk.set_channel", universe: 0, channel: 2, value: 128 });
  });
});

describe("Monitor", () => {
  it("mostra os valores DMX e assina o universo", () => {
    const sent: Command[] = [];
    const client = { send: (command: Command) => sent.push(command) } as unknown as EngineClient;
    const store = corpusStore();
    store.apply({ event: "channels.values", universe: 0, from: 0, values: [10, 20, 30] });
    const container = render(<Monitor client={client} state={store.getSnapshot()} />);
    expect(sent[0]).toEqual({ cmd: "subscribe", channels: [0], channels_hz: 25 });
    const cells = [...container.querySelectorAll(".monitor-cell")];
    expect(cells.length).toBe(512);
    expect(cells[1].textContent).toContain("20");
    expect(cells[1].className).toContain("low");
    expect(cells[3].className).toContain("none"); // fora da faixa recebida
  });
});
