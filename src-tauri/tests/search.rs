mod common;
use serde_json::json;
#[test]
fn search_dashboard() {
    let mut a = common::Case::default();
    let home = a.go("state", json!({"route":"dashboard"}));
    assert!(home["dashboard"]["mission"].is_null());
    assert_eq!(
        home["dashboard"]["report"]["distribution"]["drift"],
        serde_json::Value::Null
    );
    a.save("notes", json!({"title":"كِتاب ي١۲","body_md":"درخت"}));
    a.save(
        "journal_entries",
        json!({"title":"کتاب ی12","local_date":"2026-12-01"}),
    );
    let hits = a.go("search", json!({"q":"کتاب ی12"}));
    assert_eq!(hits.as_array().unwrap().len(), 1);
    assert_eq!(hits[0]["title"], "كِتاب ي١۲");
    assert_eq!(a.go("search", json!({"q":"%' OR 1"})), json!([]));
}
