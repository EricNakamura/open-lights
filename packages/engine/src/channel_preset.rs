//! Catálogo de presets de canal — porte estrutural do fork LEGACY.
//!
//! Origem exata:
//! - `engine/src/qlcchannel.h:108-183` — `enum Preset` (73 valores, incl. `Custom` e `LastPreset`);
//! - `engine/src/qlcchannel.h:204-219` — `enum Group`;
//! - `engine/src/qlcchannel.h:305-319` — `enum PrimaryColour` (aqui `Colour`);
//! - `engine/src/qlcchannel.cpp:154-462` — `QLCChannel::setPreset`.
//!
//! `setPreset` não define valor de canal: o `<Default>` do `.qxf` é atributo
//! próprio (`qlcchannel.cpp:1136`, `setDefaultValue`) e o valor inicial de um
//! canal é 0 (`qlcchannel.cpp:63`). O que `setPreset` define é grupo, cor,
//! control byte e, se o canal ainda não tiver nome, o nome do canal.

/// `QLCChannel::Group`: grupos de canal (`qlcchannel.h:204`); ordem idêntica ao
/// C++, logo o discriminante implícito casa (`NoGroup` é `INT_MAX` no C++, mas
/// o `setPreset` nunca o atribui).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Group {
    Intensity,
    Colour,
    Gobo,
    Speed,
    Pan,
    Tilt,
    Shutter,
    Prism,
    Beam,
    Effect,
    Maintenance,
    Nothing,
    NoGroup,
}

impl Group {
    /// Nome no `.qxf` (`QLCChannel::groupToString`; o default é `Nothing`).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Intensity => "Intensity",
            Self::Colour => "Colour",
            Self::Gobo => "Gobo",
            Self::Speed => "Speed",
            Self::Pan => "Pan",
            Self::Tilt => "Tilt",
            Self::Shutter => "Shutter",
            Self::Prism => "Prism",
            Self::Beam => "Beam",
            Self::Effect => "Effect",
            Self::Maintenance => "Maintenance",
            Self::Nothing | Self::NoGroup => "Nothing",
        }
    }
}

/// Nome do `.qxf` → grupo (usado pelo editor de fixtures).
pub fn group_from_name(name: &str) -> Option<Group> {
    Some(match name {
        "Intensity" => Group::Intensity,
        "Colour" | "Color" => Group::Colour,
        "Gobo" => Group::Gobo,
        "Speed" => Group::Speed,
        "Pan" => Group::Pan,
        "Tilt" => Group::Tilt,
        "Shutter" => Group::Shutter,
        "Prism" => Group::Prism,
        "Beam" => Group::Beam,
        "Effect" => Group::Effect,
        "Maintenance" => Group::Maintenance,
        "Nothing" => Group::Nothing,
        _ => return None,
    })
}

/// `QLCChannel::PrimaryColour`: cor primária do canal (`qlcchannel.h:305`);
/// discriminantes = RGB do C++.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum Colour {
    NoColour = 0x000000,
    Red = 0xFF0000,
    Green = 0x00FF00,
    Blue = 0x0000FF,
    Cyan = 0x00FFFF,
    Magenta = 0xFF00FF,
    Yellow = 0xFFFF00,
    Amber = 0xFF7E00,
    White = 0xFFFFFF,
    UV = 0x9400D3,
    Lime = 0xADFF2F,
    Indigo = 0x4B0082,
}

impl Colour {
    /// Nome no `.qxf`; `NoColour` não tem elemento `<Colour>`.
    pub fn as_str(self) -> Option<&'static str> {
        Some(match self {
            Self::NoColour => return None,
            Self::Red => "Red",
            Self::Green => "Green",
            Self::Blue => "Blue",
            Self::Cyan => "Cyan",
            Self::Magenta => "Magenta",
            Self::Yellow => "Yellow",
            Self::Amber => "Amber",
            Self::White => "White",
            Self::UV => "UV",
            Self::Lime => "Lime",
            Self::Indigo => "Indigo",
        })
    }
}

pub fn colour_from_name(name: &str) -> Option<Colour> {
    Some(match name {
        "Red" => Colour::Red,
        "Green" => Colour::Green,
        "Blue" => Colour::Blue,
        "Cyan" => Colour::Cyan,
        "Magenta" => Colour::Magenta,
        "Yellow" => Colour::Yellow,
        "Amber" => Colour::Amber,
        "White" => Colour::White,
        "UV" => Colour::UV,
        "Lime" => Colour::Lime,
        "Indigo" => Colour::Indigo,
        _ => return None,
    })
}

/// Uma entrada de `PRESETS`.
///
/// `name` é o identificador do enum C++ — o mesmo texto do atributo
/// `Preset` do `.qxf` e aceito por `QLCChannel::stringToPreset`.
/// `channel_name` é o nome atribuído por `setPreset` a um canal sem nome
/// (`prname`); `control_byte` verdadeiro = `ControlByte::LSB` (variantes "Fine").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Preset {
    pub name: &'static str,
    pub group: Group,
    pub colour: Option<Colour>,
    pub control_byte: bool,
    pub channel_name: &'static str,
}

/// Só encurta as linhas da tabela; `lsb` = `ControlByte::LSB` do C++.
const fn row(
    name: &'static str,
    group: Group,
    colour: Option<Colour>,
    lsb: bool,
    channel_name: &'static str,
) -> Preset {
    Preset {
        name,
        group,
        colour,
        control_byte: lsb,
        channel_name,
    }
}

/// Presets tratados por `setPreset`, na ordem do `switch` (== ordem do enum
/// C++). Fora da tabela: `Custom` (retorna antes do `switch`) e `LastPreset`
/// (sentinela, sem `case`).
// Uma linha por preset, para conferir contra o C++; `cargo fmt` quebraria cada
// linha em 7.
#[rustfmt::skip]
pub const PRESETS: &[Preset] = &[
    row("IntensityMasterDimmer", Group::Intensity, None, false, "Master dimmer"),
    row("IntensityMasterDimmerFine", Group::Intensity, None, true, "Master dimmer fine"),
    row("IntensityDimmer", Group::Intensity, None, false, "Dimmer"),
    row("IntensityDimmerFine", Group::Intensity, None, true, "Dimmer fine"),
    row("IntensityRed", Group::Intensity, Some(Colour::Red), false, "Red"),
    row("IntensityRedFine", Group::Intensity, Some(Colour::Red), true, "Red fine"),
    row("IntensityGreen", Group::Intensity, Some(Colour::Green), false, "Green"),
    row("IntensityGreenFine", Group::Intensity, Some(Colour::Green), true, "Green fine"),
    row("IntensityBlue", Group::Intensity, Some(Colour::Blue), false, "Blue"),
    row("IntensityBlueFine", Group::Intensity, Some(Colour::Blue), true, "Blue fine"),
    row("IntensityCyan", Group::Intensity, Some(Colour::Cyan), false, "Cyan"),
    row("IntensityCyanFine", Group::Intensity, Some(Colour::Cyan), true, "Cyan fine"),
    row("IntensityMagenta", Group::Intensity, Some(Colour::Magenta), false, "Magenta"),
    row("IntensityMagentaFine", Group::Intensity, Some(Colour::Magenta), true, "Magenta fine"),
    row("IntensityYellow", Group::Intensity, Some(Colour::Yellow), false, "Yellow"),
    row("IntensityYellowFine", Group::Intensity, Some(Colour::Yellow), true, "Yellow fine"),
    row("IntensityAmber", Group::Intensity, Some(Colour::Amber), false, "Amber"),
    row("IntensityAmberFine", Group::Intensity, Some(Colour::Amber), true, "Amber fine"),
    row("IntensityWhite", Group::Intensity, Some(Colour::White), false, "White"),
    row("IntensityWhiteFine", Group::Intensity, Some(Colour::White), true, "White fine"),
    row("IntensityUV", Group::Intensity, Some(Colour::UV), false, "UV"),
    row("IntensityUVFine", Group::Intensity, Some(Colour::UV), true, "UV fine"),
    row("IntensityIndigo", Group::Intensity, Some(Colour::Indigo), false, "Indigo"),
    row("IntensityIndigoFine", Group::Intensity, Some(Colour::Indigo), true, "Indigo fine"),
    row("IntensityLime", Group::Intensity, Some(Colour::Lime), false, "Lime"),
    row("IntensityLimeFine", Group::Intensity, Some(Colour::Lime), true, "Lime fine"),
    // Hue/Saturation/Lightness/Value: `col = ...` está comentado no C++ (sem cor).
    row("IntensityHue", Group::Intensity, None, false, "Hue"),
    row("IntensityHueFine", Group::Intensity, None, true, "Hue fine"),
    row("IntensitySaturation", Group::Intensity, None, false, "Saturation"),
    row("IntensitySaturationFine", Group::Intensity, None, true, "Saturation fine"),
    row("IntensityLightness", Group::Intensity, None, false, "Lightness"),
    row("IntensityLightnessFine", Group::Intensity, None, true, "Lightness fine"),
    row("IntensityValue", Group::Intensity, None, false, "Value"),
    row("IntensityValueFine", Group::Intensity, None, true, "Value fine"),
    row("PositionPan", Group::Pan, None, false, "Pan"),
    row("PositionPanFine", Group::Pan, None, true, "Pan fine"),
    row("PositionTilt", Group::Tilt, None, false, "Tilt"),
    row("PositionTiltFine", Group::Tilt, None, true, "Tilt fine"),
    row("PositionXAxis", Group::Pan, None, false, "X Axis"),
    row("PositionYAxis", Group::Tilt, None, false, "Y Axis"),
    row("SpeedPanSlowFast", Group::Speed, None, false, "Pan speed"),
    row("SpeedPanFastSlow", Group::Speed, None, false, "Pan speed"),
    row("SpeedTiltSlowFast", Group::Speed, None, false, "Tilt speed"),
    row("SpeedTiltFastSlow", Group::Speed, None, false, "Tilt speed"),
    row("SpeedPanTiltSlowFast", Group::Speed, None, false, "Pan/Tilt speed"),
    row("SpeedPanTiltFastSlow", Group::Speed, None, false, "Pan/Tilt speed"),
    row("ColorMacro", Group::Colour, None, false, "Color macro"),
    row("ColorWheel", Group::Colour, None, false, "Color wheel"),
    row("ColorWheelFine", Group::Colour, None, true, "Color wheel fine"),
    row("ColorRGBMixer", Group::Colour, None, false, "RGB mixer"),
    row("ColorCTOMixer", Group::Colour, None, false, "CTO mixer"),
    row("ColorCTCMixer", Group::Colour, None, false, "CTC mixer"),
    row("ColorCTBMixer", Group::Colour, None, false, "CTB mixer"),
    row("GoboWheel", Group::Gobo, None, false, "Gobo wheel"),
    row("GoboWheelFine", Group::Gobo, None, true, "Gobo wheel fine"),
    row("GoboIndex", Group::Gobo, None, false, "Gobo index"),
    row("GoboIndexFine", Group::Gobo, None, true, "Gobo index fine"),
    row("ShutterStrobeSlowFast", Group::Shutter, None, false, "Strobe"),
    row("ShutterStrobeFastSlow", Group::Shutter, None, false, "Strobe"),
    row("ShutterIrisMinToMax", Group::Shutter, None, false, "Iris"),
    row("ShutterIrisMaxToMin", Group::Shutter, None, false, "Iris"),
    row("ShutterIrisFine", Group::Shutter, None, true, "Iris fine"),
    row("BeamFocusNearFar", Group::Beam, None, false, "Focus"),
    row("BeamFocusFarNear", Group::Beam, None, false, "Focus"),
    row("BeamFocusFine", Group::Beam, None, true, "Focus fine"),
    row("BeamZoomSmallBig", Group::Beam, None, false, "Zoom"),
    row("BeamZoomBigSmall", Group::Beam, None, false, "Zoom"),
    row("BeamZoomFine", Group::Beam, None, true, "Zoom fine"),
    row("PrismRotationSlowFast", Group::Prism, None, false, "Prism rotation"),
    row("PrismRotationFastSlow", Group::Prism, None, false, "Prism rotation"),
    row("NoFunction", Group::Nothing, None, false, "No function"),
];

/// Busca por nome exato (identificador do enum C++, como no atributo `Preset`).
pub fn preset(name: &str) -> Option<&'static Preset> {
    PRESETS.iter().find(|preset| preset.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tabela_completa_e_sem_duplicatas() {
        assert_eq!(PRESETS.len(), 71);
        for (index, preset) in PRESETS.iter().enumerate() {
            assert!(
                !PRESETS[..index]
                    .iter()
                    .any(|other| other.name == preset.name),
                "preset duplicado: {}",
                preset.name
            );
        }
    }

    #[test]
    fn intensidades_rgbw() {
        for (name, colour) in [
            ("IntensityRed", Colour::Red),
            ("IntensityGreen", Colour::Green),
            ("IntensityBlue", Colour::Blue),
            ("IntensityWhite", Colour::White),
        ] {
            let found = preset(name).expect("preset existe no catálogo");
            assert_eq!(found.group, Group::Intensity);
            assert_eq!(found.colour, Some(colour));
            assert!(!found.control_byte);
        }
        assert_eq!(
            preset("IntensityWhiteFine").unwrap().colour,
            Some(Colour::White)
        );
        assert!(preset("IntensityWhiteFine").unwrap().control_byte);
    }

    #[test]
    fn presets_conhecidos() {
        let dimmer = preset("IntensityMasterDimmer").unwrap();
        assert_eq!((dimmer.group, dimmer.colour), (Group::Intensity, None));
        assert_eq!(dimmer.channel_name, "Master dimmer");

        let pan = preset("PositionPan").unwrap();
        assert_eq!(
            (pan.group, pan.colour, pan.control_byte),
            (Group::Pan, None, false)
        );

        let cto = preset("ColorCTOMixer").unwrap();
        assert_eq!((cto.group, cto.channel_name), (Group::Colour, "CTO mixer"));

        let hue = preset("IntensityHue").unwrap();
        assert_eq!(hue.colour, None); // `col = Hue` comentado no C++
        assert_eq!(hue.channel_name, "Hue");

        let no_function = preset("NoFunction").unwrap();
        assert_eq!(
            (no_function.group, no_function.channel_name),
            (Group::Nothing, "No function")
        );
    }

    #[test]
    fn nome_desconhecido() {
        assert!(preset("Foo").is_none());
        assert!(preset("").is_none());
        assert!(preset("intensityred").is_none()); // exato, sensível a caixa
    }

    #[test]
    fn apenas_variantes_fine_usam_lsb() {
        for preset in PRESETS {
            assert_eq!(
                preset.control_byte,
                preset.name.ends_with("Fine"),
                "control byte inesperado em {}",
                preset.name
            );
        }
    }
}
