//! SETUP › Funções › Matrizes: grupos elegíveis, galeria grupo × script,
//! idempotência (criar/reusar), prévia e vínculo à célula.

import { describe, expect, it, vi } from "vitest";
import { act } from "react";
import { createRoot } from "react-dom/client";
import type {
  Command,
  ConsolePageInfo,
  EngineClient,
  FunctionInfo,
  GroupInfo,
  RgbMatrixStateEvent,
} from "../../protocol";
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

function setup({
  functions = [{ id: 0, name: "ABERTURA", kind: "Scene", running: false }],
  pages = [{ id: 0, name: "Matrizes", cells: [] }],
}: {
  functions?: FunctionInfo[];
  pages?: ConsolePageInfo[];
} = {}) {
  const sent: Command[] = [];
  const client = { send: (command: Command) => sent.push(command) } as unknown as EngineClient;
  const store = new AppStore();
  store.apply({ event: "groups.list", groups: GROUPS });
  store.apply({ event: "functions.list", functions });
  store.apply({ event: "console.list", pages, shortcuts: [], faders: [] });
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

function matrixState(store: AppStore, overrides: Partial<Omit<RgbMatrixStateEvent, "event">> = {}) {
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
      ...overrides,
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

/// Evento `state` mínimo para simular a troca de projeto (issue 06).
function projectState(path: string, bpm = 0) {
  return {
    event: "state" as const,
    mode: "operate" as const,
    blackout: false,
    grandmaster: 255,
    global_transition_ms: 0,
    blind: false,
    bpm,
    universes: 1,
    running: [] as number[],
    buttons: [],
    sliders: [],
    speed_dials: [],
    frames: [],
    project: { path, dirty: false },
  };
}

function previews(sent: Command[]) {
  return sent.filter(
    (command): command is Extract<Command, { cmd: "rgbmatrix.preview" }> =>
      command.cmd === "rgbmatrix.preview",
  );
}

/// Escolhe o par grupo × script da matriz de teste (MATRIX).
function selectMatrix(container: HTMLElement, store: AppStore) {
  act(() =>
    store.apply({ event: "rgbmatrix.scripts", scripts: ["Onda"], matrices: [MATRIX] }),
  );
  act(() => buttonContaining(container, "Piso").click());
  act(() => buttonContaining(container, "Onda").click());
}

function setSelect(element: HTMLSelectElement, value: string) {
  const setter = Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, "value")!.set!;
  act(() => {
    setter.call(element, value);
    element.dispatchEvent(new Event("change", { bubbles: true }));
  });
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
    // BPM só aparece em Batidas (issue 02).
    expect(container.textContent).not.toContain("BPM 120");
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
    expect(container.textContent).toContain("fixada na célula 02");
  });

  it("empty state honesto quando não há scripts", () => {
    const { container, store } = setup();
    act(() =>
      store.apply({ event: "rgbmatrix.scripts", scripts: [], matrices: [] }),
    );
    expect(container.textContent).toContain("Nenhum script em --scripts");
    expect(container.textContent).toContain("RGBScripts");
  });

  it("prévia usa o tempo efetivo: Velocidade/Duração/Tempo/BPM mudam o passo (issue 02)", () => {
    vi.useFakeTimers();
    try {
      const { container, sent, store } = setup();
      selectMatrix(container, store);
      matrixState(store); // Tempo · 1000 ms · 1× · mapa na fase 0,25
      sent.length = 0;

      act(() => vi.advanceTimersByTime(50));
      expect(previews(sent).at(-1)?.phase).toBeCloseTo(0.3, 3); // 0,25 + 50/1000

      matrixState(store, { speed_multiplier: 2 });
      act(() => vi.advanceTimersByTime(50));
      expect(previews(sent).at(-1)?.phase).toBeCloseTo(0.35, 3); // 0,25 + 50/1000 × 2

      matrixState(store, { tempo: "Beats", duration: 1000 }); // 1 batida = 500 ms
      act(() => vi.advanceTimersByTime(50));
      expect(previews(sent).at(-1)?.phase).toBeCloseTo(0.35, 3);

      act(() => store.apply(projectState("", 240))); // 1 batida = 250 ms
      act(() => vi.advanceTimersByTime(50));
      expect(previews(sent).at(-1)?.phase).toBeCloseTo(0.45, 3); // 0,25 + 50/250

      // Duração 0: a prévia para (nenhum preview novo).
      matrixState(store, { duration: 0 });
      const before = previews(sent).length;
      act(() => vi.advanceTimersByTime(360));
      expect(previews(sent).length).toBe(before);
      expect(container.textContent).toContain("Duração 0: prévia parada");
    } finally {
      vi.useRealTimers();
    }
  });

  it("trocar Tempo converte a Duração preservando o tempo físico (issue 09)", () => {
    const { container, sent, store } = setup();
    selectMatrix(container, store);
    matrixState(store); // Tempo · 1000 ms · BPM 0 → 120

    setSelect(container.querySelector<HTMLSelectElement>('select[aria-label="Tempo"]')!, "Beats");
    expect(sent).toContainEqual({
      cmd: "rgbmatrix.set_property",
      id: 4,
      name: "tempo",
      value: "Beats",
    });
    expect(sent).toContainEqual({ cmd: "function.set_speed", id: 4, duration: 2000 });

    matrixState(store, { tempo: "Beats", duration: 2000 });
    setSelect(container.querySelector<HTMLSelectElement>('select[aria-label="Tempo"]')!, "Time");
    expect(sent).toContainEqual({
      cmd: "rgbmatrix.set_property",
      id: 4,
      name: "tempo",
      value: "Time",
    });
    expect(sent).toContainEqual({ cmd: "function.set_speed", id: 4, duration: 1000 });
  });

  it("mostra o valor efetivo e o congelamento do Speed Master (issue 04)", () => {
    const { container, store } = setup();
    selectMatrix(container, store);
    matrixState(store);
    // Show antigo sem os campos: nada além do nominal.
    expect(container.textContent).not.toContain("efetivo");
    expect(container.textContent).not.toContain("congelada");

    matrixState(store, { effective_speed: 2, paused: false });
    expect(container.textContent).toContain("→ 2,00× efetivo");
    expect(
      (container.querySelector('[aria-label="Velocidade"]') as HTMLInputElement).value,
    ).toBe("1");

    matrixState(store, { effective_speed: 0, paused: true });
    expect(container.textContent).toContain("congelada (Speed Master 0%)");
  });

  it("oferece só as cores 0 e 1 e explica o vermelho padrão (issue 07)", () => {
    const { container, store } = setup();
    selectMatrix(container, store);
    matrixState(store, {
      colors: [
        { index: 0, argb: null },
        { index: 1, argb: null },
        { index: 2, argb: 0xffff0000 },
        { index: 3, argb: 0xff0000ff },
        { index: 4, argb: 0xff00ff00 },
      ],
    });
    expect(container.querySelector('[aria-label="Cor 0"]')).not.toBeNull();
    expect(container.querySelector('[aria-label="Cor 1"]')).not.toBeNull();
    expect(container.querySelector('[aria-label="Cor 2"]')).toBeNull();
    expect(container.textContent).toContain("2–4 não são usadas");
    const zero = container.querySelector('[aria-label="Cor 0"]') as HTMLInputElement;
    expect(zero.value).toBe("#ff0000");
    expect(zero.title).toContain("vermelho padrão");
  });

  it("troca de projeto reconsulta o catálogo e limpa o estado da matriz (issue 06)", () => {
    const { container, sent, store } = setup();
    selectMatrix(container, store);
    matrixState(store);
    expect(container.textContent).toContain("Piso · Onda");
    sent.length = 0;

    act(() => store.apply(projectState("/tmp/outro.qxw")));
    expect(sent).toContainEqual({ cmd: "query.rgbmatrix_scripts" });
    expect(store.getSnapshot().matrixStates[4]).toBeUndefined();
    expect(store.getSnapshot().matrixMaps[4]).toBeUndefined();
    expect(container.textContent).toContain("lendo os scripts de matriz");

    // Com o catálogo do show novo, a aba volta (não fica presa em "lendo…").
    act(() =>
      store.apply({ event: "rgbmatrix.scripts", scripts: ["Varredura"], matrices: [] }),
    );
    expect(container.textContent).toContain("Varredura");
    expect(container.textContent).not.toContain("lendo os scripts de matriz");
  });

  it("vincula no slot do fill, sem pular célula (issue 10)", () => {
    const { container, sent, store } = setup({
      functions: [
        { id: 0, name: "ABERTURA", kind: "Scene", running: false },
        { id: 4, name: "Piso · Onda", kind: "RGBMatrix", running: false },
      ],
    });
    selectMatrix(container, store);
    matrixState(store);
    // O fill já mostra a matriz no slot 01; o vínculo fixa ali (antes pulava).
    act(() => button(container, "Já na célula 02").click());
    expect(sent).toContainEqual({ cmd: "console.set_cell", page: 0, slot: 1, function: 4 });
    expect(container.textContent).toContain("já está na célula 02");
  });

  it("sem páginas, vincula no slot em que a matriz já aparece (issue 10)", () => {
    const { container, sent, store } = setup({
      pages: [],
      functions: [
        { id: 0, name: "ABERTURA", kind: "Scene", running: false },
        { id: 4, name: "Piso · Onda", kind: "RGBMatrix", running: false },
      ],
    });
    selectMatrix(container, store);
    matrixState(store);
    act(() => button(container, "Já na célula 02").click());
    expect(sent).toContainEqual({ cmd: "console.set_cell", page: 0, slot: 1, function: 4 });
  });

  it("prefere a página Matrizes quando a matriz ainda não está na grade (issue 10)", () => {
    const { container, sent, store } = setup({
      pages: [
        { id: 0, name: "Dance", cells: [] },
        { id: 1, name: "Matrizes", cells: [] },
      ],
    });
    act(() =>
      store.apply({
        event: "rgbmatrix.created",
        id: 4,
        name: "Piso · Onda",
        group: 0,
        script: "Onda",
        created: true,
      }),
    );
    matrixState(store);
    act(() => button(container, "Vincular célula 01").click());
    expect(sent).toContainEqual({ cmd: "console.set_cell", page: 1, slot: 0, function: 4 });
  });

  it("propriedade list vira dropdown e envia o valor escolhido", () => {
    const { container, sent, store } = setup();
    selectMatrix(container, store);
    matrixState(store, {
      properties: [
        {
          name: "orientation",
          value: "Horizontal",
          kind: "list",
          values: ["Horizontal", "Vertical"],
        },
      ],
    });
    const select = container.querySelector<HTMLSelectElement>(
      'select[aria-label="Valor de orientation"]',
    );
    expect(select).not.toBeNull();
    setSelect(select!, "Vertical");
    expect(sent).toContainEqual({
      cmd: "rgbmatrix.set_property",
      id: 4,
      name: "orientation",
      value: "Vertical",
    });
  });
});
