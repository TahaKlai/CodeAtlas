use codeatlas::{Progress, scan, scan_controlled};
use std::{
    fs,
    sync::{Arc, atomic::Ordering::Relaxed},
};
#[test]
fn edits_deletions_and_cross_file_invalidation() {
    let d = std::env::temp_dir().join(format!("atlas-cache-{}", std::process::id()));
    fs::create_dir(&d).unwrap();
    let cache = Arc::default();
    let check = |expected| {
        let p = Progress {
            cache: Some(Arc::clone(&cache)),
            ..Default::default()
        };
        let inc = scan_controlled(&d, &[], &[], 2097152, false, &p).unwrap();
        assert_eq!(p.reused.load(Relaxed), expected);
        assert_eq!(
            serde_json::to_value(&inc).unwrap(),
            serde_json::to_value(scan(&d, &[], &[], 2097152, true).unwrap()).unwrap()
        );
        inc.0
            .into_iter()
            .flat_map(|u| u.types)
            .flat_map(|t| t.references)
            .filter(|r| r.kind == "http")
            .count()
    };
    fs::write(
        d.join("client.ts"),
        "class Client { request(){ this.http.get('/x'); } }",
    )
    .unwrap();
    fs::write(
        d.join("Api.java"),
        "class Api { @GetMapping(\"/x\") void get(){} }",
    )
    .unwrap();
    assert_eq!(check(0), 1);
    assert_eq!(check(2), 1);
    fs::write(
        d.join("Api.java"),
        "class Api { @GetMapping(\"/y\") void get(){} }",
    )
    .unwrap();
    assert_eq!(check(1), 0);
    fs::remove_file(d.join("Api.java")).unwrap();
    assert_eq!(check(1), 0);
    fs::remove_dir_all(d).unwrap()
}
