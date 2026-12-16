#![allow(dead_code)]
use axiom::*;
use serde_json::{Value as V, json};
pub struct Case {
    pub app: App,
    pub root: tempfile::TempDir,
    pub now: i64,
}
impl Default for Case {
    fn default() -> Self {
        let root = tempfile::tempdir().unwrap();
        Self {
            app: App::open(root.path(), false).unwrap(),
            root,
            now: 1797408000000,
        }
    }
}
impl Case {
    pub fn db(&self) -> rusqlite::Connection {
        rusqlite::Connection::open(self.root.path().join("production/database/main.sqlite"))
            .unwrap()
    }
    pub fn rev(&self) -> i64 {
        self.db()
            .query_row(
                "select coalesce(max(device_seq),0) from sync_events",
                [],
                |r| r.get(0),
            )
            .unwrap()
    }
    pub fn restart(&mut self) {
        self.app = App::open(self.root.path(), false).unwrap()
    }
    pub fn tryit(&mut self, op: &str, payload: V) -> Result<V, Error> {
        self.app.at(
            Request {
                op: op.into(),
                request_id: uuid::Uuid::new_v4(),
                expected_revision: Some(self.rev()),
                payload,
            },
            self.now,
        )
    }
    pub fn go(&mut self, op: &str, payload: V) -> V {
        self.tryit(op, payload).unwrap()
    }
    pub fn save(&mut self, t: &str, data: V) -> V {
        self.go("save", json!({"table":t,"data":data}))
    }
    pub fn list(&mut self, t: &str) -> V {
        self.go("list", json!({"table":t}))["items"].clone()
    }
}
