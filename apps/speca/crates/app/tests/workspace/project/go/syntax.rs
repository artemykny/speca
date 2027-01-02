use super::Name;
use serde_json::{Value, json};
use std::ops::Range;
use tree_sitter::{Node, Parser, Tree};

pub(super) struct Declaration {
    /// Name within the declaring file.
    pub path: String,
    pub kind: Name,
    pub range: Range<usize>,
    pub symbol: Range<usize>,
    pub comment: Option<Range<usize>>,
    pub members: Vec<Range<usize>>,
    pub content: Value,
}

pub(super) fn parse(source: &str) -> Tree {
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_go::LANGUAGE.into())
        .unwrap();
    parser.parse(source, None).unwrap()
}

pub(super) fn children(node: Node<'_>) -> impl Iterator<Item = Node<'_>> {
    (0..node.named_child_count()).filter_map(move |i| node.named_child(i))
}

pub(super) fn imports(source: &str, tree: &Tree) -> Vec<(Range<usize>, Value)> {
    let mut imports = Vec::new();
    for node in children(tree.root_node()).filter(|n| n.kind() == "import_declaration") {
        let list = children(node)
            .find(|n| n.kind() == "import_spec_list")
            .unwrap_or(node);
        for spec in children(list).filter(|n| n.kind() == "import_spec") {
            if let Some(path) = spec.child_by_field_name("path") {
                imports.push((
                    path.byte_range(),
                    json!({
                        "Path":source[path.byte_range()].trim_matches(['"','`']),
                        "Alias":field(source,spec,"name")
                    }),
                ));
            }
        }
    }
    imports
}

pub(super) fn import_values(source: &str, tree: &Tree) -> Value {
    Value::Array(
        imports(source, tree)
            .into_iter()
            .map(|(_, value)| value)
            .collect(),
    )
}

pub(super) fn declarations(source: &str, test_file: bool) -> Result<Vec<Declaration>, Name> {
    let tree = parse(source);
    declarations_in(source, test_file, &tree)
}

pub(super) fn declarations_in(
    source: &str,
    test_file: bool,
    tree: &Tree,
) -> Result<Vec<Declaration>, Name> {
    if tree.root_node().has_error() {
        return Err("Check the Go syntax.");
    }
    let mut result = Vec::new();
    for node in children(tree.root_node()) {
        match node.kind() {
            "package_clause" | "comment" | "import_declaration" => (),
            "function_declaration" | "method_declaration" => {
                result.push(function(source, node, test_file)?);
            }
            "const_declaration" | "var_declaration" | "type_declaration" => {
                let specs = children(node)
                    .find(|n| n.kind() == "var_spec_list")
                    .unwrap_or(node);
                for spec in children(specs).filter(|n| n.kind() != "comment") {
                    result.push(declaration(source, node, spec)?);
                }
            }
            _ => return Err("Check the top-level Go declarations."),
        }
    }
    Ok(result)
}

fn comment(source: &str, node: Node<'_>) -> Option<Range<usize>> {
    let mut before = node;
    let mut span: Option<Range<usize>> = None;
    while let Some(previous) = before.prev_named_sibling() {
        if previous.kind() != "comment"
            || previous.end_position().row + 1 != before.start_position().row
            || !source[previous.byte_range()].starts_with("//")
            || !source[..previous.start_byte()]
                .rsplit('\n')
                .next()
                .unwrap()
                .trim()
                .is_empty()
        {
            break;
        }
        let end = span.as_ref().map_or(previous.end_byte(), |r| r.end);
        span = Some(previous.start_byte()..end);
        before = previous;
    }
    span
}

pub(super) fn comment_text(source: &str, range: Range<usize>) -> String {
    source[range]
        .lines()
        .map(|line| {
            let line = line.trim_start().strip_prefix("//").unwrap_or(line);
            line.strip_prefix(' ').unwrap_or(line)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn declaration(source: &str, node: Node<'_>, spec: Node<'_>) -> Result<Declaration, Name> {
    // Within a parenthesized block each entry owns only its own source span.
    let range = if source[node.start_byte()..spec.start_byte()].contains('(') {
        spec.byte_range()
    } else {
        node.byte_range()
    };
    let get = |key| field(source, spec, key);
    let name = get("name");
    let ty = get("type");
    let params = parameters(source, spec, "type_parameters");
    let mut members = Vec::new();
    let (kind, label, content) = match spec.kind() {
        "type_spec" => {
            let body = spec.child_by_field_name("type").ok_or("Missing type.")?;
            match body.kind() {
                "struct_type" => {
                    let mut values = Vec::new();
                    if let Some(list) =
                        children(body).find(|n| n.kind() == "field_declaration_list")
                    {
                        for member in children(list).filter(|n| n.kind() == "field_declaration") {
                            let mut cursor = member.walk();
                            let names: Vec<_> =
                                member.children_by_field_name("name", &mut cursor).collect();
                            let ty = field(source, member, "type");
                            let tags = field(source, member, "tag");
                            if names.is_empty() {
                                values.push(
                                    json!({"Name":"","Type":ty,"Tags":tags,"Description":""}),
                                );
                                members.push(member.start_byte()..member.start_byte());
                            }
                            for name in names {
                                values.push(json!({"Name":&source[name.byte_range()],"Type":ty,"Tags":tags,"Description":""}));
                                members.push(name.byte_range());
                            }
                        }
                    }
                    (
                        "Go struct",
                        name.into(),
                        json!({"Name":name, "Type parameters":params, "Fields":values}),
                    )
                }
                "interface_type" => {
                    let mut methods = Vec::new();
                    for method in children(body).filter(|n| n.kind() == "method_elem") {
                        members.push(
                            method
                                .child_by_field_name("name")
                                .ok_or("Missing method name.")?
                                .byte_range(),
                        );
                        methods.push(json!({"Name":field(source,method,"name"),
                            "Parameters":field(source,method,"parameters"),
                            "Results":field(source,method,"result"),
                            "Description":""}));
                    }
                    let embedded: Vec<_> = children(body)
                        .filter(|n| n.kind() == "type_elem")
                        .map(|n| &source[n.byte_range()])
                        .collect();
                    (
                        "Go interface",
                        name.into(),
                        json!({"Name":name, "Type parameters":params, "Embedded interfaces":embedded, "Methods":methods}),
                    )
                }
                _ => (
                    "Go type",
                    name.into(),
                    json!({"Name":name, "Underlying type":ty, "Type parameters":params}),
                ),
            }
        }
        "type_alias" => (
            "Go type alias",
            name.into(),
            json!({"Name":name, "Target type":ty}),
        ),
        "const_spec" => (
            "Go constant",
            name.into(),
            json!({"Name":name, "Type":ty, "Expression":get("value")}),
        ),
        "var_spec" => (
            "Go variable",
            name.into(),
            json!({"Name":name, "Type":ty, "Initializer":get("value")}),
        ),
        _ => return Err("This declaration is outside the sample."),
    };

    Ok(Declaration {
        path: label,
        members,
        comment: comment(
            source,
            if range.start == node.start_byte() {
                node
            } else {
                spec
            },
        ),
        kind,
        range,
        symbol: spec
            .child_by_field_name("name")
            .ok_or("Missing name.")?
            .byte_range(),
        content,
    })
}

fn field<'a>(source: &'a str, node: Node<'_>, key: &str) -> &'a str {
    node.child_by_field_name(key)
        .map_or("", |child| &source[child.byte_range()])
}

fn parameters<'a>(source: &'a str, node: Node<'_>, key: &str) -> Vec<&'a str> {
    let Some(list) = node.child_by_field_name(key) else {
        return vec![];
    };
    if matches!(list.kind(), "parameter_list" | "type_parameter_list") {
        children(list).map(|p| &source[p.byte_range()]).collect()
    } else {
        vec![&source[list.byte_range()]]
    }
}

fn function(source: &str, node: Node<'_>, test_file: bool) -> Result<Declaration, Name> {
    let name = field(source, node, "name");
    let body = field(source, node, "body");
    let mut path = name.to_owned();
    let mut content = json!({"Name":name,"Body":body});
    let kind = if let Some(receiver) = node.child_by_field_name("receiver") {
        let ty = field(
            source,
            receiver
                .named_child(0)
                .ok_or("A method needs a receiver.")?,
            "type",
        )
        .trim_start_matches('*');
        path = format!("{ty}.{name}");
        content["Receiver"] = ty.into();
        "Go method"
    } else if test_file && name.starts_with("Test") {
        "Go test"
    } else if test_file && name.starts_with("Benchmark") {
        "Go benchmark"
    } else if test_file && name.starts_with("Fuzz") {
        "Go fuzz test"
    } else if test_file && name.starts_with("Example") {
        content["Expected output"] = body
            .split_once("// Output:")
            .map_or("", |(_, s)| s.trim_end_matches('}').trim())
            .into();
        "Go example"
    } else {
        content["Type parameters"] = json!(parameters(source, node, "type_parameters"));
        "Go function"
    };
    if matches!(kind, "Go function" | "Go method") {
        content["Parameters"] = json!(parameters(source, node, "parameters"));
        content["Results"] = json!(parameters(source, node, "result"));
    }
    Ok(Declaration {
        path,
        comment: comment(source, node),
        members: Vec::new(),
        kind,
        content,
        range: node.byte_range(),
        symbol: node
            .child_by_field_name("name")
            .ok_or("Missing name.")?
            .byte_range(),
    })
}
