//! First-parent history for ordinary .git directories. No checkout or shell.
use crate::{Progress, graph, http, java, safe_name};
use git2::{Error, Oid, Repository};
use serde::Serialize;
use std::{collections::BTreeMap, path::Path, sync::atomic::Ordering::Relaxed};

#[derive(Serialize)]
pub struct Revision {
    pub id: String,
    pub seconds: i64,
}
fn open(root: &Path) -> Result<Repository, Error> {
    let dir = root.join(".git");
    if !dir.is_dir()
        || dir.is_symlink()
        || dir.join("objects").is_symlink()
        || dir.join("objects/info/alternates").exists()
        || dir
            .canonicalize()
            .map_err(|_| Error::from_str("Invalid path"))?
            .parent()
            != Some(
                root.canonicalize()
                    .map_err(|_| Error::from_str("Invalid path"))?
                    .as_path(),
            )
    {
        return Err(Error::from_str("Expected a self-contained repository"));
    }
    Repository::open_bare(dir)
}
pub fn revisions(root: &Path) -> Result<Vec<Revision>, Error> {
    let repo = open(root)?;
    let mut commit = repo.head()?.peel_to_commit()?;
    let mut out = vec![];
    for _ in 0..50 {
        out.push(Revision {
            id: commit.id().to_string(),
            seconds: commit.time().seconds(),
        });
        let Ok(parent) = commit.parent(0) else { break };
        commit = parent;
    }
    Ok(out)
}
#[derive(Serialize)]
pub struct Snapshot {
    pub types: Vec<String>,
    pub dependencies: Vec<(String, String)>,
    pub cycles: usize,
    pub complexity: usize,
    pub files: BTreeMap<String, String>,
    pub partial: usize,
}
pub fn snapshot(root: &Path, id: &str, p: &Progress) -> Result<Snapshot, Error> {
    if !revisions(root)?.iter().any(|r| r.id == id) {
        return Err(Error::from_str("Unknown revision"));
    }
    let repo = open(root)?;
    let commit = repo.find_commit(Oid::from_str(id)?)?;
    let mut pending = vec![(String::new(), commit.tree_id())];
    let mut files = BTreeMap::new();
    let mut units = vec![];
    let mut size = 0;
    let mut entries = 0;
    let mut partial = 0;
    let odb = repo.odb()?;
    while let Some((prefix, oid)) = pending.pop() {
        let tree = repo.find_tree(oid)?;
        for e in tree.iter() {
            entries += 1;
            if entries > 100000 || prefix.len() > 4096 || p.stop.load(Relaxed) {
                return Err(Error::from_str("Cancelled or beyond history limits"));
            }
            let Some(name) = e.name() else { continue };
            if !safe_name(name) {
                continue;
            }
            let path = format!("{prefix}{name}");
            if e.filemode() == 0o040000 {
                pending.push((path + "/", e.id()));
                continue;
            }
            if !matches!(e.filemode(), 0o100644 | 0o100755)
                || !(path.ends_with(".java")
                    || path.ends_with(".ts")
                        && !path.ends_with(".d.ts")
                        && !path.ends_with(".generated.ts"))
            {
                continue;
            }
            let (bytes, _) = odb.read_header(e.id())?;
            if bytes > 2097152 {
                partial += 1;
                continue;
            }
            size += bytes;
            if size > 32 * 1024 * 1024 || units.len() >= 5000 {
                return Err(Error::from_str("Snapshot exceeds limits"));
            }
            let blob = repo.find_blob(e.id())?;
            let Ok(source) = std::str::from_utf8(blob.content()) else {
                partial += 1;
                continue;
            };
            let unit = java::parse(path.clone(), source);
            if !unit.errors.is_empty() || unit.depth_limit.is_some() {
                partial += 1
            }
            files.insert(path, e.id().to_string());
            units.push(unit);
        }
    }
    http::link(&mut units);
    let g = graph::build(&units);
    let mut dependencies = vec![];
    for (i, targets) in g.dependencies.iter().enumerate() {
        for &j in targets {
            dependencies.push((g.nodes[i].into(), g.nodes[j].into()))
        }
    }
    Ok(Snapshot {
        types: g.nodes.iter().map(|v| v.to_string()).collect(),
        dependencies,
        cycles: graph::tarjan(&g.dependencies)
            .iter()
            .filter(|v| v.len() > 1)
            .count(),
        complexity: units
            .iter()
            .flat_map(|u| &u.types)
            .flat_map(|t| &t.members)
            .filter_map(|m| m.complexity)
            .sum(),
        files,
        partial,
    })
}
