use serde::Serialize;
use tree_sitter::{Node, Parser};

#[derive(Clone, Serialize, Debug)]
pub struct Site {
    pub line: usize,
    pub column: usize,
    pub end_line: usize,
    pub end_column: usize,
}
pub(crate) fn site(n: Node) -> Site {
    let a = n.start_position();
    let b = n.end_position();
    Site {
        line: a.row + 1,
        column: a.column + 1,
        end_line: b.row + 1,
        end_column: b.column + 1,
    }
}
#[derive(Clone, Serialize, Debug)]
pub struct Item {
    pub kind: String,
    pub name: String,
    pub at: Site,
    pub annotations: Vec<String>,
    pub visibility: String,
    pub is_static: bool,
    pub is_abstract: bool,
    pub parameters: Vec<String>,
    pub type_name: Option<String>,
    pub complexity: Option<usize>,
    pub nesting: usize,
}
#[derive(Clone, Serialize, Debug)]
pub struct Reference {
    pub kind: String,
    pub name: String,
    pub at: Site,
}
#[derive(Clone, Serialize, Debug)]
pub struct Type {
    pub endpoints: Vec<crate::http::Endpoint>,
    pub id: String,
    pub declaration: Item,
    pub members: Vec<Item>,
    pub references: Vec<Reference>,
    pub parameters: Vec<String>,
}
#[derive(Clone, Serialize, Debug, Default)]
pub struct Unit {
    pub path: String,
    pub package: String,
    pub physical_lines: usize,
    pub source_lines: usize,
    pub comment_lines: usize,
    pub package_site: Option<Site>,
    pub imports: Vec<Reference>,
    pub types: Vec<Type>,
    pub errors: Vec<Site>,
    pub depth_limit: Option<Site>,
}

pub(crate) fn children(n: Node) -> Vec<Node> {
    n.named_children(&mut n.walk())
        .filter(|x| !x.kind().ends_with("comment"))
        .collect()
}
pub(crate) fn raw<'a>(n: Node, s: &'a str) -> &'a str {
    &s[n.byte_range()]
}
pub(crate) fn name<'a>(n: Node, s: &'a str) -> &'a str {
    n.child_by_field_name("name").map_or("", |x| raw(x, s))
}
fn decisions(body: Node) -> (usize, usize) {
    let (mut complexity, mut nesting) = (1, 0);
    let mut stack = vec![(body, 0)];
    while let Some((n, d)) = stack.pop() {
        if declaration(n) || matches!(n.kind(), "class_body" | "lambda_expression") {
            continue;
        }
        let control = matches!(
            n.kind(),
            "if_statement"
                | "for_statement"
                | "enhanced_for_statement"
                | "while_statement"
                | "do_statement"
                | "catch_clause"
                | "ternary_expression"
        );
        if control || matches!(n.kind(), "&&" | "||" | "case") {
            complexity += 1
        }
        let level = d + usize::from(control || n.kind() == "switch_expression");
        nesting = nesting.max(level);
        stack.extend(n.children(&mut n.walk()).map(|child| (child, level)));
    }
    (complexity, nesting)
}
fn item(n: Node, id: &str, s: &str) -> Item {
    let annotations = children(n)
        .into_iter()
        .filter(|x| x.kind() == "modifiers")
        .flat_map(children)
        .filter(|x| x.kind().ends_with("annotation"))
        .map(|x| name(x, s).into())
        .collect();
    let mods: Vec<_> = children(n)
        .into_iter()
        .filter(|c| c.kind() == "modifiers")
        .flat_map(|m| {
            m.children(&mut m.walk())
                .map(|x| x.kind())
                .collect::<Vec<_>>()
        })
        .collect();
    let signature = n.child_by_field_name("parameters");
    let body = signature
        .and_then(|_| n.child_by_field_name("body"))
        .map(decisions);
    let parameters = signature
        .into_iter()
        .flat_map(children)
        .filter(|x| matches!(x.kind(), "formal_parameter" | "spread_parameter"))
        .map(|x| {
            let ty = x
                .child_by_field_name("type")
                .or_else(|| children(x).into_iter().find(|c| c.kind() != "modifiers"));
            format!(
                "{}{}",
                ty.map_or("?", |t| raw(t, s)),
                if x.kind() == "spread_parameter" {
                    "..."
                } else {
                    ""
                }
            )
        })
        .collect();
    Item {
        visibility: if mods.contains(&"public")
            || n.parent().is_some_and(|x| x.kind() == "interface_body")
                && !mods.contains(&"private")
        {
            "+"
        } else if mods.contains(&"private") {
            "-"
        } else if mods.contains(&"protected") {
            "#"
        } else {
            "~"
        }
        .into(),
        is_static: mods.contains(&"static"),
        is_abstract: mods.contains(&"abstract") || n.kind() == "interface_declaration",
        type_name: n.child_by_field_name("type").map(|x| raw(x, s).into()),
        complexity: body.map(|v| v.0),
        nesting: body.map_or(0, |v| v.1),
        parameters,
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
        endpoints: vec![],
        id: id.clone(),
        declaration: item(n, name(n, s), s),
        members: vec![],
        references: vec![],
        parameters: vec![],
    };
    for c in children(n) {
        match c.kind() {
            "formal_parameters" if n.kind() == "record_declaration" => {
                for part in children(c) {
                    if part.kind() == "formal_parameter" {
                        t.members.push(item(part, name(part, s), s));
                        refs(part, "record_component", s, &mut t.references)
                    }
                }
            }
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
        let prefix = crate::http::mapping(n, s)
            .map(|e| e.path)
            .unwrap_or(Some(String::new()));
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
                    if let Some(mut ep) = crate::http::mapping(m, s) {
                        ep.path = prefix
                            .as_ref()
                            .zip(ep.path.as_ref())
                            .map(|(a, b)| crate::http::normalize(&format!("{a}/{b}")));
                        t.endpoints.push(ep)
                    }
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
    let ts = path.ends_with(".ts");
    let mut parser = Parser::new();
    parser
        .set_language(&if ts {
            tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into()
        } else {
            tree_sitter_java::LANGUAGE.into()
        })
        .expect("Java grammar ABI");
    let tree = parser.parse(s, None).expect("uncancelled parse");
    let mut u = Unit {
        path,
        ..Default::default()
    };
    u.physical_lines = s.lines().count();
    let mut lines = vec![0u8; u.physical_lines];
    let mut stack = vec![(tree.root_node(), 0)];
    while let Some((n, depth)) = stack.pop() {
        if depth > 128 {
            u.depth_limit = Some(site(n));
            return u;
        }
        if n.child_count() == 0 && !n.is_missing() && !n.byte_range().is_empty() {
            let flag = if n.kind().ends_with("comment") { 2 } else { 1 };
            let end =
                (n.end_position().row + usize::from(n.end_position().column > 0)).min(lines.len());
            for line in &mut lines[n.start_position().row.min(end)..end] {
                *line |= flag
            }
        }
        if n.is_error() || n.is_missing() {
            u.errors.push(site(n))
        }
        stack.extend(n.children(&mut n.walk()).map(|x| (x, depth + 1)))
    }
    u.source_lines = lines.iter().filter(|v| **v & 1 != 0).count();
    u.comment_lines = lines.iter().filter(|v| **v & 2 != 0).count();
    if ts {
        crate::typescript::extract(tree.root_node(), s, &mut u);
        return u;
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
