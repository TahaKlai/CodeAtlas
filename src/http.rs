use crate::java::{Reference, Site, Unit, children, name, raw, site};
use serde::Serialize;
use tree_sitter::Node;
#[derive(Clone, Debug, Serialize)]
pub struct Endpoint {
    pub method: String,
    pub path: Option<String>,
    pub at: Site,
    pub client: bool,
    pub candidates: Vec<String>,
}
pub fn normalize(path: &str) -> String {
    format!(
        "/{}",
        path.split(['?', '#'])
            .next()
            .unwrap_or("")
            .split('/')
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join("/")
    )
}
pub fn mapping(n: Node, s: &str) -> Option<Endpoint> {
    for a in children(n)
        .into_iter()
        .filter(|x| x.kind() == "modifiers")
        .flat_map(children)
    {
        let method = match name(a, s).rsplit('.').next()? {
            "GetMapping" => "GET",
            "PostMapping" => "POST",
            "PutMapping" => "PUT",
            "DeleteMapping" => "DELETE",
            "PatchMapping" => "PATCH",
            "RequestMapping" => "ANY",
            _ => continue,
        };
        let args = a.child_by_field_name("arguments");
        let path = match args {
            None => Some(String::new()),
            Some(x) => {
                let inner = raw(x, s)
                    .trim_start_matches('(')
                    .trim_end_matches(')')
                    .trim();
                let value = inner
                    .split_once('=')
                    .filter(|(k, _)| matches!(k.trim(), "path" | "value"))
                    .map_or(inner, |(_, v)| v.trim());
                value
                    .strip_prefix('"')
                    .and_then(|v| v.strip_suffix('"'))
                    .filter(|v| !v.contains('"'))
                    .map(normalize)
            }
        };
        return Some(Endpoint {
            method: method.into(),
            path,
            at: site(a),
            client: false,
            candidates: vec![],
        });
    }
    None
}
pub fn request(n: Node, s: &str) -> Option<Endpoint> {
    let f = n.child_by_field_name("function")?;
    let (owner, verb) = raw(f, s).rsplit_once('.')?;
    if !matches!(
        owner,
        "http" | "this.http" | "httpClient" | "this.httpClient"
    ) || !matches!(verb, "get" | "post" | "delete" | "put" | "patch")
    {
        return None;
    }
    let arg = *children(n.child_by_field_name("arguments")?).first()?;
    let path = match arg.kind() {
        "string" => {
            let x = raw(arg, s);
            x.get(1..x.len().saturating_sub(1))
                .filter(|v| v.starts_with('/') && !v.starts_with("//"))
                .map(normalize)
        }
        "template_string" => {
            let mut path = String::new();
            for c in children(arg) {
                match c.kind() {
                    "string_fragment" => path.push_str(raw(c, s)),
                    "template_substitution" => path.push_str("{?param}"),
                    _ => return None,
                }
            }
            path.starts_with('/')
                .then(|| normalize(&path.replace("{?param}", "{param}")))
        }
        _ => None,
    };
    Some(Endpoint {
        method: verb.to_uppercase(),
        path,
        at: site(n),
        client: true,
        candidates: vec![],
    })
}
fn compatible(server: &str, client: &str) -> bool {
    let a = server.split('/');
    let b = client.split('/');
    a.clone().count() == b.clone().count()
        && a.zip(b)
            .all(|(x, y)| x == y || (x.starts_with('{') && x.ends_with('}')))
}
pub fn link(units: &mut [Unit]) {
    let routes: Vec<_> = units
        .iter()
        .flat_map(|u| &u.types)
        .flat_map(|t| {
            t.endpoints
                .iter()
                .filter(|e| !e.client)
                .filter_map(|e| Some((e.method.clone(), e.path.clone()?, t.id.clone())))
        })
        .collect();
    for t in units.iter_mut().flat_map(|u| &mut u.types) {
        for e in t.endpoints.iter_mut().filter(|e| e.client) {
            if let Some(path) = &e.path {
                e.candidates = routes
                    .iter()
                    .filter(|(m, p, _)| m == &e.method && compatible(p, path))
                    .map(|(_, _, id)| id.clone())
                    .collect();
                if let [target] = e.candidates.as_slice() {
                    t.references.push(Reference {
                        kind: "http".into(),
                        name: target.clone(),
                        at: Site {
                            line: e.at.line,
                            column: e.at.column,
                            end_line: e.at.end_line,
                            end_column: e.at.end_column,
                        },
                    })
                }
            }
        }
    }
}
