//! Layout da Virtual Console para a UI (spec 06 §4): árvore **achatada** (o pai
//! por `id`) com geometria, aparência e os atributos que a operação usa. O
//! engine segue dono da semântica; aqui é só o desenho — as consultas devolvem
//! este layout e a UI casa por `id` com os eventos de estado.

use openlights_engine::xml::Element;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WidgetInfo {
    pub id: u32,
    /// `frame` | `soloframe` | `button` | `slider` | `speeddial` | `label` | `other`
    pub kind: String,
    pub caption: String,
    /// Id do frame pai (`None` = direto na raiz da VC).
    pub parent: Option<u32>,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub visible: bool,
    pub frame_style: String,
    pub background: String,
    pub foreground: String,
    pub font: String,
    /// Botão: `toggle` | `flash` | `blackout` | `stop_all`.
    pub action: Option<String>,
    /// Botão/Slider(Playback)/SpeedDial: função controlada.
    pub function: Option<u32>,
    /// Slider: `level` | `playback` | `submaster` | `global_transition`.
    pub slider_mode: Option<String>,
    /// Slider: `slider` | `knob`; SpeedDial: `dial`.
    pub widget_style: Option<String>,
    pub inverted: Option<bool>,
    pub low_limit: Option<u8>,
    pub high_limit: Option<u8>,
    /// Frame: páginas e a página corrente do arquivo.
    pub pages: Option<u32>,
    pub page: Option<u32>,
    pub disabled: Option<bool>,
    pub allow_children: Option<bool>,
    pub show_header: Option<bool>,
    /// Atalho de teclado do widget (a UI decide quais ações oferecer).
    pub key: Option<String>,
    /// Presets do SpeedDial (`id`, nome, factor).
    pub presets: Vec<PresetInfo>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PresetInfo {
    pub id: u32,
    pub name: String,
    pub factor: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct VcLayout {
    pub width: u32,
    pub height: u32,
    pub widgets: Vec<WidgetInfo>,
}

/// Lê a VC do `.qxw` (o elemento `<VirtualConsole>` cru do `Workspace`).
pub fn parse(virtual_console: &Element) -> VcLayout {
    let mut widgets = Vec::new();
    let mut layout = VcLayout {
        width: 1920,
        height: 1080,
        widgets: Vec::new(),
    };
    if let Some(properties) = virtual_console.child("Properties") {
        if let Some(size) = properties.child("Size") {
            layout.width = attr_u32(size, "Width").unwrap_or(layout.width);
            layout.height = attr_u32(size, "Height").unwrap_or(layout.height);
        }
    }
    for child in virtual_console.children_named("Frame") {
        // O frame raiz (sem `ID`) é a tela da VC: os filhos dele são o nível 0.
        if child.attr("ID").is_none() {
            for grand_child in &child.children {
                if let openlights_engine::xml::Node::Element(element) = grand_child {
                    parse_widget(element, None, &mut widgets);
                }
            }
            continue;
        }
        parse_widget(child, None, &mut widgets);
    }
    for child in &virtual_console.children {
        if let openlights_engine::xml::Node::Element(element) = child {
            let name = element.name.as_str();
            if name == "Frame" || name == "Properties" {
                continue;
            }
            // Widgets diretos na raiz (sem frame).
            parse_widget(element, None, &mut widgets);
        }
    }
    layout.widgets = widgets;
    layout
}

fn parse_widget(element: &Element, parent: Option<u32>, out: &mut Vec<WidgetInfo>) {
    let id = match attr_u32(element, "ID") {
        Some(id) => id,
        None => return, // sem ID não é widget operável
    };
    let kind = match element.name.as_str() {
        "Frame" => "frame",
        "SoloFrame" => "soloframe",
        "Button" => "button",
        "Slider" => "slider",
        "SpeedDial" => "speeddial",
        "Label" => "label",
        _ => "other",
    }
    .to_string();

    let window = element.child("WindowState");
    let appearance = element.child("Appearance");
    let action = element
        .child("Action")
        .map(|action| {
            action
                .text()
                .trim()
                .to_lowercase()
                .replace("stopall", "stop_all")
        })
        .filter(|action| !action.is_empty());
    let slider_mode = element
        .child("SliderMode")
        .map(|mode| {
            mode.text()
                .trim()
                .to_lowercase()
                .replace("globaltransition", "global_transition")
        })
        .filter(|mode| !mode.is_empty() && mode != "undefined");
    let level = element.child("Level");
    let multipage = element.child("Multipage");
    let presets = element
        .children_named("Preset")
        .map(|preset| PresetInfo {
            id: attr_u32(preset, "ID").unwrap_or(0),
            name: preset
                .child("Name")
                .map(|name| name.text().trim().to_string())
                .unwrap_or_default(),
            factor: preset
                .attr("Factor")
                .and_then(|factor| factor.parse().ok())
                .unwrap_or(0),
        })
        .collect();

    let widget = WidgetInfo {
        id,
        kind: kind.clone(),
        caption: element.attr("Caption").unwrap_or_default().to_string(),
        parent,
        x: window.and_then(|w| attr_i32(w, "X")).unwrap_or(0),
        y: window.and_then(|w| attr_i32(w, "Y")).unwrap_or(0),
        width: window.and_then(|w| attr_i32(w, "Width")).unwrap_or(0),
        height: window.and_then(|w| attr_i32(w, "Height")).unwrap_or(0),
        visible: window
            .and_then(|w| w.attr("Visible"))
            .map(|visible| visible.eq_ignore_ascii_case("true"))
            .unwrap_or(true),
        frame_style: appearance_text(appearance, "FrameStyle"),
        background: appearance_text(appearance, "BackgroundColor"),
        foreground: appearance_text(appearance, "ForegroundColor"),
        font: appearance_text(appearance, "Font"),
        action,
        // Botão usa `<Function ID>`; SpeedDial usa o texto (`<Function>4</Function>`).
        function: element
            .child("Function")
            .and_then(|function| {
                attr_u32(function, "ID").or_else(|| function.text().trim().parse().ok())
            })
            .or_else(|| {
                element
                    .child("Playback")
                    .and_then(|playback| playback.child("Function"))
                    .and_then(|function| function.text().trim().parse().ok())
            }),
        slider_mode,
        widget_style: element
            .attr("WidgetStyle")
            .map(|style| style.to_lowercase())
            .or_else(|| (kind == "speeddial").then(|| "dial".to_string())),
        inverted: element
            .attr("InvertedAppearance")
            .map(|value| value.eq_ignore_ascii_case("true")),
        low_limit: level
            .and_then(|level| attr_u32(level, "LowLimit"))
            .map(|v| v as u8),
        high_limit: level
            .and_then(|level| attr_u32(level, "HighLimit"))
            .map(|v| v as u8),
        pages: multipage
            .and_then(|multipage| attr_u32(multipage, "PagesNum"))
            .map(|pages| pages.max(1)),
        page: multipage.and_then(|multipage| attr_u32(multipage, "CurrentPage")),
        disabled: element
            .child("Disabled")
            .map(|disabled| disabled.text().trim() == "True"),
        allow_children: element
            .child("AllowChildren")
            .map(|allow| allow.text().trim() == "True"),
        show_header: element
            .child("ShowHeader")
            .map(|show| show.text().trim() == "True"),
        key: element
            .child("Key")
            .map(|key| key.text().trim().to_string())
            .filter(|key| !key.is_empty()),
        presets,
    };
    let is_frame = kind == "frame" || kind == "soloframe";
    out.push(widget);

    if is_frame {
        for child in &element.children {
            if let openlights_engine::xml::Node::Element(child) = child {
                parse_widget(child, Some(id), out);
            }
        }
    }
}

fn appearance_text(appearance: Option<&Element>, child: &str) -> String {
    appearance
        .and_then(|appearance| appearance.child(child))
        .map(|element| element.text().trim().to_string())
        .unwrap_or_else(|| "Default".to_string())
}

fn attr_u32(element: &Element, name: &str) -> Option<u32> {
    element.attr(name).and_then(|value| value.parse().ok())
}

fn attr_i32(element: &Element, name: &str) -> Option<i32> {
    element.attr(name).and_then(|value| value.parse().ok())
}

#[cfg(test)]
mod tests {
    use super::*;
    use openlights_engine::workspace::Workspace;

    const LEGACY: &str = include_str!("../../engine/testdata/Legacy.qxw");

    #[test]
    fn parses_legacy_vc_tree() {
        let workspace = Workspace::load(LEGACY).unwrap();
        let layout = parse(workspace.virtual_console.as_ref().unwrap());
        assert_eq!((layout.width, layout.height), (1920, 1080));
        // 18 botões + 3 dials + 2 frames + 1 slider (o frame raiz sem ID é a tela).
        assert_eq!(layout.widgets.len(), 24);

        let frame0 = layout.widgets.iter().find(|w| w.id == 0).unwrap();
        assert_eq!(frame0.kind, "frame");
        assert_eq!(frame0.parent, None);
        assert_eq!(
            (frame0.x, frame0.y, frame0.width, frame0.height),
            (0, 80, 320, 240)
        );

        let button1 = layout.widgets.iter().find(|w| w.id == 1).unwrap();
        assert_eq!(button1.kind, "button");
        assert_eq!(button1.parent, Some(0));
        assert_eq!(button1.caption, "White pulse");
        assert_eq!(button1.action.as_deref(), Some("flash"));
        assert_eq!(button1.function, Some(15));
        assert_eq!((button1.x, button1.width), (0, 80));

        let dial = layout.widgets.iter().find(|w| w.id == 9).unwrap();
        assert_eq!(dial.kind, "speeddial");
        assert_eq!(dial.function, Some(4)); // o dial controla a matriz
        assert_eq!(dial.presets.len(), 6);
        assert_eq!(dial.presets[1].name, "2x");
        assert_eq!(dial.presets[1].factor, 2);

        let slider = layout.widgets.iter().find(|w| w.id == 10).unwrap();
        assert_eq!(slider.slider_mode.as_deref(), Some("global_transition"));
        assert_eq!(slider.low_limit, Some(0));
        assert_eq!(slider.high_limit, Some(255));

        // Todos os widgets têm geometria (a UI posiciona).
        assert!(layout.widgets.iter().all(|w| w.width > 0 && w.height > 0));
    }
}
