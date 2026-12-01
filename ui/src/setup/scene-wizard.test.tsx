//! Wizard de cenas do SETUP: relatório do host, seleção por grupo/categoria,
//! matrizes animadas e o payload de `console.generate_scenes`.

import { describe, expect, it, vi } from "vitest";
import { act } from "react";
import { createRoot } from "react-dom/client";
import type { Command, EngineClient, GroupInfo, SceneWizardStateEvent } from "../protocol";
import { AppStore } from "../store";
import { SetupScreen } from "./SetupScreen";

const GROUPS: GroupInfo[] = [
  { id: 0, name: "Piso", fixtures: [0, 1], size: { x: 2, y: 1 }, master: 255 },
  { id: 1, name: "Frente", fixtures: [2], size: { x: 1, y: 1 }, master: 255 },
];

const REPORT: SceneWizardStateEvent = {
  event: "scene_wizard.state",
  fixtures: 3,
  without_def: ["Par X"],
  ungrouped: ["Solta 1"],
  groups: [
    {
      id: 0,
      name: "Piso",
      fixtures: 2,
      looks: [
        { category: "dimmer", name: "DIM 100%" },
        { category: "color", name: "Vermelho" },
        { category: "move", name: "Centro" },
        { category: "strobe", name: "Strobo" },
        { category: "matrix", name: "Xadrez" },
      ],
      matrix: true,
      without_def: [],
    },
    {
      id: 1,
      name: "Frente",
      fixtures: 1,
      looks: [{ category: "color", name: "Vermelho" }],
      matrix: false,
      without_def: [],
    },
  ],
  suggested_groups: [],
  scripts: ["Onda Sine Continua", "Rainbow"],
};

const SUGGESTED: SceneWizardStateEvent = {
  event: "scene_wizard.state",
  fixtures: 2,
  without_def: [],
  ungrouped: [],
  groups: [],
  suggested_groups: [
    {
      id: 0,
      name: "Palco",
      fixtures: 1,
      looks: [{ category: "dimmer", name: "DIM 100%" }],
      matrix: false,
      without_def: [],
    },
    {
      id: 1,
      name: "Frente",
      fixtures: 1,
      looks: [{ category: "color", name: "Vermelho" }],
      matrix: false,
      without_def: [],
    },
  ],
  scripts: [],
};

function setup() {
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
    bpm: 0,
    universes: 1,
    running: [],
    buttons: [],
    sliders: [],
    speed_dials: [],
    frames: [],
    project: { path: "/tmp/shows/Culto.qxw", dirty: false },
  });
  store.apply({
    event: "fixtures.list",
    fixtures: [
      {
        id: 0,
        name: "Piso 1",
        universe: 0,
        address: 0,
        channels: 6,
        mode: "6ch",
        manufacturer: "Generic",
        model: "MiniLED",
      },
    ],
  });
  store.apply({
    event: "functions.list",
    functions: [{ id: 0, name: "ABERTURA", kind: "Scene", running: false }],
  });
  store.apply({ event: "groups.list", groups: GROUPS });
  const container = document.createElement("div");
  document.body.append(container);
  const root = createRoot(container);
  act(() => root.render(<SetupScreen store={store} client={client} onBack={vi.fn()} />));
  return { container, sent, store };
}

function button(container: HTMLElement, text: string): HTMLButtonElement {
  const found = [...container.querySelectorAll("button")].find(
    (item) => item.textContent?.trim() === text,
  );
  if (!found) throw new Error(`botão não encontrado: ${text}`);
  return found;
}

function openScenes(container: HTMLElement) {
  const trigger = container.querySelector<HTMLButtonElement>('button[aria-haspopup="menu"]');
  if (!trigger) throw new Error("dropdown do show não encontrado");
  act(() => trigger.click());
  act(() => button(container, "Cenas…").click());
}

describe("SETUP · wizard de cenas", () => {
  it("abre pelo header, lê o relatório e gera a seleção", () => {
    const { container, sent, store } = setup();
    openScenes(container);
    expect(sent).toContainEqual({ cmd: "query.scene_wizard" });
    expect(container.textContent).toContain("Assistente de cenas");
    expect(container.textContent).toContain("lendo os atributos do palco…");

    act(() => store.apply(REPORT));
    expect(container.textContent).toContain("Piso");
    expect(container.textContent).toContain("Par X");
    expect(container.textContent).toContain("Solta 1");

    act(() => button(container, "Avançar →").click());
    expect(container.textContent).toContain("Cores");
    expect(container.textContent).toContain("Matrizes animadas");
    expect(container.textContent).toContain("Onda Sine Continua");

    // Desmarca Cores e liga um efeito animado + o dimmer junto.
    const cores = container.querySelector('input[aria-label="Cores"]') as HTMLInputElement;
    act(() => cores.click());
    expect(cores.checked).toBe(false);
    expect(cores.disabled).toBe(false); // o disponível continua, dá para remarcar
    act(() =>
      (
        container.querySelector(
          'input[aria-label="Efeito Onda Sine Continua"]',
        ) as HTMLInputElement
      ).click(),
    );
    act(() =>
      (
        container.querySelector(
          'input[type="checkbox"]:not([aria-label])',
        ) as HTMLInputElement
      )?.click(),
    );

    const generate = button(container, "Gerar 5 cenas");
    expect(generate.hasAttribute("disabled")).toBe(false);
    act(() => generate.click());
    expect(sent).toContainEqual({
      cmd: "console.generate_scenes",
      groups: [0, 1],
      categories: ["dimmer", "move", "strobe", "matrix"],
      matrix_scripts: ["Onda Sine Continua"],
      brighten: true,
      create_groups: false,
    });
    expect(container.querySelector('[role="dialog"]')).toBeNull();
  });

  it("sem grupos, sugere as regiões e cria junto", () => {
    const { container, sent, store } = setup();
    openScenes(container);
    act(() => store.apply(SUGGESTED));
    expect(container.textContent).toContain("Criar grupos por região");
    expect(container.textContent).toContain("Palco");
    expect(container.textContent).toContain("Frente");

    act(() => button(container, "Avançar →").click());
    act(() => button(container, "Gerar 2 cenas").click());
    expect(sent).toContainEqual({
      cmd: "console.generate_scenes",
      groups: [],
      categories: ["dimmer", "color"],
      matrix_scripts: [],
      brighten: false,
      create_groups: true,
    });
  });

  it("sem fixtures o wizard explica e não deixa avançar", () => {
    const { container, store } = setup();
    openScenes(container);
    act(() =>
      store.apply({
        event: "scene_wizard.state",
        fixtures: 0,
        without_def: [],
        ungrouped: [],
        groups: [],
        suggested_groups: [],
        scripts: [],
      }),
    );
    expect(container.textContent).toContain("Nenhuma fixture patchada");
    expect(button(container, "Avançar →").hasAttribute("disabled")).toBe(true);
  });
});
