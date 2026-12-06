//! FadeChannel — a unidade de fade do engine (porte de `fadechannel.{h,cpp}` do fork).
//!
//! A matemática é **inteira/truncada**: `current = start ± trunc(d × elapsed/fadeTime)`
//! com o produto em `double` e truncamento para zero (spec `f04-semantica-nucleo.md`
//! §1.3; vetores V1–V3 em §8). Nada de `round`/`f32`.

/// `UINT_MAX` = id/canal/endereço inválido (como no C++).
pub const INVALID: u32 = u32::MAX;

// Flags (`fadechannel.h:43-57`).
pub const HTP: u32 = 1 << 0;
pub const LTP: u32 = 1 << 1;
pub const FINE: u32 = 1 << 2;
pub const INTENSITY: u32 = 1 << 3;
pub const CAN_FADE: u32 = 1 << 4;
pub const FLASHING: u32 = 1 << 5;
pub const RELATIVE: u32 = 1 << 6;
pub const OVERRIDE: u32 = 1 << 7;
pub const SET_TARGET: u32 = 1 << 8;
pub const AUTO_REMOVE: u32 = 1 << 9;
pub const CROSS_FADE: u32 = 1 << 10;
pub const FORCE_LTP: u32 = 1 << 11;

#[derive(Debug, Clone)]
pub struct FadeChannel {
    pub flags: u32,
    pub fixture: u32,
    pub universe: u32,
    pub primary_channel: u32,
    /// 1 canal na v1; `add_channel` cria o par MSB/LSB (16 bits).
    pub channels: Vec<u32>,
    pub address: u32,
    start: u32,
    target: u32,
    current: u32,
    ready: bool,
    fade_time: u32,
    elapsed: u32,
}

/// Igualdade como no C++ (`fadechannel.cpp:107-110`): mesma fixture e mesmo
/// **primeiro** canal.
impl PartialEq for FadeChannel {
    fn eq(&self, other: &Self) -> bool {
        self.fixture == other.fixture && self.channels.first() == other.channels.first()
    }
}
impl Eq for FadeChannel {}

impl FadeChannel {
    pub fn new() -> Self {
        Self {
            flags: 0,
            fixture: INVALID,
            universe: INVALID,
            primary_channel: INVALID,
            channels: Vec::new(),
            address: INVALID,
            start: 0,
            target: 0,
            current: 0,
            ready: false,
            fade_time: 0,
            elapsed: 0,
        }
    }

    pub fn with_channel(channel: u32) -> Self {
        let mut fade = Self::new();
        fade.channels.push(channel);
        fade
    }

    pub fn add_flag(&mut self, flag: u32) {
        self.flags |= flag;
    }

    pub fn remove_flag(&mut self, flag: u32) {
        self.flags &= !flag;
    }

    pub fn has_flag(&self, flag: u32) -> bool {
        self.flags & flag != 0
    }

    pub fn can_fade(&self) -> bool {
        self.has_flag(CAN_FADE)
    }

    pub fn is_ready(&self) -> bool {
        self.ready
    }

    pub fn set_ready(&mut self, ready: bool) {
        self.ready = ready;
    }

    pub fn fade_time(&self) -> u32 {
        self.fade_time
    }

    pub fn set_fade_time(&mut self, ms: u32) {
        self.fade_time = ms;
    }

    pub fn elapsed(&self) -> u32 {
        self.elapsed
    }

    pub fn set_elapsed(&mut self, ms: u32) {
        self.elapsed = ms;
    }

    pub fn start(&self) -> u32 {
        self.start
    }

    pub fn target(&self) -> u32 {
        self.target
    }

    pub fn current(&self) -> u32 {
        self.current
    }

    /// Intensidade do fader: `floor(current × intensity + 0.5)` (half-up, §1.3).
    pub fn current_scaled(&self, intensity: f64) -> u32 {
        (self.current as f64 * intensity + 0.5).floor() as u32
    }

    /// `channelCount()` = 1 quando vazio (como no C++).
    fn channel_count(&self) -> usize {
        self.channels.len().max(1)
    }

    pub fn set_start(&mut self, value: u32, index: usize) {
        self.start = set_byte(self.start, value, self.channel_count(), index);
    }

    pub fn set_target(&mut self, value: u32, index: usize) {
        self.target = set_byte(self.target, value, self.channel_count(), index);
    }

    pub fn set_current(&mut self, value: u32, index: usize) {
        self.current = set_byte(self.current, value, self.channel_count(), index);
    }

    pub fn start_byte(&self, index: usize) -> u32 {
        get_byte(self.start, self.channel_count(), index)
    }

    pub fn target_byte(&self, index: usize) -> u32 {
        get_byte(self.target, self.channel_count(), index)
    }

    pub fn current_byte(&self, index: usize) -> u32 {
        get_byte(self.current, self.channel_count(), index)
    }

    /// Segundo canal vira LSB; os valores correntes ganham 8 bits à esquerda
    /// (`fadechannel.cpp:211-231`).
    pub fn add_channel(&mut self, channel: u32) {
        self.start <<= 8;
        self.target <<= 8;
        self.current <<= 8;
        self.channels.push(channel);
    }

    pub fn channel(&self) -> u32 {
        self.channels.first().copied().unwrap_or(0)
    }

    pub fn address(&self) -> u32 {
        if self.address == INVALID {
            self.channel()
        } else {
            self.address + self.channel()
        }
    }

    pub fn address_in_universe(&self) -> u32 {
        let address = self.address();
        if address == INVALID {
            INVALID
        } else {
            address % 512
        }
    }

    pub fn universe_id(&self) -> u32 {
        if self.universe == INVALID {
            self.address() / 512
        } else {
            self.universe
        }
    }

    /// `elapsed += ms` (saturando antes, como o `if (elapsed() < UINT_MAX)`)
    /// e devolve o corrente calculado.
    pub fn next_step(&mut self, ms: u32) -> u8 {
        if self.elapsed < u32::MAX {
            self.elapsed = self.elapsed.wrapping_add(ms);
        }
        self.calculate_current(self.fade_time, self.elapsed)
    }

    /// Fórmula-mãe (`fadechannel.cpp:375-406`): truncamento para zero,
    /// `fadeTime == 0` ⇒ alvo no primeiro cálculo, `ready` trava no alvo.
    pub fn calculate_current(&mut self, fade_time: u32, elapsed_time: u32) -> u8 {
        if elapsed_time >= fade_time || self.ready {
            self.current = self.target;
            self.ready = true;
        } else if elapsed_time == 0 {
            self.current = self.start;
        } else {
            let ramp_up = self.target > self.start;
            let distance = if ramp_up {
                self.target - self.start
            } else {
                self.start - self.target
            };
            let scaled = (distance as f64 * (elapsed_time as f64 / fade_time as f64)) as u32;
            self.current = if ramp_up {
                self.start + scaled
            } else {
                self.start - scaled
            };
        }
        self.current as u8
    }
}

fn set_byte(value: u32, byte: u32, count: usize, index: usize) -> u32 {
    let shift = (count - 1 - index) * 8;
    (value & !(0xFFu32 << shift)) | ((byte & 0xFF) << shift)
}

fn get_byte(value: u32, count: usize, index: usize) -> u32 {
    (value >> ((count - 1 - index) * 8)) & 0xFF
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ramping_up() -> FadeChannel {
        let mut fade = FadeChannel::with_channel(0);
        fade.add_flag(CAN_FADE);
        fade.set_start(0, 0);
        fade.set_target(255, 0);
        fade.set_fade_time(1000);
        fade
    }

    /// V1: 0 → 255 em 1000 ms, elapsedMs = 20 por tick (truncamento, não arredondamento).
    #[test]
    fn v1_ramp_up_truncates() {
        let mut fade = ramping_up();
        let mut values = Vec::new();
        for tick in 1..=51 {
            values.push((tick, fade.next_step(20) as u32, fade.current()));
            if tick == 50 {
                assert!(fade.is_ready());
            }
        }
        let at = |tick: usize| values[tick - 1].2;
        assert_eq!(at(1), 5);
        assert_eq!(at(10), 51);
        assert_eq!(at(25), 127); // 127,5 trunca
        assert_eq!(at(49), 249);
        assert_eq!(at(50), 255);
        assert_eq!(at(51), 255);
    }

    /// V1 (variação): intensidade 0,5 no fader ⇒ half-up.
    #[test]
    fn v1_variant_fader_intensity_half_up() {
        let mut fade = ramping_up();
        for _ in 1..=10 {
            fade.next_step(20);
        }
        assert_eq!(fade.current_scaled(0.5), 26); // floor(25,5 + 0,5)
        for _ in 10..25 {
            fade.next_step(20);
        }
        assert_eq!(fade.current_scaled(0.5), 64); // floor(63,5 + 0,5)
        for _ in 25..50 {
            fade.next_step(20);
        }
        assert_eq!(fade.current_scaled(0.5), 128);
    }

    /// V2: 200 → 0 em 400 ms.
    #[test]
    fn v2_ramp_down() {
        let mut fade = FadeChannel::with_channel(0);
        fade.add_flag(CAN_FADE);
        fade.set_start(200, 0);
        fade.set_target(0, 0);
        fade.set_fade_time(400);
        assert_eq!(fade.next_step(20), 190);
        for _ in 2..=5 {
            fade.next_step(20);
        }
        assert_eq!(fade.current(), 150);
        for _ in 6..=10 {
            fade.next_step(20);
        }
        assert_eq!(fade.current(), 100);
        for _ in 11..=19 {
            fade.next_step(20);
        }
        assert_eq!(fade.current(), 10);
        assert_eq!(fade.next_step(20), 0);
        assert!(fade.is_ready());
    }

    /// V3: `fadeTime == 0` ⇒ alvo no primeiro cálculo.
    #[test]
    fn v3_zero_fade_jumps_to_target() {
        let mut fade = FadeChannel::with_channel(0);
        fade.set_start(0, 0);
        fade.set_target(42, 0);
        fade.set_fade_time(0);
        assert_eq!(fade.next_step(20), 42);
        assert!(fade.is_ready());
        assert_eq!(fade.current(), 42);
    }

    /// `elapsed == 0` sobrescreve o corrente com o start (ordem importa).
    #[test]
    fn elapsed_zero_resets_current_to_start() {
        let mut fade = FadeChannel::with_channel(0);
        fade.set_start(10, 0);
        fade.set_target(90, 0);
        fade.set_fade_time(500);
        fade.set_current(77, 0);
        fade.calculate_current(500, 0);
        assert_eq!(fade.current(), 10);
    }

    /// Canais MSB/LSB: o primeiro canal é o byte alto.
    #[test]
    fn channel_pair_msb_lsb() {
        let mut fade = FadeChannel::with_channel(0);
        fade.set_start(0xAB, 0);
        fade.add_channel(1);
        assert_eq!(fade.start(), 0xAB00);
        fade.set_start(0xCD, 1);
        assert_eq!(fade.start(), 0xABCD);
        assert_eq!(fade.start_byte(0), 0xAB);
        assert_eq!(fade.start_byte(1), 0xCD);
    }

    /// Endereço resolve por fixture quando o canal é absoluto.
    #[test]
    fn address_helpers() {
        let mut fade = FadeChannel::with_channel(5);
        assert_eq!(fade.address(), 5);
        assert_eq!(fade.address_in_universe(), 5);
        assert_eq!(fade.universe_id(), 0);
        fade.address = 508;
        assert_eq!(fade.address(), 513);
        assert_eq!(fade.address_in_universe(), 1);
        assert_eq!(fade.universe_id(), 1);
    }
}
