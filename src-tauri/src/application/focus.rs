use super::*;
impl App {
    pub fn is_active(&self) -> R<bool> {
        Ok(scalar(
            &self.db,
            "SELECT count(*) FROM focus_sessions WHERE state IN ('running','paused')",
        )? > 0)
    }
    pub fn background(&mut self) -> R<V> {
        let now = Utc::now().timestamp_millis();
        let session = rows(
            &self.db,
            "SELECT * FROM focus_sessions WHERE state='running'",
            &[],
        )?
        .pop()
        .unwrap_or_default();
        let elapsed = now - n(&session["heartbeat_at_ms"]);
        let limit = n(&session["limit_seconds"]);
        let tick = !session.is_null()
            && (self.clock.is_none()
                || !(0..30000).contains(&elapsed)
                || (limit > 0 && n(&session["confirmed_seconds"]) + elapsed / 1000 >= limit));
        let rev = revision(&self.db)?;
        if tick {
            self.run(Request {
                op: "heartbeat".into(),
                request_id: Uuid::new_v4(),
                expected_revision: Some(rev),
                payload: json!({"id":session["id"]}),
            })?;
        }
        let mut result = self.run(Request {
            op: "reconcile".into(),
            request_id: Uuid::new_v4(),
            expected_revision: Some(revision(&self.db)?),
            payload: json!({}),
        })?;
        if session.is_null() {
            self.auto_backup(now)?;
        }
        result["dirty"] = json!(rev != revision(&self.db)?);
        let timer = if session.is_null() {
            60
        } else if limit > 0 {
            (limit - n(&session["confirmed_seconds"]) - elapsed / 1000).clamp(1, 30)
        } else {
            30
        };
        result["wake"] = json!(timer.min(result["wake"].as_i64().unwrap_or(60)));
        Ok(result)
    }
}
impl Service<'_> {
    pub(crate) fn active(&self) -> R<V> {
        self.one(
            "SELECT * FROM focus_sessions WHERE state IN ('running','paused')",
            &[],
        )
    }
    pub(crate) fn focus(&self, op: &str, p: &V, elapsed: Option<i64>) -> R<V> {
        let row = self.active()?;
        if op == "start" {
            check(row.is_null(), "ACTIVE")?;
            let mode = s(&p["mode"]);
            let limit = match mode {
                "quick" => 300,
                "pomodoro" => {
                    self.settings["pomodoro"]
                        .as_i64()
                        .unwrap_or(25)
                        .clamp(1, 180)
                        * 60
                }
                "break" => {
                    self.settings["break_minutes"]
                        .as_i64()
                        .unwrap_or(5)
                        .clamp(1, 60)
                        * 60
                }
                "free" => 0,
                _ => return Err(err("MODE")),
            };
            let checkpoint = if p["checkpoint_id"].is_string() {
                check(self.one("SELECT id FROM interruptions WHERE status='pause' AND deleted_at_ms IS NULL AND start_date<=?1 AND coalesce(end_date,?1)>=?1",&[json!(self.today)])?.is_null(),"PAUSED")?;
                self.get("study_sessions", &p["checkpoint_id"])?
            } else {
                V::Null
            };
            let mut area = p["area_id"].clone();
            if area.is_null()
                && checkpoint["area_id"].is_string()
                && self.get("life_areas", &checkpoint["area_id"]).is_ok()
            {
                area = checkpoint["area_id"].clone();
            }
            let mut project = p["project_id"].clone();
            let mut resource = p["resource_id"].clone();
            if !p["task_id"].is_null() {
                let t = self.get("tasks", &p["task_id"])?;
                self.check_ready(&p["task_id"])?;
                if project.is_null() {
                    project = t["project_id"].clone();
                } else {
                    check(
                        t["project_id"].is_null() || project == t["project_id"],
                        "PROJECT",
                    )?;
                }
                if resource.is_null() {
                    resource = t["resource_id"].clone();
                }
                if area.is_null() {
                    area = t["area_id"].clone();
                }
            }
            let language = if p["skill_id"].is_string() && p["language_id"].is_null() {
                self.get("language_skills", &p["skill_id"])?["language_id"].clone()
            } else {
                p["language_id"].clone()
            };
            self.validate_skill(&p["skill_id"], &language)?;
            let id=self.put("focus_sessions",&V::Null,json!({"task_id":p["task_id"],"area_id":area,"node_id":p["node_id"],"resource_id":resource,"mode":mode,"state":"running","started_at_ms":self.now,"confirmed_seconds":0,"unconfirmed_seconds":0,"heartbeat_at_ms":self.now,"start_request_id":self.req,"limit_seconds":limit}),"FocusStarted")?;
            self.put("focus_contexts",&V::Null,json!({"session_id":id,"resumed_from":p["checkpoint_id"],"project_id":project,"language_id":language,"skill_id":p["skill_id"],"timezone":self.tz.to_string()}),"FocusContext")?;
            self.segment(&id, "running", 0, p)?;
            return Ok(id);
        }
        let id = &p["id"];
        check(id.is_string() && *id == row["id"], "SESSION")?;
        let mut total = n(&row["confirmed_seconds"]);
        let mut unknown = n(&row["unconfirmed_seconds"]);
        let mut running = row["state"] == "running";
        let limit = n(&row["limit_seconds"]);
        let mut event = "FocusChanged";
        let mut uncertain = false;
        if running {
            let wall = self.now - n(&row["heartbeat_at_ms"]);
            let delta = elapsed.unwrap_or(-1);
            if !(0..=45000).contains(&delta) || (wall - delta).abs() > 2000 {
                unknown = (wall / 1000).clamp(1, 86400);
                running = false;
                uncertain = true;
                event = "ReconciliationRequired";
            } else {
                total += delta / 1000;
                if limit > 0 && total >= limit {
                    total = limit;
                    running = false;
                    event = "CountdownElapsed";
                    self.reminder("timer", s(id), self.now)?;
                }
            }
        }
        let mut end = None;
        if !uncertain {
            match op {
                "resume" => {
                    check(!running && unknown == 0, "RECONCILE")?;
                    running = true
                }
                "pause" => running = false,
                "correct" => {
                    total = p["seconds"].as_i64().ok_or(err("DURATION"))?;
                    let possible = (n(&row["confirmed_seconds"]) + unknown).min(86400);
                    check(
                        (0..=possible).contains(&total) && (limit == 0 || total <= limit),
                        "DURATION",
                    )?;
                    unknown = 0;
                    running = false;
                    event = "TimeCorrected";
                }
                "discard" => end = Some("discarded"),
                "finish" => {
                    check(unknown == 0, "RECONCILE")?;
                    if row["mode"] != "break" {
                        check(total > 0, "DURATION")?;
                        let start = n(&row["started_at_ms"]);
                        self.check_session(start, self.now, &V::Null)?;
                        let context = self.one(
                            "SELECT timezone,language_id,project_id,skill_id,resumed_from FROM focus_contexts WHERE session_id=?",
                            std::slice::from_ref(id),
                        )?;
                        let tz = if context.is_null() {
                            self.tz
                        } else {
                            zone(&context["timezone"])?
                        };
                        let dt = tz.timestamp_millis_opt(start).single().ok_or(err("DATE"))?;
                        let task = if row["task_id"].is_null() {
                            V::Null
                        } else {
                            self.get("tasks", &row["task_id"])?
                        };
                        let prior=self.one("SELECT s.title,g.id goal_id FROM study_sessions s LEFT JOIN goals g ON g.id=s.goal_id AND g.deleted_at_ms IS NULL WHERE s.id=?",std::slice::from_ref(&context["resumed_from"]))?;
                        let goal = if task["goal_id"].is_string() {
                            &task["goal_id"]
                        } else {
                            &prior["goal_id"]
                        };
                        let title = p["title"]
                            .as_str()
                            .filter(|x| !x.trim().is_empty())
                            .or(task["title"].as_str())
                            .or(prior["title"].as_str())
                            .unwrap_or("Focus");
                        self.put("study_sessions",&V::Null,json!({"title":title,"goal_id":goal,"task_id":row["task_id"],"node_id":row["node_id"],"area_id":row["area_id"],"resource_id":row["resource_id"],"focus_session_id":id,"local_date":dt.date_naive(),"start":dt.format("%H:%M").to_string(),"start_at_ms":start,"end_at_ms":self.now,"duration_seconds":total,"timezone":tz.to_string(),"language_id":context["language_id"],"project_id":context["project_id"],"skill_id":context["skill_id"],"continuation":if p["complete"]==true{"finished"}else{p["continuation"].as_str().unwrap_or("continue")},"outcome":p["outcome"],"next_action":p["next_action"],"bookmark":p["bookmark"],"checklist":p["checklist"]}),"StudySessionFinished")?;
                        if !row["resource_id"].is_null() && !p["bookmark"].is_null() {
                            self.put(
                                "resources",
                                &row["resource_id"],
                                json!({"bookmark":p["bookmark"]}),
                                "BookmarkUpdated",
                            )?;
                        }
                        if p["complete"] == true {
                            self.task_action(
                                "complete",
                                &json!({"id":row["task_id"],"confirm":true}),
                            )?;
                        }
                    }
                    end = Some("finished");
                }
                "heartbeat" => {}
                _ => return Err(err("COMMAND")),
            }
        }
        let state = end.unwrap_or(if running { "running" } else { "paused" });
        self.segment(id, state, total, p)?;
        self.put("focus_sessions",id,json!({"state":state,"confirmed_seconds":total,"heartbeat_at_ms":self.now,"unconfirmed_seconds":unknown,"ended_at_ms":end.map(|_|self.now)}),event)
    }
    fn segment(&self, id: &V, state: &str, seconds: i64, p: &V) -> R<()> {
        let previous = self.one(
            "SELECT * FROM focus_segments WHERE session_id=? AND ended_at_ms IS NULL",
            std::slice::from_ref(id),
        )?;
        if previous.is_object() {
            self.put("focus_segments",&previous["id"],json!({"ended_at_ms":self.now,"confirmed_seconds":(seconds-n(&previous["confirmed_seconds"])).max(0)}),"SegmentClosed")?;
        }
        self.put("focus_segments",&V::Null,json!({"session_id":id,"started_at_ms":self.now,"ended_at_ms":matches!(state,"finished"|"discarded").then_some(self.now),"confirmed_seconds":seconds,"state":state,"reason":p["reason"]}),"Transition")?;
        Ok(())
    }
}
