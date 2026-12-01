//! Universe — 512 canais, máscaras HTP/LTP, preGM/postGM e Grand Master
//! (porte de `universe.{h,cpp}`; spec `f04-semantica-nucleo.md` §3–§4; vetores V4/V5/V8).
//!
//! Fora do v1 (fórmula registrada na spec, não portar agora): modifiers,
//! passthrough, blend modes `Mask/Additive/Subtractive`, feedback/RDM.

use crate::channel_preset::Group;
use crate::genericfader::{FaderPriority, GenericFader};

pub const UNIVERSE_SIZE: usize = 512;

// Bits da máscara de canal (como no C++): LTP=1, HTP=2, Intensity=4.
pub const MASK_LTP: u8 = 0b001;
pub const MASK_HTP: u8 = 0b010;
pub const MASK_INTENSITY: u8 = 0b100;

/// Tipo de canal forçado pela fixture (`ForcedHTP`/`ForcedLTP` no `.qxw`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Forced {
    None,
    Htp,
    Ltp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlendMode {
    Normal,
    Mask,
    Additive,
    Subtractive,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GmChannelMode {
    Intensity,
    AllChannels,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GmValueMode {
    Reduce,
    Limit,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GrandMaster {
    pub channel_mode: GmChannelMode,
    pub value_mode: GmValueMode,
    pub value: u8,
}

impl Default for GrandMaster {
    fn default() -> Self {
        Self {
            channel_mode: GmChannelMode::Intensity,
            value_mode: GmValueMode::Reduce,
            value: 255,
        }
    }
}

impl GrandMaster {
    pub fn fraction(&self) -> f64 {
        self.value as f64 / 255.0
    }
}

#[derive(Debug, Clone)]
pub struct Universe {
    pre_gm: [u8; UNIVERSE_SIZE],
    post_gm: [u8; UNIVERSE_SIZE],
    last_post_gm: [u8; UNIVERSE_SIZE],
    blackout_values: [u8; UNIVERSE_SIZE],
    mask: [u8; UNIVERSE_SIZE],
    intensity_channels: Vec<usize>,
    non_intensity_channels: Vec<usize>,
    used_channels: usize,
    total_channels: usize,
    /// Na v1 o GM é por universo; quando o mapa de I/O nascer, vira
    /// compartilhado (a fórmula não muda — spec §4).
    gm: GrandMaster,
    /// Faders ativos, ordenados por (prioridade ascendente, FIFO) — spec §2.1.
    faders: Vec<GenericFader>,
    next_fader_id: u64,
}

impl Universe {
    pub fn new() -> Self {
        Self {
            pre_gm: [0; UNIVERSE_SIZE],
            post_gm: [0; UNIVERSE_SIZE],
            last_post_gm: [0; UNIVERSE_SIZE],
            blackout_values: [0; UNIVERSE_SIZE],
            mask: [0; UNIVERSE_SIZE],
            intensity_channels: Vec::new(),
            non_intensity_channels: Vec::new(),
            used_channels: 0,
            total_channels: 0,
            gm: GrandMaster::default(),
            faders: Vec::new(),
            next_fader_id: 0,
        }
    }

    pub fn used_channels(&self) -> usize {
        self.used_channels
    }

    pub fn total_channels(&self) -> usize {
        self.total_channels
    }

    /// O que sai para o plugin: `postGM[0..usedChannels)` (§3.5).
    pub fn output(&self) -> &[u8] {
        &self.post_gm[..self.used_channels]
    }

    /// Quantos canais o universo já tocou (comprimento da saída).
    pub fn channel_count(&self) -> usize {
        self.used_channels
    }

    /// Post-GM de um valor pre-GM (para camadas que montam a saída fora dos
    /// faders, como o Temp do console).
    pub fn post_gm_from_pre(&self, channel: usize, pre_gm: u8) -> u8 {
        if pre_gm == 0 {
            0
        } else {
            self.apply_gm(channel, pre_gm)
        }
    }

    pub fn blackout_output(&self) -> &[u8] {
        &self.blackout_values[..self.used_channels]
    }

    // ── Propriedades de canal (§3.1) ────────────────────────────────────────

    /// `Universe::setChannelCapability` (`universe.cpp:799-851`): o grupo da
    /// fixture def decide HTP (`Intensity` → `HTP|Intensity`) vs LTP (resto).
    pub fn set_channel_capability(&mut self, address: usize, group: Group, forced: Forced) {
        if address >= UNIVERSE_SIZE {
            return;
        }
        self.intensity_channels.retain(|&ch| ch != address);
        self.non_intensity_channels.retain(|&ch| ch != address);

        let (mask, intensity) = match forced {
            Forced::Htp => (
                MASK_HTP
                    | if group == Group::Intensity {
                        MASK_INTENSITY
                    } else {
                        0
                    },
                group == Group::Intensity,
            ),
            Forced::Ltp => (MASK_LTP, false),
            Forced::None => {
                if group == Group::Intensity {
                    (MASK_HTP | MASK_INTENSITY, true)
                } else {
                    (MASK_LTP, false)
                }
            }
        };
        self.mask[address] = mask;
        if intensity {
            self.intensity_channels.push(address);
        } else {
            self.non_intensity_channels.push(address);
        }
        self.total_channels = self.total_channels.max(address + 1);
    }

    /// `setChannelDefaultValue` (`universe.cpp:861-874`): escreve preGM e
    /// recomputa o postGM (o zero não passa pelo GM).
    pub fn set_channel_default_value(&mut self, address: usize, value: u8) {
        if address >= UNIVERSE_SIZE {
            return;
        }
        self.pre_gm[address] = value;
        self.update_post_gm_value(address);
        self.used_channels = self.used_channels.max(address + 1);
        self.total_channels = self.total_channels.max(address + 1);
    }

    // ── Escrita (§3.2) ──────────────────────────────────────────────────────

    /// `Universe::write` (`universe.cpp:942-969`): HTP compara `<` no preGM
    /// (empate sobrescreve); `force_ltp` só pula a checagem; LTP alimenta o
    /// buffer de blackout.
    pub fn write(&mut self, address: usize, value: u8, force_ltp: bool) -> bool {
        if address >= UNIVERSE_SIZE {
            return false;
        }
        if address >= self.used_channels {
            self.used_channels = address + 1;
        }
        if self.mask[address] & MASK_HTP != 0 {
            if !force_ltp && value < self.pre_gm[address] {
                return false;
            }
        } else {
            self.blackout_values[address] = value;
        }
        self.pre_gm[address] = value;
        self.update_post_gm_value(address);
        true
    }

    /// `writeMultiple` (`universe.cpp:971-987`): NÃO mexe em `usedChannels`;
    /// bytes do `value` com índice 0 = MSB; canais HTP não atualizam o blackout.
    pub fn write_multiple(&mut self, address: usize, value: u32, channel_count: usize) {
        for index in 0..channel_count {
            let channel = address + index;
            if channel >= UNIVERSE_SIZE {
                break;
            }
            let byte = byte_of(value, channel_count, index);
            if self.mask[channel] & MASK_HTP == 0 {
                self.blackout_values[channel] = byte;
            }
            self.pre_gm[channel] = byte;
            self.update_post_gm_value(channel);
        }
    }

    /// `writeBlended` (`universe.cpp:1025-1084`): `Normal` faz a checagem HTP
    /// (ignorando `forceLTP`); `Mask`/`Additive`/`Subtractive` **não** checam HTP
    /// (spec f13b §4.4/V5). `maxValue`: 255 (1 canal), 65535 (2), `255^n`.
    pub fn write_blended(
        &mut self,
        address: usize,
        value: u32,
        channel_count: usize,
        blend: BlendMode,
    ) -> bool {
        if address + channel_count > UNIVERSE_SIZE {
            return false;
        }
        if address + channel_count > self.used_channels {
            self.used_channels = address + channel_count;
        }
        let current = self.pre_gm_combined(address, channel_count);
        let max_value: u32 = match channel_count {
            1 => 255,
            2 => 65_535,
            n => 255u32.pow(n as u32),
        };
        let value = match blend {
            BlendMode::Normal => {
                if self.mask[address] & MASK_HTP != 0 && value < current {
                    return false;
                }
                value
            }
            BlendMode::Mask => {
                if value != 0 && current != 0 {
                    (current as f64 * (value as f64 / max_value as f64)) as u32
                } else {
                    0
                }
            }
            BlendMode::Additive => (current + value).min(max_value),
            BlendMode::Subtractive => {
                if value >= current {
                    0
                } else {
                    current - value
                }
            }
        };
        self.write_multiple(address, value, channel_count);
        true
    }

    fn pre_gm_combined(&self, address: usize, channel_count: usize) -> u32 {
        let mut combined = 0u32;
        for index in 0..channel_count {
            combined = (combined << 8) | self.pre_gm_value(address + index) as u32;
        }
        combined
    }

    // ── preGM / postGM (§3.3) ───────────────────────────────────────────────

    pub fn pre_gm_value(&self, address: usize) -> u8 {
        if address >= UNIVERSE_SIZE {
            0
        } else {
            self.pre_gm[address]
        }
    }

    pub fn post_gm_value(&self, address: usize) -> u8 {
        if address >= UNIVERSE_SIZE {
            0
        } else {
            self.post_gm[address]
        }
    }

    /// `updatePostGMValue` (`universe.cpp:563-574`): o zero **nunca** passa
    /// pelo GM; modifiers/passthrough fora do v1.
    pub fn update_post_gm_value(&mut self, channel: usize) -> u8 {
        let mut value = self.pre_gm[channel];
        if value != 0 {
            value = self.apply_gm(channel, value);
        }
        self.post_gm[channel] = value;
        value
    }

    /// `applyGM` (`universe.cpp:527-539`; spec §4): `Reduce` arredonda half-up,
    /// `Limit` corta pelo valor do GM; `Intensity` filtra pela máscara.
    fn apply_gm(&self, channel: usize, value: u8) -> u8 {
        let applies = match self.gm.channel_mode {
            GmChannelMode::AllChannels => true,
            GmChannelMode::Intensity => self.mask[channel] & MASK_INTENSITY != 0,
        };
        if !applies {
            return value;
        }
        match self.gm.value_mode {
            GmValueMode::Limit => value.min(self.gm.value),
            GmValueMode::Reduce => (value as f64 * self.gm.fraction() + 0.5).floor() as u8,
        }
    }

    pub fn grandmaster(&self) -> GrandMaster {
        self.gm
    }

    pub fn set_grandmaster(&mut self, gm: GrandMaster) {
        self.gm = gm;
        self.grandmaster_value_changed();
    }

    /// `slotGMValueChanged` (`universe.cpp:193-211`): recomputa o postGM dos
    /// canais de intensidade (e dos demais, no modo `AllChannels`).
    pub fn grandmaster_value_changed(&mut self) {
        let channels: Vec<usize> = match self.gm.channel_mode {
            GmChannelMode::AllChannels => {
                let mut all = self.intensity_channels.clone();
                all.extend(self.non_intensity_channels.iter().copied());
                all
            }
            GmChannelMode::Intensity => self.intensity_channels.clone(),
        };
        for channel in channels {
            self.update_post_gm_value(channel);
        }
    }

    // ── Reset e o zero por tick (§3.4) ──────────────────────────────────────

    /// `reset()` (`universe.cpp:400-412`): a **máscara não é limpa**.
    pub fn reset_all(&mut self) {
        self.pre_gm = [0; UNIVERSE_SIZE];
        self.blackout_values = [0; UNIVERSE_SIZE];
        self.post_gm = [0; UNIVERSE_SIZE];
    }

    /// `reset(address, range)` (`universe.cpp:414-427`): postGM volta ao
    /// "zero modificado" (0 sem modifiers).
    pub fn reset_range(&mut self, address: usize, range: usize) {
        if address >= UNIVERSE_SIZE {
            return;
        }
        let end = (address + range).min(UNIVERSE_SIZE);
        for channel in address..end {
            self.pre_gm[channel] = 0;
            self.blackout_values[channel] = 0;
            self.post_gm[channel] = 0;
        }
    }

    /// `zeroIntensityChannels` (`universe.cpp:443-454`): todo tick começa
    /// zerando os canais de intensidade; canais LTP **persistem**.
    pub fn zero_intensity_channels(&mut self) {
        let mut channels = self.intensity_channels.clone();
        channels.sort_unstable();
        let mut index = 0;
        while index < channels.len() {
            let start = channels[index];
            let mut end = start + 1;
            while index + 1 < channels.len() && channels[index + 1] == end {
                index += 1;
                end += 1;
            }
            self.reset_range(start, end - start);
            index += 1;
        }
    }

    // ── Saída (§3.5) ────────────────────────────────────────────────────────

    /// `hasChanged()` (`universe.cpp:142-149`): memcmp com o último pós-GM e
    /// atualiza o cache.
    pub fn has_changed(&mut self) -> bool {
        let changed = self.last_post_gm[..self.used_channels] != self.post_gm[..self.used_channels];
        if changed {
            self.last_post_gm[..self.used_channels]
                .copy_from_slice(&self.post_gm[..self.used_channels]);
        }
        changed
    }

    /// `Universe::setFaderFadeOut` (spec f11 §6): fade do timeout nos faders de
    /// **função** (widgets de VC não são pegos — `parentFunctionID` inválido).
    pub fn fade_out_function_faders(&mut self, timeout_ms: u32) {
        for fader in &mut self.faders {
            if fader.parent_function_id() != u32::MAX {
                fader.set_fade_out(true, timeout_ms);
            }
        }
    }

    pub fn channel_mask(&self, address: usize) -> u8 {
        if address >= UNIVERSE_SIZE {
            0
        } else {
            self.mask[address]
        }
    }

    // ── Lista de faders (§2.1/§3.6) ─────────────────────────────────────────

    /// Insere um fader ordenado por prioridade ascendente (FIFO na mesma
    /// prioridade) e devolve o handle.
    pub fn request_fader(&mut self, priority: FaderPriority) -> u64 {
        let id = self.next_fader_id;
        self.next_fader_id += 1;
        let mut fader = GenericFader::new();
        fader.set_priority(priority);
        fader.set_fader_id(id);
        let position = self
            .faders
            .iter()
            .position(|fader| fader.priority() > priority)
            .unwrap_or(self.faders.len());
        self.faders.insert(position, fader);
        id
    }

    pub fn fader_mut(&mut self, id: u64) -> Option<&mut GenericFader> {
        self.faders.iter_mut().find(|fader| fader.fader_id() == id)
    }

    /// `universe->dismissFader` (fork): solta o fader na hora (o Simple Desk usa
    /// no reset do universo).
    pub fn dismiss_fader(&mut self, id: u64) {
        self.faders.retain(|fader| fader.fader_id() != id);
    }

    pub fn fader_ids(&self) -> Vec<u64> {
        self.faders.iter().map(GenericFader::fader_id).collect()
    }

    /// `processFaders` (§3.6): zera a intensidade, remove os faders marcados
    /// (sem fade-out) do tick anterior, roda os habilitados na ordem da lista
    /// e devolve `hasChanged`.
    pub fn process_faders(&mut self, elapsed_ms: u32) -> bool {
        self.zero_intensity_channels();
        let mut kept: Vec<GenericFader> = Vec::with_capacity(self.faders.len());
        for mut fader in std::mem::take(&mut self.faders) {
            if fader.delete_requested() && !fader.is_fading_out() {
                fader.remove_all();
                continue;
            }
            kept.push(fader);
        }
        for fader in kept.iter_mut() {
            if !fader.is_enabled() {
                continue;
            }
            fader.write(self, elapsed_ms);
        }
        self.faders = kept;
        self.has_changed()
    }
}

impl Default for Universe {
    fn default() -> Self {
        Self::new()
    }
}

/// Byte `index` (0 = MSB) de um valor de N canais.
fn byte_of(value: u32, channel_count: usize, index: usize) -> u8 {
    (value >> ((channel_count - 1 - index) * 8)) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    fn universe_with_hs() -> Universe {
        let mut universe = Universe::new();
        universe.set_channel_capability(10, Group::Intensity, Forced::None); // I
        universe.set_channel_capability(11, Group::Shutter, Forced::None); // S
        universe
    }

    /// V4: HTP (menor perde; empate sobrescreve; forceLTP pula) vs LTP.
    #[test]
    fn v4_htp_vs_ltp() {
        let mut universe = universe_with_hs();
        assert!(universe.write(10, 200, false));
        assert!(universe.write(11, 200, false));

        // Fader "vencido" (prioridade maior processado depois) escreve 100.
        assert!(!universe.write(10, 100, false)); // HTP: 100 < 200 ⇒ perde
        assert_eq!(universe.pre_gm_value(10), 200);
        assert!(universe.write(11, 100, false)); // LTP: sempre escreve
        assert_eq!(universe.pre_gm_value(11), 100);
        assert_eq!(universe.blackout_output()[11], 100);

        // Empate passa (comparação `<` estrita).
        assert!(universe.write(10, 200, false));
        // forceLTP pula a checagem.
        assert!(universe.write(10, 100, true));
        assert_eq!(universe.pre_gm_value(10), 100);
    }

    /// V5: GM `Reduce` (half-up) e `Limit`; `Intensity` filtra pela máscara.
    #[test]
    fn v5_grand_master_reduce_and_limit() {
        let mut universe = universe_with_hs();
        universe.write(10, 200, false);
        universe.write(11, 100, false);

        universe.set_grandmaster(GrandMaster {
            channel_mode: GmChannelMode::Intensity,
            value_mode: GmValueMode::Reduce,
            value: 128,
        });
        assert_eq!(universe.post_gm_value(10), 100); // floor(200×0,50196 + 0,5)
        assert_eq!(universe.post_gm_value(11), 100); // shutter intocado

        universe.write(10, 255, false);
        assert_eq!(universe.post_gm_value(10), 128); // floor(128,5)

        universe.reset_range(10, 1);
        universe.write(10, 0, false);
        assert_eq!(universe.post_gm_value(10), 0); // o zero não passa pelo GM

        universe.set_grandmaster(GrandMaster {
            channel_mode: GmChannelMode::AllChannels,
            value_mode: GmValueMode::Reduce,
            value: 128,
        });
        assert_eq!(universe.post_gm_value(11), 50); // 100 × 0,50196 ⇒ floor(50,7)

        universe.write(10, 200, false);
        universe.set_grandmaster(GrandMaster {
            channel_mode: GmChannelMode::Intensity,
            value_mode: GmValueMode::Limit,
            value: 128,
        });
        assert_eq!(universe.post_gm_value(10), 128); // min(200, 128)
    }

    /// V8: zero por tick zera intensidade; LTP persiste; `hasChanged` é memcmp.
    #[test]
    fn v8_zero_intensity_and_ltp_persistence() {
        let mut universe = universe_with_hs();
        universe.write(10, 180, false);
        universe.write(11, 200, false);
        assert!(universe.has_changed());
        assert!(!universe.has_changed()); // sem mudança desde a última checagem

        universe.zero_intensity_channels();
        assert_eq!(universe.pre_gm_value(10), 0);
        assert_eq!(universe.post_gm_value(10), 0);
        assert_eq!(universe.pre_gm_value(11), 200); // LTP persistiu
        assert!(universe.has_changed());
    }

    /// Default da fixture passa pelo GM e aparece na saída sem fader.
    #[test]
    fn default_value_reaches_output() {
        let mut universe = universe_with_hs();
        universe.set_channel_default_value(11, 90);
        assert_eq!(universe.pre_gm_value(11), 90);
        assert_eq!(universe.post_gm_value(11), 90); // GM identity (255)
        assert_eq!(universe.used_channels(), 12);
    }

    /// writeMultiple: bytes MSB→LSB, não mexe em usedChannels, HTP não vai ao blackout.
    #[test]
    fn write_multiple_bytes_and_blackout() {
        let mut universe = universe_with_hs();
        universe.write_multiple(10, 0xABCD, 2);
        assert_eq!(universe.pre_gm_value(10), 0xAB);
        assert_eq!(universe.pre_gm_value(11), 0xCD);
        assert_eq!(universe.used_channels(), 0); // writeMultiple não cresce

        universe.write(20, 0, false); // cresce o high-water para ler o blackout
        assert_eq!(universe.blackout_output()[11], 0xCD); // canal 11 é LTP
        // HTP (canal 10) não atualiza o blackout.
        assert_eq!(universe.blackout_output()[10], 0);
    }

    /// writeBlended Normal: checagem HTP com valor combinado de N canais.
    #[test]
    fn write_blended_normal_htp_check() {
        let mut universe = universe_with_hs();
        universe.write_multiple(10, 0x0203, 2); // preGM combinado 0x0203
        assert!(!universe.write_blended(10, 0x0100, 2, BlendMode::Normal));
        assert!(universe.write_blended(10, 0x0300, 2, BlendMode::Normal));
        assert_eq!(universe.pre_gm_value(10), 0x03);
    }

    /// V5: Subtractive — `value = (value >= preGM) ? 0 : preGM - value`, sem HTP.
    #[test]
    fn write_blended_subtractive_table() {
        // preGM 0 + 219 → 0 (a matriz sozinha não acende nada).
        let mut universe = universe_with_hs();
        universe.write_blended(10, 219, 1, BlendMode::Subtractive);
        assert_eq!(universe.pre_gm_value(10), 0);

        // preGM 255 (cena) + 8 → 247.
        let mut universe = universe_with_hs();
        universe.write(10, 255, false);
        universe.write_blended(10, 8, 1, BlendMode::Subtractive);
        assert_eq!(universe.pre_gm_value(10), 247);

        // preGM 100 + 150 → 0; preGM 200 + 50 → 150.
        let mut universe = universe_with_hs();
        universe.write(10, 100, false);
        universe.write_blended(10, 150, 1, BlendMode::Subtractive);
        assert_eq!(universe.pre_gm_value(10), 0);

        let mut universe = universe_with_hs();
        universe.write(10, 200, false);
        universe.write_blended(10, 50, 1, BlendMode::Subtractive);
        assert_eq!(universe.pre_gm_value(10), 150);
    }

    /// Additive e Mask (f04 §3.2), sem checagem HTP.
    #[test]
    fn write_blended_additive_and_mask() {
        // Additive: preGM 200 + 100 → 255 (cap); 0 + 5 → 5.
        let mut universe = universe_with_hs();
        universe.write(10, 200, false);
        universe.write_blended(10, 100, 1, BlendMode::Additive);
        assert_eq!(universe.pre_gm_value(10), 255);

        let mut universe = universe_with_hs();
        universe.write_blended(10, 5, 1, BlendMode::Additive);
        assert_eq!(universe.pre_gm_value(10), 5);

        // Mask: preGM 200, value 128 → trunc(200 × 128/255) = 100; preGM 0 → 0.
        let mut universe = universe_with_hs();
        universe.write(10, 200, false);
        universe.write_blended(10, 128, 1, BlendMode::Mask);
        assert_eq!(universe.pre_gm_value(10), 100);

        let mut universe = universe_with_hs();
        universe.write_blended(10, 128, 1, BlendMode::Mask);
        assert_eq!(universe.pre_gm_value(10), 0);
    }

    /// Forçados: HTP em grupo não-Intensity = máscara 2 (GM não aplica lá).
    #[test]
    fn forced_masks() {
        let mut universe = Universe::new();
        universe.set_channel_capability(0, Group::Intensity, Forced::Ltp);
        universe.set_channel_capability(1, Group::Shutter, Forced::Htp);
        universe.set_channel_capability(2, Group::Intensity, Forced::Htp);
        assert_eq!(universe.mask[0], MASK_LTP);
        assert_eq!(universe.mask[1], MASK_HTP); // sem bit Intensity
        assert_eq!(universe.mask[2], MASK_HTP | MASK_INTENSITY);

        universe.write(1, 200, false);
        universe.set_grandmaster(GrandMaster {
            channel_mode: GmChannelMode::Intensity,
            value_mode: GmValueMode::Reduce,
            value: 128,
        });
        assert_eq!(universe.post_gm_value(1), 200); // máscara sem Intensity
    }
}
