use crate::java::{Item, Reference, Type, Unit, children, name, raw, site};
use tree_sitter::Node;
fn module(path: &str) -> String {
    format!("ts:{}", path.trim_end_matches(".ts"))
}
fn relative(file: &str, source: &str) -> Option<String> {
    if !source.starts_with('.') {
        return None;
    }
    let mut parts: Vec<_> = file.split('/').collect();
    parts.pop();
    for s in source.split('/') {
        match s {
            ".." => {
                parts.pop()?;
            }
            "." | "" => {}
            _ => parts.push(s),
        }
    }
    Some(module(&parts.join("/")))
}
fn descendants(n: Node) -> Vec<Node> {
    let mut q = vec![n];
    let mut all = vec![];
    while let Some(c) = q.pop() {
        all.push(c);
        q.extend(children(c).into_iter().rev())
    }
    all
}
fn annotation(n: Node, s: &str) -> String {
    raw(n, s)
        .trim_start_matches('@')
        .split('(')
        .next()
        .unwrap_or("")
        .trim()
        .into()
}
fn ty(n: Node, s: &str) -> Option<String> {
    n.child_by_field_name("type")
        .or_else(|| n.child_by_field_name("return_type"))
        .map(|x| raw(x, s).trim_start_matches(':').trim().into())
}
fn member(n: Node, s: &str, kind: &str) -> Item {
    let mods: Vec<_> = n.children(&mut n.walk()).map(|c| raw(c, s)).collect();
    Item {
        kind: kind.into(),
        name: name(n, s).into(),
        at: site(n),
        annotations: children(n)
            .into_iter()
            .filter(|x| x.kind() == "decorator")
            .map(|d| annotation(d, s))
            .collect(),
        visibility: if mods.contains(&"private") {
            "-"
        } else if mods.contains(&"protected") {
            "#"
        } else {
            "+"
        }
        .into(),
        is_static: mods.contains(&"static"),
        is_abstract: kind == "interface" || mods.contains(&"abstract"),
        parameters: n
            .child_by_field_name("parameters")
            .into_iter()
            .flat_map(children)
            .map(|p| ty(p, s).unwrap_or_else(|| "?".into()))
            .collect(),
        type_name: ty(n, s),
        complexity: None,
        nesting: 0,
    }
}
pub fn extract(root: Node, s: &str, u: &mut Unit) {
    u.package = module(&u.path);
    for outer in children(root) {
        if outer.kind() == "import_statement" {
            if let Some(src) = outer.child_by_field_name("source") {
                let spec = raw(src, s).trim_matches(['\'', '"']);
                if let Some(prefix) = relative(&u.path, spec) {
                    for x in descendants(outer).into_iter().filter(|x| {
                        x.kind() == "import_specifier" && x.child_by_field_name("alias").is_none()
                    }) {
                        u.imports.push(Reference {
                            kind: "import".into(),
                            name: format!("{prefix}.{}", name(x, s)),
                            at: site(x),
                        })
                    }
                }
            }
            continue;
        }
        let n = outer.child_by_field_name("declaration").unwrap_or(outer);
        let kind = match n.kind() {
            "class_declaration" | "abstract_class_declaration" => "class",
            "interface_declaration" => "interface",
            "enum_declaration" => "enum",
            _ => continue,
        };
        let mut declaration = member(n, s, kind);
        if outer != n {
            declaration.annotations.extend(
                children(outer)
                    .into_iter()
                    .filter(|d| d.kind() == "decorator")
                    .map(|d| annotation(d, s)),
            )
        }
        let mut t = Type {
            id: format!("{}.{}", u.package, declaration.name),
            declaration,
            parameters: vec![],
            members: vec![],
            references: vec![],
            endpoints: vec![],
        };
        if let Some(body) = n.child_by_field_name("body") {
            for m in children(body) {
                let k = match m.kind() {
                    "public_field_definition" | "property_signature" => "field",
                    "method_definition" | "method_signature" | "abstract_method_signature" => {
                        if name(m, s) == "constructor" {
                            "constructor"
                        } else {
                            "method"
                        }
                    }
                    _ => continue,
                };
                t.members.push(member(m, s, k));
                for (field, relation) in [
                    (
                        "parameters",
                        if k == "constructor" {
                            "constructor"
                        } else {
                            "parameter"
                        },
                    ),
                    ("type", "field"),
                    ("return_type", "return"),
                ] {
                    if let Some(x) = m.child_by_field_name(field) {
                        for r in descendants(x)
                            .into_iter()
                            .filter(|r| r.kind() == "type_identifier")
                        {
                            t.references.push(Reference {
                                kind: relation.into(),
                                name: raw(r, s).into(),
                                at: site(r),
                            })
                        }
                    }
                }
                for c in descendants(m)
                    .into_iter()
                    .filter(|x| x.kind() == "call_expression")
                {
                    if let Some(e) = crate::http::request(c, s) {
                        t.endpoints.push(e)
                    }
                }
            }
        }
        u.types.push(t)
    }
}
