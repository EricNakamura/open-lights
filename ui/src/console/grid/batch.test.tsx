//! Edições em lote da grade PLAYBACK (issue 15): seleção múltipla e as ações
//! do menu de lote, todas em cima dos comandos existentes.

import { describe, expect, it } from "vitest";
import { act } from "react";
import { createRoot } from "react-dom/client";
import type { Command, EngineClient } from "../../protocol";
import { AppStore } from "../../store";
import { ConsoleApp } from "../ConsoleApp";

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
    blind: false,
    bpm: 0,
    universes: 1,
    running: [],
    buttons: [],
    sliders: [],
    speed_dials: [],
    frames: [],
    project: { path: "/tmp/Show.qxw", dirty: false },
  });
  store.apply({
    event: "functions.list",
    functions: [
      { id: 1, name: "Cena A", kind: "Scene", running: false },
      { id: 2, name: "Cena B", kind: "Scene", running: false },
      { id: 3, name: "Cena C", kind: "Scene", running: false },
      { id: 4, name: "Cena D", kind: "Scene", running: false },
      { id: 5, name: "Cena E", kind: "Scene", running: false },
      { id: 6, name: "Cena F", kind: "Scene", running: false },
    ],
  });
  store.apply({
    event: "console.list",
    pages: [{ id: 0, name: "Página 1", cells: [] }],
  });
  store.apply({
    event: "programmer.state",
    selection: [],
    values: [{ fixture: 0, channel: 1, value: 255 }],
    origin: null,
    blind: false,
    fixture_values: [],
  });
  const container = document.createElement("div");
  document.body.append(container);
  const root = createRoot(container);
  act(() => root.render(<ConsoleApp store={store} client={client} />));
  return { container, sent, root, store };
}

function cell(container: HTMLElement, label: string): HTMLElement {
  return container.querySelector(`button[aria-label="${label}"]`) as HTMLElement;
}

function ctrlClick(element: HTMLElement) {
  act(() => {
    element.dispatchEvent(new MouseEvent("click", { bubbles: true, ctrlKey: true }));
  });
}

function openBatch(container: HTMLElement) {
  const trigger = container.querySelector('button[aria-label="Menu de lote"]') as HTMLElement;
  act(() => trigger.click());
}

function menuItem(container: HTMLElement, label: string): HTMLElement {
  return [...container.querySelectorAll('button[role="menuitem"]')].find(
    (button) => button.textContent === label,
  ) as HTMLElement;
}

function button(container: HTMLElement, label: string): HTMLElement {
  return [...container.querySelectorAll("button")].find(
    (button) => button.textContent === label,
  ) as HTMLElement;
}

function type(input: HTMLInputElement, value: string) {
  const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
  act(() => {
    setter.call(input, value);
    input.dispatchEvent(new Event("input", { bubbles: true }));
  });
}

/// Layout fake 3 colunas × 2 linhas (100×100) para o arraste em caixa.
function fakeRects(container: HTMLElement): HTMLElement[] {
  const cells = [...container.querySelectorAll<HTMLElement>("[data-function-id]")];
  cells.forEach((element, index) => {
    const left = (index % 3) * 100;
    const top = Math.floor(index / 3) * 100;
    element.getBoundingClientRect = () =>
      ({
        left,
        top,
        right: left + 100,
        bottom: top + 100,
        width: 100,
        height: 100,
        x: left,
        y: top,
        toJSON: () => ({}),
      }) as DOMRect;
  });
  return cells;
}

function gridOf(container: HTMLElement): HTMLElement {
  return container.querySelector("[data-function-id]")!.parentElement as HTMLElement;
}

describe("edição em lote (issue 15)", () => {
  it("Ctrl+clique seleciona sem disparar e mostra a barra de lote", () => {
    const { container, sent } = setup();
    const first = cell(container, "Cena 01 Cena A");
    ctrlClick(first);
    expect(sent).not.toContainEqual({ cmd: "function.set_status", id: 1, status: "running" });
    expect(first.getAttribute("data-selected")).toBe("true");
    expect(container.textContent).toContain("1 selecionada");

    // Clique simples continua disparando a cena.
    act(() => first.click());
    expect(sent).toContainEqual({ cmd: "function.set_status", id: 1, status: "running" });
  });

  it("Shift+clique seleciona o intervalo e Esc limpa", () => {
    const { container } = setup();
    ctrlClick(cell(container, "Cena 01 Cena A"));
    act(() => {
      cell(container, "Cena 03 Cena C").dispatchEvent(
        new MouseEvent("click", { bubbles: true, shiftKey: true }),
      );
    });
    expect(container.textContent).toContain("3 selecionadas");

    act(() => {
      window.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape" }));
    });
    expect(container.textContent).not.toContain("selecionada");
  });

  it("Shift+clique soma intervalos sem deselecionar o anterior", () => {
    const { container } = setup();
    ctrlClick(cell(container, "Cena 01 Cena A"));
    act(() => {
      cell(container, "Cena 03 Cena C").dispatchEvent(
        new MouseEvent("click", { bubbles: true, shiftKey: true }),
      );
    });
    expect(container.textContent).toContain("3 selecionadas");

    // Segundo intervalo: Ctrl+clique em E (nova âncora) e Shift+clique em F.
    ctrlClick(cell(container, "Cena 05 Cena E"));
    act(() => {
      cell(container, "Cena 06 Cena F").dispatchEvent(
        new MouseEvent("click", { bubbles: true, shiftKey: true }),
      );
    });
    expect(container.textContent).toContain("5 selecionadas");
  });

  it("arrastar em caixa seleciona as células tocadas", () => {
    const { container } = setup();
    const cells = fakeRects(container);
    const grid = gridOf(container);
    // Caixa de (110,10) a (290,190): cobre as células 1, 2, 4 e 5.
    act(() => {
      cells[1].dispatchEvent(
        new PointerEvent("pointerdown", {
          bubbles: true,
          button: 0,
          clientX: 110,
          clientY: 10,
        }),
      );
    });
    act(() => {
      grid.dispatchEvent(
        new PointerEvent("pointermove", { bubbles: true, clientX: 290, clientY: 190 }),
      );
    });
    act(() => {
      grid.dispatchEvent(new PointerEvent("pointerup", { bubbles: true }));
    });
    expect(container.textContent).toContain("4 selecionadas");
  });

  it("arrastar em caixa com Ctrl soma à seleção", () => {
    const { container } = setup();
    ctrlClick(cell(container, "Cena 01 Cena A"));
    const cells = fakeRects(container);
    const grid = gridOf(container);
    // Caixa de (110,110) a (290,190): cobre as células 4 e 5, somando à A.
    act(() => {
      cells[4].dispatchEvent(
        new PointerEvent("pointerdown", {
          bubbles: true,
          button: 0,
          ctrlKey: true,
          clientX: 110,
          clientY: 110,
        }),
      );
    });
    act(() => {
      grid.dispatchEvent(
        new PointerEvent("pointermove", { bubbles: true, clientX: 290, clientY: 190 }),
      );
    });
    act(() => {
      grid.dispatchEvent(new PointerEvent("pointerup", { bubbles: true }));
    });
    expect(container.textContent).toContain("3 selecionadas");
  });

  it("arraste suprime o clique seguinte e pointercancel limpa a caixa", () => {
    const { container, sent } = setup();
    const cells = fakeRects(container);
    const grid = gridOf(container);
    act(() => {
      cells[1].dispatchEvent(
        new PointerEvent("pointerdown", {
          bubbles: true,
          button: 0,
          clientX: 110,
          clientY: 10,
        }),
      );
    });
    act(() => {
      grid.dispatchEvent(
        new PointerEvent("pointermove", { bubbles: true, clientX: 290, clientY: 190 }),
      );
    });
    act(() => {
      grid.dispatchEvent(new PointerEvent("pointerup", { bubbles: true }));
    });
    // O clique seguinte não dispara a cena.
    act(() => cell(container, "Cena 01 Cena A").click());
    expect(sent).not.toContainEqual({ cmd: "function.set_status", id: 1, status: "running" });

    // pointercancel: limpa a caixa e não suprime o clique seguinte.
    act(() => {
      cells[1].dispatchEvent(
        new PointerEvent("pointerdown", {
          bubbles: true,
          button: 0,
          clientX: 110,
          clientY: 10,
        }),
      );
    });
    act(() => {
      grid.dispatchEvent(
        new PointerEvent("pointermove", { bubbles: true, clientX: 290, clientY: 190 }),
      );
    });
    act(() => {
      grid.dispatchEvent(new PointerEvent("pointercancel", { bubbles: true }));
    });
    act(() => cell(container, "Cena 01 Cena A").click());
    expect(sent).toContainEqual({ cmd: "function.set_status", id: 1, status: "running" });
  });

  it("Tempos em lote envia function.set_speed para cada selecionada", () => {
    const { container, sent } = setup();
    ctrlClick(cell(container, "Cena 01 Cena A"));
    ctrlClick(cell(container, "Cena 02 Cena B"));
    openBatch(container);
    act(() => menuItem(container, "Tempos…").click());
    type(container.querySelector('input[aria-label="FadeIn"]') as HTMLInputElement, "1.5");
    act(() => button(container, "Aplicar").click());
    expect(sent).toContainEqual({ cmd: "function.set_speed", id: 1, fade_in: 1500 });
    expect(sent).toContainEqual({ cmd: "function.set_speed", id: 2, fade_in: 1500 });
  });

  it("Renomear em lote aplica prefixo e sufixo", () => {
    const { container, sent } = setup();
    ctrlClick(cell(container, "Cena 01 Cena A"));
    ctrlClick(cell(container, "Cena 02 Cena B"));
    openBatch(container);
    act(() => menuItem(container, "Renomear…").click());
    type(container.querySelector('input[aria-label="Prefixo"]') as HTMLInputElement, "X ");
    act(() => button(container, "Renomear").click());
    expect(sent).toContainEqual({ cmd: "function.rename", id: 1, name: "X Cena A" });
    expect(sent).toContainEqual({ cmd: "function.rename", id: 2, name: "X Cena B" });
  });

  it("Apagar em lote exige dois toques e apaga cada selecionada", () => {
    const { container, sent } = setup();
    ctrlClick(cell(container, "Cena 01 Cena A"));
    ctrlClick(cell(container, "Cena 02 Cena B"));
    openBatch(container);
    act(() => menuItem(container, "Apagar").click());
    act(() => button(container, "Apagar").click());
    expect(sent).not.toContainEqual({ cmd: "function.delete", id: 1 });
    act(() => button(container, "Confirmar apagar").click());
    expect(sent).toContainEqual({ cmd: "function.delete", id: 1 });
    expect(sent).toContainEqual({ cmd: "function.delete", id: 2 });
  });

  it("Valores do programmer grava um scene.set_values para as cenas", () => {
    const { container, sent } = setup();
    ctrlClick(cell(container, "Cena 01 Cena A"));
    ctrlClick(cell(container, "Cena 02 Cena B"));
    openBatch(container);
    act(() => menuItem(container, "Valores do programmer…").click());
    act(() => button(container, "Aplicar").click());
    expect(sent).toContainEqual({
      cmd: "scene.set_values",
      ids: [1, 2],
      values: [{ fixture: 0, channel: 1, value: 255 }],
    });
    expect(sent).not.toContainEqual(expect.objectContaining({ cmd: "scene.set_value" }));
  });


  it("Desvincular remove as células das selecionadas", () => {
    const { container, sent, store } = setup();
    act(() =>
      store.apply({
        event: "console.list",
        pages: [
          {
            id: 0,
            name: "Página 1",
            cells: [
              { slot: 0, function: 1 },
              { slot: 1, function: 2 },
            ],
          },
        ],
      }),
    );
    ctrlClick(cell(container, "Cena 01 Cena A"));
    ctrlClick(cell(container, "Cena 02 Cena B"));
    openBatch(container);
    act(() => menuItem(container, "Desvincular").click());
    expect(sent).toContainEqual({ cmd: "console.set_cell", page: 0, slot: 0, function: null });
    expect(sent).toContainEqual({ cmd: "console.set_cell", page: 0, slot: 1, function: null });
  });

  it("fill da página 0 ignora funções vinculadas em outras páginas (issue 16)", () => {
    const { container, store } = setup();
    act(() =>
      store.apply({
        event: "console.list",
        pages: [
          { id: 0, name: "", cells: [{ slot: 0, function: 1 }] },
          { id: 1, name: "", cells: [] },
        ],
      }),
    );
    // A@0 explícito; B..F preenchem as lacunas.
    expect(container.querySelector('[aria-label="Cena 01 Cena A"]')).toBeTruthy();

    // Move A para a página 1 (o host reemite o console.list).
    act(() =>
      store.apply({
        event: "console.list",
        pages: [
          { id: 0, name: "", cells: [] },
          { id: 1, name: "", cells: [{ slot: 0, function: 1 }] },
        ],
      }),
    );
    // A não volta para a página 0 pelo fill; B assume a primeira lacuna.
    expect(container.querySelector('[aria-label="Cena 01 Cena A"]')).toBeNull();
    expect(container.querySelector('[aria-label="Cena 01 Cena B"]')).toBeTruthy();

    act(() => (container.querySelector('[aria-label="Próxima página"]') as HTMLElement).click());
    expect(container.querySelector('[aria-label="Cena 01 Cena A"]')).toBeTruthy();
  });

  it("Mover para página usa os slots visíveis do destino (issue 17)", () => {
    const { container, sent, store } = setup();
    act(() =>
      store.apply({
        event: "functions.list",
        functions: [
          { id: 1, name: "Cena A", kind: "Scene", running: false },
          { id: 2, name: "Cena B", kind: "Scene", running: false },
          { id: 3, name: "Cena C", kind: "Scene", running: false },
          { id: 4, name: "Cena D", kind: "Scene", running: false },
        ],
      }),
    );
    act(() =>
      store.apply({
        event: "console.list",
        pages: [
          { id: 0, name: "", cells: [] },
          { id: 1, name: "", cells: [{ slot: 0, function: 4 }] },
        ],
      }),
    );
    // Página 0 mostra A@0, B@1, C@2 (D está na página 1).
    expect(container.querySelector('[aria-label="Cena 03 Cena C"]')).toBeTruthy();

    act(() => (container.querySelector('[aria-label="Próxima página"]') as HTMLElement).click());
    ctrlClick(cell(container, "Cena 01 Cena D"));
    openBatch(container);
    act(() => menuItem(container, "Mover para página…").click());
    const select = container.querySelector(
      'select[aria-label="Página de destino"]',
    ) as HTMLSelectElement;
    act(() => {
      const setter = Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, "value")!.set!;
      setter.call(select, "0");
      select.dispatchEvent(new Event("change", { bubbles: true }));
    });
    act(() => button(container, "Mover").click());
    // Primeiro slot livre visível: 3 (A@0, B@1, C@2).
    expect(sent).toContainEqual({ cmd: "console.set_cell", page: 0, slot: 3, function: 4 });
    expect(sent).toContainEqual({ cmd: "console.set_cell", page: 1, slot: 0, function: null });

    act(() =>
      store.apply({
        event: "console.list",
        pages: [
          { id: 0, name: "", cells: [{ slot: 3, function: 4 }] },
          { id: 1, name: "", cells: [] },
        ],
      }),
    );
    act(() => (container.querySelector('[aria-label="Página anterior"]') as HTMLElement).click());
    expect(container.querySelector('[aria-label="Cena 01 Cena A"]')).toBeTruthy();
    expect(container.querySelector('[aria-label="Cena 02 Cena B"]')).toBeTruthy();
    expect(container.querySelector('[aria-label="Cena 03 Cena C"]')).toBeTruthy();
    expect(container.querySelector('[aria-label="Cena 04 Cena D"]')).toBeTruthy();
  });

  it("Mover para a própria página desabilita quando já estão visíveis (issue 17)", () => {
    const { container } = setup();
    ctrlClick(cell(container, "Cena 02 Cena B"));
    openBatch(container);
    act(() => menuItem(container, "Mover para página…").click());
    expect(container.textContent).toContain("As selecionadas já estão nesta página.");
    expect((button(container, "Mover") as HTMLButtonElement).disabled).toBe(true);
  });

  it("Mover desabilita quando o destino não tem slots livres (issue 17)", () => {
    const { container, store } = setup();
    const functions = Array.from({ length: 49 }, (_, index) => ({
      id: index + 1,
      name: `Cena ${index + 1}`,
      kind: "Scene" as const,
      running: false,
    }));
    act(() => store.apply({ event: "functions.list", functions }));
    act(() =>
      store.apply({
        event: "console.list",
        pages: [
          {
            id: 0,
            name: "",
            cells: Array.from({ length: 48 }, (_, slot) => ({ slot, function: slot + 1 })),
          },
          { id: 1, name: "", cells: [{ slot: 0, function: 49 }] },
        ],
      }),
    );
    act(() => (container.querySelector('[aria-label="Próxima página"]') as HTMLElement).click());
    ctrlClick(cell(container, "Cena 01 Cena 49"));
    openBatch(container);
    act(() => menuItem(container, "Mover para página…").click());
    const select = container.querySelector(
      'select[aria-label="Página de destino"]',
    ) as HTMLSelectElement;
    act(() => {
      const setter = Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, "value")!.set!;
      setter.call(select, "0");
      select.dispatchEvent(new Event("change", { bubbles: true }));
    });
    expect(container.textContent).toContain("Sem slots livres suficientes nesta página.");
    expect((button(container, "Mover") as HTMLButtonElement).disabled).toBe(true);
  });

  it("Ctrl/Shift na célula vazia não abre a nomeação (issue 18)", () => {
    const { container, sent } = setup();
    ctrlClick(cell(container, "Cena 01 Cena A"));
    act(() =>
      cell(container, "Célula 07 vazia").dispatchEvent(
        new MouseEvent("click", { bubbles: true, shiftKey: true }),
      ),
    );
    expect(container.querySelector('[aria-label="Nome da célula 07"]')).toBeNull();
    expect(sent).not.toContainEqual(expect.objectContaining({ cmd: "scene.create" }));
    expect(container.textContent).toContain("1 selecionada");
  });

  it("Desvincular limpa também os faders (issue 21)", () => {
    const { container, sent, store } = setup();
    act(() =>
      store.apply({
        event: "console.list",
        pages: [{ id: 0, name: "", cells: [{ slot: 0, function: 1 }] }],
        faders: [{ slot: 2, function: 1, group: null, mode: "intensity", value: 0 }],
      }),
    );
    ctrlClick(cell(container, "Cena 01 Cena A"));
    openBatch(container);
    act(() => menuItem(container, "Desvincular").click());
    expect(sent).toContainEqual({ cmd: "console.set_cell", page: 0, slot: 0, function: null });
    expect(sent).toContainEqual({
      cmd: "console.set_fader",
      slot: 2,
      function: null,
      mode: "intensity",
      group: null,
    });
  });

  it("Desvincular pelo menu da célula limpa célula e fader (issue 21)", () => {
    const { container, sent, store } = setup();
    act(() =>
      store.apply({
        event: "console.list",
        pages: [{ id: 0, name: "", cells: [{ slot: 0, function: 1 }] }],
        faders: [{ slot: 2, function: 1, group: null, mode: "intensity", value: 0 }],
      }),
    );
    act(() =>
      cell(container, "Cena 01 Cena A").dispatchEvent(
        new MouseEvent("contextmenu", { bubbles: true, cancelable: true }),
      ),
    );
    act(() => menuItem(container, "Desvincular").click());
    expect(sent).toContainEqual({ cmd: "console.set_cell", page: 0, slot: 0, function: null });
    expect(sent).toContainEqual({
      cmd: "console.set_fader",
      slot: 2,
      function: null,
      mode: "intensity",
      group: null,
    });
  });

  it("a barra de lote fica depois da grade (issue 22)", () => {
    const { container } = setup();
    ctrlClick(cell(container, "Cena 01 Cena A"));
    const gridCell = container.querySelector("[data-function-id]")!;
    const batchButton = container.querySelector('button[aria-label="Menu de lote"]')!;
    expect(
      gridCell.compareDocumentPosition(batchButton) & Node.DOCUMENT_POSITION_FOLLOWING,
    ).toBeTruthy();
  });

  it("seleção acessível: aria-pressed e Ctrl+Espaço (issue 23)", () => {
    const { container, sent } = setup();
    expect(cell(container, "Cena 01 Cena A").getAttribute("aria-pressed")).toBe("false");
    ctrlClick(cell(container, "Cena 01 Cena A"));
    expect(cell(container, "Cena 01 Cena A").getAttribute("aria-pressed")).toBe("true");
    act(() =>
      cell(container, "Cena 01 Cena A").dispatchEvent(
        new KeyboardEvent("keydown", { key: " ", ctrlKey: true, bubbles: true }),
      ),
    );
    expect(cell(container, "Cena 01 Cena A").getAttribute("aria-pressed")).toBe("false");
    expect(sent).not.toContainEqual({ cmd: "function.set_status", id: 1, status: "running" });
  });
});
