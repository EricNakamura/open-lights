import { describe, expect, it } from "vitest";
import { act } from "react";
import { createRoot } from "react-dom/client";
import type { Command, EngineClient } from "../protocol";
import { AppStore } from "../store";
import { Editors } from "./Editors";

function render(element: (state: ReturnType<AppStore["getSnapshot"]>) => React.ReactElement, store: AppStore) {
  const container = document.createElement("div");
  document.body.append(container);
  const root = createRoot(container);
  const draw = () => act(() => root.render(element(store.getSnapshot())));
  draw();
  // Re-renderiza a cada evento do store (como o `useSyncExternalStore` da App).
  store.subscribe(draw);
  return container;
}

function setup() {
  const sent: Command[] = [];
  const client = { send: (command: Command) => sent.push(command) } as unknown as EngineClient;
  const store = new AppStore();
  store.apply({
    event: "state",
    mode: "design", blackout: false, grandmaster: 255, global_transition_ms: 0, blind: false, bpm: 0, universes: 4,
    running: [], buttons: [], sliders: [], speed_dials: [], frames: [],
    project: { path: "/tmp/x.qxw", dirty: false },
  });
  store.apply({
    event: "functions.list",
    functions: [
      { id: 5, name: "MiniLED ON", kind: "Scene", running: false },
      { id: 4, name: "Sine", kind: "RGBMatrix", running: false },
    ],
  });
  store.apply({
    event: "fixtures.list",
    fixtures: [
      { id: 0, name: "F0", universe: 0, address: 0, channels: 6, mode: "6ch", manufacturer: "Generic", model: "MiniLED" },
      { id: 1, name: "F1", universe: 0, address: 16, channels: 6, mode: "6ch", manufacturer: "Generic", model: "MiniLED" },
    ],
  });
  store.apply({
    event: "fixture_defs.list",
    defs: [
      {
        manufacturer: "Generic",
        model: "MiniLED",
        modes: [
          { name: "6ch", channels: 6 },
          { name: "3ch", channels: 3 },
        ],
      },
    ],
  });
  return { client, sent, store };
}

describe("Editores — cenas", () => {
  it("seleciona, grava valor, remove e cria", () => {
    const { client, sent, store } = setup();
    const container = render((state) => <Editors client={client} state={state} />, store);

    // Seleciona a cena 5 → pede query.scene.
    const item = [...container.querySelectorAll(".function-list li")].find(
      (element) => element.textContent?.includes("MiniLED ON"),
    )!;
    act(() => item.dispatchEvent(new MouseEvent("click", { bubbles: true })));
    expect(sent[0]).toEqual({ cmd: "query.scene", id: 5 });
    act(() =>
      store.apply({
        event: "scene.state",
        id: 5, name: "MiniLED ON", fade_in: 0, fade_out: 0, duration: 0,
        values: [{ fixture: 0, channel: 0, value: 255 }],
      }),
    );

    // O grid renderiza as duas fixtures × 6 canais.
    expect(container.querySelectorAll(".scene-fixture").length).toBe(2);
    expect(container.querySelectorAll(".scene-channel").length).toBe(12);
    // O canal 0/0 tem valor 255 (não está "off").
    const first = container.querySelectorAll(".scene-channel")[0];
    expect(first.className).not.toContain("off");
    expect(first.querySelector(".channel-value")!.textContent).toBe("255");

    // Slider do canal 0 da fixture 1 → scene.set_value.
    const range = container.querySelectorAll(".scene-channel input")[6] as HTMLInputElement;
    const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
    act(() => {
      setter.call(range, "42");
      range.dispatchEvent(new Event("input", { bubbles: true }));
    });
    expect(sent[1]).toEqual({ cmd: "scene.set_value", id: 5, fixture: 1, channel: 0, value: 42 });

    // × remove o valor.
    const remove = container.querySelectorAll(".scene-channel button")[0];
    act(() => remove.dispatchEvent(new MouseEvent("click", { bubbles: true })));
    expect(sent[2]).toEqual({ cmd: "scene.remove_value", id: 5, fixture: 0, channel: 0 });

    // Dump do DMX.
    const dump = container.querySelector(".dump-button")!;
    act(() => dump.dispatchEvent(new MouseEvent("click", { bubbles: true })));
    expect(sent[3]).toEqual({
      cmd: "dmxdump.to_scene", name: "MiniLED ON (dump)", nonzero_only: true, universe: 0,
    });

    // Criar cena.
    const input = container.querySelector(".editor-side input") as HTMLInputElement;
    const create = container.querySelector(".editor-side button")!;
    act(() => {
      setter.call(input, "Nova");
      input.dispatchEvent(new Event("input", { bubbles: true }));
    });
    act(() => create.dispatchEvent(new MouseEvent("click", { bubbles: true })));
    expect(sent[4]).toEqual({ cmd: "scene.create", name: "Nova" });
  });
});

describe("Editores — patch", () => {
  it("lista o patch, cria saída Art-Net e edita a fixture", () => {
    const { client, sent, store } = setup();
    const container = render((state) => <Editors client={client} state={state} />, store);
    const patchTab = [...container.querySelectorAll(".tabs button")].find(
      (element) => element.textContent === "Patch",
    )!;
    act(() => patchTab.dispatchEvent(new MouseEvent("click", { bubbles: true })));
    expect(sent).toContainEqual({ cmd: "query.patch" });

    act(() =>
      store.apply({
        event: "patch.list",
        universes: [
          { universe: 0, name: "Universe 1", plugin: null, output_ip: null, output_uni: null, transmit_mode: null },
        ],
      }),
    );
    // Sem plugin: botão oferece criar o patch Art-Net.
    const patchButton = [...container.querySelectorAll(".patch button")].find(
      (element) => element.textContent === "patch Art-Net",
    )!;
    act(() => patchButton.dispatchEvent(new MouseEvent("click", { bubbles: true })));
    expect(sent).toContainEqual({ cmd: "patch.set_output", universe: 0 });

    // IP de saída: grava pelo blur (primeiro campo da tabela de saída).
    act(() =>
      store.apply({
        event: "patch.list",
        universes: [
          { universe: 0, name: "Universe 1", plugin: "ArtNet", output_ip: null, output_uni: null, transmit_mode: "Full" },
        ],
      }),
    );
    const ip = container.querySelector(".patch-field") as HTMLInputElement;
    const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
    act(() => {
      setter.call(ip, "192.168.0.50");
      ip.dispatchEvent(new Event("input", { bubbles: true }));
      ip.dispatchEvent(new FocusEvent("focusout", { bubbles: true }));
    });
    expect(sent).toContainEqual({
      cmd: "patch.set_output", universe: 0, output_ip: "192.168.0.50",
    });

    // Nome da fixture 0 (primeiro campo da tabela de fixtures).
    const fields = container.querySelectorAll(".patch-field");
    const name = fields[fields.length - 6] as HTMLInputElement; // 4 campos de saída + 1 por linha de fixture ×2
    act(() => {
      setter.call(name, "F0 renomeada");
      name.dispatchEvent(new Event("input", { bubbles: true }));
      name.dispatchEvent(new FocusEvent("focusout", { bubbles: true }));
    });
    expect(sent).toContainEqual({ cmd: "fixture.set_patch", id: 0, name: "F0 renomeada" });

    // Modo da fixture 0 (select com os modos da definição).
    const modeSelect = container.querySelectorAll(".fixture-mode")[0] as HTMLSelectElement;
    const selectSetter = Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, "value")!.set!;
    act(() => {
      selectSetter.call(modeSelect, "3ch");
      modeSelect.dispatchEvent(new Event("change", { bubbles: true }));
    });
    expect(sent).toContainEqual({ cmd: "fixture.set_mode", id: 0, mode: "3ch" });

    // Apagar fixture 1 (com confirm liberado).
    const originalConfirm = window.confirm;
    window.confirm = () => true;
    const deleteButton = [...container.querySelectorAll("tbody button")].find(
      (element) => element.textContent === "×",
    )!;
    act(() => deleteButton.dispatchEvent(new MouseEvent("click", { bubbles: true })));
    window.confirm = originalConfirm;
    expect(sent).toContainEqual({ cmd: "fixture.delete", id: 0 });

    // Adicionar fixture: padrões = primeira definição/modo, universo 1, endereço 1.
    const addButton = [...container.querySelectorAll(".add-fixture button")][0];
    act(() => addButton.dispatchEvent(new MouseEvent("click", { bubbles: true })));
    expect(sent).toContainEqual({
      cmd: "fixture.add",
      manufacturer: "Generic",
      model: "MiniLED",
      mode: "6ch",
      universe: 0,
      address: 0,
      name: "",
    });
  });
});

describe("Editores — matrizes", () => {
  it("muda modo/ordem/cores e pede preview", () => {
    const { client, sent, store } = setup();
    const container = render((state) => <Editors client={client} state={state} />, store);
    const matrixTab = [...container.querySelectorAll(".tabs button")].find(
      (element) => element.textContent === "Matrizes",
    )!;
    act(() => matrixTab.dispatchEvent(new MouseEvent("click", { bubbles: true })));

    const item = [...container.querySelectorAll(".function-list li")].find(
      (element) => element.textContent?.includes("Sine"),
    )!;
    act(() => item.dispatchEvent(new MouseEvent("click", { bubbles: true })));
    expect(sent[0]).toEqual({ cmd: "query.rgbmatrix", id: 4 });
    act(() =>
      store.apply({
        event: "rgbmatrix.state",
        id: 4, name: "Sine", fade_in: 550, fade_out: 860, duration: 818, tempo: "Time", speed_multiplier: 0.9,
        blend_mode: "subtractive", control_mode: "dimmer", fixture_group: 0, run_order: "loop",
        backward: false,
        colors: [{ index: 0, argb: 0xffffffff }],
        properties: [{ name: "resolution", value: "12" }],
      }),
    );

    const modeSelect = [...container.querySelectorAll("select")][0] as HTMLSelectElement;
    const setter = Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, "value")!.set!;
    act(() => {
      setter.call(modeSelect, "rgb");
      modeSelect.dispatchEvent(new Event("change", { bubbles: true }));
    });
    expect(sent).toContainEqual({ cmd: "rgbmatrix.set_option", id: 4, tag: "ControlMode", value: "Rgb" });

    const orderSelect = [...container.querySelectorAll("select")][1] as HTMLSelectElement;
    act(() => {
      setter.call(orderSelect, "ping_pong");
      orderSelect.dispatchEvent(new Event("change", { bubbles: true }));
    });
    expect(sent).toContainEqual({ cmd: "rgbmatrix.set_option", id: 4, tag: "RunOrder", value: "PingPong" });

    const blendSelect = [...container.querySelectorAll("select")][2] as HTMLSelectElement;
    act(() => {
      setter.call(blendSelect, "normal");
      blendSelect.dispatchEvent(new Event("change", { bubbles: true }));
    });
    expect(sent).toContainEqual({ cmd: "rgbmatrix.set_option", id: 4, tag: "BlendMode", value: "Normal" });

    // A propriedade do script aparece e grava pelo blur.
    const property = [...container.querySelectorAll(".properties input")][0] as HTMLInputElement;
    const inputSetter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
    act(() => {
      inputSetter.call(property, "24");
      property.dispatchEvent(new Event("input", { bubbles: true }));
      property.dispatchEvent(new FocusEvent("focusout", { bubbles: true })); // React 19 → onBlur
    });
    expect(sent).toContainEqual({
      cmd: "rgbmatrix.set_property", id: 4, name: "resolution", value: "24",
    });
  });
});
