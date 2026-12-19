use super::*;
static DEFAULTS: LazyLock<V> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../src/contracts/preferences.json")).unwrap()
});
// Overlay older sparse documents without writing a new settings event on open.
pub(crate) fn upgrade(old: &V) -> R<V> {
    let mut doc = DEFAULTS.clone();
    for (k, v) in old.as_object().ok_or(err("SETTINGS"))? {
        if !v.is_null() {
            doc[k] = v.clone();
        }
    }
    Ok(doc)
}
pub(crate) fn validate(p: &V) -> R<()> {
    zone(&p["timezone"])?;
    super::learning::intervals(p)?;
    check(
        s(&p["confirmed_courses"]).split([',', '،']).count() <= 100,
        "SETTINGS",
    )?;
    check(
        p["calendar"].is_null() || matches!(s(&p["calendar"]), "gregory" | "persian"),
        "SETTINGS",
    )?;
    check(
        p["theme"].is_null() || matches!(s(&p["theme"]), "dark" | "light"),
        "SETTINGS",
    )?;
    for (k, min, max) in [
        ("daily_capacity", 0, 1440),
        ("weekly_capacity", 0, 10080),
        ("journal_mood", 0, 1),
        ("journal_energy", 0, 1),
        ("journal_search", 0, 1),
        ("review_limit", 1, 200),
        ("fresh_days", 1, 3650),
        ("exam_days", 1, 365),
        ("window_days", 1, 90),
        ("week_start", 0, 6),
        ("reserve_bp", 0, 10000),
        ("font_size", 13, 24),
        ("daily_limit", 0, 100),
        ("recovery_days", 1, 365),
        ("sample_days", 1, 365),
        ("sample_minutes", 0, 100000),
        ("delay_hours", 0, 720),
        ("break_minutes", 1, 60),
        ("idea_days", 0, 365),
        ("keep_days", 1, 365),
        ("keep_weeks", 1, 365),
        ("keep_months", 1, 365),
        ("drift_info", 1, 100),
        ("drift_review", 1, 100),
        ("project_cap", 1, 100),
        ("pomodoro", 1, 180),
    ] {
        if !p[k].is_null() {
            check(
                p[k].as_i64().is_some_and(|x| (min..=max).contains(&x)),
                "SETTINGS",
            )?;
        }
    }
    for k in ["morning", "quiet_start", "quiet_end"] {
        if !p[k].is_null() {
            time(&p[k])?;
        }
    }
    if !p["weights"].is_null() {
        let weights: [f64; 5] = serde_json::from_value(p["weights"].clone())?;
        check(
            weights.iter().all(|w| *w >= 0.) && (weights.iter().sum::<f64>() - 1.).abs() < 1e-6,
            "WEIGHTS",
        )?;
    }
    check(
        matches!(s(&p["locale"]), "fa" | "en") && p.to_string().len() < 32000,
        "SETTINGS",
    )?;

    for (k, v) in DEFAULTS.as_object().unwrap() {
        if v.is_string() {
            check(p[k].is_string(), "SETTINGS")?;
        }
        if v.is_number() {
            check(p[k].is_number(), "SETTINGS")?;
        }
    }
    for key in [
        "tray",
        "widget",
        "on_top",
        "hotkeys",
        "notifications",
        "auto_backup",
        "hide_priorities",
        "hide_areas",
        "hide_week",
        "hide_events",
        "reverse_widgets",
        "reduced_motion",
    ] {
        check(matches!(p[key].as_i64(), Some(0 | 1)), "SETTINGS")?;
    }
    for key in ["display_name", "disabled"] {
        check(p[key].is_null() || p[key].is_string(), "SETTINGS")?;
    }
    if p["hotkeys"] == 1 {
        let keys = ["quick_key", "focus_key"].map(|k| s(&p[k]).trim().to_ascii_lowercase());
        check(
            keys[0] != keys[1]
                && keys
                    .iter()
                    .all(|k| !k.is_empty() && k.len() <= 120 && !k.contains(['\n', '\r'])),
            "SETTINGS",
        )?;
    }
    Ok(())
}
impl Service<'_> {
    pub(super) fn preferences(&self, p: &V, reset: bool) -> R<V> {
        let next = if reset {
            if p["all"] == true {
                check(p["confirm"] == "DEFAULTS", "CONFIRM")?;
                DEFAULTS.clone()
            } else {
                let keys = list(&p["keys"]);
                check(!keys.is_empty(), "SETTINGS")?;
                let mut next = upgrade(&self.settings)?;
                for k in keys {
                    let key = s(k);
                    check(DEFAULTS.get(key).is_some(), "SETTINGS")?;
                    next[key] = DEFAULTS[key].clone();
                }
                next
            }
        } else {
            check(
                p["locale"].is_string() && p["timezone"].is_string(),
                "SETTINGS",
            )?;
            let prefs = upgrade(p)?;
            for (k, v) in p.as_object().ok_or(err("SETTINGS"))? {
                check(
                    DEFAULTS.get(k).is_some()
                        || k == "dismissed_drift"
                        || self.settings.get(k) == Some(v),
                    "SETTINGS",
                )?;
                if v.is_null() && DEFAULTS[k].is_number() {
                    return Err(err("SETTINGS"));
                }
            }
            prefs
        };
        validate(&next)?;
        let old = self.one("select id from settings where key='user'", &[])?;
        self.put(
            "settings",
            &old["id"],
            json!({"key":"user","value_json":next.to_string(),"schema_version":2}),
            if reset {
                "PreferencesReset"
            } else {
                "SettingsChanged"
            },
        )
    }
}
