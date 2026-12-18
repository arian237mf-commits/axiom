mod common;
use common::Case;
use serde_json::json;
#[test]
fn filtered_pages_are_global_and_read_only() {
    let mut c = Case::default();
    let area = c.save("life_areas", json!({"title":"math"}));
    let entries:Vec<_>=(0..205).map(|i|json!({"table":"tasks","data":{"sort_order":i,"status":"todo","title":format!("task {i}")}})).collect();
    c.go("bulk", json!({"entries":entries}));
    let id=c.save("tasks",json!({"title":"كتاب ١۲","status":"blocked","sort_order":300,"due_date":"2026-12-15","snoozed_until":"2026-12-17","area_id":area}));
    c.restart();
    let rev = c.rev();
    for bucket in ["blocked", "overdue", "deferred", "all"] {
        let p = c.go(
            "list",
            json!({"table":"tasks","task_view":{"bucket":bucket,"q":"کِتاب 12","area":area}}),
        );
        assert_eq!(p["total"], 1);
        assert_eq!(p["items"][0]["id"], id);
    }
    let backlog = c.go(
        "list",
        json!({"table":"tasks","task_view":{"bucket":"backlog"},"offset":200}),
    );
    assert_eq!(backlog["total"], 205);
    assert_eq!(backlog["items"].as_array().unwrap().len(), 5);
    assert!(backlog["next_cursor"].is_null());
    assert_eq!(
        c.go(
            "list",
            json!({"table":"tasks","task_view":{"bucket":"all","q":"%'"}})
        )["total"],
        0
    );
    assert!(
        c.tryit(
            "list",
            json!({"table":"tasks","task_view":{"bucket":"other"}})
        )
        .is_err()
    );
    assert_eq!(c.rev(), rev);
}
