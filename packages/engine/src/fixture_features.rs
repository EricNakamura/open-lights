//! Modelo de **atributos** do console (inspirado no grandMA3): cada canal
//! controlável do `.qxf` vira um atributo de um **grupo de feature**; o
//! programmer monta uma página por grupo (Dimmer, Position, Color, …).
//!
//! A identidade do atributo sai do **preset QLC+** do canal, colapsando as
//! variantes de direção (ex.: `BeamZoomSmallBig` e `BeamZoomBigSmall` são o
//! mesmo atributo `Zoom`; a direção vira `inverted` no `ChannelInfo`) e os
//! aliases (`PositionXAxis` → `Pan`). Canais sem preset caem no nome e, por
//! último, no `Group` do canal.

/// Grupo de feature = **aba** do programmer (ordem de exibição).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FeatureGroup {
    Dimmer,
    Position,
    Gobo,
    Color,
    Beam,
    Focus,
    Control,
    Shapers,
    Video,
}

impl FeatureGroup {
    /// Nome estável do protocolo (`"Dimmer"`, `"Position"`, …).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Dimmer => "Dimmer",
            Self::Position => "Position",
            Self::Gobo => "Gobo",
            Self::Color => "Color",
            Self::Beam => "Beam",
            Self::Focus => "Focus",
            Self::Control => "Control",
            Self::Shapers => "Shapers",
            Self::Video => "Video",
        }
    }

    /// Ordem das abas no drawer.
    pub const ORDER: [FeatureGroup; 9] = [
        Self::Dimmer,
        Self::Position,
        Self::Color,
        Self::Gobo,
        Self::Beam,
        Self::Focus,
        Self::Control,
        Self::Shapers,
        Self::Video,
    ];

    pub fn index(self) -> usize {
        Self::ORDER.iter().position(|order| *order == self).unwrap_or(0)
    }
}

/// Unidade que o operador vê no encoder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttributeUnit {
    /// 0,0–100,0 %.
    Percent,
    /// Graus (só Pan/Tilt; o curso vem de `PanMax`/`TiltMax`).
    Degrees,
}

/// Atributo controlável — uma identidade por parâmetro físico, não por canal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Attribute {
    MasterDimmer,
    Dimmer,
    Strobe,
    Iris,
    Pan,
    Tilt,
    Red,
    Green,
    Blue,
    Cyan,
    Magenta,
    Yellow,
    White,
    Amber,
    Uv,
    Lime,
    Indigo,
    Hue,
    Saturation,
    Lightness,
    Value,
    ColorWheel,
    ColorMacro,
    ColorMixer,
    Cto,
    Ctc,
    Ctb,
    GoboWheel,
    GoboIndex,
    Zoom,
    PrismRotation,
    Focus,
    PanSpeed,
    TiltSpeed,
    PanTiltSpeed,
}

impl Attribute {
    /// Preset QLC+ → atributo; `None` para `NoFunction`/desconhecido.
    /// As variantes `*Fine` mapeiam para o **mesmo** atributo (são o LSB).
    pub fn from_preset(preset: &str) -> Option<Self> {
        let preset = preset.strip_suffix("Fine").unwrap_or(preset);
        Some(match preset {
            "IntensityMasterDimmer" => Self::MasterDimmer,
            "IntensityDimmer" => Self::Dimmer,
            "IntensityRed" => Self::Red,
            "IntensityGreen" => Self::Green,
            "IntensityBlue" => Self::Blue,
            "IntensityCyan" => Self::Cyan,
            "IntensityMagenta" => Self::Magenta,
            "IntensityYellow" => Self::Yellow,
            "IntensityWhite" => Self::White,
            "IntensityAmber" => Self::Amber,
            "IntensityUV" => Self::Uv,
            "IntensityLime" => Self::Lime,
            "IntensityIndigo" => Self::Indigo,
            "IntensityHue" => Self::Hue,
            "IntensitySaturation" => Self::Saturation,
            "IntensityLightness" => Self::Lightness,
            "IntensityValue" => Self::Value,
            "PositionPan" | "PositionXAxis" => Self::Pan,
            "PositionTilt" | "PositionYAxis" => Self::Tilt,
            "ColorMacro" => Self::ColorMacro,
            "ColorWheel" => Self::ColorWheel,
            "ColorRGBMixer" => Self::ColorMixer,
            "ColorCTOMixer" => Self::Cto,
            "ColorCTCMixer" => Self::Ctc,
            "ColorCTBMixer" => Self::Ctb,
            "GoboWheel" => Self::GoboWheel,
            "GoboIndex" => Self::GoboIndex,
            "ShutterStrobeSlowFast" | "ShutterStrobeFastSlow" => Self::Strobe,
            "ShutterIrisMinToMax" | "ShutterIrisMaxToMin" => Self::Iris,
            "BeamFocusNearFar" | "BeamFocusFarNear" => Self::Focus,
            "BeamZoomSmallBig" | "BeamZoomBigSmall" => Self::Zoom,
            "PrismRotationSlowFast" | "PrismRotationFastSlow" => Self::PrismRotation,
            "SpeedPanSlowFast" | "SpeedPanFastSlow" => Self::PanSpeed,
            "SpeedTiltSlowFast" | "SpeedTiltFastSlow" => Self::TiltSpeed,
            "SpeedPanTiltSlowFast" | "SpeedPanTiltFastSlow" => Self::PanTiltSpeed,
            _ => return None,
        })
    }

    /// Direção invertida no DMX pelas variantes `FastSlow`/`BigSmall`/
    /// `MaxToMin`/`FarNear`: o encoder mostra a semântica física (0 % = lento/
    /// estreito/near), não o valor do fio.
    pub fn inverted_preset(preset: &str) -> bool {
        matches!(
            preset,
            "ShutterStrobeFastSlow"
                | "ShutterIrisMaxToMin"
                | "BeamFocusFarNear"
                | "BeamZoomBigSmall"
                | "PrismRotationFastSlow"
                | "SpeedPanFastSlow"
                | "SpeedTiltFastSlow"
                | "SpeedPanTiltFastSlow"
        )
    }

    pub fn feature_group(self) -> FeatureGroup {
        match self {
            Self::MasterDimmer | Self::Dimmer | Self::Strobe | Self::Iris => FeatureGroup::Dimmer,
            Self::Pan | Self::Tilt => FeatureGroup::Position,
            Self::Red
            | Self::Green
            | Self::Blue
            | Self::Cyan
            | Self::Magenta
            | Self::Yellow
            | Self::White
            | Self::Amber
            | Self::Uv
            | Self::Lime
            | Self::Indigo
            | Self::Hue
            | Self::Saturation
            | Self::Lightness
            | Self::Value
            | Self::ColorWheel
            | Self::ColorMacro
            | Self::ColorMixer
            | Self::Cto
            | Self::Ctc
            | Self::Ctb => FeatureGroup::Color,
            Self::GoboWheel | Self::GoboIndex => FeatureGroup::Gobo,
            Self::Zoom | Self::PrismRotation => FeatureGroup::Beam,
            Self::Focus => FeatureGroup::Focus,
            Self::PanSpeed | Self::TiltSpeed | Self::PanTiltSpeed => FeatureGroup::Control,
        }
    }

    /// Rótulo do encoder (página do drawer).
    pub fn label(self) -> &'static str {
        match self {
            Self::MasterDimmer => "Master dimmer",
            Self::Dimmer => "Dimmer",
            Self::Strobe => "Shutter/Strobe",
            Self::Iris => "Iris",
            Self::Pan => "Pan",
            Self::Tilt => "Tilt",
            Self::Red => "Red",
            Self::Green => "Green",
            Self::Blue => "Blue",
            Self::Cyan => "Cyan",
            Self::Magenta => "Magenta",
            Self::Yellow => "Yellow",
            Self::White => "White",
            Self::Amber => "Amber",
            Self::Uv => "UV",
            Self::Lime => "Lime",
            Self::Indigo => "Indigo",
            Self::Hue => "Hue",
            Self::Saturation => "Saturation",
            Self::Lightness => "Lightness",
            Self::Value => "Value",
            Self::ColorWheel => "Color wheel",
            Self::ColorMacro => "Color macro",
            Self::ColorMixer => "Color mixer",
            Self::Cto => "CTO",
            Self::Ctc => "CTC",
            Self::Ctb => "CTB",
            Self::GoboWheel => "Gobo wheel",
            Self::GoboIndex => "Gobo index",
            Self::Zoom => "Zoom",
            Self::PrismRotation => "Prism rotation",
            Self::Focus => "Focus",
            Self::PanSpeed => "Pan speed",
            Self::TiltSpeed => "Tilt speed",
            Self::PanTiltSpeed => "Pan/Tilt speed",
        }
    }

    /// Identificador estável do protocolo (o rótulo em `CamelCase`).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::MasterDimmer => "MasterDimmer",
            Self::Dimmer => "Dimmer",
            Self::Strobe => "Strobe",
            Self::Iris => "Iris",
            Self::Pan => "Pan",
            Self::Tilt => "Tilt",
            Self::Red => "Red",
            Self::Green => "Green",
            Self::Blue => "Blue",
            Self::Cyan => "Cyan",
            Self::Magenta => "Magenta",
            Self::Yellow => "Yellow",
            Self::White => "White",
            Self::Amber => "Amber",
            Self::Uv => "UV",
            Self::Lime => "Lime",
            Self::Indigo => "Indigo",
            Self::Hue => "Hue",
            Self::Saturation => "Saturation",
            Self::Lightness => "Lightness",
            Self::Value => "Value",
            Self::ColorWheel => "ColorWheel",
            Self::ColorMacro => "ColorMacro",
            Self::ColorMixer => "ColorMixer",
            Self::Cto => "CTO",
            Self::Ctc => "CTC",
            Self::Ctb => "CTB",
            Self::GoboWheel => "GoboWheel",
            Self::GoboIndex => "GoboIndex",
            Self::Zoom => "Zoom",
            Self::PrismRotation => "PrismRotation",
            Self::Focus => "Focus",
            Self::PanSpeed => "PanSpeed",
            Self::TiltSpeed => "TiltSpeed",
            Self::PanTiltSpeed => "PanTiltSpeed",
        }
    }

    /// Identificador do protocolo → atributo (`"Pan"`, `"Dimmer"`, `"UV"`).
    pub fn from_id(id: &str) -> Option<Self> {
        const ALL: [Attribute; 35] = [
            Attribute::MasterDimmer,
            Attribute::Dimmer,
            Attribute::Strobe,
            Attribute::Iris,
            Attribute::Pan,
            Attribute::Tilt,
            Attribute::Red,
            Attribute::Green,
            Attribute::Blue,
            Attribute::Cyan,
            Attribute::Magenta,
            Attribute::Yellow,
            Attribute::White,
            Attribute::Amber,
            Attribute::Uv,
            Attribute::Lime,
            Attribute::Indigo,
            Attribute::Hue,
            Attribute::Saturation,
            Attribute::Lightness,
            Attribute::Value,
            Attribute::ColorWheel,
            Attribute::ColorMacro,
            Attribute::ColorMixer,
            Attribute::Cto,
            Attribute::Ctc,
            Attribute::Ctb,
            Attribute::GoboWheel,
            Attribute::GoboIndex,
            Attribute::Zoom,
            Attribute::PrismRotation,
            Attribute::Focus,
            Attribute::PanSpeed,
            Attribute::TiltSpeed,
            Attribute::PanTiltSpeed,
        ];
        ALL.iter().copied().find(|attribute| attribute.as_str() == id)
    }

    pub fn unit(self) -> AttributeUnit {
        match self {
            Self::Pan | Self::Tilt => AttributeUnit::Degrees,
            _ => AttributeUnit::Percent,
        }
    }

    /// Ordem dentro da página (posição física/tipográfica).
    pub fn index(self) -> usize {
        // Pan/Tilt, depois cor (RGB→CMY→W/A/UV→Hue…), etc.
        const ORDER: [Attribute; 35] = [
            Attribute::MasterDimmer,
            Attribute::Dimmer,
            Attribute::Strobe,
            Attribute::Iris,
            Attribute::Pan,
            Attribute::Tilt,
            Attribute::Red,
            Attribute::Green,
            Attribute::Blue,
            Attribute::White,
            Attribute::Amber,
            Attribute::Uv,
            Attribute::Cyan,
            Attribute::Magenta,
            Attribute::Yellow,
            Attribute::Lime,
            Attribute::Indigo,
            Attribute::Hue,
            Attribute::Saturation,
            Attribute::Lightness,
            Attribute::Value,
            Attribute::ColorWheel,
            Attribute::ColorMacro,
            Attribute::ColorMixer,
            Attribute::Cto,
            Attribute::Ctc,
            Attribute::Ctb,
            Attribute::GoboWheel,
            Attribute::GoboIndex,
            Attribute::Zoom,
            Attribute::PrismRotation,
            Attribute::Focus,
            Attribute::PanSpeed,
            Attribute::TiltSpeed,
            Attribute::PanTiltSpeed,
        ];
        ORDER.iter().position(|order| *order == self).unwrap_or(0)
    }
}

/// Página de atributos pronta para o protocolo/UI (só a seleção).
#[derive(Debug, Clone, PartialEq)]
pub struct AttributePageValues {
    pub group: FeatureGroup,
    pub attributes: Vec<AttributeValues>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AttributeValues {
    pub attribute: Attribute,
    /// Máximo da unidade (360/540/270 em graus; 100 em %).
    pub max: f64,
    /// `(fixture, head, valor na unidade do encoder)`.
    pub values: Vec<(u32, u32, f64)>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_collapse_direction_and_aliases() {
        assert_eq!(Attribute::from_preset("BeamZoomSmallBig"), Some(Attribute::Zoom));
        assert_eq!(Attribute::from_preset("BeamZoomBigSmall"), Some(Attribute::Zoom));
        assert!(Attribute::inverted_preset("BeamZoomBigSmall"));
        assert!(!Attribute::inverted_preset("BeamZoomSmallBig"));
        assert_eq!(Attribute::from_preset("PositionXAxis"), Some(Attribute::Pan));
        assert_eq!(Attribute::from_preset("PositionYAxis"), Some(Attribute::Tilt));
        assert_eq!(
            Attribute::from_preset("ShutterStrobeFastSlow"),
            Some(Attribute::Strobe)
        );
        assert_eq!(Attribute::from_preset("NoFunction"), None);
        assert_eq!(Attribute::from_preset("IntensityRedFine"), Some(Attribute::Red));
        assert_eq!(Attribute::from_preset("PositionPanFine"), Some(Attribute::Pan));
    }

    #[test]
    fn groups_units_and_order() {
        assert_eq!(Attribute::Dimmer.feature_group(), FeatureGroup::Dimmer);
        assert_eq!(Attribute::Strobe.feature_group(), FeatureGroup::Dimmer);
        assert_eq!(Attribute::Zoom.feature_group(), FeatureGroup::Beam);
        assert_eq!(Attribute::Focus.feature_group(), FeatureGroup::Focus);
        assert_eq!(Attribute::Pan.unit(), AttributeUnit::Degrees);
        assert_eq!(Attribute::Dimmer.unit(), AttributeUnit::Percent);
        assert!(FeatureGroup::Dimmer.index() < FeatureGroup::Color.index());
        assert!(Attribute::Pan.index() < Attribute::Tilt.index());
    }
}
