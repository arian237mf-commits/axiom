use axiom::{App,Request};
use tauri::{Emitter,Manager};
use serde_json::{Value,json};
use std::sync::{Arc,Mutex};
type Store=Arc<Mutex<App>>;
#[tauri::command]
async fn dispatch(window:tauri::WebviewWindow, state:tauri::State<'_,Store>, request:Request)->Result<Value,Value>{
 if window.label()!="main"{return Err(json!({"code":"WINDOW"}))}
 let store=state.inner().clone();
 let write=request.expected_revision.is_some();
 let result=tauri::async_runtime::spawn_blocking(move||store.lock().map_err(|_|json!({"code":"LOCK"}))?.run(request).map_err(|e|json!(e))).await.map_err(|_|json!({"code":"WORKER"}))??;
 if write{let _=window.emit("dirty",());}Ok(result)
}
pub fn run(){
 tauri::Builder::default().plugin(tauri_plugin_single_instance::init(|app,_,_|{if let Some(w)=app.get_webview_window("main"){let _=w.show();let _=w.unminimize();let _=w.set_focus();}}))
 .setup(|app|{let store=App::open(app.path().app_local_data_dir()?,false).map_err(|e|std::io::Error::other(e.code))?;app.manage(Arc::new(Mutex::new(store)));Ok(())})
 .invoke_handler(tauri::generate_handler![dispatch]).run(tauri::generate_context!()).expect("AXIOM startup failed")
}
