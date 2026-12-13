#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod discovery;
mod ipc;
mod lite_play;
mod stage;
use lite_play::{LitePlay, Shared};
use serde_json::Value;
use stage::Stage;
use std::{
    io::Write,
    path::PathBuf,
    sync::{Arc, Mutex},
    time::Duration,
};
use tauri::Manager;

fn trace(message: &str) {
    if let Some(dir) = std::env::home_dir().map(|d| d.join(".LitePlay")) {
        let _ = std::fs::create_dir_all(&dir);
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(dir.join("LitePlay.log"))
        {
            let _ = writeln!(f, "{:?} {message}", std::time::SystemTime::now());
        }
    }
}

fn package_path() -> String {
    let dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(PathBuf::from))
        .unwrap_or_default();
    let relative = "unity-package/package.json";
    let file = dir
        .ancestors()
        .take(6)
        .map(|d| d.join(relative))
        .find(|p| p.is_file());
    file.map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn scan(lite_play: Shared) {
    if std::env::args_os().any(|arg| arg == "--no-discovery") {
        return;
    }
    {
        let mut state = lite_play.lock().unwrap();
        if state.scanning || state.closing {
            return;
        }
        state.scanning = true;
    }
    tauri::async_runtime::spawn(async move {
        let mut cmd =
            tokio::process::Command::new(if cfg!(windows) { "unity.exe" } else { "unity" });
        #[cfg(windows)]
        cmd.creation_flags(0x08000000);
        let result = tokio::time::timeout(
            Duration::from_secs(4),
            cmd.args(["status", "--json"]).kill_on_drop(true).output(),
        )
        .await;
        let data = result
            .ok()
            .and_then(Result::ok)
            .and_then(|out| serde_json::from_slice::<Value>(&out.stdout).ok());
        let editors = tokio::task::spawn_blocking(move || {
            let instances = data
                .as_ref()
                .and_then(|d| d["data"]["instances"].as_array());
            discovery::editors(instances.map(Vec::as_slice).unwrap_or_default())
        })
        .await;
        let mut state = lite_play.lock().unwrap();
        state.scanning = false;
        if let Ok(items) = editors {
            state.scan(&items);
        }
    });
}

#[tauri::command]
fn dispatch(
    window: tauri::WebviewWindow,
    message: Value,
    lite_play: tauri::State<'_, Shared>,
    stage: tauri::State<'_, Mutex<Stage>>,
) -> Result<Value, String> {
    match message["type"].as_str().unwrap_or_default() {
        "ready" | "snapshot" => {
            if message["type"] == "ready" {
                trace("UI ready");
            }
            let mut state = lite_play.lock().unwrap();
            let raise = std::mem::take(&mut state.raise_window);
            let snapshot = state.snapshot();
            drop(state);
            if raise {
                let _ = window.unminimize();
                let _ = window.show();
                let _ = window.set_focus();
            }
            return Ok(snapshot);
        }
        "copy" => {
            let text = message["text"].as_str().ok_or("복사할 내용이 없습니다.")?;
            arboard::Clipboard::new()
                .and_then(|mut c| c.set_text(text))
                .map_err(|e| e.to_string())?;
        }
        "scan" => scan(lite_play.inner().clone()),
        "rect" => {
            let (active, token) = {
                let state = lite_play.lock().unwrap();
                if state.closing {
                    return Ok(Value::Null);
                }
                let p = state.projects.get(&state.selected);
                (
                    p.is_some_and(|p| p.attached),
                    p.map(|p| p.texture).unwrap_or(0),
                )
            };
            let rect = if active && message["blocked"] != true {
                ["x", "y", "w", "h"]
                    .map(|s| message[s].as_i64().unwrap_or(0).clamp(0, 65535) as i32)
            } else {
                [0; 4]
            };
            let result = stage.lock().unwrap().update(rect, token);
            if let Err(e) = result {
                let mut state = lite_play.lock().unwrap();
                let key = state.selected.clone();
                if let Some(p) = state.projects.get_mut(&key) {
                    if p.error != e {
                        trace(&e);
                        p.error = e;
                    }
                }
            }
        }
        _ => lite_play.lock().unwrap().ui(&message)?,
    }
    Ok(Value::Null)
}

fn main() {
    let result = tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![dispatch])
        .setup(|app| {
            let window = app.get_webview_window("main").unwrap();
            let stage = Stage::new(&window)?;
            let shared = Arc::new(Mutex::new(LitePlay::new(stage.host, package_path())));
            tauri::async_runtime::block_on(ipc::start(shared.clone()))?;
            app.manage(Mutex::new(stage));
            app.manage(shared.clone());
            scan(shared.clone());
            tauri::async_runtime::spawn(async move {
                for tick in 1u64.. {
                    tokio::time::sleep(Duration::from_secs(1)).await;
                    shared.lock().unwrap().expire();
                    if tick % 10 == 0 {
                        scan(shared.clone());
                    }
                }
            });
            trace("LitePlay ready");
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                let Some(lite_play) = window.try_state::<Shared>() else {
                    return;
                };
                {
                    let mut state = lite_play.lock().unwrap();
                    if state.closing {
                        api.prevent_close();
                        return;
                    }
                    state.closing = true;
                    #[cfg(windows)]
                    lite_play::restore_editors();
                    state.detach();
                }
                api.prevent_close();
                let _ = window
                    .state::<Mutex<Stage>>()
                    .lock()
                    .unwrap()
                    .update([0; 4], 0);
                let win = window.clone();
                tauri::async_runtime::spawn(async move {
                    tokio::time::sleep(Duration::from_millis(100)).await;
                    for _ in 0..30 {
                        if !win.state::<Mutex<Stage>>().lock().unwrap().occupied() {
                            break;
                        }
                        tokio::time::sleep(Duration::from_millis(50)).await;
                    }
                    let _ = win.destroy();
                });
            }
        })
        .run(tauri::generate_context!());
    if let Err(e) = result {
        trace(&e.to_string());
        eprintln!("{e}");
        std::process::exit(1);
    }
}
