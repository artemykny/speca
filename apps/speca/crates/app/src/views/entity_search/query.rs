use super::Name;
use crate::{
    entities::Catalog,
    models::{
        fields::{Field, Kind},
        inspector::{Group, Inspector},
    },
    views::entity_view::plain_text,
};
use components::Theme;
use gpui::{FontWeight, HighlightStyle, SharedString, StyledText};
use regex::{Regex, RegexBuilder};
use serde_json::Value;

#[derive(Clone, Default)]
pub(super) struct Query {
    pub text: String,
    pub kind: Option<Name>,
    pattern: Option<Regex>,
}

#[derive(Clone, Copy)]
pub(super) struct Hit {
    pub path: Name,
    pub field: Option<(Group, Name)>,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Rank {
    Exact,
    Prefix,
    Name,
    Type,
    Field,
    Path,
}

pub(super) fn entries(catalog: &Catalog) -> impl Iterator<Item = Name> + '_ {
    catalog
        .entries
        .iter()
        .chain(catalog.external_entries())
        .copied()
}

pub(super) fn location(catalog: &Catalog, path: Name) -> String {
    let source = catalog.document(catalog.key(path)).external_source;
    match (source, catalog.parent(path)) {
        (Some(source), Some(parent)) => format!("{source}/{}", catalog.display_path(parent)),
        (Some(source), None) => source.into(),
        (_, Some(parent)) => catalog.display_path(parent),
        (_, None) => "Workspace".into(),
    }
}

fn display(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        Value::Array(values) => values.iter().map(display).collect::<Vec<_>>().join("\n"),
        Value::Object(map) => map
            .iter()
            .map(|(key, value)| format!("{key}  {}", display(value)))
            .collect::<Vec<_>>()
            .join("\n"),
        other => other.to_string(),
    }
}

pub(super) fn fields(model: &Inspector, name: Name) -> impl Iterator<Item = (Field, String)> + '_ {
    let catalog = model.catalog();
    catalog
        .schema(catalog.kind(name))
        .fields
        .iter()
        .filter_map(move |&f| {
            let value = model.value(name, f.group, f.name)?;
            let text = match (f.kind, value.as_str()) {
                (Kind::Markdown, Some(text)) => plain_text(text),
                (Kind::Entity(_), Some(key)) => catalog.reference_label(key).to_string(),
                _ => display(value),
            };
            (!text.trim().is_empty()).then_some((f, text))
        })
}

impl Query {
    pub fn set_text(&mut self, text: &str) {
        self.text = text.into();
        let term = text.trim();
        self.pattern = if term.is_empty() {
            None
        } else {
            RegexBuilder::new(&regex::escape(term))
                .case_insensitive(true)
                .build()
                .ok()
        };
    }

    pub fn results(&self, model: &Inspector) -> Vec<Hit> {
        let catalog = model.catalog();
        let empty = self.text.trim().is_empty();
        let mut results = Vec::new();
        for path in entries(catalog) {
            let name = catalog.key(path);
            let kind = catalog.kind(name);
            if self.kind.is_some_and(|filter| kind != filter) {
                continue;
            }
            let mut hit = Hit { path, field: None };
            let rank = if empty {
                Rank::Name
            } else if let Some(pattern) = &self.pattern {
                let label = catalog.label(path);
                if let Some(found) = pattern.find(&label) {
                    match (found.start(), found.end()) {
                        (0, n) if n == label.len() => Rank::Exact,
                        (0, _) => Rank::Prefix,
                        _ => Rank::Name,
                    }
                } else if pattern.is_match(kind) {
                    Rank::Type
                } else if let Some((field, _)) =
                    fields(model, name).find(|(_, value)| pattern.is_match(value))
                {
                    hit.field = Some((field.group, field.name));
                    Rank::Field
                } else if pattern.is_match(&catalog.display_path(path)) {
                    Rank::Path
                } else {
                    continue;
                }
            } else {
                continue;
            };
            results.push((rank, hit));
        }
        // Keep tree order within each rank, even for entities with identical labels.
        results.sort_by_key(|(rank, _)| *rank);
        results.into_iter().map(|(_, hit)| hit).collect()
    }

    pub fn highlight(&self, value: impl Into<SharedString>, t: Theme) -> StyledText {
        let value = value.into();
        let text = StyledText::new(value.clone());
        let Some(pattern) = &self.pattern else {
            return text;
        };
        let style = HighlightStyle {
            color: Some(t.selection_text()),
            font_weight: Some(FontWeight::SEMIBOLD),
            background_color: Some(t.selection_fill()),
            ..Default::default()
        };
        text.with_highlights(pattern.find_iter(&value).map(|m| (m.range(), style)))
    }

    pub fn matching_line(&self, text: &str) -> String {
        let line = text
            .lines()
            .find(|line| self.pattern.as_ref().is_some_and(|p| p.is_match(line)))
            .unwrap_or(text);
        self.excerpt(line.trim().trim_start_matches("•  "), 16, 90)
    }

    /// Keep a match in view even when it's far into a long field or source file.
    pub fn excerpt(&self, text: &str, before: usize, after: usize) -> String {
        let found = self.pattern.as_ref().and_then(|p| p.find(text));
        let offset = found.map_or(0, |m| m.start());
        let mut start = text.ceil_char_boundary(offset.saturating_sub(before));
        if start > 0
            && let Some(boundary) = text[start..offset].find(char::is_whitespace)
        {
            start += boundary;
        }
        let end = text.floor_char_boundary((offset + after).min(text.len()));
        let mut excerpt = text[start..end].trim().to_owned();
        if start > 0 {
            excerpt.insert(0, '…');
        }
        if end < text.len() {
            excerpt.push('…');
        }
        excerpt
    }
}
