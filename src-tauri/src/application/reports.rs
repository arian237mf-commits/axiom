use super::*;
impl Service<'_>{
 pub(crate) fn report(&self,p:&V)->R<V>{
 let end=if p["to"].is_null(){self.today}else{date(&p["to"])?};
 let start=if p["from"].is_null(){end-Duration::days(6)}else{date(&p["from"])?};
 check((0..=730).contains(&(end-start).num_days())&&start.year()>=1900&&end.year()<=2200,"RANGE")?;
 let range=[json!(start),json!(end)];
 let args=[range[0].clone(),range[1].clone(),p["area"].clone(),p["goal"].clone()];
 let cond="deleted_at_ms IS NULL AND local_date BETWEEN ?1 AND ?2 AND (?3 IS NULL OR area_id=?3) AND (?4 IS NULL OR goal_id=?4)";
 let daily=self.query(&format!("SELECT local_date day,sum(duration_seconds) seconds,sum(trim(coalesce(outcome,''))!='') outputs FROM study_sessions WHERE {cond} GROUP BY local_date ORDER BY local_date"),&args)?;
 let areas=self.query(&format!("WITH totals AS (SELECT coalesce(area_id,'') id,sum(duration_seconds) seconds FROM study_sessions WHERE {cond} GROUP BY area_id)
 SELECT a.id,a.title,coalesce(ar.target_bp,0) target,coalesce(t.seconds,0) seconds FROM life_areas a LEFT JOIN allocation_rules ar ON ar.area_id=a.id AND ar.deleted_at_ms IS NULL LEFT JOIN totals t ON t.id=a.id WHERE (a.deleted_at_ms IS NULL AND ar.id IS NOT NULL) OR t.id IS NOT NULL UNION ALL SELECT '',NULL,0,seconds FROM totals WHERE id=''"),&args)?;
 let distribution=engines::metrics::distribution(areas,self.settings["sample_minutes"].as_i64().unwrap_or(120).clamp(0,100000),daily.len()as i64,self.settings["sample_days"].as_i64().unwrap_or(3));
 let plans=self.query("SELECT local_date day,mode,revision_no,json_extract(proposal_json,'$.total') minutes,
 EXISTS(SELECT 1 FROM interruptions i WHERE i.deleted_at_ms IS NULL AND i.start_date<=d.local_date AND (i.end_date IS NULL OR i.end_date>=d.local_date) AND (i.status='pause' OR excluded_from_consistency=1)) paused
 FROM daily_plans d WHERE local_date BETWEEN ? AND ? ORDER BY day,revision_no",&range)?;
 let mut series=vec![];let(mut count,mut met,mut missed,mut actual,mut baseline,mut adjusted)=(0,0,0,0,0,0);
 for i in 0..=(end-start).num_days(){
 let d=start+Duration::days(i);let day=json!(d);
 let mut matches=plans.iter().filter(|v|v["day"]==day);
 let first=matches.next();let last=matches.next_back().or(first);
 let logged=daily.iter().find(|v|v["day"]==day);
 actual+=logged.map(|x|n(&x["seconds"])).unwrap_or(0);baseline+=first.map(|x|n(&x["minutes"])).unwrap_or(0);adjusted+=last.map(|x|n(&x["minutes"])).unwrap_or(0);
 if d<self.today&&last.is_some_and(|x|x["mode"]!="rest"&&x["paused"]==0&&n(&x["minutes"])>0){count+=1;if logged.is_some(){met+=1;missed=0}else{missed+=1}}
 series.push(json!({"day":day,"seconds":logged.map(|x|&x["seconds"]),"outputs":logged.map(|x|&x["outputs"]),"base":first.map(|x|&x["minutes"]),"adjusted":last.map(|x|&x["minutes"]),"cumulative":[baseline,adjusted,actual as f64/60.]}));}
 let completion=self.one("WITH committed AS (SELECT DISTINCT i.task_id FROM daily_plan_items i JOIN daily_plans d ON d.id=i.daily_plan_id WHERE d.local_date BETWEEN ?1 AND ?2 AND d.revision_no=(SELECT max(revision_no) FROM daily_plans WHERE local_date=d.local_date))
 SELECT count(*) due, sum(status='done') done,sum(status='cancelled') cancelled FROM tasks WHERE id IN committed AND due_date<=min(?2,?3) AND deleted_at_ms IS NULL",&[range[0].clone(),range[1].clone(),json!(self.today)])?;
 let reviews=self.one("SELECT count(*) count FROM review_logs WHERE local_date BETWEEN ? AND ?",&range)?;
 let exceptions=self.query("SELECT start_date,end_date,status,capacity_override FROM interruptions WHERE deleted_at_ms IS NULL AND start_date<=?2 AND coalesce(end_date,?2)>=?1",&range)?;
 let deadlines=self.query("SELECT title,due_date FROM tasks WHERE due_date BETWEEN ? AND ? AND status NOT IN ('done','cancelled') AND deleted_at_ms IS NULL ORDER BY due_date LIMIT 50",&range)?;
 Ok(json!({"from":start,"to":end,"generated_at_ms":self.now,"version":self.series()?["active_version_id"],"series":series,"distribution":distribution,"outputs":daily.iter().map(|x|n(&x["outputs"])).sum::<i64>(),"consistency":{"met":met,"planned":count,"unknown":count-met},"completion":completion,"review_count":reviews["count"],"missed":missed,"recover":missed>=self.settings["recovery_days"].as_i64().unwrap_or(3).max(1),"exceptions":exceptions,"deadlines":deadlines}))}
 pub(crate) fn review_report(&self,p:&V)->R<V>{
 let r=self.report(p)?;check(matches!(s(&p["kind"]),"daily"|"weekly"|"monthly"|"quarterly"|"annual"),"PERIOD")?;
 self.put("periodic_reviews",&V::Null,json!({"kind":p["kind"],"range_start":r["from"],"range_end":r["to"],"plan_version_id":r["version"],"snapshot_json":r.to_string(),"notes":p["notes"],"decisions":p["decisions"],"next_date":p["next_date"],"next_action":p["next_action"],"status":if p["skip"]==true{"skipped"}else{"confirmed"},"reviewed_at_ms":self.now}),"ReviewRecorded")}
 pub(crate) fn recover(&self,p:&V)->R<V>{
 let mut before=vec![];
 for change in list(&p["changes"]){let t=self.get("tasks",&change["id"])?;check(t["fixed"]!=1||change["action"]=="keep","FIXED")?;
 match s(&change["action"]){"keep"=>{},"split"=>{self.task_action("split",change)?;},"cancel"|"defer"=>{let patch=if change["action"]=="cancel"{json!({"status":"cancelled","reason":change["reason"]})}else{json!({"snoozed_until":change["date"]})};self.save(&json!({"table":"tasks","id":t["id"],"data":patch}))?;},_=>return Err(err("ACTION"))}before.push(t);}
 let day=self.accept(p)?;
 self.put("recovery_runs",&V::Null,json!({"input_snapshot_json":json!(before).to_string(),"proposal_json":p.to_string(),"accepted_at_ms":self.now,"outcome_json":json!({"day":day}).to_string()}),"RecoveryAccepted")}
}

