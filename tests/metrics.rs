use codeatlas::{graph::build, java::parse, metrics::summarize};
#[test]
fn source_metrics() {
    let u = parse(
        "A.java".into(),
        "// note\nclass A {\n\n private int f(int a, int b){ // branch\n if(a>0 && b>0){while(a>b)a--; }\n return a;\n }\n}\n",
    );
    assert_eq!(
        (u.physical_lines, u.source_lines, u.comment_lines),
        (8, 6, 2)
    );
    let m = &u.types[0].members[0];
    assert_eq!(
        (m.complexity, m.nesting, m.parameters.len()),
        (Some(4), 2, 2)
    );
    assert_eq!(m.visibility, "-");
    assert_eq!(m.type_name.as_deref(), Some("int"));
}
#[test]
fn packages() {
    let u = [
        parse(
            "A".into(),
            "package a; class A { b.B dep; b.B other; class Inner{} Inner v; }",
        ),
        parse("B".into(), "package b; interface B { a.A get(); }"),
        parse("C".into(), "package c; record C(b.B[] items) {}"),
    ];
    let g = build(&u);
    assert!(
        g.edges
            .iter()
            .any(|e| e.target == "a.A.Inner" && e.status == "resolved")
    );
    let m = summarize(&u, &g);
    assert_eq!(m.packages["a"].instability, Some(0.5));
    assert_eq!(m.packages["b"].abstractness, 1.);
    assert_eq!(m.packages["b"].instability, Some(1. / 3.));
    assert_eq!(m.packages["c"].distance, Some(0.));
    assert_eq!(m.cycles.len(), 1);
    assert_eq!(m.cycles[0].len(), 2);
    let t = [parse("D".into(), "class D{}")];
    assert_eq!(summarize(&t, &build(&t)).packages[""].distance, None)
}
