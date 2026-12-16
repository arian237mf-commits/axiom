mod common;
use serde_json::json;
#[test]
fn conversion_archive() {
    let mut a = common::Case::default();
    let mut args = json!({"activate":true,"confirm":true,"early":true});
    for i in 0..2 {
        let id = a.save("ideas", json!({"title":"seed","status":"inbox"}));
        args["id"] = id;
        if i == 1 {
            assert_eq!(
                a.tryit("convert", args.clone()).unwrap_err().code,
                "PROJECT_CAP"
            );
            args["override"] = json!(true);
        }
        let p = a.go("convert", args.clone());
        assert!(a.tryit("convert", args.clone()).is_err());
        if i == 1 {
            let e = a.save("experiments", json!({"title":"trial","project_id":p}));
            a.save("experiment_results",json!({"experiment_id":e,"metric_name":"error","value":8,"unit":"%","observed_date":"2026-11-15","outcome":"negative","notes":"overfit","next_action":"different data"}));
            a.go(
                "save",
                json!({"table":"projects","id":p,"data":{"status":"archived"}}),
            );
            assert_eq!(a.list("experiment_results")[0]["value"], 8.0);
        }
    }
}
#[test]
fn journal_privacy() {
    let mut a = common::Case::default();
    a.save(
        "journal_entries",
        json!({"title":"private text","local_date":"2026-12-01","body_md":"private text"}),
    );
    assert!(
        !a.go("state", json!({"route":"dashboard"}))
            .to_string()
            .contains("private text")
    );
    for t in ["audit_log", "domain_events"] {
        let data = if t == "audit_log" {
            "diff_json"
        } else {
            "payload_json"
        };
        assert!(
            !a.db()
                .query_row(&format!("select {data} from {t}"), [], |r| r
                    .get::<_, String>(0))
                .unwrap()
                .contains("private text")
        );
    }
}
