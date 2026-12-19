use chrono::{Datelike, Duration, NaiveDate as Date, NaiveTime as Time, TimeZone, Timelike, Utc};
use chrono_tz::Tz;
use rusqlite::{Connection as Db, OptionalExtension, params};
use serde_json::{Value as V, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
    sync::LazyLock,
};
use uuid::Uuid;
mod backup;
pub use backup::BackupControl;
mod persistence;
pub mod sync;
use persistence::*;
mod application;

pub mod engines;

#[derive(Debug, serde::Serialize)]
pub struct Error {
    pub code: String,
    message_key: String,
    pub details: String,
    retryable: bool,
}
type R<T> = Result<T, Error>;
fn err(code: &str) -> Error {
    Error {
        code: code.into(),
        message_key: code.into(),
        details: String::new(),
        retryable: code == "STALE",
    }
}
fn detail(code: &str, d: impl ToString) -> Error {
    Error {
        details: d.to_string(),
        ..err(code)
    }
}
fn check(ok: bool, c: &str) -> R<()> {
    if ok { Ok(()) } else { Err(err(c)) }
}
impl From<rusqlite::Error> for Error {
    fn from(e: rusqlite::Error) -> Error {
        match e.sqlite_error_code() {
            Some(rusqlite::ErrorCode::DiskFull) => err("SPACE"),
            Some(rusqlite::ErrorCode::ConstraintViolation) => err("CONSTRAINT"),
            _ => {
                #[cfg(debug_assertions)]
                eprintln!("db: {e}");
                err("DATABASE")
            }
        }
    }
}
impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Error {
        err(if e.kind() == std::io::ErrorKind::StorageFull {
            "SPACE"
        } else {
            "IO"
        })
    }
}
impl From<serde_json::Error> for Error {
    fn from(_: serde_json::Error) -> Error {
        err("INVALID_JSON")
    }
}
fn uid() -> String {
    Uuid::new_v4().to_string()
}
fn hash(s: impl AsRef<[u8]>) -> String {
    format!("{:x}", Sha256::digest(s))
}
fn s(v: &V) -> &str {
    v.as_str().unwrap_or("")
}
fn n(v: &V) -> i64 {
    v.as_i64().unwrap_or(0)
}
fn list(v: &V) -> &[V] {
    v.as_array().map(Vec::as_slice).unwrap_or(&[])
}
fn date(v: &V) -> R<Date> {
    let day: Date = s(v).parse().map_err(|_| err("DATE"))?;
    check((1800..=2300).contains(&day.year()), "DATE")?;
    Ok(day)
}
fn time(v: &V) -> R<Time> {
    Time::parse_from_str(s(v), "%H:%M").map_err(|_| err("TIME"))
}
fn zone(v: &V) -> R<Tz> {
    s(v).parse().map_err(|_| err("TIMEZONE"))
}
fn parse(v: &V) -> R<V> {
    Ok(serde_json::from_str(s(v))?)
}
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub op: String,
    pub request_id: Uuid,
    pub expected_revision: Option<i64>,
    #[serde(default)]
    pub payload: V,
}
pub struct App {
    db: Db,
    root: PathBuf,
    demo: bool,
    control: BackupControl,
    clock: Option<(std::time::Instant, i64)>,
}
pub(crate) struct Service<'a> {
    db: &'a Db,
    now: i64,
    req: String,
    rev: i64,
    settings: V,
    today: Date,
    tz: Tz,
}
impl App {
    pub fn open(path: impl AsRef<Path>, demo: bool) -> R<Self> {
        let root = path.as_ref().join(if demo { "demo" } else { "production" });
        if root.try_exists()? {
            application::files::checked_local(&root, true)?;
        }
        backup::rollback(&root)?;
        for d in [
            "database",
            "attachments",
            "backups",
            "exports",
            "logs",
            "config",
        ] {
            fs::create_dir_all(root.join(d))?;
            application::files::checked_local(&root.join(d), true)?;
        }
        let file = root.join("database/main.sqlite");
        if file.symlink_metadata().is_ok() {
            application::files::checked_path(&file)?;
        }
        let mut db = Db::open(file)?;
        migrate(&mut db, &root)?;
        let mut app = Self {
            db,
            root,
            demo,
            clock: None,
            control: BackupControl::default(),
        };
        if demo && scalar(&app.db, "SELECT count(*) FROM tasks")? == 0 {
            app.run(Request{op:"save".into(),request_id:Uuid::new_v4(),expected_revision:Some(revision(&app.db)?),payload:json!({"table":"tasks","data":{"title":"نمونه · مرور یک تعریف","status":"todo","estimated_minutes":5}})})?;
        }
        Ok(app)
    }
    pub fn run(&mut self, r: Request) -> R<V> {
        let elapsed = self.clock.map(|(t, _)| t.elapsed().as_millis() as i64);
        self.call(r, Utc::now().timestamp_millis(), elapsed)
    }
    pub fn at(&mut self, r: Request, now: i64) -> R<V> {
        let elapsed = self.clock.map(|(_, then)| now - then);
        self.call(r, now, elapsed)
    }
    fn call(&mut self, r: Request, now: i64, elapsed: Option<i64>) -> R<V> {
        const TIMER: &[&str] = &[
            "start",
            "resume",
            "pause",
            "correct",
            "discard",
            "finish",
            "heartbeat",
        ];
        match r.op.as_str() {
            "purge" => {
                check(
                    r.payload["confirm"] == "DELETE"
                        && r.expected_revision == Some(revision(&self.db)?),
                    "CONFIRM",
                )?;
                self.backup("manual")?;
            }
            "owner_files" => return self.owner_files(s(&r.payload["owner"]), s(&r.payload["id"])),
            "collect_managed" => {
                return self.collect_managed(
                    r.expected_revision.ok_or(err("STALE"))?,
                    r.payload["confirm"] == true,
                );
            }
            "storage" => return self.storage(),
            "remove_demo" => {
                return self.remove_demo(
                    s(&r.payload["confirm"]),
                    r.expected_revision.ok_or(err("STALE"))?,
                );
            }
            "backup_status" => return self.control.status(),
            "cancel_backup" => {
                self.control.cancel(s(&r.payload["id"]))?;
                return Ok(json!(true));
            }
            "backup" => return self.backup("manual"),
            "retry_mirror" => return self.retry_mirror(),
            "destination" => return self.destination(),
            "backups" => return Ok(json!(self.backups()?)),
            "verify" => return self.verify(s(&r.payload["name"])),
            "replace" => {
                return self.replace_selected(
                    r.payload["name"].as_str(),
                    s(&r.payload["confirm"]),
                    r.expected_revision.ok_or(err("STALE"))?,
                    r.payload["archive_sha256"].as_str(),
                );
            }
            "workspace" => {
                check(r.expected_revision == Some(revision(&self.db)?), "STALE")?;
                check(!self.is_active()?, "ACTIVE")?;
                let demo = r.payload["demo"] == true;
                let mut next = App::open(self.root.parent().ok_or(err("PATH"))?, demo)?;
                next.control = self.control.clone();
                *self = next;
                return Ok(json!(true));
            }
            _ => {}
        }
        let latest_backup = if r.op == "state" && r.payload["route"] == "dashboard" {
            self.backups()?
                .into_iter()
                .find(|x| !s(&x["name"]).contains("-import-"))
        } else {
            None
        };
        let tx = self
            .db
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let req = r.request_id.to_string();
        let rev = revision(&tx)?;
        let settings: V = serde_json::from_str(
            &tx.query_row(
                "SELECT value_json FROM settings WHERE key='user'",
                [],
                |r| r.get::<_, String>(0),
            )
            .optional()?
            .unwrap_or_else(|| "{}".into()),
        )?;
        let tz = zone(&settings["timezone"]).unwrap_or(chrono_tz::UTC);
        let today = chrono::DateTime::from_timestamp_millis(now)
            .ok_or(err("DATE"))?
            .with_timezone(&tz)
            .date_naive();
        let a = Service {
            db: &tx,
            now,
            req: req.clone(),
            rev,
            settings,
            today,
            tz,
        };
        let p = &r.payload;
        check(p.to_string().len() <= 8_388_608, "LIMIT")?;
        let v=match r.op.as_str(){
 "state"=>{let mut state=a.state(p,self.demo)?;if let Some(file)=latest_backup{state["last_backup"]=file;}state},
 "calibration"=>{
 let report=a.report(&json!({"from":a.today-Duration::days(14),"to":a.today-Duration::days(1),"summary_only":true,"compare":false}))?;
 let days=n(&report["distribution"]["days"]);
 let seconds=n(&report["distribution"]["seconds"]);
 let mut result=a.one("SELECT count(*) topics,count(DISTINCT CASE WHEN EXISTS(SELECT 1 FROM mastery_evidence e JOIN assessments x ON x.id=e.assessment_id WHERE e.node_id=k.id AND e.verified=1 AND e.deleted_at_ms IS NULL AND x.deleted_at_ms IS NULL) THEN k.id END) verified FROM knowledge_nodes k WHERE k.deleted_at_ms IS NULL",&[])?;
 result["days"]=json!(days);
 result["series"]=report["series"].clone();
 if days>0 {result["mean"]=json!((seconds+30*days)/(60*days));result["weekly"]=json!((seconds*7+30*days)/(60*days));} result
 },
 "preview_handoff"=>a.handoff(p,false)?,
 "review_snapshot"=>a.get("periodic_reviews",&p["id"])?,
 "review_summary"=>a.review_summary(p)?,
 "list"=>a.page(p)?,"search"=>a.search(p)?,"record"=>{let t=s(&p["table"]);check(CATALOG[t]["internal"]==false,"TABLE")?;a.get(t,&p["id"])?},"dashboard"=>a.dashboard(p)?,
 "health"=>health(&tx)?,
 "rebuild_search"=>a.rebuild_search()?,
 "resolve_hit"=>a.resolve_hit(p)?,
 "journal"=>a.journal(p)?,
 "history"=>a.record_history(p)?,
 "card_preview"=>a.card_import(p,false)?,
 "card_export"=>a.export_cards()?,
 "skill_report"=>a.skills_report(p)?,
 "assessment_history"=>json!(a.assessment_history(&[p["from"].clone(),p["to"].clone()])?),
 "project_report"=>a.project_report(&p["id"])?,
 "idea_queue"=>a.idea_queue()?,
 "library"=>a.library(p)?,

 "diagnostics"=>{let health=health(&tx)?;json!({"app":env!("CARGO_PKG_VERSION"),"schema":health["schema"],"integrity":health["integrity"],"sqlite":rusqlite::version(),"os":std::env::consts::OS,"arch":std::env::consts::ARCH})},
 "dependencies"=>a.dependencies_for(p)?,
 "portable_export"=>a.portable(p)?,
 "audit"=>json!(a.query("SELECT entity_type,action,at_ms,revision_after FROM audit_log ORDER BY at_ms DESC,id LIMIT 100 OFFSET ?",&[json!(n(&p["offset"]).max(0))])?),
 "trash_list"=>a.trash_page(p)?,
 "version_scores"=>json!(a.version_scores(&p["id"],if p["as_of"].is_null(){a.today}else{date(&p["as_of"])?})?),
 "graph_export"=>a.graph_export(p["include_references"]==true)?,
 "atlas_page"=>a.atlas(p)?,
 "navigate"=>a.navigation(p,&a.report(&V::Null)?)?,
 "path_for"=>a.path_for(&p["id"])?,"report"=>a.report(p)?,


 "preview_week"=>a.week(p,false)?,
 "preview_recovery"=>{tx.execute_batch("SAVEPOINT recovery_preview")?;a.recovery_changes(p)?;let proposal=a.recovery_proposal(p)?;tx.execute_batch("ROLLBACK TO recovery_preview; RELEASE recovery_preview")?;json!(proposal)},
 "workload"=>a.workload(&p["id"])?,
 "calendar_preview"=>a.calendar_preview(p)?,
 "calendar_archive"=>a.calendar_archive()?,
 "habit_day"=>a.habit_day(date(&p["date"])?)?,
 "proposal"=>json!(a.proposal(p)?),"calendar"=>json!(a.calendar(date(&p["from"])?,date(&p["to"])?)?),
 "validate_plan"=>{application::plans::validate(&p["doc"],p["publish"]==true)?;json!(true)},
 _=>{
 let digest=hash(serde_json::to_vec(&(&r.op,p))?);
 if let Some((old,signature))=tx.query_row("select result,digest from receipts left join receipt_digests using(request_id) where request_id=?",[&req],|row|Ok((row.get::<_,String>(0)?,row.get::<_,Option<String>>(1)?))).optional()?{
 check(signature.is_some(),"LEGACY_RECEIPT")?;
 check(signature.as_ref()==Some(&digest),"REQUEST_REUSED")?;
 return Ok(serde_json::from_str(&old)?)
 }
 check(r.expected_revision==Some(rev),"STALE")?;
 let result=if TIMER.contains(&r.op.as_str()){a.focus(&r.op,p,elapsed)?}else{a.mutate(&r.op,p)?};
 if r.op!="reconcile"{
 tx.execute("insert into receipts values(?,?)",params![req,result.to_string()])?;
 tx.execute("insert into receipt_digests values(?,?)",params![req,digest])?;
 }
 result}
 };
        tx.commit()?;
        if TIMER.contains(&r.op.as_str()) {
            self.clock = Some((std::time::Instant::now(), now));
        }
        Ok(v)
    }
}
