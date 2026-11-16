//! Infraestrutura XML mínima: árvore própria (ordem preservada) + escrita
//! determinística. É a base da preservação de conteúdo não-modelado (R5 do
//! corpus) e da estabilidade da segunda escrita (R1).

use std::fmt;

/// Nó da árvore: elemento ou texto (whitespace puro é descartado na leitura).
#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    Element(Element),
    Text(String),
}

/// Elemento com atributos **na ordem do arquivo** e filhos na ordem do arquivo.
#[derive(Debug, Clone, PartialEq)]
pub struct Element {
    pub name: String,
    pub attrs: Vec<(String, String)>,
    pub children: Vec<Node>,
}

impl Element {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            attrs: Vec::new(),
            children: Vec::new(),
        }
    }

    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }

    pub fn child(&self, name: &str) -> Option<&Element> {
        self.children_named(name).next()
    }

    pub fn children_named<'a>(&'a self, name: &str) -> impl Iterator<Item = &'a Element> + 'a {
        let name = name.to_string();
        self.children.iter().filter_map(move |node| match node {
            Node::Element(element) if element.name == name => Some(element),
            _ => None,
        })
    }

    /// Texto concatenado dos filhos diretos (sem trim).
    pub fn text(&self) -> String {
        let mut out = String::new();
        for node in &self.children {
            if let Node::Text(text) = node {
                out.push_str(text);
            }
        }
        out
    }

    fn write(&self, out: &mut String, depth: usize) {
        let indent = " ".repeat(depth);
        out.push_str(&indent);
        out.push('<');
        out.push_str(&self.name);
        for (key, value) in &self.attrs {
            out.push(' ');
            out.push_str(key);
            out.push_str("=\"");
            out.push_str(&quick_xml::escape::escape(value));
            out.push('"');
        }
        let has_element_children = self
            .children
            .iter()
            .any(|node| matches!(node, Node::Element(_)));
        let text = self.text();
        if !has_element_children && text.is_empty() {
            out.push_str("/>\n");
            return;
        }
        out.push('>');
        if has_element_children {
            out.push('\n');
            for node in &self.children {
                if let Node::Element(child) = node {
                    child.write(out, depth + 1);
                }
            }
            out.push_str(&indent);
        } else {
            out.push_str(&quick_xml::escape::escape(&text));
        }
        out.push_str("</");
        out.push_str(&self.name);
        out.push_str(">\n");
    }
}

/// Documento: nome do DOCTYPE + raiz.
#[derive(Debug, Clone, PartialEq)]
pub struct Document {
    pub doctype: Option<String>,
    pub root: Element,
}

impl Document {
    /// Formatação determinística (declaração, DOCTYPE, indent de 1 espaço) —
    /// a segunda escrita é byte-estável (R1).
    pub fn to_string(&self) -> String {
        let mut out = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
        if let Some(doctype) = &self.doctype {
            out.push_str("<!DOCTYPE ");
            out.push_str(doctype);
            out.push_str(">\n");
        }
        self.root.write(&mut out, 0);
        out
    }
}

#[derive(Debug)]
pub struct XmlError(pub String);

impl fmt::Display for XmlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "XML inválido: {}", self.0)
    }
}

impl std::error::Error for XmlError {}

/// Lê o documento inteiro numa árvore. Erro de XML é fatal (como no fork).
pub fn parse(input: &str) -> Result<Document, XmlError> {
    use quick_xml::events::Event;

    let mut reader = quick_xml::Reader::from_str(input);
    let mut buf = Vec::new();
    let mut doctype: Option<String> = None;
    let mut stack: Vec<Element> = Vec::new();
    let mut root: Option<Element> = None;

    loop {
        match reader
            .read_event_into(&mut buf)
            .map_err(|e| XmlError(e.to_string()))?
        {
            Event::Start(start) => stack.push(start_element(&start)?),
            Event::Empty(empty) => {
                let element = start_element(&empty)?;
                push_element(&mut stack, &mut root, element);
            }
            Event::End(_) => {
                let element = stack
                    .pop()
                    .ok_or_else(|| XmlError("tag de fechamento sem abertura".into()))?;
                push_element(&mut stack, &mut root, element);
            }
            Event::Text(text) => {
                let value = text
                    .unescape()
                    .map_err(|e| XmlError(e.to_string()))?
                    .into_owned();
                if !value.trim().is_empty() {
                    if let Some(parent) = stack.last_mut() {
                        parent.children.push(Node::Text(value));
                    }
                }
            }
            Event::CData(cdata) => {
                if let Some(parent) = stack.last_mut() {
                    parent.children.push(Node::Text(
                        String::from_utf8_lossy(&cdata.into_inner()).into_owned(),
                    ));
                }
            }
            Event::DocType(doc_type) => {
                let raw = String::from_utf8_lossy(&doc_type.into_inner()).into_owned();
                doctype = raw.split_whitespace().next().map(str::to_string);
            }
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }

    let root = root.ok_or_else(|| XmlError("documento sem elemento raiz".into()))?;
    Ok(Document { doctype, root })
}

fn push_element(stack: &mut Vec<Element>, root: &mut Option<Element>, element: Element) {
    match stack.last_mut() {
        Some(parent) => parent.children.push(Node::Element(element)),
        None => *root = Some(element),
    }
}

fn start_element(start: &quick_xml::events::BytesStart) -> Result<Element, XmlError> {
    let name = String::from_utf8_lossy(start.name().as_ref()).into_owned();
    let mut attrs = Vec::new();
    for attr in start.attributes() {
        let attr = attr.map_err(|e| XmlError(e.to_string()))?;
        let key = String::from_utf8_lossy(attr.key.as_ref()).into_owned();
        let value = attr
            .unescape_value()
            .map_err(|e| XmlError(e.to_string()))?
            .into_owned();
        attrs.push((key, value));
    }
    Ok(Element {
        name,
        attrs,
        children: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_is_stable() {
        let source = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE Workspace>\n<Workspace CurrentWindow=\"VirtualConsole\">\n <Properties>\n  <Grid X=\"80\" Y=\"80\" Visible=\"1\"/>\n </Properties>\n <Frame Caption=\"Cena &amp; Luz\">\n  <Button ID=\"0\">\n   <Name>B1</Name>\n  </Button>\n </Frame>\n</Workspace>\n";
        let document = parse(source).unwrap();
        assert_eq!(document.doctype.as_deref(), Some("Workspace"));
        let first = document.to_string();
        let second = parse(&first).unwrap().to_string();
        assert_eq!(first, second);
        assert!(first.contains("Caption=\"Cena &amp; Luz\""));
        assert!(first.contains("<Grid X=\"80\" Y=\"80\" Visible=\"1\"/>"));
    }

    #[test]
    fn element_without_children_is_self_closing() {
        let mut element = Element::new("Channel");
        element.attrs.push(("Name".into(), "A".into()));
        let document = Document {
            doctype: None,
            root: element,
        };
        assert_eq!(
            document.to_string(),
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<Channel Name=\"A\"/>\n"
        );
    }
}
