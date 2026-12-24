use std::process::Command;
fn report(args: &[&str]) -> serde_json::Value {
    let out = Command::new(env!("CARGO_BIN_EXE_codeatlas"))
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "{:?}", out.stderr);
    serde_json::from_slice(&out.stdout).unwrap()
}
#[test]
fn fixture() {
    let r = report(&["export", "examples/java-project"]);
    assert_eq!(
        r,
        report(&["export", "examples/java-project", "--sequential"])
    );
    assert_eq!(
        r["metrics"],
        serde_json::json!({"files":5,"types":9,"classes":6,"methods":4,"dependencies":10})
    );
    assert_eq!(
        r["cycles"],
        serde_json::json!([["shop.core.Refund", "shop.core.Receipt"]])
    );
    assert_eq!(r["graph"]["edges"][0]["evidence"]["at"]["line"], 7);
    let i = report(&[
        "impact",
        "examples/java-project",
        "--from",
        "shop.store.OrderStore",
        "--format",
        "json",
    ]);
    let steps = i["traversal"]["steps"].as_array().unwrap();
    assert_eq!(steps.len(), 2);
    for (j, id) in ["shop.core.CheckoutService", "shop.api.CheckoutController"]
        .iter()
        .enumerate()
    {
        assert_eq!(
            i["graph"]["nodes"][steps[j]["node"].as_u64().unwrap() as usize],
            *id
        );
        assert_eq!(steps[j]["distance"], j + 1);
    }
}
