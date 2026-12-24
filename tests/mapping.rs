use codeatlas::{graph::build, http::link, java::parse, scan};
#[test]
fn dispatch() {
    let (units, warnings) = scan("examples/Dispatch".as_ref(), &[], &[], 2097152, false).unwrap();
    assert!(warnings.is_empty());
    let g = build(&units);
    assert_eq!(g.nodes.len(), 5);
    let e = g.edges.iter().find(|e| e.evidence.kind == "http").unwrap();
    assert_eq!(e.status, "inferred");
    assert_eq!(e.target, "dispatch.ParcelController");
    assert_eq!(e.evidence.at.line, 9);
    assert!(g.edges.iter().any(|e| e.from.ends_with("TrackingComponent")
        && e.target.ends_with("TrackingService")
        && e.status == "resolved"));
    let eps: Vec<_> = units
        .iter()
        .flat_map(|u| &u.types)
        .flat_map(|t| &t.endpoints)
        .filter(|e| e.client)
        .collect();
    assert_eq!(eps.len(), 2);
    assert!(eps[1].path.is_none());
}
#[test]
fn ambiguous() {
    let mut units = [
        parse(
            "test.ts".into(),
            "class T { load(){ this.http.get('/a'); this.http.post('/a'); } }",
        ),
        parse(
            "Test.java".into(),
            "class A { @GetMapping(\"/a\") void x(){} } class B { @GetMapping(\"/a\") void x(){} }",
        ),
    ];
    link(&mut units);
    let t = &units[0].types[0];
    assert_eq!(t.endpoints[0].candidates.len(), 2);
    assert!(t.endpoints[1].candidates.is_empty());
    assert!(t.references.is_empty());
}
