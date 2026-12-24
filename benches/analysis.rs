use codeatlas::{
    graph::{build, tarjan},
    scan,
};
use std::{fs, time::Instant};
fn main() {
    let d = std::env::temp_dir().join(format!("atlas-bench-{}", std::process::id()));
    fs::create_dir(&d).unwrap();
    let mut previous = 0;
    println!("threads {}", rayon::current_num_threads());
    for count in [100, 500, 1000, 5000] {
        for i in previous..count {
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
        previous = count;
        for run in 0..6 {
            for serial in [run % 2 == 0, run % 2 != 0] {
                let now = Instant::now();
                let (units, warnings) = scan(&d, &[], &[], 2097152, serial).unwrap();
                let parse = now.elapsed().as_micros();
                assert!(warnings.is_empty());
                assert_eq!(units.len(), count);
                let now = Instant::now();
                let g = build(&units);
                let graph = now.elapsed().as_micros();
                assert_eq!(g.nodes.len(), count);
                assert_eq!(g.edges.len(), count - 1);
                for e in &g.edges {
                    let i: usize = e.from.strip_prefix("bench.Node").unwrap().parse().unwrap();
                    assert_eq!(e.target, format!("bench.Node{}", i - 1));
                    assert_eq!(e.status, "resolved")
                }
                let now = Instant::now();
                assert_eq!(tarjan(&g.dependencies).len(), count);
                let scc = now.elapsed().as_micros();
                if run > 0 {
                    println!("{count} {serial} {parse} {graph} {scc}")
                }
            }
        }
    }
    fs::remove_dir_all(d).unwrap()
}
