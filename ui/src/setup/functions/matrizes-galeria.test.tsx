//! SETUP › Funções › Matrizes: grupos elegíveis, galeria grupo × script,
//! idempotência (criar/reusar), prévia e vínculo à célula.

import { describe, expect, it, vi } from "vitest";
import { act } from "react";
import { createRoot } from "react-dom/client";
import type { Command, EngineClient, GroupInfo } from "../../protocol";
import { AppStore } from "../../store";
import { SetupScreen } from "../SetupScreen";
import { MatrixGallery } from "./MatrixGallery";

const GROUPS: GroupInfo[] = [
  { id: 0, name: "Piso", fixtures: [0, 1], size: { x: 2, y: 1 }, master: 255, matrix: true },
  { id: 1, name: "Palco", fixtures: [2], size: { x: 1, y: 1 }, master: 255, matrix: false },
];

const MATRIX = {
  id: 4,
  name: "Piso · Onda",
  group: 0,
  script: "Onda",
};

function setup() {
  const sent: Command[] = [];
  const client = { send: (command: Command) => sent.push(command) } as unknown as EngineClient;
  const store = new AppStore();
  store.apply({ event: "groups.list", groups: GROUPS });
  store.apply({
    event: "functions.list",
    functions: [{ id: 0, name: "ABERTURA", kind: "Scene", running: false }],
  });
  store.apply({
    event: "console.list",
    pages: [{ id: 0, name: "Matrizes", cells: [] }],
    shortcuts: [],
    faders: [],
  });
  const container = document.createElement("div");
  document.body.append(container);
  const root = createRoot(container);
  act(() => root.render(<MatrixGallery store={store} client={client} />));
  return { container, sent, store };
}

function button(container: HTMLElement, text: string): HTMLButtonElement {
  const found = [...container.querySelectorAll("button")].find(
    (item) => item.textContent?.trim() === text,
  );
  if (!found) throw new Error(`botão não encontrado: ${text}`);
  return found;
}

function buttonContaining(container: HTMLElement, text: string): HTMLButtonElement {
  const found = [...container.querySelectorAll("button")].find((item) =>
    item.textContent?.includes(text),
  );
  if (!found) throw new Error(`botão não encontrado: ${text}`);
  return found;
}

function matrixState(store: AppStore) {
  act(() =>
    store.apply({
      event: "rgbmatrix.state",
      id: 4,
      name: "Piso · Onda",
      fade_in: 0,
      fade_out: 0,
      duration: 1000,
      tempo: "Time",
      speed_multiplier: 1,
      blend_mode: "normal",
      control_mode: "rgb",
      fixture_group: 0,
      run_order: "loop",
      backward: false,
      colors: [{ index: 0, argb: 0xffffffff }],
      properties: [{ name: "resolution", value: "24" }],
    }),
  );
  act(() =>
    store.apply({
      event: "rgbmatrix.map",
      id: 4,
      phase: 0.25,
      width: 2,
      height: 1,
      pixels: [0xffff0000, 0xff00ff00],
    }),
  );
}

describe("SETUP · Funções · Matrizes", () => {
  it("abre pelo caminho SETUP › Funções › Matrizes", () => {
    const sent: Command[] = [];
    const client = { send: (command: Command) => sent.push(command) } as unknown as EngineClient;
    const store = new AppStore();
    store.apply({ event: "groups.list", groups: GROUPS });
    store.apply({
      event: "functions.list",
      functions: [{ id: 0, name: "ABERTURA", kind: "Scene", running: false }],
    });
    const container = document.createElement("div");
    document.body.append(container);
    const root = createRoot(container);
    act(() => root.render(<SetupScreen store={store} client={client} onBack={vi.fn()} />));
    act(() => button(container, "Funções").click());
    act(() => button(container, "Matrizes").click());
    expect(container.textContent).toContain("GRUPOS ELEGÍVEIS");
    expect(sent).toContainEqual({ cmd: "query.rgbmatrix_scripts" });
  });

  it("lista só grupos elegíveis, busca animações e marca as que já existem", () => {
    const { container, sent, store } = setup();
    expect(sent).toContainEqual({ cmd: "query.rgbmatrix_scripts" });
    act(() =>
      store.apply({
        event: "rgbmatrix.scripts",
        scripts: ["Onda", "Varredura"],
        matrices: [MATRIX],
      }),
    );

    expect(container.textContent).toContain("Piso");
    expect(container.textContent).not.toContain("Palco");
    expect(container.textContent).toContain("2×1 · 2");

    act(() => buttonContaining(container, "Piso").click());
    act(() => buttonContaining(container, "Onda").click());
    expect(container.textContent).toContain("existe");

    // Busca filtra a galeria sem perder o estado de "já existe".
    const search = container.querySelector<HTMLInputElement>('[aria-label="Buscar animação"]')!;
    const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
    act(() => {
      setter.call(search, "varre");
      search.dispatchEvent(new Event("input", { bubbles: true }));
    });
    expect(container.querySelector('[aria-label="Animação Onda"]')).toBeNull();
    expect(container.querySelector('[aria-label="Animação Varredura"]')).not.toBeNull();

    act(() => buttonContaining(container, "Varredura").click());
    act(() => button(container, "Aplicar").click());
    expect(sent).toContainEqual({
      cmd: "rgbmatrix.create",
      name: "Piso · Varredura",
      group: 0,
      script: "Varredura",
    });

    // Primeira criação: a UI avisa e abre a matriz nova (created=true).
    act(() =>
      store.apply({
        event: "rgbmatrix.created",
        id: 5,
        name: "Piso · Varredura",
        group: 0,
        script: "Varredura",
        created: true,
      }),
    );
    expect(container.textContent).toContain("criada");
    expect(sent).toContainEqual({ cmd: "query.rgbmatrix", id: 5 });
  });

  it("reusa a matriz existente, mostra a prévia e vincula à célula", () => {
    const { container, sent, store } = setup();
    act(() =>
      store.apply({
        event: "rgbmatrix.scripts",
        scripts: ["Onda"],
        matrices: [MATRIX],
      }),
    );
    act(() => buttonContaining(container, "Piso").click());
    act(() => buttonContaining(container, "Onda").click());

    // O par já existe: aplicar reusa (evento created=false) e abre a matriz.
    expect(button(container, "Aplicar (reusa)")).toBeTruthy();
    act(() => button(container, "Aplicar (reusa)").click());
    act(() =>
      store.apply({
        event: "rgbmatrix.created",
        id: 4,
        name: "Piso · Onda",
        group: 0,
        script: "Onda",
        created: false,
      }),
    );
    expect(container.textContent).toContain("já existia: reusada, sem duplicar");
    matrixState(store);
    expect(container.textContent).toContain("Piso · Onda");
    expect(container.textContent).toContain("BPM 120");
    expect(sent).toContainEqual({ cmd: "query.rgbmatrix", id: 4 });

    // Fase arrastável pausa e pede o preview na fase escolhida.
    const phase = container.querySelector<HTMLInputElement>('[aria-label="Fase"]')!;
    const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
    act(() => {
      setter.call(phase, "40");
      phase.dispatchEvent(new Event("input", { bubbles: true }));
    });
    expect(sent).toContainEqual({ cmd: "rgbmatrix.preview", id: 4, phase: 0.4 });

    // Rodar agora e vincular à primeira célula livre da página Matrizes.
    act(() => button(container, "Rodar agora").click());
    expect(sent).toContainEqual({ cmd: "function.set_status", id: 4, status: "running" });
    act(() => button(container, "Vincular célula 02").click());
    expect(sent).toContainEqual({ cmd: "console.set_cell", page: 0, slot: 1, function: 4 });
    expect(container.textContent).toContain("vinculada à célula 02");
  });

  it("empty state honesto quando não há scripts", () => {
    const { container, store } = setup();
    act(() =>
      store.apply({ event: "rgbmatrix.scripts", scripts: [], matrices: [] }),
    );
    expect(container.textContent).toContain("Nenhum script em --scripts");
    expect(container.textContent).toContain("RGBScripts");
  });
});
