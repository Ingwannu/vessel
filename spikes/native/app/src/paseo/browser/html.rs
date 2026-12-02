//! Project parsed HTML into inert native text and explicit user actions.

use html5ever::{
    ParseOpts, local_name, namespace_url, ns, parse_document, tendril::TendrilSink as _,
};
use markup5ever_rcdom::{Handle, NodeData, RcDom};
use vessel_proto::workspace::RelPath;

use super::policy::{Link, anchor, document_link};

pub(super) const MAX_HTML_BYTES: usize = 256 * 1024;
const MAX_BLOCKS: usize = 1024;
const MAX_DEPTH: usize = 96;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Kind {
    #[default]
    Text,
    Heading,
    Bullet,
    Code,
}

pub(super) struct Block {
    pub(super) text: String,
    pub(super) kind: Kind,
    pub(super) link: Option<Link>,
    pub(super) anchor: Option<String>,
}

pub(super) struct Document {
    pub(super) blocks: Vec<Block>,
    pub(super) truncated: bool,
}

#[derive(Default)]
struct Flow {
    kind: Kind,
    link: Option<Link>,
}

enum Visit {
    Enter(Handle, usize),
    Leave(Flow),
}

#[derive(Default)]
struct Projection {
    blocks: Vec<Block>,
    flow: Flow,
    text: String,
    anchor: Option<String>,
    truncated: bool,
}

impl Projection {
    fn flush(&mut self) {
        let text = if self.flow.kind == Kind::Code {
            self.text.trim_end().to_owned()
        } else {
            self.text.split_whitespace().collect::<Vec<_>>().join(" ")
        };
        self.text.clear();
        let anchor = self.anchor.take();
        if !text.is_empty() || anchor.is_some() {
            self.blocks.push(Block {
                kind: self.flow.kind,
                text,
                link: self.flow.link.clone(),
                anchor,
            });
        }
    }

    fn enter(&mut self, node: &Handle, depth: usize, base: &RelPath, pending: &mut Vec<Visit>) {
        match &node.data {
            NodeData::Document => {}
            NodeData::Text { contents } => {
                self.text.push_str(&contents.borrow());
                return;
            }
            NodeData::Element { name, attrs, .. } if name.ns == ns!(html) => {
                let tag = name.local.as_ref();
                if ignored(tag)
                    || attrs
                        .borrow()
                        .iter()
                        .any(|attribute| attribute.name.local == local_name!("hidden"))
                {
                    return;
                }
                if tag == "br" {
                    self.text.push('\n');
                    if self.flow.kind != Kind::Code {
                        self.flush();
                    }
                    return;
                }
                let id = attrs
                    .borrow()
                    .iter()
                    .find(|attribute| attribute.name.local == local_name!("id"))
                    .and_then(|attribute| anchor(&attribute.value));
                let kind = match tag {
                    "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => Some(Kind::Heading),
                    "li" => Some(Kind::Bullet),
                    "pre" => Some(Kind::Code),
                    "p" | "div" | "article" | "section" | "blockquote" | "tr" | "dt" | "dd" => {
                        Some(Kind::Text)
                    }
                    _ => None,
                };
                if kind.is_some() || id.is_some() || tag == "a" {
                    self.flush();
                    let link = if tag == "a" {
                        attrs
                            .borrow()
                            .iter()
                            .find(|attribute| attribute.name.local == local_name!("href"))
                            .and_then(|attribute| document_link(&attribute.value, base))
                    } else {
                        self.flow.link.clone()
                    };
                    let flow = Flow {
                        kind: kind.unwrap_or(self.flow.kind),
                        link,
                    };
                    pending.push(Visit::Leave(std::mem::replace(&mut self.flow, flow)));
                    self.anchor = id;
                }
            }
            NodeData::Element { .. }
            | NodeData::Comment { .. }
            | NodeData::Doctype { .. }
            | NodeData::ProcessingInstruction { .. } => return,
        }
        if depth == MAX_DEPTH {
            self.truncated |= !node.children.borrow().is_empty();
            return;
        }
        pending.extend(
            node.children
                .borrow()
                .iter()
                .rev()
                .map(|child| Visit::Enter(std::rc::Rc::clone(child), depth.saturating_add(1))),
        );
    }
}

fn ignored(tag: &str) -> bool {
    matches!(
        tag,
        "head"
            | "script"
            | "style"
            | "template"
            | "iframe"
            | "frame"
            | "object"
            | "embed"
            | "form"
            | "input"
            | "button"
            | "textarea"
            | "select"
            | "svg"
            | "math"
            | "audio"
            | "video"
            | "canvas"
            | "noscript"
            | "meta"
            | "base"
            | "link"
            | "img"
            | "picture"
            | "source"
    )
}

pub(super) fn parse(source: &str, path: &RelPath) -> Document {
    let dom = parse_document(RcDom::default(), ParseOpts::default()).one(source);
    let mut projection = Projection::default();
    let mut pending = vec![Visit::Enter(std::rc::Rc::clone(&dom.document), 0)];
    while let Some(visit) = pending.pop() {
        if projection.blocks.len() >= MAX_BLOCKS {
            projection.truncated = true;
            break;
        }
        match visit {
            Visit::Enter(node, depth) => projection.enter(&node, depth, path, &mut pending),
            Visit::Leave(previous) => {
                projection.flush();
                projection.flow = previous;
            }
        }
    }
    if projection.blocks.len() < MAX_BLOCKS {
        projection.flush();
    }
    Document {
        blocks: projection.blocks,
        truncated: projection.truncated,
    }
}
