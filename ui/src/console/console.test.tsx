//! Smoke do shell do console (S0): header, dock, status e os comandos que já
//! existem (MASTER/BLACKOUT). O conteúdo do SHOW/SETUP chega nas fatias S1–S4.

import { describe, expect, it } from "vitest";
import { act } from "react";
import { createRoot } from "react-dom/client";
import type { Command, EngineClient } from "../protocol";
import { AppStore } from "../store";
import { ConsoleApp } from "./ConsoleApp";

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
    blind: false, bpm: 0,
    universes: 1,
    running: [],
    buttons: [],
    sliders: [],
    speed_dials: [],
    frames: [],
    project: { path: "/tmp/Show.qxw", dirty: false },
  });
  const container = document.createElement("div");
  document.body.append(container);
  const root = createRoot(container);
  act(() => root.render(<ConsoleApp store={store} client={client} />));
  return { container, sent, root, store };
}

describe("console (shell S0)", () => {
  it("renderiza header, dock e status com a copy da referência", () => {
    const { container } = setup();
    const text = container.textContent ?? "";
    for (const label of [
      "Setup",
      "Live",
      "Edit",
      "Blackout",
      "MASTER",
      "BPM",
      "Store",
      "Update",
      "Clear",
      "Blind",
    ]) {
      expect(text).toContain(label);
    }
    expect(text).toContain("NENHUM APARELHO SELECIONADO");
    expect(text).toContain("0 SELECIONADOS");
    expect(text).toContain("50%"); // grandmaster 128 → 50%
  });

  it("MASTER emite grandmaster.set e BLACKOUT alterna o blackout", () => {
    const { container, sent } = setup();
    const master = container.querySelector<HTMLInputElement>('input[aria-label="Master"]')!;
    const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
    act(() => {
      setter.call(master, "64");
      master.dispatchEvent(new Event("input", { bubbles: true }));
    });
    expect(sent).toContainEqual({ cmd: "grandmaster.set", value: 64 });

    const blackout = [...container.querySelectorAll("button")].find(
      (button) => button.textContent === "Blackout",
    )!;
    act(() => blackout.click());
    expect(sent).toContainEqual({ cmd: "engine.blackout", on: true });
  });

  it("PANIC confirma em 2 toques e manda engine.stop_all (issue 49)", () => {
    const { container, sent } = setup();
    const panic = [...container.querySelectorAll("button")].find(
      (button) => button.textContent === "Panic",
    )!;
    act(() => panic.click());
    expect(sent).not.toContainEqual({ cmd: "engine.stop_all" }); // 1º toque não para nada

    const confirm = [...container.querySelectorAll("button")].find(
      (button) => button.textContent === "Parar",
    )!;
    act(() => confirm.click());
    expect(sent).toContainEqual({ cmd: "engine.stop_all" });
  });

  it("PANIC cancela sem emitir (issue 49)", () => {
    const { container, sent } = setup();
    const panic = [...container.querySelectorAll("button")].find(
      (button) => button.textContent === "Panic",
    )!;
    act(() => panic.click());
    act(
      () =>
        (
          container.querySelector('button[aria-label="Cancelar panic"]') as HTMLElement
        ).click(),
    );
    expect(container.textContent).not.toContain("Parar tudo?");
    expect(sent).not.toContainEqual({ cmd: "engine.stop_all" });
  });

  it("BPM do header commita no blur, não por tecla (issue 38)", () => {
    const { container, sent } = setup();
    const bpm = container.querySelector('input[aria-label="BPM"]') as HTMLInputElement;
    const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
    act(() => {
      setter.call(bpm, "120");
      bpm.dispatchEvent(new Event("input", { bubbles: true }));
    });
    expect(sent).toEqual([]); // digitar não dispara
    act(() => bpm.dispatchEvent(new FocusEvent("focusout", { bubbles: true })));
    expect(sent).toContainEqual({ cmd: "engine.set_bpm", bpm: 120 });
  });

  it("STORE arma/desarma e o BLIND manda engine.blind", () => {
    const { container, sent, store } = setup();
    const storeButton = [...container.querySelectorAll("button")].find(
      (button) => button.textContent === "Store",
    )!;
    act(() => storeButton.click());
    expect(storeButton.className).toContain("border-edit");

    const blindButton = [...container.querySelectorAll("button")].find(
      (button) => button.textContent === "Blind",
    )!;
    act(() => blindButton.click());
    expect(sent).toContainEqual({ cmd: "engine.blind", on: true });

    act(() =>
      store.apply({
        event: "engine.state",
        mode: "operate",
        blackout: false,
        grandmaster: 128,
        global_transition_ms: 0,
        blind: true,
        bpm: 0,
      }),
    );
    expect(container.textContent).toContain("BLIND ATIVO · NADA VAI PARA A SAÍDA DMX");
    expect(container.textContent).toContain("SAÍDA CONGELADA");
  });

  it("SETUP navega e volta ao SHOW", () => {
    const { container } = setup();
    const setupButton = [...container.querySelectorAll("button")].find(
      (button) => button.textContent === "Setup",
    )!;
    act(() => setupButton.click());
    expect(container.textContent).toContain("← Voltar ao show");

    const back = [...container.querySelectorAll("button")].find(
      (button) => button.textContent?.includes("Voltar ao show"),
    )!;
    act(() => back.click());
    expect(container.textContent).toContain("PLAYBACK · PÁGINA 1");
  });
});
