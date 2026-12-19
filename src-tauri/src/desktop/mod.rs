use axiom::{App, Request};
use serde_json::{Value, json};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
    mpsc::{self, SyncSender},
};
use tauri::{
    AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
use tauri_plugin_notification::NotificationExt;
use tauri_plugin_opener::OpenerExt;
type Store = Arc<Mutex<App>>;
type ResultV = Result<Value, Value>;
struct Control {
    hide: AtomicBool,
    quit: AtomicBool,
    wake: SyncSender<()>,
    conflict: AtomicBool,
}
fn main_only(window: &WebviewWindow) -> Result<(), Value> {
    if window.label() == "main" {
        Ok(())
    } else {
        Err(json!({"code":"WINDOW"}))
    }
}
fn err() -> Value {
    json!({"code":"NATIVE"})
}
fn bring(app: &AppHandle, route: &str) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
        let _ = w.emit_to("main", "navigate", route);
    }
}
fn quit(app: &AppHandle) {
    let state = app.state::<Control>();
    if state.quit.swap(true, Ordering::SeqCst) {
        return;
    }
    let active = app
        .state::<Store>()
        .lock()
        .map(|x| x.is_active().unwrap_or(true))
        .unwrap_or(true);
    if active {
        let a = app.clone();
        app.dialog()
            .message(
                "جلسه فعال است. خروج و توقف اعلان‌ها؟\nA session is active. Quit and stop reminders?",
            )
            .buttons(MessageDialogButtons::OkCancel)
            .show(move |ok| {
                if ok {
                    a.exit(0)
                } else {
                    a.state::<Control>().quit.store(false, Ordering::SeqCst)
                }
            })
    } else {
        app.exit(0)
    }
}
fn configure(app: &AppHandle, p: &Value) {
    let control = app.state::<Control>();
    control.hide.store(p["tray"] == 1, Ordering::SeqCst);
    let keys = app.global_shortcut();
    let _ = keys.unregister_all();
    control.conflict.store(false, Ordering::SeqCst);
    if p["hotkeys"] == 1 {
        for (key, fallback, action) in [
            ("quick_key", "Ctrl+Alt+A", "capture"),
            ("focus_key", "Ctrl+Alt+F", "focus"),
        ] {
            let chord = p[key].as_str().unwrap_or(fallback);
            if keys
                .on_shortcut(chord, move |app, _, event| {
                    if event.state == ShortcutState::Pressed {
                        bring(app, action)
                    }
                })
                .is_err()
            {
                control.conflict.store(true, Ordering::SeqCst);
            }
        }
    }
    if p["widget"] == 1 {
        let w = app.get_webview_window("widget").or_else(|| {
            WebviewWindowBuilder::new(app, "widget", WebviewUrl::App("index.html#/widget".into()))
                .additional_browser_args(
                    "--disable-background-networking --disable-sync --no-first-run --host-resolver-rules=\"MAP * ~NOTFOUND, EXCLUDE localhost, EXCLUDE *.localhost, EXCLUDE 127.0.0.1\"",
                )
                .title("AXIOM · Focus")
                .inner_size(346., 286.)
                .min_inner_size(280., 200.)
                .resizable(true)
                .build()
                .ok()
        });
        if let Some(w) = w {
            let _ = w.set_always_on_top(p["on_top"] == 1);
            let _ = w.show();
            if w.current_monitor().ok().flatten().is_none() {
                let _ = w.center();
            }
        }
    } else if let Some(w) = app.get_webview_window("widget")
        && w.destroy().is_err()
    {
        let _ = app.emit_to("main", "fault", "WIDGET");
    }
}
#[tauri::command]
async fn dispatch(
    window: WebviewWindow,
    state: tauri::State<'_, Store>,
    request: Request,
) -> ResultV {
    main_only(&window)?;
    let store = state.inner().clone();
    // Progress and cancellation cannot wait behind the transaction they control.
    if matches!(request.op.as_str(), "backup_status" | "cancel_backup") {
        let job = window.state::<axiom::BackupControl>();
        if request.op == "backup_status" {
            return job.status().map_err(|e| json!(e));
        }
        job.cancel(request.payload["id"].as_str().unwrap_or_default())
            .map_err(|e| json!(e))?;
        return Ok(json!(true));
    }
    let write = request.expected_revision.is_some();
    let refresh = matches!(
        request.op.as_str(),
        "settings" | "reset_settings" | "workspace" | "replace"
    );
    let (result, settings) = tauri::async_runtime::spawn_blocking(move || {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        let mut app = loop {
            match store.try_lock() {
                Ok(app) => break app,
                Err(std::sync::TryLockError::WouldBlock)
                    if std::time::Instant::now() < deadline =>
                {
                    std::thread::sleep(std::time::Duration::from_millis(20))
                }
                _ => return Err(json!({"code":"BUSY"})),
            }
        };
        let value = app.run(request).map_err(|e| json!(e))?;
        let prefs = if refresh {
            Some(app.run(query("state", json!({}))).map_err(|e| json!(e))?["settings"].clone())
        } else {
            None
        };
        Ok((value, prefs))
    })
    .await
    .map_err(|_| err())??;
    if let Some(p) = settings {
        configure(window.app_handle(), &p)
    }
    if write {
        let _ = window.emit_to("widget", "dirty", ());
        let _ = window.state::<Control>().wake.try_send(());
    }
    Ok(result)
}
#[tauri::command]
async fn companion(window: WebviewWindow, action: String) -> ResultV {
    if window.label() != "widget" {
        return Err(err());
    }
    if matches!(action.as_str(), "capture" | "focus" | "dashboard") {
        bring(window.app_handle(), &action);
        return Ok(Value::Null);
    }
    let store = window.state::<Store>().inner().clone();
    tauri::async_runtime::spawn_blocking(move||{let mut db=store.lock().map_err(|_|err())?;
 let d=db.run(query("state",json!({"route":"dashboard"}))).map_err(|_|err())?;
 Ok(json!({"mission":d["dashboard"]["mission"]["title"],"action":d["dashboard"]["tasks"][0]["title"],"seconds":d["focus"]["confirmed_seconds"],"running":d["focus"]["state"]=="running","locale":d["settings"]["locale"]}))}).await.map_err(|_|err())?
}
fn query(op: &str, payload: Value) -> Request {
    Request {
        op: op.into(),
        request_id: uuid::Uuid::new_v4(),
        expected_revision: None,
        payload,
    }
}
#[tauri::command]
async fn native(window: WebviewWindow, action: String) -> ResultV {
    main_only(&window)?;
    let app = window.app_handle();
    let autostart = app.autolaunch();
    match action.as_str() {
        "ready" | "ready_dashboard" | "ready_knowledge" | "ready_analytics" => {
            let title = match action.as_str() {
                "ready_dashboard" => "AXIOM | Dashboard",
                "ready_knowledge" => "AXIOM | Knowledge",
                "ready_analytics" => "AXIOM | Analytics",
                _ => "AXIOM",
            };
            window.set_title(title).map_err(|_| err())?;
            return Ok(Value::Null);
        }
        "enable" => autostart.enable().map_err(|_| err())?,
        "disable" => autostart.disable().map_err(|_| err())?,
        "quit" => quit(app),
        "status" => {}
        _ => return Err(err()),
    }
    Ok(
        json!({"autostart":autostart.is_enabled().map_err(|_|err())?,"conflict":app.state::<Control>().conflict.load(Ordering::SeqCst)}),
    )
}
#[tauri::command]
async fn resource(
    window: WebviewWindow,
    id: String,
    action: String,
    revision: i64,
    owner: Option<String>,
) -> ResultV {
    main_only(&window)?;
    let store = window.state::<Store>().inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        if matches!(
            action.as_str(),
            "copy" | "link" | "relink" | "repair" | "folder" | "refolder"
        ) {
            let chosen = if matches!(action.as_str(), "folder" | "refolder") {
                window.dialog().file().blocking_pick_folder()
            } else {
                window
                    .dialog()
                    .file()
                    .add_filter(
                        "Document / media",
                        &["pdf", "txt", "png", "jpg", "jpeg", "mp3", "mp4", "wav"],
                    )
                    .blocking_pick_file()
            };
            let Some(file) = chosen else {
                return Ok(Value::Null);
            };
            let path = file.into_path().map_err(|_| err())?;
            let mut app = store.lock().map_err(|_| err())?;
            return if action == "repair" {
                app.repair_copy(&id, &path, revision)
            } else if action == "relink" || action == "refolder" {
                app.relink(&id, &path, revision)
            } else {
                app.attach_to(
                    owner.as_deref().unwrap_or("resources"),
                    &id,
                    &path,
                    action == "copy",
                    revision,
                )
            }
            .map_err(|e| json!(e));
        }
        let dest = store
            .lock()
            .map_err(|_| err())?
            .resource_target(&id, action == "file")
            .map_err(|e| json!(e))?;
        match action.as_str() {
            "url" => window.opener().open_url(dest, None::<String>),
            "file" => window.opener().open_path(dest, None::<String>),
            _ => return Err(err()),
        }
        .map_err(|_| err())?;
        Ok(Value::Null)
    })
    .await
    .map_err(|_| err())?
}
#[tauri::command]
async fn archive_file(window: WebviewWindow, action: String, name: String) -> ResultV {
    main_only(&window)?;
    let store = window.state::<Store>().inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        if matches!(action.as_str(), "mirror" | "unmirror" | "destination") {
            let directory = if action == "mirror" {
                let Some(f) = window.dialog().file().blocking_pick_folder() else {
                    return Ok(Value::Null);
                };
                Some(f.into_path().map_err(|_| err())?)
            } else {
                None
            };
            let app = store.lock().map_err(|_| err())?;
            if action != "destination" {
                app.set_mirror(directory.as_deref()).map_err(|e| json!(e))?;
            }
            return app.destination().map_err(|e| json!(e));
        }
        let dialog = window.dialog().file().add_filter("AXIOM ZIP", &["zip"]);
        if action == "import" {
            if let Some(f) = dialog.blocking_pick_file() {
                return store
                    .lock()
                    .map_err(|_| err())?
                    .import_archive(&f.into_path().map_err(|_| err())?)
                    .map_err(|e| json!(e));
            }
        } else if action == "export"
            && let Some(f) = dialog.set_file_name("AXIOM.zip").blocking_save_file()
        {
            store
                .lock()
                .map_err(|_| err())?
                .export_archive(&name, &f.into_path().map_err(|_| err())?)
                .map_err(|e| json!(e))?;
        }
        Ok(Value::Null)
    })
    .await
    .map_err(|_| err())?
}
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            bring(app, "open")
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(
            tauri_plugin_opener::Builder::new()
                .open_js_links_on_click(false)
                .build(),
        )
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_autostart::Builder::new().build())
        .setup(|app| {
            let mut db = App::open(app.path().app_local_data_dir()?, false)
                .map_err(|e| std::io::Error::other(e.code))?;
            let settings = db
                .run(query("state", json!({})))
                .map_err(|e| std::io::Error::other(e.code))?["settings"]
                .clone();
            app.manage(db.backup_control());
            let store = Arc::new(Mutex::new(db));
            app.manage(store.clone());
            let (wake, rx) = mpsc::sync_channel(1);
            app.manage(Control {
                hide: AtomicBool::new(false),
                quit: AtomicBool::new(false),
                wake,
                conflict: AtomicBool::new(false),
            });
            let item =
                |id: &str, label: &str| MenuItem::with_id(app, id, label, true, None::<&str>);
            let open = item("open", "باز کردن · Open")?;
            let focus = item("start", "شروع / ادامه · Start / Resume")?;
            let add = item("capture", "ثبت سریع · Capture")?;
            let exit = item("quit", "خروج · Quit")?;
            let menu = Menu::with_items(app, &[&open, &focus, &add, &exit])?;
            TrayIconBuilder::new()
                .icon(app.default_window_icon().ok_or("icon")?.clone())
                .tooltip("AXIOM")
                .menu(&menu)
                .on_menu_event(|app, e| match e.id.as_ref() {
                    "quit" => quit(app),
                    other => bring(app, other),
                })
                .build(app)?;
            configure(app.handle(), &settings);
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                loop {
                    let result = store.lock().ok().and_then(|mut db| db.background().ok());
                    let wait = if let Some(r) = result {
                        if r["dirty"] == true {
                            let _ = handle.emit("dirty", ());
                        }
                        if r["digest"].as_array().is_some_and(|v| !v.is_empty())
                            && handle
                                .notification()
                                .builder()
                                .title("AXIOM")
                                .body("یادآوری جدید · New reminder")
                                .show()
                                .is_err()
                        {
                            let _ = handle.emit_to("main", "fault", "NOTIFICATION");
                        }
                        r["wake"].as_u64().unwrap_or(60)
                    } else {
                        let _ = handle.emit_to("main", "fault", "SCHEDULER");
                        60
                    };
                    if let Err(mpsc::RecvTimeoutError::Disconnected) =
                        rx.recv_timeout(std::time::Duration::from_secs(wait))
                    {
                        break;
                    }
                }
            });
            Ok(())
        })
        .on_window_event(|w, e| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = e {
                let state = w.state::<Control>();
                if !state.quit.load(Ordering::SeqCst) {
                    api.prevent_close();
                    if w.label() == "widget" || state.hide.load(Ordering::SeqCst) {
                        let _ = w.hide();
                    } else {
                        quit(w.app_handle())
                    }
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            dispatch,
            companion,
            native,
            resource,
            archive_file
        ])
        .run(tauri::generate_context!())
        .expect("AXIOM startup failed")
}
