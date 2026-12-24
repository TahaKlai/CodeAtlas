use codeatlas::{
    Progress,
    graph::{bfs, build},
    scan_controlled,
};
use std::{
    fs,
    sync::{Arc, atomic::Ordering::Relaxed},
    time::Instant,
};
fn main() {
    let d = std::env::temp_dir().join(format!("atlas-refresh-{}", std::process::id()));
    fs::create_dir(&d).unwrap();
    println!("files,round,incremental,scan_us,graph_us,impact_us,reused");
    for count in [100usize, 500, 1000, 5000] {
        for i in 0..count {
            let field = if i == 0 {
                String::new()
            } else {
                format!("Node{} previous;", i - 1)
            };
            fs::write(
                d.join(format!("Node{i}.java")),
                format!("package bench; class Node{i} {{ {field} int index() {{ return {i}; }} }}"),
            )
            .unwrap()
        }
        let cache = Arc::default();
        for trial in 0..6 {
            fs::write(
                d.join("Node0.java"),
                format!("package bench; class Node0 {{ int index() {{ return {trial}; }} }}"),
            )
            .unwrap();
            for cached in [trial % 2 == 0, trial % 2 != 0] {
                let p = Progress {
                    cache: cached.then(|| Arc::clone(&cache)),
                    ..Default::default()
                };
                let start = Instant::now();
                let (units, w) = scan_controlled(&d, &[], &[], 2097152, false, &p).unwrap();
                let scan = start.elapsed().as_micros();
                let hits = p.reused.load(Relaxed);
                assert!(w.is_empty());
                assert_eq!(units.len(), count);
                let start = Instant::now();
                let graph = build(&units);
                let graph_time = start.elapsed().as_micros();
                let start = Instant::now();
                let impact = bfs(&graph.dependents, 0, usize::MAX);
                let time = start.elapsed().as_micros();
                assert_eq!(impact.len(), count - 1);
                assert_eq!(graph.edges.len(), count - 1);
                for edge in &graph.edges {
                    let i: usize = edge
                        .from
                        .strip_prefix("bench.Node")
                        .unwrap()
                        .parse()
                        .unwrap();
                    assert_eq!(edge.target, format!("bench.Node{}", i - 1));
                    assert_eq!(edge.status, "resolved")
                }
                if trial > 0 {
                    assert_eq!(hits, if cached { count - 1 } else { 0 });
                    println!("{count},{trial},{cached},{scan},{graph_time},{time},{hits}")
                }
            }
        }
    }
    fs::remove_dir_all(d).unwrap()
}
