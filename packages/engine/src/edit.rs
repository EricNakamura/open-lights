//! Edição de projeto (F2): mutações tipadas no `Workspace` que preservam o XML
//! como lido (R1/R5). O host aplica e reconstrói o runtime.
//!
//! Fora do v1.1: paletas, grupos de canais (preservados opacos), undo/redo,
//! clonagem de widgets com filhos.

use crate::workspace::{Function, FunctionKind, Workspace};
use crate::xml::{Element, Node};

#[derive(Debug, Clone, PartialEq)]
pub enum EditError {
    FunctionNotFound(u32),
    WrongKind { id: u32, expected: &'static str },
    Invalid(String),
}

impl std::fmt::Display for EditError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EditError::FunctionNotFound(id) => write!(formatter, "função {id} não existe"),
            EditError::WrongKind { id, expected } => {
                write!(formatter, "função {id} não é {expected}")
            }
            EditError::Invalid(reason) => write!(formatter, "edição inválida: {reason}"),
        }
    }
}

pub fn set_attr(element: &mut Element, name: &str, value: &str) {
    if let Some(pair) = element.attrs.iter_mut().find(|(key, _)| key == name) {
        pair.1 = value.to_string();
    } else {
        element.attrs.push((name.to_string(), value.to_string()));
    }
}

fn function_mut<'a>(
    workspace: &'a mut Workspace,
    id: u32,
    kind: FunctionKind,
    expected: &'static str,
) -> Result<&'a mut Function, EditError> {
    let function = workspace
        .engine
        .functions
        .iter_mut()
        .find(|function| function.id() == id)
        .ok_or(EditError::FunctionNotFound(id))?;
    if function.kind != kind {
        return Err(EditError::WrongKind { id, expected });
    }
    Ok(function)
}

/// Próximo ID livre de função (maior + 1, como o fork).
pub fn next_function_id(workspace: &Workspace) -> u32 {
    workspace
        .engine
        .functions
        .iter()
        .map(|function| function.id())
        .max()
        .map(|max| max + 1)
        .unwrap_or(0)
}

/// Nome único ("New Scene" → "New Scene 2"…) como o fork faz ao criar.
pub fn unique_name(workspace: &Workspace, base: &str) -> String {
    let names: Vec<&str> = workspace
        .engine
        .functions
        .iter()
        .filter_map(|function| function.element.attr("Name"))
        .collect();
    if !names.contains(&base) {
        return base.to_string();
    }
    for index in 2.. {
        let candidate = format!("{base} {index}");
        if !names.contains(&candidate.as_str()) {
            return candidate;
        }
    }
    unreachable!()
}

// ── Scene ──────────────────────────────────────────────────────────────────

pub fn scene_create(workspace: &mut Workspace, name: &str) -> u32 {
    let id = next_function_id(workspace);
    let name = if name.trim().is_empty() {
        unique_name(workspace, "New Scene")
    } else {
        name.to_string()
    };
    let mut element = Element::new("Function");
    element.attrs.push(("ID".into(), id.to_string()));
    element.attrs.push(("Type".into(), "Scene".into()));
    element.attrs.push(("Name".into(), name));
    let mut speed = Element::new("Speed");
    speed.attrs.push(("FadeIn".into(), "0".into()));
    speed.attrs.push(("FadeOut".into(), "0".into()));
    speed.attrs.push(("Duration".into(), "0".into()));
    element.children.push(Node::Element(speed));
    workspace.engine.functions.push(Function {
        element,
        kind: FunctionKind::Scene,
    });
    id
}

/// Apaga a função (as referências em widgets ficam como estão — o fork também
/// não limpa as referências na VC). A célula do console, porém, aponta para a
/// função: o slot fica vazio.
pub fn function_delete(workspace: &mut Workspace, id: u32) -> Result<(), EditError> {
    let before = workspace.engine.functions.len();
    workspace
        .engine
        .functions
        .retain(|function| function.id() != id);
    if workspace.engine.functions.len() == before {
        return Err(EditError::FunctionNotFound(id));
    }
    for page in &mut workspace.engine.console_pages {
        page.children.retain(|node| {
            !matches!(node, Node::Element(cell) if cell.name == "Cell" && cell_function(cell) == Some(id))
        });
    }
    if let Some(block) = &mut workspace.engine.console_faders {
        block.children.retain(|node| {
            !matches!(node, Node::Element(fader) if fader.name == "Fader" && fader.attr("Function").and_then(|value| value.parse::<u32>().ok()) == Some(id))
        });
        if !block
            .children
            .iter()
            .any(|node| matches!(node, Node::Element(fader) if fader.name == "Fader"))
        {
            workspace.engine.console_faders = None;
        }
    }
    Ok(())
}

pub fn function_rename(workspace: &mut Workspace, id: u32, name: &str) -> Result<(), EditError> {
    let function = workspace
        .engine
        .functions
        .iter_mut()
        .find(|function| function.id() == id)
        .ok_or(EditError::FunctionNotFound(id))?;
    let name = name.trim();
    if name.is_empty() {
        return Err(EditError::Invalid("nome vazio".into()));
    }
    set_attr(&mut function.element, "Name", name);
    Ok(())
}

/// `<Speed FadeIn/FadeOut/Duration>` da função (cria se faltar).
pub fn function_set_speed(
    workspace: &mut Workspace,
    id: u32,
    fade_in: Option<u32>,
    fade_out: Option<u32>,
    duration: Option<u32>,
) -> Result<(), EditError> {
    let function = workspace
        .engine
        .functions
        .iter_mut()
        .find(|function| function.id() == id)
        .ok_or(EditError::FunctionNotFound(id))?;
    let position = function
        .element
        .children
        .iter()
        .position(|node| matches!(node, Node::Element(element) if element.name == "Speed"));
    let index = match position {
        Some(index) => index,
        None => {
            function
                .element
                .children
                .push(Node::Element(Element::new("Speed")));
            function.element.children.len() - 1
        }
    };
    let Node::Element(speed) = &mut function.element.children[index] else {
        unreachable!()
    };
    if let Some(value) = fade_in {
        set_attr(speed, "FadeIn", &value.to_string());
    }
    if let Some(value) = fade_out {
        set_attr(speed, "FadeOut", &value.to_string());
    }
    if let Some(value) = duration {
        set_attr(speed, "Duration", &value.to_string());
    }
    Ok(())
}

/// `Scene::setValue`: grava o par `(canal, valor)` no `<FixtureVal>` da fixture
/// (cria o elemento e mantém os pares ordenados por canal, como o QMap do fork).
pub fn scene_set_value(
    workspace: &mut Workspace,
    id: u32,
    fixture: u32,
    channel: u32,
    value: u8,
) -> Result<(), EditError> {
    if channel > 511 {
        return Err(EditError::Invalid(format!(
            "canal {channel} fora do universo"
        )));
    }
    let function = function_mut(workspace, id, FunctionKind::Scene, "cena")?;
    let element = &mut function.element;

    let position = element.children.iter().position(|node| match node {
        Node::Element(child) if child.name == "FixtureVal" => {
            child.attr("ID").and_then(|v| v.parse::<u32>().ok()) == Some(fixture)
        }
        _ => false,
    });
    let index = match position {
        Some(index) => index,
        None => {
            let mut fixture_val = Element::new("FixtureVal");
            fixture_val.attrs.push(("ID".into(), fixture.to_string()));
            // Posição ordenada por fixture (como o fork grava).
            let mut insert = element.children.len();
            for (child_index, node) in element.children.iter().enumerate() {
                if let Node::Element(child) = node {
                    if child.name == "FixtureVal" {
                        let other = child
                            .attr("ID")
                            .and_then(|v| v.parse::<u32>().ok())
                            .unwrap_or(u32::MAX);
                        if other > fixture {
                            insert = child_index;
                            break;
                        }
                    }
                }
            }
            element.children.insert(insert, Node::Element(fixture_val));
            insert
        }
    };
    let Node::Element(fixture_val) = &mut element.children[index] else {
        unreachable!()
    };

    let mut pairs: Vec<(u32, u8)> = fixture_val
        .text()
        .split(',')
        .filter_map(|part| part.trim().parse::<u32>().ok())
        .collect::<Vec<u32>>()
        .chunks_exact(2)
        .map(|pair| (pair[0], pair[1] as u8))
        .collect();
    pairs.retain(|(existing, _)| *existing != channel);
    pairs.push((channel, value));
    pairs.sort_by_key(|(channel, _)| *channel);

    let text = pairs
        .iter()
        .map(|(channel, value)| format!("{channel},{value}"))
        .collect::<Vec<String>>()
        .join(",");
    fixture_val
        .children
        .retain(|node| matches!(node, Node::Element(_)));
    fixture_val.children.insert(0, Node::Text(text));
    Ok(())
}

/// Remove o par do canal; sem pares, o `<FixtureVal>` some (como o `m_values`).
pub fn scene_remove_value(
    workspace: &mut Workspace,
    id: u32,
    fixture: u32,
    channel: u32,
) -> Result<(), EditError> {
    let function = function_mut(workspace, id, FunctionKind::Scene, "cena")?;
    let element = &mut function.element;
    let Some(index) = element.children.iter().position(|node| match node {
        Node::Element(child) if child.name == "FixtureVal" => {
            child.attr("ID").and_then(|v| v.parse::<u32>().ok()) == Some(fixture)
        }
        _ => false,
    }) else {
        return Ok(());
    };
    let Node::Element(fixture_val) = &mut element.children[index] else {
        unreachable!()
    };
    let mut pairs: Vec<(u32, u8)> = fixture_val
        .text()
        .split(',')
        .filter_map(|part| part.trim().parse::<u32>().ok())
        .collect::<Vec<u32>>()
        .chunks_exact(2)
        .map(|pair| (pair[0], pair[1] as u8))
        .collect();
    pairs.retain(|(existing, _)| *existing != channel);
    if pairs.is_empty() {
        element.children.remove(index);
        return Ok(());
    }
    let text = pairs
        .iter()
        .map(|(channel, value)| format!("{channel},{value}"))
        .collect::<Vec<String>>()
        .join(",");
    fixture_val
        .children
        .retain(|node| matches!(node, Node::Element(_)));
    fixture_val.children.insert(0, Node::Text(text));
    Ok(())
}

/// Zera os valores da cena (issue 13): o STORE sobre célula ocupada reescreve a
/// cena vinculada sem criar outra — id, nome e `Speed` ficam.
pub fn scene_clear_values(workspace: &mut Workspace, id: u32) -> Result<(), EditError> {
    let function = function_mut(workspace, id, FunctionKind::Scene, "cena")?;
    function
        .element
        .children
        .retain(|node| !matches!(node, Node::Element(child) if child.name == "FixtureVal"));
    Ok(())
}

/// Substitui **todos** os valores da cena (wizard de cenas): o conjunto novo
/// vira a verdade — `FixtureVal`/`ChannelGroupsVal` antigos saem e os pares são
/// gravados por fixture/canal em ordem (R1). O `Speed` e o resto ficam.
pub fn scene_replace_values(
    workspace: &mut Workspace,
    id: u32,
    values: &[crate::scene::SceneValue],
) -> Result<(), EditError> {
    if let Some(value) = values.iter().find(|value| value.channel > 511) {
        return Err(EditError::Invalid(format!(
            "canal {} fora do universo",
            value.channel
        )));
    }
    let function = function_mut(workspace, id, FunctionKind::Scene, "cena")?;
    let element = &mut function.element;
    element.children.retain(|node| {
        !matches!(node, Node::Element(child) if child.name == "FixtureVal" || child.name == "ChannelGroupsVal")
    });
    let mut by_fixture: std::collections::BTreeMap<u32, std::collections::BTreeMap<u32, u8>> =
        std::collections::BTreeMap::new();
    for value in values {
        by_fixture
            .entry(value.fixture)
            .or_default()
            .insert(value.channel, value.value);
    }
    for (fixture, pairs) in by_fixture {
        let mut fixture_val = Element::new("FixtureVal");
        fixture_val.attrs.push(("ID".into(), fixture.to_string()));
        let text = pairs
            .iter()
            .map(|(channel, value)| format!("{channel},{value}"))
            .collect::<Vec<String>>()
            .join(",");
        fixture_val.children.push(Node::Text(text));
        element.children.push(Node::Element(fixture_val));
    }
    Ok(())
}

// ── Fixtures (patch) ───────────────────────────────────────────────────────

/// Adiciona uma fixture (ordem do arquivo define sobreposições: a primeira dona
/// do endereço vence, como o `Doc::addFixture` do fork). `channels` vem do modo
/// da definição (o host consulta o cache e resolve o erro se não existir).
#[allow(clippy::too_many_arguments)]
pub fn fixture_add(
    workspace: &mut Workspace,
    manufacturer: &str,
    model: &str,
    mode: &str,
    universe: u32,
    address: u32,
    name: &str,
    channels: u32,
) -> Result<u32, EditError> {
    if address > 511 {
        return Err(EditError::Invalid(format!(
            "endereço {address} fora do universo"
        )));
    }
    if channels == 0 || channels > 512 {
        return Err(EditError::Invalid(format!("{channels} canais")));
    }
    if manufacturer.trim().is_empty() || model.trim().is_empty() {
        return Err(EditError::Invalid("fabricante/modelo vazios".into()));
    }
    let id = workspace
        .engine
        .fixtures
        .iter()
        .map(|fixture| fixture.id())
        .max()
        .map(|max| max + 1)
        .unwrap_or(0);
    let name = if name.trim().is_empty() {
        format!("{} #{}", model.trim(), id + 1)
    } else {
        name.trim().to_string()
    };
    // Ordem de gravação do fork (`Fixture::saveXML`).
    let mut element = Element::new("Fixture");
    for (tag, text) in [
        ("Manufacturer", manufacturer.trim().to_string()),
        ("Model", model.trim().to_string()),
        ("Mode", mode.trim().to_string()),
        ("ID", id.to_string()),
        ("Name", name),
        ("Universe", universe.to_string()),
        ("Address", address.to_string()),
        ("Channels", channels.to_string()),
    ] {
        let mut child = Element::new(tag);
        child.children.push(Node::Text(text));
        element.children.push(Node::Element(child));
    }
    workspace
        .engine
        .fixtures
        .push(crate::workspace::Fixture { element });
    Ok(id)
}

/// Apaga a fixture e as referências dela: valores de cena (o fork ouve
/// `fixtureRemoved` em `Scene::slotFixtureRemoved`) e heads nos grupos.
pub fn fixture_delete(workspace: &mut Workspace, id: u32) -> Result<(), EditError> {
    let before = workspace.engine.fixtures.len();
    workspace
        .engine
        .fixtures
        .retain(|fixture| fixture.id() != id);
    if workspace.engine.fixtures.len() == before {
        return Err(EditError::FunctionNotFound(id));
    }
    for function in &mut workspace.engine.functions {
        if function.kind != FunctionKind::Scene {
            continue;
        }
        function.element.children.retain(|node| match node {
            Node::Element(child) if child.name == "FixtureVal" => {
                child.attr("ID").and_then(|v| v.parse::<u32>().ok()) != Some(id)
            }
            _ => true,
        });
    }
    for group in &mut workspace.engine.fixture_groups {
        group.children.retain(|node| match node {
            Node::Element(child) if child.name == "Head" => {
                child.attr("Fixture").and_then(|v| v.parse::<u32>().ok()) != Some(id)
            }
            _ => true,
        });
    }
    Ok(())
}

/// Troca o modo da fixture (re-aplica a definição preservando a posição;
/// `channels` vem da definição do modo).
pub fn fixture_set_mode(
    workspace: &mut Workspace,
    id: u32,
    mode: &str,
    channels: u32,
) -> Result<(), EditError> {
    let fixture = workspace
        .engine
        .fixtures
        .iter_mut()
        .find(|fixture| fixture.id() == id)
        .ok_or(EditError::FunctionNotFound(id))?;
    let element = &mut fixture.element;
    let position = element
        .children
        .iter()
        .position(|node| matches!(node, Node::Element(child) if child.name == "Mode"));
    set_child_text(element, "Mode", mode.trim(), position);
    let position = element
        .children
        .iter()
        .position(|node| matches!(node, Node::Element(child) if child.name == "Channels"));
    set_child_text(element, "Channels", &channels.to_string(), position);
    Ok(())
}

/// Substitui fabricante/modelo/modo preservando ID, nome, universo e endereço.
/// O host resolve o modo na definição e passa a contagem de canais; as cenas
/// são remapeadas por `scene_remap_fixture_channels`.
pub fn fixture_replace(
    workspace: &mut Workspace,
    id: u32,
    manufacturer: &str,
    model: &str,
    mode: &str,
    channels: u32,
) -> Result<(), EditError> {
    if channels == 0 || channels > 512 {
        return Err(EditError::Invalid(format!("{channels} canais")));
    }
    if manufacturer.trim().is_empty() || model.trim().is_empty() || mode.trim().is_empty() {
        return Err(EditError::Invalid("fabricante/modelo/modo vazios".into()));
    }
    let fixture = workspace
        .engine
        .fixtures
        .iter_mut()
        .find(|fixture| fixture.id() == id)
        .ok_or(EditError::FunctionNotFound(id))?;
    let element = &mut fixture.element;
    for (tag, text) in [
        ("Manufacturer", manufacturer.trim()),
        ("Model", model.trim()),
        ("Mode", mode.trim()),
    ] {
        let position = element
            .children
            .iter()
            .position(|node| matches!(node, Node::Element(child) if child.name == tag));
        set_child_text(element, tag, text, position);
    }
    let position = element
        .children
        .iter()
        .position(|node| matches!(node, Node::Element(child) if child.name == "Channels"));
    set_child_text(element, "Channels", &channels.to_string(), position);
    Ok(())
}

/// Remapeia os `<FixtureVal>` de uma fixture nas cenas e os pares dela nos
/// `<ChannelsGroup>` do workspace: pares sem canal no destino são descartados,
/// os demais mantêm o valor. `ChannelGroupsVal` referencia grupos, não canais,
/// e fica como está.
pub fn scene_remap_fixture_channels(workspace: &mut Workspace, fixture: u32, map: &[(u32, u32)]) {
    for function in &mut workspace.engine.functions {
        if function.kind != FunctionKind::Scene {
            continue;
        }
        let element = &mut function.element;
        let mut remove = Vec::new();
        for (index, node) in element.children.iter_mut().enumerate() {
            let Node::Element(child) = node else {
                continue;
            };
            if child.name != "FixtureVal"
                || child.attr("ID").and_then(|value| value.parse::<u32>().ok()) != Some(fixture)
            {
                continue;
            }
            let parts: Vec<u32> = child
                .text()
                .split(',')
                .filter_map(|part| part.trim().parse().ok())
                .collect();
            let mut pairs = std::collections::BTreeMap::new();
            for pair in parts.chunks_exact(2) {
                if let Some((_, target)) = map.iter().find(|(old, _)| *old == pair[0]) {
                    pairs.insert(*target, pair[1] as u8);
                }
            }
            if pairs.is_empty() {
                remove.push(index);
                continue;
            }
            let text = pairs
                .iter()
                .map(|(channel, value)| format!("{channel},{value}"))
                .collect::<Vec<String>>()
                .join(",");
            child.children.retain(|node| !matches!(node, Node::Text(_)));
            child.children.push(Node::Text(text));
        }
        for index in remove.into_iter().rev() {
            element.children.remove(index);
        }
    }
    // Grupos de canais do programmer também guardam pares fixture/canal.
    for group in &mut workspace.engine.channels_groups {
        let parts: Vec<u32> = group
            .text()
            .split(',')
            .filter_map(|part| part.trim().parse().ok())
            .collect();
        let mut pairs = Vec::new();
        for pair in parts.chunks_exact(2) {
            if pair[0] != fixture {
                pairs.push((pair[0], pair[1]));
            } else if let Some((_, target)) = map.iter().find(|(old, _)| *old == pair[1]) {
                pairs.push((fixture, *target));
            }
        }
        let text = pairs
            .iter()
            .map(|(fixture, channel)| format!("{fixture},{channel}"))
            .collect::<Vec<String>>()
            .join(",");
        group.children.retain(|node| !matches!(node, Node::Text(_)));
        group.children.push(Node::Text(text));
    }
}

/// Patch da fixture: universo/endereço/nome (`u:a`, endereço 0-based). O fork
/// permite sobreposição (a primeira define o canal) — não validamos colisão.
pub fn fixture_set_patch(
    workspace: &mut Workspace,
    id: u32,
    universe: Option<u32>,
    address: Option<u32>,
    name: Option<&str>,
) -> Result<(), EditError> {
    let fixture = workspace
        .engine
        .fixtures
        .iter_mut()
        .find(|fixture| fixture.id() == id)
        .ok_or(EditError::FunctionNotFound(id))?;
    let element = &mut fixture.element;
    if let Some(universe) = universe {
        let position = element
            .children
            .iter()
            .position(|node| matches!(node, Node::Element(child) if child.name == "Universe"));
        set_child_text(element, "Universe", &universe.to_string(), position);
    }
    if let Some(address) = address {
        if address > 511 {
            return Err(EditError::Invalid(format!(
                "endereço {address} fora do universo"
            )));
        }
        let position = element
            .children
            .iter()
            .position(|node| matches!(node, Node::Element(child) if child.name == "Address"));
        set_child_text(element, "Address", &address.to_string(), position);
    }
    if let Some(name) = name {
        let name = name.trim();
        if name.is_empty() {
            return Err(EditError::Invalid("nome vazio".into()));
        }
        let position = element
            .children
            .iter()
            .position(|node| matches!(node, Node::Element(child) if child.name == "Name"));
        set_child_text(element, "Name", name, position);
    }
    Ok(())
}

// ── Grupos de fixture ──────────────────────────────────────────────────────

/// ID do grupo no XML.
fn group_id(element: &Element) -> Option<u32> {
    element.attr("ID").and_then(|value| value.parse().ok())
}

/// Cria um grupo vazio na ordem de gravação do fork (`FixtureGroup::saveXML`:
/// `<FixtureGroup ID=""><Name/><Size X Y/></FixtureGroup>`).
pub fn group_create(workspace: &mut Workspace, name: &str) -> u32 {
    let id = workspace
        .engine
        .fixture_groups
        .iter()
        .filter_map(group_id)
        .max()
        .map(|max| max + 1)
        .unwrap_or(0);
    let name = if name.trim().is_empty() {
        format!("Grupo {}", id + 1)
    } else {
        name.trim().to_string()
    };
    let mut element = Element::new("FixtureGroup");
    element.attrs.push(("ID".into(), id.to_string()));
    let mut name_child = Element::new("Name");
    name_child.children.push(Node::Text(name));
    element.children.push(Node::Element(name_child));
    let mut size = Element::new("Size");
    size.attrs.push(("X".into(), "0".into()));
    size.attrs.push(("Y".into(), "0".into()));
    element.children.push(Node::Element(size));
    workspace.engine.fixture_groups.push(element);
    id
}

/// Lê o tamanho e os heads crus do grupo (mesma ordem do `<Head>` no XML).
fn group_heads(element: &Element) -> (u32, u32, Vec<(u32, u32, u32, u32)>) {
    let size = element.child("Size");
    let dimension = |name: &str| {
        size.and_then(|size| size.attr(name))
            .and_then(|value| value.parse().ok())
            .unwrap_or(0)
    };
    let heads = element
        .children_named("Head")
        .filter_map(|head| {
            Some((
                head.attr("X")?.parse().ok()?,
                head.attr("Y")?.parse().ok()?,
                head.attr("Fixture")?.parse().ok()?,
                head.text().trim().parse().ok()?,
            ))
        })
        .collect();
    (dimension("X"), dimension("Y"), heads)
}

/// Grava `<Size>` e os `<Head>` (substitui os existentes) na ordem dada.
fn group_write_layout(
    group: &mut Element,
    size: (u32, u32),
    heads: &[(u32, u32, u32, u32)],
) {
    group
        .children
        .retain(|node| !matches!(node, Node::Element(child) if child.name == "Head"));
    let position = group
        .children
        .iter()
        .position(|node| matches!(node, Node::Element(child) if child.name == "Size"));
    match position {
        Some(index) => {
            if let Node::Element(size_child) = &mut group.children[index] {
                set_attr(size_child, "X", &size.0.to_string());
                set_attr(size_child, "Y", &size.1.to_string());
            }
        }
        None => {
            let mut size_child = Element::new("Size");
            size_child.attrs.push(("X".into(), size.0.to_string()));
            size_child.attrs.push(("Y".into(), size.1.to_string()));
            group.children.push(Node::Element(size_child));
        }
    }
    for (x, y, fixture, head) in heads {
        let mut element = Element::new("Head");
        element.attrs.push(("X".into(), x.to_string()));
        element.attrs.push(("Y".into(), y.to_string()));
        element.attrs.push(("Fixture".into(), fixture.to_string()));
        element.children.push(Node::Text(head.to_string()));
        group.children.push(Node::Element(element));
    }
}

/// Define as fixtures do grupo preservando a **largura** da grade e as posições
/// existentes (a edição de composição não reescreve a matriz): heads das
/// fixtures mantidas ficam onde estão, as novas ocupam a primeira célula livre
/// e a altura cresce se faltar espaço. Duplicatas são ignoradas; fixtures
/// inexistentes são erro.
pub fn group_set_fixtures(
    workspace: &mut Workspace,
    id: u32,
    fixtures: &[u32],
) -> Result<(), EditError> {
    for fixture in fixtures {
        if !workspace.engine.fixtures.iter().any(|f| f.id() == *fixture) {
            return Err(EditError::Invalid(format!("fixture {fixture} não existe")));
        }
    }
    let group = workspace
        .engine
        .fixture_groups
        .iter_mut()
        .find(|group| group_id(group) == Some(id))
        .ok_or_else(|| EditError::Invalid(format!("grupo {id} não existe")))?;
    let mut unique: Vec<u32> = Vec::new();
    for fixture in fixtures {
        if !unique.contains(fixture) {
            unique.push(*fixture);
        }
    }
    let (mut width, mut height, existing) = group_heads(group);
    let had_size = width > 0;
    // Grupo novo (sem grade) nasce numa linha; mantém o tamanho se já existe.
    if width == 0 {
        width = unique.len().max(1) as u32;
        height = 1;
    }
    height = height.max(1);
    let mut heads: Vec<(u32, u32, u32, u32)> = existing
        .into_iter()
        .filter(|(_, _, fixture, _)| unique.contains(fixture))
        .collect();
    for fixture in &unique {
        if heads.iter().any(|(_, _, kept, _)| kept == fixture) {
            continue;
        }
        // Primeira célula livre, varrendo a grade em (y, x); cresce em Y.
        let mut slot = None;
        'scan: for y in 0.. {
            for x in 0..width {
                if !heads.iter().any(|(hx, hy, _, _)| *hx == x && *hy == y) {
                    slot = Some((x, y));
                    break 'scan;
                }
            }
            height = height.max(y + 2);
        }
        if let Some((x, y)) = slot {
            // shortcut: fixture nova entra só com o head 0; multi-head no
            // editor de composição fica para quando o console precisar.
            heads.push((x, y, *fixture, 0));
            height = height.max(y + 1);
        }
    }
    if heads.is_empty() {
        height = 0;
        if !had_size {
            width = 0;
        }
    }
    heads.sort_by_key(|(x, y, _, _)| (*y, *x));
    group_write_layout(group, (width, height), &heads);
    Ok(())
}

/// Define a grade explícita do grupo (X×Y + posição de cada head). Usado pela
/// grade do console: trocar células e reorganizar em X colunas. Células fora do
/// tamanho, posições repetidas, heads repetidos e fixtures inexistentes são
/// erro.
pub fn group_set_layout(
    workspace: &mut Workspace,
    id: u32,
    size: (u32, u32),
    heads: &[(u32, u32, u32, u32)],
) -> Result<(), EditError> {
    for (_, _, fixture, _) in heads {
        if !workspace.engine.fixtures.iter().any(|f| f.id() == *fixture) {
            return Err(EditError::Invalid(format!("fixture {fixture} não existe")));
        }
    }
    if !heads.is_empty() && (size.0 == 0 || size.1 == 0) {
        return Err(EditError::Invalid("grade sem tamanho".into()));
    }
    for (index, (x, y, fixture, head)) in heads.iter().enumerate() {
        if *x >= size.0 || *y >= size.1 {
            return Err(EditError::Invalid(format!(
                "head {fixture}/{head} fora da grade {}(x)×{}(y)",
                size.0, size.1
            )));
        }
        if heads[..index]
            .iter()
            .any(|(px, py, _, _)| px == x && py == y)
        {
            return Err(EditError::Invalid(format!("célula {x},{y} repetida")));
        }
        if heads[..index]
            .iter()
            .any(|(_, _, pf, ph)| pf == fixture && ph == head)
        {
            return Err(EditError::Invalid(format!("head {fixture}/{head} repetido")));
        }
    }
    let group = workspace
        .engine
        .fixture_groups
        .iter_mut()
        .find(|group| group_id(group) == Some(id))
        .ok_or_else(|| EditError::Invalid(format!("grupo {id} não existe")))?;
    let mut heads = heads.to_vec();
    heads.sort_by_key(|(x, y, _, _)| (*y, *x));
    group_write_layout(group, size, &heads);
    Ok(())
}

/// Renomeia o grupo: troca o texto do `<Name>` (issue 35).
pub fn group_rename(workspace: &mut Workspace, id: u32, name: &str) -> Result<(), EditError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(EditError::Invalid("nome vazio".into()));
    }
    let group = workspace
        .engine
        .fixture_groups
        .iter_mut()
        .find(|group| group_id(group) == Some(id))
        .ok_or_else(|| EditError::Invalid(format!("grupo {id} não existe")))?;
    match group
        .children
        .iter_mut()
        .find(|node| matches!(node, Node::Element(child) if child.name == "Name"))
    {
        Some(Node::Element(name_child)) => {
            name_child.children.clear();
            name_child.children.push(Node::Text(name.to_string()));
            Ok(())
        }
        _ => Err(EditError::Invalid(format!("grupo {id} sem <Name>"))),
    }
}

/// Apaga o grupo (os heads vão junto).
pub fn group_delete(workspace: &mut Workspace, id: u32) -> Result<(), EditError> {
    let before = workspace.engine.fixture_groups.len();
    workspace
        .engine
        .fixture_groups
        .retain(|group| group_id(group) != Some(id));
    if workspace.engine.fixture_groups.len() == before {
        return Err(EditError::Invalid(format!("grupo {id} não existe")));
    }
    Ok(())
}

// ── EFX (efeito de movimento) ──────────────────────────────────────────────

fn set_text_child(element: &mut Element, name: &str, value: &str) {
    if let Some(Node::Element(child)) = element
        .children
        .iter_mut()
        .find(|node| matches!(node, Node::Element(child) if child.name == name))
    {
        child.children.clear();
        child.children.push(Node::Text(value.to_string()));
        return;
    }
    let mut child = Element::new(name);
    child.children.push(Node::Text(value.to_string()));
    element.children.push(Node::Element(child));
}

// ── Cue list (Chaser) ──────────────────────────────────────────────────────

/// Cria um cue list vazio (sem passos) e devolve o id.
pub fn chaser_create(workspace: &mut Workspace, name: &str) -> u32 {
    let id = next_function_id(workspace);
    let name = if name.trim().is_empty() {
        unique_name(workspace, "Cue list")
    } else {
        name.trim().to_string()
    };
    let mut element = Element::new("Function");
    element.attrs.push(("ID".into(), id.to_string()));
    element.attrs.push(("Type".into(), "Chaser".into()));
    element.attrs.push(("Name".into(), name));
    let mut speed = Element::new("Speed");
    speed.attrs.push(("FadeIn".into(), "0".into()));
    speed.attrs.push(("FadeOut".into(), "0".into()));
    speed.attrs.push(("Duration".into(), "1000".into()));
    element.children.push(Node::Element(speed));
    let mut direction = Element::new("Direction");
    direction.children.push(Node::Text("Forward".into()));
    element.children.push(Node::Element(direction));
    let mut run_order = Element::new("RunOrder");
    run_order.children.push(Node::Text("Loop".into()));
    element.children.push(Node::Element(run_order));
    let mut modes = Element::new("SpeedModes");
    for name in ["FadeIn", "FadeOut", "Duration"] {
        modes.attrs.push((name.into(), "PerStep".into()));
    }
    element.children.push(Node::Element(modes));
    workspace.engine.functions.push(Function {
        element,
        kind: FunctionKind::Chaser,
    });
    id
}

/// Substitui todos os passos por `(cena, fade_in, hold, fade_out)`.
pub fn chaser_set_steps(
    workspace: &mut Workspace,
    id: u32,
    steps: &[(u32, u32, u32, u32)],
) -> Result<(), EditError> {
    for (scene, _, _, _) in steps {
        if !scene_exists(workspace, *scene) {
            return Err(EditError::Invalid(format!("cena {scene} não existe")));
        }
    }
    let function = function_mut(workspace, id, FunctionKind::Chaser, "cue list")?;
    let element = &mut function.element;
    element
        .children
        .retain(|node| !matches!(node, Node::Element(child) if child.name == "Step"));
    for (number, (scene, fade_in, hold, fade_out)) in steps.iter().enumerate() {
        let mut step = Element::new("Step");
        step.attrs.push(("Number".into(), number.to_string()));
        step.attrs.push(("FadeIn".into(), fade_in.to_string()));
        step.attrs.push(("Hold".into(), hold.to_string()));
        step.attrs.push(("FadeOut".into(), fade_out.to_string()));
        step.children.push(Node::Text(scene.to_string()));
        element.children.push(Node::Element(step));
    }
    Ok(())
}

fn scene_exists(workspace: &Workspace, id: u32) -> bool {
    workspace
        .engine
        .functions
        .iter()
        .any(|function| function.id() == id && function.kind == FunctionKind::Scene)
}

fn step_positions(element: &Element) -> Vec<usize> {
    element
        .children
        .iter()
        .enumerate()
        .filter_map(|(index, node)| {
            matches!(node, Node::Element(step) if step.name == "Step").then_some(index)
        })
        .collect()
}

fn renumber_steps(element: &mut Element) {
    for (number, position) in step_positions(element).into_iter().enumerate() {
        if let Node::Element(step) = &mut element.children[position] {
            set_attr(step, "Number", &number.to_string());
        }
    }
}

fn step_at_mut(element: &mut Element, index: usize) -> Result<&mut Element, EditError> {
    let position = step_positions(element)
        .get(index)
        .copied()
        .ok_or_else(|| EditError::Invalid(format!("passo {index} não existe")))?;
    match &mut element.children[position] {
        Node::Element(step) => Ok(step),
        _ => unreachable!(),
    }
}

/// Propriedade do cue list (`<Function Type="Chaser">`).
pub fn chaser_set_property(
    workspace: &mut Workspace,
    id: u32,
    property: &str,
    value: &str,
) -> Result<(), EditError> {
    if matches!(property, "fade_in" | "fade_out" | "duration") {
        let parsed = value
            .trim()
            .parse::<u32>()
            .map_err(|_| EditError::Invalid(format!("valor inválido: {value}")))?;
        if !workspace
            .engine
            .functions
            .iter()
            .any(|function| function.id() == id && function.kind == FunctionKind::Chaser)
        {
            return Err(EditError::FunctionNotFound(id));
        }
        return function_set_speed(
            workspace,
            id,
            if property == "fade_in" {
                Some(parsed)
            } else {
                None
            },
            if property == "fade_out" {
                Some(parsed)
            } else {
                None
            },
            if property == "duration" {
                Some(parsed)
            } else {
                None
            },
        );
    }
    let function = function_mut(workspace, id, FunctionKind::Chaser, "cue list")?;
    let element = &mut function.element;
    match property {
        "direction" => {
            if !matches!(value, "Forward" | "Backward") {
                return Err(EditError::Invalid(format!("direção inválida: {value}")));
            }
            set_text_child(element, "Direction", value);
        }
        "run_order" => {
            if !matches!(value, "Loop" | "PingPong" | "SingleShot" | "Random") {
                return Err(EditError::Invalid(format!("run order inválido: {value}")));
            }
            set_text_child(element, "RunOrder", value);
        }
        "tempo" => {
            if !matches!(value, "Time" | "Beats") {
                return Err(EditError::Invalid(format!("tempo inválido: {value}")));
            }
            set_text_child(element, "Tempo", value);
        }
        "fade_in_mode" | "fade_out_mode" | "duration_mode" => {
            if !matches!(value, "Default" | "Common" | "PerStep") {
                return Err(EditError::Invalid(format!(
                    "modo de velocidade inválido: {value}"
                )));
            }
            let position = element.children.iter().position(
                |node| matches!(node, Node::Element(child) if child.name == "SpeedModes"),
            );
            let index = match position {
                Some(index) => index,
                None => {
                    let mut modes = Element::new("SpeedModes");
                    modes.attrs.push(("FadeIn".into(), "Default".into()));
                    modes.attrs.push(("FadeOut".into(), "Default".into()));
                    modes.attrs.push(("Duration".into(), "Default".into()));
                    element.children.push(Node::Element(modes));
                    element.children.len() - 1
                }
            };
            let Node::Element(modes) = &mut element.children[index] else {
                unreachable!()
            };
            let attr = match property {
                "fade_in_mode" => "FadeIn",
                "fade_out_mode" => "FadeOut",
                _ => "Duration",
            };
            set_attr(modes, attr, value);
        }
        _ => {
            return Err(EditError::Invalid(format!(
                "propriedade desconhecida: {property}"
            )));
        }
    }
    Ok(())
}

/// Adiciona um passo (cena) no fim ou em `index`; devolve o índice.
pub fn chaser_add_step(
    workspace: &mut Workspace,
    id: u32,
    scene: u32,
    index: Option<usize>,
) -> Result<usize, EditError> {
    if !scene_exists(workspace, scene) {
        return Err(EditError::Invalid(format!("cena {scene} não existe")));
    }
    let function = function_mut(workspace, id, FunctionKind::Chaser, "cue list")?;
    let element = &mut function.element;
    let positions = step_positions(element);
    let at = index.unwrap_or(positions.len()).min(positions.len());
    let mut step = Element::new("Step");
    step.attrs.push(("Number".into(), at.to_string()));
    step.attrs.push(("FadeIn".into(), "0".into()));
    step.attrs.push(("Hold".into(), "0".into()));
    step.attrs.push(("FadeOut".into(), "0".into()));
    step.children.push(Node::Text(scene.to_string()));
    let insert = positions.get(at).copied().unwrap_or_else(|| {
        positions
            .last()
            .map(|position| position + 1)
            .unwrap_or(element.children.len())
    });
    element.children.insert(insert, Node::Element(step));
    renumber_steps(element);
    Ok(at)
}

pub fn chaser_remove_step(
    workspace: &mut Workspace,
    id: u32,
    index: usize,
) -> Result<(), EditError> {
    let function = function_mut(workspace, id, FunctionKind::Chaser, "cue list")?;
    let element = &mut function.element;
    let position = step_positions(element)
        .get(index)
        .copied()
        .ok_or_else(|| EditError::Invalid(format!("passo {index} não existe")))?;
    element.children.remove(position);
    renumber_steps(element);
    Ok(())
}

pub fn chaser_move_step(
    workspace: &mut Workspace,
    id: u32,
    from: usize,
    to: usize,
) -> Result<(), EditError> {
    let function = function_mut(workspace, id, FunctionKind::Chaser, "cue list")?;
    let element = &mut function.element;
    let positions = step_positions(element);
    if from >= positions.len() || to >= positions.len() {
        return Err(EditError::Invalid("passo fora da lista".into()));
    }
    if from == to {
        return Ok(());
    }
    let node = element.children.remove(positions[from]);
    let target = step_positions(element).get(to).copied().unwrap_or_else(|| {
        step_positions(element)
            .last()
            .map(|position| position + 1)
            .unwrap_or(element.children.len())
    });
    element.children.insert(target, node);
    renumber_steps(element);
    Ok(())
}

pub fn chaser_set_step(
    workspace: &mut Workspace,
    id: u32,
    index: usize,
    scene: Option<u32>,
    fade_in: Option<u32>,
    hold: Option<u32>,
    fade_out: Option<u32>,
) -> Result<(), EditError> {
    if let Some(scene) = scene {
        if !scene_exists(workspace, scene) {
            return Err(EditError::Invalid(format!("cena {scene} não existe")));
        }
    }
    let function = function_mut(workspace, id, FunctionKind::Chaser, "cue list")?;
    let element = &mut function.element;
    let step = step_at_mut(element, index)?;
    if let Some(scene) = scene {
        step.children.retain(|node| !matches!(node, Node::Text(_)));
        step.children.push(Node::Text(scene.to_string()));
    }
    if let Some(value) = fade_in {
        set_attr(step, "FadeIn", &value.to_string());
    }
    if let Some(value) = hold {
        set_attr(step, "Hold", &value.to_string());
    }
    if let Some(value) = fade_out {
        set_attr(step, "FadeOut", &value.to_string());
    }
    Ok(())
}

/// Cria um EFX vazio (sem fixtures) e devolve o id. O editor permite adicionar
/// membros depois; o movimento usa o padrão Circle.
pub fn efx_create(workspace: &mut Workspace, name: &str) -> u32 {
    let id = next_function_id(workspace);
    let name = if name.trim().is_empty() {
        unique_name(workspace, "Novo EFX")
    } else {
        name.trim().to_string()
    };
    let mut element = Element::new("Function");
    element.attrs.push(("ID".into(), id.to_string()));
    element.attrs.push(("Type".into(), "EFX".into()));
    element.attrs.push(("Name".into(), name));
    let mut speed = Element::new("Speed");
    speed.attrs.push(("FadeIn".into(), "0".into()));
    speed.attrs.push(("FadeOut".into(), "0".into()));
    speed.attrs.push(("Duration".into(), "10000".into()));
    element.children.push(Node::Element(speed));
    for (tag, text) in [
        ("PropagationMode", "Parallel"),
        ("Direction", "Forward"),
        ("RunOrder", "Loop"),
        ("Algorithm", "Circle"),
        ("Width", "127"),
        ("Height", "127"),
        ("Rotation", "0"),
        ("StartOffset", "0"),
        ("IsRelative", "0"),
    ] {
        set_text_child(&mut element, tag, text);
    }
    for (axis, frequency, phase) in [("X", "2", "1.5707963"), ("Y", "3", "0")] {
        let mut child = Element::new("Axis");
        child.attrs.push(("Name".into(), axis.into()));
        set_text_child(&mut child, "Offset", "127");
        set_text_child(&mut child, "Frequency", frequency);
        set_text_child(&mut child, "Phase", phase);
        element.children.push(Node::Element(child));
    }
    workspace.engine.functions.push(Function {
        element,
        kind: FunctionKind::Efx,
    });
    id
}

/// Cria uma `Collection` (E7) com as funções na ordem dada (`<Step>`).
pub fn collection_create(workspace: &mut Workspace, name: &str, children: &[u32]) -> u32 {
    let id = next_function_id(workspace);
    let name = if name.trim().is_empty() {
        unique_name(workspace, "Nova Collection")
    } else {
        name.trim().to_string()
    };
    let mut element = Element::new("Function");
    element.attrs.push(("ID".into(), id.to_string()));
    element.attrs.push(("Type".into(), "Collection".into()));
    element.attrs.push(("Name".into(), name));
    for (index, child) in children.iter().enumerate() {
        let mut step = Element::new("Step");
        step.attrs.push(("Number".into(), index.to_string()));
        step.children.push(Node::Text(child.to_string()));
        element.children.push(Node::Element(step));
    }
    workspace.engine.functions.push(Function {
        element,
        kind: FunctionKind::Collection,
    });
    id
}

/// Filhos de uma Collection, na ordem dos `<Step>` (vazio se não for Collection).
pub fn collection_children(workspace: &Workspace, id: u32) -> Vec<u32> {
    workspace
        .engine
        .functions
        .iter()
        .find(|function| function.id() == id && function.kind == FunctionKind::Collection)
        .map(|function| {
            function
                .element
                .children_named("Step")
                .filter_map(|step| step.text().trim().parse().ok())
                .collect()
        })
        .unwrap_or_default()
}

/// Substitui os filhos de uma Collection (issue 12: o STORE reusa o EFX e a
/// Collection existentes em vez de criar órfãs).
pub fn collection_set_children(
    workspace: &mut Workspace,
    id: u32,
    children: &[u32],
) -> Result<(), EditError> {
    let function = function_mut(workspace, id, FunctionKind::Collection, "Collection")?;
    function
        .element
        .children
        .retain(|node| !matches!(node, Node::Element(entry) if entry.name == "Step"));
    for (index, child) in children.iter().enumerate() {
        let mut step = Element::new("Step");
        step.attrs.push(("Number".into(), index.to_string()));
        step.children.push(Node::Text(child.to_string()));
        function.element.children.push(Node::Element(step));
    }
    Ok(())
}

// ── EFX: membros do efeito ─────────────────────────────────────────────────

pub fn efx_add_fixture(
    workspace: &mut Workspace,
    id: u32,
    fixture: u32,
    head: u32,
) -> Result<(), EditError> {
    if !workspace
        .engine
        .fixtures
        .iter()
        .any(|item| item.id() == fixture)
    {
        return Err(EditError::Invalid(format!("fixture {fixture} não existe")));
    }
    let function = function_mut(workspace, id, FunctionKind::Efx, "EFX")?;
    let element = &mut function.element;
    let exists = element.children_named("Fixture").any(|entry| {
        entry.attr("ID").and_then(|value| value.parse::<u32>().ok()) == Some(fixture)
            && entry
                .attr("Head")
                .and_then(|value| value.parse::<u32>().ok())
                == Some(head)
    });
    if exists {
        return Err(EditError::Invalid(format!(
            "fixture {fixture} head {head} já está no efeito"
        )));
    }
    let mut entry = Element::new("Fixture");
    for (name, value) in [
        ("ID", fixture.to_string()),
        ("Head", head.to_string()),
        ("Mode", "0".into()),
        ("Direction", "Forward".into()),
        ("StartOffset", "0".into()),
    ] {
        entry.attrs.push((name.into(), value));
    }
    element.children.push(Node::Element(entry));
    Ok(())
}

/// Remove todos os membros de um EFX (issue 12: o STORE reusa o EFX e
/// reescreve a seleção em vez de deixar membros antigos).
pub fn efx_clear_fixtures(workspace: &mut Workspace, id: u32) -> Result<(), EditError> {
    let function = function_mut(workspace, id, FunctionKind::Efx, "EFX")?;
    function
        .element
        .children
        .retain(|node| !matches!(node, Node::Element(entry) if entry.name == "Fixture"));
    Ok(())
}

pub fn efx_remove_fixture(
    workspace: &mut Workspace,
    id: u32,
    fixture: u32,
    head: u32,
) -> Result<(), EditError> {
    let function = function_mut(workspace, id, FunctionKind::Efx, "EFX")?;
    let before = function.element.children_named("Fixture").count();
    function.element.children.retain(|node| {
        !matches!(node, Node::Element(entry)
            if entry.name == "Fixture"
                && entry.attr("ID").and_then(|value| value.parse::<u32>().ok()) == Some(fixture)
                && entry.attr("Head").and_then(|value| value.parse::<u32>().ok()) == Some(head))
    });
    if function.element.children_named("Fixture").count() == before {
        return Err(EditError::Invalid(format!(
            "fixture {fixture} head {head} não está no efeito"
        )));
    }
    Ok(())
}

/// Adiciona vários membros de uma vez (seleção do programmer × heads). Membros
/// já presentes são ignorados; devolve quantos entraram (issue 04).
pub fn efx_add_selection(
    workspace: &mut Workspace,
    id: u32,
    members: &[(u32, u32)],
) -> Result<usize, EditError> {
    function_mut(workspace, id, FunctionKind::Efx, "EFX")?;
    let mut added = 0;
    for &(fixture, head) in members {
        // Duplicado ou fixture inexistente: a seleção pode repetir heads.
        if efx_add_fixture(workspace, id, fixture, head).is_ok() {
            added += 1;
        }
    }
    Ok(added)
}

/// Direção/offset de um membro do EFX (issue 04).
pub fn efx_set_member(
    workspace: &mut Workspace,
    id: u32,
    fixture: u32,
    head: u32,
    direction: &str,
    start_offset: i32,
) -> Result<(), EditError> {
    if !matches!(direction, "Forward" | "Backward") {
        return Err(EditError::Invalid(format!("direção inválida: {direction}")));
    }
    let function = function_mut(workspace, id, FunctionKind::Efx, "EFX")?;
    let entry = function
        .element
        .children
        .iter_mut()
        .find_map(|node| match node {
            Node::Element(entry)
                if entry.name == "Fixture"
                    && entry.attr("ID").and_then(|value| value.parse::<u32>().ok())
                        == Some(fixture)
                    && entry
                        .attr("Head")
                        .and_then(|value| value.parse::<u32>().ok())
                        == Some(head) =>
            {
                Some(entry)
            }
            _ => None,
        });
    let Some(entry) = entry else {
        return Err(EditError::Invalid(format!(
            "fixture {fixture} head {head} não está no efeito"
        )));
    };
    set_attr(entry, "Direction", direction);
    set_attr(
        entry,
        "StartOffset",
        &start_offset.clamp(0, 359).to_string(),
    );
    Ok(())
}

/// Propriedade do EFX (`<Function Type="EFX">`), validada pelo tipo (issue F3).
/// `duration`/`fade_in`/`fade_out` vão pelo `function_set_speed` (mesmo `Speed`).
pub fn efx_set_property(
    workspace: &mut Workspace,
    id: u32,
    property: &str,
    value: &str,
) -> Result<(), EditError> {
    let number = |value: &str| -> Result<f64, EditError> {
        value
            .trim()
            .parse::<f64>()
            .map_err(|_| EditError::Invalid(format!("valor inválido: {value}")))
    };
    // Velocidades moram no `<Speed>` compartilhado com as outras funções.
    if matches!(property, "duration" | "fade_in" | "fade_out") {
        let parsed = number(value)?.max(0.0) as u32;
        let known = workspace
            .engine
            .functions
            .iter()
            .any(|function| function.id() == id && function.kind == FunctionKind::Efx);
        if !known {
            return Err(EditError::FunctionNotFound(id));
        }
        return function_set_speed(
            workspace,
            id,
            if property == "fade_in" {
                Some(parsed)
            } else {
                None
            },
            if property == "fade_out" {
                Some(parsed)
            } else {
                None
            },
            if property == "duration" {
                Some(parsed)
            } else {
                None
            },
        );
    }
    let function = function_mut(workspace, id, FunctionKind::Efx, "EFX")?;
    let element = &mut function.element;
    match property {
        "algorithm" => {
            if !matches!(
                value,
                "Circle"
                    | "Eight"
                    | "Line"
                    | "Line2"
                    | "Diamond"
                    | "Square"
                    | "SquareChoppy"
                    | "SquareTrue"
                    | "Leaf"
                    | "Lissajous"
            ) {
                return Err(EditError::Invalid(format!("algoritmo inválido: {value}")));
            }
            set_text_child(element, "Algorithm", value);
        }
        "width" | "height" => {
            let parsed = number(value)?.clamp(0.0, 127.0);
            set_text_child(
                element,
                if property == "width" {
                    "Width"
                } else {
                    "Height"
                },
                &parsed.to_string(),
            );
        }
        "rotation" | "start_offset" => {
            let parsed = number(value)?.clamp(0.0, 359.0) as i64;
            set_text_child(
                element,
                if property == "rotation" {
                    "Rotation"
                } else {
                    "StartOffset"
                },
                &parsed.to_string(),
            );
        }
        "is_relative" => {
            let parsed = value == "1" || value.eq_ignore_ascii_case("true");
            set_text_child(element, "IsRelative", if parsed { "1" } else { "0" });
        }
        "direction" => {
            if !matches!(value, "Forward" | "Backward") {
                return Err(EditError::Invalid(format!("direção inválida: {value}")));
            }
            set_text_child(element, "Direction", value);
        }
        "run_order" => {
            if !matches!(value, "Loop" | "PingPong" | "SingleShot") {
                return Err(EditError::Invalid(format!("run order inválido: {value}")));
            }
            set_text_child(element, "RunOrder", value);
        }
        "tempo" => {
            if !matches!(value, "Time" | "Beats") {
                return Err(EditError::Invalid(format!("tempo inválido: {value}")));
            }
            set_text_child(element, "Tempo", value);
        }
        "propagation" => {
            if !matches!(value, "Parallel" | "Serial" | "Asymmetric") {
                return Err(EditError::Invalid(format!("propagação inválida: {value}")));
            }
            set_text_child(element, "PropagationMode", value);
        }
        "x_offset" | "y_offset" | "x_frequency" | "y_frequency" | "x_phase" | "y_phase" => {
            let parsed = number(value)?;
            let (axis_name, child_name) = match property {
                "x_offset" => ("X", "Offset"),
                "y_offset" => ("Y", "Offset"),
                "x_frequency" => ("X", "Frequency"),
                "y_frequency" => ("Y", "Frequency"),
                "x_phase" => ("X", "Phase"),
                _ => ("Y", "Phase"),
            };
            let position = element.children.iter().position(|node| {
                matches!(node, Node::Element(child)
                    if child.name == "Axis" && child.attr("Name") == Some(axis_name))
            });
            let index = match position {
                Some(index) => index,
                None => {
                    let mut axis = Element::new("Axis");
                    axis.attrs.push(("Name".into(), axis_name.into()));
                    element.children.push(Node::Element(axis));
                    element.children.len() - 1
                }
            };
            let Node::Element(axis) = &mut element.children[index] else {
                unreachable!()
            };
            set_text_child(axis, child_name, &parsed.to_string());
        }
        _ => {
            return Err(EditError::Invalid(format!(
                "propriedade desconhecida: {property}"
            )));
        }
    }
    Ok(())
}

// ── Paletas (pools CORES/POSIÇÕES & EFEITOS, issue 21) ────────────────────

fn palette_id(element: &Element) -> Option<u32> {
    element.attr("ID").and_then(|value| value.parse().ok())
}

/// Cria uma paleta `<Palette ID Type Name Value/>` e devolve o id (issue 21).
pub fn palette_create(workspace: &mut Workspace, kind: &str, name: &str, value: &str) -> u32 {
    let id = workspace
        .engine
        .palettes
        .iter()
        .filter_map(palette_id)
        .max()
        .map_or(0, |max| max + 1);
    let mut element = Element::new("Palette");
    element.attrs.push(("ID".into(), id.to_string()));
    element.attrs.push(("Type".into(), kind.to_string()));
    element.attrs.push(("Name".into(), name.trim().to_string()));
    element
        .attrs
        .push(("Value".into(), value.trim().to_string()));
    workspace.engine.palettes.push(element);
    id
}

/// Cria um preset **capturado** (`Type` do grupo + `<AttributeValues>`), sem
/// `Value` nativo — usado quando não há codificação do fork (ADR-0005).
pub fn palette_create_with_attributes(
    workspace: &mut Workspace,
    kind: &str,
    name: &str,
    attributes: &[(String, f64)],
) -> u32 {
    let id = palette_create(workspace, kind, name, "");
    if let Some(element) = workspace
        .engine
        .palettes
        .iter_mut()
        .find(|element| palette_id(element) == Some(id))
    {
        let mut block = Element::new("AttributeValues");
        for (attribute, value) in attributes {
            let mut child = Element::new("Attribute");
            child.attrs.push(("Name".into(), attribute.clone()));
            child.attrs.push(("Value".into(), value.to_string()));
            block.children.push(Node::Element(child));
        }
        element.children.push(Node::Element(block));
    }
    id
}

fn palette_mut<'a>(workspace: &'a mut Workspace, id: u32) -> Result<&'a mut Element, EditError> {
    workspace
        .engine
        .palettes
        .iter_mut()
        .find(|element| palette_id(element) == Some(id))
        .ok_or_else(|| EditError::Invalid(format!("paleta {id} não existe")))
}

/// Renomeia a paleta (issue 21).
pub fn palette_rename(workspace: &mut Workspace, id: u32, name: &str) -> Result<(), EditError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(EditError::Invalid("nome vazio".into()));
    }
    set_attr(palette_mut(workspace, id)?, "Name", name);
    Ok(())
}

/// Troca o valor cru da paleta (issue 21).
pub fn palette_set_value(workspace: &mut Workspace, id: u32, value: &str) -> Result<(), EditError> {
    if value.trim().is_empty() {
        return Err(EditError::Invalid("valor vazio".into()));
    }
    set_attr(palette_mut(workspace, id)?, "Value", value.trim());
    Ok(())
}

/// Apaga a paleta (issue 21).
pub fn palette_delete(workspace: &mut Workspace, id: u32) -> Result<(), EditError> {
    let before = workspace.engine.palettes.len();
    workspace
        .engine
        .palettes
        .retain(|element| palette_id(element) != Some(id));
    if workspace.engine.palettes.len() == before {
        return Err(EditError::Invalid(format!("paleta {id} não existe")));
    }
    Ok(())
}

// ── Console (páginas de playback, issue 12) ────────────────────────────────

/// Slots por página de console (o design mostra 48).
pub const CONSOLE_SLOTS: u32 = 48;

fn page_id(element: &Element) -> Option<u32> {
    element.attr("ID").and_then(|value| value.parse().ok())
}

fn cell_slot(element: &Element) -> Option<u32> {
    element.attr("Slot").and_then(|value| value.parse().ok())
}

fn cell_function(element: &Element) -> Option<u32> {
    element
        .attr("Function")
        .and_then(|value| value.parse().ok())
}

/// Vincula (ou limpa, com `None`) um slot da página à função. Cria a página
/// quando ela ainda não existe — o bloco `<ConsolePage>` é opcional no `.qxw`.
pub fn console_set_cell(
    workspace: &mut Workspace,
    page: u32,
    slot: u32,
    function: Option<u32>,
) -> Result<(), EditError> {
    if slot >= CONSOLE_SLOTS {
        return Err(EditError::Invalid(format!(
            "slot {slot} fora da página (0–{})",
            CONSOLE_SLOTS - 1
        )));
    }
    if let Some(function) = function {
        let known = workspace
            .engine
            .functions
            .iter()
            .any(|f| f.id() == function);
        if !known {
            return Err(EditError::Invalid(format!("função {function} não existe")));
        }
    }
    let index = match workspace
        .engine
        .console_pages
        .iter()
        .position(|element| page_id(element) == Some(page))
    {
        Some(index) => index,
        None => {
            let mut element = Element::new("ConsolePage");
            element.attrs.push(("ID".into(), page.to_string()));
            workspace.engine.console_pages.push(element);
            workspace.engine.console_pages.len() - 1
        }
    };
    let element = &mut workspace.engine.console_pages[index];
    element.children.retain(|node| {
        !matches!(node, Node::Element(cell) if cell.name == "Cell" && cell_slot(cell) == Some(slot))
    });
    if let Some(function) = function {
        let mut cell = Element::new("Cell");
        cell.attrs.push(("Slot".into(), slot.to_string()));
        cell.attrs.push(("Function".into(), function.to_string()));
        // Ordem por slot: a escrita fica estável (R1).
        let position = element
            .children
            .iter()
            .position(|node| match node {
                Node::Element(candidate) => cell_slot(candidate).is_some_and(|value| value > slot),
                Node::Text(_) => false,
            })
            .unwrap_or(element.children.len());
        element.children.insert(position, Node::Element(cell));
    }
    Ok(())
}

/// Grava o mapa de atalhos do console (`<ConsoleShortcuts>` no `<Engine>`):
/// tecla → função; chaves duplicadas ficam com a última, ordenadas (R1).
pub fn console_set_shortcuts(
    workspace: &mut Workspace,
    shortcuts: &[(String, u32)],
) -> Result<(), EditError> {
    let mut unique: Vec<(String, u32)> = Vec::new();
    for (key, function) in shortcuts {
        let key = key.trim();
        if key.is_empty() || key.chars().count() > 24 {
            return Err(EditError::Invalid("tecla de atalho inválida".into()));
        }
        if !workspace
            .engine
            .functions
            .iter()
            .any(|candidate| candidate.id() == *function)
        {
            return Err(EditError::Invalid(format!(
                "função {function} do atalho não existe"
            )));
        }
        match unique.iter_mut().find(|(entry, _)| entry == key) {
            Some((_, existing)) => *existing = *function,
            None => unique.push((key.to_string(), *function)),
        }
    }
    if unique.is_empty() {
        workspace.engine.console_shortcuts = None;
        return Ok(());
    }
    unique.sort_by(|a, b| a.0.cmp(&b.0));
    let mut block = Element::new("ConsoleShortcuts");
    for (key, function) in unique {
        let mut shortcut = Element::new("Shortcut");
        shortcut.attrs.push(("Key".into(), key));
        shortcut
            .attrs
            .push(("Function".into(), function.to_string()));
        block.children.push(Node::Element(shortcut));
    }
    workspace.engine.console_shortcuts = Some(block);
    Ok(())
}

/// Faders de playback do console (slots fixos, `0..8`).
pub const CONSOLE_FADER_SLOTS: u32 = 8;

/// Atribui (ou limpa, com `function: None`) um fader de playback. Persiste em
/// `<Engine><ConsoleFaders><Fader Slot Function Mode/></ConsoleFaders>` — bloco
/// extensão nossa, ao lado de `<ConsolePage>`/`<ConsoleShortcuts>`. No modo
/// `Group` grava `<Fader Slot Group Mode="group"/>` (Group Master, E1).
pub fn console_set_fader(
    workspace: &mut Workspace,
    slot: u32,
    function: Option<u32>,
    mode: crate::workspace::ConsoleFaderMode,
    group: Option<u32>,
) -> Result<(), EditError> {
    if slot >= CONSOLE_FADER_SLOTS {
        return Err(EditError::Invalid(format!(
            "slot de fader {slot} fora da bancada (0–{})",
            CONSOLE_FADER_SLOTS - 1
        )));
    }
    if mode == crate::workspace::ConsoleFaderMode::Group {
        let group_target =
            group.ok_or_else(|| EditError::Invalid("Group Master precisa de um grupo".into()))?;
        if !workspace
            .engine
            .fixture_groups
            .iter()
            .any(|candidate| group_id(candidate) == Some(group_target))
        {
            return Err(EditError::Invalid(format!(
                "grupo {group_target} não existe"
            )));
        }
    } else if let Some(function_id) = function {
        let target = workspace
            .engine
            .functions
            .iter()
            .find(|candidate| candidate.id() == function_id)
            .ok_or(EditError::FunctionNotFound(function_id))?;
        match mode {
            crate::workspace::ConsoleFaderMode::Temp if target.kind != FunctionKind::Scene => {
                return Err(EditError::Invalid(format!(
                    "fader Temp só mistura cenas (função {function_id} não é cena)"
                )));
            }
            crate::workspace::ConsoleFaderMode::Speed
                if !matches!(target.kind, FunctionKind::Scene | FunctionKind::RgbMatrix) =>
            {
                return Err(EditError::Invalid(format!(
                    "fader de velocidade só existe para cena/matriz (função {function_id})"
                )));
            }
            _ => {}
        }
    }

    let mut block = workspace
        .engine
        .console_faders
        .clone()
        .unwrap_or_else(|| Element::new("ConsoleFaders"));
    block.children.retain(|node| {
        !matches!(node, Node::Element(fader) if fader.name == "Fader" && fader_slot(fader) == Some(slot))
    });
    if mode == crate::workspace::ConsoleFaderMode::Group {
        if let Some(group_id) = group {
            let mut fader = Element::new("Fader");
            fader.attrs.push(("Slot".into(), slot.to_string()));
            fader.attrs.push(("Group".into(), group_id.to_string()));
            fader.attrs.push(("Mode".into(), mode.as_str().into()));
            let position = block
                .children
                .iter()
                .position(|node| match node {
                    Node::Element(candidate) => {
                        fader_slot(candidate).is_some_and(|value| value > slot)
                    }
                    Node::Text(_) => false,
                })
                .unwrap_or(block.children.len());
            block.children.insert(position, Node::Element(fader));
        }
    } else if matches!(
        mode,
        crate::workspace::ConsoleFaderMode::SpeedMaster
            | crate::workspace::ConsoleFaderMode::SizeMaster
    ) {
        let mut fader = Element::new("Fader");
        fader.attrs.push(("Slot".into(), slot.to_string()));
        fader.attrs.push(("Mode".into(), mode.as_str().into()));
        let position = block
            .children
            .iter()
            .position(|node| match node {
                Node::Element(candidate) => fader_slot(candidate).is_some_and(|value| value > slot),
                Node::Text(_) => false,
            })
            .unwrap_or(block.children.len());
        block.children.insert(position, Node::Element(fader));
    } else if let Some(function_id) = function {
        let mut fader = Element::new("Fader");
        fader.attrs.push(("Slot".into(), slot.to_string()));
        fader
            .attrs
            .push(("Function".into(), function_id.to_string()));
        fader.attrs.push(("Mode".into(), mode.as_str().into()));
        let position = block
            .children
            .iter()
            .position(|node| match node {
                Node::Element(candidate) => fader_slot(candidate).is_some_and(|value| value > slot),
                Node::Text(_) => false,
            })
            .unwrap_or(block.children.len());
        block.children.insert(position, Node::Element(fader));
    }
    workspace.engine.console_faders = if block
        .children
        .iter()
        .any(|node| matches!(node, Node::Element(fader) if fader.name == "Fader"))
    {
        Some(block)
    } else {
        None
    };
    Ok(())
}

fn fader_slot(element: &Element) -> Option<u32> {
    element.attr("Slot").and_then(|value| value.parse().ok())
}

/// Função vinculada a um fader de playback (qualquer tipo), se houver.
pub fn console_fader_function(workspace: &Workspace, slot: u32) -> Option<u32> {
    let block = workspace.engine.console_faders.as_ref()?;
    let fader = block
        .children_named("Fader")
        .find(|fader| fader_slot(fader) == Some(slot))?;
    if fader.attr("Mode") == Some("group") {
        return None;
    }
    fader.attr("Function")?.parse().ok()
}

/// Cena vinculada a um fader de playback (E1): o Direct Store com `Merge`/
/// `Overwrite` reescreve essa cena. `None` se o slot está vazio, é Group
/// Master ou a função não é cena.
pub fn console_fader_scene(workspace: &Workspace, slot: u32) -> Option<u32> {
    let function = console_fader_function(workspace, slot)?;
    workspace
        .engine
        .functions
        .iter()
        .find(|candidate| candidate.id() == function && candidate.kind == FunctionKind::Scene)
        .map(|candidate| candidate.id())
}

/// Cria uma página de console vazia com o próximo id e devolve o id (issue 34)./// O bloco vazio sobrevive ao round-trip (R5) — a página existe antes de ter
/// células.
pub fn console_add_page(workspace: &mut Workspace) -> u32 {
    console_add_page_named(workspace, "")
}

/// Idem, com `<Name>` opcional (wizard de cenas: páginas Dimmer/Cores/…). O
/// nome é extensão nossa; o fork ignora o bloco `<ConsolePage>` inteiro.
pub fn console_add_page_named(workspace: &mut Workspace, name: &str) -> u32 {
    let next = workspace
        .engine
        .console_pages
        .iter()
        .filter_map(page_id)
        .max()
        .map_or(0, |max| max + 1);
    let mut element = Element::new("ConsolePage");
    element.attrs.push(("ID".into(), next.to_string()));
    let name = name.trim();
    if !name.is_empty() {
        let mut child = Element::new("Name");
        child.children.push(Node::Text(name.to_string()));
        element.children.push(Node::Element(child));
    }
    workspace.engine.console_pages.push(element);
    next
}

/// Página pelo nome (o wizard reusa a página da categoria em vez de duplicar).
pub fn console_page_id_by_name(workspace: &Workspace, name: &str) -> Option<u32> {
    workspace
        .engine
        .console_pages
        .iter()
        .find(|element| {
            element
                .child("Name")
                .map(|child| child.text().trim() == name.trim())
                .unwrap_or(false)
        })
        .and_then(page_id)
}

/// A função já está vinculada em alguma célula? O wizard não re-vincula (não
/// duplica célula se o operador moveu a cena de página).
pub fn console_function_bound(workspace: &Workspace, function: u32) -> bool {
    workspace.engine.console_pages.iter().any(|page| {
        page.children_named("Cell")
            .any(|cell| cell_function(cell) == Some(function))
    })
}

/// Id da função vinculada a um slot da página, se houver (issue 13).
pub fn console_cell_function(workspace: &Workspace, page: u32, slot: u32) -> Option<u32> {
    workspace
        .engine
        .console_pages
        .iter()
        .find(|element| page_id(element) == Some(page))
        .and_then(|element| {
            element
                .children_named("Cell")
                .find(|cell| cell_slot(cell) == Some(slot))
                .and_then(|cell| cell.attr("Function")?.parse().ok())
        })
}

/// Id da **cena** vinculada ao slot (issue 13): o STORE sobre célula ocupada
/// substitui essa cena. `None` se o slot está vazio ou a função não é cena.
pub fn console_cell_scene(workspace: &Workspace, page: u32, slot: u32) -> Option<u32> {
    let id = console_cell_function(workspace, page, slot)?;
    workspace
        .engine
        .functions
        .iter()
        .any(|function| function.id() == id && function.kind == FunctionKind::Scene)
        .then_some(id)
}

fn set_child_text(element: &mut Element, tag: &str, text: &str, position: Option<usize>) {
    match position {
        Some(index) => {
            if let Node::Element(child) = &mut element.children[index] {
                child
                    .children
                    .retain(|node| matches!(node, Node::Element(_)));
                child.children.insert(0, Node::Text(text.to_string()));
            }
        }
        None => {
            let mut child = Element::new(tag);
            child.children.push(Node::Text(text.to_string()));
            element.children.push(Node::Element(child));
        }
    }
}

/// Cria um universo vazio com o próximo id (issue 43) e devolve o id.
pub fn patch_add_universe(workspace: &mut Workspace) -> Result<u32, EditError> {
    let map = workspace
        .engine
        .input_output_map
        .as_mut()
        .ok_or_else(|| EditError::Invalid("projeto sem InputOutputMap".into()))?;
    let next = map
        .children
        .iter()
        .filter_map(|node| match node {
            Node::Element(element) if element.name == "Universe" => element
                .attr("ID")
                .and_then(|value| value.parse::<u32>().ok()),
            _ => None,
        })
        .max()
        .map_or(0, |max| max + 1);
    let mut element = Element::new("Universe");
    // Ordem de attrs do corpus (`<Universe Name="..." ID="...">`).
    element
        .attrs
        .push(("Name".into(), format!("Universe {}", next + 1)));
    element.attrs.push(("ID".into(), next.to_string()));
    map.children.push(Node::Element(element));
    Ok(next)
}

/// Remove o universo (issue 43): recusa se houver fixtures patchadas nele —
/// nada é realocado por trás — e se for o único (o show precisa de um).
pub fn patch_remove_universe(workspace: &mut Workspace, universe: u32) -> Result<(), EditError> {
    if workspace
        .engine
        .fixtures
        .iter()
        .any(|fixture| fixture.universe() == universe)
    {
        return Err(EditError::Invalid(format!(
            "universo {} tem fixtures patchadas — realoque antes",
            universe + 1
        )));
    }
    let map = workspace
        .engine
        .input_output_map
        .as_mut()
        .ok_or_else(|| EditError::Invalid("projeto sem InputOutputMap".into()))?;
    let total = map
        .children
        .iter()
        .filter(|node| matches!(node, Node::Element(element) if element.name == "Universe"))
        .count();
    let before = map.children.len();
    map.children.retain(|node| {
        !matches!(node, Node::Element(element)
            if element.name == "Universe"
                && element.attr("ID").and_then(|value| value.parse().ok()) == Some(universe))
    });
    if map.children.len() == before {
        return Err(EditError::Invalid(format!(
            "universo {} não existe",
            universe + 1
        )));
    }
    if total <= 1 {
        // Restaura: o show precisa de pelo menos um universo.
        let mut element = Element::new("Universe");
        element
            .attrs
            .push(("Name".into(), format!("Universe {}", universe + 1)));
        element.attrs.push(("ID".into(), universe.to_string()));
        map.children.push(Node::Element(element));
        return Err(EditError::Invalid(
            "o show precisa de pelo menos um universo".into(),
        ));
    }
    Ok(())
}

/// Patch de **saída** do universo (F2): Art-Net com IP/universo/modo do
/// `PluginParameters`; cria o `<Output>` quando o universo não tem patch.
pub fn patch_set_output(
    workspace: &mut Workspace,
    universe: u32,
    output_ip: Option<&str>,
    output_uni: Option<u16>,
    transmit_mode: Option<&str>,
) -> Result<(), EditError> {
    let map = workspace
        .engine
        .input_output_map
        .as_mut()
        .ok_or_else(|| EditError::Invalid("projeto sem InputOutputMap".into()))?;
    let index = {
        let mut found = None;
        for (index, node) in map.children.iter().enumerate() {
            if let Node::Element(element) = node {
                if element
                    .attr("ID")
                    .and_then(|value| value.parse::<u32>().ok())
                    == Some(universe)
                {
                    found = Some(index);
                    break;
                }
            }
        }
        found
    };
    let Some(index) = index else {
        return Err(EditError::Invalid(format!(
            "universo {universe} não existe"
        )));
    };
    let Node::Element(universe_element) = &mut map.children[index] else {
        return Err(EditError::Invalid(format!(
            "universo {universe} malformado"
        )));
    };

    if output_ip.is_some() || output_uni.is_some() || transmit_mode.is_some() {
        let output_index = universe_element
            .children
            .iter()
            .position(|node| matches!(node, Node::Element(child) if child.name == "Output"));
        let index = match output_index {
            Some(index) => index,
            None => {
                let mut output = Element::new("Output");
                output.attrs.push(("Plugin".into(), "ArtNet".into()));
                output.attrs.push(("UID".into(), String::new()));
                output.attrs.push(("Line".into(), "0".into()));
                universe_element.children.push(Node::Element(output));
                universe_element.children.len() - 1
            }
        };
        let Node::Element(output) = &mut universe_element.children[index] else {
            unreachable!()
        };
        set_attr(output, "Plugin", "ArtNet");
        let parameters = match output.children.iter().position(
            |node| matches!(node, Node::Element(child) if child.name == "PluginParameters"),
        ) {
            Some(index) => match &mut output.children[index] {
                Node::Element(element) => element,
                _ => unreachable!(),
            },
            None => {
                output
                    .children
                    .push(Node::Element(Element::new("PluginParameters")));
                match output.children.last_mut() {
                    Some(Node::Element(element)) => element,
                    _ => unreachable!(),
                }
            }
        };
        if let Some(ip) = output_ip {
            // Vazio = limpar o destino (issue 47).
            if ip.is_empty() {
                // Vazio = limpar o destino inteiro (issue 47).
                parameters
                    .attrs
                    .retain(|(key, _)| key != "outputIP" && key != "outputUni");
            } else {
                ip.parse::<std::net::Ipv4Addr>()
                    .map_err(|_| EditError::Invalid(format!("IP inválido: {ip}")))?;
                set_attr(parameters, "outputIP", ip);
            }
        }
        if let Some(uni) = output_uni {
            set_attr(parameters, "outputUni", &uni.to_string());
        }
        if let Some(mode) = transmit_mode {
            if !matches!(mode, "Full" | "Partial" | "Standard") {
                return Err(EditError::Invalid(format!("transmitMode inválido: {mode}")));
            }
            set_attr(parameters, "transmitMode", mode);
        }
    }
    Ok(())
}

// ── RGBMatrix ──────────────────────────────────────────────────────────────

/// Cria uma função RGBMatrix (wizard de cenas): o script vem do cache do host
/// (`--scripts`); duração 1000 ms, Loop, base branca e controle RGB.
pub fn rgbmatrix_create(
    workspace: &mut Workspace,
    name: &str,
    fixture_group: u32,
    script: &str,
    properties: &[(String, String)],
) -> Result<u32, EditError> {
    if !workspace
        .engine
        .fixture_groups
        .iter()
        .any(|group| group_id(group) == Some(fixture_group))
    {
        return Err(EditError::Invalid(format!(
            "grupo {fixture_group} não existe"
        )));
    }
    if script.trim().is_empty() {
        return Err(EditError::Invalid("script vazio".into()));
    }
    let id = next_function_id(workspace);
    let name = if name.trim().is_empty() {
        unique_name(workspace, "Matriz")
    } else {
        name.trim().to_string()
    };
    let mut element = Element::new("Function");
    element.attrs.push(("ID".into(), id.to_string()));
    element.attrs.push(("Type".into(), "RGBMatrix".into()));
    element.attrs.push(("Name".into(), name));

    let mut speed = Element::new("Speed");
    speed.attrs.push(("FadeIn".into(), "0".into()));
    speed.attrs.push(("FadeOut".into(), "0".into()));
    speed.attrs.push(("Duration".into(), "1000".into()));
    element.children.push(Node::Element(speed));

    for (tag, text) in [("Direction", "Forward"), ("RunOrder", "Loop")] {
        let mut child = Element::new(tag);
        child.children.push(Node::Text(text.into()));
        element.children.push(Node::Element(child));
    }

    let mut algorithm = Element::new("Algorithm");
    algorithm.attrs.push(("Type".into(), "RGBLua".into()));
    algorithm
        .children
        .push(Node::Text(script.trim().to_string()));
    element.children.push(Node::Element(algorithm));

    let mut multiplier = Element::new("SpeedMultiplier");
    multiplier.children.push(Node::Text("1".into()));
    element.children.push(Node::Element(multiplier));

    let mut color = Element::new("Color");
    color.attrs.push(("Index".into(), "0".into()));
    color.children.push(Node::Text("4294967295".into()));
    element.children.push(Node::Element(color));

    let mut control = Element::new("ControlMode");
    control.children.push(Node::Text("Rgb".into()));
    element.children.push(Node::Element(control));

    let mut group = Element::new("FixtureGroup");
    group.children.push(Node::Text(fixture_group.to_string()));
    element.children.push(Node::Element(group));

    // Defaults declarados no script: sem `<Property>` a galeria não mostra os
    // controles (orientação, direção, cauda…) e os modos ficam inacessíveis.
    for (property_name, property_value) in properties {
        let mut property = Element::new("Property");
        property.attrs.push(("Name".into(), property_name.clone()));
        property.attrs.push(("Value".into(), property_value.clone()));
        element.children.push(Node::Element(property));
    }

    workspace.engine.functions.push(Function {
        element,
        kind: FunctionKind::RgbMatrix,
    });
    Ok(id)
}

/// Propriedade do script (cria/sobrescreve; ordem das tags importa para o fork).
pub fn rgbmatrix_set_property(
    workspace: &mut Workspace,
    id: u32,
    name: &str,
    value: &str,
) -> Result<(), EditError> {
    // `Tempo` é irmão do `<Speed>`, não um `<Property Name=…>` do script.
    if name == "tempo" {
        if !matches!(value, "Time" | "Beats") {
            return Err(EditError::Invalid(format!("tempo inválido: {value}")));
        }
        let function = function_mut(workspace, id, FunctionKind::RgbMatrix, "matriz")?;
        set_text_child(&mut function.element, "Tempo", value);
        return Ok(());
    }
    let function = function_mut(workspace, id, FunctionKind::RgbMatrix, "matriz")?;
    let element = &mut function.element;
    let position = element.children.iter().position(|node| {
        matches!(node, Node::Element(child)
            if child.name == "Property" && child.attr("Name") == Some(name))
    });
    if let Some(index) = position {
        let Node::Element(property) = &mut element.children[index] else {
            unreachable!()
        };
        set_attr(property, "Value", value);
    } else {
        let mut property = Element::new("Property");
        property.attrs.push(("Name".into(), name.to_string()));
        property.attrs.push(("Value".into(), value.to_string()));
        // Depois do último <Property>, ou antes de </Function>.
        let after = element
            .children
            .iter()
            .rposition(|node| matches!(node, Node::Element(child) if child.name == "Property"));
        let index = after
            .map(|index| index + 1)
            .unwrap_or(element.children.len());
        element.children.insert(index, Node::Element(property));
    }
    Ok(())
}

/// `<SpeedMultiplier>` da matriz (cria se faltar; como `setSpeedMultiplier`).
pub fn rgbmatrix_set_speed_multiplier(
    workspace: &mut Workspace,
    id: u32,
    multiplier: f64,
) -> Result<(), EditError> {
    let function = function_mut(workspace, id, FunctionKind::RgbMatrix, "matriz")?;
    let element = &mut function.element;
    let position = element
        .children
        .iter()
        .position(|node| matches!(node, Node::Element(child) if child.name == "SpeedMultiplier"));
    match position {
        Some(index) => {
            let Node::Element(child) = &mut element.children[index] else {
                unreachable!()
            };
            child
                .children
                .retain(|node| matches!(node, Node::Element(_)));
            child
                .children
                .insert(0, Node::Text(format!("{multiplier}")));
        }
        None => {
            let mut child = Element::new("SpeedMultiplier");
            child.children.push(Node::Text(format!("{multiplier}")));
            // O fork grava depois do `<Speed>`.
            let after = element
                .children
                .iter()
                .position(|node| matches!(node, Node::Element(child) if child.name == "Speed"))
                .map(|index| index + 1)
                .unwrap_or(0);
            element.children.insert(after, Node::Element(child));
        }
    }
    Ok(())
}

/// Valor textual de um filho simples (`<ControlMode>`, `<RunOrder>`, …),
/// criando/sobrescrevendo na posição do fork (depois de `<RunOrder>`/`<Speed>`).
pub fn rgbmatrix_set_option(
    workspace: &mut Workspace,
    id: u32,
    tag: &str,
    value: &str,
) -> Result<(), EditError> {
    if tag == "Speed" {
        return Err(EditError::Invalid("use function_set_speed".into()));
    }
    let function = function_mut(workspace, id, FunctionKind::RgbMatrix, "matriz")?;
    // `BlendMode` é atributo do `<Function>` (`rgbmatrix.rs::from_element`), não
    // filho — o editor antigo gravava um `<BlendMode>` que o motor ignorava (B6).
    if tag == "BlendMode" {
        set_attr(&mut function.element, tag, value);
        return Ok(());
    }
    let element = &mut function.element;
    let position = element
        .children
        .iter()
        .position(|node| matches!(node, Node::Element(child) if child.name == tag));
    match position {
        Some(index) => {
            let Node::Element(child) = &mut element.children[index] else {
                unreachable!()
            };
            child
                .children
                .retain(|node| matches!(node, Node::Element(_)));
            child.children.insert(0, Node::Text(value.to_string()));
        }
        None => {
            let mut child = Element::new(tag);
            child.children.push(Node::Text(value.to_string()));
            // Ordem de gravação do fork: Speed, Direction, RunOrder, Algorithm,
            // SpeedMultiplier, Color*, ControlMode, FixtureGroup, Property*.
            let order = [
                "Speed",
                "Direction",
                "RunOrder",
                "Algorithm",
                "SpeedMultiplier",
                "Color",
                "ControlMode",
                "FixtureGroup",
                "Property",
            ];
            let rank = |name: &str| {
                order
                    .iter()
                    .position(|entry| *entry == name)
                    .unwrap_or(usize::MAX)
            };
            let mut insert = element.children.len();
            for (index, node) in element.children.iter().enumerate() {
                if let Node::Element(existing) = node {
                    if rank(&existing.name) > rank(tag) {
                        insert = index;
                        break;
                    }
                }
            }
            element.children.insert(insert, Node::Element(child));
        }
    }
    Ok(())
}

/// Cor do índice (0..=4); `None` remove (cor inválida, como o fork).
pub fn rgbmatrix_set_color(
    workspace: &mut Workspace,
    id: u32,
    index: u32,
    argb: Option<u32>,
) -> Result<(), EditError> {
    if index > 4 {
        return Err(EditError::Invalid(format!("índice de cor {index}")));
    }
    let function = function_mut(workspace, id, FunctionKind::RgbMatrix, "matriz")?;
    let element = &mut function.element;
    let position = element.children.iter().position(|node| {
        matches!(node, Node::Element(child)
            if child.name == "Color" && child.attr("Index") == Some(index.to_string().as_str()))
    });
    match (position, argb) {
        (Some(index), Some(value)) => {
            let Node::Element(color) = &mut element.children[index] else {
                unreachable!()
            };
            color
                .children
                .retain(|node| matches!(node, Node::Element(_)));
            color.children.insert(0, Node::Text(value.to_string()));
        }
        (Some(index), None) => {
            element.children.remove(index);
        }
        (None, Some(value)) => {
            let mut color = Element::new("Color");
            color.attrs.push(("Index".into(), index.to_string()));
            color.children.push(Node::Text(value.to_string()));
            let after = element
                .children
                .iter()
                .rposition(|node| matches!(node, Node::Element(child) if child.name == "Color"));
            let insert = after
                .map(|index| index + 1)
                .unwrap_or(element.children.len());
            element.children.insert(insert, Node::Element(color));
        }
        (None, None) => {}
    }
    Ok(())
}

// ── Virtual Console ────────────────────────────────────────────────────────

fn widget_mut<'a>(virtual_console: &'a mut Element, id: u32) -> Option<&'a mut Element> {
    fn find<'a>(element: &'a mut Element, id: u32) -> Option<&'a mut Element> {
        for node in element.children.iter_mut() {
            if let Node::Element(child) = node {
                if child.attr("ID").and_then(|value| value.parse::<u32>().ok()) == Some(id) {
                    return Some(child);
                }
                if let Some(found) = find(child, id) {
                    return Some(found);
                }
            }
        }
        None
    }
    find(virtual_console, id)
}

fn window_state_mut(widget: &mut Element) -> Result<&mut Element, EditError> {
    let position = widget
        .children
        .iter()
        .position(|node| matches!(node, Node::Element(child) if child.name == "WindowState"));
    let index = match position {
        Some(index) => index,
        None => {
            widget
                .children
                .insert(0, Node::Element(Element::new("WindowState")));
            0
        }
    };
    match &mut widget.children[index] {
        Node::Element(state) => Ok(state),
        _ => unreachable!(),
    }
}

/// Move/redimensiona o widget (a geometria mora no `<WindowState>`).
pub fn vc_set_geometry(
    workspace: &mut Workspace,
    id: u32,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
) -> Result<(), EditError> {
    let vc = workspace
        .virtual_console
        .as_mut()
        .ok_or_else(|| EditError::Invalid("projeto sem VirtualConsole".into()))?;
    let widget = widget_mut(vc, id).ok_or(EditError::FunctionNotFound(id))?;
    let state = window_state_mut(widget)?;
    set_attr(state, "X", &x.to_string());
    set_attr(state, "Y", &y.to_string());
    set_attr(state, "Width", &width.max(8).to_string());
    set_attr(state, "Height", &height.max(8).to_string());
    Ok(())
}

pub fn vc_set_caption(workspace: &mut Workspace, id: u32, caption: &str) -> Result<(), EditError> {
    let vc = workspace
        .virtual_console
        .as_mut()
        .ok_or_else(|| EditError::Invalid("projeto sem VirtualConsole".into()))?;
    let widget = widget_mut(vc, id).ok_or(EditError::FunctionNotFound(id))?;
    set_attr(widget, "Caption", caption);
    Ok(())
}

/// Liga (ou desliga com `None`) a função de um widget.
pub fn vc_set_function(
    workspace: &mut Workspace,
    id: u32,
    function: Option<u32>,
) -> Result<(), EditError> {
    if let Some(function_id) = function {
        if !workspace_has_function(workspace, function_id) {
            return Err(EditError::FunctionNotFound(function_id));
        }
    }
    let vc = workspace
        .virtual_console
        .as_mut()
        .ok_or_else(|| EditError::Invalid("projeto sem VirtualConsole".into()))?;
    let widget = widget_mut(vc, id).ok_or(EditError::FunctionNotFound(id))?;
    // Botão usa `<Function ID="…"/>`; slider usa `<Playback><Function>id</Function>`.
    if let Some(position) = widget
        .children
        .iter()
        .position(|node| matches!(node, Node::Element(child) if child.name == "Function"))
    {
        match function {
            Some(function_id) => {
                let Node::Element(element) = &mut widget.children[position] else {
                    unreachable!()
                };
                set_attr(element, "ID", &function_id.to_string());
            }
            None => {
                widget.children.remove(position);
            }
        }
        return Ok(());
    }
    let playback = widget
        .children
        .iter()
        .position(|node| matches!(node, Node::Element(child) if child.name == "Playback"));
    if let Some(position) = playback {
        let Node::Element(playback) = &mut widget.children[position] else {
            unreachable!()
        };
        let function_position = playback
            .children
            .iter()
            .position(|node| matches!(node, Node::Element(child) if child.name == "Function"));
        match function {
            Some(function_id) => {
                if let Some(index) = function_position {
                    let Node::Element(element) = &mut playback.children[index] else {
                        unreachable!()
                    };
                    element
                        .children
                        .retain(|node| matches!(node, Node::Element(_)));
                    element
                        .children
                        .insert(0, Node::Text(function_id.to_string()));
                } else {
                    let mut element = Element::new("Function");
                    element.children.push(Node::Text(function_id.to_string()));
                    playback.children.push(Node::Element(element));
                }
            }
            None => {
                if let Some(index) = function_position {
                    playback.children.remove(index);
                }
            }
        }
        return Ok(());
    }
    if let Some(function_id) = function {
        let mut element = Element::new("Function");
        element.attrs.push(("ID".into(), function_id.to_string()));
        widget.children.push(Node::Element(element));
    }
    Ok(())
}

fn workspace_has_function(workspace: &Workspace, id: u32) -> bool {
    workspace
        .engine
        .functions
        .iter()
        .any(|function| function.id() == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::{Scene, SceneValue};
    use crate::vc::VirtualConsole;

    const LEGACY: &str = include_str!("../testdata/Legacy.qxw");

    fn legacy() -> Workspace {
        Workspace::load(LEGACY).unwrap()
    }

    fn function_element(workspace: &Workspace, id: u32) -> Element {
        workspace
            .engine
            .functions
            .iter()
            .find(|function| function.id() == id)
            .expect("função")
            .element
            .clone()
    }

    /// B6/issue 12: `rgbmatrix_set_option(.., "BlendMode", ..)` grava o
    /// **atributo** (de onde o motor lê), não um filho que ele ignora.
    #[test]
    fn rgbmatrix_set_option_blend_mode_sets_attribute() {
        use crate::rgbmatrix::{RgbMatrix, ScriptCache};
        use crate::universe::BlendMode;

        let mut workspace = legacy();
        rgbmatrix_set_option(&mut workspace, 4, "BlendMode", "Normal").unwrap();
        rgbmatrix_set_option(&mut workspace, 4, "BlendMode", "Subtractive").unwrap();
        let element = function_element(&workspace, 4);
        assert_eq!(element.attr("BlendMode"), Some("Subtractive"));
        assert!(element.child("BlendMode").is_none(), "não pode virar filho");
        let matrix = RgbMatrix::from_element(&element, &ScriptCache::default()).unwrap();
        assert_eq!(matrix.blend_mode, BlendMode::Subtractive);
    }

    #[test]
    fn scene_set_value_writes_sorted_pairs_and_creates_element() {
        let mut workspace = legacy();
        // Fixture 1 já tem 0,255,1,0; grava o canal 3 e reusa o elemento.
        scene_set_value(&mut workspace, 5, 1, 3, 200).unwrap();
        let element = function_element(&workspace, 5);
        let fixture_val = element
            .children_named("FixtureVal")
            .find(|element| element.attr("ID") == Some("1"))
            .unwrap();
        assert_eq!(fixture_val.text(), "0,255,1,0,3,200");

        // Fixture nova: cria o `<FixtureVal>` na posição ordenada.
        scene_set_value(&mut workspace, 5, 7, 2, 9).unwrap();
        let ids: Vec<String> = function_element(&workspace, 5)
            .children_named("FixtureVal")
            .map(|element| element.attr("ID").unwrap().to_string())
            .collect();
        assert_eq!(ids, vec!["0", "1", "2", "3", "4", "5", "6", "7", "9"]);

        // O runtime reflete a edição depois de reinstanciar a cena.
        let scene = Scene::from_element(&function_element(&workspace, 5)).unwrap();
        assert!(
            scene
                .values()
                .iter()
                .any(|value| { value.fixture == 1 && value.channel == 3 && value.value == 200 })
        );
    }

    #[test]
    fn scene_remove_value_drops_element_when_empty() {
        let mut workspace = legacy();
        scene_remove_value(&mut workspace, 5, 0, 0).unwrap();
        let fixture_val = function_element(&workspace, 5)
            .children_named("FixtureVal")
            .find(|element| element.attr("ID") == Some("0"))
            .unwrap()
            .clone();
        assert_eq!(fixture_val.text(), "1,0");
        scene_remove_value(&mut workspace, 5, 0, 1).unwrap();
        let count = function_element(&workspace, 5)
            .children_named("FixtureVal")
            .filter(|element| element.attr("ID") == Some("0"))
            .count();
        assert_eq!(count, 0);
    }

    #[test]
    fn scene_create_uses_next_id_and_unique_name() {
        let mut workspace = legacy();
        let id = scene_create(&mut workspace, "");
        assert_eq!(id, 21); // maior ID do corpus é 20
        let created = workspace
            .engine
            .functions
            .iter()
            .find(|function| function.id() == id)
            .unwrap();
        assert_eq!(created.kind, FunctionKind::Scene);
        assert_eq!(created.element.attr("Name"), Some("New Scene"));
        assert_eq!(
            created.element.child("Speed").unwrap().attr("FadeIn"),
            Some("0")
        );
        // Nome vazio ⇒ "New Scene" único (o explícito é honrado como veio).
        let second = scene_create(&mut workspace, "");
        assert_eq!(second, 22);
        let name = workspace
            .engine
            .functions
            .iter()
            .find(|function| function.id() == second)
            .unwrap()
            .element
            .attr("Name")
            .unwrap()
            .to_string();
        assert_eq!(name, "New Scene 2");
    }

    #[test]
    fn function_delete_and_rename() {
        let mut workspace = legacy();
        function_delete(&mut workspace, 20).unwrap();
        assert!(
            workspace
                .engine
                .functions
                .iter()
                .all(|function| function.id() != 20)
        );
        assert!(function_delete(&mut workspace, 20).is_err());
        function_rename(&mut workspace, 5, "Cena Renomeada").unwrap();
        let name = workspace
            .engine
            .functions
            .iter()
            .find(|function| function.id() == 5)
            .unwrap()
            .element
            .attr("Name")
            .unwrap();
        assert_eq!(name, "Cena Renomeada");
    }

    #[test]
    fn scene_replace_values_swaps_the_whole_set_and_round_trips() {
        let mut workspace = legacy();
        let id = scene_create(&mut workspace, "Wizard");
        scene_set_value(&mut workspace, id, 0, 0, 1).unwrap();

        scene_replace_values(
            &mut workspace,
            id,
            &[
                SceneValue {
                    fixture: 1,
                    channel: 5,
                    value: 9,
                },
                SceneValue {
                    fixture: 1,
                    channel: 2,
                    value: 7,
                },
                SceneValue {
                    fixture: 0,
                    channel: 3,
                    value: 4,
                },
            ],
        )
        .unwrap();

        let element = function_element(&workspace, id);
        assert!(element.child("Speed").is_some());
        let fixture_vals: Vec<&Element> = element.children_named("FixtureVal").collect();
        assert_eq!(fixture_vals.len(), 2);
        assert_eq!(fixture_vals[0].attr("ID"), Some("0"));
        assert_eq!(fixture_vals[0].text(), "3,4");
        assert_eq!(fixture_vals[1].attr("ID"), Some("1"));
        assert_eq!(fixture_vals[1].text(), "2,7,5,9"); // ordenado por canal

        let saved = workspace.save();
        assert_eq!(Workspace::load(&saved).unwrap().save(), saved); // R1
    }

    #[test]
    fn rgbmatrix_create_builds_a_playable_matrix() {
        let mut workspace = legacy();
        let id = rgbmatrix_create(&mut workspace, "Piso · Onda", 0, "Onda Sine Continua", &[]).unwrap();
        let element = function_element(&workspace, id);
        assert_eq!(element.attr("Type"), Some("RGBMatrix"));
        assert_eq!(element.attr("Name"), Some("Piso · Onda"));
        assert_eq!(
            element.child("Algorithm").map(|algorithm| algorithm.text()),
            Some("Onda Sine Continua".into())
        );
        assert_eq!(
            element.child("FixtureGroup").map(|group| group.text()),
            Some("0".into())
        );
        assert_eq!(
            element
                .child("Speed")
                .and_then(|speed| speed.attr("Duration")),
            Some("1000")
        );

        let saved = workspace.save();
        let reloaded = Workspace::load(&saved).unwrap();
        assert_eq!(reloaded.save(), saved); // R1

        let defs = crate::doc::FixtureDefCache::new();
        let scripts = crate::rgbmatrix::ScriptCache::load_dirs(&[std::path::PathBuf::from(
            concat!(env!("CARGO_MANIFEST_DIR"), "/testdata"),
        )]);
        let timer = crate::mastertimer::MasterTimer::new(&reloaded, &defs, &scripts);
        let matrix = timer.matrix_template(id).expect("matriz no runtime");
        assert_eq!(matrix.fixture_group, 0);
        assert_eq!(matrix.duration, 1000);

        // Grupo inexistente e script vazio são recusados.
        assert!(rgbmatrix_create(&mut workspace, "X", 99, "Onda Sine Continua", &[]).is_err());
        assert!(rgbmatrix_create(&mut workspace, "X", 0, " ", &[]).is_err());
    }

    #[test]
    fn rgbmatrix_create_seeds_declared_properties() {
        use crate::rgbmatrix::ScriptCache;

        let mut workspace = legacy();
        let scripts = ScriptCache::load_dirs(&[std::path::PathBuf::from(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/testdata"
        ))]);
        let properties = scripts.declared_properties("Onda Sine Continua");
        assert_eq!(properties.len(), 2, "o script declara orientation/resolution");

        let id =
            rgbmatrix_create(&mut workspace, "Piso", 0, "Onda Sine Continua", &properties).unwrap();
        let element = function_element(&workspace, id);
        let seeded: Vec<(String, String)> = element
            .children_named("Property")
            .map(|property| {
                (
                    property.attr("Name").unwrap().to_string(),
                    property.attr("Value").unwrap().to_string(),
                )
            })
            .collect();
        assert_eq!(seeded, properties);
    }

    #[test]
    fn rgbmatrix_property_color_and_speed() {
        let mut workspace = legacy();
        rgbmatrix_set_property(&mut workspace, 4, "resolution", "24").unwrap();
        rgbmatrix_set_property(&mut workspace, 4, "nova", "1").unwrap();
        let element = function_element(&workspace, 4);
        let properties: Vec<(String, String)> = element
            .children_named("Property")
            .map(|property| {
                (
                    property.attr("Name").unwrap().to_string(),
                    property.attr("Value").unwrap().to_string(),
                )
            })
            .collect();
        assert_eq!(
            properties,
            vec![
                ("orientation".to_string(), "Horizontal".to_string()),
                ("resolution".to_string(), "24".to_string()),
                ("nova".to_string(), "1".to_string()),
            ]
        );

        rgbmatrix_set_color(&mut workspace, 4, 1, Some(0xFFFF0000)).unwrap();
        rgbmatrix_set_color(&mut workspace, 4, 4, Some(0xFF00FF00)).unwrap();
        let colors: Vec<(String, String)> = function_element(&workspace, 4)
            .children_named("Color")
            .map(|color| {
                (
                    color.attr("Index").unwrap().to_string(),
                    color.text().trim().to_string(),
                )
            })
            .collect();
        assert_eq!(
            colors,
            vec![
                ("0".to_string(), "4294967295".to_string()),
                ("1".to_string(), "4294901760".to_string()),
                ("4".to_string(), "4278255360".to_string()),
            ]
        );
        rgbmatrix_set_color(&mut workspace, 4, 1, None).unwrap();
        assert_eq!(
            function_element(&workspace, 4)
                .children_named("Color")
                .count(),
            2
        );
    }

    #[test]
    fn rgbmatrix_tempo_writes_tempo_sibling_and_round_trips() {
        let mut workspace = legacy();
        rgbmatrix_set_property(&mut workspace, 4, "tempo", "Beats").unwrap();
        let element = function_element(&workspace, 4);
        assert_eq!(element.child("Tempo").unwrap().text(), "Beats");
        // Não vira um `<Property Name="tempo">` do script.
        assert!(
            !element
                .children_named("Property")
                .any(|property| property.attr("Name") == Some("tempo"))
        );
        let saved = workspace.save();
        assert_eq!(Workspace::load(&saved).unwrap().save(), saved); // R1
        assert!(rgbmatrix_set_property(&mut workspace, 4, "tempo", "Nope").is_err());
    }

    fn fixture_of(workspace: &Workspace, id: u32) -> Element {
        workspace
            .engine
            .fixtures
            .iter()
            .find(|fixture| fixture.id() == id)
            .expect("fixture")
            .element
            .clone()
    }

    #[test]
    fn patch_set_output_only_when_changed_and_clears_destination() {
        let mut workspace = legacy();
        // O univ 1 do corpus não tem <Output>; aplicar vazio não deve criar.
        patch_set_output(&mut workspace, 1, None, None, None).unwrap();
        let map = workspace.engine.input_output_map.as_ref().unwrap();
        let univ = map
            .children_named("Universe")
            .find(|element| element.attr("ID") == Some("1"))
            .unwrap();
        assert_eq!(univ.children_named("Output").count(), 0);

        // Definir e depois limpar: o IP/uni saem do XML, round-trip preserva.
        patch_set_output(
            &mut workspace,
            1,
            Some("10.0.0.5"),
            Some(2),
            Some("Standard"),
        )
        .unwrap();
        patch_set_output(&mut workspace, 1, Some(""), None, None).unwrap();
        let saved = workspace.save();
        let univ = Workspace::load(&saved)
            .unwrap()
            .engine
            .input_output_map
            .as_ref()
            .unwrap()
            .children_named("Universe")
            .find(|element| element.attr("ID") == Some("1"))
            .unwrap()
            .clone();
        let params = univ
            .children_named("Output")
            .next()
            .unwrap()
            .child("PluginParameters")
            .unwrap()
            .clone();
        assert_eq!(params.attr("outputIP"), None);
        assert_eq!(params.attr("outputUni"), None);
        assert_eq!(params.attr("transmitMode"), Some("Standard"));
        assert_eq!(Workspace::load(&saved).unwrap().save(), saved); // R1
    }

    #[test]
    fn efx_set_property_writes_and_round_trips() {
        let source = "<?xml version=\"1.0\"?>\n<!DOCTYPE Workspace>\n<Workspace xmlns=\"x\"><Engine>\
<Function ID=\"7\" Name=\"Mov\" Type=\"EFX\">\
<Speed Duration=\"20000\" FadeIn=\"0\" FadeOut=\"0\"/>\
<PropagationMode>Parallel</PropagationMode>\
<Direction>Forward</Direction>\
<RunOrder>Loop</RunOrder>\
<Algorithm>Circle</Algorithm>\
<Width>127</Width><Height>127</Height><Rotation>0</Rotation>\
<StartOffset>0</StartOffset><IsRelative>0</IsRelative>\
<Axis Name=\"X\"><Offset>127</Offset><Frequency>2</Frequency><Phase>1.5707963</Phase></Axis>\
<Axis Name=\"Y\"><Offset>127</Offset><Frequency>3</Frequency><Phase>0</Phase></Axis>\
</Function></Engine></Workspace>";
        let mut workspace = Workspace::load(source).unwrap();
        efx_set_property(&mut workspace, 7, "algorithm", "Leaf").unwrap();
        efx_set_property(&mut workspace, 7, "width", "90").unwrap();
        efx_set_property(&mut workspace, 7, "x_offset", "100").unwrap();
        efx_set_property(&mut workspace, 7, "propagation", "Serial").unwrap();
        efx_set_property(&mut workspace, 7, "is_relative", "1").unwrap();
        efx_set_property(&mut workspace, 7, "duration", "8000").unwrap();
        efx_set_property(&mut workspace, 7, "tempo", "Beats").unwrap();
        let element = function_element(&workspace, 7);
        assert_eq!(element.child("Algorithm").unwrap().text(), "Leaf");
        assert_eq!(element.child("Width").unwrap().text(), "90");
        assert_eq!(element.child("PropagationMode").unwrap().text(), "Serial");
        assert_eq!(element.child("IsRelative").unwrap().text(), "1");
        assert_eq!(element.child("Tempo").unwrap().text(), "Beats");
        assert_eq!(
            element.child("Speed").unwrap().attr("Duration"),
            Some("8000")
        );
        let axis = element
            .children_named("Axis")
            .find(|axis| axis.attr("Name") == Some("X"))
            .unwrap();
        assert_eq!(axis.child("Offset").unwrap().text(), "100");

        // Round-trip e validação.
        let saved = workspace.save();
        assert!(saved.contains("<Algorithm>Leaf</Algorithm>"));
        assert_eq!(Workspace::load(&saved).unwrap().save(), saved); // R1
        assert!(efx_set_property(&mut workspace, 7, "algorithm", "Nope").is_err());
        assert!(efx_set_property(&mut workspace, 7, "width", "abc").is_err());
        assert!(efx_set_property(&mut workspace, 7, "tempo", "Nope").is_err());
        assert!(efx_set_property(&mut workspace, 99, "width", "10").is_err());
    }

    #[test]
    fn efx_members_add_selection_and_set_member_round_trip() {
        let source = "<?xml version=\"1.0\"?>\n<!DOCTYPE Workspace>\n<Workspace xmlns=\"x\"><Engine>\
<Fixture><Manufacturer>Generic</Manufacturer><Model>MiniLED</Model><Mode>6ch</Mode><ID>0</ID><Name>F</Name><Universe>0</Universe><Address>0</Address><Channels>6</Channels></Fixture>\
<Function ID=\"7\" Name=\"Mov\" Type=\"EFX\">\
<Speed Duration=\"20000\" FadeIn=\"0\" FadeOut=\"0\"/>\
<PropagationMode>Parallel</PropagationMode>\
<Direction>Forward</Direction>\
<RunOrder>Loop</RunOrder>\
<Algorithm>Circle</Algorithm>\
<Width>127</Width><Height>127</Height><Rotation>0</Rotation>\
<StartOffset>0</StartOffset><IsRelative>0</IsRelative>\
</Function></Engine></Workspace>";
        let mut workspace = Workspace::load(source).unwrap();

        // Seleção com head repetido entra uma vez só.
        assert_eq!(
            efx_add_selection(&mut workspace, 7, &[(0, 0), (0, 0)]).unwrap(),
            1
        );
        // Fixture inexistente é ignorada.
        assert_eq!(efx_add_selection(&mut workspace, 7, &[(9, 0)]).unwrap(), 0);

        efx_set_member(&mut workspace, 7, 0, 0, "Backward", 90).unwrap();
        let element = function_element(&workspace, 7);
        let member = element.children_named("Fixture").next().unwrap();
        assert_eq!(member.attr("Direction"), Some("Backward"));
        assert_eq!(member.attr("StartOffset"), Some("90"));

        let saved = workspace.save();
        assert!(saved.contains("Direction=\"Backward\""));
        assert!(saved.contains("StartOffset=\"90\""));
        assert_eq!(Workspace::load(&saved).unwrap().save(), saved); // R1

        // Validações.
        assert!(efx_set_member(&mut workspace, 7, 0, 0, "Sideways", 0).is_err());
        assert!(efx_set_member(&mut workspace, 7, 3, 0, "Forward", 0).is_err());
        assert!(efx_add_selection(&mut workspace, 99, &[(0, 0)]).is_err());
    }

    #[test]
    fn efx_create_builds_editable_defaults() {
        let mut workspace = legacy();
        let id = efx_create(&mut workspace, "Novo Efeito");
        let element = function_element(&workspace, id);
        let efx = crate::efx::Efx::from_element(&element).expect("EFX parseável");
        assert_eq!(efx.name, "Novo Efeito");
        assert_eq!(efx.duration, 10000);
        assert!(efx.fixtures.is_empty());
        assert_eq!(efx.algorithm.as_name(), "Circle");
        let saved = workspace.save();
        assert_eq!(Workspace::load(&saved).unwrap().save(), saved); // R1
    }

    #[test]
    fn chaser_edits_properties_and_steps() {
        let source = "<?xml version=\"1.0\"?>\n<!DOCTYPE Workspace>\n<Workspace xmlns=\"x\"><Engine>\
<Function ID=\"0\" Name=\"A\" Type=\"Scene\"><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"0\"/><FixtureVal ID=\"0\">0,255</FixtureVal></Function>\
<Function ID=\"1\" Name=\"B\" Type=\"Scene\"><Speed FadeIn=\"0\" FadeOut=\"0\" Duration=\"0\"/><FixtureVal ID=\"0\">1,128</FixtureVal></Function>\
<Function ID=\"10\" Name=\"Cue\" Type=\"Chaser\"><Speed FadeIn=\"1000\" FadeOut=\"200\" Duration=\"3000\"/><Direction>Forward</Direction><RunOrder>Loop</RunOrder><SpeedModes FadeIn=\"Common\" FadeOut=\"Common\" Duration=\"Common\"/><Step Number=\"0\" FadeIn=\"0\" Hold=\"500\" FadeOut=\"100\">0</Step></Function>\
</Engine></Workspace>";
        let mut workspace = Workspace::load(source).unwrap();

        chaser_set_property(&mut workspace, 10, "fade_in", "500").unwrap();
        chaser_set_property(&mut workspace, 10, "direction", "Backward").unwrap();
        chaser_set_property(&mut workspace, 10, "run_order", "PingPong").unwrap();
        chaser_set_property(&mut workspace, 10, "tempo", "Beats").unwrap();
        chaser_set_property(&mut workspace, 10, "fade_in_mode", "PerStep").unwrap();
        assert_eq!(chaser_add_step(&mut workspace, 10, 1, None).unwrap(), 1);
        chaser_move_step(&mut workspace, 10, 1, 0).unwrap();
        chaser_set_step(
            &mut workspace,
            10,
            0,
            Some(1),
            Some(100),
            Some(200),
            Some(50),
        )
        .unwrap();
        chaser_remove_step(&mut workspace, 10, 1).unwrap();

        let element = function_element(&workspace, 10);
        assert_eq!(element.child("Speed").unwrap().attr("FadeIn"), Some("500"));
        assert_eq!(element.child("Direction").unwrap().text(), "Backward");
        assert_eq!(element.child("RunOrder").unwrap().text(), "PingPong");
        assert_eq!(element.child("Tempo").unwrap().text(), "Beats");
        assert_eq!(
            element.child("SpeedModes").unwrap().attr("FadeIn"),
            Some("PerStep")
        );
        let steps: Vec<Element> = element.children_named("Step").cloned().collect();
        assert_eq!(steps.len(), 1);
        assert_eq!(steps[0].attr("Number"), Some("0"));
        assert_eq!(steps[0].attr("Hold"), Some("200"));
        assert_eq!(steps[0].text().trim(), "1");

        let saved = workspace.save();
        assert_eq!(Workspace::load(&saved).unwrap().save(), saved); // R1
        assert!(chaser_add_step(&mut workspace, 10, 99, None).is_err());
        assert!(chaser_set_property(&mut workspace, 10, "direction", "Sideways").is_err());
        assert!(chaser_remove_step(&mut workspace, 10, 9).is_err());
    }

    #[test]
    fn efx_fixture_membership_adds_and_removes() {
        let source = "<?xml version=\"1.0\"?>\n<!DOCTYPE Workspace>\n<Workspace xmlns=\"x\"><Engine>\
<Fixture ID=\"0\"><Manufacturer>G</Manufacturer><Model>P</Model></Fixture>\
<Function ID=\"7\" Name=\"Mov\" Type=\"EFX\"><Speed Duration=\"1000\" FadeIn=\"0\" FadeOut=\"0\"/><Direction>Forward</Direction><RunOrder>Loop</RunOrder><Algorithm>Circle</Algorithm><Width>1</Width><Height>1</Height><Rotation>0</Rotation><StartOffset>0</StartOffset><IsRelative>0</IsRelative></Function>\
</Engine></Workspace>";
        let mut workspace = Workspace::load(source).unwrap();
        efx_add_fixture(&mut workspace, 7, 0, 0).unwrap();
        let element = function_element(&workspace, 7);
        assert_eq!(element.children_named("Fixture").count(), 1);
        assert_eq!(
            element.children_named("Fixture").next().unwrap().attr("ID"),
            Some("0")
        );
        assert!(efx_add_fixture(&mut workspace, 7, 0, 0).is_err());
        assert!(efx_add_fixture(&mut workspace, 7, 99, 0).is_err());
        let saved = workspace.save();
        assert_eq!(Workspace::load(&saved).unwrap().save(), saved); // R1
        efx_remove_fixture(&mut workspace, 7, 0, 0).unwrap();
        assert_eq!(
            function_element(&workspace, 7)
                .children_named("Fixture")
                .count(),
            0
        );
        assert!(efx_remove_fixture(&mut workspace, 7, 0, 0).is_err());
    }

    #[test]
    fn palette_create_rename_set_value_and_delete() {
        let mut workspace = legacy();
        let id = palette_create(&mut workspace, "Color", " Azul ", "#0000FF");
        let saved = workspace.save();
        assert!(saved.contains("<Palette ID=\""));
        assert_eq!(Workspace::load(&saved).unwrap().save(), saved); // R1

        palette_rename(&mut workspace, id, "Azul Forte").unwrap();
        palette_set_value(&mut workspace, id, "#1020FF").unwrap();
        let element = workspace
            .engine
            .palettes
            .iter()
            .find(|element| element.attr("ID") == Some(id.to_string().as_str()))
            .expect("paleta");
        assert_eq!(element.attr("Name"), Some("Azul Forte"));
        assert_eq!(element.attr("Value"), Some("#1020FF"));
        assert!(palette_rename(&mut workspace, id, "  ").is_err());
        assert!(palette_set_value(&mut workspace, 99, "x").is_err());
        palette_delete(&mut workspace, id).unwrap();
        assert!(palette_delete(&mut workspace, id).is_err());
    }

    #[test]
    fn universe_add_remove_and_round_trip() {
        let mut workspace = legacy(); // 4 universos, as 9 fixtures no universo 0
        let next = patch_add_universe(&mut workspace).unwrap();
        assert_eq!(next, 4);
        let saved = workspace.save();
        assert!(saved.contains("<Universe Name=\"Universe 5\" ID=\"4\"/>"));
        assert_eq!(Workspace::load(&saved).unwrap().save(), saved); // R1

        // Remover o novo (vazio) funciona.
        patch_remove_universe(&mut workspace, 4).unwrap();
        // Universo com fixtures: recusa (decisão do Eric — nada é realocado).
        assert!(patch_remove_universe(&mut workspace, 0).is_err());
        // Universos vazios saem; o último fica (a regra "total <= 1" barra
        // remover quando só resta um).
        assert!(patch_remove_universe(&mut workspace, 1).is_ok());
        assert!(patch_remove_universe(&mut workspace, 2).is_ok());
        assert!(patch_remove_universe(&mut workspace, 3).is_ok()); // resta só o 0
        assert!(patch_remove_universe(&mut workspace, 99).is_err());

        // Num show sem fixtures, o último universo não sai.
        let mut empty = Workspace::load(
            "<?xml version=\"1.0\"?>\n<!DOCTYPE Workspace>\n<Workspace xmlns=\"x\"><Engine><InputOutputMap><Universe Name=\"Universe 1\" ID=\"0\"/></InputOutputMap></Engine></Workspace>",
        )
        .unwrap();
        assert!(patch_remove_universe(&mut empty, 0).is_err());
    }

    #[test]
    fn fixture_add_delete_and_mode() {
        let mut workspace = legacy();
        // O corpus tem 0..6, 8 e 9 → o próximo id é 10.
        let id = fixture_add(&mut workspace, "Generic", "MiniLED", "6ch", 1, 100, "", 6).unwrap();
        assert_eq!(id, 10);
        let element = fixture_of(&workspace, id);
        assert_eq!(element.child("Manufacturer").unwrap().text(), "Generic");
        assert_eq!(element.child("Mode").unwrap().text(), "6ch");
        assert_eq!(element.child("Name").unwrap().text(), "MiniLED #11");
        assert_eq!(element.child("Universe").unwrap().text(), "1");
        assert_eq!(element.child("Channels").unwrap().text(), "6");

        // Sobreposição é permitida (a ordem do arquivo define a dona do canal)
        // e o runtime carrega a fixture nova.
        let overlap = fixture_add(
            &mut workspace,
            "Generic",
            "MiniLED",
            "6ch",
            0,
            0,
            "Overlap",
            6,
        )
        .unwrap();
        assert_eq!(
            fixture_of(&workspace, overlap)
                .child("Name")
                .unwrap()
                .text(),
            "Overlap"
        );
        let doc = crate::doc::Doc::from_workspace(&workspace, &crate::doc::FixtureDefCache::new());
        assert_eq!(doc.owner_of(0), Some(0)); // a primeira continua primária

        // Apagar a fixture 0 limpa os valores de cena dela e os heads dos grupos.
        fixture_delete(&mut workspace, 0).unwrap();
        assert!(
            workspace
                .engine
                .fixtures
                .iter()
                .all(|fixture| fixture.id() != 0)
        );
        for function in &workspace.engine.functions {
            assert!(
                function
                    .element
                    .children_named("FixtureVal")
                    .all(|value| value.attr("ID") != Some("0")),
                "cena {} ficou com FixtureVal 0",
                function.id()
            );
        }
        for group in &workspace.engine.fixture_groups {
            assert!(
                group
                    .children_named("Head")
                    .all(|head| head.attr("Fixture") != Some("0"))
            );
        }
        // E o runtime reflete (a dona do canal 0 passa a ser a fixture 1).
        let doc = crate::doc::Doc::from_workspace(&workspace, &crate::doc::FixtureDefCache::new());
        assert_eq!(doc.owner_of(16), Some(1));

        fixture_set_mode(&mut workspace, 1, "6ch", 6).unwrap();
        assert_eq!(
            fixture_of(&workspace, 1).child("Mode").unwrap().text(),
            "6ch"
        );
        assert!(fixture_delete(&mut workspace, 999).is_err());
        assert!(fixture_add(&mut workspace, "X", "Y", "m", 0, 600, "", 1).is_err());
    }

    #[test]
    fn fixture_replace_keeps_identity_and_remaps_scene_channels() {
        let mut workspace = legacy();
        fixture_replace(&mut workspace, 1, "China", "MiniLed RGBW", "6ch", 6).unwrap();
        let element = fixture_of(&workspace, 1);
        assert_eq!(element.child("Manufacturer").unwrap().text(), "China");
        assert_eq!(element.child("Model").unwrap().text(), "MiniLed RGBW");
        assert_eq!(element.child("Mode").unwrap().text(), "6ch");
        assert_eq!(element.child("Channels").unwrap().text(), "6");
        assert_eq!(element.child("ID").unwrap().text(), "1");
        assert_eq!(element.child("Name").unwrap().text(), "MiniLED #2");
        assert_eq!(element.child("Universe").unwrap().text(), "0");
        assert_eq!(element.child("Address").unwrap().text(), "16");

        // Cena 5, fixture 1: "0,255,1,0" → canais 0/1 trocados.
        scene_remap_fixture_channels(&mut workspace, 1, &[(0, 1), (1, 0)]);
        let fixture_val = function_element(&workspace, 5)
            .children_named("FixtureVal")
            .find(|value| value.attr("ID") == Some("1"))
            .unwrap()
            .clone();
        assert_eq!(fixture_val.text(), "0,0,1,255");
        let channels_group = |id: u32| {
            workspace
                .engine
                .channels_groups
                .iter()
                .find(|group| {
                    group.attr("ID").and_then(|value| value.parse::<u32>().ok()) == Some(id)
                })
                .unwrap()
                .text()
        };
        assert_eq!(channels_group(0), "0,0,1,1,2,0,3,0,4,0,5,0,6,0,9,0");
        assert_eq!(channels_group(2), "0,1,1,0,2,1,3,1,4,1,5,1,6,1,9,1");

        // Canal sem correspondência no destino é descartado; sem pares, o
        // `<FixtureVal>` some.
        let mut mapped = legacy();
        scene_remap_fixture_channels(&mut mapped, 1, &[(0, 1)]);
        let fixture_val = function_element(&mapped, 5)
            .children_named("FixtureVal")
            .find(|value| value.attr("ID") == Some("1"))
            .unwrap()
            .clone();
        assert_eq!(fixture_val.text(), "1,255");

        let mut dropped = legacy();
        scene_remap_fixture_channels(&mut dropped, 1, &[]);
        assert!(
            function_element(&dropped, 5)
                .children_named("FixtureVal")
                .all(|value| value.attr("ID") != Some("1"))
        );

        assert!(fixture_replace(&mut workspace, 1, "China", "MiniLed RGBW", "6ch", 0).is_err());
        assert!(fixture_replace(&mut workspace, 999, "China", "MiniLed RGBW", "6ch", 6).is_err());
    }

    fn group_of(workspace: &Workspace, id: u32) -> Element {
        workspace
            .engine
            .fixture_groups
            .iter()
            .find(|group| group_id(group) == Some(id))
            .expect("grupo")
            .clone()
    }

    #[test]
    fn group_create_set_fixtures_and_delete() {
        let mut workspace = legacy();
        // O corpus tem os grupos 0 e 1 → o próximo id é 2.
        let id = group_create(&mut workspace, "");
        assert_eq!(id, 2);
        let element = group_of(&workspace, id);
        assert_eq!(element.child("Name").unwrap().text(), "Grupo 3");
        assert_eq!(element.child("Size").unwrap().attr("X"), Some("0"));
        assert_eq!(element.child("Size").unwrap().attr("Y"), Some("0"));
        assert_eq!(element.children_named("Head").count(), 0);

        // Rename (issue 35): troca o <Name>; vazio e grupo inexistente são erro.
        group_rename(&mut workspace, id, "  Palco Novo ").unwrap();
        assert_eq!(
            group_of(&workspace, id).child("Name").unwrap().text(),
            "Palco Novo"
        );
        assert!(group_rename(&mut workspace, id, "   ").is_err());
        assert!(group_rename(&mut workspace, 99, "X").is_err());

        // Duplicata ignorada, ordem preservada; grade n×1 com texto do head 0.
        group_set_fixtures(&mut workspace, id, &[2, 1, 2]).unwrap();
        let element = group_of(&workspace, id);
        assert_eq!(element.child("Size").unwrap().attr("X"), Some("2"));
        assert_eq!(element.child("Size").unwrap().attr("Y"), Some("1"));
        let heads: Vec<(Option<&str>, Option<&str>, Option<&str>, String)> = element
            .children_named("Head")
            .map(|head| {
                (
                    head.attr("X"),
                    head.attr("Y"),
                    head.attr("Fixture"),
                    head.text(),
                )
            })
            .collect();
        assert_eq!(
            heads,
            vec![
                (Some("0"), Some("0"), Some("2"), "0".into()),
                (Some("1"), Some("0"), Some("1"), "0".into()),
            ]
        );

        // Round-trip: o grupo salvo recarrega tipado (doc).
        let saved = workspace.save();
        let reloaded = Workspace::load(&saved).unwrap();
        let typed = crate::doc::fixture_group_from_element(&group_of(&reloaded, id));
        assert_eq!(typed.id, id);
        assert_eq!(typed.name, "Palco Novo");
        assert_eq!(typed.size, (2, 1));
        assert_eq!(
            typed
                .heads
                .iter()
                .map(|head| head.fixture)
                .collect::<Vec<_>>(),
            vec![2, 1]
        );

        // Fixture inexistente é erro; apagar limpa e a segunda vez falha.
        assert!(group_set_fixtures(&mut workspace, id, &[999]).is_err());
        group_delete(&mut workspace, id).unwrap();
        assert!(
            workspace
                .engine
                .fixture_groups
                .iter()
                .all(|group| group_id(group) != Some(id))
        );
        assert!(group_delete(&mut workspace, id).is_err());
    }

    #[test]
    fn group_set_layout_and_membership_preserve_matrix() {
        let mut workspace = legacy();
        let id = group_create(&mut workspace, "Grade");
        group_set_layout(
            &mut workspace,
            id,
            (2, 2),
            &[(0, 0, 0, 0), (1, 0, 1, 0), (0, 1, 2, 0)],
        )
        .unwrap();
        let element = group_of(&workspace, id);
        assert_eq!(element.child("Size").unwrap().attr("X"), Some("2"));
        assert_eq!(element.child("Size").unwrap().attr("Y"), Some("2"));
        assert_eq!(element.children_named("Head").count(), 3);

        // Round-trip: tamanho e posições sobrevivem ao save/load.
        let reloaded = Workspace::load(&workspace.save()).unwrap();
        let typed = crate::doc::fixture_group_from_element(&group_of(&reloaded, id));
        assert_eq!(typed.size, (2, 2));
        assert_eq!(
            typed
                .heads
                .iter()
                .map(|head| (head.x, head.y, head.fixture, head.head))
                .collect::<Vec<_>>(),
            vec![(0, 0, 0, 0), (1, 0, 1, 0), (0, 1, 2, 0)]
        );

        // Editar a composição mantém a grade: a fixture 1 sai e a 3 ocupa a
        // primeira célula livre (1,0); a fixture 2 fica onde estava.
        group_set_fixtures(&mut workspace, id, &[0, 2, 3]).unwrap();
        let element = group_of(&workspace, id);
        assert_eq!(element.child("Size").unwrap().attr("X"), Some("2"));
        assert_eq!(element.child("Size").unwrap().attr("Y"), Some("2"));
        assert_eq!(
            element
                .children_named("Head")
                .map(|head| (
                    head.attr("X"),
                    head.attr("Y"),
                    head.attr("Fixture"),
                    head.text()
                ))
                .collect::<Vec<_>>(),
            vec![
                (Some("0"), Some("0"), Some("0"), "0".into()),
                (Some("1"), Some("0"), Some("3"), "0".into()),
                (Some("0"), Some("1"), Some("2"), "0".into()),
            ]
        );

        // Grade explícita inválida: fora do tamanho, célula repetida, head
        // repetido, fixture inexistente e grade zerada com head.
        assert!(group_set_layout(&mut workspace, id, (1, 1), &[(1, 0, 0, 0)]).is_err());
        assert!(
            group_set_layout(&mut workspace, id, (2, 2), &[(0, 0, 0, 0), (0, 0, 1, 0)]).is_err()
        );
        assert!(
            group_set_layout(&mut workspace, id, (2, 2), &[(0, 0, 0, 0), (1, 0, 0, 0)]).is_err()
        );
        assert!(group_set_layout(&mut workspace, id, (2, 2), &[(0, 0, 999, 0)]).is_err());
        assert!(group_set_layout(&mut workspace, id, (0, 0), &[(0, 0, 0, 0)]).is_err());
        assert!(group_set_layout(&mut workspace, 99, (1, 1), &[]).is_err());

        // Grade vazia é válida (limpa a matriz, mantém o tamanho).
        group_set_layout(&mut workspace, id, (2, 2), &[]).unwrap();
        assert_eq!(group_of(&workspace, id).children_named("Head").count(), 0);
    }

    #[test]
    fn console_set_cell_binds_and_clears_slots() {
        let mut workspace = legacy();
        let first = workspace.engine.functions[0].id();
        let second = workspace.engine.functions[1].id();

        // Cria a página e vincula (o bloco é opcional no `.qxw`).
        console_set_cell(&mut workspace, 0, 5, Some(first)).unwrap();
        assert_eq!(workspace.engine.console_pages.len(), 1);
        assert_eq!(cell_of(&workspace, 0, 5), Some(first));

        // Re-vincular o mesmo slot troca a função (não duplica); limpar solta.
        console_set_cell(&mut workspace, 0, 5, Some(second)).unwrap();
        assert_eq!(cell_of(&workspace, 0, 5), Some(second));
        assert_eq!(
            workspace.engine.console_pages[0]
                .children_named("Cell")
                .count(),
            1
        );
        console_set_cell(&mut workspace, 0, 5, None).unwrap();
        assert_eq!(cell_of(&workspace, 0, 5), None);

        // Ordem por slot (escrita estável) e round-trip byte-estável.
        console_set_cell(&mut workspace, 0, 9, Some(first)).unwrap();
        console_set_cell(&mut workspace, 0, 2, Some(second)).unwrap();
        let slots: Vec<Option<u32>> = workspace.engine.console_pages[0]
            .children_named("Cell")
            .map(cell_slot)
            .collect();
        assert_eq!(slots, vec![Some(2), Some(9)]);
        let saved = workspace.save();
        assert_eq!(Workspace::load(&saved).unwrap().save(), saved);

        // Slot fora da página e função inexistente são erro.
        assert!(console_set_cell(&mut workspace, 0, CONSOLE_SLOTS, Some(first)).is_err());
        assert!(console_set_cell(&mut workspace, 0, 0, Some(9999)).is_err());
    }

    #[test]
    fn console_pages_can_be_named_reused_and_bound() {
        let mut workspace = legacy();
        let page = console_add_page_named(&mut workspace, "Cores");
        assert_eq!(console_page_id_by_name(&workspace, "Cores"), Some(page));
        assert_eq!(console_page_id_by_name(&workspace, "Movess"), None);
        assert_eq!(console_add_page(&mut workspace), page + 1);

        let scene = scene_create(&mut workspace, "Palco · Vermelho");
        console_set_cell(&mut workspace, page, 0, Some(scene)).unwrap();
        assert!(console_function_bound(&workspace, scene));
        assert!(!console_function_bound(&workspace, scene + 1));

        let saved = workspace.save();
        assert!(saved.contains("<Name>Cores</Name>"));
        let reloaded = Workspace::load(&saved).unwrap();
        assert_eq!(reloaded.save(), saved); // R1
        assert_eq!(console_page_id_by_name(&reloaded, "Cores"), Some(page));
    }

    #[test]
    fn console_shortcuts_save_sorted_and_round_trip() {
        let mut workspace = legacy();
        let first = workspace.engine.functions[0].id();
        // Chaves duplicadas: a última vence; a ordem é estável (R1).
        console_set_shortcuts(
            &mut workspace,
            &[
                ("q".to_string(), first),
                ("1".to_string(), first),
                ("q".to_string(), first),
            ],
        )
        .unwrap();
        let saved = workspace.save();
        let block = saved
            .split("<ConsoleShortcuts>")
            .nth(1)
            .expect("bloco ConsoleShortcuts");
        assert!(block.find("Key=\"1\"").unwrap() < block.find("Key=\"q\"").unwrap());
        assert_eq!(Workspace::load(&saved).unwrap().save(), saved); // R1

        // Vazio remove o bloco; função inexistente é erro.
        assert!(console_set_shortcuts(&mut workspace, &[("x".into(), 9999)]).is_err());
        console_set_shortcuts(&mut workspace, &[]).unwrap();
        assert!(workspace.engine.console_shortcuts.is_none());
    }

    #[test]
    fn console_faders_save_sorted_and_validate_targets() {
        let mut workspace = legacy();
        let scene = workspace
            .engine
            .functions
            .iter()
            .find(|function| function.kind == FunctionKind::Scene)
            .unwrap()
            .id();
        let matrix = workspace
            .engine
            .functions
            .iter()
            .find(|function| function.kind == FunctionKind::RgbMatrix)
            .unwrap()
            .id();

        // Temp exige cena; velocidade aceita cena e matriz.
        assert!(
            console_set_fader(
                &mut workspace,
                0,
                Some(matrix),
                crate::workspace::ConsoleFaderMode::Temp,
                None,
            )
            .is_err()
        );
        console_set_fader(
            &mut workspace,
            2,
            Some(scene),
            crate::workspace::ConsoleFaderMode::Temp,
            None,
        )
        .unwrap();
        console_set_fader(
            &mut workspace,
            0,
            Some(scene),
            crate::workspace::ConsoleFaderMode::Intensity,
            None,
        )
        .unwrap();
        console_set_fader(
            &mut workspace,
            1,
            Some(matrix),
            crate::workspace::ConsoleFaderMode::Speed,
            None,
        )
        .unwrap();
        assert!(
            console_set_fader(
                &mut workspace,
                8,
                Some(scene),
                crate::workspace::ConsoleFaderMode::Temp,
                None,
            )
            .is_err()
        );

        let saved = workspace.save();
        let block = saved
            .split("<ConsoleFaders>")
            .nth(1)
            .expect("bloco ConsoleFaders");
        let slots: Vec<usize> = ["Slot=\"0\"", "Slot=\"1\"", "Slot=\"2\""]
            .iter()
            .map(|slot| block.find(slot).unwrap())
            .collect();
        assert!(slots[0] < slots[1] && slots[1] < slots[2]);
        assert!(block.contains("Mode=\"temp\""));
        assert_eq!(Workspace::load(&saved).unwrap().save(), saved); // R1

        // Limpar o último fader remove o bloco; fader inexistente é erro.
        for slot in 0..3 {
            console_set_fader(
                &mut workspace,
                slot,
                None,
                crate::workspace::ConsoleFaderMode::Intensity,
                None,
            )
            .unwrap();
        }
        assert!(workspace.engine.console_faders.is_none());
        assert!(
            console_set_fader(
                &mut workspace,
                0,
                Some(9999),
                crate::workspace::ConsoleFaderMode::Intensity,
                None,
            )
            .is_err()
        );
    }

    #[test]
    fn function_delete_clears_its_console_cell() {
        let mut workspace = legacy();
        let id = workspace.engine.functions[0].id();
        console_set_cell(&mut workspace, 0, 3, Some(id)).unwrap();
        function_delete(&mut workspace, id).unwrap();
        assert_eq!(cell_of(&workspace, 0, 3), None);
    }

    #[test]
    fn console_cell_scene_reports_scene_and_clear_values_keeps_speed() {
        let mut workspace = legacy();
        let scene = scene_create(&mut workspace, "Alvo");
        scene_set_value(&mut workspace, scene, 0, 1, 200).unwrap();
        scene_set_value(&mut workspace, scene, 0, 2, 100).unwrap();

        // Slot vazio → None; vinculado a uma cena → Some.
        assert_eq!(console_cell_scene(&workspace, 0, 3), None);
        console_set_cell(&mut workspace, 0, 3, Some(scene)).unwrap();
        assert_eq!(console_cell_scene(&workspace, 0, 3), Some(scene));

        // Vinculado a uma matriz (id 4 no corpus): a função aparece, mas não é cena.
        let matrix = workspace
            .engine
            .functions
            .iter()
            .find(|function| function.kind == FunctionKind::RgbMatrix)
            .map(|function| function.id())
            .expect("matriz no corpus");
        console_set_cell(&mut workspace, 0, 4, Some(matrix)).unwrap();
        assert_eq!(console_cell_function(&workspace, 0, 4), Some(matrix));
        assert_eq!(console_cell_scene(&workspace, 0, 4), None);

        // Limpar valores zera os `FixtureVal` e preserva o `Speed`.
        scene_clear_values(&mut workspace, scene).unwrap();
        let element = function_element(&workspace, scene);
        assert_eq!(element.children_named("FixtureVal").count(), 0);
        assert_eq!(element.children_named("Speed").count(), 1);

        // Limpar uma função que não é cena é erro.
        assert!(scene_clear_values(&mut workspace, matrix).is_err());
    }

    fn cell_of(workspace: &Workspace, page: u32, slot: u32) -> Option<u32> {
        workspace
            .engine
            .console_pages
            .iter()
            .find(|element| page_id(element) == Some(page))?
            .children_named("Cell")
            .find(|cell| cell_slot(cell) == Some(slot))
            .and_then(cell_function)
    }

    fn find_widget(element: &Element, id: u32) -> Option<Element> {
        for node in &element.children {
            if let Node::Element(child) = node {
                if child.attr("ID").and_then(|v| v.parse::<u32>().ok()) == Some(id) {
                    return Some(child.clone());
                }
                if let Some(found) = find_widget(child, id) {
                    return Some(found);
                }
            }
        }
        None
    }

    fn widget_of(workspace: &Workspace, id: u32) -> Element {
        find_widget(workspace.virtual_console.as_ref().unwrap(), id).expect("widget")
    }

    #[test]
    fn vc_geometry_caption_and_function() {
        let mut workspace = legacy();
        vc_set_geometry(&mut workspace, 2, 10, 20, 100, 50).unwrap();
        vc_set_caption(&mut workspace, 2, "Novo").unwrap();
        let widget = widget_of(&workspace, 2);
        assert_eq!(widget.attr("Caption"), Some("Novo"));
        let state = widget.child("WindowState").unwrap();
        assert_eq!(state.attr("X"), Some("10"));
        assert_eq!(state.attr("Width"), Some("100"));

        // Função do botão 2 (Scene 5) → 6.
        vc_set_function(&mut workspace, 2, Some(6)).unwrap();
        let widget = widget_of(&workspace, 2);
        assert_eq!(widget.child("Function").unwrap().attr("ID"), Some("6"));
        // Liga o slider 10 (Playback) na cena 6.
        vc_set_function(&mut workspace, 10, Some(6)).unwrap();
        let widget = widget_of(&workspace, 10);
        let playback = widget.child("Playback").unwrap().clone();
        assert_eq!(playback.child("Function").unwrap().text().trim(), "6");
        vc_set_function(&mut workspace, 10, None).unwrap();
        let widget = widget_of(&workspace, 10);
        assert!(
            widget
                .child("Playback")
                .unwrap()
                .child("Function")
                .is_none()
        );
        // `VirtualConsole` segue parseável.
        let vc = workspace.virtual_console.clone().unwrap();
        let _ = VirtualConsole::from_element(&vc);
    }
}
