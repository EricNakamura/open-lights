//! EFX — efeito de movimento (porte de `efx.{h,cpp}` + `efxfixture.{h,cpp}`).
//!
//! O padrão é calculado em coordenadas 0–255 (`Width`/`Height` escalam ±127 em
//! torno do `Offset`), com rotação e `StartOffset`; cada fixture do EFX caminha
//! o laço (`Speed Duration`) segundo a propagação (Parallel/Serial/Asymmetric)
//! e escreve Pan/Tilt, Dimmer ou RGB a cada tick.
//!
//! Fora do v1: `IsRelative` é aplicado como soma ao valor corrente (o flag
//! `Relative` do fader do fork não existe no nosso `GenericFader`), e o fade-in
//! do padrão usa o `FadeIn` do `<Speed>` (sem override de velocidade).

use crate::channel_preset::{Colour, Group};
use crate::chaser::{Direction, RunOrder, Tempo};
use crate::doc::Doc;
use crate::fadechannel;
use crate::genericfader::FaderPriority;
use crate::universe::UNIVERSE_SIZE;
use crate::xml::Element;

const PI: f64 = std::f64::consts::PI;
const TWO_PI: f64 = PI * 2.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EfxAlgorithm {
    Circle,
    Eight,
    Line,
    Line2,
    Diamond,
    Square,
    SquareChoppy,
    SquareTrue,
    Leaf,
    Lissajous,
}

impl EfxAlgorithm {
    pub fn from_name(value: &str) -> Self {
        match value {
            "Eight" => Self::Eight,
            "Line" => Self::Line,
            "Line2" => Self::Line2,
            "Diamond" => Self::Diamond,
            "Square" => Self::Square,
            "SquareChoppy" => Self::SquareChoppy,
            "SquareTrue" => Self::SquareTrue,
            "Leaf" => Self::Leaf,
            "Lissajous" => Self::Lissajous,
            _ => Self::Circle,
        }
    }

    pub fn as_name(self) -> &'static str {
        match self {
            Self::Circle => "Circle",
            Self::Eight => "Eight",
            Self::Line => "Line",
            Self::Line2 => "Line2",
            Self::Diamond => "Diamond",
            Self::Square => "Square",
            Self::SquareChoppy => "SquareChoppy",
            Self::SquareTrue => "SquareTrue",
            Self::Leaf => "Leaf",
            Self::Lissajous => "Lissajous",
        }
    }

    pub const ALL: [EfxAlgorithm; 10] = [
        Self::Circle,
        Self::Eight,
        Self::Line,
        Self::Line2,
        Self::Diamond,
        Self::Square,
        Self::SquareChoppy,
        Self::SquareTrue,
        Self::Leaf,
        Self::Lissajous,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Propagation {
    Parallel,
    Serial,
    Asymmetric,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EfxMode {
    PanTilt,
    Dimmer,
    Rgb,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EfxFixture {
    pub fixture: u32,
    pub head: u32,
    pub mode: EfxMode,
    pub direction: Direction,
    pub start_offset: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Efx {
    pub id: u32,
    pub name: String,
    pub fade_in: u32,
    pub fade_out: u32,
    /// `Speed Duration` — duração de um laço do padrão (ms no `Time`; milésimos
    /// de batida no `Beats`).
    pub duration: u32,
    pub tempo: Tempo,
    pub direction: Direction,
    pub run_order: RunOrder,
    pub algorithm: EfxAlgorithm,
    pub width: f64,
    pub height: f64,
    pub rotation: i32,
    pub start_offset: i32,
    pub is_relative: bool,
    pub x_offset: f64,
    pub y_offset: f64,
    pub x_frequency: f64,
    pub y_frequency: f64,
    pub x_phase: f64,
    pub y_phase: f64,
    pub propagation: Propagation,
    pub fixtures: Vec<EfxFixture>,
}

impl Efx {
    pub fn from_element(element: &Element) -> Option<Self> {
        let id = element.attr("ID")?.parse().ok()?;
        let speed = element.child("Speed");
        let speed_attr = |name: &str| {
            speed
                .and_then(|speed| speed.attr(name))
                .and_then(|value| value.parse::<u32>().ok())
                .unwrap_or(0)
        };
        let text = |name: &str| {
            element
                .child(name)
                .map(|child| child.text().trim().to_string())
        };
        let number = |name: &str, default: f64| {
            text(name)
                .and_then(|value| value.parse::<f64>().ok())
                .unwrap_or(default)
        };
        let axis = |name: &str| {
            element
                .children_named("Axis")
                .find(|axis| axis.attr("Name") == Some(name))
                .cloned()
        };
        let axis_value = |name: &str, child: &str, default: f64| {
            axis(name)
                .and_then(|axis| {
                    axis.child(child)
                        .map(|child| child.text().trim().to_string())
                })
                .and_then(|value| value.parse::<f64>().ok())
                .unwrap_or(default)
        };

        let mut fixtures = Vec::new();
        for fixture in element.children_named("Fixture") {
            let child = |name: &str| {
                fixture
                    .child(name)
                    .map(|child| child.text().trim().to_string())
                    .or_else(|| fixture.attr(name).map(str::to_string))
            };
            let Some(fixture_id) = child("ID").and_then(|value| value.parse().ok()) else {
                continue;
            };
            let mode = match child("Mode").as_deref() {
                Some("1") => EfxMode::Dimmer,
                Some("2") => EfxMode::Rgb,
                Some("Dimmer") => EfxMode::Dimmer,
                Some("RGB") => EfxMode::Rgb,
                _ => EfxMode::PanTilt,
            };
            fixtures.push(EfxFixture {
                fixture: fixture_id,
                head: child("Head")
                    .and_then(|value| value.parse().ok())
                    .unwrap_or(0),
                mode,
                direction: match child("Direction").as_deref() {
                    Some("Backward") => Direction::Backward,
                    _ => Direction::Forward,
                },
                start_offset: child("StartOffset")
                    .and_then(|value| value.parse().ok())
                    .unwrap_or(0),
            });
        }

        Some(Self {
            id,
            name: element.attr("Name").unwrap_or_default().to_string(),
            fade_in: speed_attr("FadeIn"),
            fade_out: speed_attr("FadeOut"),
            duration: speed_attr("Duration"),
            tempo: match text("Tempo").as_deref() {
                Some("Beats") => Tempo::Beats,
                _ => Tempo::Time,
            },
            direction: match text("Direction").as_deref() {
                Some("Backward") => Direction::Backward,
                _ => Direction::Forward,
            },
            run_order: match text("RunOrder").as_deref() {
                Some("PingPong") => RunOrder::PingPong,
                Some("SingleShot") => RunOrder::SingleShot,
                Some("Random") => RunOrder::Random,
                _ => RunOrder::Loop,
            },
            algorithm: EfxAlgorithm::from_name(&text("Algorithm").unwrap_or_default()),
            width: number("Width", 127.0),
            height: number("Height", 127.0),
            rotation: number("Rotation", 0.0) as i32,
            start_offset: number("StartOffset", 0.0) as i32,
            is_relative: text("IsRelative").as_deref() == Some("1"),
            x_offset: axis_value("X", "Offset", 127.0),
            y_offset: axis_value("Y", "Offset", 127.0),
            x_frequency: axis_value("X", "Frequency", 2.0),
            y_frequency: axis_value("Y", "Frequency", 3.0),
            x_phase: axis_value("X", "Phase", PI / 2.0),
            y_phase: axis_value("Y", "Phase", 0.0),
            propagation: match text("PropagationMode").as_deref() {
                Some("Serial") => Propagation::Serial,
                Some("Asymmetric") => Propagation::Asymmetric,
                _ => Propagation::Parallel,
            },
            fixtures,
        })
    }

    /// `EFX::convertOffset`: graus → radianos.
    fn convert_offset(offset: i32) -> f64 {
        PI / 180.0 * f64::from(offset % 360)
    }

    /// `EFX::calculateDirection`: inverte o iterador quando a fixture anda ao
    /// contrário do EFX (`Line` desloca meia volta em vez de espelhar).
    fn calculate_direction(&self, direction: Direction, iterator: f64) -> f64 {
        if direction == self.direction {
            return iterator;
        }
        match self.algorithm {
            EfxAlgorithm::Line => {
                if iterator > PI {
                    iterator - PI
                } else {
                    iterator + PI
                }
            }
            _ => TWO_PI - iterator,
        }
    }

    /// `EFX::calculatePoint` (forma completa): direção + `StartOffset` do EFX e
    /// da fixture, já dentro de 0–2π.
    pub fn point(&self, direction: Direction, start_offset: i32, iterator: f64) -> (f64, f64) {
        let mut iterator = self.calculate_direction(direction, iterator);
        iterator += Self::convert_offset(start_offset + self.start_offset);
        if iterator >= TWO_PI {
            iterator -= TWO_PI;
        }
        self.point_at(iterator)
    }

    /// `EFX::calculatePoint` (padrão, com rotação/escala) — `fade_scale` é o
    /// crescimento do padrão no fade-in (1.0 = completo).
    pub fn point_at(&self, iterator: f64) -> (f64, f64) {
        let (mut x, mut y) = match self.algorithm {
            EfxAlgorithm::Circle => (f64::cos(iterator + PI / 2.0), f64::cos(iterator)),
            EfxAlgorithm::Eight => (f64::cos(iterator * 2.0 + PI / 2.0), f64::cos(iterator)),
            EfxAlgorithm::Line => (f64::cos(iterator), f64::cos(iterator)),
            EfxAlgorithm::Line2 => {
                let value = iterator / PI - 1.0;
                (value, value)
            }
            EfxAlgorithm::Diamond => (
                f64::cos(iterator - PI / 2.0).powi(3),
                f64::cos(iterator).powi(3),
            ),
            EfxAlgorithm::Square => {
                if iterator < PI / 2.0 {
                    ((iterator * 2.0 / PI) * 2.0 - 1.0, 1.0)
                } else if iterator < PI {
                    (1.0, (1.0 - (iterator - PI / 2.0) * 2.0 / PI) * 2.0 - 1.0)
                } else if iterator < PI * 3.0 / 2.0 {
                    ((1.0 - (iterator - PI) * 2.0 / PI) * 2.0 - 1.0, -1.0)
                } else {
                    (-1.0, ((iterator - PI * 3.0 / 2.0) * 2.0 / PI) * 2.0 - 1.0)
                }
            }
            EfxAlgorithm::SquareChoppy => (f64::cos(iterator).round(), f64::sin(iterator).round()),
            EfxAlgorithm::SquareTrue => {
                if iterator < PI / 2.0 {
                    (1.0, 1.0)
                } else if iterator < PI {
                    (1.0, -1.0)
                } else if iterator < PI * 3.0 / 2.0 {
                    (-1.0, -1.0)
                } else {
                    (-1.0, 1.0)
                }
            }
            EfxAlgorithm::Leaf => (f64::cos(iterator + PI / 2.0).powi(5), f64::cos(iterator)),
            EfxAlgorithm::Lissajous => (
                self.lissajous(iterator, self.x_frequency, self.x_phase),
                self.lissajous(iterator, self.y_frequency, self.y_phase),
            ),
        };
        // `EFX::rotateAndScale`.
        let (cos_r, sin_r) = self.rotation_cos_sin();
        let xx = x;
        let yy = y;
        x = self.x_offset + xx * cos_r * self.width + yy * sin_r * self.height;
        y = self.y_offset + -xx * sin_r * self.width + yy * cos_r * self.height;
        (x, y)
    }

    /// Ramo da Lissajous: frequência > 0 vira cosseno; 0 vira dente-de-serra
    /// (porte literal da expressão do fork).
    fn lissajous(&self, iterator: f64, frequency: f64, phase: f64) -> f64 {
        if frequency > 0.0 {
            return f64::cos(frequency * iterator - phase);
        }
        let mut iterator0 = (iterator + phase) / PI;
        let fff = iterator0 as i32;
        iterator0 -= f64::from(fff - fff % 2);
        let forward = 1.0 - iterator0.floor();
        let backward = 1.0 - forward;
        iterator0 -= iterator0.floor();
        (forward * iterator0 + backward * (1.0 - iterator0)) * 2.0 - 1.0
    }

    fn rotation_cos_sin(&self) -> (f64, f64) {
        let radians = PI / 180.0 * f64::from(self.rotation);
        (radians.cos(), radians.sin())
    }

    /// Duração efetiva de um laço. No `Beats` a `duration` é em milésimos de
    /// batida e vira ms com `60000/BPM` (BPM 0 cai em 120, como o busk).
    pub fn effective_duration(&self, beat_ms: u32) -> u32 {
        if self.tempo == Tempo::Beats {
            let beat_ms = if beat_ms == 0 { 500 } else { beat_ms };
            ((u64::from(self.duration) * u64::from(beat_ms)) / 1000) as u32
        } else {
            self.duration
        }
    }

    /// Escala do padrão no fade-in (`rotateAndScale` do fork): 0→1 no `FadeIn`.
    fn fade_scale(&self, elapsed: u32) -> f64 {
        if self.fade_in > 0 && elapsed <= self.fade_in {
            f64::from(elapsed) / f64::from(self.fade_in)
        } else {
            1.0
        }
    }
}

/// Estado de execução de uma fixture do EFX (`EFXFixture`).
#[derive(Debug, Clone)]
struct FixtureRun {
    spec: EfxFixture,
    serial: u32,
    elapsed: u32,
    runtime_direction: Direction,
    started: bool,
    done: bool,
}

/// O EFX rodando: um `FixtureRun` por fixture + os faders por universo.
#[derive(Debug, Clone)]
pub struct EfxRun {
    efx: Efx,
    fixtures: Vec<FixtureRun>,
    faders: Vec<(usize, u64)>,
    /// Tempo total desde o start (para o fade-in do padrão).
    elapsed: u32,
    intensity: f64,
    /// Speed Master (E3): 1.0 = nominal, 0 = congelado.
    speed_multiplier: f64,
    /// Size Master (E3): 1.0 = amplitude cheia, 0 = centro.
    size_multiplier: f64,
}

impl EfxRun {
    pub fn new(efx: Efx) -> Self {
        let fixtures = efx
            .fixtures
            .iter()
            .enumerate()
            .map(|(index, spec)| FixtureRun {
                spec: spec.clone(),
                serial: index as u32,
                elapsed: 0,
                runtime_direction: spec.direction,
                started: false,
                done: false,
            })
            .collect();
        Self {
            efx,
            fixtures,
            faders: Vec::new(),
            elapsed: 0,
            intensity: 1.0,
            speed_multiplier: 1.0,
            size_multiplier: 1.0,
        }
    }

    /// Speed Master (E3): escala o avanço do padrão (0 = freeze).
    pub fn set_speed_multiplier(&mut self, multiplier: f64) {
        self.speed_multiplier = multiplier.max(0.0);
    }

    /// Size Master (E3): escala a amplitude em torno do centro.
    pub fn set_size_multiplier(&mut self, multiplier: f64) {
        self.size_multiplier = multiplier.clamp(0.0, 1.0);
    }

    pub fn id(&self) -> u32 {
        self.efx.id
    }

    pub fn efx(&self) -> &Efx {
        &self.efx
    }

    /// `EFXFixture::timeOffset`: Serial/Asymmetric distribuem o laço entre as
    /// fixtures (`duration / (n + 1) * serial`).
    fn time_offset(&self, duration: u32, run: &FixtureRun) -> u32 {
        match self.efx.propagation {
            Propagation::Serial | Propagation::Asymmetric => {
                duration / (self.fixtures.len() as u32 + 1) * run.serial
            }
            Propagation::Parallel => 0,
        }
    }

    /// `EFX::write`: um passo por fixture por tick. `false` = SingleShot acabou
    /// (todas as fixtures concluídas) e a função para.
    pub fn write(&mut self, doc: &mut Doc, beat_ms: u32, tick_ms: u32) -> bool {
        // `Beats`: a duração do laço segue o BPM (contas contínuas, sem salto).
        let duration = self.efx.effective_duration(beat_ms);
        if duration == 0 {
            return true;
        }
        if self.efx.fixtures.is_empty() {
            return true;
        }
        // Speed Master: 0 congela a fase (não avança o tempo).
        let tick_ms = if self.speed_multiplier <= 0.0 {
            0
        } else {
            (f64::from(tick_ms) * self.speed_multiplier).round() as u32
        };
        self.elapsed = self.elapsed.saturating_add(tick_ms);
        let fade_scale = self.efx.fade_scale(self.elapsed);
        let mut values: Vec<(u32, u32, u8)> = Vec::new();
        let mut done = 0;
        for index in 0..self.fixtures.len() {
            if self.fixtures[index].done {
                done += 1;
                continue;
            }
            // `EFXFixture::nextStep`.
            self.fixtures[index].elapsed = self.fixtures[index].elapsed.saturating_add(tick_ms);
            if self.fixtures[index].elapsed > duration {
                match self.efx.run_order {
                    RunOrder::PingPong => {
                        self.fixtures[index].runtime_direction =
                            match self.fixtures[index].runtime_direction {
                                Direction::Forward => Direction::Backward,
                                Direction::Backward => Direction::Forward,
                            };
                    }
                    RunOrder::SingleShot => {
                        self.fixtures[index].done = true;
                        self.fixtures[index].started = false;
                        done += 1;
                        continue;
                    }
                    _ => {}
                }
                self.fixtures[index].elapsed = 0;
            }
            let time_offset = self.time_offset(duration, &self.fixtures[index]);
            if self.efx.propagation == Propagation::Serial
                && self.fixtures[index].elapsed < time_offset
                && !self.fixtures[index].started
            {
                continue; // esperando a vez na propagação serial
            }
            self.fixtures[index].started = true;
            let position = (self.fixtures[index].elapsed + time_offset) % duration;
            let angle = f64::from(position) / f64::from(duration) * TWO_PI;
            let (x, y) = self.efx.point(
                self.fixtures[index].runtime_direction,
                self.fixtures[index].spec.start_offset,
                angle,
            );
            let (x, y) = (x * fade_scale, y * fade_scale);
            self.collect_values(doc, index, x, y, &mut values);
        }
        self.write_values(doc, &values);
        done < self.fixtures.len()
    }

    /// `EFXFixture::nextStep` nos três modos, em DMX cru (0–255 + fração).
    fn collect_values(
        &self,
        doc: &Doc,
        index: usize,
        x: f64,
        y: f64,
        out: &mut Vec<(u32, u32, u8)>,
    ) {
        let run = &self.fixtures[index];
        let Some(fixture) = doc.fixture(run.spec.fixture) else {
            return;
        };
        let head = run.spec.head as usize;
        // Size Master: Pan/Tilt encolhem em torno do centro (127,5); Dimmer e
        // RGB encolhem para 0 (sem movimento).
        let size = self.size_multiplier;
        match run.spec.mode {
            EfxMode::PanTilt => {
                let center = 127.5;
                let pan = (center + (x - center) * size).max(0.0);
                let tilt = (center + (y - center) * size).max(0.0);
                push_dmx(out, fixture, head, Group::Pan, pan, self.relative());
                push_dmx(out, fixture, head, Group::Tilt, tilt, self.relative());
            }
            EfxMode::Dimmer => {
                let dimmer = (y * size).max(0.0);
                push_dmx(
                    out,
                    fixture,
                    head,
                    Group::Intensity,
                    dimmer,
                    self.relative(),
                );
            }
            EfxMode::Rgb => {
                let (red, green, blue) = rgb_gradient(x * size, y * size);
                for (colour, value) in [
                    (Colour::Red, red),
                    (Colour::Green, green),
                    (Colour::Blue, blue),
                ] {
                    if let Some(channel) =
                        fixture.head_channel_number(head, Group::Intensity, Some(colour))
                    {
                        out.push((fixture.id, channel, value));
                    }
                }
            }
        }
    }

    fn relative(&self) -> bool {
        self.efx.is_relative
    }

    /// Escreve os valores no fader `Auto` de cada universo (como a matriz);
    /// `UpdateFaderValues` do fork: alvo imediato (fade 0).
    fn write_values(&mut self, doc: &mut Doc, values: &[(u32, u32, u8)]) {
        for &(fixture_id, channel, value) in values {
            let Some(fixture) = doc.fixture(fixture_id) else {
                continue;
            };
            let universe_index = fixture.universe as usize;
            let address = (fixture.address + channel) as usize % UNIVERSE_SIZE;
            let flags = fixture.channel_flags(channel);
            let (fixture_universe, fixture_address) = (fixture.universe, fixture.address);
            let fader_id = match self
                .faders
                .iter()
                .find(|(universe, _)| *universe == universe_index)
            {
                Some((_, id)) => *id,
                None => {
                    let id = doc.universes_mut()[universe_index].request_fader(FaderPriority::Auto);
                    self.faders.push((universe_index, id));
                    id
                }
            };
            let current = doc.universes_mut()[universe_index].pre_gm_value(address) as u32;
            let value = if self.efx.is_relative {
                (current as u8).saturating_add(value)
            } else {
                value
            };
            let intensity = self.intensity;
            let id = self.efx.id;
            let Some(fader) = doc.universes_mut()[universe_index].fader_mut(fader_id) else {
                continue;
            };
            fader.set_intensity(intensity);
            fader.set_parent_function_id(id);
            let fade = fader.channel_or_create(
                fixture_id,
                channel,
                fixture_address,
                fixture_universe,
                flags,
                current,
            );
            let start = fade.current();
            fade.set_start(start, 0);
            fade.set_target(u32::from(value), 0);
            fade.set_elapsed(0);
            fade.set_ready(false);
            fade.set_fade_time(0);
            let _ = fadechannel::CAN_FADE; // (flags já carregam o fade do canal)
        }
    }

    pub fn set_intensity(&mut self, doc: &mut Doc, intensity: f64) {
        self.intensity = intensity;
        for &(universe_index, fader_id) in &self.faders {
            if let Some(fader) = doc.universes_mut()[universe_index].fader_mut(fader_id) {
                fader.set_intensity(intensity);
            }
        }
    }

    /// `EFX::postRun`: os faders vão a zero no fade-out do `<Speed>`.
    pub fn post_run(&mut self, doc: &mut Doc) {
        let fade_out = if self.efx.fade_out == 0 {
            20
        } else {
            self.efx.fade_out
        };
        for &(universe_index, fader_id) in &self.faders {
            if let Some(fader) = doc.universes_mut()[universe_index].fader_mut(fader_id) {
                fader.set_fade_out(true, fade_out);
            }
        }
    }
}

/// Valores DMX de um ponto do padrão para uma fixture/head (issue 07: o efeito
/// inline do programmer reusa o mesmo mapeamento do EFX).
pub(crate) fn point_values(
    fixture: &crate::doc::RuntimeFixture,
    head: usize,
    mode: EfxMode,
    x: f64,
    y: f64,
) -> Vec<(u32, u32, u8)> {
    let mut out = Vec::new();
    match mode {
        EfxMode::PanTilt => {
            push_dmx(&mut out, fixture, head, Group::Pan, x, false);
            push_dmx(&mut out, fixture, head, Group::Tilt, y, false);
        }
        EfxMode::Dimmer => push_dmx(&mut out, fixture, head, Group::Intensity, y, false),
        EfxMode::Rgb => {
            let (red, green, blue) = rgb_gradient(x, y);
            for (colour, value) in [
                (Colour::Red, red),
                (Colour::Green, green),
                (Colour::Blue, blue),
            ] {
                if let Some(channel) =
                    fixture.head_channel_number(head, Group::Intensity, Some(colour))
                {
                    out.push((fixture.id, channel, value));
                }
            }
        }
    }
    out
}

/// `updateFaderValues` do fork para Pan/Tilt/Dimmer: MSB = parte inteira,
/// LSB (quando existe) = fração × 255.
fn push_dmx(
    out: &mut Vec<(u32, u32, u8)>,
    fixture: &crate::doc::RuntimeFixture,
    head: usize,
    group: Group,
    value: f64,
    _relative: bool,
) {
    let value = value.max(0.0);
    let msb = if group == Group::Intensity {
        fixture
            .head_channel_number(head, Group::Intensity, None)
            .or_else(|| fixture.master_intensity_channel())
    } else {
        fixture.head_channel_number(head, group, None)
    };
    let Some(msb) = msb else {
        return;
    };
    if out.iter().any(|(_, channel, _)| *channel == msb) {
        return; // heads compartilhando o canal
    }
    out.push((fixture.id, msb, value as u8));
    if let Some(lsb) = fixture.head_channel_lsb(head, group) {
        out.push((fixture.id, lsb, ((value - value.floor()) * 255.0) as u8));
    }
}

/// `Gradient::getRGBGradient(256, 256)` do fork: x percorre vermelho→amarelo→
/// verde→ciano→azul→magenta→vermelho (6 trechos de 42); y vai de preto ao
/// centro (127) e do centro ao branco (255).
fn rgb_gradient(x: f64, y: f64) -> (u8, u8, u8) {
    const BASE: [(i32, i32, i32); 7] = [
        (255, 0, 0),
        (255, 255, 0),
        (0, 255, 0),
        (0, 255, 255),
        (0, 0, 255),
        (255, 0, 255),
        (255, 0, 0),
    ];
    let x = x.clamp(0.0, 255.0) as usize;
    let y = y.clamp(0.0, 255.0) as usize;
    let segment = (x / 42).min(5);
    let offset = (x - segment * 42) as f64;
    let (r0, g0, b0) = BASE[segment];
    let (r1, g1, b1) = BASE[segment + 1];
    let mix = |start: i32, end: i32| start as f64 + (end - start) as f64 * offset / 42.0;
    let (red, green, blue) = (mix(r0, r1), mix(g0, g1), mix(b0, b1));
    let (red, green, blue) = if y < 128 {
        let factor = y as f64 / 127.0;
        (red * factor, green * factor, blue * factor)
    } else {
        let factor = (y - 128) as f64 / 127.0;
        (
            red + (255.0 - red) * factor,
            green + (255.0 - green) * factor,
            blue + (255.0 - blue) * factor,
        )
    };
    (red as u8, green as u8, blue as u8)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::FixtureDefCache;
    use crate::fixture_def::FixtureDef;
    use crate::workspace::Workspace;

    fn element(xml: &str) -> Element {
        let workspace =
            Workspace::load(&format!("<?xml version=\"1.0\"?>\n<!DOCTYPE Workspace>\n<Workspace xmlns=\"x\"><Engine>{xml}</Engine></Workspace>")).unwrap();
        workspace
            .engine
            .functions
            .first()
            .map(|function| function.element.clone())
            .expect("função")
    }

    fn efx_xml(extra: &str) -> String {
        format!(
            "<Function ID=\"7\" Name=\"Mov\" Type=\"EFX\">\
<Speed Duration=\"20000\" FadeIn=\"0\" FadeOut=\"0\"/>\
<PropagationMode>Parallel</PropagationMode>\
<Direction>Forward</Direction>\
<RunOrder>Loop</RunOrder>\
<Algorithm>Circle</Algorithm>\
<Width>127</Width><Height>127</Height><Rotation>0</Rotation>\
<StartOffset>0</StartOffset><IsRelative>0</IsRelative>\
<Axis Name=\"X\"><Offset>127</Offset><Frequency>2</Frequency><Phase>1.5707963267948966</Phase></Axis>\
<Axis Name=\"Y\"><Offset>127</Offset><Frequency>3</Frequency><Phase>0</Phase></Axis>\
{extra}</Function>"
        )
    }

    #[test]
    fn parses_the_fork_format_and_defaults() {
        let fixture = "<Fixture><ID>4</ID><Head>1</Head><Mode>0</Mode><Direction>Backward</Direction><StartOffset>90</StartOffset></Fixture>";
        let efx = Efx::from_element(&element(&efx_xml(fixture))).unwrap();
        assert_eq!(efx.id, 7);
        assert_eq!(efx.name, "Mov");
        assert_eq!(efx.duration, 20_000);
        assert_eq!(efx.algorithm, EfxAlgorithm::Circle);
        assert_eq!(efx.width, 127.0);
        assert_eq!(efx.x_offset, 127.0);
        assert!((efx.x_phase - PI / 2.0).abs() < 1e-9);
        assert_eq!(efx.propagation, Propagation::Parallel);
        assert_eq!(efx.fixtures.len(), 1);
        assert_eq!(efx.fixtures[0].fixture, 4);
        assert_eq!(efx.fixtures[0].head, 1);
        assert_eq!(efx.fixtures[0].direction, Direction::Backward);
        assert_eq!(efx.fixtures[0].start_offset, 90);
    }

    /// `<Tempo>Beats</Tempo>`: a duração é em milésimos de batida e segue o BPM.
    #[test]
    fn beats_tempo_scales_duration_by_bpm() {
        let efx = Efx::from_element(&element(&efx_xml("<Tempo>Beats</Tempo>"))).unwrap();
        assert_eq!(efx.tempo, Tempo::Beats);
        // 20000 milésimos = 20 batidas.
        assert_eq!(efx.effective_duration(500), 10_000); // 120 BPM
        assert_eq!(efx.effective_duration(400), 8_000); // 150 BPM
        assert_eq!(efx.effective_duration(0), 10_000); // BPM 0 → 120 (busk)
        // Sem `<Tempo>` continua em ms.
        let time = Efx::from_element(&element(&efx_xml(""))).unwrap();
        assert_eq!(time.tempo, Tempo::Time);
        assert_eq!(time.effective_duration(500), 20_000);
    }

    #[test]
    fn circle_points_and_rotation_scale() {
        let efx = Efx::from_element(&element(&efx_xml(""))).unwrap();
        // iterator 0: x = cos(π/2) = 0 → 127; y = cos(0) = 1 → 127 + 127 = 254.
        let (x, y) = efx.point_at(0.0);
        assert!((x - 127.0).abs() < 1e-6, "x = {x}");
        assert!((y - 254.0).abs() < 1e-6, "y = {y}");
        // Meia volta (π): x = cos(3π/2) ≈ 0 → 127; y = cos(π) = -1 → 0.
        let (x, y) = efx.point_at(PI);
        assert!((x - 127.0).abs() < 1e-6, "x = {x}");
        assert!(y.abs() < 1e-6, "y = {y}");
    }

    #[test]
    fn direction_and_start_offset_follow_the_fork() {
        let efx = Efx::from_element(&element(&efx_xml(""))).unwrap();
        // Backward espelha o iterador (2π - it).
        let forward = efx.point(Direction::Forward, 0, PI / 2.0);
        let backward = efx.point(Direction::Backward, 0, PI / 2.0);
        assert!(
            (forward.0 - backward.0).abs() > 100.0,
            "x {forward:?} {backward:?}"
        );
        // StartOffset de 90° desloca um quarto de volta.
        let shifted = efx.point(Direction::Forward, 90, 0.0);
        let quarter = efx.point(Direction::Forward, 0, PI / 2.0);
        assert!((shifted.0 - quarter.0).abs() < 1e-6);
        assert!((shifted.1 - quarter.1).abs() < 1e-6);
    }

    #[test]
    fn all_algorithms_stay_within_the_pattern_box() {
        let mut xml = efx_xml("");
        for algorithm in EfxAlgorithm::ALL {
            xml = xml.replace(
                &format!("<Algorithm>{}</Algorithm>", "Circle"),
                &format!("<Algorithm>{}</Algorithm>", algorithm.as_name()),
            );
            let efx = Efx::from_element(&element(&xml)).unwrap();
            for step in 0..64 {
                let (x, y) = efx.point_at(step as f64 / 64.0 * TWO_PI);
                assert!(
                    (-1.0..=255.0).contains(&x) && (-1.0..=255.0).contains(&y),
                    "{:?} fora da caixa: {x},{y}",
                    algorithm
                );
            }
        }
    }

    #[test]
    fn rgb_gradient_colors() {
        let (r, g, b) = rgb_gradient(0.0, 127.0);
        assert!(r > 200 && g < 20 && b < 20, "vermelho no eixo x=0");
        let (r, g, b) = rgb_gradient(255.0, 255.0);
        assert!(r > 200 && g > 200 && b > 200, "branco no canto");
        let (r, g, b) = rgb_gradient(127.0, 0.0);
        assert!(r < 10 && g < 10 && b < 10, "preto em y=0");
    }

    #[test]
    fn runtime_writes_pan_and_tilt_dmx() {
        let head_def = r#"<?xml version="1.0"?>
<!DOCTYPE FixtureDefinition>
<FixtureDefinition xmlns="x">
<Manufacturer>Test</Manufacturer><Model>Head</Model><Type>Moving Head</Type>
<Channel Name="Pan" Preset="PositionPan"/>
<Channel Name="Tilt" Preset="PositionTilt"/>
<Mode Name="2ch"><Channel Number="0">Pan</Channel><Channel Number="1">Tilt</Channel><Head><Channel>0</Channel><Channel>1</Channel></Head></Mode>
</FixtureDefinition>"#;
        let xml = r#"<?xml version="1.0"?>
<!DOCTYPE Workspace>
<Workspace xmlns="x"><Engine>
<Fixture><Manufacturer>Test</Manufacturer><Model>Head</Model><Mode>2ch</Mode><ID>0</ID><Name>H</Name><Universe>0</Universe><Address>0</Address><Channels>2</Channels></Fixture>
</Engine></Workspace>"#;
        let workspace = Workspace::load(xml).unwrap();
        let mut defs = FixtureDefCache::new();
        defs.insert(
            ("Test".into(), "Head".into()),
            FixtureDef::load(head_def).unwrap(),
        );
        let mut doc = crate::doc::Doc::from_workspace(&workspace, &defs);
        let fixture = "<Fixture><ID>0</ID><Head>0</Head><Mode>0</Mode><Direction>Forward</Direction><StartOffset>0</StartOffset></Fixture>";
        let efx = Efx::from_element(&element(&efx_xml(fixture))).unwrap();
        let mut run = EfxRun::new(efx);
        assert!(run.write(&mut doc, 0, 20));
        // O fader só escreve no universo quando processado (tick do timer).
        doc.universes_mut()[0].process_faders(20);
        let output = doc.universes()[0].output();
        assert_eq!(output.len(), 2);
        // Iterador andou 20 ms de 20 s: pan ≈ 127, tilt perto de 254.
        assert!((output[0] as i32 - 127).abs() <= 2, "pan {output:?}");
        assert!(output[1] as i32 > 240, "tilt {output:?}");
    }

    /// E3: Size Master 0% centraliza o Pan/Tilt; Speed Master 0% congela a fase.
    #[test]
    fn size_master_centers_and_speed_master_freezes() {
        let head_def = r#"<?xml version="1.0"?>
<!DOCTYPE FixtureDefinition>
<FixtureDefinition xmlns="x">
<Manufacturer>Test</Manufacturer><Model>Head</Model><Type>Moving Head</Type>
<Channel Name="Pan" Preset="PositionPan"/>
<Channel Name="Tilt" Preset="PositionTilt"/>
<Mode Name="2ch"><Channel Number="0">Pan</Channel><Channel Number="1">Tilt</Channel><Head><Channel>0</Channel><Channel>1</Channel></Head></Mode>
</FixtureDefinition>"#;
        let xml = r#"<?xml version="1.0"?>
<!DOCTYPE Workspace>
<Workspace xmlns="x"><Engine>
<Fixture><Manufacturer>Test</Manufacturer><Model>Head</Model><Mode>2ch</Mode><ID>0</ID><Name>H</Name><Universe>0</Universe><Address>0</Address><Channels>2</Channels></Fixture>
</Engine></Workspace>"#;
        let workspace = Workspace::load(xml).unwrap();
        let mut defs = FixtureDefCache::new();
        defs.insert(
            ("Test".into(), "Head".into()),
            FixtureDef::load(head_def).unwrap(),
        );
        let fixture = "<Fixture><ID>0</ID><Head>0</Head><Mode>0</Mode><Direction>Forward</Direction><StartOffset>0</StartOffset></Fixture>";

        // Size 0: pan e tilt no centro (127).
        let mut doc = crate::doc::Doc::from_workspace(&workspace, &defs);
        let efx = Efx::from_element(&element(&efx_xml(fixture))).unwrap();
        let mut run = EfxRun::new(efx);
        run.set_size_multiplier(0.0);
        assert!(run.write(&mut doc, 0, 20));
        doc.universes_mut()[0].process_faders(20);
        let output = doc.universes()[0].output();
        assert!((output[0] as i32 - 127).abs() <= 2, "pan {output:?}");
        assert!((output[1] as i32 - 127).abs() <= 2, "tilt {output:?}");

        // Speed 0: a fase não avança entre ticks.
        let mut doc = crate::doc::Doc::from_workspace(&workspace, &defs);
        let efx = Efx::from_element(&element(&efx_xml(fixture))).unwrap();
        let mut run = EfxRun::new(efx);
        run.set_speed_multiplier(0.0);
        run.write(&mut doc, 0, 20);
        doc.universes_mut()[0].process_faders(20);
        let first = doc.universes()[0].output().to_vec();
        run.write(&mut doc, 0, 5000);
        doc.universes_mut()[0].process_faders(5000);
        let second = doc.universes()[0].output().to_vec();
        assert_eq!(first, second);
    }
}
