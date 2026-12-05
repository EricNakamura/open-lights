//! SETUP · SIMPLES (S3): header/Library, cards com guia+DIP, régua e o
//! resolver de conflito em cima de estado fake do engine.

import { describe, expect, it, vi } from "vitest";
import { act } from "react";
import { createRoot } from "react-dom/client";
import type { Command, EngineClient, FixtureDefInfo, FixtureInfo, FunctionInfo } from "../protocol";
import { AppStore } from "../store";
import { SetupScreen } from "./SetupScreen";

function fixture(partial: Partial<FixtureInfo> & { id: number }): FixtureInfo {
  return {
    name: "",
    universe: 0,
    address: 0,
    channels: 1,
    mode: "1ch",
    manufacturer: "Genérico",
    model: "Par",
    ...partial,
  };
}

const PAR_RGBW = [
  fixture({ id: 0, name: "Par LED RGBW 01", address: 0, channels: 7, mode: "7ch", model: "Par LED RGBW" }),
  fixture({ id: 1, name: "Par LED RGBW 02", address: 7, channels: 7, mode: "7ch", model: "Par LED RGBW" }),
  fixture({ id: 2, name: "Par LED RGBW 03", address: 14, channels: 7, mode: "7ch", model: "Par LED RGBW" }),
  fixture({ id: 3, name: "Par LED RGBW 04", address: 21, channels: 7, mode: "7ch", model: "Par LED RGBW" }),
];

const SHOW_FIXTURES = [
  ...PAR_RGBW,
  ...[28, 31, 34, 37, 40, 43].map((address, index) =>
    fixture({
      id: 4 + index,
      name: `Par LED RGB 0${index + 1}`,
      address,
      channels: 3,
      mode: "3ch",
      model: "Par LED RGB",
    }),
  ),
  fixture({ id: 10, name: "Beam 7R 01", address: 46, channels: 16, mode: "16ch", manufacturer: "Robe", model: "Beam 7R" }),
  fixture({ id: 11, name: "Beam 7R 02", address: 62, channels: 16, mode: "16ch", manufacturer: "Robe", model: "Beam 7R" }),
  fixture({ id: 12, name: "Haze 01", address: 78, channels: 1, mode: "1ch", model: "Máquina de Fumaça" }),
  fixture({ id: 13, name: "Strobo 01", address: 79, channels: 2, mode: "2ch", model: "Strobo LED" }),
  fixture({ id: 14, name: "Strobo 02", address: 81, channels: 2, mode: "2ch", model: "Strobo LED" }),
];

const GROUPS = [
  { id: 0, name: "Palco", fixtures: [0, 1, 2, 3], size: { x: 4, y: 1 }, master: 255 },
  { id: 1, name: "Frente", fixtures: [4, 5, 6, 7, 8, 9], size: { x: 6, y: 1 }, master: 255 },
  { id: 2, name: "Aéreo", fixtures: [10, 11], size: { x: 2, y: 1 }, master: 255 },
  { id: 3, name: "Piso", fixtures: [12, 13, 14], size: { x: 3, y: 1 }, master: 255 },
];

const DEFS: FixtureDefInfo[] = [
  { manufacturer: "Genérico", model: "Par LED RGB", modes: [{ name: "3ch", channels: 3 }] },
  {
    manufacturer: "Genérico",
    model: "Par LED RGBW",
    modes: [
      { name: "4ch", channels: 4 },
      { name: "7ch", channels: 7 },
    ],
  },
  { manufacturer: "Genérico", model: "Dimmer", modes: [{ name: "1ch", channels: 1 }] },
  { manufacturer: "Genérico", model: "Máquina de Fumaça", modes: [{ name: "1ch", channels: 1 }] },
  { manufacturer: "Genérico", model: "Strobo LED", modes: [{ name: "2ch", channels: 2 }] },
];

function setup({
  fixtures = SHOW_FIXTURES,
  defs = DEFS,
  universes = 1,
  functions = [],
}: {
  fixtures?: FixtureInfo[];
  defs?: FixtureDefInfo[];
  universes?: number;
  functions?: FunctionInfo[];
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
    blind: false, bpm: 0,
    universes,
    running: [],
    buttons: [],
    sliders: [],
    speed_dials: [],
    frames: [],
    project: { path: "/tmp/shows/Culto_Domingo_Noite.qxw", dirty: true },
  });
  store.apply({ event: "fixtures.list", fixtures });
  store.apply({ event: "fixture_defs.list", defs });
  store.apply({ event: "groups.list", groups: GROUPS });
  store.apply({ event: "functions.list", functions });
  const onBack = vi.fn();
  const container = document.createElement("div");
  document.body.append(container);
  const root = createRoot(container);
  act(() => root.render(<SetupScreen store={store} client={client} onBack={onBack} />));
  return { container, sent, store, onBack, root };
}

function buttons(container: HTMLElement): HTMLButtonElement[] {
  return [...container.querySelectorAll("button")];
}

function button(container: HTMLElement, text: string): HTMLButtonElement {
  const found = buttons(container).find((item) => item.textContent?.trim() === text);
  if (!found) throw new Error(`botão não encontrado: ${text}`);
  return found;
}

function buttonContaining(container: HTMLElement, text: string): HTMLButtonElement {
  const found = buttons(container).find((item) => item.textContent?.includes(text));
  if (!found) throw new Error(`botão não encontrado: ${text}`);
  return found;
}

function openShowMenu(container: HTMLElement) {
  const trigger = container.querySelector<HTMLButtonElement>('button[aria-haspopup="menu"]');
  if (!trigger) throw new Error("dropdown do show não encontrado");
  act(() => trigger.click());
}

describe("SETUP · SIMPLES (S3)", () => {
  it("header, chip do projeto, toggle, saídas e Library", () => {
    const { container, onBack } = setup();
    const text = container.textContent ?? "";
    expect(text).toContain("← Voltar ao show");
    expect(text).toContain("Show");
    expect(text).toContain("Culto_Domingo_Noite");
    expect(text).toContain("Simples");
    expect(text).toContain("Técnico");
    expect(text).toContain("Saídas DMX / Rede");

    act(() => button(container, "← Voltar ao show").click());
    expect(onBack).toHaveBeenCalled();

    // O importar está ativo (`.qxf` via seletor de arquivo — issue 17).
    const importButton = buttonContaining(container, "Importar .QXF");
    expect(importButton.hasAttribute("disabled")).toBe(false);
    expect(
      container.querySelector('input[aria-label="Importar definição .qxf"]'),
    ).toBeTruthy();

    const outputs = buttonContaining(container, "Saídas DMX / Rede");
    expect(outputs.hasAttribute("disabled")).toBe(false);
    act(() => outputs.click());
    expect(container.textContent).toContain(
      "Cada universo interno do show é enviado para uma saída física ou de rede.",
    );
    act(() => button(container, "Fechar").click());

    expect(text).toContain("GENÉRICOS RÁPIDOS");
    for (const label of ["Par LED RGB", "Par LED RGBW", "Dimmer/Fresnel", "Máquina de Fumaça", "Strobo"]) {
      expect(text).toContain(label);
    }
    expect(text).toContain("BIBLIOTECA DE FIXTURES");
    expect(text).toContain("Beam 7R");
    expect(text).toContain("16 ch");

    const genericSection = [...container.querySelectorAll("section")].find((section) =>
      section.textContent?.includes("GENÉRICOS RÁPIDOS"),
    )!;
    expect(genericSection.textContent).toContain("6");
    const librarySection = [...container.querySelectorAll("section")].find((section) =>
      section.textContent?.includes("BIBLIOTECA DE FIXTURES"),
    )!;
    // Definições (uma linha por modo) + o tipo patchado sem def (Beam 7R).
    expect(librarySection.textContent).toContain("7");
    // Prioridade: sem definição primeiro.
    const adders = [
      ...librarySection.querySelectorAll('[aria-label^="Adicionar"]'),
    ];
    expect(adders[0].getAttribute("aria-label")).toBe("Adicionar Beam 7R 16ch");
    expect(librarySection.textContent).toContain("SEM DEF");

    // Uma definição carregada mas ainda não patchada aparece para adicionar.
    const withNew = setup({
      defs: [...DEFS, { manufacturer: "Novo", model: "Par X", modes: [{ name: "5ch", channels: 5 }] }],
    });
    expect(withNew.container.textContent).toContain("Par X");
    act(() =>
      (
        withNew.container.querySelector('[aria-label="Adicionar Par X 5ch"]') as HTMLElement
      ).click(),
    );
    const addDialog = withNew.container.querySelector('[role="dialog"]')!;
    expect(addDialog.textContent).toContain("Par X · 5 ch");

  });

  it("dropdown do show reúne as ações do projeto", () => {
    const { container } = setup();
    openShowMenu(container);
    const menu = container.querySelector('[role="menu"]');
    expect(menu?.getAttribute("aria-label")).toBe("Show");
    for (const label of ["Novo show…", "Abrir show…", "Salvar", "Cenas…"]) {
      expect(button(container, label)).toBeTruthy();
    }
    act(() =>
      (
        container.querySelector("[data-context-menu-backdrop]") as HTMLElement
      ).click(),
    );
    expect(container.querySelector('[role="menu"]')).toBeNull();
  });

  it("Abrir projeto pelo caminho (o WebView não expõe o path do file input)", () => {
    const { container, sent } = setup();
    openShowMenu(container);
    act(() => button(container, "Abrir show…").click());
    const input = container.querySelector('input[aria-label="Caminho do projeto"]') as HTMLInputElement;
    expect(input.value).toBe("/tmp/shows/Culto_Domingo_Noite.qxw");
    const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
    act(() => {
      setter.call(input, "/tmp/Outro.qxw");
      input.dispatchEvent(new Event("input", { bubbles: true }));
    });
    act(() =>
      (
        [...container.querySelectorAll("button")].find(
          (button) => button.textContent === "Abrir" && button.getAttribute("type") === "submit",
        ) as HTMLElement
      ).click(),
    );
    expect(sent).toContainEqual({ cmd: "engine.load_project", path: "/tmp/Outro.qxw" });
  });

  it("Novo show confirma a perda e cria sem arquivo", () => {
    const { container, sent } = setup();
    openShowMenu(container);
    act(() => button(container, "Novo show…").click());
    expect(container.textContent).toContain(
      "As alterações não salvas do show atual serão perdidas.",
    );
    act(() => button(container, "Criar show").click());
    expect(sent).toContainEqual({ cmd: "engine.new_project" });
    expect(container.querySelector('[role="dialog"]')).toBeNull();
  });

  it("primeiro save de um show novo pede o caminho", () => {
    const { container, sent, store } = setup();
    act(() =>
      store.update((current) => ({ ...current, projectPath: "", projectDirty: true })),
    );
    openShowMenu(container);
    act(() => button(container, "Salvar").click());
    const input = container.querySelector(
      'input[aria-label="Caminho do arquivo"]',
    ) as HTMLInputElement;
    expect(input.value).toBe("Novo Show.qxw");
    const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
    act(() => {
      setter.call(input, "/tmp/shows/Show Novo.qxw");
      input.dispatchEvent(new Event("input", { bubbles: true }));
    });
    act(() => button(container, "Salvar").click());
    expect(sent).toContainEqual({
      cmd: "engine.save_project",
      path: "/tmp/shows/Show Novo.qxw",
    });
  });

  it("SETUP › Funções edita cue list e EFX", () => {
    const functions = [
      { id: 0, name: "Cue de cores", kind: "Chaser", running: false },
      { id: 1, name: "Movimento", kind: "EFX", running: false },
      { id: 2, name: "Cena A", kind: "Scene", running: false },
    ];
    const { container, sent, store } = setup({ functions });
    act(() => button(container, "Funções").click());
    expect(container.textContent).toContain("CUE LISTS · SEQUENCES");
    expect(container.textContent).toContain("Cue de cores");
    expect(container.textContent).toContain("Movimento");

    // Cue list: abre o editor, pede o estado e adiciona uma cena.
    act(() => button(container, "Editar cue list").click());
    expect(sent).toContainEqual({ cmd: "query.chaser", id: 0 });
    act(() =>
      store.apply({
        event: "chaser.state",
        id: 0,
        name: "Cue de cores",
        fade_in: 0,
        fade_out: 0,
        duration: 1000,
        fade_in_mode: "Common",
        fade_out_mode: "Common",
        duration_mode: "Common",
        direction: "Forward",
        run_order: "Loop",
        tempo: "Time",
        lead: -1,
        steps: [{ scene: 2, name: "Cena A", fade_in: 0, hold: 500, fade_out: 0 }],
      }),
    );
    expect(container.textContent).toContain("Passos");
    act(() =>
      (
        container.querySelector('[aria-label="Adicionar cena Cena A"]') as HTMLElement
      ).click(),
    );
    expect(sent).toContainEqual({ cmd: "chaser.add_step", id: 0, scene: 2 });
    // Arrastar uma cena para o fim também adiciona (indice = passos atuais).
    const drop = new Event("drop", { bubbles: true, cancelable: true });
    Object.defineProperty(drop, "dataTransfer", {
      value: {
        types: ["application/x-openlights-scene"],
        getData: () => "2",
        dropEffect: "copy",
      },
    });
    act(() =>
      (container.querySelector('[aria-label="Soltar cena no fim"]') as HTMLElement).dispatchEvent(
        drop,
      ),
    );
    expect(sent).toContainEqual({ cmd: "chaser.add_step", id: 0, scene: 2, index: 1 });
    act(() =>
      (container.querySelector('[aria-label="Fechar painel do cue list"]') as HTMLElement).click(),
    );

    // Cue list vazio: cria e abre o editor pelo cue.generated.
    act(() => button(container, "+ Cue list").click());
    expect(sent).toContainEqual({ cmd: "chaser.create", name: "Novo cue list" });
    act(() =>
      store.apply({
        event: "cue.generated",
        chaser: 5,
        name: "Novo cue list",
        bound: null,
        generated: false,
      }),
    );
    expect(sent).toContainEqual({ cmd: "query.chaser", id: 5 });
    act(() =>
      (container.querySelector('[aria-label="Fechar painel do cue list"]') as HTMLElement).click(),
    );

    // EFX vazio: cria e abre o editor pelo efx.created.
    act(() => button(container, "+ EFX").click());
    expect(sent).toContainEqual({ cmd: "efx.create", name: "Novo EFX" });
    act(() => store.apply({ event: "efx.created", id: 9, name: "Novo EFX" }));
    expect(sent).toContainEqual({ cmd: "query.efx", id: 9 });
    // O EFX agora é painel lateral (issue 04), com o próprio botão de fechar.
    act(() =>
      (container.querySelector('[aria-label="Fechar painel do EFX"]') as HTMLElement).click(),
    );

    // EFX: abre o editor existente e adiciona um membro.
    act(() => button(container, "Editar efeito").click());
    expect(sent).toContainEqual({ cmd: "query.efx", id: 1 });
    act(() =>
      store.apply({
        event: "efx.state",
        id: 1,
        name: "Movimento",
        algorithm: "Circle",
        width: 10,
        height: 10,
        rotation: 0,
        start_offset: 0,
        is_relative: false,
        fade_in: 0,
        fade_out: 0,
        duration: 1000,
        tempo: "Time",
        direction: "Forward",
        run_order: "Loop",
        propagation: "Parallel",
        x_offset: 100,
        y_offset: 50,
        x_frequency: 1,
        y_frequency: 1,
        x_phase: 0,
        y_phase: 0,
        fixtures: [],
      }),
    );
    act(() => button(container, "Adicionar").click());
    expect(sent).toContainEqual({ cmd: "efx.add_fixture", id: 1, fixture: 0, head: 0 });

    // Grupo: expande nas fixtures do grupo (mesmo head).
    const target = container.querySelector(
      '[aria-label="Fixture ou grupo do efeito"]',
    ) as HTMLSelectElement;
    act(() => {
      target.value = "group:2";
      target.dispatchEvent(new Event("change", { bubbles: true }));
    });
    act(() => button(container, "Adicionar").click());
    expect(sent).toContainEqual({ cmd: "efx.add_fixture", id: 1, fixture: 10, head: 0 });
    expect(sent).toContainEqual({ cmd: "efx.add_fixture", id: 1, fixture: 11, head: 0 });
  });

  it("SETUP › Funções: EFX novo já puxa a seleção do programmer (issue 04)", () => {
    const { container, sent, store } = setup({ functions: [] });
    act(() => button(container, "Funções").click());
    act(() =>
      store.apply({
        event: "programmer.state",
        selection: [0, 1],
        values: [],
        origin: null,
        blind: false,
        fixture_values: [],
      }),
    );
    act(() => button(container, "+ EFX").click());
    act(() => store.apply({ event: "efx.created", id: 9, name: "Novo EFX" }));
    expect(sent).toContainEqual({ cmd: "efx.add_selection", id: 9 });
  });

  it("SETUP › Funções apaga cue list e EFX em dois toques", () => {
    const functions = [
      { id: 0, name: "Cue de cores", kind: "Chaser", running: false },
      { id: 1, name: "Movimento", kind: "EFX", running: false },
    ];
    const { container, sent } = setup({ functions });
    act(() => button(container, "Funções").click());

    const arm = (name: string) =>
      act(() =>
        (container.querySelector(`[aria-label="Apagar ${name}"]`) as HTMLElement).click(),
      );
    const confirm = (name: string) =>
      act(() =>
        (
          container.querySelector(`[aria-label="Confirmar apagar ${name}"]`) as HTMLElement
        ).click(),
      );

    arm("Cue de cores");
    expect(sent).not.toContainEqual({ cmd: "function.delete", id: 0 });
    confirm("Cue de cores");
    expect(sent).toContainEqual({ cmd: "function.delete", id: 0 });

    arm("Movimento");
    confirm("Movimento");
    expect(sent).toContainEqual({ cmd: "function.delete", id: 1 });
  });

  it("SETUP › Funções gera cue list com Matricks", () => {
    const functions = [{ id: 2, name: "Cena A", kind: "Scene", running: false }];
    const { container, sent, store } = setup({ functions });
    const report = {
      event: "scene_wizard.state" as const,
      fixtures: 4,
      without_def: [],
      ungrouped: [],
      groups: [
        {
          id: 0,
          name: "Palco",
          fixtures: 4,
          looks: [
            { category: "dimmer" as const, name: "DIM 100%" },
            { category: "color" as const, name: "Vermelho" },
          ],
          matrix: false,
          without_def: [],
        },
      ],
      suggested_groups: [],
      scripts: [],
    };

    act(() => button(container, "Funções").click());
    act(() => button(container, "Gerar com Matricks…").click());
    expect(sent).toContainEqual({ cmd: "query.scene_wizard" });
    act(() => store.apply(report));
    expect(sent).toContainEqual({
      cmd: "console.preview_matricks",
      count: 4,
      matricks: {
        blocks: 1,
        wings: 0,
        groups: 0,
        interleave: false,
        phase: 0,
        direction: "forward",
        steps: 8,
      },
    });
    act(() =>
      store.apply({
        event: "matricks.preview",
        steps: [
          [255, 0, 0, 0],
          [0, 255, 0, 0],
        ],
      }),
    );
    expect(container.textContent).toContain("Par LED RGBW 01");
    act(() => button(container, "Gerar cue list").click());
    expect(sent).toContainEqual({
      cmd: "console.generate_cue_list",
      name: "Cue Matricks",
      groups: [0],
      look: { dimmer: "DIM 100%" },
      matricks: {
        blocks: 1,
        wings: 0,
        groups: 0,
        interleave: false,
        phase: 0,
        direction: "forward",
        steps: 8,
      },
      fade_in: 300,
      hold: 1000,
      fade_out: 300,
      create_groups: false,
      bind: true,
    });
  });

  it("cards agrupados, guia de endereçamento e painel DIP da unidade", () => {
    const { container, sent, store } = setup();
    const text = container.textContent ?? "";
    expect(text).toContain("APARELHOS PATCHADOS");
    expect(text).toContain("15 APARELHOS · 83 CANAIS · UNIV 1");
    expect(text).toContain("4x");
    expect(text).toContain("Par LED RGBW");
    expect(text).toContain("Grupo: Palco");
    expect(text).toContain("Univ 1 • Canais 001–028");
    expect(text).toContain("Guia de endereçamento físico");
    for (const address of ["Visor: A001", "Visor: A008", "Visor: A015", "Visor: A022"]) {
      expect(text).toContain(address);
    }
    expect(text).toContain("Dip switch · Unidade #1");
    expect(text).toContain("dip 1–9 = endereço binário · dip 10 = modo");
    expect(text).toContain("A001 = DIP 1 ON");
    expect(container.querySelector('[data-dip="1"][data-on="true"]')).toBeTruthy();

    const locate = buttonContaining(container, "Locate");
    expect(locate.textContent).toContain("○ Locate");
    act(() => locate.click());
    expect(sent).toContainEqual({
      cmd: "fixture.locate",
      fixtures: [0, 1, 2, 3],
      on: true,
    });
    // O rótulo agora reflete o estado (issue 42): o locate ligou.
    act(() =>
      store.apply({ event: "locate.state", fixtures: [0, 1, 2, 3] }),
    );
    expect(buttonContaining(container, "Locate ativo").textContent).toContain("● Locate ativo");
    const testar = container.querySelector('[aria-label="Testar unidade 1"]') as HTMLElement;
    act(() => testar.dispatchEvent(new PointerEvent("pointerdown", { bubbles: true })));
    expect(sent).toContainEqual({ cmd: "fixture.locate", fixtures: [0], on: true });
    act(() => testar.dispatchEvent(new PointerEvent("pointerup", { bubbles: true })));
    expect(sent).toContainEqual({ cmd: "fixture.locate", fixtures: [0], on: false });

    act(() => (container.querySelector('[aria-label="Unidade 2"]') as HTMLElement).click());
    expect(container.textContent).toContain("Dip switch · Unidade #2");
    expect(container.textContent).toContain("A008 = DIP 4 ON");
    expect(container.querySelector('[data-dip="4"][data-on="true"]')).toBeTruthy();
    expect(container.querySelector('[data-dip="1"][data-on="false"]')).toBeTruthy();

    act(() => buttonContaining(container, "Ajustar").click());
    expect(container.textContent).not.toContain("Guia de endereçamento físico");
    act(() => buttonContaining(container, "Ajustar").click());
    expect(container.textContent).toContain("Guia de endereçamento físico");

    const six = [...container.querySelectorAll("article")].find((article) =>
      article.textContent?.includes("6x"),
    )!;
    expect(six.textContent).toContain("Canais 029–046");
    const dip = [...six.querySelectorAll("button")].find(
      (item) => item.textContent?.trim() === "Dip switch",
    )!;
    act(() => dip.click());
    expect(six.textContent).toContain("Guia de endereçamento físico");
    expect(six.textContent).toContain("Visor: A029");
  });

  it("régua do universo: ocupação, ticks, blocos/legenda e zoom", () => {
    const { container } = setup();
    const text = container.textContent ?? "";
    expect(text).toContain("Universo 1");
    expect(text).toContain("Canais usados: 83 / 512 (429 livres)");
    expect(text).toContain("001");
    expect(text).toContain("512");
    for (const legend of ["Palco", "Frente", "Aéreo", "Piso"]) {
      expect(text).toContain(legend);
    }
    expect(text).toContain("001–028");
    expect(text).toContain("029–046");
    expect(text).toContain("047–078");
    expect(text).toContain("079–083");

    act(() => (container.querySelector('[aria-label="Aumentar zoom"]') as HTMLElement).click());
    expect(container.textContent).toContain("125%");
  });

  it("conflito DMX e resolução automática em sequência", () => {
    const fixtures = [
      ...PAR_RGBW,
      fixture({
        id: 4,
        name: "Beam 7R 01",
        address: 21,
        channels: 16,
        mode: "16ch",
        manufacturer: "Robe",
        model: "Beam 7R",
      }),
    ];
    const { container, sent } = setup({ fixtures });
    expect(container.textContent).toContain("Conflito DMX detectado nos canais 022–028.");
    // O vencedor é a primeira no arquivo (issue 46): o Par (id 3) define o
    // canal 022–028, não o Beam de endereço maior.
    expect(container.textContent).toContain("Par LED RGBW 04 sobrescreve Beam 7R 01.");
    expect(container.textContent).toContain("· 1 conflito");
    expect(container.querySelectorAll('[data-conflict="true"]').length).toBe(2);

    // Resolver automático em 2 toques (issue 40): o 1º toque não emite nada.
    act(() => button(container, "Resolver automaticamente").click());
    expect(sent).toEqual([]);
    act(() => button(container, "Resolver").click());
    expect(sent).toEqual([
      { cmd: "fixture.set_patch", id: 0, universe: 0, address: 0 },
      { cmd: "fixture.set_patch", id: 1, universe: 0, address: 7 },
      { cmd: "fixture.set_patch", id: 2, universe: 0, address: 14 },
      { cmd: "fixture.set_patch", id: 3, universe: 0, address: 21 },
      { cmd: "fixture.set_patch", id: 4, universe: 0, address: 28 },
      { cmd: "query.fixtures" },
    ]);
  });

  it("TÉCNICO mostra a tabela densa e volta para SIMPLES", () => {
    const { container } = setup();
    act(() => button(container, "Técnico").click());
    expect(container.textContent).toContain("FIXTURE / MODO");
    expect(container.textContent).toContain("PATCH (UNIV.CH)");
    expect(container.textContent).toContain("0 selecionados");
    expect(container.textContent).not.toContain("APARELHOS PATCHADOS");

    act(() => button(container, "Simples").click());
    expect(container.textContent).toContain("APARELHOS PATCHADOS");
  });

  it("substitui todas as unidades de um card pelo modelo escolhido", () => {
    const { container, sent } = setup();
    act(() => button(container, "Substituir modelo…").click());
    const dialog = container.querySelector('[aria-label="Substituir fixture"]')!;
    expect(dialog.textContent).toContain("4 unidades");
    const search = dialog.querySelector<HTMLInputElement>(
      'input[aria-label="Buscar modelo para substituir"]',
    )!;
    const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
    act(() => {
      setter.call(search, "dimmer");
      search.dispatchEvent(new Event("input", { bubbles: true }));
    });
    act(() =>
      (
        dialog.querySelector('[aria-label="Substituir por Genérico Dimmer 1ch"]') as HTMLElement
      ).click(),
    );
    act(() => button(dialog as HTMLElement, "Substituir").click());
    expect(sent.filter((command) => command.cmd === "fixture.replace")).toEqual([
      { cmd: "fixture.replace", id: 0, manufacturer: "Genérico", model: "Dimmer", mode: "1ch" },
      { cmd: "fixture.replace", id: 1, manufacturer: "Genérico", model: "Dimmer", mode: "1ch" },
      { cmd: "fixture.replace", id: 2, manufacturer: "Genérico", model: "Dimmer", mode: "1ch" },
      { cmd: "fixture.replace", id: 3, manufacturer: "Genérico", model: "Dimmer", mode: "1ch" },
    ]);
  });

  it("busca filtra a Library e genéricos sem def disponível ficam de fora", () => {
    const { container } = setup();
    const library = container.querySelector("aside")!;
    const search = container.querySelector<HTMLInputElement>('input[aria-label="Buscar fixture"]')!;
    const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
    act(() => {
      setter.call(search, "beam");
      search.dispatchEvent(new Event("input", { bubbles: true }));
    });
    expect(library.textContent).toContain("Beam 7R");
    expect(library.textContent).not.toContain("Par LED RGBW");
    expect(library.textContent).not.toContain("Máquina de Fumaça");

    const onlyRgb = setup({
      defs: [{ manufacturer: "Genérico", model: "Par LED RGB", modes: [{ name: "3ch", channels: 3 }] }],
    });
    const genericSection = [...onlyRgb.container.querySelectorAll("section")].find((section) =>
      section.textContent?.includes("GENÉRICOS RÁPIDOS"),
    )!;
    expect(genericSection.textContent).toContain("Par LED RGB");
    expect(genericSection.textContent).not.toContain("Dimmer/Fresnel");
    expect(genericSection.textContent).not.toContain("Máquina de Fumaça");
    expect(genericSection.textContent).not.toContain("Strobo");
  });

  it("criar e remover universos pela régua (issue 43)", () => {
    const { container, sent, store } = setup({ universes: 2 });
    expect(container.textContent).toContain("Universo 1");
    expect(container.textContent).toContain("Universo 2");
    const add = container.querySelector('[aria-label="Novo universo"]') as HTMLElement;
    expect(add.hasAttribute("disabled")).toBe(false);
    act(() => add.click());
    expect(sent).toContainEqual({ cmd: "patch.add_universe" });

    // Remoção em 2 toques: o 1º não emite; confirmar usa o id do patch.list.
    act(() =>
      (container.querySelector('[aria-label="Remover universo 1"]') as HTMLElement).click(),
    );
    expect(sent).not.toContainEqual({ cmd: "patch.remove_universe", universe: 0 });
    act(() =>
      (
        container.querySelector('[aria-label="Confirmar remover universo"]') as HTMLElement
      ).click(),
    );
    expect(sent).toContainEqual({ cmd: "patch.remove_universe", universe: 0 });

    // patch.list atualiza a contagem da régua e da DESK.
    act(() =>
      store.apply({
        event: "patch.list",
        universes: [
          { universe: 0, name: "Universe 1", plugin: null, output_ip: null, output_uni: null, transmit_mode: null },
        ],
      }),
    );
    expect(container.querySelector('[aria-label="Remover universo 1"]')).toBeNull();
  });

  it("SETUP › FIXTURES: lista, abre a definição e salva o .qxf", () => {
    const { container, sent, store } = setup();
    act(() => button(container, "Fixtures").click());
    expect(sent).toContainEqual({ cmd: "query.fixture_def_meta" });
    expect(container.textContent).toContain("Par LED RGBW");
    // Prioridade: show sem definição → show com definição → restantes.
    const sections = [...container.querySelectorAll("aside span")]
      .map((span) => span.textContent?.trim())
      .filter(
        (text) =>
          text === "No show · sem .qxf" ||
          text === "No show · carregadas" ||
          text === "Restantes",
      );
    expect(sections).toEqual([
      "No show · sem .qxf",
      "No show · carregadas",
      "Restantes",
    ]);

    act(() =>
      (
        container.querySelector('[aria-label="Editar Genérico Par LED RGB"]') as HTMLElement
      ).click(),
    );
    expect(sent).toContainEqual({
      cmd: "query.fixture_def",
      manufacturer: "Genérico",
      model: "Par LED RGB",
    });

    act(() =>
      store.apply({
        event: "fixture_def.meta",
        types: ["Other", "Moving Head"],
        presets: [
          { name: "IntensityMasterDimmer", group: "Intensity", colour: null },
          { name: "IntensityRed", group: "Intensity", colour: "Red" },
        ],
        groups: ["Intensity", "Shutter", "Nothing"],
        colours: ["Red", "Green", "Blue"],
        capability_presets: ["ShutterOpen", "ShutterClose"],
        fixtures_dir: "/tmp/fixtures",
      }),
    );
    act(() =>
      store.apply({
        event: "fixture_def.state",
        def: {
          source: "Generic - Par LED RGB.qxf",
          manufacturer: "Genérico",
          model: "Par LED RGB",
          type_name: "Color Changer",
          channels: [
            {
              name: "Dimmer",
              preset: "IntensityMasterDimmer",
              default: null,
              group: null,
              colour: null,
              byte: null,
              capabilities: [],
              channel_type: null,
              modifiers: [],
            },
          ],
          modes: [
            {
              name: "3ch",
              channels: ["Dimmer"],
              heads: [[0]],
              pan_max: null,
              tilt_max: null,
            },
          ],
        },
      }),
    );
    const model = container.querySelector('input[aria-label="Modelo"]') as HTMLInputElement;
    expect(model.value).toBe("Par LED RGB");
    expect(container.textContent).toContain("Generic - Par LED RGB.qxf");
    expect(container.textContent).toContain("CANAIS · 1");
    expect(container.querySelector('[aria-label="Nome do modo 0"]')).toBeTruthy();

    const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
    act(() => {
      setter.call(model, "Par LED RGB v2");
      model.dispatchEvent(new Event("input", { bubbles: true }));
    });
    act(() => button(container, "Salvar .qxf").click());
    const saved = sent.find((command) => command.cmd === "fixture_def.save");
    expect(saved).toMatchObject({
      cmd: "fixture_def.save",
      def: { model: "Par LED RGB v2", source: "Generic - Par LED RGB.qxf" },
    });

    // Modificadores do canal (INV/SWAP/CURVE) vão no save.
    act(() =>
      (container.querySelector('[aria-label="Invert do canal 0"]') as HTMLElement).click(),
    );
    act(() => button(container, "Salvar .qxf").click());
    const withModifier = sent
      .filter((command) => command.cmd === "fixture_def.save")
      .at(-1) as { def: { channels: { modifiers: string[] }[] } };
    expect(withModifier.def.channels[0].modifiers).toContain("Invert");

    // Excluir o .qxf pede 2 toques (o 1º não emite).
    act(() => button(container, "Excluir .qxf").click());
    expect(sent).not.toContainEqual({
      cmd: "fixture_def.delete",
      manufacturer: "Genérico",
      model: "Par LED RGB v2",
    });
    act(() =>
      (
        container.querySelector('[aria-label="Confirmar exclusão do .qxf"]') as HTMLElement
      ).click(),
    );
    expect(sent).toContainEqual({
      cmd: "fixture_def.delete",
      manufacturer: "Genérico",
      model: "Par LED RGB v2",
    });

    // Nova definição abre um rascunho vazio.
    act(() => button(container, "+ Nova definição").click());
    expect((container.querySelector('input[aria-label="Modelo"]') as HTMLInputElement).value).toBe(
      "",
    );
    expect(container.textContent).toContain("novo arquivo");
  });

  it("SETUP › FIXTURES: tipos do show sem .qxf viram rascunho editável", () => {
    const { container, sent } = setup();
    act(() => button(container, "Fixtures").click());
    expect(container.textContent).toContain("No show · sem .qxf");
    const entry = container.querySelector(
      '[aria-label="Usar do show Robe Beam 7R"]',
    ) as HTMLElement;
    expect(entry).toBeTruthy();
    act(() => entry.click());
    expect((container.querySelector('input[aria-label="Fabricante"]') as HTMLInputElement).value).toBe(
      "Robe",
    );
    expect((container.querySelector('input[aria-label="Modelo"]') as HTMLInputElement).value).toBe(
      "Beam 7R",
    );
    expect(container.textContent).toContain("CANAIS · 16");
    expect(
      (container.querySelector('input[aria-label="Nome do modo 0"]') as HTMLInputElement).value,
    ).toBe("16ch");
    expect(container.textContent).toContain("sem `.qxf` na pasta");

    // Teste dos canais: a fixture do show (Beam 7R, U1 A047) já vem selecionada.
    const testSlider = container.querySelector(
      'input[aria-label="Testar canal 0"]',
    ) as HTMLInputElement;
    expect(testSlider).toBeTruthy();
    const setValue = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
    act(() => {
      setValue.call(testSlider, "200");
      testSlider.dispatchEvent(new Event("input", { bubbles: true }));
    });
    expect(sent).toContainEqual({
      cmd: "simpledesk.set_channel",
      universe: 0,
      channel: 46,
      value: 200,
    });

    act(() => button(container, "Salvar .qxf").click());
    expect(sent).toContainEqual({ cmd: "simpledesk.reset", universe: 0, channel: 46 });
    const saved = sent.find((command) => command.cmd === "fixture_def.save") as
      | { def: { manufacturer: string; model: string; channels: unknown[]; modes: { name: string }[] } }
      | undefined;
    expect(saved?.def.manufacturer).toBe("Robe");
    expect(saved?.def.model).toBe("Beam 7R");
    expect(saved?.def.channels).toHaveLength(16);
    expect(saved?.def.modes[0].name).toBe("16ch");
  });

  it("DESK: canais por universo/banco, escreve e solta (issue 27)", () => {
    const { container, sent, store } = setup();
    act(() => button(container, "Desk").click());
    expect(sent).toContainEqual({ cmd: "subscribe", channels: [0], channels_hz: 25 });
    // Canais 1-based na tela (issue 48): o rodapé 001 enviado é o canal 0 do engine.
    const slider = container.querySelector('input[aria-label="Canal 001"]') as HTMLInputElement;
    expect(slider).toBeTruthy();

    // O stream do monitor alimenta o valor mostrado.
    act(() => store.apply({ event: "channels.values", universe: 0, from: 0, values: [200] }));
    expect(slider.value).toBe("200");

    const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
    act(() => {
      setter.call(slider, "77");
      slider.dispatchEvent(new Event("input", { bubbles: true }));
    });
    expect(sent).toContainEqual({
      cmd: "simpledesk.set_channel",
      universe: 0,
      channel: 0,
      value: 77,
    });

    act(() =>
      (container.querySelector('button[aria-label="Soltar canal 001"]') as HTMLElement).click(),
    );
    expect(sent).toContainEqual({ cmd: "simpledesk.reset", universe: 0, channel: 0 });

    // Reset universo em 2 toques (issue 40): o 1º toque não emite nada.
    act(() => button(container, "Reset universo").click());
    expect(sent).not.toContainEqual({ cmd: "simpledesk.reset", universe: 0 });
    act(() => (container.querySelector('button[aria-label="Confirmar reset"]') as HTMLElement).click());
    expect(sent).toContainEqual({ cmd: "simpledesk.reset", universe: 0 });

    // Banco de 64 canais: o banco 4 começa no canal 257 (0-based 256).
    const bank = container.querySelector('select[aria-label="Banco"]') as HTMLSelectElement;
    const selectSetter = Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, "value")!.set!;
    act(() => {
      selectSetter.call(bank, "4");
      bank.dispatchEvent(new Event("change", { bubbles: true }));
    });
    expect(container.querySelector('input[aria-label="Canal 257"]')).toBeTruthy();

    // Volta para SIMPLES e a régua/grade voltam.
    act(() => button(container, "Simples").click());
    expect(container.textContent).toContain("APARELHOS PATCHADOS");

    // Sair do DESK cancela a assinatura do stream (issue 39).
    expect(sent.filter((c) => c.cmd === "subscribe").at(-1)).toEqual({
      cmd: "subscribe",
      channels: [],
      channels_hz: 25,
    });
  });

  it("importa .qxf pela Library (issue 17)", async () => {
    const { container, sent } = setup();
    const file = new File(["<FixtureDefinition/>"], "Nova.qxf", { type: "text/xml" });
    const input = container.querySelector(
      'input[aria-label="Importar definição .qxf"]',
    ) as HTMLInputElement;
    Object.defineProperty(input, "files", { value: [file] });
    await act(async () => {
      input.dispatchEvent(new Event("change", { bubbles: true }));
    });
    expect(sent).toContainEqual({
      cmd: "fixture_def.import",
      filename: "Nova.qxf",
      content: "<FixtureDefinition/>",
    });
  });

  it("sair do SETUP solta o Locate que estava ativo (issue 03)", () => {
    const { sent, store, root } = setup();
    act(() => store.apply({ event: "locate.state", fixtures: [0, 2] }));
    act(() => root.unmount());
    expect(sent).toContainEqual({ cmd: "fixture.locate", fixtures: [0, 2], on: false });
  });

  it("sair do DESK solta o universo editado (issue 03)", () => {
    const { container, sent } = setup();
    act(() => button(container, "Desk").click());
    // Override de teste escrito no DESK.
    const slider = container.querySelector('input[aria-label="Canal 001"]') as HTMLInputElement;
    const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
    act(() => {
      setter.call(slider, "255");
      slider.dispatchEvent(new Event("input", { bubbles: true }));
    });

    // Trocar de aba desmonta o DESK e devolve o universo ao controle normal.
    act(() => button(container, "Simples").click());
    expect(sent).toContainEqual({ cmd: "simpledesk.reset", universe: 0 });
  });
});