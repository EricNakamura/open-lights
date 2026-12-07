//! Cliente do protocolo UI↔engine (spec 06): WebSocket local + token, JSON,
//! comandos com `ack` e eventos coalescidos.
//!
//! Referência completa de comandos/eventos: `packages/protocol/README.md`.

export type EngineMode = "design" | "operate";

export interface WidgetInfo {
  id: number;
  kind: string;
  caption: string;
  parent: number | null;
  x: number;
  y: number;
  width: number;
  height: number;
  visible: boolean;
  frame_style: string;
  background: string;
  foreground: string;
  font: string;
  action: string | null;
  function: number | null;
  slider_mode: string | null;
  widget_style: string | null;
  inverted: boolean | null;
  low_limit: number | null;
  high_limit: number | null;
  pages: number | null;
  page: number | null;
  disabled: boolean | null;
  allow_children: boolean | null;
  show_header: boolean | null;
  key: string | null;
  presets: { id: number; name: string; factor: number }[];
}

export interface FunctionInfo {
  id: number;
  name: string;
  kind: string;
  running: boolean;
}

export interface SceneValueInfo {
  fixture: number;
  channel: number;
  value: number;
}

export interface ColorInfo {
  index: number;
  argb: number | null;
}

export interface PropertyInfo {
  name: string;
  value: string;
  /** `range`, `list`, `float` ou `string`; ausente em scripts antigos. */
  kind?: string;
  /** Valores aceitos quando `kind === "list"`. */
  values?: string[];
}

export interface FixtureInfo {
  id: number;
  name: string;
  universe: number;
  address: number;
  channels: number;
  mode: string;
  manufacturer: string;
  model: string;
  /// `<ChannelModifier>` da definição por canal (issue 23).
  modifiers?: string[][];
  /// Override de Walk (E5): `[invert_pan, invert_tilt, swap]`.
  invert?: [boolean, boolean, boolean];
  /// Posição no palco (`<Monitor><FxItem>`; origem quando ausente).
  position?: [number, number, number];
  /// Atributo → canal MSB (Stage View 2D, E8).
  attributes?: { attribute: string; channel: number }[];
}

export interface GroupInfo {
  id: number;
  name: string;
  fixtures: number[];
  size: { x: number; y: number };
  /// Posição de cada head na grade (X/Y). Opcional no estado fake dos testes.
  heads?: GroupHeadInfo[];
  master: number;
  /// Geometria + RGB: aceita RGBMatrix animada (galeria do SETUP).
  matrix?: boolean;
}

export interface GroupHeadInfo {
  x: number;
  y: number;
  fixture: number;
  head: number;
}

export interface PaletteInfo {
  id: number;
  type: string;
  name: string;
  value: string;
}

/// Página de playback do console (issue 12): slots 0-based → função.
export interface ConsolePageInfo {
  id: number;
  name: string;
  cells: { slot: number; function: number }[];
}

export type ConsoleFaderMode =
  | "intensity"
  | "temp"
  | "speed"
  | "group"
  | "speed_master"
  | "size_master";

/// Fader de playback do console: slot/função (ou grupo)/modo + valor de
/// runtime (0–255). Em Group Master `function` é `null` e `group` traz o id.
export interface ConsoleFaderInfo {
  slot: number;
  function: number | null;
  group: number | null;
  mode: ConsoleFaderMode;
  value: number;
}

/// Modo do Direct Store sobre o fader (E1).
export type ConsoleStoreMode = "merge" | "overwrite" | "create_new";

export type SceneWizardCategory = "dimmer" | "color" | "move" | "strobe" | "matrix";

export interface SceneWizardLookInfo {
  category: SceneWizardCategory;
  name: string;
}

export interface SceneWizardGroupInfo {
  id: number;
  name: string;
  fixtures: number;
  looks: SceneWizardLookInfo[];
  matrix: boolean;
  without_def: string[];
}

export interface SceneWizardStateEvent {
  event: "scene_wizard.state";
  fixtures: number;
  without_def: string[];
  ungrouped: string[];
  groups: SceneWizardGroupInfo[];
  suggested_groups: SceneWizardGroupInfo[];
  scripts: string[];
}

export interface ProgrammerValue {
  fixture: number;
  channel: number;
  value: number;
}

/// Efeito inline do programmer (E7).
export interface ProgrammerEffectInfo {
  kind: string;
  size: number;
  speed: number;
  phase: number;
  direction: string;
}

/// Valores semânticos por fixture selecionada (issue 30): o drawer mostra
/// direto; `null` = a fixture não tem o canal ou não há valor. Pan/Tilt em graus.
export interface ConsoleShortcutInfo {
  key: string;
  function: number;
}

export interface AttributeValueInfo {
  fixture: number;
  head: number;
  /// Graus (Pan/Tilt) ou % com 1 casa.
  value: number;
}

export interface AttributeInfo {
  attribute: string;
  label: string;
  unit: "degrees" | "percent";
  /// Máximo da unidade (graus: 360/540/270; %: 100).
  max: number;
  values: AttributeValueInfo[];
}

export interface AttributePageInfo {
  group: string;
  attributes: AttributeInfo[];
}

export interface ProgrammerFixtureValues {
  fixture: number;
  dimmer: number | null;
  red: number | null;
  green: number | null;
  blue: number | null;
  white: number | null;
  pan: number | null;
  tilt: number | null;
}

export type SceneStateEvent = {
  event: "scene.state";
  id: number;
  name: string;
  fade_in: number;
  fade_out: number;
  duration: number;
  values: SceneValueInfo[];
};

export type RgbMatrixStateEvent = {
  event: "rgbmatrix.state";
  id: number;
  name: string;
  fade_in: number;
  fade_out: number;
  duration: number;
  tempo: "Time" | "Beats";
  speed_multiplier: number;
  blend_mode: "normal" | "mask" | "additive" | "subtractive";
  control_mode: "rgb" | "white" | "amber" | "uv" | "dimmer" | "shutter";
  fixture_group: number;
  run_order: "loop" | "ping_pong" | "single_shot";
  backward: boolean;
  colors: ColorInfo[];
  properties: PropertyInfo[];
  /// Speed Master (issue 04): `paused` = master em 0%; `effective_speed` = base
  /// × master. Opcionais: shows/engines antigos não mandam (degrada ao nominal).
  paused?: boolean;
  effective_speed?: number;
};

export interface EfxFixtureInfo {
  fixture: number;
  head: number;
  mode: "pan_tilt" | "dimmer" | "rgb";
  direction: "Forward" | "Backward";
  start_offset: number;
}

export type EfxStateEvent = {
  event: "efx.state";
  id: number;
  name: string;
  algorithm: string;
  width: number;
  height: number;
  rotation: number;
  start_offset: number;
  is_relative: boolean;
  fade_in: number;
  fade_out: number;
  duration: number;
  tempo: "Time" | "Beats";
  direction: "Forward" | "Backward";
  run_order: "Loop" | "PingPong" | "SingleShot" | "Random";
  propagation: "Parallel" | "Serial" | "Asymmetric";
  x_offset: number;
  y_offset: number;
  x_frequency: number;
  y_frequency: number;
  x_phase: number;
  y_phase: number;
  fixtures: EfxFixtureInfo[];
};

/// Trajetória de um membro do EFX (issue 04): pontos `(x, y)` do padrão.
export interface EfxTrailMember {
  fixture: number;
  head: number;
  points: [number, number][];
}

export type EfxTrailEvent = {
  event: "efx.trail";
  id: number;
  members: EfxTrailMember[];
};

export interface ChaserStepInfo {
  scene: number;
  name: string;
  fade_in: number;
  hold: number;
  fade_out: number;
}

export type MatricksDirection = "forward" | "backward";

export interface MatricksInfo {
  blocks: number;
  wings: number;
  groups: number;
  interleave: boolean;
  phase: number;
  direction: MatricksDirection;
  steps: number;
}

export interface CueLook {
  dimmer?: string;
  color?: string;
  position?: string;
  strobe?: string;
}

export type MatricksPreviewEvent = {
  event: "matricks.preview";
  steps: number[][];
};

export type CueGeneratedEvent = {
  event: "cue.generated";
  chaser: number;
  name: string;
  bound: number | null;
  generated: boolean;
};

export type EfxCreatedEvent = {
  event: "efx.created";
  id: number;
  name: string;
};

export type ChaserStateEvent = {
  event: "chaser.state";
  id: number;
  name: string;
  fade_in: number;
  fade_out: number;
  duration: number;
  fade_in_mode: "Default" | "Common" | "PerStep";
  fade_out_mode: "Default" | "Common" | "PerStep";
  duration_mode: "Default" | "Common" | "PerStep";
  direction: "Forward" | "Backward";
  run_order: "Loop" | "PingPong" | "SingleShot" | "Random";
  tempo: "Time" | "Beats";
  /// Passo atual do runner; `-1` = parado/sem passo tocando.
  lead: number;
  steps: ChaserStepInfo[];
};

export type RgbMatrixMapEvent = {
  event: "rgbmatrix.map";
  id: number;
  phase: number;
  width: number;
  height: number;
  pixels: number[];
};

/// Matriz existente no show: grupo × script (galeria do SETUP).
export interface MatrixInfo {
  id: number;
  name: string;
  group: number;
  script: string;
}

export type RgbMatrixScriptsEvent = {
  event: "rgbmatrix.scripts";
  scripts: string[];
  matrices: MatrixInfo[];
};

export type RgbMatrixCreatedEvent = {
  event: "rgbmatrix.created";
  id: number;
  name: string;
  group: number;
  script: string;
  /// `false` = reusou a matriz existente do mesmo grupo+script.
  created: boolean;
};

export interface UniversePatchInfo {
  universe: number;
  name: string;
  plugin: string | null;
  output_ip: string | null;
  output_uni: number | null;
  transmit_mode: string | null;
}

export interface FixturePresetInfo {
  name: string;
  group: string;
  colour: string | null;
}

export interface FixtureCapabilityEdit {
  name: string;
  preset: string | null;
  min: number;
  max: number;
}

export interface FixtureChannelEdit {
  name: string;
  preset: string | null;
  default: number | null;
  group: string | null;
  colour: string | null;
  byte: number | null;
  capabilities: FixtureCapabilityEdit[];
  channel_type: string | null;
  /// `<ChannelModifier>` do canal (`Invert`/`Swap`/`Curve`).
  modifiers: string[];
}

export interface FixtureModeEdit {
  name: string;
  channels: string[];
  heads: number[][];
  pan_max: number | null;
  tilt_max: number | null;
}

export interface FixtureDefEdit {
  source: string | null;
  manufacturer: string;
  model: string;
  type_name: string;
  channels: FixtureChannelEdit[];
  modes: FixtureModeEdit[];
}

export interface FixtureDefInfo {
  manufacturer: string;
  model: string;
  modes: { name: string; channels: number }[];
}

export type Event =
  | { event: "welcome"; protocol: number; role: string }
  | { event: "ack"; command: string; tick: number }
  | { event: "error"; command?: string; reason: string }
  | SceneStateEvent
  | RgbMatrixStateEvent
  | RgbMatrixMapEvent
  | RgbMatrixScriptsEvent
  | RgbMatrixCreatedEvent
  | EfxStateEvent
  | ChaserStateEvent
  | MatricksPreviewEvent
  | CueGeneratedEvent
  | EfxCreatedEvent
  | EfxTrailEvent
  | { event: "fixtures.list"; fixtures: FixtureInfo[] }
  | { event: "groups.list"; groups: GroupInfo[] }
  | { event: "group.master"; id: number; value: number }
  | { event: "locate.state"; fixtures: number[] }
  | { event: "palettes.list"; palettes: PaletteInfo[] }
  | { event: "console.list"; pages: ConsolePageInfo[]; shortcuts?: ConsoleShortcutInfo[]; faders?: ConsoleFaderInfo[] }
  | { event: "console.fader"; slot: number; value: number }
  | SceneWizardStateEvent
  | { event: "output.state"; outputs: { universe: number; transmitting: boolean; hz: number }[] }
  | { event: "programmer.state"; selection: number[]; values: ProgrammerValue[]; origin: number | null; active_edit_target?: number | null; effect?: ProgrammerEffectInfo | null; blind: boolean; fixture_values: ProgrammerFixtureValues[]; attribute_pages?: AttributePageInfo[] }
  | { event: "patch.list"; universes: UniversePatchInfo[] }
  | { event: "fixture_defs.list"; defs: FixtureDefInfo[] }
  | { event: "fixture_def.state"; def: FixtureDefEdit }
  | { event: "fixture_def.meta"; types: string[]; presets: FixturePresetInfo[]; groups: string[]; colours: string[]; capability_presets: string[]; fixtures_dir: string | null }
  | { event: "state"; mode: EngineMode; blackout: boolean; grandmaster: number; global_transition_ms: number; blind: boolean; bpm: number; universes: number; running: number[]; buttons: { id: number; value: number }[]; sliders: { id: number; value: number }[]; speed_dials: { id: number; ms: number; factor: number }[]; frames: { id: number; page: number }[]; project: { path: string; dirty: boolean } }
  | { event: "engine.state"; mode: EngineMode; blackout: boolean; grandmaster: number; global_transition_ms: number; blind: boolean; bpm: number }
  | { event: "widgets.list"; width: number; height: number; widgets: WidgetInfo[] }
  | { event: "functions.list"; functions: FunctionInfo[] }
  | { event: "function.state"; id: number; running: boolean }
  | { event: "widget.button"; id: number; state: number }
  | { event: "widget.slider"; id: number; value: number }
  | { event: "widget.speed_dial"; id: number; ms: number; factor: number }
  | { event: "widget.frame"; id: number; page: number }
  | { event: "channels.values"; universe: number; from: number; values: number[] }
  | { event: "project.state"; path: string; dirty: boolean };

export type Command =
  | { cmd: "hello"; token: string; protocol: number }
  | { cmd: "subscribe"; channels: number[]; channels_hz?: number }
  | { cmd: "function.set_status"; id: number; status: "running" | "stopped" | "paused" }
  | { cmd: "widget.press"; id: number }
  | { cmd: "widget.release"; id: number }
  | { cmd: "widget.set_value"; id: number; value: number }
  | { cmd: "widget.preset"; id: number; preset_id: number }
  | { cmd: "widget.speed_dial"; id: number; action: "tap" | "apply" }
  | { cmd: "frame.set_page"; id: number; page: number }
  | { cmd: "grandmaster.set"; value: number }
  | { cmd: "engine.blackout"; on: boolean }
  | { cmd: "engine.blind"; on: boolean }
  | { cmd: "engine.set_bpm"; bpm: number }
  | { cmd: "engine.stop_all" }
  | { cmd: "engine.set"; mode: EngineMode }
  | { cmd: "engine.load_project"; path: string }
  | { cmd: "engine.new_project" }
  | { cmd: "engine.save_project"; path?: string }
  | { cmd: "simpledesk.set_channel"; universe: number; channel: number; value: number }
  | { cmd: "simpledesk.reset"; universe: number; channel?: number }
  | { cmd: "query.state" }
  | { cmd: "query.widgets" }
  | { cmd: "query.functions" }
  | { cmd: "query.channels"; universe: number; from: number; count: number }
  | { cmd: "query.scene"; id: number }
  | { cmd: "query.rgbmatrix"; id: number }
  | { cmd: "query.efx"; id: number }
  | { cmd: "efx.set_property"; id: number; property: string; value: string }
  | { cmd: "efx.add_fixture"; id: number; fixture: number; head: number }
  | { cmd: "efx.remove_fixture"; id: number; fixture: number; head: number }
  | { cmd: "efx.add_selection"; id: number }
  | {
      cmd: "efx.set_member";
      id: number;
      fixture: number;
      head: number;
      direction: string;
      start_offset: number;
    }
  | { cmd: "query.efx_preview"; id: number }
  | { cmd: "efx.create"; name: string }
  | { cmd: "query.chaser"; id: number }
  | { cmd: "chaser.set_property"; id: number; property: string; value: string }
  | { cmd: "chaser.add_step"; id: number; scene: number; index?: number }
  | { cmd: "chaser.remove_step"; id: number; index: number }
  | { cmd: "chaser.move_step"; id: number; from: number; to: number }
  | { cmd: "chaser.set_step"; id: number; index: number; scene?: number; fade_in?: number; hold?: number; fade_out?: number }
  | { cmd: "chaser.create"; name: string }
  | { cmd: "console.preview_matricks"; count: number; matricks: MatricksInfo }
  | { cmd: "console.generate_cue_list"; name: string; groups: number[]; look: CueLook; matricks: MatricksInfo; fade_in: number; hold: number; fade_out: number; create_groups: boolean; bind: boolean }
  | { cmd: "query.fixtures" }
  | { cmd: "query.patch" }
  | { cmd: "query.fixture_defs" }
  | { cmd: "query.fixture_def" ; manufacturer: string; model: string }
  | { cmd: "query.fixture_def_meta" }
  | { cmd: "fixture_def.save"; def: FixtureDefEdit }
  | { cmd: "fixture_def.delete"; manufacturer: string; model: string }
  | { cmd: "fixture_def.import"; filename: string; content: string }
  | { cmd: "query.groups" }
  | { cmd: "query.palettes" }
  | { cmd: "query.console" }
  | { cmd: "query.scene_wizard" }
  | { cmd: "console.set_cell"; page: number; slot: number; function: number | null }
  | { cmd: "console.add_page" }
  | { cmd: "console.bootstrap" }
  | { cmd: "console.set_shortcuts"; shortcuts: ConsoleShortcutInfo[] }
  | { cmd: "console.set_fader"; slot: number; function: number | null; mode: ConsoleFaderMode; group?: number | null }
  | { cmd: "console.fader_value"; slot: number; value: number }
  | { cmd: "console.fader_flash"; slot: number; active: boolean }
  | { cmd: "console.store_to_fader"; page_id?: number; fader_index: number; mode: ConsoleStoreMode; name_hint?: string }
  | {
      cmd: "console.generate_scenes";
      groups: number[];
      categories: SceneWizardCategory[];
      matrix_scripts?: string[];
      brighten?: boolean;
      create_groups?: boolean;
    }
  | { cmd: "programmer.set_attribute"; attribute: string; value: number }
  | { cmd: "programmer.select"; fixtures?: number[]; groups?: number[]; toggle?: boolean }
  | { cmd: "programmer.clear_selection" }
  | { cmd: "programmer.set_value"; fixture: number; channel: number; value: number }
  | { cmd: "programmer.reset_value"; fixture: number; channel?: number }
  | { cmd: "programmer.apply_palette"; id: number }
  | { cmd: "palette.apply"; palette_id: number; fixture_ids?: number[]; fade_ms?: number }
  | { cmd: "palette.create"; palette_type: string; name: string; value: string }
  | { cmd: "palette.capture"; group: string; name: string }
  | { cmd: "palette.rename"; id: number; name: string }
  | { cmd: "palette.set_value"; id: number; value: string }
  | { cmd: "palette.delete"; id: number }
  | { cmd: "programmer.set_dimmer"; value: number }
  | { cmd: "programmer.set_color"; red: number; green: number; blue: number; white: number }
  | { cmd: "programmer.set_pan_tilt"; pan?: number; tilt?: number }
  | { cmd: "programmer.clear" }
  | { cmd: "programmer.set_effect"; kind: string; size?: number; speed?: number; phase?: number; direction?: string }
  | { cmd: "programmer.clear_effect" }
  | { cmd: "programmer.store"; name: string; page?: number; slot?: number; mode?: ConsoleStoreMode }
  | { cmd: "programmer.load_scene"; id: number }
  | { cmd: "programmer.update" }
  | { cmd: "programmer.update_active"; target_function_id?: number; merge?: boolean }
  | { cmd: "programmer.blind"; on: boolean }
  | { cmd: "group.create"; name: string; fixtures?: number[] }
  | { cmd: "group.set_fixtures"; id: number; fixtures: number[] }
  | { cmd: "group.set_layout"; id: number; size: { x: number; y: number }; heads: GroupHeadInfo[] }
  | { cmd: "group.delete"; id: number }
  | { cmd: "group.rename"; id: number; name: string }
  | { cmd: "group.set_master"; id: number; value: number }
  | { cmd: "fixture.locate"; fixtures: number[]; on: boolean }
  | { cmd: "query.locate" }
  | { cmd: "fixture.set_patch"; id: number; universe?: number; address?: number; name?: string }
  | { cmd: "fixture.add"; manufacturer: string; model: string; mode: string; universe: number; address: number; name: string }
  | { cmd: "fixture.delete"; id: number }
  | { cmd: "fixture.set_mode"; id: number; mode: string }
  | { cmd: "fixture.replace"; id: number; manufacturer: string; model: string; mode: string }
  | { cmd: "fixture.set_invert"; id: number; pan?: boolean; tilt?: boolean; swap?: boolean }
  | { cmd: "patch.set_output"; universe: number; output_ip?: string; output_uni?: number; transmit_mode?: string }
  | { cmd: "patch.add_universe" }
  | { cmd: "patch.remove_universe"; universe: number }
  | { cmd: "scene.create"; name: string; page?: number; slot?: number }
  | { cmd: "scene.set_value"; id: number; fixture: number; channel: number; value: number }
  | { cmd: "scene.set_values"; ids: number[]; values: ProgrammerValue[] }
  | { cmd: "scene.remove_value"; id: number; fixture: number; channel: number }
  | { cmd: "function.delete"; id: number }
  | { cmd: "function.rename"; id: number; name: string }
  | { cmd: "function.set_speed"; id: number; fade_in?: number; fade_out?: number; duration?: number }
  | { cmd: "rgbmatrix.set_property"; id: number; name: string; value: string }
  | { cmd: "rgbmatrix.set_color"; id: number; index: number; argb: number | null }
  | { cmd: "rgbmatrix.set_speed_multiplier"; id: number; multiplier: number }
  | { cmd: "rgbmatrix.set_option"; id: number; tag: string; value: string }
  | { cmd: "rgbmatrix.preview"; id: number; phase: number; step?: number }
  | { cmd: "vc.set_geometry"; id: number; x: number; y: number; width: number; height: number }
  | { cmd: "vc.set_caption"; id: number; caption: string }
  | { cmd: "vc.set_function"; id: number; function: number | null }
  | { cmd: "dmxdump.to_scene"; name: string; nonzero_only: boolean; universe?: number; page?: number; slot?: number }
  | { cmd: "chaser.goto"; id: number; index: number }
  | { cmd: "rgbmatrix.create"; name: string; group: number; script: string }
  | { cmd: "query.rgbmatrix_scripts" };

export interface ClientHandlers {
  onEvent: (event: Event) => void;
  onStatus: (status: "connecting" | "open" | "closed") => void;
}

/// Conexão com reconexão automática (a UI é a parte frágil; o engine manda).
export class EngineClient {
  private socket: WebSocket | null = null;
  private closed = false;

  constructor(
    private url: string,
    private token: string,
    private handlers: ClientHandlers,
  ) {}

  connect() {
    this.handlers.onStatus("connecting");
    const socket = new WebSocket(this.url);
    this.socket = socket;
    socket.onopen = () => {
      this.handlers.onStatus("open");
      this.send({ cmd: "hello", token: this.token, protocol: 1 });
    };
    socket.onmessage = (message) => {
      try {
        this.handlers.onEvent(JSON.parse(message.data as string) as Event);
      } catch {
        // mensagem inválida: ignora (o servidor só manda JSON).
      }
    };
    socket.onclose = () => {
      this.handlers.onStatus("closed");
      if (!this.closed) {
        setTimeout(() => this.connect(), 1000);
      }
    };
    socket.onerror = () => socket.close();
  }

  send(command: Command) {
    if (this.socket?.readyState === WebSocket.OPEN) {
      this.socket.send(JSON.stringify(command));
    }
  }

  close() {
    this.closed = true;
    this.socket?.close();
  }
}
