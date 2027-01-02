use super::{Name, syntax::Declaration};
use std::{collections::BTreeMap, ops::Range};

/// Non-overlapping source ranges. A member can change its name without
/// changing the identity of its text input, or losing its description.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Member,
    Type,
    Signature,
    Value,
    Body,
    Imports,
}

impl Kind {
    pub fn label(self) -> Name {
        match self {
            Self::Member => "name",
            Self::Type => "type",
            Self::Signature => "signature",
            Self::Value => "value",
            Self::Body => "body",
            Self::Imports => "imports",
        }
    }
}

pub(super) struct Region {
    pub owner: Name,
    pub kind: Kind,
    pub index: usize,
    pub span: Range<usize>,
}

#[derive(Default)]
pub(super) struct Regions(pub BTreeMap<usize, Region>);

impl Regions {
    fn add(&mut self, owner: Name, kind: Kind, index: usize, span: Range<usize>) {
        if span.start < span.end || matches!(kind, Kind::Body | Kind::Imports) {
            self.0.insert(
                span.start,
                Region {
                    owner,
                    kind,
                    index,
                    span,
                },
            );
        }
    }

    pub fn imports(&mut self, file: Name, index: usize, code: &str, span: Range<usize>) {
        let block = &code[span.clone()];
        let start = block.find('(').filter(|_| block.trim_end().ends_with(')'));
        let range = if let Some(open) = start {
            inner(code, span.start + open..span.end)
        } else {
            span.start + block.len() - block.trim_start_matches("import").trim_start().len()
                ..span.end
        };
        self.add(file, Kind::Imports, index, range);
    }

    pub fn declaration(&mut self, owner: Name, code: &str, decl: &Declaration) {
        let end = decl.range.end;
        let after = decl.symbol.end;
        if let Some(body) = decl.content["Body"].as_str().filter(|s| s.starts_with('{')) {
            let brace = end - body.len();
            let gap = usize::from(code[after..brace].ends_with(' '));
            self.add(owner, Kind::Signature, 0, after..brace - gap);
            self.add(owner, Kind::Body, 0, inner(code, brace..end));
        } else if matches!(
            decl.kind,
            "Go constant" | "Go variable" | "Go type" | "Go type alias"
        ) {
            let tail = &code[after..end];
            let value = tail.split_once('=').map_or(tail, |(_, v)| v).trim_start();
            let kind = if decl.kind.starts_with("Go type") {
                Kind::Type
            } else {
                Kind::Value
            };
            let spaces = code[end..].bytes().take_while(|&b| b == b' ').count();
            self.add(owner, kind, 0, end - value.len()..end + spaces);
        }
        for (index, member) in decl.members.iter().enumerate() {
            if member.is_empty() {
                continue;
            }
            self.add(owner, Kind::Member, index, member.clone());
            let rest = &code[member.end..end];
            let line = rest.split('\n').next().unwrap();
            let value = line.trim_start();
            if value.starts_with(',') || value.is_empty() {
                continue;
            }
            let kind = if decl.kind == "Go interface" {
                Kind::Signature
            } else {
                Kind::Type
            };
            self.add(
                owner,
                kind,
                index,
                member.end + line.len() - value.len()..member.end + line.len(),
            );
        }
    }
}

fn inner(code: &str, span: Range<usize>) -> Range<usize> {
    let mut start = span.start + 1;
    let mut end = span.end - 1;
    if code[start..end].starts_with('\n') && code[start..end].ends_with('\n') && end > start + 1 {
        start += 1;
        end -= 1;
    }
    start..end
}
