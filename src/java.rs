use serde::Serialize;
use tree_sitter::{Node, Parser};

#[derive(Serialize, Debug)]
pub struct Site {
    pub line: usize,
    pub column: usize,
    pub end_line: usize,
    pub end_column: usize,
}
fn site(n: Node) -> Site {
    let a = n.start_position();
    let b = n.end_position();
    Site {
        line: a.row + 1,
        column: a.column + 1,
        end_line: b.row + 1,
        end_column: b.column + 1,
    }
}
#[derive(Serialize, Debug)]
pub struct Item {
    pub kind: String,
    pub name: String,
    pub at: Site,
    pub annotations: Vec<String>,
}
#[derive(Serialize, Debug)]
pub struct Reference {
    pub kind: String,
    pub name: String,
    pub at: Site,
}
#[derive(Serialize, Debug)]
pub struct Type {
    pub id: String,
    pub declaration: Item,
    pub members: Vec<Item>,
    pub references: Vec<Reference>,
    pub parameters: Vec<String>,
}
#[derive(Serialize, Debug, Default)]
pub struct Unit {
    pub path: String,
    pub package: String,
    pub package_site: Option<Site>,
    pub imports: Vec<Reference>,
    pub types: Vec<Type>,
    pub errors: Vec<Site>,
    pub depth_limit: Option<Site>,
}

fn children(n: Node) -> Vec<Node> {
    n.named_children(&mut n.walk())
        .filter(|x| !x.kind().ends_with("comment"))
        .collect()
}
fn raw<'a>(n: Node, s: &'a str) -> &'a str {
    &s[n.byte_range()]
}
fn name<'a>(n: Node, s: &'a str) -> &'a str {
    n.child_by_field_name("name").map_or("", |x| raw(x, s))
}
fn item(n: Node, id: &str, s: &str) -> Item {
    let annotations = children(n)
        .into_iter()
        .filter(|x| x.kind() == "modifiers")
        .flat_map(children)
        .filter(|x| x.kind().ends_with("annotation"))
        .map(|x| name(x, s).into())
        .collect();
    Item {
        kind: n.kind().trim_end_matches("_declaration").into(),
        name: id.into(),
        at: site(n),
        annotations,
    }
}
fn refs(n: Node, k: &str, s: &str, out: &mut Vec<Reference>) {
    match n.kind() {
        "type_identifier" | "scoped_type_identifier" => out.push(Reference {
            kind: k.into(),
            name: raw(n, s).into(),
            at: site(n),
        }),
        "annotation" | "marker_annotation" | "modifiers" => {}
        _ => {
            for c in children(n) {
                refs(
                    c,
                    if c.kind() == "type_arguments" {
                        "type_argument"
                    } else {
                        k
                    },
                    s,
                    out,
                )
            }
        }
    }
}
fn declaration(n: Node) -> bool {
    matches!(
        n.kind(),
        "class_declaration"
            | "enum_declaration"
            | "interface_declaration"
            | "record_declaration"
            | "annotation_type_declaration"
    )
}
fn extract(n: Node, prefix: &str, s: &str, u: &mut Unit) {
    let id = format!("{prefix}.{}", name(n, s))
        .trim_start_matches('.')
        .to_string();
    let mut t = Type {
        id: id.clone(),
        declaration: item(n, name(n, s), s),
        members: vec![],
        references: vec![],
        parameters: vec![],
    };
    for c in children(n) {
        match c.kind() {
            "type_parameters" => {
                for p in children(c) {
                    if let Some(x) = children(p)
                        .into_iter()
                        .find(|x| x.kind() == "type_identifier")
                    {
                        t.parameters.push(raw(x, s).into())
                    }
                }
            }
            "superclass" | "extends_interfaces" => refs(c, "extends", s, &mut t.references),
            "super_interfaces" => refs(c, "implements", s, &mut t.references),
            _ => {}
        }
    }
    if let Some(body) = n.child_by_field_name("body") {
        let mut members = children(body);
        if let Some(extra) = members
            .iter()
            .find(|x| x.kind() == "enum_body_declarations")
        {
            members.extend(children(*extra))
        }
        for m in members {
            if declaration(m) {
                extract(m, &id, s, u);
                continue;
            }
            match m.kind() {
                "field_declaration" | "constant_declaration" => {
                    for v in children(m)
                        .into_iter()
                        .filter(|x| x.kind() == "variable_declarator")
                    {
                        t.members.push(item(m, name(v, s), s))
                    }
                    if let Some(x) = m.child_by_field_name("type") {
                        refs(x, "field", s, &mut t.references)
                    }
                }
                "method_declaration" | "constructor_declaration" => {
                    t.members.push(item(m, name(m, s), s));
                    if let Some(x) = m.child_by_field_name("type") {
                        refs(x, "return", s, &mut t.references)
                    }
                    if let Some(ps) = m.child_by_field_name("parameters") {
                        for p in children(ps) {
                            refs(
                                p,
                                if m.kind() == "method_declaration" {
                                    "parameter"
                                } else {
                                    "constructor"
                                },
                                s,
                                &mut t.references,
                            )
                        }
                    }
                }
                _ => {}
            }
        }
    }
    u.types.push(t)
}
pub fn parse(path: String, s: &str) -> Unit {
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_java::LANGUAGE.into())
        .expect("Java grammar ABI");
    let tree = parser.parse(s, None).expect("uncancelled parse");
    let mut u = Unit {
        path,
        ..Default::default()
    };
    let mut stack = vec![(tree.root_node(), 0)];
    while let Some((n, depth)) = stack.pop() {
        if depth > 128 {
            u.depth_limit = Some(site(n));
            return u;
        }
        if n.is_error() || n.is_missing() {
            u.errors.push(site(n))
        }
        stack.extend(n.children(&mut n.walk()).map(|x| (x, depth + 1)))
    }
    for n in children(tree.root_node()) {
        match n.kind() {
            "package_declaration" => {
                if let Some(x) = children(n).last() {
                    u.package = raw(*x, s).into();
                    u.package_site = Some(site(n))
                }
            }
            "import_declaration" => {
                if let Some(x) = children(n)
                    .into_iter()
                    .find(|x| matches!(x.kind(), "identifier" | "scoped_identifier"))
                {
                    let static_import = n.children(&mut n.walk()).any(|x| x.kind() == "static");
                    let star = children(n).iter().any(|x| x.kind() == "asterisk");
                    u.imports.push(Reference {
                        kind: if static_import {
                            "static_import"
                        } else {
                            "import"
                        }
                        .into(),
                        name: format!("{}{}", raw(x, s), if star { ".*" } else { "" }),
                        at: site(n),
                    })
                }
            }
            _ if declaration(n) => extract(n, &u.package.clone(), s, &mut u),
            _ => {}
        }
    }
    u
}
