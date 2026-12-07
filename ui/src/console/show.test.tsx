//! SHOW · LIVE (S1): pools, grade de cenas e bancadas em cima de estado fake —
//! os critérios da issue 03 (kind/estado das células, toggle, criação/storage,
//! fader e metas).

import { afterEach, describe, expect, it } from "vitest";
import { act } from "react";
import { createRoot } from "react-dom/client";
import type { Command, EngineClient, WidgetInfo } from "../protocol";
import { AppStore } from "../store";
import { ConsoleApp } from "./ConsoleApp";

function widget(partial: Partial<WidgetInfo> & { id: number; kind: string }): WidgetInfo {
  return {
    caption: "",
    parent: null,
    x: 0,
    y: 0,
    width: 80,
    height: 80,
    visible: true,
    frame_style: "None",
    background: "Default",
    foreground: "Default",
    font: "Default",
    action: null,
    function: null,
    slider_mode: null,
    widget_style: null,
    inverted: null,
    low_limit: null,
    high_limit: null,
    pages: null,
    page: null,
    disabled: null,
    allow_children: null,
    show_header: null,
    key: null,
    presets: [],
    ...partial,
  };
}

function clickButton(container: HTMLElement, label: string) {
  const button = [...container.querySelectorAll("button")].find(
    (candidate) => candidate.textContent === label,
  );
  if (!button) throw new Error(`não encontrado: ${label}`);
  act(() => button.click());
}

function setup() {
  localStorage.clear();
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
    event: "palettes.list",
    palettes: [
      { id: 0, type: "Color", name: "Branco Quente", value: "#FFE9C4" },
      { id: 1, type: "PanTilt", name: "DOWN CENTER", value: "128,96" },
    ],
  });
  store.apply({
    event: "widgets.list",
    width: 1920,
    height: 1080,
    widgets: [
      widget({
        id: 10,
        kind: "slider",
        caption: "Global Transition",
        slider_mode: "global_transition",
      }),
    ],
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
  act(() => root.render(<ConsoleApp store={store} client={client} />));
  return { container, sent, store, root };
}

/// Abre a nomeação inline de uma célula vazia e confirma.
function nameScene(container: HTMLElement, label: string, name: string) {
  act(() => (container.querySelector(`[aria-label="${label}"]`) as HTMLElement).click());
  const input = container.querySelector('input[aria-label="Nome da cena"]') as HTMLInputElement;
  const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
  act(() => {
    setter.call(input, name);
    input.dispatchEvent(new Event("input", { bubbles: true }));
  });
  const form = container.querySelector('form[aria-label^="Nome da célula"]')!;
  act(() => form.dispatchEvent(new Event("submit", { bubbles: true, cancelable: true })));
}

describe("SHOW · LIVE (S1)", () => {
  it("grade por kind/estado com fade da cena e metas", () => {
    const { container } = setup();
    expect(container.textContent).toContain("PLAYBACK · PÁGINA 1");
    // Só cenas contam no meta (não a RGBMatrix PISCO A) — item 2, issue 38.
    expect(container.textContent).toContain("1/48 CENAS");

    const abertura = container.querySelector('[aria-label="Cena 01 ABERTURA"]')!;
    expect(abertura.getAttribute("data-tone")).toBe("accent");
    expect(abertura.getAttribute("data-running")).toBe("false");
    expect(abertura.textContent).toContain("3.5s");

    const pisco = container.querySelector('[aria-label="Função 02 PISCO A"]')!;
    expect(pisco.getAttribute("data-tone")).toBe("danger");
    expect(pisco.getAttribute("data-running")).toBe("true");
  });

  it("clique liga/desliga a função", () => {
    const { container, sent } = setup();
    act(() =>
      (container.querySelector('[aria-label="Cena 01 ABERTURA"]') as HTMLElement).click(),
    );
    expect(sent).toContainEqual({ cmd: "function.set_status", id: 0, status: "running" });

    act(() => (container.querySelector('[aria-label="Função 02 PISCO A"]') as HTMLElement).click());
    expect(sent).toContainEqual({ cmd: "function.set_status", id: 4, status: "stopped" });
  });

  it("célula vazia cria cena; STORE armado grava o dump atual", () => {
    const { container, sent } = setup();
    nameScene(container, "Célula 03 vazia", "Cena teste");
    expect(sent).toContainEqual({ cmd: "scene.create", name: "Cena teste", page: 0, slot: 2 });

    const storeButton = [...container.querySelectorAll("button")].find(
      (button) => button.textContent === "Store",
    )!;
    act(() => storeButton.click());
    nameScene(container, "Célula 04 vazia", "Cena teste");
    expect(sent).toContainEqual({
      cmd: "dmxdump.to_scene",
      name: "Cena teste",
      nonzero_only: true,
      page: 0,
      slot: 3,
    });
  });

  it("STORE armado sobre célula ocupada grava na cena vinculada (issue 13)", () => {
    const { container, sent, store } = setup();
    // Programmer com valores → há o que gravar.
    act(() =>
      store.apply({
        event: "programmer.state",
        selection: [0],
        values: [{ fixture: 0, channel: 1, value: 200 }],
        origin: null,
        blind: false,
        fixture_values: [],
      }),
    );
    const storeButton = [...container.querySelectorAll("button")].find(
      (button) => button.textContent === "Store",
    )!;
    act(() => storeButton.click());
    act(() => (container.querySelector('[aria-label="Cena 01 ABERTURA"]') as HTMLElement).click());
    // Célula ocupada pede Merge/Overwrite (issue 11/12).
    clickButton(container, "Merge");
    expect(sent).toContainEqual({
      cmd: "programmer.store",
      name: "ABERTURA",
      page: 0,
      slot: 0,
      mode: "merge",
    });
    // Com o STORE armado o clique não liga/desliga a função.
    expect(sent).not.toContainEqual({ cmd: "function.set_status", id: 0, status: "running" });
  });

  it("STORE armado sobre Collection aceita novo STORE (issue 12)", () => {
    const { container, sent, store } = setup();
    act(() =>
      store.apply({
        event: "functions.list",
        functions: [
          { id: 0, name: "ABERTURA", kind: "Scene", running: false },
          { id: 4, name: "PISCO A", kind: "RGBMatrix", running: true },
          { id: 5, name: "COL", kind: "Collection", running: false },
        ],
      }),
    );
    act(() =>
      store.apply({
        event: "programmer.state",
        selection: [0],
        values: [{ fixture: 0, channel: 1, value: 200 }],
        origin: null,
        blind: false,
        fixture_values: [],
      }),
    );
    const storeButton = [...container.querySelectorAll("button")].find(
      (button) => button.textContent === "Store",
    )!;
    act(() => storeButton.click());
    act(() => (container.querySelector('[aria-label="Função 03 COL"]') as HTMLElement).click());
    expect(container.querySelector('[aria-label="Gravar na célula 03"]')).not.toBeNull();
    clickButton(container, "Overwrite");
    expect(sent).toContainEqual({
      cmd: "programmer.store",
      name: "COL",
      page: 0,
      slot: 2,
      mode: "overwrite",
    });
  });

  it("página de console: slots estáveis com lacunas (issue 12)", () => {
    const { container, store } = setup();
    // Sem bloco no `.qxw`: sequencial (ABERTURA 01, PISCO 02).
    expect(container.querySelector('[aria-label="Cena 01 ABERTURA"]')).toBeTruthy();
    expect(container.querySelector('[aria-label="Função 02 PISCO A"]')).toBeTruthy();

    // Com página: PISCO no slot 4 (célula 05); ABERTURA solta preenche a lacuna 01.
    act(() =>
      store.apply({
        event: "console.list",
        pages: [{ id: 0, name: "", cells: [{ slot: 4, function: 4 }] }],
      }),
    );
    expect(container.querySelector('[aria-label="Função 05 PISCO A"]')).toBeTruthy();
    expect(container.querySelector('[aria-label="Função 02 PISCO A"]')).toBeNull();
    expect(container.querySelector('[aria-label="Cena 01 ABERTURA"]')).toBeTruthy();
    expect(container.querySelector('[aria-label="Célula 02 vazia"]')).toBeTruthy();
  });

  it("páginas: navegação, criar, mover, desvincular e vincular (issue 34)", () => {
    const { container, sent, store } = setup();
    act(() =>
      store.apply({
        event: "console.list",
        pages: [{ id: 0, name: "", cells: [{ slot: 0, function: 0 }] }, { id: 1, name: "", cells: [] }],
      }),
    );
    expect(container.textContent).toContain("PLAYBACK · PÁGINA 1");
    expect(container.querySelector('[aria-label="Cena 01 ABERTURA"]')).toBeTruthy();

    // Navegação ‹/›; a página 2 é layout explícito (sem soltas preenchendo).
    act(() => (container.querySelector('[aria-label="Próxima página"]') as HTMLElement).click());
    expect(container.textContent).toContain("PLAYBACK · PÁGINA 2");
    expect(container.querySelector('[aria-label="Célula 01 vazia"]')).toBeTruthy();
    act(() => (container.querySelector('[aria-label="Página anterior"]') as HTMLElement).click());
    expect(container.textContent).toContain("PLAYBACK · PÁGINA 1");

    const menuItem = (label: string): HTMLElement | undefined =>
      [...container.querySelectorAll('[role="menuitem"]')].find(
        (item) => item.textContent === label,
      ) as HTMLElement | undefined;
    const openCellMenu = (label: string) => {
      act(() =>
        (container.querySelector(`[aria-label="${label}"]`) as HTMLElement).dispatchEvent(
          new MouseEvent("contextmenu", { bubbles: true, cancelable: true }),
        ),
      );
    };

    // Mover: menu da célula 01 → "Mover para…" → clique na célula 05 vazia.
    openCellMenu("Cena 01 ABERTURA");
    act(() => menuItem("Mover para…")!.click());
    expect(container.textContent).toContain("MOVER: CLIQUE NO DESTINO");
    act(() => (container.querySelector('[aria-label="Célula 05 vazia"]') as HTMLElement).click());
    expect(sent).toContainEqual({ cmd: "console.set_cell", page: 0, slot: 4, function: 0 });
    expect(sent).toContainEqual({ cmd: "console.set_cell", page: 0, slot: 0, function: null });

    // Desvincular pelo menu (a store ainda mostra o vínculo antigo).
    openCellMenu("Cena 01 ABERTURA");
    act(() => menuItem("Desvincular")!.click());
    expect(sent).toContainEqual({ cmd: "console.set_cell", page: 0, slot: 0, function: null });

    // Vincular função…: menu da célula vazia → modal → escolher PISCO A.
    openCellMenu("Célula 03 vazia");
    act(() => menuItem("Vincular função…")!.click());
    const dialog = container.querySelector('[aria-label="Vincular função à célula 03"]')!;
    expect(dialog).toBeTruthy();
    act(() =>
      [...dialog.querySelectorAll("button")]
        .find((button) => button.textContent?.includes("PISCO A"))!
        .click(),
    );
    expect(sent).toContainEqual({ cmd: "console.set_cell", page: 0, slot: 2, function: 4 });

    // + cria página (`console.add_page`) e a grade pula para ela.
    act(() => (container.querySelector('[aria-label="Nova página"]') as HTMLElement).click());
    expect(sent).toContainEqual({ cmd: "console.add_page" });
    act(() =>
      store.apply({
        event: "console.list",
        pages: [
          { id: 0, name: "", cells: [{ slot: 0, function: 0 }] },
          { id: 1, name: "", cells: [] },
          { id: 2, name: "", cells: [] },
        ],
      }),
    );
    expect(container.textContent).toContain("PLAYBACK · PÁGINA 3");
  });

  it("página nomeada pelo wizard aparece no cabeçalho da grade", () => {
    const { container, store } = setup();
    act(() =>
      store.apply({
        event: "console.list",
        pages: [{ id: 0, name: "Cores", cells: [] }],
      }),
    );
    expect(container.textContent).toContain("PLAYBACK · CORES");
  });

  it("pools de paletas: swatch de cor e aplicar paleta nos selecionados", () => {
    const { container, sent } = setup();
    const swatch = container.querySelector('[aria-label="Cor Branco Quente"]') as HTMLElement;
    expect(swatch).toBeTruthy();
    expect(swatch.style.backgroundColor).toBe("rgb(255, 233, 196)");

    const position = [...container.querySelectorAll("button")].find((button) =>
      button.textContent?.includes("DOWN CENTER"),
    )!;
    expect(position).toBeTruthy();
    act(() => position.click());
    // E2: no LIVE o clique aplica ao vivo com o fade musical (BPM 0 = 500 ms).
    expect(sent).toContainEqual({
      cmd: "palette.apply",
      palette_id: 1,
      fixture_ids: [],
      fade_ms: 500,
    });
  });

  it("capturar preset por grupo do programmer (M4)", () => {
    const { container, sent } = setup();
    // "+" do pool de CORES abre o menu; "Capturar do programmer…" abre o
    // formulário; nome + Capturar → palette.capture.
    const menuItem = (label: string): HTMLElement | undefined =>
      [...container.querySelectorAll('[role="menuitem"]')].find(
        (item) => item.textContent === label,
      ) as HTMLElement | undefined;
    act(() => (container.querySelector('[aria-label="Adicionar cores"]') as HTMLElement).click());
    act(() => menuItem("Capturar do programmer…")!.click());
    const form = container.querySelector('form[aria-label="Editar paleta"]')!;
    expect(form).toBeTruthy();
    const name = form.querySelector('input[aria-label="Nome da paleta"]') as HTMLInputElement;
    const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
    act(() => {
      setter.call(name, "Azul Capturado");
      name.dispatchEvent(new Event("input", { bubbles: true }));
    });
    const group = form.querySelector('select[aria-label="Grupo do preset"]') as HTMLSelectElement;
    expect(group.value).toBe("Color");
    const capture = [...form.querySelectorAll("button")].find(
      (button) => button.textContent === "Capturar",
    )!;
    act(() => capture.click());
    expect(sent).toContainEqual({
      cmd: "palette.capture",
      group: "Color",
      name: "Azul Capturado",
    });

    // Na seção de posições o grupo padrão é Position.
    act(() =>
      (container.querySelector('[aria-label="Adicionar posições & efeitos"]') as HTMLElement).click(),
    );
    act(() => menuItem("Capturar do programmer…")!.click());
    const positionForm = container.querySelector('form[aria-label="Editar paleta"]')!;
    const positionGroup = positionForm.querySelector(
      'select[aria-label="Grupo do preset"]',
    ) as HTMLSelectElement;
    expect(positionGroup.value).toBe("Position");
    act(() => {
      positionGroup.value = "Focus";
      positionGroup.dispatchEvent(new Event("change", { bubbles: true }));
    });
    const positionName = positionForm.querySelector(
      'input[aria-label="Nome da paleta"]',
    ) as HTMLInputElement;
    act(() => {
      setter.call(positionName, "Foco Suave");
      positionName.dispatchEvent(new Event("input", { bubbles: true }));
    });
    act(() =>
      ([...positionForm.querySelectorAll("button")].find(
        (button) => button.textContent === "Capturar",
      ) as HTMLElement).click(),
    );
    expect(sent).toContainEqual({ cmd: "palette.capture", group: "Focus", name: "Foco Suave" });
  });

  it("editar paleta pelo menu do pool: renomear, valor e apagar (issue 21)", () => {
    const { container, sent } = setup();
    const swatch = container.querySelector('[aria-label="Cor Branco Quente"]') as HTMLElement;
    act(() =>
      swatch.dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true })),
    );
    const menuItem = (label: string): HTMLElement | undefined =>
      [...container.querySelectorAll('[role="menuitem"]')].find(
        (item) => item.textContent === label,
      ) as HTMLElement | undefined;

    // Editar…: formulário com nome/valor; Salvar emite rename + set_value.
    act(() => menuItem("Editar…")!.click());
    const form = container.querySelector('[aria-label="Editar paleta"]')!;
    const input = form.querySelector('input[aria-label="Nome da paleta"]') as HTMLInputElement;
    const value = form.querySelector('input[aria-label="Valor da paleta"]') as HTMLInputElement;
    expect(input.value).toBe("Branco Quente");
    const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
    act(() => {
      setter.call(input, "Branco Frio");
      input.dispatchEvent(new Event("input", { bubbles: true }));
      setter.call(value, "#FFFFFF");
      value.dispatchEvent(new Event("input", { bubbles: true }));
    });
    act(() => form.dispatchEvent(new Event("submit", { bubbles: true, cancelable: true })));
    expect(sent).toContainEqual({ cmd: "palette.rename", id: 0, name: "Branco Frio" });
    expect(sent).toContainEqual({ cmd: "palette.set_value", id: 0, value: "#FFFFFF" });

    // Apagar: 1º toque só arma; confirmar emite (a confirmação é nas posições).
    const positionButton = [...container.querySelectorAll("button")].find((button) =>
      button.textContent?.includes("DOWN CENTER"),
    )!;
    act(() =>
      positionButton.dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true })),
    );
    act(() => menuItem("Apagar")!.click());
    expect(sent).not.toContainEqual({ cmd: "palette.delete", id: 1 });
    const confirm = container.querySelector('[aria-label="Confirmar apagar paleta 1"]')!;
    act(() => (confirm as HTMLElement).click());
    expect(sent).toContainEqual({ cmd: "palette.delete", id: 1 });
  });

  it("pools de grupos: + nomeia e cria o grupo", () => {
    const { container, sent } = setup();
    act(() =>
      (container.querySelector('[aria-label="Adicionar grupos"]') as HTMLElement).click(),
    );
    const input = container.querySelector('input[aria-label="Nome do grupo"]') as HTMLInputElement;
    expect(input).toBeTruthy();

    const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
    act(() => {
      setter.call(input, "LATERAIS");
      input.dispatchEvent(new Event("input", { bubbles: true }));
    });
    // O fluxo pede as fixtures na criação (o Create fica desabilitado sem elas).
    const form = container.querySelector('form[aria-label="Criar grupo"]')!;
    act(() => form.dispatchEvent(new Event("submit", { bubbles: true, cancelable: true })));
    expect(sent).not.toContainEqual({ cmd: "group.create", name: "LATERAIS" });
    act(() =>
      (form.querySelector('input[aria-label="Incluir Par 02"]') as HTMLInputElement).click(),
    );
    act(() => form.dispatchEvent(new Event("submit", { bubbles: true, cancelable: true })));

    expect(sent).toContainEqual({ cmd: "group.create", name: "LATERAIS", fixtures: [1] });
    expect(container.querySelector('form[aria-label="Criar grupo"]')).toBeNull();
  });

  it("gerenciar grupos: renomear, editar fixtures e apagar (issue 35)", () => {
    const { container, sent, store } = setup();
    store.apply({
      event: "fixtures.list",
      fixtures: [
        { id: 0, name: "Par 01", universe: 0, address: 0, channels: 7, mode: "7ch", manufacturer: "G", model: "Par" },
        { id: 1, name: "Par 02", universe: 0, address: 7, channels: 7, mode: "7ch", manufacturer: "G", model: "Par" },
      ],
    });
    const group = () =>
      [...container.querySelectorAll("button")].find(
        (button) => button.textContent?.startsWith("FRONTAL"),
      )!;
    act(() =>
      group().dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true })),
    );
    const menuItem = (label: string): HTMLElement | undefined =>
      [...container.querySelectorAll('[role="menuitem"]')].find(
        (item) => item.textContent === label,
      ) as HTMLElement | undefined;

    // Renomear: input inline preenchido; submit vazio não emite, nome novo emite.
    act(() => menuItem("Renomear…")!.click());
    const form = container.querySelector('form[aria-label="Renomear grupo"]')!;
    expect(form).toBeTruthy();
    const input = form.querySelector('input[aria-label="Nome do grupo"]') as HTMLInputElement;
    expect(input.value).toBe("FRONTAL");
    const renamed = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
    act(() => {
      renamed.call(input, "   ");
      input.dispatchEvent(new Event("input", { bubbles: true }));
    });
    act(() => form.dispatchEvent(new Event("submit", { bubbles: true, cancelable: true })));
    expect(sent).toEqual([]);
    act(() => {
      renamed.call(input, "PALCO NOVO");
      input.dispatchEvent(new Event("input", { bubbles: true }));
    });
    act(() => form.dispatchEvent(new Event("submit", { bubbles: true, cancelable: true })));
    expect(sent).toContainEqual({ cmd: "group.rename", id: 0, name: "PALCO NOVO" });

    // Editar fixtures: modal com o grupo pré-marcado; o toggle remove e o
    // Aplicar manda o conjunto inteiro.
    act(() =>
      group().dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true })),
    );
    act(() => menuItem("Editar fixtures…")!.click());
    const dialog = container.querySelector('[aria-label="Editar fixtures de FRONTAL"]')!;
    expect(dialog).toBeTruthy();
    const include = dialog.querySelector('[aria-label="Incluir Par 02"]') as HTMLInputElement;
    expect(include.checked).toBe(true);
    act(() => include.click());
    const apply = [...dialog.querySelectorAll("button")].find(
      (button) => button.textContent === "Aplicar",
    )!;
    act(() => apply.click());
    expect(sent).toContainEqual({ cmd: "group.set_fixtures", id: 0, fixtures: [0] });

    // Apagar: menu arma a confirmação; ✕ cancela sem emitir; Apagar emite.
    act(() =>
      group().dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true })),
    );
    act(() => menuItem("Apagar")!.click());
    expect(container.textContent).toContain("apagar?");
    const cancel = container.querySelector('[aria-label="Cancelar apagar"]') as HTMLElement;
    act(() => cancel.click());
    expect(sent).not.toContainEqual({ cmd: "group.delete", id: 0 });
    act(() =>
      group().dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true })),
    );
    act(() => menuItem("Apagar")!.click());
    const confirm = [...container.querySelectorAll("button")].find(
      (button) => button.textContent === "Apagar",
    )!;
    act(() => confirm.click());
    expect(sent).toContainEqual({ cmd: "group.delete", id: 0 });
  });

  it("+ da grade (sem grupos) abre a nomeação e cancela com Esc", () => {
    const { container, sent, store } = setup();
    act(() => store.apply({ event: "groups.list", groups: [] }));
    const add = [...container.querySelectorAll("button")].find(
      (button) => !button.getAttribute("aria-label") && button.textContent === "+",
    )!;
    act(() => add.click());

    const input = container.querySelector('input[aria-label="Nome do grupo"]') as HTMLInputElement;
    expect(input.value).toBe("Grupo 1");
    act(() => input.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true })));
    expect(container.querySelector('form[aria-label="Criar grupo"]')).toBeNull();
    expect(sent).not.toContainEqual({ cmd: "group.create", name: "Grupo 1" });
  });

  it("drawer do EDIT: páginas de atributos e DMX OUT", () => {
    const { container, sent, store } = setup();
    const edit = [...container.querySelectorAll("button")].find(
      (button) => button.textContent === "Edit",
    )!;
    act(() => edit.click());
    expect(container.textContent).toContain("SELECIONADOS · 0");
    expect(container.textContent).toContain("selecione um grupo no pool");
    expect(container.textContent).toContain("DMX OUT · UNIV 1");
    // Assinatura única do ShowScreen (issue 06): `[0]` com o drawer aberto.
    expect(sent).toContainEqual({ cmd: "subscribe", channels: [0], channels_hz: 15 });
    expect(container.textContent).toContain("sem atributos controláveis");

    // O engine manda as páginas por feature group (Dimmer, Color, Position).
    act(() =>
      store.apply({
        event: "programmer.state",
        selection: [0],
        values: [],
        origin: null,
        blind: false,
        fixture_values: [],
        attribute_pages: [
          {
            group: "Dimmer",
            attributes: [
              { attribute: "Dimmer", label: "Dimmer", unit: "percent", max: 100, values: [{ fixture: 0, head: 0, value: 0 }] },
            ],
          },
          {
            group: "Color",
            attributes: [
              { attribute: "Red", label: "Red", unit: "percent", max: 100, values: [{ fixture: 0, head: 0, value: 100 }] },
            ],
          },
          {
            group: "Position",
            attributes: [
              { attribute: "Pan", label: "Pan", unit: "degrees", max: 360, values: [{ fixture: 0, head: 0, value: 180 }] },
            ],
          },
        ],
      }),
    );

    const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
    const dimmer = container.querySelector('input[aria-label="Dimmer"]') as HTMLInputElement;
    act(() => {
      setter.call(dimmer, "80");
      dimmer.dispatchEvent(new Event("input", { bubbles: true }));
    });
    expect(sent).toContainEqual({ cmd: "programmer.set_attribute", attribute: "Dimmer", value: 80 });

    act(() =>
      (container.querySelector('[aria-label="Página Color"]') as HTMLElement).click(),
    );
    const red = container.querySelector('input[aria-label="Red"]') as HTMLInputElement;
    act(() => {
      setter.call(red, "10");
      red.dispatchEvent(new Event("input", { bubbles: true }));
    });
    expect(sent).toContainEqual({ cmd: "programmer.set_attribute", attribute: "Red", value: 10 });

    act(() =>
      (container.querySelector('[aria-label="Página Position"]') as HTMLElement).click(),
    );
    const pan = container.querySelector('input[aria-label="Pan"]') as HTMLInputElement;
    expect(pan.max).toBe("360");
    act(() => {
      setter.call(pan, "90");
      pan.dispatchEvent(new Event("input", { bubbles: true }));
    });
    expect(sent).toContainEqual({ cmd: "programmer.set_attribute", attribute: "Pan", value: 90 });

    const clearBpm = container.querySelector('button[aria-label="Limpar BPM"]') as HTMLElement;
    act(() => clearBpm.click());
    expect(sent).toContainEqual({ cmd: "engine.set_bpm", bpm: 0 });

    act(() =>
      store.apply({
        event: "channels.values",
        universe: 0,
        from: 0,
        values: [1, 2, 3, 4, 5, 6],
      }),
    );
    expect(container.textContent).toContain("DMX OUT · UNIV 1");

    // Sair do EDIT (sem o palco aberto) cancela a assinatura do stream (issue 39).
    act(() =>
      [...container.querySelectorAll("button")].find((b) => b.textContent === "Live")!.click(),
    );
    expect(sent.filter((c) => c.cmd === "subscribe").at(-1)).toEqual({
      cmd: "subscribe",
      channels: [],
      channels_hz: 15,
    });
  });

  it("drawer reflete os atributos carregados no programmer (issue 30)", () => {
    const { container, store } = setup();
    act(() =>
      [...container.querySelectorAll("button")]
        .find((button) => button.textContent === "Edit")!
        .click(),
    );
    const input = (label: string) =>
      container.querySelector(`input[aria-label="${label}"]`) as HTMLInputElement;
    expect(input("Dimmer")).toBeNull(); // sem páginas até o engine responder

    // Carregar cena: o engine resolve os atributos da seleção (%, graus).
    act(() =>
      store.apply({
        event: "programmer.state",
        selection: [0],
        values: [{ fixture: 0, channel: 0, value: 224 }],
        origin: 0,
        blind: false,
        fixture_values: [],
        attribute_pages: [
          {
            group: "Dimmer",
            attributes: [
              { attribute: "MasterDimmer", label: "Master dimmer", unit: "percent", max: 100, values: [{ fixture: 0, head: 0, value: 87.8 }] },
            ],
          },
          {
            group: "Color",
            attributes: [
              { attribute: "Red", label: "Red", unit: "percent", max: 100, values: [{ fixture: 0, head: 0, value: 100 }] },
              { attribute: "Green", label: "Green", unit: "percent", max: 100, values: [{ fixture: 0, head: 0, value: 47.8 }] },
              { attribute: "Blue", label: "Blue", unit: "percent", max: 100, values: [{ fixture: 0, head: 0, value: 18 }] },
            ],
          },
          {
            group: "Position",
            attributes: [
              { attribute: "Pan", label: "Pan", unit: "degrees", max: 360, values: [{ fixture: 0, head: 0, value: 128 }] },
              { attribute: "Tilt", label: "Tilt", unit: "degrees", max: 270, values: [{ fixture: 0, head: 0, value: 96 }] },
            ],
          },
        ],
      }),
    );
    expect(input("Master dimmer").value).toBe("87.8");
    act(() =>
      (container.querySelector('[aria-label="Página Color"]') as HTMLElement).click(),
    );
    expect(input("Red").value).toBe("100");
    expect(input("Green").value).toBe("47.8");
    expect(input("Blue").value).toBe("18");
    act(() =>
      (container.querySelector('[aria-label="Página Position"]') as HTMLElement).click(),
    );
    expect(input("Pan").value).toBe("128");
    expect(input("Tilt").value).toBe("96");

    // CLEAR/edição sem atributos → volta ao estado vazio.
    act(() =>
      store.apply({
        event: "programmer.state",
        selection: [],
        values: [],
        origin: null,
        blind: false,
        fixture_values: [],
        attribute_pages: [],
      }),
    );
    expect(container.textContent).toContain("sem atributos controláveis");
  });

  it("atalhos: configurar numa cena e usar no modo Atalhos (bloqueia digitação)", () => {
    const { container, sent, store } = setup();
    const dockButton = (label: string) =>
      [...container.querySelectorAll("button")].find(
        (button) => button.textContent === label,
      ) as HTMLElement;
    const configure = dockButton("Teclas");
    act(() => configure.click());
    expect(container.textContent).toContain("TECLAS: CLIQUE NA CENA E PRESSIONE A TECLA");

    // Configurando, o clique só escolhe a célula (não dispara a cena).
    const cell = container.querySelector('[aria-label="Cena 01 ABERTURA"]') as HTMLElement;
    act(() => cell.click());
    expect(sent).not.toContainEqual({ cmd: "function.set_status", id: 0, status: "running" });
    act(() => window.dispatchEvent(new KeyboardEvent("keydown", { key: "1", bubbles: true })));
    expect(container.querySelector('[data-shortcut="1"]')).toBeTruthy();
    // O atalho é gravado no projeto (e no cache local).
    expect(sent).toContainEqual({
      cmd: "console.set_shortcuts",
      shortcuts: [{ key: "1", function: 0 }],
    });

    // Sai da configuração e liga o uso.
    act(() => configure.click());
    const play = dockButton("Atalhos");
    act(() => play.click());
    act(() => window.dispatchEvent(new KeyboardEvent("keydown", { key: "1", bubbles: true })));
    expect(sent).toContainEqual({ cmd: "function.set_status", id: 0, status: "running" });

    // Digitação bloqueada no modo Atalhos; Cmd+S continua passando.
    const typing = new KeyboardEvent("keydown", { key: "x", bubbles: true, cancelable: true });
    act(() => window.dispatchEvent(typing));
    expect(typing.defaultPrevented).toBe(true);
    const save = new KeyboardEvent("keydown", {
      key: "s",
      metaKey: true,
      bubbles: true,
      cancelable: true,
    });
    // Cmd+S é capturado pelo atalho de salvar do app (não pelos bloqueios).
    act(() => store.apply({ event: "project.state", path: "/tmp/Show.qxw", dirty: true }));
    act(() => window.dispatchEvent(save));
    expect(sent).toContainEqual({ cmd: "engine.save_project" });

    // Desligar volta a digitar normalmente.
    act(() => play.click());
    const after = new KeyboardEvent("keydown", { key: "x", bubbles: true, cancelable: true });
    act(() => window.dispatchEvent(after));
    expect(after.defaultPrevented).toBe(false);
  });

  it("atalhos vêm do projeto (console.list) e funcionam no modo Atalhos", () => {
    const { container, sent, store } = setup();
    act(() =>
      store.apply({
        event: "console.list",
        pages: [],
        shortcuts: [{ key: "1", function: 0 }],
      }),
    );
    const play = [...container.querySelectorAll("button")].find(
      (button) => button.textContent === "Atalhos",
    ) as HTMLElement;
    act(() => play.click());
    act(() => window.dispatchEvent(new KeyboardEvent("keydown", { key: "1", bubbles: true })));
    expect(sent).toContainEqual({ cmd: "function.set_status", id: 0, status: "running" });
    expect(container.querySelector('[data-shortcut="1"]')).toBeTruthy();
    // Desliga o modo para não bloquear teclas dos próximos testes.
    act(() => play.click());
  });

  it("STORE com programmer grava a cena via programmer.store", () => {
    const { container, sent, store } = setup();
    act(() =>
      store.apply({
        event: "programmer.state",
        selection: [0],
        values: [{ fixture: 0, channel: 2, value: 99 }],
        origin: null,
        blind: false,
        fixture_values: [],
      }),
    );
    const storeButton = [...container.querySelectorAll("button")].find(
      (button) => button.textContent === "Store",
    )!;
    act(() => storeButton.click());
    nameScene(container, "Célula 03 vazia", "Cena programmer");
    expect(sent).toContainEqual({
      cmd: "programmer.store",
      name: "Cena programmer",
      page: 0,
      slot: 2,
    });
  });

  it("bancada redimensionável: drag, clamp, teclado e memória por modo", () => {
    const { container } = setup();
    const bank = () => container.querySelector('[aria-label="Bancadas"]') as HTMLElement;
    const handle = container.querySelector(
      '[aria-label="Redimensionar bancada"]',
    ) as HTMLElement;
    expect(bank().style.height).toBe("300px"); // padrão do LIVE (issue 01)

    // Arrasta para cima 100px → bancada maior; grava no localStorage.
    act(() => handle.dispatchEvent(new MouseEvent("pointerdown", { clientY: 800, bubbles: true })));
    act(() => handle.dispatchEvent(new MouseEvent("pointermove", { clientY: 700, bubbles: true })));
    act(() => handle.dispatchEvent(new MouseEvent("pointerup", { bubbles: true })));
    expect(bank().style.height).toBe("400px");
    expect(localStorage.getItem("openlights.bankHeight.live")).toBe("400");

    // Clamp inferior (160) ao arrastar muito para baixo.
    act(() => handle.dispatchEvent(new MouseEvent("pointerdown", { clientY: 600, bubbles: true })));
    act(() => handle.dispatchEvent(new MouseEvent("pointermove", { clientY: 2000, bubbles: true })));
    act(() => handle.dispatchEvent(new MouseEvent("pointerup", { bubbles: true })));
    expect(bank().style.height).toBe("160px");

    // Teclado: seta sobe de 16 em 16.
    act(() =>
      handle.dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowUp", bubbles: true })),
    );
    expect(bank().style.height).toBe("176px");

    // O EDIT tem altura própria (padrão 200) e o LIVE mantém a sua.
    act(() =>
      [...container.querySelectorAll("button")].find((b) => b.textContent === "Edit")!.click(),
    );
    expect(bank().style.height).toBe("200px");
    act(() =>
      [...container.querySelectorAll("button")].find((b) => b.textContent === "Live")!.click(),
    );
    expect(bank().style.height).toBe("176px");
  });

  it("F9 alterna SHOW ⇄ SETUP, inclusive no modo Atalhos (issue 01)", () => {
    const { container } = setup();
    const key = () =>
      act(() =>
        window.dispatchEvent(
          new KeyboardEvent("keydown", { key: "F9", bubbles: true, cancelable: true }),
        ),
      );
    expect(container.textContent).toContain("PLAYBACK · PÁGINA 1");

    // No modo Atalhos o F9 continua passando (F1–F8 são Flash dos faders).
    act(() =>
      [...container.querySelectorAll("button")]
        .find((button) => button.textContent === "Atalhos")!
        .click(),
    );
    key();
    expect(container.textContent).toContain("← Voltar ao show");
    expect(container.textContent).not.toContain("PLAYBACK · PÁGINA 1");

    key();
    expect(container.textContent).toContain("PLAYBACK · PÁGINA 1");
  });

  it("BLIND no EDIT manda programmer.blind; no LIVE congela (issue 20)", () => {
    const { container, sent, store } = setup();
    const blind = () =>
      [...container.querySelectorAll("button")].find(
        (button) => button.textContent === "Blind",
      ) as HTMLElement;
    // LIVE → freeze da saída.
    act(() => blind().click());
    expect(sent).toContainEqual({ cmd: "engine.blind", on: true });

    // EDIT → blind de edição (o show continua no fio).
    act(() =>
      [...container.querySelectorAll("button")]
        .find((button) => button.textContent === "Edit")!
        .click(),
    );
    act(() => blind().click());
    expect(sent).toContainEqual({ cmd: "programmer.blind", on: true });

    // O LED no EDIT segue o estado do programmer.
    act(() =>
      store.apply({
        event: "programmer.state",
        selection: [],
        values: [],
        origin: null,
        blind: true,
        fixture_values: [],
      }),
    );
    expect(blind().className).toContain("border-danger");
  });

  it("TEMPO: FADE/DELAY editam a cena carregada (issue 25)", () => {    const { container, sent, store } = setup();
    act(() =>
      [...container.querySelectorAll("button")]
        .find((button) => button.textContent === "Edit")!
        .click(),
    );
    const fade = () => container.querySelector('input[aria-label="FADE"]') as HTMLInputElement;
    // Sem cena carregada os campos ficam desabilitados.
    expect(fade().disabled).toBe(true);

    // Cena carregada no programmer (origin) → TEMPO mostra o FadeIn dela.
    act(() =>
      store.apply({
        event: "programmer.state",
        selection: [0],
        values: [{ fixture: 0, channel: 1, value: 200 }],
        origin: 0,
        blind: false,
        fixture_values: [],
      }),
    );
    expect(fade().disabled).toBe(false);
    expect(fade().value).toBe("3.5"); // scene.state do setup (3500 ms)

    const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
    act(() => {
      setter.call(fade(), "4");
      fade().dispatchEvent(new Event("input", { bubbles: true }));
      fade().dispatchEvent(new FocusEvent("focusout", { bubbles: true })); // React 19 → onBlur
    });
    expect(sent).toContainEqual({ cmd: "function.set_speed", id: 0, fade_in: 4000 });

    const delay = container.querySelector('input[aria-label="DELAY"]') as HTMLInputElement;
    expect(delay.value).toBe("0.0");
    act(() => {
      setter.call(delay, "1.5");
      delay.dispatchEvent(new Event("input", { bubbles: true }));
      delay.dispatchEvent(new FocusEvent("focusout", { bubbles: true }));
    });
    expect(sent).toContainEqual({ cmd: "function.set_speed", id: 0, fade_out: 1500 });
  });

  it("menu da célula abre o editor de matriz no console (issue 26)", () => {
    const { container, sent, store } = setup();
    const cell = container.querySelector('[aria-label="Função 02 PISCO A"]') as HTMLElement;
    act(() =>
      cell.dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true })),
    );
    const item = [...container.querySelectorAll('[role="menuitem"]')].find(
      (button) => button.textContent === "Editar matriz…",
    ) as HTMLElement;
    act(() => item.click());
    expect(container.querySelector('[role="dialog"]')).toBeTruthy();
    expect(sent).toContainEqual({ cmd: "query.rgbmatrix", id: 4 });

    act(() =>
      store.apply({
        event: "rgbmatrix.state",
        id: 4,
        name: "PISCO A",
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
        colors: [{ index: 0, argb: 0xffff0000 }],
        properties: [],
      }),
    );
    const dialog = container.querySelector('[role="dialog"]') as HTMLElement;
    expect(dialog.textContent).toContain("Matriz · PISCO A");
    expect((dialog.querySelector('input[aria-label="Duração"]') as HTMLInputElement).value).toBe("1.0");
    expect(dialog.querySelector('input[aria-label="Cor 0"]')).toBeTruthy();

    // Ordem → rgbmatrix.set_option (nome do fork, capitalizado).
    const order = dialog.querySelector('select[aria-label="Ordem"]') as HTMLSelectElement;
    const selectSetter = Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, "value")!.set!;
    act(() => {
      selectSetter.call(order, "ping_pong");
      order.dispatchEvent(new Event("change", { bubbles: true }));
    });
    expect(sent).toContainEqual({
      cmd: "rgbmatrix.set_option",
      id: 4,
      tag: "RunOrder",
      value: "PingPong",
    });

    // Modo UV: o engine só reconhece "UV" maiúsculo (issue 36).
    const mode = dialog.querySelector('select[aria-label="Modo"]') as HTMLSelectElement;
    act(() => {
      selectSetter.call(mode, "uv");
      mode.dispatchEvent(new Event("change", { bubbles: true }));
    });
    expect(sent).toContainEqual({
      cmd: "rgbmatrix.set_option",
      id: 4,
      tag: "ControlMode",
      value: "UV",
    });

    // Tempo → rgbmatrix.set_property (name "tempo"); em Batidas a Duração vira
    // número de batidas (2000 milésimos = 2).
    const tempo = dialog.querySelector('select[aria-label="Tempo"]') as HTMLSelectElement;
    act(() => {
      selectSetter.call(tempo, "Beats");
      tempo.dispatchEvent(new Event("change", { bubbles: true }));
    });
    expect(sent).toContainEqual({
      cmd: "rgbmatrix.set_property",
      id: 4,
      name: "tempo",
      value: "Beats",
    });
    act(() =>
      store.apply({
        event: "rgbmatrix.state",
        id: 4,
        name: "PISCO A",
        fade_in: 0,
        fade_out: 0,
        duration: 2000,
        tempo: "Beats",
        speed_multiplier: 1,
        blend_mode: "normal",
        control_mode: "rgb",
        fixture_group: 0,
        run_order: "loop",
        backward: false,
        colors: [{ index: 0, argb: 0xffff0000 }],
        properties: [],
      }),
    );
    expect(
      (dialog.querySelector('input[aria-label="Duração (batidas)"]') as HTMLInputElement).value,
    ).toBe("2");

    act(() => (dialog.querySelector('button[aria-label="Fechar"]') as HTMLElement).click());
    expect(container.querySelector('[role="dialog"]')).toBeNull();
  });

  it("menu da célula: renomear inline e apagar com confirmação (issue 22)", () => {
    const { container, sent } = setup();
    const cell = () =>
      container.querySelector('[aria-label="Cena 01 ABERTURA"]') as HTMLElement;
    const openMenu = () =>
      act(() =>
        cell().dispatchEvent(
          new MouseEvent("contextmenu", { bubbles: true, cancelable: true }),
        ),
      );
    const menuItem = (label: string) =>
      [...container.querySelectorAll('[role="menuitem"]')].find(
        (button) => button.textContent === label,
      ) as HTMLElement;

    // A rota dos editores clássicos não existe mais (issue 22).
    openMenu();
    expect(menuItem("Editar cena (F2)")).toBeUndefined();
    act(() =>
      container
        .querySelector("[data-context-menu-backdrop]")!
        .dispatchEvent(new MouseEvent("click", { bubbles: true })),
    );

    // Renomear: input inline com o nome atual → function.rename.
    openMenu();
    act(() => menuItem("Renomear…").click());
    const input = container.querySelector('input[aria-label="Nome da função"]') as HTMLInputElement;
    const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
    act(() => {
      setter.call(input, "NOVA ABERTURA");
      input.dispatchEvent(new Event("input", { bubbles: true }));
    });
    act(() =>
      (container.querySelector('form[aria-label^="Renomear"]') as HTMLFormElement).dispatchEvent(
        new Event("submit", { bubbles: true, cancelable: true }),
      ),
    );
    expect(sent).toContainEqual({ cmd: "function.rename", id: 0, name: "NOVA ABERTURA" });

    // Apagar pede um segundo toque: Cancelar não apaga…
    openMenu();
    act(() => menuItem("Apagar").click());
    const confirm = () =>
      container.querySelector('[aria-label="Apagar ABERTURA"]') as HTMLElement;
    act(() => (confirm().querySelector('[aria-label="Cancelar"]') as HTMLElement).click());
    expect(sent).not.toContainEqual({ cmd: "function.delete", id: 0 });

    // …e o "Apagar" da confirmação dispara.
    openMenu();
    act(() => menuItem("Apagar").click());
    act(() =>
      ([...confirm().querySelectorAll("button")].find(
        (button) => button.textContent === "Apagar",
      ) as HTMLElement).click(),
    );
    expect(sent).toContainEqual({ cmd: "function.delete", id: 0 });
  });

  it("bancada: master do grupo, drag e FLASH; pool alterna seleção", () => {
    const { container, sent, store } = setup();
    expect(container.textContent).toContain("FRONTAL");
    expect(container.textContent).toContain("1 BANCADA");
    expect(container.textContent).toContain("100%");

    const fader = container.querySelector('input[aria-label="FRONTAL nível"]') as HTMLInputElement;
    const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
    act(() => {
      setter.call(fader, "200");
      fader.dispatchEvent(new Event("input", { bubbles: true }));
    });
    expect(sent).toContainEqual({ cmd: "group.set_master", id: 0, value: 200 });

    // FLASH: com o master em 128, press = 255 e release restaura.
    act(() => store.apply({ event: "group.master", id: 0, value: 128 }));
    const flash = [...container.querySelectorAll("button")].find(
      (button) => button.textContent === "Flash",
    )!;
    act(() => flash.dispatchEvent(new PointerEvent("pointerdown", { bubbles: true })));
    expect(sent).toContainEqual({ cmd: "group.set_master", id: 0, value: 255 });
    act(() => flash.dispatchEvent(new PointerEvent("pointerup", { bubbles: true })));
    expect(sent).toContainEqual({ cmd: "group.set_master", id: 0, value: 128 });

    const grupo = [...container.querySelectorAll("button")].find(
      (button) => button.textContent?.startsWith("FRONTAL"),
    )!;
    act(() => grupo.click());
    expect(sent).toContainEqual({ cmd: "programmer.select", groups: [0], toggle: false });
    // Shift soma o grupo à seleção.
    act(() =>
      grupo.dispatchEvent(new MouseEvent("click", { bubbles: true, shiftKey: true })),
    );
    expect(sent).toContainEqual({ cmd: "programmer.select", groups: [0], toggle: true });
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
    expect(grupo.className).toContain("border-edit");
  });

  it("bancada PLAYBACK: configura fader e move a cena (console-ajustes #04)", () => {
    const { container, sent, store } = setup();
    const view = (label: string) =>
      [...container.querySelectorAll("button")].find(
        (button) => button.textContent === label,
      ) as HTMLElement;
    act(() => view("Playback").click());
    expect(container.textContent).toContain("Fader 1");
    expect(container.textContent).toContain("0 FADERS");

    act(() =>
      (container.querySelector('[aria-label="Adicionar fader 1"]') as HTMLElement).click(),
    );
    const mode = container.querySelector(
      'select[aria-label="Modo do fader"]',
    ) as HTMLSelectElement;
    const setter = Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, "value")!.set!;
    act(() => {
      setter.call(mode, "temp");
      mode.dispatchEvent(new Event("change", { bubbles: true }));
    });
    const dialog = container.querySelector('[role="dialog"]') as HTMLElement;
    const save = [...dialog.querySelectorAll("button")].find(
      (button) => button.textContent === "Salvar",
    ) as HTMLElement;
    act(() => save.click());
    expect(sent).toContainEqual({
      cmd: "console.set_fader",
      slot: 0,
      function: 0,
      mode: "temp",
      group: null,
    });

    // O host reemite com o fader configurado; o drag vira fader_value.
    act(() =>
      store.apply({
        event: "console.list",
        pages: [],
        shortcuts: [],
        faders: [{ slot: 0, function: 0, group: null, mode: "temp", value: 0 }],
      }),
    );
    expect(container.textContent).toContain("TEMP");
    const input = container.querySelector(
      'input[aria-label="Fader 1 ABERTURA nível"]',
    ) as HTMLInputElement;
    const inputSetter = Object.getOwnPropertyDescriptor(
      HTMLInputElement.prototype,
      "value",
    )!.set!;
    act(() => {
      inputSetter.call(input, "128");
      input.dispatchEvent(new Event("input", { bubbles: true }));
    });
    expect(sent).toContainEqual({ cmd: "console.fader_value", slot: 0, value: 128 });
  });

  it("editor do EFX abre pelo menu e altera algoritmo (F3)", () => {
    const { container, sent, store } = setup();
    act(() =>
      store.apply({
        event: "functions.list",
        functions: [{ id: 9, name: "MOV", kind: "EFX", running: false }],
      }),
    );
    const cell = container.querySelector('[aria-label="Função 01 MOV"]') as HTMLElement;
    act(() =>
      cell.dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true })),
    );
    const edit = [...container.querySelectorAll('[role="menuitem"]')].find(
      (item) => item.textContent === "Editar efeito…",
    ) as HTMLElement;
    act(() => edit.click());
    expect(sent).toContainEqual({ cmd: "query.efx", id: 9 });

    act(() =>
      store.apply({
        event: "efx.state",
        id: 9,
        name: "MOV",
        algorithm: "Circle",
        width: 127,
        height: 127,
        rotation: 0,
        start_offset: 0,
        is_relative: false,
        fade_in: 0,
        fade_out: 0,
        duration: 20000,
        tempo: "Time",
        direction: "Forward",
        run_order: "Loop",
        propagation: "Parallel",
        x_offset: 127,
        y_offset: 127,
        x_frequency: 2,
        y_frequency: 3,
        x_phase: 1.57,
        y_phase: 0,
        fixtures: [{ fixture: 0, head: 0, mode: "pan_tilt", direction: "Forward", start_offset: 0 }],
      }),
    );
    const algorithm = container.querySelector('select[aria-label="Algoritmo"]') as HTMLSelectElement;
    expect(algorithm.value).toBe("Circle");
    act(() => {
      algorithm.value = "Leaf";
      algorithm.dispatchEvent(new Event("change", { bubbles: true }));
    });
    expect(sent).toContainEqual({
      cmd: "efx.set_property",
      id: 9,
      property: "algorithm",
      value: "Leaf",
    });

    // Duração commita no blur/Enter.
    const duration = container.querySelector('input[aria-label="Duração"]') as HTMLInputElement;
    const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
    act(() => {
      setter.call(duration, "8000");
      duration.dispatchEvent(new Event("input", { bubbles: true }));
    });
    act(() => duration.dispatchEvent(new FocusEvent("focusout", { bubbles: true })));
    expect(sent).toContainEqual({
      cmd: "efx.set_property",
      id: 9,
      property: "duration",
      value: "8000",
    });

    // Membros (issue 04): nome legível, direção/offset inline e "+ Seleção".
    expect(container.textContent).toContain("Par 01");
    expect(container.textContent).not.toContain("fixt 0");
    const direction = container.querySelector(
      'select[aria-label="Direção de Par 01"]',
    ) as HTMLSelectElement;
    act(() => {
      direction.value = "Backward";
      direction.dispatchEvent(new Event("change", { bubbles: true }));
    });
    expect(sent).toContainEqual({
      cmd: "efx.set_member",
      id: 9,
      fixture: 0,
      head: 0,
      direction: "Backward",
      start_offset: 0,
    });

    const offset = container.querySelector(
      'input[aria-label="Offset de Par 01"]',
    ) as HTMLInputElement;
    act(() => {
      setter.call(offset, "90");
      offset.dispatchEvent(new Event("input", { bubbles: true }));
    });
    act(() => offset.dispatchEvent(new FocusEvent("focusout", { bubbles: true })));
    expect(sent).toContainEqual({
      cmd: "efx.set_member",
      id: 9,
      fixture: 0,
      head: 0,
      direction: "Forward",
      start_offset: 90,
    });

    act(() =>
      store.apply({
        event: "programmer.state",
        selection: [0],
        values: [],
        origin: null,
        blind: false,
        fixture_values: [],
      }),
    );
    act(() =>
      ([...container.querySelectorAll("button")].find(
        (button) => button.textContent === "+ Seleção",
      ) as HTMLElement).click(),
    );
    expect(sent).toContainEqual({ cmd: "efx.add_selection", id: 9 });

    // Trajetória: `efx.trail` desenha a polilinha do membro.
    act(() =>
      store.apply({
        event: "efx.trail",
        id: 9,
        members: [{ fixture: 0, head: 0, points: [[0, 0], [10, 10], [20, 0]] }],
      }),
    );
    expect(container.querySelector('[aria-label="Trajetória do efeito"]')).toBeTruthy();

    // Tempo → efx.set_property "tempo"; em Batidas a Duração vira batidas.
    const tempo = container.querySelector(
      'select[aria-label="Tempo do efeito"]',
    ) as HTMLSelectElement;
    act(() => {
      tempo.value = "Beats";
      tempo.dispatchEvent(new Event("change", { bubbles: true }));
    });
    expect(sent).toContainEqual({
      cmd: "efx.set_property",
      id: 9,
      property: "tempo",
      value: "Beats",
    });
    act(() =>
      store.apply({
        event: "efx.state",
        id: 9,
        name: "MOV",
        algorithm: "Circle",
        width: 127,
        height: 127,
        rotation: 0,
        start_offset: 0,
        is_relative: false,
        fade_in: 0,
        fade_out: 0,
        duration: 20000,
        tempo: "Beats",
        direction: "Forward",
        run_order: "Loop",
        propagation: "Parallel",
        x_offset: 127,
        y_offset: 127,
        x_frequency: 2,
        y_frequency: 3,
        x_phase: 1.57,
        y_phase: 0,
        fixtures: [],
      }),
    );
    expect(
      (container.querySelector('input[aria-label="Duração"]') as HTMLInputElement).value,
    ).toBe("20");
  });

  it("menu da célula carrega a cena no programmer (issue 13)", () => {
    const { container, sent } = setup();
    const cell = container.querySelector('[aria-label="Cena 01 ABERTURA"]') as HTMLElement;
    act(() =>
      cell.dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true })),
    );
    const item = [...container.querySelectorAll('[role="menuitem"]')].find(
      (button) => button.textContent === "Carregar no programmer",
    )!;
    expect(item).toBeTruthy();
    act(() => item.dispatchEvent(new MouseEvent("click", { bubbles: true })));
    expect(sent).toContainEqual({ cmd: "programmer.load_scene", id: 0 });
  });

  it("UPDATE só com cena carregada; o drawer mostra a origem (issue 13)", () => {
    const { container, sent, store } = setup();
    const update = () =>
      [...container.querySelectorAll("button")].find(
        (button) => button.textContent === "Update",
      ) as HTMLButtonElement;
    expect(update().disabled).toBe(true); // sem origem, desabilitado

    act(() =>
      store.apply({
        event: "programmer.state",
        selection: [0],
        values: [{ fixture: 0, channel: 1, value: 200 }],
        origin: 0,
        blind: false,
        fixture_values: [],
      }),
    );
    expect(update().disabled).toBe(false);
    act(() => update().click());
    expect(sent).toContainEqual({ cmd: "programmer.update" });

    // O chip da cena carregada aparece no drawer do EDIT.
    act(() =>
      [...container.querySelectorAll("button")]
        .find((button) => button.textContent === "Edit")!
        .click(),
    );
    expect(container.textContent).toContain("Editando «ABERTURA»");
  });

  it("STORE desarma depois de gravar (issue 31)", () => {
    const { container, sent, store } = setup();
    act(() =>
      store.apply({
        event: "programmer.state",
        selection: [0],
        values: [{ fixture: 0, channel: 2, value: 99 }],
        origin: null,
        blind: false,
        fixture_values: [],
      }),
    );
    const storeButton = () =>
      [...container.querySelectorAll("button")].find(
        (button) => button.textContent === "Store",
      ) as HTMLButtonElement;
    act(() => storeButton().click());
    act(() => (container.querySelector('[aria-label="Cena 01 ABERTURA"]') as HTMLElement).click());
    clickButton(container, "Merge");
    expect(sent).toContainEqual({
      cmd: "programmer.store",
      name: "ABERTURA",
      page: 0,
      slot: 0,
      mode: "merge",
    });

    // Desarmado: o clique na célula volta a ligar/desligar a função.
    sent.length = 0;
    act(() => (container.querySelector('[aria-label="Cena 01 ABERTURA"]') as HTMLElement).click());
    expect(sent).toContainEqual({ cmd: "function.set_status", id: 0, status: "running" });
  });

  it("STORE armado sem programmer não liga a função (issue 31)", () => {
    const { container, sent } = setup();
    const storeButton = [...container.querySelectorAll("button")].find(
      (button) => button.textContent === "Store",
    )!;
    act(() => storeButton.click());
    act(() => (container.querySelector('[aria-label="Cena 01 ABERTURA"]') as HTMLElement).click());
    expect(sent).toEqual([]);
  });

  it("bancada marca o grupo com valor staged (issue 33)", () => {
    const { container, store } = setup();
    const bank = () => container.querySelector("[data-altered]") as HTMLElement;
    expect(bank().getAttribute("data-altered")).toBe("false");
    act(() =>
      store.apply({
        event: "programmer.state",
        selection: [0],
        values: [{ fixture: 0, channel: 2, value: 99 }],
        origin: null,
        blind: false,
        fixture_values: [],
      }),
    );
    expect(bank().getAttribute("data-altered")).toBe("true");
    act(() =>
      store.apply({
        event: "programmer.state",
        selection: [],
        values: [],
        origin: null,
        blind: false,
        fixture_values: [],
      }),
    );
    expect(bank().getAttribute("data-altered")).toBe("false");
  });

  it("salvar projeto: botão só com dirty e Ctrl/Cmd+S (issue 44)", () => {
    const { container, sent, store } = setup();
    const save = () =>
      [...container.querySelectorAll("button")].find(
        (button) => button.textContent === "Salvar",
      ) as HTMLButtonElement;
    expect(save().disabled).toBe(true); // projeto limpo no setup()
    act(() => store.apply({ event: "project.state", path: "/tmp/x.qxw", dirty: true }));
    expect(save().disabled).toBe(false);
    act(() => save().click());
    expect(sent).toContainEqual({ cmd: "engine.save_project" });

    sent.length = 0;
    act(() => {
      window.dispatchEvent(new KeyboardEvent("keydown", { key: "s", metaKey: true }));
    });
    expect(sent).toContainEqual({ cmd: "engine.save_project" });
  });

  it("indicador de conexão (issue 37)", () => {
    const { container, store } = setup();
    act(() => store.update((s) => ({ ...s, status: "open" })));
    expect(container.textContent).not.toContain("Conectando");
    act(() => store.update((s) => ({ ...s, status: "connecting" })));
    expect(container.textContent).toContain("Conectando…");
    act(() => store.update((s) => ({ ...s, status: "closed" })));
    expect(container.textContent).toContain("Engine offline · reconectando");
    act(() => store.update((s) => ({ ...s, status: "open" })));
    expect(container.textContent).not.toContain("Engine offline");
  });

  it("erro do engine aparece no toast e fecha (issue 32)", () => {
    const { container, store } = setup();
    act(() =>
      store.apply({
        event: "error",
        command: "programmer.update",
        reason: "nenhum canal alterado",
      }),
    );
    const toast = container.querySelector('[role="alert"]') as HTMLElement;
    expect(toast.textContent).toContain("nenhum canal alterado");
    expect(toast.textContent).toContain("programmer.update");
    act(() => (toast.querySelector('button[aria-label="Fechar aviso"]') as HTMLElement).click());
    expect(container.querySelector('[role="alert"]')).toBeNull();
  });

  it("BPM commita no blur, não por tecla (issue 38)", () => {
    const { container, sent } = setup();
    const input = container.querySelector('input[aria-label="BPM"]') as HTMLInputElement;
    const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
    act(() => {
      setter.call(input, "120");
      input.dispatchEvent(new Event("input", { bubbles: true }));
    });
    expect(sent).toEqual([]);
    act(() => input.dispatchEvent(new FocusEvent("focusout", { bubbles: true })));
    expect(sent).toContainEqual({ cmd: "engine.set_bpm", bpm: 120 });
  });

  // ── E1: Direct Store, drag-and-drop e hotkeys ────────────────────────────

  function dragEvent(type: string, mime: string, id: number) {
    const event = new Event(type, { bubbles: true, cancelable: true });
    Object.defineProperty(event, "dataTransfer", {
      value: {
        types: [mime],
        getData: (key: string) => (key === mime ? String(id) : ""),
        setData: () => {},
        dropEffect: "copy",
        effectAllowed: "copy",
      },
    });
    return event;
  }

  function playback(container: HTMLElement) {
    const view = [...container.querySelectorAll("button")].find(
      (button) => button.textContent === "Playback",
    ) as HTMLElement;
    act(() => view.click());
  }

  it("E1: STORE armado grava o programmer no fader vazio", () => {
    const { container, sent, store } = setup();
    act(() =>
      store.apply({
        event: "programmer.state",
        selection: [0],
        values: [{ fixture: 0, channel: 2, value: 99 }],
        origin: null,
        blind: false,
        fixture_values: [],
      }),
    );
    const storeButton = [...container.querySelectorAll("button")].find(
      (button) => button.textContent === "Store",
    ) as HTMLButtonElement;
    act(() => storeButton.click());
    playback(container);
    act(() =>
      (container.querySelector('[aria-label="Adicionar fader 1"]') as HTMLElement).click(),
    );
    expect(sent).toContainEqual({
      cmd: "console.store_to_fader",
      fader_index: 0,
      mode: "create_new",
    });
    // STORE desarma depois de gravar.
    expect(storeButton.className).not.toContain("border-edit");
  });

  it("E1: STORE sobre fader com cena pede Merge/Overwrite inline", () => {
    const { container, sent, store } = setup();
    act(() =>
      store.apply({
        event: "console.list",
        pages: [],
        faders: [{ slot: 0, function: 0, group: null, mode: "intensity", value: 0 }],
      }),
    );
    act(() =>
      store.apply({
        event: "programmer.state",
        selection: [0],
        values: [{ fixture: 0, channel: 2, value: 99 }],
        origin: null,
        blind: false,
        fixture_values: [],
      }),
    );
    act(() =>
      [...container.querySelectorAll("button")]
        .find((button) => button.textContent === "Store")!
        .click(),
    );
    playback(container);
    act(() =>
      (container.querySelector('[title*="gravar o programmer neste fader"]') as HTMLElement).click(),
    );
    expect(container.textContent).toContain("Merge");
    expect(container.textContent).toContain("Overwrite");
    act(() =>
      [...container.querySelectorAll("button")]
        .find((button) => button.textContent === "Merge")!
        .click(),
    );
    expect(sent).toContainEqual({
      cmd: "console.store_to_fader",
      fader_index: 0,
      mode: "merge",
    });
  });

  it("E1: arrastar grupo/função para o fader vincula direto", () => {
    const { container, sent } = setup();
    playback(container);
    const empty = () =>
      container.querySelector('[aria-label="Adicionar fader 1"]') as HTMLElement;

    // Grupo → Group Master.
    act(() =>
      empty().dispatchEvent(dragEvent("drop", "application/x-openlights-group", 0)),
    );
    expect(sent).toContainEqual({
      cmd: "console.set_fader",
      slot: 0,
      function: null,
      mode: "group",
      group: 0,
    });

    // Função → Playback (intensidade).
    sent.length = 0;
    act(() =>
      empty().dispatchEvent(dragEvent("drop", "application/x-openlights-function", 0)),
    );
    expect(sent).toContainEqual({
      cmd: "console.set_fader",
      slot: 0,
      function: 0,
      mode: "intensity",
      group: null,
    });
  });


  it("E7: efeito inline no programmer", () => {
    const { container, sent, store } = setup();
    act(() =>
      store.apply({
        event: "programmer.state",
        selection: [0],
        values: [],
        origin: null,
        blind: false,
        fixture_values: [],
      }),
    );
    act(() =>
      [...container.querySelectorAll("button")]
        .find((button) => button.textContent === "Edit")!
        .click(),
    );
    const circle = [...container.querySelectorAll("button")].find(
      (button) => button.textContent === "Circle",
    )!;
    act(() => circle.click());
    expect(sent).toContainEqual({
      cmd: "programmer.set_effect",
      kind: "circle",
      size: 100,
      speed: 1,
      phase: 0,
      direction: "Forward",
    });
  });

  it("E5: Walk acende um por vez, inverte Pan/Tilt e devolve o programmer (issue 05)", () => {
    const { container, sent, store } = setup();
    act(() =>
      store.apply({
        event: "programmer.state",
        selection: [0, 1],
        values: [
          { fixture: 0, channel: 1, value: 200 },
          { fixture: 1, channel: 2, value: 99 },
        ],
        origin: null,
        blind: false,
        fixture_values: [],
      }),
    );
    const walk = [...container.querySelectorAll("button")].find(
      (button) => button.textContent === "Walk",
    ) as HTMLButtonElement;
    act(() => walk.click());
    expect(container.textContent).toContain("1/2");
    expect(container.textContent).toContain("Par 01");
    expect(sent).toContainEqual({ cmd: "programmer.set_dimmer", value: 255 });
    // O Walk acende na mira atual: não manda Pan/Tilt fixo (issue 05).
    expect(sent.some((command) => command.cmd === "programmer.set_pan_tilt")).toBe(false);

    act(() =>
      (container.querySelector('[aria-label="Próximo aparelho"]') as HTMLElement).click(),
    );
    expect(container.textContent).toContain("2/2");
    expect(container.textContent).toContain("Par 02");

    act(() =>
      [...container.querySelectorAll("button")]
        .find((button) => button.textContent === "Invert Pan")!
        .click(),
    );
    expect(sent).toContainEqual({
      cmd: "fixture.set_invert",
      id: 1,
      pan: true,
      tilt: false,
      swap: false,
    });

    act(() =>
      [...container.querySelectorAll("button")]
        .find((button) => button.textContent === "Sair")!
        .click(),
    );
    // Sair devolve a seleção e os valores staged: antes == depois.
    expect(sent).toContainEqual({ cmd: "programmer.clear" });
    expect(sent).not.toContainEqual({ cmd: "programmer.clear_selection" });
    expect(sent).toContainEqual({ cmd: "programmer.select", fixtures: [0, 1], toggle: false });
    expect(sent).toContainEqual({ cmd: "programmer.set_value", fixture: 0, channel: 1, value: 200 });
    expect(sent).toContainEqual({ cmd: "programmer.set_value", fixture: 1, channel: 2, value: 99 });
  });

  it("E3: Flash do fader e F1–F8", () => {
    const { container, sent, store } = setup();
    act(() =>
      store.apply({
        event: "console.list",
        pages: [],
        faders: [{ slot: 0, function: 0, group: null, mode: "intensity", value: 0 }],
      }),
    );
    playback(container);
    const flash = [...container.querySelectorAll("button")].find(
      (button) => button.textContent === "Flash",
    )!;
    act(() => flash.dispatchEvent(new Event("pointerdown", { bubbles: true })));
    expect(sent).toContainEqual({ cmd: "console.fader_flash", slot: 0, active: true });
    act(() => flash.dispatchEvent(new Event("pointerup", { bubbles: true })));
    expect(sent).toContainEqual({ cmd: "console.fader_flash", slot: 0, active: false });

    // F1 aciona o flash do fader 1 (keydown liga, keyup desliga).
    act(() =>
      window.dispatchEvent(new KeyboardEvent("keydown", { key: "F1", bubbles: true })),
    );
    expect(sent).toContainEqual({ cmd: "console.fader_flash", slot: 0, active: true });
    act(() =>
      window.dispatchEvent(new KeyboardEvent("keyup", { key: "F1", bubbles: true })),
    );
    expect(sent).toContainEqual({ cmd: "console.fader_flash", slot: 0, active: false });
  });

  it("E3: FaderConfigModal oferece Speed/Size Master", () => {
    const { container } = setup();
    playback(container);
    act(() =>
      (container.querySelector('[aria-label="Adicionar fader 1"]') as HTMLElement).click(),
    );
    const mode = container.querySelector(
      'select[aria-label="Modo do fader"]',
    ) as HTMLSelectElement;
    const options = [...mode.options].map((option) => option.value);
    expect(options).toContain("speed_master");
    expect(options).toContain("size_master");
  });

  it("E2: busk aplica paleta com fade musical no LIVE", () => {
    const { container, sent, store } = setup();
    act(() =>
      store.apply({
        event: "programmer.state",
        selection: [0],
        values: [],
        origin: null,
        blind: false,
        fixture_values: [],
      }),
    );
    // BPM 120 → 1 batida = 500 ms.
    act(() =>
      store.apply({
        event: "engine.state",
        mode: "operate",
        blackout: false,
        grandmaster: 255,
        global_transition_ms: 0,
        blind: false,
        bpm: 120,
      }),
    );
    const color = container.querySelector('[aria-label="Cor Branco Quente"]') as HTMLElement;
    act(() => color.click());
    expect(sent).toContainEqual({
      cmd: "palette.apply",
      palette_id: 0,
      fixture_ids: [0],
      fade_ms: 500,
    });

    // 1 Bar = 4 batidas = 2000 ms.
    act(() =>
      [...container.querySelectorAll("button")]
        .find((button) => button.textContent === "1 Bar")!
        .click(),
    );
    act(() => color.click());
    expect(sent).toContainEqual({
      cmd: "palette.apply",
      palette_id: 0,
      fixture_ids: [0],
      fade_ms: 2000,
    });

    // Shift força o modo Programmer (edição).
    act(() =>
      color.dispatchEvent(new MouseEvent("click", { bubbles: true, shiftKey: true })),
    );
    expect(sent).toContainEqual({ cmd: "programmer.apply_palette", id: 0 });
  });

  it("E1: hotkeys S/U/Enter/1/C/B e digitação protegida", () => {
    const { container, sent, store } = setup();
    act(() =>
      store.apply({
        event: "programmer.state",
        selection: [0],
        values: [{ fixture: 0, channel: 2, value: 99 }],
        origin: null,
        active_edit_target: 0,
        blind: false,
        fixture_values: [],
      }),
    );
    const key = (
      value: string,
      target: EventTarget = window,
      init: KeyboardEventInit = {},
    ) =>
      act(() =>
        target.dispatchEvent(
          new KeyboardEvent("keydown", {
            key: value,
            bubbles: true,
            cancelable: true,
            ...init,
          }),
        ),
      );

    // 1 seleciona o primeiro grupo; Shift+1 soma à seleção.
    key("1");
    expect(sent).toContainEqual({ cmd: "programmer.select", groups: [0], toggle: false });
    key("1", window, { shiftKey: true });
    expect(sent).toContainEqual({ cmd: "programmer.select", groups: [0], toggle: true });

    // S arma o STORE.
    key("s");
    const storeButton = [...container.querySelectorAll("button")].find(
      (button) => button.textContent === "Store",
    ) as HTMLButtonElement;
    expect(storeButton.className).toContain("border-edit");
    key("s");
    expect(storeButton.className).not.toContain("border-edit");

    // U arma o UPDATE; Enter confirma.
    key("u");
    expect(container.textContent).toContain("Update: ABERTURA");
    key("Enter");
    expect(sent).toContainEqual({ cmd: "programmer.update_active", merge: true });
    expect(container.textContent).not.toContain("Update: ABERTURA");

    // C progressivo: 1º limpa valores, 2º rápido limpa a seleção também.
    key("c");
    key("c");
    expect(sent.filter((cmd) => cmd.cmd === "programmer.clear")).toHaveLength(2);
    expect(sent).toContainEqual({ cmd: "programmer.clear_selection" });

    // B alterna o blind do LIVE.
    key("b");
    expect(sent).toContainEqual({ cmd: "engine.blind", on: true });

    // Digitar num input não dispara verbos.
    sent.length = 0;
    const bpm = container.querySelector('input[aria-label="BPM"]') as HTMLInputElement;
    key("s", bpm);
    expect(sent).toEqual([]);
  });

  it("functions.list apaga o badge de rodando quando o SingleShot termina (issue 03)", () => {
    const { container, store } = setup();
    const cell = () =>
      container.querySelector('[aria-label="Função 02 PISCO A"]') as HTMLElement;
    expect(cell().dataset.running).toBe("true");

    act(() =>
      store.apply({
        event: "functions.list",
        functions: [
          { id: 0, name: "ABERTURA", kind: "Scene", running: false },
          { id: 4, name: "PISCO A", kind: "RGBMatrix", running: false },
        ],
      }),
    );
    expect(cell().dataset.running).toBe("false");
    expect(cell().title).toContain("parada");
  });
});

describe("SHOW · drag-and-drop × seleção em caixa", () => {
  it("o gesto numa célula não cancela o pointermove (drag nativo vence)", () => {
    const { container } = setup();
    const grid = container.querySelector(".grid-cols-11") as HTMLElement;
    const cell = container.querySelector('[aria-label="Cena 01 ABERTURA"]') as HTMLElement;

    // Célula é fonte de arraste: a caixa pode até começar, mas o pointermove
    // não é cancelado nem capturado — o `dragstart` nativo segue.
    act(() =>
      cell.dispatchEvent(
        new MouseEvent("pointerdown", { clientX: 10, clientY: 10, bubbles: true }),
      ),
    );
    const move = new MouseEvent("pointermove", {
      clientX: 60,
      clientY: 60,
      bubbles: true,
      cancelable: true,
    });
    act(() => grid.dispatchEvent(move));
    expect(move.defaultPrevented).toBe(false);

    // O dragstart nativo cancela a caixa em andamento.
    act(() => grid.dispatchEvent(new Event("dragstart", { bubbles: true })));
    expect(grid.className).not.toContain("select-none");

    // Fundo da grade: a caixa cancela o pointermove (seleção em curso).
    act(() =>
      grid.dispatchEvent(
        new MouseEvent("pointerdown", { clientX: 10, clientY: 10, bubbles: true }),
      ),
    );
    const backgroundMove = new MouseEvent("pointermove", {
      clientX: 60,
      clientY: 60,
      bubbles: true,
      cancelable: true,
    });
    act(() => grid.dispatchEvent(backgroundMove));
    expect(backgroundMove.defaultPrevented).toBe(true);
  });
});

describe("SHOW · Pools (issue 03)", () => {
  function dragEvent(type: string, mime: string, id: number) {
    const event = new Event(type, { bubbles: true, cancelable: true });
    Object.defineProperty(event, "dataTransfer", {
      value: {
        types: [mime],
        getData: (key: string) => (key === mime ? String(id) : ""),
        setData: () => {},
        dropEffect: "copy",
        effectAllowed: "copy",
      },
    });
    return event;
  }

  it("GRUPOS com orçamento fixo mantém CORES na tela", () => {
    const { container, store } = setup();
    act(() =>
      store.apply({
        event: "groups.list",
        groups: Array.from({ length: 20 }, (_, index) => ({
          id: index,
          name: `G${index + 1}`,
          fixtures: [0],
          size: { x: 1, y: 1 },
          master: 255,
        })),
      }),
    );
    const region = container.querySelector('[aria-label="Grupos do show"]') as HTMLElement;
    expect(region).toBeTruthy();
    expect(region.className).toContain("max-h-[158px]");
    expect(region.className).toContain("overflow-y-auto");
    // CORES continua na mesma posição, com o swatch e o nome.
    expect(container.textContent).toContain("CORES");
    expect(container.textContent).toContain("Branco Quente");
  });

  it("chips por tipo filtram POSIÇÕES & EFEITOS e o badge desambigua", () => {
    const { container, store } = setup();
    act(() =>
      store.apply({
        event: "palettes.list",
        palettes: [
          { id: 0, type: "Color", name: "Branco Quente", value: "#FFE9C4" },
          { id: 1, type: "PanTilt", name: "DOWN CENTER", value: "128,96" },
          { id: 2, type: "Dimmer", name: "Full", value: "255" },
        ],
      }),
    );
    const chip = (label: string) =>
      [...container.querySelectorAll("button")].find(
        (button) => button.textContent === label,
      ) as HTMLElement;
    expect(chip("POSIÇÕES")).toBeTruthy();
    expect(chip("DIM")).toBeTruthy();
    // Em TODAS as duas paletas aparecem (com o badge do tipo na linha).
    expect(container.textContent).toContain("DOWN CENTER");
    expect(container.textContent).toContain("Full");

    act(() => chip("DIM").click());
    expect(container.textContent).toContain("Full");
    expect(container.textContent).not.toContain("DOWN CENTER");

    act(() => chip("DIM").click());
    expect(container.textContent).toContain("DOWN CENTER");
  });

  it("swatch de 40 px com nome embaixo e anel interno nos pretos", () => {
    const { container, store } = setup();
    act(() =>
      store.apply({
        event: "palettes.list",
        palettes: [
          { id: 0, type: "Color", name: "Preto", value: "#000000" },
          { id: 1, type: "Color", name: "Branco Quente", value: "#FFE9C4" },
        ],
      }),
    );
    const black = container.querySelector('[aria-label="Cor Preto"]') as HTMLElement;
    expect(black.className).toContain("h-10");
    expect(black.className).toContain("w-10");
    expect(black.querySelector('[aria-hidden]')).toBeTruthy(); // anel interno
    const white = container.querySelector('[aria-label="Cor Branco Quente"]') as HTMLElement;
    expect(white.querySelector('[aria-hidden]')).toBeNull();
    expect(container.textContent).toContain("Preto");
  });

  it("a última paleta aplicada fica com anel e some ao limpar o programmer", () => {
    const { container, store } = setup();
    const swatch = () =>
      container.querySelector('[aria-label="Cor Branco Quente"]') as HTMLElement;
    expect(swatch().getAttribute("aria-pressed")).toBe("false");

    act(() => swatch().click());
    expect(swatch().getAttribute("aria-pressed")).toBe("true");
    expect(swatch().className).toContain("ring-select");

    // O engine responde com os valores staged: o anel continua.
    act(() =>
      store.apply({
        event: "programmer.state",
        selection: [],
        values: [{ fixture: 0, channel: 1, value: 200 }],
        origin: null,
        blind: false,
        fixture_values: [],
      }),
    );
    expect(swatch().getAttribute("aria-pressed")).toBe("true");

    // CLEAR (programmer vazio) → o anel some.
    act(() =>
      store.apply({
        event: "programmer.state",
        selection: [],
        values: [],
        origin: null,
        blind: false,
        fixture_values: [],
      }),
    );
    expect(swatch().getAttribute("aria-pressed")).toBe("false");

    // Trocar a seleção também limpa.
    act(() => swatch().click());
    act(() =>
      store.apply({
        event: "programmer.state",
        selection: [1],
        values: [{ fixture: 1, channel: 1, value: 200 }],
        origin: null,
        blind: false,
        fixture_values: [],
      }),
    );
    expect(swatch().getAttribute("aria-pressed")).toBe("false");
  });

  it("o + das paletas abre menu e não cria Dimmer 0", () => {
    const { container, sent } = setup();
    act(() =>
      (container.querySelector('[aria-label="Adicionar posições & efeitos"]') as HTMLElement).click(),
    );
    const item = (label: string) =>
      [...container.querySelectorAll('[role="menuitem"]')].find(
        (entry) => entry.textContent === label,
      ) as HTMLElement;
    expect(item("Nova paleta…")).toBeTruthy();
    expect(item("Capturar do programmer…")).toBeTruthy();
    act(() => item("Nova paleta…").click());

    const form = container.querySelector('form[aria-label="Editar paleta"]')!;
    const name = form.querySelector('input[aria-label="Nome da paleta"]') as HTMLInputElement;
    const value = form.querySelector('input[aria-label="Valor da paleta"]') as HTMLInputElement;
    expect(value.value).toBe("");
    const submit = () =>
      [...form.querySelectorAll("button")].find(
        (button) => button.textContent === "Salvar",
      ) as HTMLButtonElement;
    expect(submit().disabled).toBe(true);
    expect(sent.some((command) => command.cmd === "palette.create")).toBe(false);

    // Nome + valor + tipo escolhido → palette.create com o tipo do seletor.
    const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
    act(() => {
      setter.call(name, "Meio");
      name.dispatchEvent(new Event("input", { bubbles: true }));
      setter.call(value, "128");
      value.dispatchEvent(new Event("input", { bubbles: true }));
    });
    act(() => form.dispatchEvent(new Event("submit", { bubbles: true, cancelable: true })));
    expect(sent).toContainEqual({
      cmd: "palette.create",
      palette_type: "Dimmer",
      name: "Meio",
      value: "128",
    });
  });

  it("grade do grupo (X×Y): célula/linha/coluna selecionam e arrastar troca", () => {
    const { container, sent, store } = setup();
    // Um terceiro aparelho no show fica de fora do grupo (candidato a adicionar)
    // e a grade começa 3×1 com uma célula livre.
    act(() =>
      store.apply({
        event: "fixtures.list",
        fixtures: [
          { id: 0, name: "Par 01", universe: 0, address: 0, channels: 7, mode: "7ch", manufacturer: "G", model: "Par" },
          { id: 1, name: "Par 02", universe: 0, address: 7, channels: 7, mode: "7ch", manufacturer: "G", model: "Par" },
          { id: 2, name: "Par 03", universe: 0, address: 14, channels: 7, mode: "7ch", manufacturer: "G", model: "Par" },
        ],
      }),
    );
    act(() =>
      store.apply({
        event: "groups.list",
        groups: [
          { id: 0, name: "FRONTAL", fixtures: [0, 1], size: { x: 3, y: 1 }, master: 255 },
        ],
      }),
    );
    const group = () =>
      [...container.querySelectorAll("button")].find(
        (button) => button.textContent?.startsWith("FRONTAL"),
      )!;
    act(() =>
      group().dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true })),
    );
    act(() =>
      ([...container.querySelectorAll('[role="menuitem"]')].find(
        (item) => item.textContent === "Grade do grupo…",
      ) as HTMLElement).click(),
    );
    const dialog = container.querySelector('[aria-label="Grade de FRONTAL"]') as HTMLElement;
    expect(dialog).toBeTruthy();
    expect(dialog.textContent).toContain("Par 01");
    expect(dialog.textContent).toContain("Par 02");

    // Célula seleciona a fixture; Shift alterna (toggle).
    act(() => (dialog.querySelector('[data-cell="0,0"]') as HTMLElement).click());
    expect(sent).toContainEqual({
      cmd: "programmer.select",
      fixtures: [0],
      toggle: false,
    });
    act(() =>
      (dialog.querySelector('[data-cell="1,0"]') as HTMLElement).dispatchEvent(
        new MouseEvent("click", { bubbles: true, shiftKey: true }),
      ),
    );
    expect(sent).toContainEqual({
      cmd: "programmer.select",
      fixtures: [1],
      toggle: true,
    });

    // Cabeçalhos de coluna/linha e "Tudo" selecionam a faixa inteira.
    act(() => (dialog.querySelector('[aria-label="Selecionar coluna 2"]') as HTMLElement).click());
    expect(sent).toContainEqual({
      cmd: "programmer.select",
      fixtures: [1],
      toggle: false,
    });
    act(() => (dialog.querySelector('[aria-label="Selecionar linha 1"]') as HTMLElement).click());
    expect(sent).toContainEqual({
      cmd: "programmer.select",
      fixtures: [0, 1],
      toggle: false,
    });
    act(() => (dialog.querySelector('[aria-label="Selecionar tudo"]') as HTMLElement).click());
    expect(sent).toContainEqual({
      cmd: "programmer.select",
      fixtures: [0, 1],
      toggle: false,
    });

    // X/Y + Aplicar reorganiza row-major; grupo pequeno demais avisa e não emite.
    const input = (label: string) => dialog.querySelector(`[aria-label="${label}"]`) as HTMLInputElement;
    const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
    act(() => {
      setter.call(input("Colunas"), "1");
      input("Colunas").dispatchEvent(new Event("input", { bubbles: true }));
      setter.call(input("Linhas"), "2");
      input("Linhas").dispatchEvent(new Event("input", { bubbles: true }));
    });
    act(() =>
      ([...dialog.querySelectorAll("button")].find(
        (button) => button.textContent === "Aplicar grade",
      ) as HTMLElement).click(),
    );
    expect(sent).toContainEqual({
      cmd: "group.set_layout",
      id: 0,
      size: { x: 1, y: 2 },
      heads: [
        { x: 0, y: 0, fixture: 0, head: 0 },
        { x: 0, y: 1, fixture: 1, head: 0 },
      ],
    });

    // Arrastar uma célula sobre a outra troca as posições (mesmo tamanho).
    const drop = new Event("drop", { bubbles: true, cancelable: true });
    Object.defineProperty(drop, "dataTransfer", {
      value: {
        types: ["application/x-openlights-group-cell"],
        getData: () => "0,0",
        setData: () => {},
        dropEffect: "move",
        effectAllowed: "move",
      },
    });
    act(() => (dialog.querySelector('[data-cell="1,0"]') as HTMLElement).dispatchEvent(drop));
    expect(sent).toContainEqual({
      cmd: "group.set_layout",
      id: 0,
      size: { x: 3, y: 1 },
      heads: [
        { x: 1, y: 0, fixture: 0, head: 0 },
        { x: 0, y: 0, fixture: 1, head: 0 },
      ],
    });

    // Adicionar aparelho do show: entra na primeira célula livre (head 0).
    const select = dialog.querySelector('[aria-label="Adicionar aparelho"]') as HTMLSelectElement;
    act(() => {
      select.value = "2";
      select.dispatchEvent(new Event("change", { bubbles: true }));
    });
    expect(sent).toContainEqual({
      cmd: "group.set_layout",
      id: 0,
      size: { x: 3, y: 1 },
      heads: [
        { x: 0, y: 0, fixture: 0, head: 0 },
        { x: 1, y: 0, fixture: 1, head: 0 },
        { x: 2, y: 0, fixture: 2, head: 0 },
      ],
    });

    // Escolher a célula e Remover tira o aparelho da grade (sai do grupo).
    act(() => (dialog.querySelector('[data-cell="0,0"]') as HTMLElement).click());
    act(() => (dialog.querySelector('[aria-label="Remover da grade"]') as HTMLElement).click());
    expect(sent).toContainEqual({
      cmd: "group.set_layout",
      id: 0,
      size: { x: 3, y: 1 },
      heads: [{ x: 1, y: 0, fixture: 1, head: 0 }],
    });
  });

  it("arrastar paleta para o fader aplica e grava como cena nova", () => {
    const { container, sent } = setup();
    act(() =>
      ([...container.querySelectorAll("button")].find(
        (button) => button.textContent === "Playback",
      ) as HTMLElement).click(),
    );
    const fader = container.querySelector('[aria-label="Adicionar fader 1"]') as HTMLElement;
    act(() => fader.dispatchEvent(dragEvent("drop", "application/x-openlights-palette", 0)));
    expect(sent).toContainEqual({ cmd: "programmer.apply_palette", id: 0 });
    expect(sent).toContainEqual({
      cmd: "console.store_to_fader",
      fader_index: 0,
      mode: "create_new",
    });
  });

  it("arrastar paleta para a célula vazia cria a cena no slot", () => {
    const { container, sent } = setup();
    const cell = container.querySelector('[aria-label="Célula 03 vazia"]') as HTMLElement;
    act(() => cell.dispatchEvent(dragEvent("drop", "application/x-openlights-palette", 0)));
    expect(sent).toContainEqual({ cmd: "programmer.apply_palette", id: 0 });
    expect(sent).toContainEqual({
      cmd: "programmer.store",
      name: "Branco Quente",
      page: 0,
      slot: 2,
    });
  });
});

describe("SHOW · Stage View (PiP)", () => {
  // O PiP médio tem 520×200; o corpo (sem o cabeçalho de 22px) mede 520×178.
  const originalRect = SVGSVGElement.prototype.getBoundingClientRect;
  afterEach(() => {
    SVGSVGElement.prototype.getBoundingClientRect = originalRect;
  });

  /// Abre o palco pela BuskBar com a caixa do svg fixada em 520×178.
  function openStage() {
    SVGSVGElement.prototype.getBoundingClientRect = () =>
      ({
        left: 0,
        top: 0,
        right: 520,
        bottom: 178,
        width: 520,
        height: 178,
        x: 0,
        y: 0,
        toJSON: () => ({}),
      }) as DOMRect;
    const result = setup();
    const palco = [...result.container.querySelectorAll("button")].find((button) =>
      button.textContent?.includes("PALCO"),
    )!;
    act(() => palco.click());
    return result;
  }

  function pointer(
    svg: SVGSVGElement,
    type: string,
    x: number,
    y: number,
    init: MouseEventInit = {},
  ) {
    act(() =>
      svg.dispatchEvent(
        new MouseEvent(type, { clientX: x, clientY: y, bubbles: true, ...init }),
      ),
    );
  }

  it("E8: PALCO abre, assina os universos a 15 Hz e fecha com V", () => {
    const { container, sent } = setup();
    const palco = [...container.querySelectorAll("button")].find((button) =>
      button.textContent?.includes("PALCO"),
    )!;
    expect(palco.getAttribute("aria-expanded")).toBe("false");
    act(() => palco.click());
    expect(sent).toContainEqual({ cmd: "subscribe", channels: [0], channels_hz: 15 });
    expect(container.querySelector('[aria-label="Stage View"]')).toBeTruthy();
    expect(palco.getAttribute("aria-expanded")).toBe("true");

    act(() =>
      window.dispatchEvent(new KeyboardEvent("keydown", { key: "v", bubbles: true })),
    );
    expect(container.querySelector('[aria-label="Stage View"]')).toBeNull();
    expect(sent.filter((cmd) => cmd.cmd === "subscribe").at(-1)).toEqual({
      cmd: "subscribe",
      channels: [],
      channels_hz: 15,
    });
  });

  it("clique no aparelho seleciona; no vazio não mexe; Ctrl no vazio limpa", () => {
    const { container, sent } = openStage();
    const svg = container.querySelector('[aria-label="Stage View"] svg') as SVGSVGElement;

    // Grid de 2 fixtures em 520×178: Par 01 em (24, 89), Par 02 em (496, 89).
    pointer(svg, "pointerdown", 24, 89);
    pointer(svg, "pointerup", 24, 89);
    expect(sent).toContainEqual({ cmd: "programmer.select", fixtures: [0], toggle: false });

    // Clique no vazio sem modificador: nenhum comando (não perde a seleção).
    sent.length = 0;
    pointer(svg, "pointerdown", 300, 40);
    pointer(svg, "pointerup", 300, 40);
    expect(sent.filter((cmd) => cmd.cmd === "programmer.select")).toEqual([]);

    // Cmd/Ctrl no vazio limpa a seleção.
    pointer(svg, "pointerdown", 300, 40, { ctrlKey: true });
    pointer(svg, "pointerup", 300, 40, { ctrlKey: true });
    expect(sent).toContainEqual({ cmd: "programmer.select", fixtures: [], toggle: false });
  });

  it("Shift/Cmd no aparelho soma ou tira da seleção", () => {
    const { container, sent, store } = openStage();
    const svg = container.querySelector('[aria-label="Stage View"] svg') as SVGSVGElement;
    act(() =>
      store.apply({
        event: "programmer.state",
        selection: [0],
        values: [],
        origin: null,
        blind: false,
        fixture_values: [],
      }),
    );

    // Shift no Par 02 soma.
    pointer(svg, "pointerdown", 496, 89, { shiftKey: true });
    pointer(svg, "pointerup", 496, 89, { shiftKey: true });
    expect(sent).toContainEqual({ cmd: "programmer.select", fixtures: [0, 1], toggle: false });

    // Shift no Par 01 (já selecionado) tira.
    pointer(svg, "pointerdown", 24, 89, { shiftKey: true });
    pointer(svg, "pointerup", 24, 89, { shiftKey: true });
    expect(sent).toContainEqual({ cmd: "programmer.select", fixtures: [], toggle: false });
  });

  it("arraste desenha o marquee e seleciona o que está dentro", () => {
    const { container, sent } = openStage();
    const svg = container.querySelector('[aria-label="Stage View"] svg') as SVGSVGElement;
    pointer(svg, "pointerdown", 10, 10);
    pointer(svg, "pointermove", 510, 170);
    pointer(svg, "pointerup", 510, 170);
    expect(sent).toContainEqual({ cmd: "programmer.select", fixtures: [0, 1], toggle: false });
  });

  it("lembra aberto, tamanho e posição por modo", () => {
    const { container } = setup();
    const palco = () =>
      [...container.querySelectorAll("button")].find((button) =>
        button.textContent?.includes("PALCO"),
      )!;
    const panel = () => container.querySelector('[aria-label="Palco"]') as HTMLElement;
    const mode = (label: string) =>
      act(() =>
        [...container.querySelectorAll("button")]
          .find((button) => button.textContent === label)!
          .click(),
      );

    act(() => palco().click());
    // Tamanho G pelo cabeçalho → 760×300 (+22 do cabeçalho).
    act(() => (container.querySelector('button[title="Palco grande"]') as HTMLElement).click());
    expect(localStorage.getItem("openlights.stage.size.live")).toBe("large");
    expect(panel().style.width).toBe("760px");
    expect(panel().style.height).toBe("322px");

    // Arrastar o cabeçalho: dx = -40 → right 52; dy = -30 → bottom 42.
    const header = panel().firstElementChild as HTMLElement;
    act(() =>
      header.dispatchEvent(new MouseEvent("pointerdown", { clientX: 100, clientY: 100, bubbles: true })),
    );
    act(() =>
      header.dispatchEvent(new MouseEvent("pointermove", { clientX: 60, clientY: 70, bubbles: true })),
    );
    act(() => header.dispatchEvent(new MouseEvent("pointerup", { bubbles: true })));
    expect(panel().style.right).toBe("52px");
    expect(panel().style.bottom).toBe("42px");
    expect(localStorage.getItem("openlights.stage.pos.live")).toBe(
      '{"right":52,"bottom":42}',
    );

    // O EDIT tem memória própria: fechado e médio.
    mode("Edit");
    expect(container.querySelector('[aria-label="Stage View"]')).toBeNull();
    act(() => palco().click());
    expect(panel().style.width).toBe("520px");
    expect(panel().style.right).toBe("12px");

    // O LIVE volta aberto, grande e na posição arrastada.
    mode("Live");
    expect(container.querySelector('[aria-label="Stage View"]')).toBeTruthy();
    expect(panel().style.width).toBe("760px");
    expect(panel().style.right).toBe("52px");
  });

  it("EDIT com o PiP aberto mantém uma assinatura com todos os universos (issue 06)", () => {
    const { container, sent, store } = setup();
    act(() => store.update((current) => ({ ...current, universes: 2 })));
    const palco = [...container.querySelectorAll("button")].find((button) =>
      button.textContent?.includes("PALCO"),
    )!;
    act(() => palco.click());
    expect(sent).toContainEqual({ cmd: "subscribe", channels: [0, 1], channels_hz: 15 });

    const mode = (label: string) =>
      act(() =>
        [...container.querySelectorAll("button")]
          .find((button) => button.textContent === label)!
          .click(),
      );
    // O palco também fica aberto no EDIT (memória por modo).
    localStorage.setItem("openlights.stage.open.edit", "1");
    // O drawer não assina `[0]` a 12 Hz por cima do palco.
    mode("Edit");
    expect(sent.some((command) => command.cmd === "subscribe" && command.channels_hz === 12)).toBe(
      false,
    );
    expect(sent.filter((command) => command.cmd === "subscribe").at(-1)).toEqual({
      cmd: "subscribe",
      channels: [0, 1],
      channels_hz: 15,
    });

    // Sair do EDIT com o palco aberto mantém o stream vivo.
    mode("Live");
    expect(sent.filter((command) => command.cmd === "subscribe").at(-1)).toEqual({
      cmd: "subscribe",
      channels: [0, 1],
      channels_hz: 15,
    });
  });

  it("reconectar reassina o palco sem reload (issue 06)", () => {
    const { container, sent, store } = setup();
    const palco = [...container.querySelectorAll("button")].find((button) =>
      button.textContent?.includes("PALCO"),
    )!;
    act(() => palco.click());
    const before = sent.filter((command) => command.cmd === "subscribe").length;

    act(() => store.update((current) => ({ ...current, status: "open" })));
    act(() => store.update((current) => ({ ...current, status: "closed" })));
    act(() => store.update((current) => ({ ...current, status: "open" })));

    const subscriptions = sent.filter((command) => command.cmd === "subscribe");
    expect(subscriptions.length).toBeGreaterThan(before);
    expect(subscriptions.at(-1)).toEqual({
      cmd: "subscribe",
      channels: [0],
      channels_hz: 15,
    });
  });
});

describe("SHOW · Playback em faixas (issue 07)", () => {
  function withPages() {
    const result = setup();
    act(() =>
      result.store.apply({
        event: "console.list",
        pages: [
          { id: 0, name: "Dimmer", cells: [{ slot: 0, function: 0 }] },
          { id: 1, name: "Cores", cells: [{ slot: 0, function: 4 }] },
          { id: 2, name: "Moves", cells: [] },
        ],
      }),
    );
    return result;
  }

  function toggleLanes(container: HTMLElement) {
    const faixas = [...container.querySelectorAll("button")].find(
      (button) => button.textContent === "Faixas",
    ) as HTMLElement;
    act(() => faixas.click());
  }

  it("mostra 3 páginas na mesma tela e dispara a função de cada faixa", () => {
    const { container, sent } = withPages();
    toggleLanes(container);
    expect(container.textContent).toContain("PLAYBACK · FAIXAS");
    const lane1 = container.querySelector('[aria-label="Faixa 1"]') as HTMLElement;
    const lane2 = container.querySelector('[aria-label="Faixa 2"]') as HTMLElement;
    const lane3 = container.querySelector('[aria-label="Faixa 3"]') as HTMLElement;
    expect(lane1.textContent).toContain("Dimmer");
    expect(lane1.textContent).toContain("ABERTURA");
    expect(lane2.textContent).toContain("Cores");
    expect(lane2.textContent).toContain("PISCO A");
    expect(lane3.textContent).toContain("Moves");

    // Clicar na célula da faixa 2 dispara a função da página dela.
    act(() =>
      (lane2.querySelector('[aria-label="Função 01 PISCO A"]') as HTMLElement).click(),
    );
    expect(sent).toContainEqual({ cmd: "function.set_status", id: 4, status: "stopped" });

    // A visão persiste por projeto.
    expect(localStorage.getItem("openlights.view:default")).toContain('"lanes"');
  });

  it("menu da faixa troca a página da linha", () => {
    const { container } = withPages();
    toggleLanes(container);
    act(() =>
      (container.querySelector('[aria-label="Página da faixa 1"]') as HTMLElement).dispatchEvent(
        new MouseEvent("click", { bubbles: true }),
      ),
    );
    const moves = [...container.querySelectorAll('[role="menuitem"]')].find(
      (item) => item.textContent === "Moves",
    ) as HTMLElement;
    act(() => moves.click());
    const lane1 = container.querySelector('[aria-label="Faixa 1"]') as HTMLElement;
    expect(lane1.textContent).toContain("Moves");
    expect(lane1.textContent).not.toContain("ABERTURA");
  });

  it("‹/› deslocam a janela de páginas", () => {
    const { container } = withPages();
    toggleLanes(container);
    act(() =>
      (container.querySelector('[aria-label="Próxima página"]') as HTMLElement).click(),
    );
    expect(container.querySelector('[aria-label="Faixa 1"]')!.textContent).toContain("Cores");
    expect(container.querySelector('[aria-label="Faixa 2"]')!.textContent).toContain("Moves");
    act(() =>
      (container.querySelector('[aria-label="Página anterior"]') as HTMLElement).click(),
    );
    expect(container.querySelector('[aria-label="Faixa 1"]')!.textContent).toContain("Dimmer");
  });

  it("STORE numa faixa grava na página daquela linha", () => {
    const { container, sent, store } = withPages();
    toggleLanes(container);
    act(() =>
      store.apply({
        event: "programmer.state",
        selection: [0],
        values: [{ fixture: 0, channel: 1, value: 200 }],
        origin: null,
        blind: false,
        fixture_values: [],
      }),
    );
    const storeButton = [...container.querySelectorAll("button")].find(
      (button) => button.textContent === "Store",
    ) as HTMLElement;
    act(() => storeButton.click());

    // Célula vazia da faixa 2 (Cores) → slot 1 da página 1.
    const lane2 = container.querySelector('[aria-label="Faixa 2"]') as HTMLElement;
    nameScene(lane2, "Célula 02 vazia", "Cena na faixa");
    expect(sent).toContainEqual({
      cmd: "programmer.store",
      name: "Cena na faixa",
      page: 1,
      slot: 1,
    });
  });
});

describe("SHOW · overrides de teste e MIDI (issues 03/13)", () => {
  it("L alterna o Locate e o badge aparece enquanto houver locado (issue 03)", () => {
    const { container, sent, store } = setup();
    act(() =>
      store.apply({
        event: "programmer.state",
        selection: [0],
        values: [],
        origin: null,
        blind: false,
        fixture_values: [],
      }),
    );
    const pressL = () =>
      act(() =>
        window.dispatchEvent(
          new KeyboardEvent("keydown", { key: "l", bubbles: true, cancelable: true }),
        ),
      );

    pressL();
    expect(sent).toContainEqual({ cmd: "fixture.locate", fixtures: [0], on: true });
    act(() => store.apply({ event: "locate.state", fixtures: [0] }));
    expect(container.textContent).toContain("LOCATE ATIVO · 1");

    pressL();
    expect(sent).toContainEqual({ cmd: "fixture.locate", fixtures: [0], on: false });
    act(() => store.apply({ event: "locate.state", fixtures: [] }));
    expect(container.textContent).not.toContain("LOCATE ATIVO");
  });

  it("o badge do Locate solta os aparelhos num clique (issue 03)", () => {
    const { container, sent, store } = setup();
    act(() => store.apply({ event: "locate.state", fixtures: [0, 1] }));
    const release = [...container.querySelectorAll("button")].find(
      (button) => button.textContent === "Soltar locate",
    ) as HTMLElement;
    act(() => release.click());
    expect(sent).toContainEqual({ cmd: "fixture.locate", fixtures: [0, 1], on: false });
  });

  it("MIDI Learn mostra alvo e contagem no SHOW (issue 13)", async () => {
    const access = { inputs: new Map(), onstatechange: null };
    const descriptor = Object.getOwnPropertyDescriptor(navigator, "requestMIDIAccess");
    Object.defineProperty(navigator, "requestMIDIAccess", {
      configurable: true,
      value: async () => access,
    });
    try {
      const { container } = setup();
      await act(async () => {
        await Promise.resolve();
        await Promise.resolve();
      });
      const swatch = container.querySelector('[aria-label="Cor Branco Quente"]') as HTMLElement;
      act(() =>
        swatch.dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true })),
      );
      const learn = [...container.querySelectorAll('[role="menuitem"]')].find(
        (item) => item.textContent === "MIDI Learn…",
      ) as HTMLButtonElement;
      expect(learn.disabled).toBe(false);
      act(() => learn.click());

      const banner = container.querySelector('[aria-label="MIDI Learn"]') as HTMLElement;
      expect(banner.textContent).toContain("Paleta Branco Quente");
      expect(banner.textContent).toContain("mova um controle");
      expect(banner.textContent).toMatch(/\d+ s/);

      // Cancelar encerra a escuta sem deixar aviso de expiração.
      act(() => (banner.querySelector("button") as HTMLElement).click());
      expect(container.querySelector('[aria-label="MIDI Learn"]')).toBeNull();
    } finally {
      if (descriptor) {
        Object.defineProperty(navigator, "requestMIDIAccess", descriptor);
      } else {
        delete (navigator as unknown as { requestMIDIAccess?: unknown }).requestMIDIAccess;
      }
    }
  });

  it("sem WebMIDI o StatusBar explica o Learn desabilitado (issue 13)", async () => {
    delete (navigator as unknown as { requestMIDIAccess?: unknown }).requestMIDIAccess;
    const { container } = setup();
    await act(async () => {
      await Promise.resolve();
      await Promise.resolve();
    });
    expect(container.textContent).toContain("MIDI INDISPONÍVEL");
  });
});