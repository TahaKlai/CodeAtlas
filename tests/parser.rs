use codeatlas::{java::parse, scan};
#[test]
fn declarations() {
    let u = parse(
        "Sample.java".into(),
        "package café; import java.util.*; @Deprecated class Étude<T> extends Base implements Task { T a,b; Étude(Store s) {} @Override public List<Item> run(Input i){return null;} enum State { READY } }",
    );
    assert!(u.errors.is_empty());
    assert_eq!(u.imports[0].name, "java.util.*");
    assert_eq!(u.types[0].id, "café.Étude.State");
    let t = &u.types[1];
    assert_eq!(t.declaration.annotations, ["Deprecated"]);
    assert_eq!(t.members[3].annotations, ["Override"]);
    assert_eq!(
        t.members
            .iter()
            .map(|x| x.name.as_str())
            .collect::<Vec<_>>(),
        ["a", "b", "Étude", "run"]
    );
    assert_eq!(
        t.references
            .iter()
            .map(|x| x.kind.as_str())
            .collect::<Vec<_>>(),
        [
            "extends",
            "implements",
            "field",
            "constructor",
            "return",
            "type_argument",
            "parameter"
        ]
    );
    assert!(
        !parse("bad.java".into(), "class Broken { void x(")
            .errors
            .is_empty()
    );
}
#[test]
fn discovery() {
    let d = std::env::temp_dir().join(format!("atlas-test-{}", std::process::id()));
    use std::fs;
    fs::create_dir(&d).unwrap();
    fs::write(d.join(".gitignore"), "Ignored.java").unwrap();
    for n in ["Ignored", "Secrets", "A", "B", "C"] {
        fs::write(d.join(format!("{n}.java")), "class X {}").unwrap()
    }
    fs::write(d.join("Big.java"), [32; 100]).unwrap();
    fs::create_dir(d.join("target")).unwrap();
    fs::write(d.join("target/Z.java"), "class Z {}").unwrap();
    let (u, w) = scan(&d, &[], &["C.java".into()], 20, false).unwrap();
    assert_eq!(u.len(), 2);
    assert_eq!(w.len(), 1);
    assert_eq!(
        scan(&d, &["A.java".into()], &[], 20, true).unwrap().0.len(),
        1
    );
    fs::remove_dir_all(d).unwrap()
}
