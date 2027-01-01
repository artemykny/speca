use super::{Name, SHOP, syntax};
use app::models::inspector::{
    Group::{Brief, Content},
    Inspector,
};
use components::Theme;
use gpui::HighlightStyle;
use serde_json::Value;
use std::{collections::HashSet, ops::Range, sync::LazyLock};
use tree_sitter::{Query, QueryCursor, StreamingIterator};

pub(super) fn highlight(code: &str, t: Theme) -> Vec<(Range<usize>, HighlightStyle)> {
    highlight_tree(code, &syntax::parse(code), t)
}

pub(super) fn highlight_tree(
    code: &str,
    tree: &tree_sitter::Tree,
    t: Theme,
) -> Vec<(Range<usize>, HighlightStyle)> {
    static QUERY: LazyLock<Query> = LazyLock::new(|| {
        Query::new(
            &tree_sitter_go::LANGUAGE.into(),
            tree_sitter_go::HIGHLIGHTS_QUERY,
        )
        .unwrap()
    });
    let mut cursor = QueryCursor::new();
    let mut captures = cursor.captures(&QUERY, tree.root_node(), code.as_bytes());
    let mut end = 0;
    let mut styles = Vec::new();
    while let Some((matched, i)) = captures.next() {
        let c = matched.captures[*i];
        let range = c.node.byte_range();
        if range.start < end {
            continue;
        }
        let color = match QUERY.capture_names()[c.index as usize] {
            "keyword" => t.chart[3],
            "string" => t.chart[2],
            "type" | "function" | "function.builtin" | "function.method" => t.blue(),
            "number" | "constant.builtin" => t.chart[4],
            "comment" => t.muted_foreground,
            _ => continue,
        };
        end = range.end;
        styles.push((
            range,
            HighlightStyle {
                color: Some(color),
                ..Default::default()
            },
        ));
    }
    styles
}

pub(super) fn file(path: Name) -> Name {
    path.find(".go/").map_or(path, |i| &path[..i + 3])
}

pub(super) fn source(model: &Inspector, file: Name) -> &str {
    model
        .value(file, Content, "Source")
        .and_then(Value::as_str)
        .expect("Go source file")
}

pub(super) fn snapshot(model: &Inspector, path: Name) -> app::entities::SourceSnapshot {
    let file = file(path);
    let text = source(model, file);
    let span = range(path, text);
    app::entities::SourceSnapshot {
        file,
        first_line: text[..span.start].bytes().filter(|&b| b == b'\n').count() + 1,
        text: text[span].to_owned(),
    }
}

pub(super) fn range(path: Name, text: &str) -> Range<usize> {
    let file = file(path);
    if file == path {
        return 0..text.len();
    }
    let name = &path[file.len() + 1..];
    let decl = syntax::declarations(text, file.ends_with("_test.go"))
        .unwrap()
        .into_iter()
        .find(|d| d.path == name)
        .unwrap();
    decl.comment.map_or(decl.range.start, |r| r.start)..decl.range.end
}

fn entry(path: Name) -> &'static super::Entry {
    SHOP.iter().find(|e| e.path == path).unwrap()
}

/// The same brief is editable from the entity panel and its Go doc comment.
pub(super) fn brief_changed(model: &mut Inspector, path: Name) {
    let file = file(path);
    if path == file {
        return;
    }
    let mut text = source(model, file).to_owned();
    let decl = syntax::declarations(&text, file.ends_with("_test.go"))
        .unwrap()
        .into_iter()
        .find(|d| d.path == path[file.len() + 1..])
        .unwrap();
    let start = decl.comment.as_ref().map_or(decl.range.start, |r| r.start);
    let indent = text[..start].rsplit('\n').next().unwrap();
    if !indent.trim().is_empty() {
        return;
    }
    let intent = model
        .value(path, Brief, "Intent")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let mut doc = String::new();
    if !intent.is_empty() || decl.comment.is_some() {
        for line in intent.split('\n') {
            doc.push_str("// ");
            doc.push_str(line);
            doc.push('\n');
            doc.push_str(indent);
        }
    }
    text.replace_range(start..decl.range.start, &doc);
    update(model, entry(file), "Source", &Value::String(text));
}

pub(super) fn describe_member(model: &mut Inspector, owner: Name, index: usize, value: &str) {
    let collection = super::member_field(model.catalog().kind(owner)).unwrap();
    let mut fields = model.value(owner, Content, collection).unwrap().clone();
    fields[index]["Description"] = value.into();
    update(model, entry(owner), collection, &fields);
}

// The active catalog defines which declarations belong in the file. A package
// proposal can retire a declaration without shifting its siblings' metadata.
pub(super) fn save(model: &mut Inspector, path: Name, edited: &str) -> Result<(), Name> {
    if model.catalog().document(path).external_source.is_some() {
        return Err("External entities are read-only.");
    }
    let file = file(path);
    let previous = source(model, file);
    let old_comments: HashSet<_> = syntax::declarations(previous, file.ends_with("_test.go"))?
        .into_iter()
        .filter_map(|decl| decl.comment.map(|_| decl.path))
        .collect();
    let mut text = previous.to_owned();
    text.replace_range(range(path, &text), edited);
    let tree = syntax::parse(&text);
    let declarations = syntax::declarations_in(&text, file.ends_with("_test.go"), &tree)?;
    let prefix = format!("{file}/");
    let entries: Vec<_> = model.catalog().children(file).map(entry).collect();
    if entries.len() != declarations.len()
        || entries
            .iter()
            .zip(&declarations)
            .any(|(entry, decl)| entry.kind != decl.kind || entry.path[prefix.len()..] != decl.path)
    {
        return Err("Keep the sample declarations, names and order when editing.");
    }
    let catalog = model.catalog().clone();
    for (entry, mut decl) in entries.into_iter().zip(declarations) {
        if decl.comment.is_some() || old_comments.contains(&decl.path) {
            let value = Value::String(
                decl.comment
                    .map(|r| syntax::comment_text(&text, r))
                    .unwrap_or_default(),
            );
            if entry.values["Brief"]["Intent"] == value {
                model.revert(entry.key(), Brief, "Intent");
            } else {
                model.change(entry.key(), Brief, "Intent", value);
            }
        }
        if let Some(collection) = super::member_field(decl.kind)
            && let Some(fields) = decl.content[collection].as_array_mut()
        {
            let previous = model
                .value(entry.key(), Content, collection)
                .unwrap()
                .as_array()
                .unwrap();
            let same_shape = fields.len() == previous.len();
            for (index, field) in fields.iter_mut().enumerate() {
                if let Some(old) = previous
                    .iter()
                    .find(|item| item["Name"] == field["Name"])
                    .or_else(|| {
                        if same_shape {
                            previous.get(index)
                        } else {
                            None
                        }
                    })
                {
                    field["Description"] = old["Description"].clone();
                }
            }
        }
        for field in catalog.schema(entry.kind).fields {
            if field.group == Content {
                update(model, entry, field.name, &decl.content[field.name]);
            }
        }
    }
    update(
        model,
        entry(file),
        "Imports",
        &syntax::import_values(&text, &tree),
    );
    update(model, entry(file), "Source", &Value::String(text));
    Ok(())
}

fn update(model: &mut Inspector, entry: &'static super::Entry, field: Name, value: &Value) {
    if entry.values["Content"][field] == *value {
        model.revert(entry.key(), Content, field);
    } else {
        model.change(entry.key(), Content, field, value.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::{
        catalog,
        go::{PLACE_ORDER, SERVICE},
    };

    #[test]
    fn file_edits_update_imports_fields_and_signatures_without_new_entities() {
        let mut model = Inspector::new(catalog());
        let text = source(&model, SERVICE)
            .replace("\"shop/internal/cart\"", "basket \"shop/internal/cart\"")
            .replace("cart.Cart", "basket.Cart\n\tNotes string")
            .replace(
                "Save(order orders.Order)",
                "Save(order orders.Order) error\n\tRemove(id orders.ID)",
            );
        save(&mut model, SERVICE, &text).unwrap();
        assert_eq!(
            model.value(SERVICE, Content, "Imports").unwrap()[2]["Alias"],
            "basket"
        );
        let fields = model
            .value(
                "Code/shop/internal/checkout/service.go/Request",
                Content,
                "Fields",
            )
            .unwrap();
        assert_eq!(fields[2]["Type"], "basket.Cart");
        assert_eq!(fields[2]["Description"], "Items being purchased");
        assert_eq!(fields[3]["Name"], "Notes");
        let methods = model
            .value(
                "Code/shop/internal/checkout/service.go/OrderRepository",
                Content,
                "Methods",
            )
            .unwrap();
        assert_eq!(methods[0]["Results"], "error");
        assert_eq!(methods[1]["Name"], "Remove");
        let layout =
            super::super::links::layout(&model, SERVICE, &text, &syntax::parse(&text), true);
        assert_eq!(
            layout.links[&text.find("basket.Cart").unwrap()].target,
            "Code/shop/internal/cart/cart.go/Cart"
        );
    }

    #[test]
    fn file_edits_move_declaration_ranges_on_one_branch_only() {
        let mut branch = Inspector::new(catalog());
        let original = Inspector::new(catalog());
        let initial = source(&original, SERVICE);
        let edited = initial
            .replace("package checkout", "package checkout\n\n// Guest orders")
            .replace("return saved, nil", "return saved, nil // already paid");
        save(&mut branch, SERVICE, &edited).unwrap();
        let method = &edited[range(PLACE_ORDER, &edited)];
        assert!(method.contains("func (s *Service) PlaceOrder"));
        assert!(method.contains("already paid"));
        assert_eq!(source(&original, SERVICE), initial);
        assert!(branch.changed(PLACE_ORDER, Content, "Body").is_some());
        assert!(save(&mut branch, PLACE_ORDER, "func () PlaceOrder() {}").is_err());
        assert_eq!(source(&branch, SERVICE), edited);
        save(&mut branch, SERVICE, initial).unwrap();
        assert!(branch.changed(PLACE_ORDER, Content, "Body").is_none());
    }
}
