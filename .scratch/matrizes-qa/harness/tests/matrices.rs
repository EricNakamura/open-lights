//! Harness de diagnóstico (somente leitura do código do app) da tela de
//! matrizes. Prova o comportamento do engine com o corpus Legacy.qxw.
//! Rodar: cargo test --manifest-path .scratch/matrizes-qa/harness/Cargo.toml

use std::path::PathBuf;

use openlights_engine::doc::FixtureDefCache;
use openlights_engine::fixture_def::FixtureDef;
use openlights_engine::mastertimer::{MasterTimer, Mode};
use openlights_engine::rgbmatrix::{RgbMatrix, ScriptCache};
use openlights_engine::workspace::Workspace;

fn testdata() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../crates/engine/testdata")
}

fn legacy() -> String {
    std::fs::read_to_string(testdata().join("Legacy.qxw")).unwrap()
}

fn defs() -> FixtureDefCache {
    let def = FixtureDef::load(&std::fs::read_to_string(testdata().join("Generic-MiniLED.qxf")).unwrap())
        .unwrap();
    let mut cache = FixtureDefCache::new();
    cache.insert(("Generic".to_string(), "MiniLED".to_string()), def);
    cache
}

fn scripts() -> ScriptCache {
    ScriptCache::load_dirs(&[testdata()])
}

fn timer(extra_faders: &str) -> MasterTimer {
    let xml = legacy().replace(
        "<Engine>",
        &format!("<Engine>{extra_faders}"),
    );
    let workspace = Workspace::load(&xml).unwrap();
    let mut timer = MasterTimer::new(&workspace, &defs(), &scripts());
    timer.set_mode(Mode::Operate);
    timer
}

/// Elemento `<Function>` do workspace (o host recarrega daqui depois da edição).
fn element(xml: &str, id: u32) -> openlights_engine::xml::Element {
    let workspace = Workspace::load(xml).unwrap();
    workspace
        .engine
        .functions
        .iter()
        .find(|function| function.id() == id)
        .unwrap()
        .element
        .clone()
}

fn corpus_with(speed: &str, duration: &str, extra: &str) -> String {
    legacy()
        .replace(
            "<SpeedMultiplier>0.9</SpeedMultiplier>",
            &format!("<SpeedMultiplier>{speed}</SpeedMultiplier>"),
        )
        .replace(
            "<Speed FadeIn=\"550\" FadeOut=\"860\" Duration=\"818\"/>",
            &format!("<Speed FadeIn=\"550\" FadeOut=\"860\" Duration=\"{duration}\"/>"),
        )
        .replace("<ControlMode>Dimmer</ControlMode>", &format!("<ControlMode>Dimmer</ControlMode>{extra}"))
}

fn phase_after(mut timer: MasterTimer, id: u32, ticks: u32) -> (f64, f64) {
    timer.start_function(id);
    timer.tick(20);
    let start = timer.running_matrix(id).unwrap().phase();
    for _ in 0..ticks {
        timer.tick(20);
    }
    (start, timer.running_matrix(id).unwrap().phase())
}

fn delta(start: f64, end: f64) -> f64 {
    let mut value = end - start;
    if value < 0.0 {
        value += 1.0;
    }
    value
}

/// 1) `set_speed_multiplier` no runtime (o host faz edit + reload_matrix):
/// a fase dobra/triplica no tick seguinte.
#[test]
fn speed_multiplier_reaches_the_running_matrix() {
    let mut timer = timer("");
    timer.start_function(4);
    timer.tick(20);
    let before = timer.running_matrix(4).unwrap().phase();
    timer.tick(20);
    let base_delta = delta(before, timer.running_matrix(4).unwrap().phase());

    // Host: edit::rgbmatrix_set_speed_multiplier + reload_matrix.
    let edited = corpus_with("3", "818", "");
    timer.reload_matrix(&element(&edited, 4), &scripts());
    assert_eq!(timer.matrix_template(4).unwrap().speed_multiplier, 3.0);
    let before = timer.running_matrix(4).unwrap().phase();
    timer.tick(20);
    let new_delta = delta(before, timer.running_matrix(4).unwrap().phase());
    println!(
        "speed: base_delta={base_delta:.6} new_delta={new_delta:.6} ratio={:.2}",
        new_delta / base_delta
    );
    assert!(new_delta / base_delta > 3.2, "3× deveria triplicar a fase");
}

/// 2) Duração editada com a matriz RODANDO: só o template muda.
#[test]
fn duration_edit_does_not_reach_the_running_matrix() {
    let mut timer = timer("");
    timer.start_function(4);
    timer.tick(20);
    let edited = corpus_with("0.9", "100", "");
    timer.reload_matrix(&element(&edited, 4), &scripts());
    assert_eq!(timer.matrix_template(4).unwrap().duration, 100);
    // Template novo, runtime ainda com 818: a fase anda como antes.
    let before = timer.running_matrix(4).unwrap().phase();
    timer.tick(20);
    let running_delta = delta(before, timer.running_matrix(4).unwrap().phase());
    println!("duração: template=100ms runtime=818ms delta={running_delta:.6}");
    // 20/818 * 0.9 = 0.022004...
    assert!((running_delta - 0.022004889975550123).abs() < 1e-9);
    // E a duração do runtime segue 818.
    // (campo público)
    assert_eq!(timer.running_matrix(4).unwrap().duration, 818);
}

/// 3) Tempo/Batidas/BPM na matriz rodando: só o template muda.
#[test]
fn tempo_and_beats_edit_do_not_reach_the_running_matrix() {
    let mut timer = timer("");
    timer.start_function(4);
    timer.tick(20);
    let edited = corpus_with("0.9", "4000", "<Tempo>Beats</Tempo>");
    timer.reload_matrix(&element(&edited, 4), &scripts());
    timer.set_bpm(240);
    assert_eq!(timer.matrix_template(4).unwrap().tempo, openlights_engine::chaser::Tempo::Beats);
    assert_eq!(timer.running_matrix(4).unwrap().tempo, openlights_engine::chaser::Tempo::Time);
    let before = timer.running_matrix(4).unwrap().phase();
    timer.tick(20);
    let running_delta = delta(before, timer.running_matrix(4).unwrap().phase());
    println!("tempo: runtime delta={running_delta:.6} (ainda 818ms/Time)");
    assert!((running_delta - 0.022004889975550123).abs() < 1e-9);
}

/// 4) Modo/ordem/blend/direção/cor/propriedade editados com a matriz rodando.
#[test]
fn performance_options_do_not_reach_the_running_matrix() {
    let mut timer = timer("");
    timer.start_function(4);
    timer.tick(20);
    let edited = corpus_with("0.9", "818", "")
        .replace("<RunOrder>Loop</RunOrder>", "<RunOrder>PingPong</RunOrder>")
        .replace("<Color Index=\"0\">4294967295</Color>", "<Color Index=\"0\">4294967295</Color><Color Index=\"1\">4294901760</Color>")
        .replace("<Direction>Forward</Direction>", "<Direction>Backward</Direction>")
        .replace("<Property Name=\"resolution\" Value=\"12\"/>", "<Property Name=\"resolution\" Value=\"24\"/>");
    timer.reload_matrix(&element(&edited, 4), &scripts());

    let running: &RgbMatrix = timer.running_matrix(4).unwrap();
    println!(
        "runtime: run_order={:?} backward={} color1={:?} resolution={:?}",
        running.run_order,
        running.backward,
        running.color_argb(1),
        running.properties()
    );
    assert_eq!(running.run_order, openlights_engine::rgbmatrix::RunOrder::Loop);
    assert!(!running.backward);
    assert_eq!(running.color_argb(1), None);
    assert!(running.properties().iter().any(|(name, value)| name == "resolution" && value == "12"));
    // Template (o que a UI mostra) reflete a edição.
    let template = timer.matrix_template(4).unwrap();
    assert_eq!(template.run_order, openlights_engine::rgbmatrix::RunOrder::PingPong);
    assert!(template.properties().iter().any(|(name, value)| name == "resolution" && value == "24"));
}

/// 5) Speed Master: 128 ≈ 1×, 255 = 4×, 0 congela a fase.
#[test]
fn speed_master_freezes_and_scales_a_running_matrix() {
    let faders = "<ConsoleFaders><Fader Slot=\"0\" Mode=\"speed_master\"/></ConsoleFaders>";
    let mut timer = timer(faders);
    timer.start_function(4);
    timer.tick(20);
    // Fader nasce em 128 (~1×) no load.
    let before = timer.running_matrix(4).unwrap().phase();
    timer.tick(20);
    let one = delta(before, timer.running_matrix(4).unwrap().phase());
    // 255 → 4×
    assert!(timer.console_fader_value(0, 255));
    timer.tick(20); // o master é lido depois das funções no tick (1 tick de atraso)
    let before = timer.running_matrix(4).unwrap().phase();
    timer.tick(20);
    let four = delta(before, timer.running_matrix(4).unwrap().phase());
    println!("speed master: 1x={one:.6} 4x={four:.6} ratio={:.2}", four / one);
    assert!(four / one > 3.5);
    // 0 → congelado, e o estado running continua (rodando mudo).
    assert!(timer.console_fader_value(0, 0));
    timer.tick(20);
    let frozen = timer.running_matrix(4).unwrap().phase();
    for _ in 0..5 {
        timer.tick(20);
    }
    println!("speed master 0: phase {} -> {}", frozen, timer.running_matrix(4).unwrap().phase());
    assert_eq!(frozen, timer.running_matrix(4).unwrap().phase());
    assert!(timer.is_running(4), "pausada pelo master continua 'running'");
    assert!(timer.running_matrix(4).unwrap().paused);
}

/// 6) A velocidade da UI (template) e o master global se multiplicam: a UI
/// mostra 0.9× e o efetivo é 0.9 × master.
#[test]
fn displayed_speed_is_multiplied_by_the_speed_master() {
    let faders = "<ConsoleFaders><Fader Slot=\"0\" Mode=\"speed_master\"/></ConsoleFaders>";
    let mut timer = timer(faders);
    timer.start_function(4);
    timer.tick(20);
    let before = timer.running_matrix(4).unwrap().phase();
    timer.tick(20);
    let nominal = delta(before, timer.running_matrix(4).unwrap().phase());
    let template_speed = timer.matrix_template(4).unwrap().speed_multiplier;
    println!(
        "ui mostra speed_multiplier={template_speed}, runtime.speed_multiplier={}",
        timer.running_matrix(4).unwrap().speed_multiplier
    );
    // Mesmo com o master em ~1×, o estado devolvido à UI é o do template.
    let state = timer.running_matrix(4).unwrap().speed_multiplier;
    assert!((state - 0.9).abs() < 0.02);
    // 0% (freeze) com a UI mostrando 0.9×: o operador não vê que está pausado.
    assert!(timer.console_fader_value(0, 0));
    timer.tick(20);
    timer.tick(20); // o master é lido no fim do tick anterior
    assert!(timer.running_matrix(4).unwrap().paused);
    assert_eq!(template_speed, 0.9);
}

/// 7) Fader modo Velocidade (por função) numa matriz: escala a duração, mas a
/// base capturada no load cospe por cima de uma Duração editada depois.
#[test]
fn per_function_speed_fader_clobbers_a_later_duration_edit() {
    let faders = "<ConsoleFaders><Fader Slot=\"1\" Mode=\"speed\" Function=\"4\"/></ConsoleFaders>";
    let mut timer = timer(faders);
    timer.start_function(4);
    timer.tick(20);
    // 128 = 1× (base 818).
    assert_eq!(timer.matrix_template(4).unwrap().duration, 818);
    // Sobe a 192 (~2×): template e runtime a ~1636 ms.
    assert!(timer.console_fader_value(1, 192));
    timer.tick(20);
    let doubled = timer.matrix_template(4).unwrap().duration;
    println!("speed fader 192: duration template={doubled} runtime={}", timer.running_matrix(4).unwrap().duration);
    assert!(doubled > 1500);
    // Operador edita a Duração na galeria (818 → 400) com a matriz rodando.
    let edited = corpus_with("0.9", "400", "");
    timer.reload_matrix(&element(&edited, 4), &scripts());
    assert_eq!(timer.matrix_template(4).unwrap().duration, 400);
    // Próximo movimento do fader de velocidade (mesmo valor 192) volta a base velha.
    assert!(timer.console_fader_value(1, 193));
    timer.tick(20);
    let after = timer.matrix_template(4).unwrap().duration;
    println!("após editar duração p/ 400 e mexer o fader: duration={after}");
    assert!(after > 1500, "fader reaplicou a base antiga (818×2) por cima da edição");
}

/// 8) SingleShot: o engine para sozinho, mas nenhum evento de estado sai do
/// tick. `running_ids` prova o engine; o protocolo não emite `function.state`.
#[test]
fn single_shot_stops_without_an_event() {
    let mut timer = timer("");
    timer.start_function(15); // White Pulse, SingleShot 465 ms, 16 passos
    timer.tick(20);
    assert!(timer.is_running(15));
    for _ in 0..400 {
        timer.tick(20);
    }
    println!("SingleShot 400 ticks: is_running={}", timer.is_running(15));
    assert!(!timer.is_running(15));
}

/// 9) `reload_matrix` não reinicia a fase do runtime (o receio do briefing).
#[test]
fn reload_matrix_keeps_the_running_phase() {
    let mut timer = timer("");
    timer.start_function(4);
    for _ in 0..10 {
        timer.tick(20);
    }
    let phase = timer.running_matrix(4).unwrap().phase();
    timer.reload_matrix(&element(&corpus_with("1.5", "818", ""), 4), &scripts());
    timer.tick(20);
    let next = timer.running_matrix(4).unwrap().phase();
    println!("reload: phase {phase:.6} -> {next:.6}");
    assert!(next > phase, "a fase deve continuar, não reiniciar");
}

/// 10) Propriedade nova (que o script ainda não tem) no template: preview
/// aceita, runtime não.
#[test]
fn properties_only_reach_the_template() {
    let mut timer = timer("");
    timer.start_function(4);
    timer.tick(20);
    let edited = corpus_with("0.9", "818", "")
        .replace("<Property Name=\"resolution\" Value=\"12\"/>", "<Property Name=\"resolution\" Value=\"12\"/><Property Name=\"orientation\" Value=\"Vertical\"/>");
    timer.reload_matrix(&element(&edited, 4), &scripts());
    assert!(timer
        .matrix_template(4)
        .unwrap()
        .properties()
        .iter()
        .any(|(name, value)| name == "orientation" && value == "Vertical"));
    assert!(timer
        .running_matrix(4)
        .unwrap()
        .properties()
        .iter()
        .any(|(name, value)| name == "orientation" && value == "Horizontal"), "runtime fica na propriedade antiga");
}

/// 11) Matriz criada em Batidas: o BPM muda ao vivo (a duração efetiva é
/// recalculada por tick); BPM 0 cai em 120.
#[test]
fn bpm_changes_a_running_beats_matrix_live() {
    let xml = corpus_with("0.9", "2500", "<Tempo>Beats</Tempo>");
    let workspace = Workspace::load(&xml).unwrap();
    let mut timer = MasterTimer::new(&workspace, &defs(), &scripts());
    timer.set_mode(Mode::Operate);
    timer.set_bpm(120);
    timer.start_function(4);
    timer.tick(20);
    let before = timer.running_matrix(4).unwrap().phase();
    timer.tick(20);
    let slow = delta(before, timer.running_matrix(4).unwrap().phase());
    timer.set_bpm(240);
    let before = timer.running_matrix(4).unwrap().phase();
    timer.tick(20);
    let fast = delta(before, timer.running_matrix(4).unwrap().phase());
    println!("bpm: 120={slow:.6} 240={fast:.6} ratio={:.2}", fast / slow);
    assert!(fast / slow > 1.9);
    timer.set_bpm(0);
    let before = timer.running_matrix(4).unwrap().phase();
    timer.tick(20);
    let zero = delta(before, timer.running_matrix(4).unwrap().phase());
    println!("bpm 0={zero:.6} (esperado ~120)");
    assert!((zero - slow).abs() < 1e-9);
}

/// 12) Cores 2–4: o motor só interpola 0 → 1. Com 0=branco e 1=vermelho,
/// o canal R fica 255 no ciclo inteiro; 2=verde/3=azul nunca entram.
#[test]
fn colors_2_to_4_have_no_effect_on_the_output() {
    let xml = corpus_with("0.9", "100", "")
        .replace(
            "<Color Index=\"0\">4294967295</Color>",
            "<Color Index=\"0\">4294967295</Color><Color Index=\"1\">4294901760</Color><Color Index=\"2\">4278255360</Color><Color Index=\"3\">4278190335</Color>",
        )
        .replace("<ControlMode>Dimmer</ControlMode>", "<ControlMode>Rgb</ControlMode>")
        .replace("BlendMode=\"Subtractive\"", "BlendMode=\"Normal\"");
    let workspace = Workspace::load(&xml).unwrap();
    let mut timer = MasterTimer::new(&workspace, &defs(), &scripts());
    timer.set_mode(Mode::Operate);
    timer.start_function(4);
    let mut reds = Vec::new();
    let mut greens = Vec::new();
    for _ in 0..200 {
        timer.tick(20);
        reds.push(timer.doc.universes()[0].pre_gm_value(2));
        greens.push(timer.doc.universes()[0].pre_gm_value(3));
    }
    println!("rgb: red min={} green min={} max={}", reds.iter().min().unwrap(), greens.iter().min().unwrap(), greens.iter().max().unwrap());
    // Branco→vermelho: R >= G no ciclo inteiro. Um pixel verde (cor 2) teria
    // R=0 e G>0 — nunca ocorre.
    assert!(
        reds.iter().zip(greens.iter()).all(|(red, green)| red >= green),
        "cor 2/3 não pode aparecer na saída"
    );
    assert!(greens.iter().any(|green| *green > 0), "a interpolação 0→1 acontece");
}
