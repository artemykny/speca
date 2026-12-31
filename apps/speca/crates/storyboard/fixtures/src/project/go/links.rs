use super::{
    Name, all_entries, source,
    syntax::{self, children},
};
use app::models::inspector::{Group::Content, Inspector};
use std::{
    collections::{BTreeMap, HashMap},
    ops::Range,
    sync::LazyLock,
};
use tree_sitter::{Node, Tree};

pub(super) struct Link {
    pub end: usize,
    pub target: Name,
    pub declaration: bool,
    pub field: Option<usize>,
}

#[derive(Default)]
pub(super) struct Layout {
    pub regions: super::regions::Regions,
    pub ranges: HashMap<Name, Range<usize>>,
    pub links: BTreeMap<usize, Link>,
    pub descriptions: HashMap<usize, Vec<(Name, usize)>>,
    pub comments: HashMap<usize, (Name, Option<usize>)>,
    pub folds: HashMap<usize, (usize, Name)>,
}

impl Layout {
    fn link(&mut self, range: Range<usize>, target: Name, declaration: bool, field: Option<usize>) {
        self.links.insert(
            range.start,
            Link {
                end: range.end,
                target,
                declaration,
                field,
            },
        );
    }
}

// A file scopes import aliases. The package scopes declarations and methods,
// including methods declared in a different file from their receiver.
static PACKAGES: LazyLock<HashMap<Name, HashMap<Name, Name>>> = LazyLock::new(|| {
    let mut packages = HashMap::<_, HashMap<_, _>>::new();
    for entry in all_entries() {
        let path = entry.key();
        if let Some((source, name)) = path.split_once(".go/") {
            let package = source.rsplit_once('/').unwrap().0;
            packages.entry(package).or_default().insert(name, path);
        }
    }
    packages
});

fn package_for(path: &str) -> Option<Name> {
    PACKAGES
        .keys()
        .copied()
        .find(|p| p.strip_prefix("Code/").or_else(|| p.strip_prefix("Go/")) == Some(path))
}

fn imports(values: &serde_json::Value) -> impl Iterator<Item = (&str, Name)> {
    values.as_array().unwrap().iter().filter_map(|import| {
        let path = import["Path"].as_str()?;
        let alias = import["Alias"]
            .as_str()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| path.rsplit('/').next().unwrap());
        Some((alias, package_for(path)?))
    })
}

fn resolve(package: Name, imports: &HashMap<&str, Name>, name: &str) -> Option<Name> {
    let (package, symbol) = match name.split_once('.') {
        Some((alias, symbol)) => (*imports.get(alias)?, symbol),
        None => (package, name),
    };
    PACKAGES.get(package)?.get(symbol).copied()
}

/// Record each imported declaration once per referring entity, even for repeated calls.
pub(super) fn imported_references() -> HashMap<Name, Vec<Name>> {
    let mut references = HashMap::<Name, Vec<Name>>::new();
    for file in all_entries().filter(|e| e.kind == "Go source file") {
        let package = file.key().rsplit_once('/').unwrap().0;
        let content = &file.values["Content"];
        let mut aliases = HashMap::new();
        for (alias, target) in imports(&content["Imports"]) {
            aliases.insert(alias, target);
            references.entry(file.key()).or_default().push(target);
        }
        let source = content["Source"].as_str().unwrap();
        let tree = syntax::parse(source);
        for decl in syntax::declarations_in(source, file.path.ends_with("_test.go"), &tree).unwrap()
        {
            let owner = PACKAGES[package][decl.path.as_str()];
            let root = tree
                .root_node()
                .named_descendant_for_byte_range(decl.range.start, decl.range.end)
                .unwrap();
            let mut nodes = vec![root];
            while let Some(node) = nodes.pop() {
                if matches!(
                    node.kind(),
                    "qualified_type" | "selector_expression" | "type_identifier"
                ) && let Some(target) = resolve(package, &aliases, &source[node.byte_range()])
                    && target.starts_with("Go/")
                    && target != owner
                {
                    let targets = references.entry(owner).or_default();
                    if !targets.contains(&target) {
                        targets.push(target);
                    }
                } else {
                    nodes.extend(children(node));
                }
            }
        }
    }
    references
}

struct Symbols<'a> {
    model: &'a Inspector,
    code: &'a str,
    file: Name,
    package: Name,
    imports: HashMap<Name, HashMap<&'a str, Name>>,
    locals: HashMap<&'a str, Name>,
}

pub(super) fn layout(
    model: &Inspector,
    file: Name,
    code: &str,
    tree: &Tree,
    editable: bool,
) -> Layout {
    let mut symbols = Symbols {
        model,
        code,
        file,
        package: model.catalog().parent(file).unwrap(),
        imports: HashMap::new(),
        locals: HashMap::new(),
    };
    for entry in all_entries().filter(|e| e.kind == "Go source file") {
        let key = entry.key();
        let Some(values) = model.value(key, Content, "Imports") else {
            continue;
        };
        symbols.imports.insert(key, imports(values).collect());
    }
    let mut result = Layout::default();
    for (span, import) in syntax::imports(code, tree) {
        if let Some(target) = package_for(import["Path"].as_str().unwrap()) {
            result.link(span, target, false, None);
        }
    }
    let declarations = syntax::declarations_in(code, file.ends_with("_test.go"), tree)
        .expect("only saved source is navigable");
    let row = |index| code[..index].matches('\n').count();
    for decl in declarations {
        let start = row(decl.range.start);
        let end = row(decl.range.end);
        let target = PACKAGES[symbols.package][decl.path.as_str()];
        result.ranges.insert(target, decl.range.clone());
        if end > start {
            result.folds.insert(start, (end, target));
        }
        result.link(decl.symbol.clone(), target, true, None);
        if !editable {
            continue;
        }
        result.regions.declaration(target, code, &decl);
        let comment = decl.comment.map(|r| (row(r.start), Some(row(r.end))));
        let (before, last) = comment.unwrap_or((start, None));
        result.comments.insert(before, (target, last));
        for (index, span) in decl.members.into_iter().enumerate() {
            result
                .descriptions
                .entry(row(span.start))
                .or_default()
                .push((target, index));
            if !span.is_empty() {
                result.link(span, target, true, Some(index));
            }
        }
    }

    let mut import_index = 0;
    for node in children(tree.root_node()) {
        if editable && node.kind() == "import_declaration" {
            result
                .regions
                .imports(file, import_index, code, node.byte_range());
            import_index += 1;
        }
        symbols.locals.clear();
        if matches!(
            node.kind(),
            "import_declaration" | "const_declaration" | "var_declaration" | "type_declaration"
        ) && node.end_position().row > node.start_position().row
        {
            let key = result
                .links
                .range(node.byte_range())
                .next()
                .map_or(file, |(_, l)| l.target);
            result
                .folds
                .insert(node.start_position().row, (node.end_position().row, key));
        }
        symbols.visit(node, &mut result);
    }
    result
}

impl<'a> Symbols<'a> {
    fn text(&self, node: Node<'_>) -> &'a str {
        &self.code[node.byte_range()]
    }

    fn lookup(&self, name: &str) -> Option<Name> {
        self.lookup_in(self.file, name)
    }

    fn lookup_in(&self, file: Name, name: &str) -> Option<Name> {
        let name = name.trim_start_matches(['*', '[', ']']);
        resolve(
            self.model.catalog().parent(file)?,
            self.imports.get(file)?,
            name,
        )
        .filter(|&key| self.model.catalog().path(key).is_some())
    }

    fn field_index(&self, owner: Name, field: &str) -> Option<usize> {
        let collection = super::member_field(self.model.catalog().kind(owner))?;
        self.model
            .value(owner, Content, collection)?
            .as_array()?
            .iter()
            .position(|v| v["Name"] == field)
    }

    fn member(&self, owner: Name, field: &str) -> Option<Name> {
        if self.field_index(owner, field).is_some() {
            return Some(owner);
        }
        let (source, ty) = owner.split_once(".go/")?;
        let package = source.rsplit_once('/')?.0;
        let entries = PACKAGES.get(package)?;
        entries
            .get(format!("{ty}.{field}").as_str())
            .copied()
            .filter(|&key| self.model.catalog().path(key).is_some())
    }

    fn selector(&self, node: Node<'_>) -> Option<Name> {
        let operand = node.child_by_field_name("operand")?;
        let field = self.text(node.child_by_field_name("field")?);
        if let Some(package) = self
            .imports
            .get(self.file)
            .and_then(|imports| imports.get(self.text(operand)))
        {
            return PACKAGES.get(package)?.get(field).copied();
        }
        self.member(self.value_type(operand)?, field)
    }

    // Follow the receiver, typed parameters and short assignments used by the shop.
    fn value_type(&self, node: Node<'_>) -> Option<Name> {
        let child = |field| node.child_by_field_name(field);
        match node.kind() {
            "identifier" => self.locals.get(self.text(node)).copied(),
            "expression_list" => self.value_type(node.named_child(0)?),
            "unary_expression" => self.value_type(child("operand")?),
            "composite_literal" => self.lookup(self.text(child("type")?)),
            "selector_expression" => {
                let key = self.selector(node)?;
                let index = self.field_index(key, self.text(child("field")?))?;
                let ty = self.model.value(key, Content, "Fields")?[index]["Type"].as_str()?;
                self.lookup_in(source::file(key), ty)
            }
            "call_expression" => {
                let f = child("function")?;
                let key = if f.kind() == "selector_expression" {
                    self.selector(f)?
                } else {
                    self.lookup(self.text(f))?
                };
                let result = if self.model.catalog().kind(key) == "Go interface" {
                    let index =
                        self.field_index(key, self.text(f.child_by_field_name("field")?))?;
                    self.model.value(key, Content, "Methods")?[index]["Results"]
                        .as_str()?
                        .trim_start_matches('(')
                        .split([',', ')'])
                        .next()?
                } else {
                    self.model
                        .value(key, Content, "Results")?
                        .as_array()?
                        .first()?
                        .as_str()?
                };
                self.lookup_in(source::file(key), result)
            }
            "index_expression" => self.value_type(child("operand")?),
            _ => None,
        }
    }

    fn reference(&self, node: Node<'_>) -> Option<Name> {
        let token = self.text(node);
        let parent = node.parent()?;
        match node.kind() {
            "qualified_type" | "type_identifier" => self.lookup(token),
            "package_identifier" if parent.kind() == "package_clause" => Some(self.package),
            "field_identifier" if parent.kind() == "selector_expression" => self.selector(parent),
            "identifier" => {
                if parent.kind() == "literal_element"
                    && let Some(keyed) = parent.parent()
                    && keyed.kind() == "keyed_element"
                    && keyed.child_by_field_name("key") == Some(parent)
                {
                    let literal = keyed.parent()?.parent()?;
                    return self.member(self.value_type(literal)?, token);
                }
                if self.locals.contains_key(token) {
                    return None;
                }
                self.imports
                    .get(self.file)
                    .and_then(|imports| imports.get(token))
                    .copied()
                    .or_else(|| self.lookup(token))
            }
            _ => None,
        }
    }

    fn visit(&mut self, node: Node<'_>, layout: &mut Layout) {
        let child = |field| node.child_by_field_name(field);
        match node.kind() {
            "parameter_declaration" | "var_spec" => {
                if let (Some(name), Some(ty)) = (child("name"), child("type"))
                    && let Some(path) = self.lookup(self.text(ty))
                {
                    self.locals.insert(self.text(name), path);
                }
            }
            "short_var_declaration" | "range_clause" => {
                if let (Some(left), Some(right)) = (child("left"), child("right"))
                    && let Some(name) = if node.kind() == "range_clause" {
                        children(left).last()
                    } else {
                        left.named_child(0)
                    }
                    && let Some(ty) = self.value_type(right)
                {
                    self.locals.insert(self.text(name), ty);
                }
            }
            _ => (),
        }
        if !layout.links.contains_key(&node.start_byte())
            && let Some(target) = self.reference(node)
        {
            layout.link(
                node.byte_range(),
                target,
                false,
                self.field_index(target, self.text(node)),
            );
        }
        if !matches!(node.kind(), "qualified_type" | "import_spec") {
            for n in children(node) {
                self.visit(n, layout);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::{
        catalog,
        go::{CHECKOUT, SERVICE, source},
    };

    #[test]
    fn every_declaration_is_navigable_and_every_field_has_a_brief() {
        let c = catalog();
        let model = Inspector::new(c.clone());
        for &path in c.entries.iter().filter(|p| c.kind(p) == "Go source file") {
            let code = source::source(&model, path);
            let layout = layout(&model, path, code, &syntax::parse(code), true);
            let mut end = 0;
            for (&start, link) in &layout.links {
                assert!(start >= end && start < link.end, "{path}");
                assert_ne!(c.kind(link.target), "Unknown", "{path} {}", link.target);
                end = link.end;
            }
            for &symbol in c
                .entries
                .iter()
                .filter(|p| source::file(p) == path && **p != path)
            {
                {
                    assert!(
                        layout
                            .links
                            .values()
                            .any(|link| link.declaration && link.target == symbol),
                        "{symbol}"
                    );
                }
                if let Some(collection) = super::super::member_field(c.kind(symbol)) {
                    for (i, field) in model
                        .value(symbol, Content, collection)
                        .unwrap()
                        .as_array()
                        .unwrap()
                        .iter()
                        .enumerate()
                    {
                        assert!(
                            layout
                                .descriptions
                                .values()
                                .flatten()
                                .any(|&item| item == (symbol, i)),
                            "{symbol}"
                        );
                        assert!(
                            field["Description"].as_str().is_some_and(|s| !s.is_empty()),
                            "{symbol}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn references_resolve_in_the_scope_of_the_declaring_file() {
        let model = Inspector::new(catalog());
        for (file, expected) in [
            (
                SERVICE,
                &[
                    ("checkout", CHECKOUT),
                    ("cart.Cart", "Code/shop/internal/cart/cart.go/Cart"),
                    ("orders.Order", "Code/shop/internal/orders/order.go/Order"),
                    (
                        "PaymentGateway",
                        "Code/shop/internal/checkout/payment.go/PaymentGateway",
                    ),
                    (
                        "Validate",
                        "Code/shop/internal/checkout/validation.go/Request.Validate",
                    ),
                    (
                        "processPayment",
                        "Code/shop/internal/checkout/payment.go/Service.processPayment",
                    ),
                    (
                        "Save",
                        "Code/shop/internal/checkout/service.go/OrderRepository",
                    ),
                    (
                        "SendReceipt",
                        "Code/shop/internal/checkout/payment.go/Notifier",
                    ),
                    (
                        "CanTransitionTo",
                        "Code/shop/internal/orders/status.go/Status.CanTransitionTo",
                    ),
                ][..],
            ),
            (
                "Code/shop/cmd/shop/handler.go",
                &[("PlaceOrder", crate::project::go::PLACE_ORDER)],
            ),
            (
                "Code/shop/internal/checkout/validation.go",
                &[("Total", "Code/shop/internal/cart/cart.go/Cart.Total")],
            ),
            (
                "Code/shop/internal/cart/cart.go",
                &[("Subtotal", "Code/shop/internal/cart/item.go/Item.Subtotal")],
            ),
        ] {
            let code = source::source(&model, file);
            let layout = layout(&model, file, code, &syntax::parse(code), true);
            for &(token, target) in expected {
                assert!(
                    layout.links.iter().any(|(&start, link)| {
                        !link.declaration
                            && &code[start..link.end] == token
                            && link.target == target
                    }),
                    "{file}: {token} should open {target}"
                );
            }
        }
    }
}
