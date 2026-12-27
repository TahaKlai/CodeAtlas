use codeatlas::{Progress, history::*};
use git2::{Repository, Signature};
#[test]
fn snapshots_leave_worktree_untouched() {
    let d = std::env::temp_dir().join(format!("atlas-history-{}", std::process::id()));
    let r = Repository::init(&d).unwrap();
    let sig = Signature::now("Fixture", "test@example.invalid").unwrap();
    for src in ["class A {}", "class A { B b; } class B { A a; }"] {
        let mut t = r.treebuilder(None).unwrap();
        t.insert("A.java", r.blob(src.as_bytes()).unwrap(), 0o100644)
            .unwrap();
        let tree = r.find_tree(t.write().unwrap()).unwrap();
        let parent = r.head().ok().map(|h| h.peel_to_commit().unwrap());
        r.commit(
            Some("HEAD"),
            &sig,
            &sig,
            "fixture",
            &tree,
            &parent.iter().collect::<Vec<_>>(),
        )
        .unwrap();
    }
    let f = d.join("A.java");
    std::fs::write(&f, "untouched").unwrap();
    let history = revisions(&d).unwrap();
    assert_eq!(history.len(), 2);
    let p = Progress::default();
    assert_eq!(snapshot(&d, &history[0].id, &p).unwrap().cycles, 1);
    assert_eq!(snapshot(&d, &history[1].id, &p).unwrap().types.len(), 1);
    assert!(snapshot(&d, "HEAD", &p).is_err());
    assert_eq!(std::fs::read_to_string(f).unwrap(), "untouched");
    drop(r);
    std::fs::remove_dir_all(d).unwrap()
}
