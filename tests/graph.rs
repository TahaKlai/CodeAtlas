use codeatlas::{graph::*, java::parse};
#[test]
fn exhaustive_four_vertices() {
    for bits in 0..65536u32 {
        let adj: Vec<Vec<usize>> = (0..4)
            .map(|v| (0..4).filter(|w| bits & (1 << (4 * v + w)) != 0).collect())
            .collect();
        let mut group = [usize::MAX; 4];
        for (i, c) in tarjan(&adj).iter().enumerate() {
            for &v in c {
                assert_eq!(group[v], usize::MAX);
                group[v] = i
            }
        }
        let reach: Vec<_> = (0..4).map(|v| bfs(&adj, v, 4)).collect();
        let path = |v: usize, w: usize| v == w || reach[v].iter().any(|s| s.node == w);
        for v in 0..4 {
            assert_ne!(group[v], usize::MAX);
            for w in 0..4 {
                assert_eq!(group[v] == group[w], path(v, w) && path(w, v));
                if path(v, w) {
                    assert!(group[v] >= group[w])
                }
            }
        }
    }
}
#[test]
fn resolution() {
    let units = [
        parse("a".into(), "package a; class X {}"),
        parse("b".into(), "package b; class X {} class Y {}"),
        parse(
            "c".into(),
            "package c; import a.*; import b.*; import java.util.List; class Z { X x; Y y; List<a.X> items; Missing m; }",
        ),
    ];
    let g = build(&units);
    assert_eq!(
        g.edges.iter().map(|e| e.status).collect::<Vec<_>>(),
        [
            "ambiguous",
            "inferred",
            "external",
            "resolved",
            "unresolved"
        ]
    );
    assert_eq!(components(&g).len(), 2);
}
#[test]
fn deep_chain() {
    let mut adj: Vec<_> = (1..100000).map(|i| vec![i]).collect();
    adj.push(vec![]);
    assert_eq!(tarjan(&adj).len(), 100000);
    adj[99999].push(0);
    assert_eq!(tarjan(&adj).len(), 1);
}
#[test]
fn shortest() {
    let adj = vec![vec![1, 2], vec![0, 2, 3], vec![3], vec![]];
    assert_eq!(bfs(&adj, 0, 1).len(), 2);
    assert_eq!(
        bfs(&adj, 0, 10)[2],
        Step {
            node: 3,
            distance: 2,
            via: 1
        }
    );
}
