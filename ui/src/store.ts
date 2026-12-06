//! Store da UI: guarda o layout + o estado de runtime e reduz os eventos do
//! engine. Sem framework — a App usa `useSyncExternalStore`.

import type {
  ConsoleFaderInfo,
  ConsolePageInfo,
  ConsoleShortcutInfo,
  EngineMode,
  Event,
  FixtureDefEdit,
  FixtureDefInfo,
  FixturePresetInfo,
  FixtureInfo,
  FunctionInfo,
  GroupInfo,
  PaletteInfo,
  AttributePageInfo,
  ProgrammerEffectInfo,
  ProgrammerFixtureValues,
  ProgrammerValue,
  RgbMatrixMapEvent,
  RgbMatrixStateEvent,
  RgbMatrixScriptsEvent,
  RgbMatrixCreatedEvent,
  EfxStateEvent,
  EfxTrailEvent,
  ChaserStateEvent,
  CueGeneratedEvent,
  EfxCreatedEvent,
  SceneStateEvent,
  SceneWizardStateEvent,
  UniversePatchInfo,
  WidgetInfo,
} from "./protocol";

export interface AppState {
  status: "connecting" | "open" | "closed";
  mode: EngineMode;
  blackout: boolean;
  /// Blind do console (E3): a saída Art-Net está congelada.
  blind: boolean;
  /// BPM do gerador de batidas (0 = desligado).
  bpm: number;
  grandmaster: number;
  globalTransitionMs: number;
  projectPath: string;
  projectDirty: boolean;
  universes: number;
  canvas: { width: number; height: number };
  widgets: WidgetInfo[];
  functions: FunctionInfo[];
  buttons: Record<number, number>; // 0 inactive, 127 monitoring, 255 active
  sliders: Record<number, number>;
  dials: Record<number, { ms: number; factor: number }>;
  frames: Record<number, number>; // página
  running: Set<number>;
  channels: { universe: number; from: number; values: number[] } | null;
  /// Valores por universo (Stage View 2D, E8): `universe → 512 canais`.
  universeValues: Record<number, number[]>;
  // F2 — editores.
  sceneStates: Record<number, SceneStateEvent>;
  /// Estado do EFX por id (editor).
  efxStates: Record<number, EfxStateEvent>;
  /// Trajetória do EFX por id (painel do editor, issue 04).
  efxTrails: Record<number, EfxTrailEvent>;
  /// Estado do cue list por id (editor).
  chaserStates: Record<number, ChaserStateEvent>;
  /// Preview do gerador Matricks (níveis por fixture/passo).
  matricksPreview: number[][] | null;
  /// Último cue list criado/gerado (a tela de Funções abre o editor).
  cueGenerated: CueGeneratedEvent | null;
  efxCreated: EfxCreatedEvent | null;
  matrixStates: Record<number, RgbMatrixStateEvent>;
  matrixMaps: Record<number, RgbMatrixMapEvent>;
  /// Scripts de matriz + matrizes existentes (galeria do SETUP).
  matrixScripts: RgbMatrixScriptsEvent | null;
  /// Última matriz criada/reusada (`rgbmatrix.create`).
  matrixCreated: RgbMatrixCreatedEvent | null;
  fixtures: FixtureInfo[];
  patch: UniversePatchInfo[];
  fixtureDefs: FixtureDefInfo[];
  /// Definição aberta no editor (SETUP › FIXTURES).
  fixtureDefEdit: FixtureDefEdit | null;
  /// Catálogo do editor (tipos/presets/grupos/cores).
  fixtureDefMeta: {
    types: string[];
    presets: FixturePresetInfo[];
    groups: string[];
    colours: string[];
    capabilityPresets: string[];
    fixturesDir: string | null;
  } | null;
  groups: GroupInfo[];
  palettes: PaletteInfo[];
  /// Páginas de playback do console (issue 12). Vazio = grade sequencial.
  consolePages: ConsolePageInfo[];
  /// Faders de playback do console (`<ConsoleFaders>`; valor de runtime).
  consoleFaders: ConsoleFaderInfo[];
  /// Atalhos tecla → função do `.qxw` (`<ConsoleShortcuts>`).
  consoleShortcuts: ConsoleShortcutInfo[];
  /// `console.list` já chegou para o projeto atual (distingue de "sem dados").
  consoleLoaded: boolean;
  /// Relatório do wizard de cenas (`query.scene_wizard`).
  sceneWizard: SceneWizardStateEvent | null;
  /// Seleção e valores staged do programmer (E2b); `origin` = cena carregada
  /// para edição (issue 13); `blind` = blind de edição (issue 20);
  /// `fixtureValues` = valores semânticos por selecionada (issue 30).
  programmer: {
    selection: number[];
    values: ProgrammerValue[];
    origin: number | null;
    /// Última cena disparada pelo operador (alvo do UPDATE rápido, E1).
    activeEditTarget: number | null;
    /// Efeito inline ativo (E7).
    effect: ProgrammerEffectInfo | null;
    blind: boolean;
    fixtureValues: ProgrammerFixtureValues[];
    attributePages: AttributePageInfo[];
  };
  /// Fixtures com LOCATE/TESTAR ligado (issue 16).
  locate: number[];
  /// Status real das saídas por universo (issue 18).
  outputStates: Record<number, { transmitting: boolean; hz: number }>;
  /// Última mensagem do evento `error` (issue 32); o toast consome e limpa.
  lastError: { command?: string; reason: string } | null;
}
export const initialState: AppState = {
  status: "connecting",
  mode: "design",
  blackout: false,
  blind: false,
  bpm: 0,
  grandmaster: 255,
  globalTransitionMs: 0,
  projectPath: "",
  projectDirty: false,
  universes: 0,
  canvas: { width: 1920, height: 1080 },
  widgets: [],
  functions: [],
  buttons: {},
  sliders: {},
  dials: {},
  frames: {},
  running: new Set(),
  channels: null,
  universeValues: {},
  sceneStates: {},
  efxStates: {},
  efxTrails: {},
  chaserStates: {},
  matricksPreview: null,
  cueGenerated: null,
  efxCreated: null,
  matrixStates: {},
  matrixMaps: {},
  matrixScripts: null,
  matrixCreated: null,
  fixtures: [],
  patch: [],
  fixtureDefs: [],
  fixtureDefEdit: null,
  fixtureDefMeta: null,
  groups: [],
  palettes: [],
  consolePages: [],
  consoleFaders: [],
  consoleShortcuts: [],
  consoleLoaded: false,
  sceneWizard: null,
  programmer: {
    selection: [],
    values: [],
    origin: null,
    activeEditTarget: null,
    effect: null,
    blind: false,
    fixtureValues: [],
    attributePages: [],
  },
  locate: [],
  outputStates: {},
  lastError: null,
};

export class AppStore {
  private state = initialState;
  private listeners = new Set<() => void>();

  subscribe = (listener: () => void) => {
    this.listeners.add(listener);
    return () => this.listeners.delete(listener);
  };

  getSnapshot = () => this.state;

  update(change: (state: AppState) => AppState) {
    this.state = change(this.state);
    for (const listener of this.listeners) {
      listener();
    }
  }

  /// Reduz um evento do engine.
  apply(event: Event) {
    this.update((state) => reduce(state, event));
  }
}

export function reduce(state: AppState, event: Event): AppState {
  switch (event.event) {
    case "welcome":
      return state;
    case "state": {
      const buttons: Record<number, number> = {};
      for (const button of event.buttons) {
        buttons[button.id] = button.value;
      }
      const sliders: Record<number, number> = {};
      for (const slider of event.sliders) {
        sliders[slider.id] = slider.value;
      }
      const dials: Record<number, { ms: number; factor: number }> = {};
      for (const dial of event.speed_dials) {
        dials[dial.id] = { ms: dial.ms, factor: dial.factor };
      }
      const frames: Record<number, number> = {};
      for (const frame of event.frames) {
        frames[frame.id] = frame.page;
      }
      return {
        ...state,
        mode: event.mode,
        blackout: event.blackout,
        blind: event.blind,
        bpm: event.bpm,
        grandmaster: event.grandmaster,
        globalTransitionMs: event.global_transition_ms,
        running: new Set(event.running),
        buttons,
        sliders,
        dials,
        frames,
        projectPath: event.project.path,
        projectDirty: event.project.dirty,
        universes: event.universes,
        // Troca de projeto: as listas do console são recarregadas (e os
        // atalhos do arquivo novo não podem herdar os do anterior).
        ...(event.project.path !== state.projectPath
          ? {
              consolePages: [],
              consoleFaders: [],
              consoleShortcuts: [],
              consoleLoaded: false,
              sceneWizard: null,
              chaserStates: {},
              efxStates: {},
              efxTrails: {},
              cueGenerated: null,
              efxCreated: null,
              matrixScripts: null,
              matrixCreated: null,
              matrixStates: {},
              matrixMaps: {},
            }
          : {}),
      };
    }
    case "engine.state":
      return {
        ...state,
        mode: event.mode,
        blackout: event.blackout,
        blind: event.blind,
        bpm: event.bpm,
        grandmaster: event.grandmaster,
        globalTransitionMs: event.global_transition_ms,
      };
    case "widgets.list":
      return {
        ...state,
        canvas: { width: event.width, height: event.height },
        widgets: event.widgets,
      };
    case "functions.list":
      // Cenas apagadas não deixam estado órfão no cache (item 8, issue 38) e o
      // `running` vem do engine — reconcilia o badge (issue 03: SingleShot
      // termina sozinho sem `function.state`).
      return {
        ...state,
        functions: event.functions,
        running: new Set(event.functions.filter((fn) => fn.running).map((fn) => fn.id)),
        sceneStates: Object.fromEntries(
          Object.entries(state.sceneStates).filter(([id]) =>
            event.functions.some((fn) => fn.id === Number(id)),
          ),
        ),
      };
    case "function.state": {
      const running = new Set(state.running);
      if (event.running) {
        running.add(event.id);
      } else {
        running.delete(event.id);
      }
      return { ...state, running };
    }
    case "widget.button":
      return { ...state, buttons: { ...state.buttons, [event.id]: event.state } };
    case "widget.slider":
      return { ...state, sliders: { ...state.sliders, [event.id]: event.value } };
    case "widget.speed_dial":
      return {
        ...state,
        dials: { ...state.dials, [event.id]: { ms: event.ms, factor: event.factor } },
      };
    case "widget.frame":
      return { ...state, frames: { ...state.frames, [event.id]: event.page } };
    case "channels.values": {
      const universeValues = { ...state.universeValues };
      const current = universeValues[event.universe] ?? [];
      const next = current.slice();
      event.values.forEach((value, index) => {
        next[event.from + index] = value;
      });
      universeValues[event.universe] = next;
      return {
        ...state,
        channels: { universe: event.universe, from: event.from, values: event.values },
        universeValues,
      };
    }
    case "project.state":
      return {
        ...state,
        projectPath: event.path,
        projectDirty: event.dirty,
        ...(event.path !== state.projectPath ? { sceneWizard: null } : {}),
      };
    case "scene.state":
      return { ...state, sceneStates: { ...state.sceneStates, [event.id]: event } };
    case "rgbmatrix.state":
      return { ...state, matrixStates: { ...state.matrixStates, [event.id]: event } };
    case "efx.state":
      return { ...state, efxStates: { ...state.efxStates, [event.id]: event } };
    case "efx.trail":
      return { ...state, efxTrails: { ...state.efxTrails, [event.id]: event } };
    case "chaser.state":
      return { ...state, chaserStates: { ...state.chaserStates, [event.id]: event } };
    case "matricks.preview":
      return { ...state, matricksPreview: event.steps };
    case "cue.generated":
      return { ...state, cueGenerated: event };
    case "efx.created":
      return { ...state, efxCreated: event };
    case "rgbmatrix.map":
      return { ...state, matrixMaps: { ...state.matrixMaps, [event.id]: event } };
    case "rgbmatrix.scripts":
      return { ...state, matrixScripts: event };
    case "rgbmatrix.created":
      return { ...state, matrixCreated: event };
    case "fixtures.list":
      return { ...state, fixtures: event.fixtures };
    case "groups.list":
      return { ...state, groups: event.groups };
    case "group.master":
      return {
        ...state,
        groups: state.groups.map((group) =>
          group.id === event.id ? { ...group, master: event.value } : group,
        ),
      };
    case "palettes.list":
      return { ...state, palettes: event.palettes };
    case "console.list":
      return {
        ...state,
        consolePages: event.pages,
        consoleFaders: event.faders ?? [],
        consoleShortcuts: event.shortcuts ?? [],
        consoleLoaded: true,
      };
    case "console.fader":
      return {
        ...state,
        consoleFaders: state.consoleFaders.map((fader) =>
          fader.slot === event.slot ? { ...fader, value: event.value } : fader,
        ),
      };
    case "scene_wizard.state":
      return { ...state, sceneWizard: event };
    case "programmer.state":
      return {
        ...state,
        programmer: {
          selection: event.selection,
          values: event.values,
          origin: event.origin,
          activeEditTarget: event.active_edit_target ?? null,
          effect: event.effect ?? null,
          blind: event.blind,
          fixtureValues: event.fixture_values,
          attributePages: event.attribute_pages ?? [],
        },
      };
    case "locate.state":
      return { ...state, locate: event.fixtures };
    case "patch.list":
      return {
        ...state,
        patch: event.universes,
        // Fonte única: o patch.list é reemitido ao criar/remover universo (43);
        // o `universes` do event.state inicial é só o boot.
        universes: event.universes.length,
      };
    case "fixture_defs.list":
      return { ...state, fixtureDefs: event.defs };
    case "fixture_def.state":
      return { ...state, fixtureDefEdit: event.def };
    case "fixture_def.meta":
      return {
        ...state,
        fixtureDefMeta: {
          types: event.types,
          presets: event.presets,
          groups: event.groups,
          colours: event.colours,
          capabilityPresets: event.capability_presets,
          fixturesDir: event.fixtures_dir,
        },
      };
    case "output.state": {
      const outputStates = { ...state.outputStates };
      for (const output of event.outputs) {
        outputStates[output.universe] = { transmitting: output.transmitting, hz: output.hz };
      }
      return { ...state, outputStates };
    }
    case "ack":
      return state;
    case "error":
      return { ...state, lastError: { command: event.command, reason: event.reason } };
  }
}
