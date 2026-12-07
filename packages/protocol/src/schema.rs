//! Mensagens do protocolo: comandos (UI → engine) e eventos (engine → UI).
//! Nomes no wire com **pontos** (spec 06/f11 §7); o schema fino foi fechado aqui.
//!
//! Referência humana completa (com teste de completude): `README.md` deste crate.

use serde::{Deserialize, Serialize};

use crate::layout::WidgetInfo;

fn default_true() -> bool {
    true
}

/// Modos do Doc (`doc.cpp:345-375`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EngineMode {
    Design,
    Operate,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(tag = "cmd")]
pub enum Command {
    /// `setFunctionStatus` do webaccess (source = master, limpa todas as sources).
    #[serde(rename = "function.set_status")]
    FunctionSetStatus { id: u32, status: FunctionStatus },
    /// Par press/release (Flash desliga no release; Toggle ignora release).
    #[serde(rename = "widget.press")]
    WidgetPress { id: u32 },
    #[serde(rename = "widget.release")]
    WidgetRelease { id: u32 },
    /// Slider 0–255 cru (Level faz clamp em Low/High) ou dial do SpeedDial (ms).
    #[serde(rename = "widget.set_value")]
    WidgetSetValue { id: u32, value: u32 },
    /// `<Preset>` do SpeedDial (factor relativo ou valor fixo — spec f11 §4.2).
    #[serde(rename = "widget.preset")]
    WidgetPreset { id: u32, preset_id: u32 },
    #[serde(rename = "widget.speed_dial")]
    WidgetSpeeddial { id: u32, action: SpeeddialAction },
    #[serde(rename = "frame.set_page")]
    FrameSetPage { id: u32, page: u32 },
    #[serde(rename = "frame.next_page")]
    FrameNextPage { id: u32 },
    #[serde(rename = "frame.prev_page")]
    FramePrevPage { id: u32 },
    #[serde(rename = "grandmaster.set")]
    GrandmasterSet { value: u8 },
    #[serde(rename = "engine.blackout")]
    EngineBlackout { on: bool },
    /// Blind do console (E3): congela a saída Art-Net; o engine segue rodando.
    #[serde(rename = "engine.blind")]
    EngineBlind { on: bool },
    /// BPM do gerador de batidas interno (0 = desliga).
    #[serde(rename = "engine.set_bpm")]
    EngineSetBpm { bpm: u32 },
    #[serde(rename = "engine.stop_all")]
    EngineStopAll,
    #[serde(rename = "engine.fade_and_stop_all")]
    EngineFadeAndStopAll { ms: u32 },
    /// Design/Operate: em Design os widgets da VC não escrevem e o autostart
    /// dispara na virada para Operate (`doc.cpp:358-372`).
    #[serde(rename = "engine.set")]
    EngineSet { mode: EngineMode },
    /// Caminho absoluto escolhido pelo shell (o protocolo não abre diálogo).
    #[serde(rename = "engine.load_project")]
    EngineLoadProject { path: String },
    /// Cria um show vazio em memória; o arquivo só nasce no primeiro save.
    #[serde(rename = "engine.new_project")]
    EngineNewProject,
    /// Grava o `.qxw`; `path` presente = salvar em outro arquivo (Salvar como).
    #[serde(rename = "engine.save_project")]
    EngineSaveProject {
        #[serde(default)]
        path: Option<String>,
    },
    /// Simple Desk (v1): override por canal absoluto.
    #[serde(rename = "simpledesk.set_channel")]
    SimpleDeskSetChannel {
        universe: u32,
        channel: u32,
        value: u8,
    },
    /// `channel: None` = universo inteiro (defaults de volta).
    #[serde(rename = "simpledesk.reset")]
    SimpleDeskReset { universe: u32, channel: Option<u32> },
    #[serde(rename = "query.state")]
    QueryState,
    #[serde(rename = "query.widgets")]
    QueryWidgets,
    #[serde(rename = "query.functions")]
    QueryFunctions,
    #[serde(rename = "query.channels")]
    QueryChannels {
        universe: u32,
        from: u32,
        count: u32,
    },
    /// F2 — editores. `page`/`slot` (opcionais) vinculam a cena criada a uma
    /// célula da página de console (issue 12).
    #[serde(rename = "scene.create")]
    SceneCreate {
        name: String,
        #[serde(default)]
        page: Option<u32>,
        #[serde(default)]
        slot: Option<u32>,
    },
    #[serde(rename = "scene.set_value")]
    SceneSetValue {
        id: u32,
        fixture: u32,
        channel: u32,
        value: u8,
    },
    /// Vários valores em várias cenas num pedido só (issue 19).
    #[serde(rename = "scene.set_values")]
    SceneSetValues {
        ids: Vec<u32>,
        values: Vec<ProgrammerValue>,
    },
    #[serde(rename = "scene.remove_value")]
    SceneRemoveValue { id: u32, fixture: u32, channel: u32 },
    #[serde(rename = "function.delete")]
    FunctionDelete { id: u32 },
    #[serde(rename = "function.rename")]
    FunctionRename { id: u32, name: String },
    #[serde(rename = "function.set_speed")]
    FunctionSetSpeed {
        id: u32,
        fade_in: Option<u32>,
        fade_out: Option<u32>,
        duration: Option<u32>,
    },
    #[serde(rename = "rgbmatrix.set_property")]
    RgbMatrixSetProperty {
        id: u32,
        name: String,
        value: String,
    },
    #[serde(rename = "rgbmatrix.set_color")]
    RgbMatrixSetColor {
        id: u32,
        index: u32,
        argb: Option<u32>,
    },
    #[serde(rename = "rgbmatrix.set_speed_multiplier")]
    RgbMatrixSetSpeedMultiplier { id: u32, multiplier: f64 },
    /// `<ControlMode>`, `<RunOrder>`, `<Direction>`, `<BlendMode>` (atributo)…
    #[serde(rename = "rgbmatrix.set_option")]
    RgbMatrixSetOption { id: u32, tag: String, value: String },
    #[serde(rename = "rgbmatrix.preview")]
    RgbMatrixPreview {
        id: u32,
        phase: f64,
        /// Índice do passo para a cor do preview (editor); ausente = corrente.
        step: Option<i32>,
    },
    #[serde(rename = "vc.set_geometry")]
    VcSetGeometry {
        id: u32,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
    },
    #[serde(rename = "vc.set_caption")]
    VcSetCaption { id: u32, caption: String },
    #[serde(rename = "vc.set_function")]
    VcSetFunction { id: u32, function: Option<u32> },
    /// DMX dump: cena nova com os valores correntes (pre-GM) dos canais.
    #[serde(rename = "dmxdump.to_scene")]
    DmxDumpToScene {
        name: String,
        nonzero_only: bool,
        universe: Option<u32>,
        /// Vínculo opcional à célula do console (issue 12).
        #[serde(default)]
        page: Option<u32>,
        #[serde(default)]
        slot: Option<u32>,
    },
    #[serde(rename = "fixture.set_patch")]
    FixtureSetPatch {
        id: u32,
        universe: Option<u32>,
        address: Option<u32>,
        name: Option<String>,
    },
    /// Patch de saída do universo (Art-Net).
    #[serde(rename = "patch.set_output")]
    PatchSetOutput {
        universe: u32,
        output_ip: Option<String>,
        output_uni: Option<u16>,
        transmit_mode: Option<String>,
    },
    /// Cria um universo vazio (issue 43).
    #[serde(rename = "patch.add_universe")]
    PatchAddUniverse,
    /// Remove um universo sem fixtures patchadas (issue 43).
    #[serde(rename = "patch.remove_universe")]
    PatchRemoveUniverse { universe: u32 },
    /// Adiciona/apaga fixture e troca o modo (definição resolvida no host).
    #[serde(rename = "fixture.add")]
    FixtureAdd {
        manufacturer: String,
        model: String,
        mode: String,
        universe: u32,
        address: u32,
        #[serde(default)]
        name: String,
        /// Grupo de destino: o host vincula a fixture criada no mesmo pedido
        /// (issue 41 — sem previsão de id no cliente).
        #[serde(default)]
        group: Option<u32>,
    },
    #[serde(rename = "fixture.delete")]
    FixtureDelete { id: u32 },
    #[serde(rename = "fixture.set_mode")]
    FixtureSetMode { id: u32, mode: String },
    /// Troca fabricante/modelo/modo mantendo ID/patch; a UI usa para substituir
    /// o aparelho por outro modelo.
    #[serde(rename = "fixture.replace")]
    FixtureReplace {
        id: u32,
        manufacturer: String,
        model: String,
        mode: String,
    },
    /// Walk (E5): inverte Pan/Tilt e/ou troca os eixos em runtime (não grava
    /// no `.qxw`); reemite `fixtures.list`.
    #[serde(rename = "fixture.set_invert")]
    FixtureSetInvert {
        id: u32,
        #[serde(default)]
        pan: bool,
        #[serde(default)]
        tilt: bool,
        #[serde(default)]
        swap: bool,
    },
    /// Grupos de fixture (pool GRUPOS do console).
    #[serde(rename = "query.groups")]
    QueryGroups,
    #[serde(rename = "group.create")]
    GroupCreate {
        name: String,
        /// Fixtures do grupo já na criação (mesmo pedido; o host cria e vincula).
        #[serde(default)]
        fixtures: Vec<u32>,
    },
    #[serde(rename = "group.set_fixtures")]
    GroupSetFixtures { id: u32, fixtures: Vec<u32> },
    /// Grade X×Y explícita do grupo: tamanho + posição de cada head (a grade do
    /// console troca células e reorganiza em colunas).
    #[serde(rename = "group.set_layout")]
    GroupSetLayout {
        id: u32,
        size: GroupSize,
        heads: Vec<GroupHeadInfo>,
    },
    #[serde(rename = "group.delete")]
    GroupDelete { id: u32 },
    /// Renomeia o grupo (issue 35).
    #[serde(rename = "group.rename")]
    GroupRename { id: u32, name: String },
    /// Master dimmer do grupo (bancada; 255 = sem master).
    #[serde(rename = "group.set_master")]
    GroupSetMaster { id: u32, value: u8 },
    /// LOCATE/TESTAR do patch (camada de teste acima de tudo).
    #[serde(rename = "fixture.locate")]
    FixtureLocate { fixtures: Vec<u32>, on: bool },
    #[serde(rename = "query.locate")]
    QueryLocate,
    /// Paletas do show (pool CORES / POSIÇÕES & EFEITOS do console).
    #[serde(rename = "query.palettes")]
    QueryPalettes,
    /// Páginas de playback do console (issue 12).
    #[serde(rename = "query.console")]
    QueryConsole,
    /// Vincula (ou limpa, `function: null`) um slot da página de console.
    #[serde(rename = "console.set_cell")]
    ConsoleSetCell {
        page: u32,
        slot: u32,
        function: Option<u32>,
    },
    /// Cria uma página de console vazia (issue 34).
    #[serde(rename = "console.add_page")]
    ConsoleAddPage,
    /// Substitui o mapa de atalhos do console (tecla → função).
    #[serde(rename = "console.set_shortcuts")]
    ConsoleSetShortcuts { shortcuts: Vec<ConsoleShortcutInfo> },
    /// Atribui (ou limpa, `function: null`) um fader de playback. `group`
    /// configura um Group Master (modo `group`; E1).
    #[serde(rename = "console.set_fader")]
    ConsoleSetFader {
        slot: u32,
        function: Option<u32>,
        mode: ConsoleFaderMode,
        #[serde(default)]
        group: Option<u32>,
    },
    /// Move um fader de playback (runtime; 0–255).
    #[serde(rename = "console.fader_value")]
    ConsoleFaderValue { slot: u32, value: u8 },
    /// Flash/bump momentâneo de um fader (E3): sobe a 255 no press e restaura
    /// no release.
    #[serde(rename = "console.fader_flash")]
    ConsoleFaderFlash { slot: u32, active: bool },
    /// Direct Store (E1): grava o programmer numa cena e vincula ao fader da
    /// bancada em um passo. `Merge`/`Overwrite` agem sobre a cena já vinculada
    /// ao fader; `CreateNew` sempre cria outra. `page_id` (opcional) também
    /// vincula a cena à célula `(page_id, fader_index)` quando ela está vazia.
    #[serde(rename = "console.store_to_fader")]
    ConsoleStoreToFader {
        #[serde(default)]
        page_id: Option<u32>,
        fader_index: u32,
        mode: ConsoleStoreMode,
        #[serde(default)]
        name_hint: Option<String>,
    },
    /// Auto-bootstrap pós-patch (E6): cria grupos, paletas e a página 1 da
    /// bancada (Group Masters + Speed/Size Masters) de forma idempotente.
    #[serde(rename = "console.bootstrap")]
    ConsoleBootstrap,
    /// Gera as cenas do wizard por grupo (categorias escolhidas); o host
    /// atualiza/cria cenas, páginas e matrizes animadas.
    #[serde(rename = "console.generate_scenes")]
    ConsoleGenerateScenes {
        #[serde(default)]
        groups: Vec<u32>,
        categories: Vec<SceneWizardCategory>,
        #[serde(default)]
        matrix_scripts: Vec<String>,
        #[serde(default)]
        brighten: bool,
        #[serde(default)]
        create_groups: bool,
    },
    /// Escreve um atributo na seleção (graus para Pan/Tilt, % para o resto).
    #[serde(rename = "programmer.set_attribute")]
    ProgrammerSetAttribute { attribute: String, value: f64 },
    /// Programmer do console (E2b): seleção + valores staged.
    #[serde(rename = "programmer.select")]
    ProgrammerSelect {
        #[serde(default)]
        fixtures: Vec<u32>,
        #[serde(default)]
        groups: Vec<u32>,
        #[serde(default)]
        toggle: bool,
    },
    #[serde(rename = "programmer.clear_selection")]
    ProgrammerClearSelection,
    #[serde(rename = "programmer.set_value")]
    ProgrammerSetValue {
        fixture: u32,
        channel: u32,
        value: u8,
    },
    #[serde(rename = "programmer.reset_value")]
    ProgrammerResetValue { fixture: u32, channel: Option<u32> },
    #[serde(rename = "programmer.apply_palette")]
    ProgrammerApplyPalette { id: u32 },
    /// Busk ao vivo (E2): aplica a paleta nos `fixture_ids` (vazio = seleção)
    /// com crossfade de `fade_ms` (0 = snap).
    #[serde(rename = "palette.apply")]
    PaletteApply {
        palette_id: u32,
        #[serde(default)]
        fixture_ids: Vec<u32>,
        #[serde(default)]
        fade_ms: u32,
    },
    /// Edição de paletas no pool do console (issue 21).
    #[serde(rename = "palette.create")]
    PaletteCreate {
        palette_type: String,
        name: String,
        value: String,
    },
    /// Captura um preset do programmer para o grupo de atributos (M4).
    #[serde(rename = "palette.capture")]
    PaletteCapture { group: String, name: String },
    #[serde(rename = "palette.rename")]
    PaletteRename { id: u32, name: String },
    #[serde(rename = "palette.set_value")]
    PaletteSetValue { id: u32, value: String },
    #[serde(rename = "palette.delete")]
    PaletteDelete { id: u32 },
    #[serde(rename = "programmer.set_dimmer")]
    ProgrammerSetDimmer { value: u8 },
    #[serde(rename = "programmer.set_color")]
    ProgrammerSetColor {
        red: u8,
        green: u8,
        blue: u8,
        white: u8,
    },
    #[serde(rename = "programmer.set_pan_tilt")]
    ProgrammerSetPanTilt { pan: Option<f32>, tilt: Option<f32> },
    #[serde(rename = "programmer.clear")]
    ProgrammerClear,
    /// Efeito inline do programmer (E7): Circle/Eight/Line/Line2 com Size,
    /// Speed, Phase e Direction. O STORE empacota Scene + EFX numa Collection.
    #[serde(rename = "programmer.set_effect")]
    ProgrammerSetEffect {
        kind: String,
        #[serde(default)]
        size: f64,
        #[serde(default)]
        speed: f64,
        #[serde(default)]
        phase: f64,
        #[serde(default)]
        direction: String,
    },
    #[serde(rename = "programmer.clear_effect")]
    ProgrammerClearEffect,
    /// STORE: cria uma cena nova com os valores staged (o host aplica).
    #[serde(rename = "programmer.store")]
    ProgrammerStore {
        name: String,
        /// Vínculo opcional à célula do console (issue 12).
        #[serde(default)]
        page: Option<u32>,
        #[serde(default)]
        slot: Option<u32>,
        /// Destino ocupado: Merge mantém os canais fora do programmer;
        /// Overwrite (padrão) limpa a cena antes (issue 12).
        #[serde(default)]
        mode: Option<ConsoleStoreMode>,
    },
    /// Carrega a cena no programmer para edição (issue 13): valores staged,
    /// seleção = fixtures da cena e a origem fica rastreada para o UPDATE.
    #[serde(rename = "programmer.load_scene")]
    ProgrammerLoadScene { id: u32 },
    /// UPDATE: grava na cena carregada só os canais alterados desde o load
    /// (o host aplica; sem nada carregado/alterado é `error`).
    #[serde(rename = "programmer.update")]
    ProgrammerUpdate,
    /// UPDATE rápido (E1): grava os valores staged na última cena ativa (ou no
    /// alvo explícito). `merge` mantém os canais que não estão no programmer;
    /// `false` limpa a cena antes de gravar.
    #[serde(rename = "programmer.update_active")]
    ProgrammerUpdateActive {
        #[serde(default)]
        target_function_id: Option<u32>,
        #[serde(default = "default_true")]
        merge: bool,
    },
    /// Blind de edição (issue 20): a camada do programmer não sai no cálculo
    /// (valores staged ficam; cenas/sliders seguem no fio).
    #[serde(rename = "programmer.blind")]
    ProgrammerBlind { on: bool },
    /// Definições disponíveis (do `--fixtures`; para o diálogo de adicionar).
    #[serde(rename = "query.fixture_defs")]
    QueryFixtureDefs,
    /// Definição completa para o editor do SETUP (SETUP › FIXTURES).
    #[serde(rename = "query.fixture_def")]
    QueryFixtureDef { manufacturer: String, model: String },
    /// Catálogo do editor (tipos, presets, grupos e cores do QLC+).
    #[serde(rename = "query.fixture_def_meta")]
    QueryFixtureDefMeta,
    /// Grava uma definição editada/criada no diretório `--fixtures`.
    #[serde(rename = "fixture_def.save")]
    FixtureDefSave { def: FixtureDefEdit },
    /// Apaga o `.qxf` (recusa se houver fixtures patchadas com ele).
    #[serde(rename = "fixture_def.delete")]
    FixtureDefDelete { manufacturer: String, model: String },
    /// Importa uma definição `.qxf` (conteúdo cru; o host grava no diretório de
    /// definições e recarrega o catálogo — issue 17).
    #[serde(rename = "fixture_def.import")]
    FixtureDefImport { filename: String, content: String },
    #[serde(rename = "query.scene")]
    QueryScene { id: u32 },
    #[serde(rename = "query.rgbmatrix")]
    QueryRgbMatrix { id: u32 },
    /// Estado do EFX (editor).
    #[serde(rename = "query.efx")]
    QueryEfx { id: u32 },
    /// Estado de um cue list (Chaser) para o editor.
    #[serde(rename = "query.chaser")]
    QueryChaser { id: u32 },
    /// Propriedade de um cue list (tempos/direção/run order/speed modes).
    #[serde(rename = "chaser.set_property")]
    ChaserSetProperty {
        id: u32,
        property: String,
        value: String,
    },
    /// Adiciona uma cena como passo (fim ou `index`).
    #[serde(rename = "chaser.add_step")]
    ChaserAddStep {
        id: u32,
        scene: u32,
        #[serde(default)]
        index: Option<usize>,
    },
    #[serde(rename = "chaser.remove_step")]
    ChaserRemoveStep { id: u32, index: usize },
    #[serde(rename = "chaser.move_step")]
    ChaserMoveStep { id: u32, from: usize, to: usize },
    #[serde(rename = "chaser.set_step")]
    ChaserSetStep {
        id: u32,
        index: usize,
        #[serde(default)]
        scene: Option<u32>,
        #[serde(default)]
        fade_in: Option<u32>,
        #[serde(default)]
        hold: Option<u32>,
        #[serde(default)]
        fade_out: Option<u32>,
    },
    /// Adiciona/remove uma fixture (head) de um EFX.
    #[serde(rename = "efx.add_fixture")]
    EfxAddFixture { id: u32, fixture: u32, head: u32 },
    #[serde(rename = "efx.remove_fixture")]
    EfxRemoveFixture { id: u32, fixture: u32, head: u32 },
    /// Cria um EFX vazio (o editor adiciona os membros depois).
    #[serde(rename = "efx.create")]
    EfxCreate { name: String },
    /// Cria um cue list vazio (sem passos).
    #[serde(rename = "chaser.create")]
    ChaserCreate { name: String },
    /// Preview da janela Matricks (mesma função do gerador).
    #[serde(rename = "console.preview_matricks")]
    ConsolePreviewMatricks { count: u32, matricks: MatricksInfo },
    /// Gera cenas + cue list a partir de grupos, look base e Matricks.
    #[serde(rename = "console.generate_cue_list")]
    ConsoleGenerateCueList {
        name: String,
        #[serde(default)]
        groups: Vec<u32>,
        look: CueLook,
        matricks: MatricksInfo,
        fade_in: u32,
        hold: u32,
        fade_out: u32,
        #[serde(default)]
        create_groups: bool,
        #[serde(default)]
        bind: bool,
    },
    /// Propriedade do EFX (algoritmo/geometria/velocidades).
    #[serde(rename = "efx.set_property")]
    EfxSetProperty {
        id: u32,
        property: String,
        value: String,
    },
    /// Adiciona a seleção do programmer ao EFX (o host expande fixture × heads).
    #[serde(rename = "efx.add_selection")]
    EfxAddSelection { id: u32 },
    /// Direção/offset de um membro do EFX (editor em painel).
    #[serde(rename = "efx.set_member")]
    EfxSetMember {
        id: u32,
        fixture: u32,
        head: u32,
        direction: String,
        start_offset: i32,
    },
    /// Prévia da trajetória do EFX (um ciclo por membro) → `efx.trail`.
    #[serde(rename = "query.efx_preview")]
    QueryEfxPreview { id: u32 },
    #[serde(rename = "query.fixtures")]
    QueryFixtures,
    #[serde(rename = "query.patch")]
    QueryPatch,
    /// Relatório do wizard de cenas (atributos reais + scripts disponíveis).
    #[serde(rename = "query.scene_wizard")]
    QuerySceneWizard,
    /// Toca o passo `index` do cue list (inicia se estiver parado) — GO/⏮/⏭
    /// do editor em painel. Reemite `chaser.state` com o lead real.
    #[serde(rename = "chaser.goto")]
    ChaserGoto { id: u32, index: usize },
    /// Cria a matriz `grupo × script`; reusa uma existente (idempotente).
    #[serde(rename = "rgbmatrix.create")]
    RgbMatrixCreate {
        name: String,
        group: u32,
        script: String,
    },
    /// Scripts de `--scripts` + matrizes existentes (galeria do SETUP).
    #[serde(rename = "query.rgbmatrix_scripts")]
    QueryRgbMatrixScripts,
}

impl Command {
    /// Consultas (e só elas) valem para observadores: a spec 06 §6 reserva as
    /// conexões extras para conferência — ler sim, operar não.
    pub fn is_read_only(&self) -> bool {
        matches!(
            self,
            Command::QueryState
                | Command::QueryWidgets
                | Command::QueryFunctions
                | Command::QueryChannels { .. }
                | Command::QueryScene { .. }
                | Command::QueryRgbMatrix { .. }
                | Command::QueryEfx { .. }
                | Command::QueryEfxPreview { .. }
                | Command::QueryChaser { .. }
                | Command::ConsolePreviewMatricks { .. }
                | Command::QueryFixtures
                | Command::QueryPatch
                | Command::QueryFixtureDefs
                | Command::QueryFixtureDef { .. }
                | Command::QueryFixtureDefMeta
                | Command::QueryGroups
                | Command::QueryPalettes
                | Command::QueryConsole
                | Command::QueryLocate
                | Command::QuerySceneWizard
                | Command::QueryRgbMatrixScripts
        )
    }

    pub fn name(&self) -> &'static str {
        match self {
            Command::FunctionSetStatus { .. } => "function.set_status",
            Command::WidgetPress { .. } => "widget.press",
            Command::WidgetRelease { .. } => "widget.release",
            Command::WidgetSetValue { .. } => "widget.set_value",
            Command::WidgetPreset { .. } => "widget.preset",
            Command::WidgetSpeeddial { .. } => "widget.speed_dial",
            Command::FrameSetPage { .. } => "frame.set_page",
            Command::FrameNextPage { .. } => "frame.next_page",
            Command::FramePrevPage { .. } => "frame.prev_page",
            Command::GrandmasterSet { .. } => "grandmaster.set",
            Command::EngineBlackout { .. } => "engine.blackout",
            Command::EngineBlind { .. } => "engine.blind",
            Command::EngineSetBpm { .. } => "engine.set_bpm",
            Command::EngineStopAll => "engine.stop_all",
            Command::EngineFadeAndStopAll { .. } => "engine.fade_and_stop_all",
            Command::EngineSet { .. } => "engine.set",
            Command::EngineLoadProject { .. } => "engine.load_project",
            Command::EngineNewProject => "engine.new_project",
            Command::EngineSaveProject { .. } => "engine.save_project",
            Command::SimpleDeskSetChannel { .. } => "simpledesk.set_channel",
            Command::SimpleDeskReset { .. } => "simpledesk.reset",
            Command::QueryState => "query.state",
            Command::QueryWidgets => "query.widgets",
            Command::QueryFunctions => "query.functions",
            Command::QueryChannels { .. } => "query.channels",
            Command::SceneCreate { .. } => "scene.create",
            Command::SceneSetValue { .. } => "scene.set_value",
            Command::SceneSetValues { .. } => "scene.set_values",
            Command::SceneRemoveValue { .. } => "scene.remove_value",
            Command::FunctionDelete { .. } => "function.delete",
            Command::FunctionRename { .. } => "function.rename",
            Command::FunctionSetSpeed { .. } => "function.set_speed",
            Command::RgbMatrixSetProperty { .. } => "rgbmatrix.set_property",
            Command::RgbMatrixSetColor { .. } => "rgbmatrix.set_color",
            Command::RgbMatrixSetSpeedMultiplier { .. } => "rgbmatrix.set_speed_multiplier",
            Command::RgbMatrixSetOption { .. } => "rgbmatrix.set_option",
            Command::RgbMatrixPreview { .. } => "rgbmatrix.preview",
            Command::VcSetGeometry { .. } => "vc.set_geometry",
            Command::VcSetCaption { .. } => "vc.set_caption",
            Command::VcSetFunction { .. } => "vc.set_function",
            Command::DmxDumpToScene { .. } => "dmxdump.to_scene",
            Command::FixtureSetPatch { .. } => "fixture.set_patch",
            Command::PatchSetOutput { .. } => "patch.set_output",
            Command::PatchAddUniverse => "patch.add_universe",
            Command::PatchRemoveUniverse { .. } => "patch.remove_universe",
            Command::FixtureAdd { .. } => "fixture.add",
            Command::FixtureDelete { .. } => "fixture.delete",
            Command::FixtureSetMode { .. } => "fixture.set_mode",
            Command::FixtureReplace { .. } => "fixture.replace",
            Command::FixtureSetInvert { .. } => "fixture.set_invert",
            Command::QueryFixtureDefs => "query.fixture_defs",
            Command::QueryFixtureDef { .. } => "query.fixture_def",
            Command::QueryFixtureDefMeta => "query.fixture_def_meta",
            Command::FixtureDefSave { .. } => "fixture_def.save",
            Command::FixtureDefDelete { .. } => "fixture_def.delete",
            Command::FixtureDefImport { .. } => "fixture_def.import",
            Command::QueryScene { .. } => "query.scene",
            Command::QueryRgbMatrix { .. } => "query.rgbmatrix",
            Command::QueryEfx { .. } => "query.efx",
            Command::QueryChaser { .. } => "query.chaser",
            Command::ChaserSetProperty { .. } => "chaser.set_property",
            Command::ChaserAddStep { .. } => "chaser.add_step",
            Command::ChaserRemoveStep { .. } => "chaser.remove_step",
            Command::ChaserMoveStep { .. } => "chaser.move_step",
            Command::ChaserSetStep { .. } => "chaser.set_step",
            Command::EfxAddFixture { .. } => "efx.add_fixture",
            Command::EfxRemoveFixture { .. } => "efx.remove_fixture",
            Command::EfxCreate { .. } => "efx.create",
            Command::ChaserCreate { .. } => "chaser.create",
            Command::ConsolePreviewMatricks { .. } => "console.preview_matricks",
            Command::ConsoleGenerateCueList { .. } => "console.generate_cue_list",
            Command::EfxSetProperty { .. } => "efx.set_property",
            Command::EfxAddSelection { .. } => "efx.add_selection",
            Command::EfxSetMember { .. } => "efx.set_member",
            Command::QueryEfxPreview { .. } => "query.efx_preview",
            Command::QueryFixtures => "query.fixtures",
            Command::QueryPatch => "query.patch",
            Command::QuerySceneWizard => "query.scene_wizard",
            Command::RgbMatrixCreate { .. } => "rgbmatrix.create",
            Command::QueryRgbMatrixScripts => "query.rgbmatrix_scripts",
            Command::QueryGroups => "query.groups",
            Command::GroupCreate { .. } => "group.create",
            Command::GroupSetFixtures { .. } => "group.set_fixtures",
            Command::GroupSetLayout { .. } => "group.set_layout",
            Command::GroupDelete { .. } => "group.delete",
            Command::GroupRename { .. } => "group.rename",
            Command::GroupSetMaster { .. } => "group.set_master",
            Command::FixtureLocate { .. } => "fixture.locate",
            Command::QueryLocate => "query.locate",
            Command::QueryPalettes => "query.palettes",
            Command::QueryConsole => "query.console",
            Command::ConsoleSetCell { .. } => "console.set_cell",
            Command::ConsoleAddPage => "console.add_page",
            Command::ConsoleSetShortcuts { .. } => "console.set_shortcuts",
            Command::ConsoleSetFader { .. } => "console.set_fader",
            Command::ConsoleFaderValue { .. } => "console.fader_value",
            Command::ConsoleFaderFlash { .. } => "console.fader_flash",
            Command::ConsoleStoreToFader { .. } => "console.store_to_fader",
            Command::ConsoleBootstrap => "console.bootstrap",
            Command::ConsoleGenerateScenes { .. } => "console.generate_scenes",
            Command::ProgrammerSetAttribute { .. } => "programmer.set_attribute",
            Command::ProgrammerSelect { .. } => "programmer.select",
            Command::ProgrammerClearSelection => "programmer.clear_selection",
            Command::ProgrammerSetValue { .. } => "programmer.set_value",
            Command::ProgrammerResetValue { .. } => "programmer.reset_value",
            Command::ProgrammerApplyPalette { .. } => "programmer.apply_palette",
            Command::PaletteApply { .. } => "palette.apply",
            Command::PaletteCreate { .. } => "palette.create",
            Command::PaletteCapture { .. } => "palette.capture",
            Command::PaletteRename { .. } => "palette.rename",
            Command::PaletteSetValue { .. } => "palette.set_value",
            Command::PaletteDelete { .. } => "palette.delete",
            Command::ProgrammerSetDimmer { .. } => "programmer.set_dimmer",
            Command::ProgrammerSetColor { .. } => "programmer.set_color",
            Command::ProgrammerSetPanTilt { .. } => "programmer.set_pan_tilt",
            Command::ProgrammerClear => "programmer.clear",
            Command::ProgrammerSetEffect { .. } => "programmer.set_effect",
            Command::ProgrammerClearEffect => "programmer.clear_effect",
            Command::ProgrammerStore { .. } => "programmer.store",
            Command::ProgrammerLoadScene { .. } => "programmer.load_scene",
            Command::ProgrammerUpdate => "programmer.update",
            Command::ProgrammerUpdateActive { .. } => "programmer.update_active",
            Command::ProgrammerBlind { .. } => "programmer.blind",
            Command::ChaserGoto { .. } => "chaser.goto",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FunctionStatus {
    Running,
    Stopped,
    /// Fora do v1 (pausa não portada) — o despachante devolve `error`.
    Paused,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SpeeddialAction {
    Tap,
    /// Mult/Div/Reset (botões da UI) ainda fora do v1.
    Mult,
    Div,
    Reset,
    /// Reaplica o valor corrente com o factor atual.
    Apply,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "event")]
pub enum Event {
    #[serde(rename = "welcome")]
    Welcome { protocol: u32, role: String },
    #[serde(rename = "ack")]
    Ack { command: String, tick: u64 },
    #[serde(rename = "error")]
    Error { command: String, reason: String },
    #[serde(rename = "function.state")]
    FunctionState { id: u32, running: bool },
    #[serde(rename = "engine.state")]
    EngineState {
        mode: EngineMode,
        blackout: bool,
        grandmaster: u8,
        global_transition_ms: u32,
        blind: bool,
        bpm: u32,
    },
    /// Snapshot completo (resposta de `query.state`): a UI monta a tela daqui.
    #[serde(rename = "state")]
    State {
        mode: EngineMode,
        blackout: bool,
        grandmaster: u8,
        global_transition_ms: u32,
        blind: bool,
        bpm: u32,
        /// Universos do projeto (Simple Desk/Monitor sabem o alcance).
        universes: u32,
        running: Vec<u32>,
        buttons: Vec<WidgetValue>,
        sliders: Vec<WidgetValue>,
        speed_dials: Vec<DialValue>,
        frames: Vec<FrameValue>,
        project: ProjectInfo,
    },
    /// `query.widgets`: o layout da VC (geometria + atributos).
    #[serde(rename = "widgets.list")]
    WidgetsList {
        width: u32,
        height: u32,
        widgets: Vec<WidgetInfo>,
    },
    /// `query.functions`.
    #[serde(rename = "functions.list")]
    FunctionsList { functions: Vec<FunctionInfo> },
    /// Monitor: valores DMX (pós-GM) da faixa pedida.
    #[serde(rename = "channels.values")]
    ChannelsValues {
        universe: u32,
        from: u32,
        values: Vec<u8>,
    },
    /// Caminho/estado do projeto (respostas de load/save e início).
    #[serde(rename = "project.state")]
    ProjectState { path: String, dirty: bool },
    /// F2 — editores: estado tipado por tipo de função.
    #[serde(rename = "scene.state")]
    SceneState {
        id: u32,
        name: String,
        fade_in: u32,
        fade_out: u32,
        duration: u32,
        values: Vec<SceneValueInfo>,
    },
    #[serde(rename = "rgbmatrix.state")]
    RgbMatrixState {
        id: u32,
        name: String,
        fade_in: u32,
        fade_out: u32,
        duration: u32,
        tempo: String,
        speed_multiplier: f64,
        /// Congelada pelo Speed Master (0%) ou pelo run (issue 04).
        paused: bool,
        /// base × Speed Master — 0 com o master em 0.
        effective_speed: f64,
        blend_mode: String,
        control_mode: String,
        fixture_group: u32,
        run_order: String,
        backward: bool,
        colors: Vec<ColorInfo>,
        properties: Vec<PropertyInfo>,
    },
    /// Preview do editor por fase (`rgbmatrix.preview`).
    #[serde(rename = "rgbmatrix.map")]
    RgbMatrixMap {
        id: u32,
        phase: f64,
        width: u32,
        height: u32,
        /// Cores ARGB em ordem de leitura (`y * width + x`).
        pixels: Vec<u32>,
    },
    /// EFX (efeito de movimento): estado para o editor.
    #[serde(rename = "efx.state")]
    EfxState {
        id: u32,
        name: String,
        algorithm: String,
        width: f64,
        height: f64,
        rotation: i32,
        start_offset: i32,
        is_relative: bool,
        fade_in: u32,
        fade_out: u32,
        duration: u32,
        tempo: String,
        direction: String,
        run_order: String,
        propagation: String,
        x_offset: f64,
        y_offset: f64,
        x_frequency: f64,
        y_frequency: f64,
        x_phase: f64,
        y_phase: f64,
        fixtures: Vec<EfxFixtureInfo>,
    },
    /// Trajetória do EFX (editor em painel): um ciclo completo por membro.
    #[serde(rename = "efx.trail")]
    EfxTrail {
        id: u32,
        members: Vec<EfxTrailMember>,
    },
    /// Estado do cue list (Chaser) para o editor.
    #[serde(rename = "chaser.state")]
    ChaserState {
        id: u32,
        name: String,
        fade_in: u32,
        fade_out: u32,
        duration: u32,
        fade_in_mode: String,
        fade_out_mode: String,
        duration_mode: String,
        direction: String,
        run_order: String,
        tempo: String,
        /// Passo atual (lead) do runner; `-1` = parado/sem passo tocando.
        lead: i32,
        steps: Vec<ChaserStepInfo>,
    },
    /// Inventário de fixtures (editores/patch).
    #[serde(rename = "fixtures.list")]
    FixturesList { fixtures: Vec<FixtureInfo> },
    /// Grupos de fixture (pool GRUPOS do console).
    #[serde(rename = "groups.list")]
    GroupsList { groups: Vec<GroupInfo> },
    /// Master do grupo mudou (bancada).
    #[serde(rename = "group.master")]
    GroupMaster { id: u32, value: u8 },
    /// Fixtures com LOCATE/TESTAR ligado.
    #[serde(rename = "locate.state")]
    LocateState { fixtures: Vec<u32> },
    /// Paletas do show (`<Palette>` do `.qxw`; pool CORES/POSIÇÕES).
    #[serde(rename = "palettes.list")]
    PalettesList { palettes: Vec<PaletteInfo> },
    /// Páginas de playback do console (vínculo slot ↔ função; issue 12).
    #[serde(rename = "console.list")]
    ConsoleList {
        pages: Vec<ConsolePageInfo>,
        /// Atalhos tecla → função do `<ConsoleShortcuts>` do `.qxw`.
        #[serde(default)]
        shortcuts: Vec<ConsoleShortcutInfo>,
        /// Faders de playback do `<ConsoleFaders>` (config + valor de runtime).
        #[serde(default)]
        faders: Vec<ConsoleFaderInfo>,
    },
    /// Movimento de um fader de playback (eco do runtime).
    #[serde(rename = "console.fader")]
    ConsoleFader { slot: u32, value: u8 },
    /// Preview do Matricks: níveis 0–255 por fixture em cada passo.
    #[serde(rename = "matricks.preview")]
    MatricksPreview { steps: Vec<Vec<u8>> },
    /// Cue list criado/gerado (a UI abre o editor e sabe se foi vinculado).
    #[serde(rename = "cue.generated")]
    CueGenerated {
        chaser: u32,
        name: String,
        bound: Option<u32>,
        /// `true` = veio do gerador Matricks; `false` = cue list vazio.
        #[serde(default)]
        generated: bool,
    },
    /// EFX criado (a UI abre o editor).
    #[serde(rename = "efx.created")]
    EfxCreated { id: u32, name: String },
    /// Relatório do wizard de cenas: o que o palco permite gerar (por grupo)
    /// e os scripts de matriz disponíveis.
    #[serde(rename = "scene_wizard.state")]
    SceneWizardState {
        fixtures: u32,
        /// Fixtures patchadas sem `.qxf` (ficam fora das cenas).
        without_def: Vec<String>,
        /// Fixtures fora de qualquer grupo (ficam fora das cenas por grupo).
        ungrouped: Vec<String>,
        groups: Vec<SceneWizardGroupInfo>,
        /// Sugestão Palco/Frente/Aéreo/Piso quando ainda não há grupos.
        suggested_groups: Vec<SceneWizardGroupInfo>,
        scripts: Vec<String>,
    },
    /// `query.rgbmatrix_scripts`: scripts disponíveis + matrizes existentes
    /// (grupo × script) para a galeria do SETUP.
    #[serde(rename = "rgbmatrix.scripts")]
    RgbMatrixScripts {
        scripts: Vec<String>,
        matrices: Vec<MatrixInfo>,
    },
    /// Resultado de `rgbmatrix.create`: `created=false` quando reusou.
    #[serde(rename = "rgbmatrix.created")]
    RgbMatrixCreated {
        id: u32,
        name: String,
        group: u32,
        script: String,
        created: bool,
    },
    /// Status real das saídas por universo (issue 18): frames ArtDmx medidos
    /// no host (Hz) e se está transmitindo agora.
    #[serde(rename = "output.state")]
    OutputState { outputs: Vec<OutputStatusInfo> },
    /// Programmer: seleção e valores staged (coalescido por comando); a cena
    /// carregada para edição, se houver (issue 13); o blind de edição; e os
    /// valores semânticos por fixture selecionada (issue 30 — o drawer).
    #[serde(rename = "programmer.state")]
    ProgrammerState {
        selection: Vec<u32>,
        values: Vec<ProgrammerValue>,
        origin: Option<u32>,
        /// Última cena disparada pelo operador (alvo do UPDATE rápido, E1).
        #[serde(default)]
        active_edit_target: Option<u32>,
        /// Efeito inline ativo no programmer (E7).
        #[serde(default)]
        effect: Option<ProgrammerEffectInfo>,
        blind: bool,
        fixture_values: Vec<ProgrammerFixtureValues>,
        /// Páginas por feature group (Dimmer/Position/Color/…) só com os
        /// atributos presentes na seleção (grandMA3-like).
        attribute_pages: Vec<AttributePageInfo>,
    },
    /// Patch de saída por universo (F2).
    #[serde(rename = "patch.list")]
    PatchList { universes: Vec<UniversePatchInfo> },
    /// Definições disponíveis (`--fixtures`).
    #[serde(rename = "fixture_defs.list")]
    FixtureDefsList { defs: Vec<FixtureDefInfo> },
    /// Definição completa para o editor.
    #[serde(rename = "fixture_def.state")]
    FixtureDefState { def: FixtureDefEdit },
    /// Catálogo estático do editor (tipos/presets/grupos/cores do QLC+).
    #[serde(rename = "fixture_def.meta")]
    FixtureDefMeta {
        types: Vec<String>,
        presets: Vec<FixturePresetInfo>,
        groups: Vec<String>,
        colours: Vec<String>,
        /// Presets de `<Capability>` (`QLCCapability::Preset`), na ordem do fork.
        capability_presets: Vec<String>,
        /// Diretório `--fixtures` onde o host grava/recarrega as definições.
        fixtures_dir: Option<String>,
    },
    /// Botão: 0 = Inactive, 127 = Monitoring, 255 = Active (webaccess §7).
    #[serde(rename = "widget.button")]
    ButtonState { id: u32, state: u8 },
    #[serde(rename = "widget.slider")]
    SliderState { id: u32, value: u8 },
    #[serde(rename = "widget.speed_dial")]
    SpeedDialState { id: u32, ms: u32, factor: i32 },
    #[serde(rename = "widget.frame")]
    FrameState { id: u32, page: u32 },
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WidgetValue {
    pub id: u32,
    pub value: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DialValue {
    pub id: u32,
    pub ms: u32,
    pub factor: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FrameValue {
    pub id: u32,
    pub page: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FunctionInfo {
    pub id: u32,
    pub name: String,
    pub kind: String,
    pub running: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ProjectInfo {
    pub path: String,
    pub dirty: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SceneValueInfo {
    pub fixture: u32,
    pub channel: u32,
    pub value: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ColorInfo {
    pub index: u32,
    /// ARGB (como no `.qxw`); ausente quando a cor é inválida (removida).
    pub argb: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PropertyInfo {
    pub name: String,
    pub value: String,
    /// `range`, `list`, `float` ou `string`; vazio em scripts antigos.
    #[serde(default)]
    pub kind: String,
    /// Valores aceitos quando `kind == "list"`.
    #[serde(default)]
    pub values: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FixtureInfo {
    pub id: u32,
    pub name: String,
    pub universe: u32,
    pub address: u32,
    pub channels: u32,
    pub mode: String,
    pub manufacturer: String,
    pub model: String,
    /// `<ChannelModifier>` da definição por canal (issue 23), na ordem:
    /// `"Invert"`, `"Swap"`, `"Curve"` por canal relativo.
    #[serde(default)]
    pub modifiers: Vec<Vec<String>>,
    /// Override de Walk (E5): `[invert_pan, invert_tilt, swap]`.
    #[serde(default)]
    pub invert: [bool; 3],
    /// Posição no palco (`<Monitor><FxItem>`; origem quando ausente).
    #[serde(default)]
    pub position: [f64; 3],
    /// Atributo → canal MSB (Stage View 2D, E8).
    #[serde(default)]
    pub attributes: Vec<FixtureAttributeInfo>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FixtureAttributeInfo {
    pub attribute: String,
    pub channel: u32,
}

/// Grupo de fixture (`<FixtureGroup>`): fixtures únicas na ordem dos heads.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GroupInfo {
    pub id: u32,
    pub name: String,
    pub fixtures: Vec<u32>,
    pub size: GroupSize,
    /// Posição de cada head na grade (X/Y); a grade do console usa as células.
    pub heads: Vec<GroupHeadInfo>,
    /// Master dimmer do grupo (runtime; 255 = sem master).
    pub master: u8,
    /// Geometria + RGB: aceita RGBMatrix animada (galeria de matrizes).
    #[serde(default)]
    pub matrix: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize, Serialize)]
pub struct GroupSize {
    pub x: u32,
    pub y: u32,
}

/// Head posicionado na grade do grupo.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize, Serialize)]
pub struct GroupHeadInfo {
    pub x: u32,
    pub y: u32,
    pub fixture: u32,
    pub head: u32,
}

/// Paleta do `.qxw` (`<Palette ID Type Name Value/>`), valores crus.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PaletteInfo {
    pub id: u32,
    #[serde(rename = "type")]
    pub palette_type: String,
    pub name: String,
    pub value: String,
}

/// Status real das saídas por universo (issue 18): Hz medidos no host.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct OutputStatusInfo {
    pub universe: u32,
    pub transmitting: bool,
    pub hz: f64,
}

/// Fixture de um EFX (`<Fixture>` do `<Function Type="EFX">`).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct EfxFixtureInfo {
    pub fixture: u32,
    pub head: u32,
    /// `pan_tilt` | `dimmer` | `rgb`.
    pub mode: String,
    pub direction: String,
    pub start_offset: i32,
}

/// Trajetória de um membro do EFX: pontos `(x, y)` no espaço do padrão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EfxTrailMember {
    pub fixture: u32,
    pub head: u32,
    pub points: Vec<(f64, f64)>,
}

/// Passo do cue list: a cena alvo e os tempos (0 = usa o comum/default).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ChaserStepInfo {
    pub scene: u32,
    pub name: String,
    pub fade_in: u32,
    pub hold: u32,
    pub fade_out: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum MatricksDirection {
    Forward,
    Backward,
}

/// Parâmetros do gerador Matricks (a UI envia; engine devolve o preview).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
pub struct MatricksInfo {
    pub blocks: u32,
    pub wings: u32,
    pub groups: u32,
    #[serde(default)]
    pub interleave: bool,
    pub phase: u32,
    pub direction: MatricksDirection,
    pub steps: u32,
}

/// Look base do gerador: um nome de look por categoria (`None` = fora).
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
pub struct CueLook {
    #[serde(default)]
    pub dimmer: Option<String>,
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default)]
    pub position: Option<String>,
    #[serde(default)]
    pub strobe: Option<String>,
}

/// Atalho de teclado do console (`<Shortcut Key Function/>`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConsoleShortcutInfo {
    pub key: String,
    pub function: u32,
}

/// Página de playback do console: slots numerados (0-based) vinculados a
/// funções. Slots ausentes ficam vazios na grade (issue 12). O nome é extensão
/// nossa do wizard de cenas (o fork ignora o bloco `<ConsolePage>` inteiro).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ConsolePageInfo {
    pub id: u32,
    pub name: String,
    pub cells: Vec<ConsoleCellInfo>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ConsoleCellInfo {
    pub slot: u32,
    pub function: u32,
}

/// Modo de um fader de playback do console.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ConsoleFaderMode {
    /// Master: só a intensidade (dimmer).
    Intensity,
    /// Temp: crossfade de todos os canais (mistura de cenas).
    Temp,
    /// Velocidade: escala fade/tempo da cena/matriz.
    Speed,
    /// Group Master: master de intensidade de um grupo (E1).
    Group,
    /// Speed Master global (E3): escala EFX/Chaser/RGBMatrix.
    #[serde(rename = "speed_master")]
    SpeedMaster,
    /// Size Master global (E3): escala a amplitude dos EFX.
    #[serde(rename = "size_master")]
    SizeMaster,
}

/// Efeito inline do programmer (E7).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProgrammerEffectInfo {
    pub kind: String,
    pub size: f64,
    pub speed: f64,
    pub phase: f64,
    pub direction: String,
}

/// Modo do Direct Store sobre o fader (E1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConsoleStoreMode {
    /// Mistura os valores do programmer na cena já vinculada.
    Merge,
    /// Limpa a cena vinculada e grava só os valores do programmer.
    Overwrite,
    /// Cria uma cena nova mesmo que o fader já tenha uma.
    CreateNew,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ConsoleFaderInfo {
    pub slot: u32,
    /// Função alvo (ausente em Group Master).
    pub function: Option<u32>,
    /// Grupo alvo (só no modo `group`).
    pub group: Option<u32>,
    pub mode: ConsoleFaderMode,
    pub value: u8,
}

/// Categoria de cena do wizard (`console.generate_scenes`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SceneWizardCategory {
    Dimmer,
    Color,
    Move,
    Strobe,
    Matrix,
}

/// Grupo no relatório do wizard: looks aplicáveis e avisos.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SceneWizardGroupInfo {
    pub id: u32,
    pub name: String,
    /// Quantas fixtures o grupo tem (inclui as sem def).
    pub fixtures: u32,
    pub looks: Vec<SceneWizardLookInfo>,
    /// Tem geometria (>1 posição) e RGB: aceita RGBMatrix animada.
    pub matrix: bool,
    /// Fixtures do grupo sem definição (não entram nos looks).
    pub without_def: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SceneWizardLookInfo {
    pub category: SceneWizardCategory,
    pub name: String,
}

/// Matriz já criada no show: grupo × script (galeria do SETUP).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MatrixInfo {
    pub id: u32,
    pub name: String,
    pub group: u32,
    pub script: String,
}

/// Página de atributos (feature group) da seleção do programmer.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AttributePageInfo {
    /// `Dimmer`, `Position`, `Color`, `Gobo`, `Beam`, `Focus`, `Control`, …
    pub group: String,
    pub attributes: Vec<AttributeInfo>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AttributeInfo {
    /// Identificador estável (`Pan`, `Dimmer`, `Red`, `Zoom`, …).
    pub attribute: String,
    pub label: String,
    /// `degrees` (Pan/Tilt) ou `percent`.
    pub unit: String,
    /// Máximo da unidade (graus: 360/540/270; %: 100).
    pub max: f64,
    pub values: Vec<AttributeValueInfo>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AttributeValueInfo {
    pub fixture: u32,
    pub head: u32,
    /// Graus ou % com 1 casa.
    pub value: f64,
}

/// Valor staged do programmer (canal relativo da fixture).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ProgrammerValue {
    pub fixture: u32,
    pub channel: u32,
    pub value: u8,
}

/// Valores semânticos de uma fixture selecionada (issue 30): o que o drawer
/// mostra por controle; `null` = a fixture não tem o canal ou não há valor.
/// Pan/Tilt em graus.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ProgrammerFixtureValues {
    pub fixture: u32,
    pub dimmer: Option<u8>,
    pub red: Option<u8>,
    pub green: Option<u8>,
    pub blue: Option<u8>,
    pub white: Option<u8>,
    pub pan: Option<u16>,
    pub tilt: Option<u16>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct UniversePatchInfo {
    pub universe: u32,
    pub name: String,
    pub plugin: Option<String>,
    pub output_ip: Option<String>,
    pub output_uni: Option<u16>,
    pub transmit_mode: Option<String>,
}

/// Catálogo de presets do QLC+ (`Preset` do canal).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FixturePresetInfo {
    pub name: String,
    pub group: String,
    pub colour: Option<String>,
}

/// Definição editável (SETUP › FIXTURES). `source` = arquivo de origem no
/// diretório de definições (sobrescrito ao salvar); ausente = novo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FixtureDefEdit {
    pub source: Option<String>,
    pub manufacturer: String,
    pub model: String,
    pub type_name: String,
    pub channels: Vec<FixtureChannelEdit>,
    pub modes: Vec<FixtureModeEdit>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FixtureChannelEdit {
    pub name: String,
    /// Nome do preset QLC+; vazio/`None` = canal custom.
    pub preset: Option<String>,
    pub default: Option<u8>,
    /// Só para custom: grupo, cor e byte de controle (0 = MSB, 1 = LSB).
    pub group: Option<String>,
    pub colour: Option<String>,
    pub byte: Option<u8>,
    /// `<Capability>` do canal (só faz sentido em custom; preservado quando o
    /// canal tem preset).
    pub capabilities: Vec<FixtureCapabilityEdit>,
    /// Campo interno do engine (preservado; não editável na UI).
    pub channel_type: Option<String>,
    /// `<ChannelModifier>` do canal (`Invert`/`Swap`/`Curve`; preserva outros).
    pub modifiers: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FixtureCapabilityEdit {
    pub name: String,
    pub preset: Option<String>,
    pub min: u8,
    pub max: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FixtureModeEdit {
    pub name: String,
    /// Nomes dos canais na ordem do modo (`Number` = índice).
    pub channels: Vec<String>,
    /// Heads: índices na lista de canais do modo.
    pub heads: Vec<Vec<u32>>,
    pub pan_max: Option<f32>,
    pub tilt_max: Option<f32>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FixtureDefInfo {
    pub manufacturer: String,
    pub model: String,
    pub modes: Vec<FixtureModeInfo>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FixtureModeInfo {
    pub name: String,
    pub channels: u32,
}

#[cfg(test)]
mod tests {
    use super::{Command, ConsoleFaderMode, ConsoleStoreMode};

    /// E1: Direct Store, UPDATE rápido e Group Master no wire.
    #[test]
    fn console_store_update_active_and_group_fader_round_trip() {
        assert_eq!(
            serde_json::from_str::<Command>(
                r#"{"cmd":"console.store_to_fader","fader_index":2,"mode":"create_new"}"#
            )
            .unwrap(),
            Command::ConsoleStoreToFader {
                page_id: None,
                fader_index: 2,
                mode: ConsoleStoreMode::CreateNew,
                name_hint: None,
            }
        );
        assert_eq!(
            serde_json::from_str::<Command>(
                r#"{"cmd":"console.store_to_fader","page_id":0,"fader_index":1,"mode":"merge","name_hint":"X"}"#
            )
            .unwrap(),
            Command::ConsoleStoreToFader {
                page_id: Some(0),
                fader_index: 1,
                mode: ConsoleStoreMode::Merge,
                name_hint: Some("X".into()),
            }
        );
        assert_eq!(
            serde_json::from_str::<Command>(r#"{"cmd":"programmer.update_active"}"#).unwrap(),
            Command::ProgrammerUpdateActive {
                target_function_id: None,
                merge: true,
            }
        );
        assert_eq!(
            serde_json::from_str::<Command>(
                r#"{"cmd":"console.set_fader","slot":0,"function":null,"mode":"group","group":3}"#
            )
            .unwrap(),
            Command::ConsoleSetFader {
                slot: 0,
                function: None,
                mode: ConsoleFaderMode::Group,
                group: Some(3),
            }
        );
    }

    #[test]
    fn save_project_path_is_optional_and_new_has_no_fields() {
        assert_eq!(
            serde_json::from_str::<Command>(r#"{"cmd":"engine.save_project"}"#).unwrap(),
            Command::EngineSaveProject { path: None }
        );
        assert_eq!(
            serde_json::from_str::<Command>(r#"{"cmd":"engine.save_project","path":"/tmp/a.qxw"}"#)
                .unwrap(),
            Command::EngineSaveProject {
                path: Some("/tmp/a.qxw".into())
            }
        );
        assert_eq!(
            serde_json::from_str::<Command>(r#"{"cmd":"engine.new_project"}"#).unwrap(),
            Command::EngineNewProject
        );
    }

    /// O `README.md` é a referência única do protocolo: um comando/evento novo
    /// sem documentação lá quebra este teste.
    #[test]
    fn readme_documents_every_command_and_event() {
        let source = include_str!("schema.rs");
        let readme = include_str!("../README.md");
        let names: Vec<String> = ["Command", "Event"]
            .iter()
            .flat_map(|name| renames(source, name))
            .collect();
        // Guarda contra o scan quebrar em silêncio (falso negativo).
        assert!(
            names.len() >= 90,
            "scan do schema encontrou só {}",
            names.len()
        );
        let missing: Vec<&String> = names
            .iter()
            .filter(|rename| !readme.contains(&format!("`{rename}`")))
            .collect();
        assert!(
            missing.is_empty(),
            "documentar em packages/protocol/README.md: {missing:?}"
        );
    }

    /// `#[serde(rename = "...")]` das variantes do enum (scan simples).
    fn renames(source: &str, enum_name: &str) -> Vec<String> {
        let start = source
            .find(&format!("pub enum {enum_name} {{"))
            .expect("enum no schema");
        let body = &source[start..];
        let end = body.find("\n}").unwrap_or(body.len());
        let body = &body[..end];
        let mut names = Vec::new();
        let mut rest = body;
        while let Some(index) = rest.find("rename = \"") {
            let tail = &rest[index + "rename = \"".len()..];
            let Some(quote) = tail.find('"') else {
                break;
            };
            names.push(tail[..quote].to_string());
            rest = &tail[quote..];
        }
        names
    }
}
