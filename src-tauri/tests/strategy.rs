mod common;
use common::Case;
use serde_json::{Value as V, json};
fn plan() -> V {
    let mut p: V = serde_json::from_str(include_str!("../../schemas/plan-template.json")).unwrap();
    p["plan"]["start_date"] = json!("2026-12-01");
    p["plan"]["end_date"] = json!("2027-11-30");
    p["goals"] = json!([{"key":"g","title":"A","area_key":"math","metrics":[{"key":"m","title":"sets","type":"count","baseline":0,"target":5}]}]);
    p
}
#[test]
fn locked_versions() {
    let mut a = Case::default();
    let mut p = plan();
    a.go("draft", json!({"doc":p}));
    a.go("publish", json!({}));
    a.restart();
    let first = a.list("plan_versions")[0].clone();
    assert_eq!(
        serde_json::from_str::<V>(first["snapshot_json"].as_str().unwrap()).unwrap(),
        p
    );
    assert!(
        a.db()
            .execute_batch("update plan_versions set version_no=2")
            .is_err()
    );
    assert_eq!(
        a.tryit("save", json!({"table":"goals","data":{"title":"B"}}))
            .unwrap_err()
            .code,
        "CHANGE_REQUEST_REQUIRED"
    );
    let goal = a.list("goals")[0]["id"].clone();
    for title in ["B", "A"] {
        p["goals"][0]["title"] = json!(title);
        a.go("draft", json!({"doc":p}));
        let id = a.go("request_change", json!({"reason":"correction"}));
        assert!(
            a.tryit("decide", json!({"id":id,"decision":"approved"}))
                .is_err()
        );
        a.go(
            "decide",
            json!({"id":id,"decision":"approved","override":true}),
        );
        a.go("apply", json!({"id":id}));
        assert_eq!(a.list("goals")[0]["title"], title);
        assert_eq!(a.list("goals")[0]["id"], goal);
    }
    assert_eq!(a.list("plan_versions").as_array().unwrap().len(), 3);
    assert_eq!(
        axiom::engines::graph::progress(&[(1., Some(1.)), (3., None)]),
        (Some(1.), 0.25)
    );
}
#[test]
fn atomic_invalid() {
    let mut a = Case::default();
    for (k, v) in [("area_key", "none"), ("parent_key", "g"), ("extra", "x")] {
        let mut p = plan();
        p["goals"][0][k] = json!(v);
        let e = a.tryit("draft", json!({"doc":p})).unwrap_err();
        assert!(e.details.contains("goals"));
        assert_eq!(a.rev(), 0);
    }
}

#[test]
fn vision_scenarios() {
    let mut c = Case::default();
    let a = c.save(
        "visions",
        json!({"title":"A","horizon_start":"2027-01-01","scenario":"A"}),
    );
    let b = c.save(
        "visions",
        json!({"title":"B","prerequisite":a,"scenario":"B"}),
    );
    assert!(
        c.tryit(
            "save",
            json!({"table":"visions","id":a,"data":{"horizon_end":"2026-01-01"}})
        )
        .is_err()
    );
    assert!(
        c.tryit(
            "save",
            json!({"table":"visions","id":a,"data":{"prerequisite":b}})
        )
        .is_err()
    );
    assert_eq!(c.list("plan_versions"), json!([]));
}
