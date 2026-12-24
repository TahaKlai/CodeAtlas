use crate::java::{Reference, Unit};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
#[derive(Serialize)]
pub struct Edge<'a> {
    pub from: &'a str,
    pub target: String,
    pub status: &'static str,
    pub path: &'a str,
    pub evidence: &'a Reference,
}
#[derive(Serialize)]
pub struct Graph<'a> {
    pub nodes: Vec<&'a str>,
    pub edges: Vec<Edge<'a>>,
    pub dependencies: Vec<Vec<usize>>,
    pub dependents: Vec<Vec<usize>>,
    pub duplicates: Vec<&'a str>,
}
fn qualify(package: &str, n: &str) -> String {
    format!("{package}.{n}").trim_start_matches('.').into()
}
pub fn build(units: &[Unit]) -> Graph<'_> {
    let mut counts = BTreeMap::new();
    for t in units.iter().flat_map(|u| &u.types) {
        *counts.entry(t.id.as_str()).or_insert(0usize) += 1
    }
    let nodes: Vec<_> = counts.keys().copied().filter(|id| !id.is_empty()).collect();
    let duplicates = nodes.iter().copied().filter(|id| counts[id] > 1).collect();
    let mut edges = vec![];
    let mut adj = vec![BTreeSet::new(); nodes.len()];
    for u in units {
        for t in &u.types {
            if t.id.is_empty() {
                continue;
            }
            for r in &t.references {
                let n = r.name.as_str();
                let local = qualify(&u.package, n);
                let nested = std::iter::successors(Some(t.id.as_str()), |id| {
                    id.rsplit_once('.').map(|v| v.0)
                })
                .take_while(|scope| scope.len() > u.package.len())
                .map(|scope| qualify(scope, n))
                .find(|id| counts.contains_key(id.as_str()));
                let explicit: BTreeSet<_> = u
                    .imports
                    .iter()
                    .filter(|i| i.kind == "import" && i.name.rsplit('.').next() == Some(n))
                    .map(|i| i.name.clone())
                    .collect();
                let wild: BTreeSet<_> = u
                    .imports
                    .iter()
                    .filter(|i| i.kind == "import")
                    .filter_map(|i| i.name.strip_suffix(".*"))
                    .map(|p| qualify(p, n))
                    .filter(|id| counts.contains_key(id.as_str()))
                    .collect();
                let (target, mut status) = if r.kind == "http" {
                    (n.into(), "inferred")
                } else if t.parameters.contains(&r.name) {
                    (n.into(), "unresolved")
                } else if let Some(id) = nested {
                    (id, "resolved")
                } else if explicit.len() > 1 {
                    (n.into(), "ambiguous")
                } else if let Some(id) = explicit.first() {
                    (id.clone(), "resolved")
                } else if n.contains('.') && counts.contains_key(n) {
                    (n.into(), "resolved")
                } else if counts.contains_key(local.as_str()) {
                    (local, "resolved")
                } else if wild.len() > 1 {
                    (n.into(), "ambiguous")
                } else if let Some(id) = wild.first() {
                    (id.clone(), "inferred")
                } else {
                    (n.into(), "unresolved")
                };
                if counts[t.id.as_str()] > 1 || counts.get(target.as_str()).is_some_and(|x| *x > 1)
                {
                    status = "ambiguous"
                } else if matches!(status, "resolved" | "inferred") {
                    if let Ok(j) = nodes.binary_search(&target.as_str()) {
                        if t.id != target {
                            adj[nodes.binary_search(&t.id.as_str()).unwrap()].insert(j);
                        }
                    } else {
                        status = if target.starts_with("java.") || target.starts_with("javax.") {
                            "external"
                        } else {
                            "unresolved"
                        }
                    }
                } else if status == "unresolved" && target.starts_with("java.") {
                    status = "external"
                }
                edges.push(Edge {
                    from: &t.id,
                    target,
                    status,
                    path: &u.path,
                    evidence: r,
                })
            }
        }
    }
    let dependencies: Vec<Vec<_>> = adj.into_iter().map(|s| s.into_iter().collect()).collect();
    let mut dependents = vec![vec![]; nodes.len()];
    for (v, list) in dependencies.iter().enumerate() {
        for &w in list {
            dependents[w].push(v)
        }
    }
    Graph {
        nodes,
        edges,
        dependencies,
        dependents,
        duplicates,
    }
}

// Each frame remembers the next neighbor, just like a suspended recursive DFS.
pub fn tarjan(adj: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let mut index = vec![None; adj.len()];
    let mut low = vec![0; adj.len()];
    let mut active = vec![false; adj.len()];
    let mut stack = vec![];
    let mut groups = vec![];
    let mut time = 0;
    for root in 0..adj.len() {
        if index[root].is_some() {
            continue;
        }
        let mut frames = vec![(root, 0)];
        while let Some((v, next)) = frames.pop() {
            if index[v].is_none() {
                index[v] = Some(time);
                low[v] = time;
                time += 1;
                active[v] = true;
                stack.push(v)
            }
            if let Some(&w) = adj[v].get(next) {
                frames.push((v, next + 1));
                if let Some(i) = index[w] {
                    if active[w] {
                        low[v] = low[v].min(i)
                    }
                } else {
                    frames.push((w, 0))
                }
                continue;
            }
            if let Some(&(parent, _)) = frames.last() {
                low[parent] = low[parent].min(low[v])
            }
            if index[v] == Some(low[v]) {
                let mut group = vec![];
                loop {
                    let w = stack.pop().unwrap();
                    active[w] = false;
                    group.push(w);
                    if w == v {
                        break;
                    }
                }
                groups.push(group)
            }
        }
    }
    groups
}
pub fn components(g: &Graph) -> Vec<Vec<usize>> {
    let mut seen = vec![false; g.nodes.len()];
    let mut groups = vec![];
    for i in 0..seen.len() {
        if seen[i] {
            continue;
        }
        let mut stack = vec![i];
        seen[i] = true;
        let mut group = vec![];
        while let Some(v) = stack.pop() {
            group.push(v);
            for &w in g.dependencies[v].iter().chain(&g.dependents[v]) {
                if !seen[w] {
                    seen[w] = true;
                    stack.push(w)
                }
            }
        }
        groups.push(group)
    }
    groups
}
#[derive(Serialize, Debug, PartialEq)]
pub struct Step {
    pub node: usize,
    pub distance: usize,
    pub via: usize,
}
pub fn bfs(adj: &[Vec<usize>], start: usize, depth: usize) -> Vec<Step> {
    let mut q = VecDeque::from([(start, 0)]);
    let mut seen = vec![false; adj.len()];
    seen[start] = true;
    let mut steps = vec![];
    while let Some((v, d)) = q.pop_front() {
        if d >= depth {
            continue;
        }
        for &w in &adj[v] {
            if !seen[w] {
                seen[w] = true;
                steps.push(Step {
                    node: w,
                    distance: d + 1,
                    via: v,
                });
                q.push_back((w, d + 1))
            }
        }
    }
    steps
}
