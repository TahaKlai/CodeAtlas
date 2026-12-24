use crate::{
    graph::{Graph, tarjan},
    java::Unit,
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
#[derive(Serialize, Default)]
pub struct Package {
    pub incoming: BTreeSet<String>,
    pub outgoing: BTreeSet<String>,
    pub types: usize,
    pub abstract_types: usize,
    pub instability: Option<f64>,
    pub abstractness: f64,
    pub distance: Option<f64>,
}
#[derive(Serialize)]
pub struct Summary {
    pub packages: BTreeMap<String, Package>,
    pub cycles: Vec<Vec<String>>,
    pub physical: usize,
    pub source: usize,
    pub comments: usize,
    pub density: Option<f64>,
}
pub fn summarize(units: &[Unit], graph: &Graph) -> Summary {
    let mut packages = BTreeMap::<String, Package>::new();
    let mut owner = BTreeMap::new();
    let (mut physical, mut source, mut comments) = (0, 0, 0);
    for u in units {
        physical += u.physical_lines;
        source += u.source_lines;
        comments += u.comment_lines;
        for t in &u.types {
            owner.insert(t.id.as_str(), &u.package);
            let p = packages.entry(u.package.clone()).or_default();
            p.types += 1;
            p.abstract_types += usize::from(t.declaration.is_abstract)
        }
    }
    for (i, out) in graph.dependencies.iter().enumerate() {
        let a = owner[graph.nodes[i]];
        for &j in out {
            let b = owner[graph.nodes[j]];
            if a != b {
                packages.get_mut(a).unwrap().outgoing.insert(b.clone());
                packages.get_mut(b).unwrap().incoming.insert(a.clone());
            }
        }
    }
    let names: Vec<_> = packages.keys().cloned().collect();
    let mut adj = vec![];
    for p in packages.values_mut() {
        let ce = p.outgoing.len();
        let total = ce + p.incoming.len();
        p.instability = (total > 0).then(|| ce as f64 / total as f64);
        p.abstractness = p.abstract_types as f64 / p.types as f64;
        p.distance = p.instability.map(|i| (i + p.abstractness - 1.).abs());
        adj.push(
            p.outgoing
                .iter()
                .map(|id| names.binary_search(id).unwrap())
                .collect(),
        );
    }
    let cycles = tarjan(&adj)
        .into_iter()
        .filter(|c| c.len() > 1)
        .map(|c| c.into_iter().map(|i| names[i].clone()).collect())
        .collect();
    Summary {
        packages,
        cycles,
        physical,
        source,
        comments,
        density: (physical > 0).then(|| comments as f64 / physical as f64),
    }
}
