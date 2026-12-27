pub mod history;
pub mod http;
pub mod java;
mod typescript;
use globset::{Glob, GlobSet, GlobSetBuilder};
use ignore::WalkBuilder;
use java::Unit;
use rayon::prelude::*;
use std::{
    fs,
    io::{self, Read},
    path::Path,
};

fn patterns(values: &[String]) -> Result<GlobSet, globset::Error> {
    let mut b = GlobSetBuilder::new();
    for v in values {
        b.add(Glob::new(v)?);
    }
    b.build()
}
pub fn safe_name(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    if n.starts_with('.')
        || ["secret", "credential", "password", "privatekey"]
            .iter()
            .any(|k| n.contains(k))
    {
        return false;
    }
    if matches!(
        n.as_str(),
        "target"
            | "build"
            | "out"
            | "dist"
            | "bin"
            | "vendor"
            | "node_modules"
            | "generated"
            | "generated-sources"
            | "dependencies"
    ) {
        return false;
    }
    true
}
fn safe(e: &ignore::DirEntry) -> bool {
    if !safe_name(&e.file_name().to_string_lossy()) {
        return false;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if !fs::symlink_metadata(e.path()).is_ok_and(|m| m.file_attributes() & 0x400 == 0) {
            return false;
        }
    }
    !e.path_is_symlink()
}
pub fn scan(
    root: &Path,
    include: &[String],
    exclude: &[String],
    limit: u64,
    serial: bool,
) -> Result<(Vec<Unit>, Vec<String>), Box<dyn std::error::Error>> {
    scan_controlled(root, include, exclude, limit, serial, &Progress::default())
}
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
#[derive(Default)]
pub struct Cache(std::sync::Mutex<std::collections::HashMap<String, (blake3::Hash, Unit)>>);
#[derive(Default)]
pub struct Progress {
    pub cache: Option<std::sync::Arc<Cache>>,
    pub reused: AtomicUsize,
    pub total: AtomicUsize,
    pub done: AtomicUsize,
    pub stop: AtomicBool,
}
pub fn scan_controlled(
    root: &Path,
    include: &[String],
    exclude: &[String],
    limit: u64,
    serial: bool,
    p: &Progress,
) -> Result<(Vec<Unit>, Vec<String>), Box<dyn std::error::Error>> {
    if !root.is_dir() || root.is_symlink() {
        return Err("expected a real directory".into());
    }
    let root = root.canonicalize()?;
    let yes = patterns(include)?;
    let no = patterns(exclude)?;
    let mut paths = vec![];
    let mut warnings = vec![];
    for entry in WalkBuilder::new(&root)
        .follow_links(false)
        .parents(false)
        .require_git(false)
        .ignore(false)
        .filter_entry(|e| e.depth() == 0 || safe(e))
        .build()
    {
        if p.stop.load(Relaxed) {
            return Err("cancelled".into());
        }
        let e = match entry {
            Ok(e) => e,
            Err(err) => {
                warnings.push(err.to_string());
                continue;
            }
        };
        if let Some(err) = e.error() {
            warnings.push(err.to_string())
        }
        if !e.file_type().is_some_and(|k| k.is_file()) {
            continue;
        }
        let p = e.path().strip_prefix(&root)?;
        let id = p.to_string_lossy().replace('\\', "/");
        if (id.ends_with(".java")
            || (id.ends_with(".ts") && !id.ends_with(".d.ts") && !id.ends_with(".generated.ts")))
            && (include.is_empty() || yes.is_match(&id))
            && !no.is_match(&id)
        {
            paths.push((id, e.into_path()))
        }
    }
    paths.sort();
    p.total.store(paths.len(), Relaxed);
    let progress = p;
    // Cache the unlinked IR. Relative path plus bytes determines parsing;
    // resolution and endpoint matching must run even on cache hits.
    let previous = progress
        .cache
        .as_ref()
        .map(|cache| std::mem::take(&mut *cache.0.lock().unwrap()));
    let next = Cache::default();
    let bytes = AtomicUsize::new(0);
    let read = |(id, p): (String, std::path::PathBuf)| -> Result<Unit, String> {
        if progress.stop.load(Relaxed) {
            return Err("cancelled".into());
        }
        let load = || -> io::Result<String> {
            if !p.canonicalize()?.starts_with(&root) || p.is_symlink() {
                return Err(io::Error::other("unsafe path"));
            }
            let mut buf = vec![];
            fs::File::open(p)?
                .take(limit.saturating_add(1))
                .read_to_end(&mut buf)?;
            if buf.len() as u64 > limit {
                return Err(io::Error::other("size limit exceeded"));
            }
            String::from_utf8(buf).map_err(io::Error::other)
        };
        let s = load().map_err(|err| format!("{id}: {err}"))?;
        let unit = if let Some(old) = &previous {
            let digest = blake3::hash(s.as_bytes());
            let unit = if let Some((_, unit)) = old.get(&id).filter(|(hash, _)| hash == &digest) {
                progress.reused.fetch_add(1, Relaxed);
                unit.clone()
            } else {
                java::parse(id, &s)
            };
            if bytes.fetch_add(s.len().max(1024), Relaxed) + s.len().max(1024) <= 32 * 1024 * 1024 {
                next.0
                    .lock()
                    .unwrap()
                    .insert(unit.path.clone(), (digest, unit.clone()));
            }
            unit
        } else {
            java::parse(id, &s)
        };
        progress.done.fetch_add(1, Relaxed);
        Ok(unit)
    };
    let results: Vec<_> = if serial {
        paths.into_iter().map(read).collect()
    } else {
        paths.into_par_iter().map(read).collect()
    };
    let mut units = vec![];
    for r in results {
        match r {
            Ok(u) => {
                if u.depth_limit.is_some() {
                    warnings.push(format!("{}: AST depth exceeds 128, skipped", u.path));
                }
                if !u.errors.is_empty() {
                    warnings.push(format!("{}: syntax errors, partial results", u.path))
                }
                units.push(u)
            }
            Err(err) => warnings.push(err),
        }
    }
    if let Some(cache) = &progress.cache {
        *cache.0.lock().unwrap() = next.0.into_inner().unwrap()
    }
    http::link(&mut units);
    Ok((units, warnings))
}
pub mod graph;
pub mod metrics;
