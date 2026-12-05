//! SETUP · TÉCNICO + modais (S4): tabela/lote, saídas, adicionar fixture e o
//! assistente de primeira abertura.

import { describe, expect, it, vi } from "vitest";
import { act } from "react";
import { createRoot } from "react-dom/client";
import type {
  Command,
  EngineClient,
  FixtureDefInfo,
  FixtureInfo,
  GroupInfo,
  UniversePatchInfo,
} from "../protocol";
import { AppStore } from "../store";
import { SetupScreen, resetFirstRun } from "./SetupScreen";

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

const GROUPS: GroupInfo[] = [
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
  { manufacturer: "Robe", model: "Beam 7R", modes: [{ name: "16ch", channels: 16 }] },
];

const PATCH: UniversePatchInfo[] = [
  {
    universe: 0,
    name: "Art-Net 1",
    plugin: "ArtNet",
    output_ip: "192.168.0.10",
    output_uni: 0,
    transmit_mode: "Full",
  },
  {
    universe: 1,
    name: "Universo 2",
    plugin: null,
    output_ip: null,
    output_uni: null,
    transmit_mode: null,
  },
];

function setup({
  fixtures = SHOW_FIXTURES,
  defs = DEFS,
  groups = GROUPS,
  patch = PATCH,
  universes = 1,
  projectPath = "/tmp/shows/Culto_Domingo_Noite.qxw",
  // Com funções no projeto o assistente de primeira abertura não abre
  // (issue 14); o teste dele passa `functions: []`.
  functions = [{ id: 0, name: "ABERTURA", kind: "Scene" as const, running: false }],
}: {
  fixtures?: FixtureInfo[];
  defs?: FixtureDefInfo[];
  groups?: GroupInfo[];
  patch?: UniversePatchInfo[];
  universes?: number;
  projectPath?: string;
  functions?: { id: number; name: string; kind: "Scene"; running: boolean }[];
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
    project: { path: projectPath, dirty: true },
  });
  store.update((current) => ({ ...current, status: "open" }));
  store.apply({ event: "fixtures.list", fixtures });
  store.apply({ event: "fixture_defs.list", defs });
  store.apply({ event: "groups.list", groups });
  store.apply({ event: "functions.list", functions });
  store.apply({ event: "patch.list", universes: patch });
  const onBack = vi.fn();
  const container = document.createElement("div");
  document.body.append(container);
  const root = createRoot(container);
  act(() => root.render(<SetupScreen store={store} client={client} onBack={onBack} />));
  return { container, sent, store, onBack };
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

function input(container: HTMLElement, label: string): HTMLInputElement {
  const found = container.querySelector<HTMLInputElement>(`[aria-label="${label}"]`);
  if (!found) throw new Error(`input não encontrado: ${label}`);
  return found;
}

function setInput(element: HTMLInputElement, value: string) {
  const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
  act(() => {
    element.focus();
    setter.call(element, value);
    element.dispatchEvent(new Event("input", { bubbles: true }));
    element.blur();
  });
}

function openTechnical(container: HTMLElement) {
  act(() => button(container, "Técnico").click());
}

describe("SETUP · TÉCNICO + modais (S4)", () => {
  it("tabela densa, seleção e esc limpam a seleção", () => {
    const { container } = setup();
    openTechnical(container);
    const text = container.textContent ?? "";
    for (const header of [
      "FID",
      "NOME",
      "FIXTURE / MODO",
      "PATCH (UNIV.CH)",
      "CANAIS",
      "INV PAN",
      "INV TILT",
      "SWAP P/T",
      "CURVA DIMMER",
      "AÇÕES",
    ]) {
      expect(text).toContain(header);
    }
    expect(text).toContain("0 selecionados");
    expect(container.querySelectorAll("tbody tr").length).toBe(15);
    expect(input(container, "Patch da fixture 0").value).toBe("1.001");
    expect(input(container, "Nome da fixture 0").value).toBe("Par LED RGBW 01");

    act(() => (container.querySelector('[aria-label="Selecionar Par LED RGBW 01"]') as HTMLElement).click());
    expect(container.textContent).toContain("1 selecionado");
    act(() => window.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape" })));
    expect(container.textContent).toContain("0 selecionados");
  });

  it("salvar projeto e indicador de conexão no header (issues 37/44)", () => {
    const { container, sent, store } = setup();
    act(() =>
      (
        container.querySelector('button[aria-haspopup="menu"]') as HTMLButtonElement
      ).click(),
    );
    const save = () =>
      [...container.querySelectorAll("button")].find(
        (button) => button.textContent === "Salvar",
      ) as HTMLButtonElement;
    expect(save().disabled).toBe(false); // dirty no setup()
    act(() => save().click());
    expect(sent).toContainEqual({ cmd: "engine.save_project" });

    act(() => store.update((s) => ({ ...s, status: "closed" })));
    expect(container.textContent).toContain("Engine offline · reconectando");
    act(() => store.update((s) => ({ ...s, status: "open" })));
    expect(container.textContent).not.toContain("Engine offline");
  });

  it("edita nome, patch e modo com os comandos do engine", () => {
    const { container, sent } = setup();
    openTechnical(container);

    setInput(input(container, "Nome da fixture 0"), "Par Renomeado");
    expect(sent).toContainEqual({ cmd: "fixture.set_patch", id: 0, name: "Par Renomeado" });

    setInput(input(container, "Patch da fixture 1"), "2.100");
    expect(sent).toContainEqual({
      cmd: "fixture.set_patch",
      id: 1,
      universe: 1,
      address: 99,
    });

    const mode = container.querySelector<HTMLSelectElement>('[aria-label="Modo da fixture 0"]')!;
    act(() => {
      mode.value = "4ch";
      mode.dispatchEvent(new Event("change", { bubbles: true }));
    });
    expect(sent).toContainEqual({ cmd: "fixture.set_mode", id: 0, mode: "4ch" });
  });

  it("substitui a definição mantendo o patch (fixture.replace)", () => {
    const { container, sent } = setup();
    openTechnical(container);
    act(() =>
      (
        container.querySelector('[aria-label="Substituir Par LED RGBW 01"]') as HTMLElement
      ).click(),
    );
    const dialog = container.querySelector('[aria-label="Substituir fixture"]')!;
    expect(dialog.textContent).toContain("Par LED RGBW · 7ch");
    setInput(
      dialog.querySelector<HTMLInputElement>('input[aria-label="Buscar modelo para substituir"]')!,
      "dimmer",
    );
    act(() =>
      (
        dialog.querySelector('[aria-label="Substituir por Genérico Dimmer 1ch"]') as HTMLElement
      ).click(),
    );
    act(() => button(dialog as HTMLElement, "Substituir").click());
    expect(sent).toContainEqual({
      cmd: "fixture.replace",
      id: 0,
      manufacturer: "Genérico",
      model: "Dimmer",
      mode: "1ch",
    });
  });

  it("lote reendereça em sequência a partir do primeiro bloco livre", () => {
    const fixtures = [
      fixture({ id: 0, name: "A", address: 0, channels: 3 }),
      fixture({ id: 1, name: "B", address: 9, channels: 3 }),
      fixture({ id: 2, name: "C", address: 19, channels: 3 }),
    ];
    const { container, sent } = setup({ fixtures, groups: [] });
    openTechnical(container);
    act(() => (container.querySelector('[aria-label="Selecionar A"]') as HTMLElement).click());
    act(() => (container.querySelector('[aria-label="Selecionar C"]') as HTMLElement).click());
    act(() => button(container, "Reendereçar sequencial").click());

    expect(sent).toEqual([
      { cmd: "fixture.set_patch", id: 0, universe: 0, address: 0 },
      { cmd: "fixture.set_patch", id: 2, universe: 0, address: 3 },
      { cmd: "query.fixtures" },
    ]);
    expect(container.textContent).toContain("0 selecionados");
  });

  it("lote e linha excluem em 2 toques; o 1º toque não emite (issue 40)", () => {
    const fixtures = [
      fixture({ id: 0, name: "A", address: 0, channels: 3 }),
      fixture({ id: 1, name: "B", address: 3, channels: 3 }),
      fixture({ id: 2, name: "C", address: 6, channels: 3 }),
    ];
    const { container, sent } = setup({ fixtures, groups: [] });
    openTechnical(container);

    // Linha: 1º toque arma, cancelar não emite, confirmar emite.
    act(() => (container.querySelector('[aria-label="Excluir C"]') as HTMLElement).click());
    expect(sent).toEqual([]);
    act(() => (container.querySelector('[aria-label="Cancelar excluir C"]') as HTMLElement).click());
    expect(sent).toEqual([]);
    act(() => (container.querySelector('[aria-label="Excluir C"]') as HTMLElement).click());
    act(() =>
      (container.querySelector('[aria-label="Confirmar excluir C"]') as HTMLElement).click(),
    );
    expect(sent).toEqual([
      { cmd: "fixture.delete", id: 2 },
      { cmd: "query.fixtures" },
    ]);
    sent.length = 0;

    // Lote: 1º toque arma, confirmar emite para todos os selecionados.
    act(() => (container.querySelector('[aria-label="Selecionar A"]') as HTMLElement).click());
    act(() => (container.querySelector('[aria-label="Selecionar B"]') as HTMLElement).click());
    act(() => button(container, "Excluir").click());
    expect(sent).toEqual([]);
    act(() => (container.querySelector('[aria-label="Confirmar exclusão"]') as HTMLElement).click());
    expect(sent).toEqual([
      { cmd: "fixture.delete", id: 0 },
      { cmd: "fixture.delete", id: 1 },
      { cmd: "query.fixtures" },
    ]);
  });

  it("trocar modo DMX em lote usa os modos da definição (issue 09)", () => {
    const fixtures = [
      fixture({ id: 0, name: "A", address: 0, channels: 7, mode: "7ch", model: "Par LED RGBW" }),
      fixture({ id: 1, name: "B", address: 7, channels: 7, mode: "7ch", model: "Par LED RGBW" }),
    ];
    const { container, sent } = setup({ fixtures, groups: [] });
    openTechnical(container);

    act(() => (container.querySelector('[aria-label="Selecionar A"]') as HTMLElement).click());
    act(() => (container.querySelector('[aria-label="Selecionar B"]') as HTMLElement).click());
    act(() => button(container, "Trocar modo DMX").click());

    const dialog = container.querySelector('[aria-label="Trocar modo DMX em lote"]')!;
    const select = dialog.querySelector('select[aria-label="Modo destino"]') as HTMLSelectElement;
    // Mesmo modo atual (7ch) nas duas: a lista vem da definição (4ch/7ch).
    expect([...select.options].map((option) => option.value)).toEqual(["4ch", "7ch"]);
    act(() => {
      select.value = "4ch";
      select.dispatchEvent(new Event("change", { bubbles: true }));
    });
    act(() => button(dialog as HTMLElement, "Aplicar").click());

    expect(sent).toContainEqual({ cmd: "fixture.set_mode", id: 0, mode: "4ch" });
    expect(sent).toContainEqual({ cmd: "fixture.set_mode", id: 1, mode: "4ch" });
    expect(sent).toContainEqual({ cmd: "query.fixtures" });
  });

  it("modelos mistos só oferecem os modos em comum (issue 09)", () => {
    const defs: FixtureDefInfo[] = [
      {
        manufacturer: "Genérico",
        model: "A",
        modes: [
          { name: "3ch", channels: 3 },
          { name: "4ch", channels: 4 },
        ],
      },
      {
        manufacturer: "Genérico",
        model: "B",
        modes: [
          { name: "4ch", channels: 4 },
          { name: "7ch", channels: 7 },
        ],
      },
    ];
    const fixtures = [
      fixture({ id: 0, name: "A", address: 0, channels: 3, mode: "3ch", model: "A" }),
      fixture({ id: 1, name: "B", address: 3, channels: 7, mode: "7ch", model: "B" }),
    ];
    const { container, sent } = setup({ fixtures, defs, groups: [] });
    openTechnical(container);

    act(() => (container.querySelector('[aria-label="Selecionar A"]') as HTMLElement).click());
    act(() => (container.querySelector('[aria-label="Selecionar B"]') as HTMLElement).click());
    act(() => button(container, "Trocar modo DMX").click());

    const dialog = container.querySelector('[aria-label="Trocar modo DMX em lote"]')!;
    const select = dialog.querySelector('select[aria-label="Modo destino"]') as HTMLSelectElement;
    expect([...select.options].map((option) => option.value)).toEqual(["4ch"]);
    act(() => button(dialog as HTMLElement, "Aplicar").click());

    expect(sent).toContainEqual({ cmd: "fixture.set_mode", id: 0, mode: "4ch" });
    expect(sent).toContainEqual({ cmd: "fixture.set_mode", id: 1, mode: "4ch" });
  });

  it("conflito aparece na tabela e reusa o alerta da S3", () => {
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
    const { container } = setup({ fixtures, groups: [] });
    openTechnical(container);
    expect(container.textContent).toContain("Conflito DMX detectado nos canais 022–028.");
    expect(container.querySelectorAll('input[data-conflict="true"]').length).toBe(2);
  });

  it("modal de saídas deriva status e aplica patch.set_output", () => {
    const { container, sent, store } = setup({ universes: 2 });
    act(() => buttonContaining(container, "Saídas DMX / Rede").click());
    const dialog = container.querySelector<HTMLElement>('[role="dialog"]')!;
    expect(dialog.textContent).toContain(
      "Cada universo interno do show é enviado para uma saída física ou de rede.",
    );
    // No header, sem status ainda: "Sem saída" (issue 18).
    expect(container.textContent).toContain("Sem saída");
    // O status real vem do `output.state` (Hz medidos no host).
    act(() =>
      store.apply({
        event: "output.state",
        outputs: [
          { universe: 0, transmitting: true, hz: 40.2 },
          { universe: 1, transmitting: false, hz: 0 },
        ],
      }),
    );
    expect(dialog.textContent).toContain("Transmitindo 40Hz");
    expect(dialog.textContent).toContain("Offline");
    expect(container.textContent).toContain("Saída ativa");
    const protocol = dialog.querySelector<HTMLSelectElement>(
      '[aria-label="Protocolo do universo 1"]',
    )!;
    expect(protocol.value).toBe("ArtNet");
    const usb = [...protocol.options].find((option) => option.textContent === "Auto USB-DMX")!;
    expect(usb.disabled).toBe(true);

    setInput(input(dialog, "IP do universo 1"), "10.0.0.5");
    setInput(input(dialog, "Universo de saída do universo 1"), "3");
    const mode = dialog.querySelector<HTMLSelectElement>(
      '[aria-label="Modo de transmissão do universo 1"]',
    )!;
    act(() => {
      mode.value = "Partial";
      mode.dispatchEvent(new Event("change", { bubbles: true }));
    });
    act(() => button(dialog, "Aplicar").click());

    expect(sent).toContainEqual({
      cmd: "patch.set_output",
      universe: 0,
      output_ip: "10.0.0.5",
      output_uni: 3,
      transmit_mode: "Partial",
    });
    // Nada mudou no universo 1: nenhum comendo é enviado (issue 47).
    expect(sent).not.toContainEqual({ cmd: "patch.set_output", universe: 1 });
    expect(sent).toContainEqual({ cmd: "query.patch" });
    expect(container.querySelector('[role="dialog"]')).toBeNull();
  });

  it("modal SAÍDAS: aplicar sem mexer em nada não emite; limpar IP remove destino (issue 47)", () => {
    // patch vem do setup com output_ip/uni/mode já preenchidos (universo 0).
    const { container, sent } = setup({ universes: 2 });
    const open = () => act(() => buttonContaining(container, "Saídas DMX / Rede").click());

    open();
    act(() => button(container, "Aplicar").click());
    expect(sent).toEqual([{ cmd: "query.patch" }]); // nenhum patch.set_output

    // Limpar o IP e confirmar: output_ip="" remove o destino no host.
    sent.length = 0;
    open();
    const dialog = container.querySelector<HTMLElement>('[role="dialog"]')!;
    setInput(input(dialog, "IP do universo 1"), "");
    act(() => button(dialog, "Aplicar").click());
    expect(sent).toContainEqual({
      cmd: "patch.set_output",
      universe: 0,
      output_ip: "",
    });
    expect(sent).not.toContainEqual({ cmd: "patch.set_output", universe: 1 });
  });

  it("modais fecham com esc, X e click fora", () => {
    const { container } = setup();
    const open = () => act(() => buttonContaining(container, "Saídas DMX / Rede").click());

    open();
    act(() => window.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape" })));
    expect(container.querySelector('[role="dialog"]')).toBeNull();

    open();
    act(() => (container.querySelector('[role="dialog"] [aria-label="Fechar"]') as HTMLElement).click());
    expect(container.querySelector('[role="dialog"]')).toBeNull();

    open();
    act(() => (container.querySelector("[data-modal]") as HTMLElement).click());
    expect(container.querySelector('[role="dialog"]')).toBeNull();
  });

  it("adicionar genérico: quantidade, próximo livre e append no grupo", () => {
    const base = [
      fixture({
        id: 0,
        name: "Par LED RGBW 01",
        address: 0,
        channels: 7,
        mode: "7ch",
        model: "Par LED RGBW",
      }),
    ];
    const groups: GroupInfo[] = [{ id: 0, name: "Palco", fixtures: [0], size: { x: 1, y: 1 }, master: 255 }];
    const { container, sent } = setup({ fixtures: base, groups });
    act(() =>
      (container.querySelector('[aria-label="Adicionar Par LED RGBW 4ch"]') as HTMLElement).click(),
    );
    const dialog = container.querySelector<HTMLElement>('[role="dialog"]')!;
    expect(dialog.textContent).toContain("Par LED RGBW · 4 ch");
    expect(input(dialog, "Endereço inicial").value).toBe("1.008");
    expect(dialog.textContent).toContain("4 canais reservados");
    expect(dialog.querySelector<HTMLSelectElement>('[aria-label="Grupo de destino"]')!.value).toBe("0");

    act(() =>
      (dialog.querySelector('[aria-label="Aumentar quantidade"]') as HTMLElement).click(),
    );
    expect(dialog.textContent).toContain("8 canais reservados");
    act(() => button(dialog, "Adicionar").click());

    expect(sent).toEqual([
      {
        cmd: "fixture.add",
        manufacturer: "Genérico",
        model: "Par LED RGBW",
        mode: "4ch",
        universe: 0,
        address: 7,
        name: "Par LED RGBW 02",
        group: 0,
      },
      {
        cmd: "fixture.add",
        manufacturer: "Genérico",
        model: "Par LED RGBW",
        mode: "4ch",
        universe: 0,
        address: 11,
        name: "Par LED RGBW 03",
        group: 0,
      },
    ]);
  });

  it("universo inexistente é recusado na UI (issue 45)", () => {
    const { container, sent } = setup({ universes: 1, groups: [] });
    act(() =>
      (container.querySelector('[aria-label="Adicionar Par LED RGBW 4ch"]') as HTMLElement).click(),
    );
    const dialog = container.querySelector<HTMLElement>('[role="dialog"]')!;
    setInput(input(dialog, "Endereço inicial"), "3.001");
    expect(dialog.textContent).toContain("universo 3 não existe");
    act(() => button(dialog, "Adicionar").click());
    expect(sent).toEqual([]);
  });

  it("adicionar da biblioteca usa o modo do fixture clicado e não herda grupo", () => {    const base = [
      fixture({
        id: 0,
        name: "Beam 7R 01",
        address: 0,
        channels: 16,
        mode: "16ch",
        manufacturer: "Robe",
        model: "Beam 7R",
      }),
    ];
    const { container, sent } = setup({ fixtures: base, groups: [] });
    act(() => (container.querySelector('[aria-label="Adicionar Beam 7R 16ch"]') as HTMLElement).click());
    const dialog = container.querySelector<HTMLElement>('[role="dialog"]')!;
    expect(dialog.textContent).toContain("Beam 7R · 16 ch");
    expect(dialog.querySelector<HTMLSelectElement>('[aria-label="Grupo de destino"]')!.value).toBe("");
    expect(input(dialog, "Endereço inicial").value).toBe("1.017");
    act(() => button(dialog, "Adicionar").click());

    expect(sent).toEqual([
      {
        cmd: "fixture.add",
        manufacturer: "Robe",
        model: "Beam 7R",
        mode: "16ch",
        universe: 0,
        address: 16,
        name: "Beam 7R 02",
      },
    ]);
  });

  it("assistente abre com palco pronto, abre o wizard e tela limpa fecha", () => {
    resetFirstRun();

    // Sem fixtures não há "palco pronto": o assistente não abre.
    const empty = setup({ fixtures: [], functions: [] });
    expect(empty.container.querySelector('[role="dialog"]')).toBeNull();

    // Palco patchado + console vazio → assistente abre uma vez por sessão.
    const first = setup({ functions: [] });
    expect(first.container.textContent).toContain("Seu palco está pronto!");
    expect(first.container.textContent).toContain("Como deseja começar?");
    expect(first.container.textContent).toContain("Abrir assistente de cenas");
    act(() => buttonContaining(first.container, "Abrir assistente de cenas").click());
    expect(first.sent).toContainEqual({ cmd: "query.scene_wizard" });
    expect(first.container.textContent).toContain("Assistente de cenas");

    // Relatório fake do host: 4 grupos × (DIM 100% + Vermelho).
    const report = {
      event: "scene_wizard.state" as const,
      fixtures: 15,
      without_def: [],
      ungrouped: [],
      groups: GROUPS.map((group) => ({
        id: group.id,
        name: group.name,
        fixtures: group.fixtures.length,
        looks: [
          { category: "dimmer" as const, name: "DIM 100%" },
          { category: "color" as const, name: "Vermelho" },
        ],
        matrix: false,
        without_def: [],
      })),
      suggested_groups: [],
      scripts: [],
    };
    act(() => first.store.apply(report));
    act(() => buttonContaining(first.container, "Avançar →").click());
    const generate = buttonContaining(first.container, "Gerar 8 cenas");
    expect(generate.hasAttribute("disabled")).toBe(false);
    act(() => generate.click());
    expect(first.sent).toContainEqual({
      cmd: "console.generate_scenes",
      groups: [0, 1, 2, 3],
      categories: ["dimmer", "color"],
      matrix_scripts: [],
      brighten: false,
      create_groups: false,
    });
    expect(first.container.querySelector('[role="dialog"]')).toBeNull();

    const second = setup({ functions: [] });
    expect(second.container.querySelector('[role="dialog"]')).toBeNull();

    // "Começar com tela limpa" só fecha (sem comando de geração).
    resetFirstRun();
    const third = setup({ functions: [] });
    act(() => buttonContaining(third.container, "Começar com a tela limpa").click());
    expect(third.container.querySelector('[role="dialog"]')).toBeNull();
    expect(third.sent).not.toContainEqual({ cmd: "console.generate_scenes" });
  });
});