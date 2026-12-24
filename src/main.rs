mod server;
use clap::{Parser, ValueEnum};
use codeatlas::{graph::*, scan};
use std::path::PathBuf;
#[derive(Clone, ValueEnum)]
enum Command {
    Serve,
    Scan,
    Analyze,
    Graph,
    Metrics,
    Export,
    Impact,
}
#[derive(Clone, ValueEnum)]
enum Format {
    Text,
    Json,
}
#[derive(Parser)]
#[command(version, about = "Read-only Java architecture explorer")]
struct Args {
    command: Command,
    root: PathBuf,
    #[arg(long, default_value_t = 50900)]
    port: u16,
    #[arg(long)]
    approve: Option<PathBuf>,
    #[arg(long)]
    include: Vec<String>,
    #[arg(long)]
    exclude: Vec<String>,
    #[arg(long, default_value_t = 2097152)]
    max_bytes: u64,
    #[arg(long)]
    format: Option<Format>,
    /// Fully qualified type for impact or forward graph traversal
    #[arg(long)]
    from: Option<String>,
    #[arg(long,default_value_t=usize::MAX)]
    depth: usize,
    #[arg(long)]
    threads: Option<std::num::NonZeroUsize>,
    #[arg(long)]
    sequential: bool,
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a = Args::parse();
    if let Some(n) = a.threads {
        rayon::ThreadPoolBuilder::new()
            .num_threads(n.get())
            .build_global()?
    }
    if matches!(a.command, Command::Serve) {
        tokio::runtime::Runtime::new()?.block_on(server::serve(a.root, a.port, a.approve))?;
        return Ok(());
    }
    let (units, warnings) = scan(&a.root, &a.include, &a.exclude, a.max_bytes, a.sequential)?;
    let g = build(&units);
    let groups = tarjan(&g.dependencies);
    let cycles: Vec<_> = groups
        .iter()
        .filter(|c| c.len() > 1)
        .map(|c| c.iter().map(|&i| g.nodes[i]).collect::<Vec<_>>())
        .collect();
    let types: Vec<_> = units.iter().flat_map(|u| &u.types).collect();
    let methods = types
        .iter()
        .flat_map(|t| &t.members)
        .filter(|m| m.kind == "method")
        .count();
    let classes = types
        .iter()
        .filter(|t| t.declaration.kind == "class")
        .count();
    let pairs: usize = g.dependencies.iter().map(Vec::len).sum();
    let reverse = matches!(a.command, Command::Impact);
    if reverse && a.from.is_none() {
        return Err("impact requires --from PACKAGE.Type".into());
    }
    let mut steps = vec![];
    if let Some(id) = &a.from {
        let i = g
            .nodes
            .binary_search(&id.as_str())
            .map_err(|_| "unknown type")?;
        if g.duplicates.contains(&id.as_str()) {
            return Err("duplicate type".into());
        }
        steps = bfs(
            if reverse {
                &g.dependents
            } else {
                &g.dependencies
            },
            i,
            a.depth,
        )
    }
    if matches!(a.format, Some(Format::Json))
        || matches!(a.command, Command::Export) && a.format.is_none()
    {
        let report = serde_json::json!({"schema":1,"summary":codeatlas::metrics::summarize(&units,&g),"files":units,"warnings":warnings,"graph":g,"cycles":cycles,"dependency_first_sccs":groups,"weak_components":components(&g),"traversal":{"from":a.from,"reverse":reverse,"steps":steps},"metrics":{"files":units.len(),"classes":classes,"types":types.len(),"methods":methods,"dependencies":pairs}});
        serde_json::to_writer_pretty(std::io::stdout().lock(), &report)?;
        println!();
        return Ok(());
    }
    for w in warnings {
        eprintln!("warning: {w}")
    }
    for id in &g.duplicates {
        eprintln!("duplicate type: {id}")
    }
    println!(
        "{} files | {} types | {classes} classes | {methods} methods | {pairs} dependencies | {} cyclic groups",
        units.len(),
        types.len(),
        cycles.len()
    );
    if matches!(a.command, Command::Scan | Command::Analyze) {
        for u in &units {
            println!("{}", u.path);
            for t in &u.types {
                println!(
                    "  {} {} @{}",
                    t.declaration.kind, t.id, t.declaration.at.line
                );
                for m in &t.members {
                    println!("    {} {} @{}", m.kind, m.name, m.at.line)
                }
            }
        }
    }
    if matches!(a.command, Command::Graph | Command::Analyze) {
        for e in &g.edges {
            println!(
                "{} --{}--> {} [{}] {}:{}:{}",
                e.from,
                e.evidence.kind,
                e.target,
                e.status,
                e.path,
                e.evidence.at.line,
                e.evidence.at.column
            )
        }
        for c in cycles {
            println!("Cycle group: {}", c.join(", "))
        }
    }
    if reverse {
        println!("Potential dependents (distance from changed type)")
    }
    for s in steps {
        let (v, w) = if reverse {
            (s.node, s.via)
        } else {
            (s.via, s.node)
        };
        println!("{} hops: {} -> {}", s.distance, g.nodes[v], g.nodes[w]);
        for e in g.edges.iter().filter(|e| {
            e.from == g.nodes[v]
                && e.target == g.nodes[w]
                && matches!(e.status, "resolved" | "inferred")
        }) {
            println!(
                "  {} [{}] {}:{}",
                e.evidence.kind, e.status, e.path, e.evidence.at.line
            )
        }
    }
    Ok(())
}
