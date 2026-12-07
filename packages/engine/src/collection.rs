//! Collection — agrupa funções e as inicia em ordem (`collection.cpp:287-322`).
//! O fader da primeira função fica **antes** na lista do universo (importa para
//! o `Subtractive` do RGBMatrix).

use crate::xml::Element;

#[derive(Debug, Clone)]
pub struct Collection {
    pub id: u32,
    pub name: String,
    /// Ids das funções, na ordem do `<Step Number>`.
    pub steps: Vec<u32>,
}

impl Collection {
    pub fn from_element(element: &Element) -> Option<Self> {
        let id = element.attr("ID").and_then(|value| value.parse().ok())?;
        let steps = element
            .children_named("Step")
            .filter_map(|step| step.text().trim().parse().ok())
            .collect();
        Some(Self {
            id,
            name: element.attr("Name").unwrap_or_default().to_string(),
            steps,
        })
    }
}
