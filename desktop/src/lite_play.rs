use crate::discovery::{key, Editor};
use crate::updates::{self, Updates};
use serde::Serialize;
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, VecDeque},
    sync::{Arc, Mutex},
    time::Instant,
};
use tokio::sync::mpsc::Sender;

#[cfg(windows)]
extern "C" {
    fn EditorVisibility(pid: u32, mode: i32) -> i32;
    fn RestoreEditors();
}
#[cfg(windows)]
pub fn restore_editors() {
    unsafe { RestoreEditors() }
}
fn editor_visibility(pid: u32, mode: i32) -> Result<bool, String> {
    #[cfg(windows)]
    match unsafe { EditorVisibility(pid, mode) } {
        0 => Ok(false),
        1 => Ok(true),
        -2 => Err("Unity 창을 제어할 수 없습니다. 실행 권한을 확인하세요.".into()),
        -3 => Err("Unity 대화상자를 먼저 닫아 주세요.".into()),
        _ => Err("Unity 메인 창을 식별할 수 없습니다.".into()),
    }
    #[cfg(not(windows))]
    {
        let _ = (pid, mode);
        Err("Unity 창 숨김은 Windows에서만 지원합니다.".into())
    }
}

pub type Shared = Arc<Mutex<LitePlay>>;
#[derive(Serialize)]
pub struct Project {
    pub path: String,
    #[serde(rename = "packageVersion")]
    package_version: String,
    #[serde(rename = "canUpdate")]
    can_update: bool,
    #[serde(rename = "updateMessage")]
    update_message: String,
    #[serde(rename = "updateTarget")]
    update_target: String,
    #[serde(skip)]
    legacy: Option<bool>,
    #[serde(serialize_with = "serialize_submitted")]
    submitted: Option<Instant>,
    status: String,
    #[serde(rename = "packageInstalled")]
    package_installed: Option<bool>,
    #[serde(skip)]
    detected: bool,
    #[serde(skip)]
    pid: u32,
    hidden: bool,
    scene: String,
    fps: u32,
    pub attached: bool,
    width: u32,
    height: u32,
    pub error: String,
    logs: VecDeque<String>,
    #[serde(skip)]
    pub texture: i64,
    #[serde(skip)]
    pub channel: Option<Sender<Value>>,
    #[serde(skip)]
    seen: Instant,
}

fn serialize_submitted<S: serde::Serializer>(
    value: &Option<Instant>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.serialize_bool(value.is_some())
}
impl Project {
    fn new(path: &str) -> Self {
        Self {
            path: path.into(),
            package_version: String::new(),
            can_update: false,
            update_message: String::new(),
            update_target: String::new(),
            legacy: None,
            submitted: None,
            status: "offline".into(),
            package_installed: None,
            detected: false,
            pid: 0,
            hidden: false,
            scene: String::new(),
            fps: 0,
            attached: false,
            width: 0,
            height: 0,
            error: String::new(),
            logs: VecDeque::new(),
            channel: None,
            texture: 0,
            seen: Instant::now(),
        }
    }
    fn log(&mut self, line: String) {
        if self.logs.len() >= 80 {
            self.logs.pop_front();
        }
        self.logs.push_back(line);
    }
    pub fn send(&mut self, action: &str, target: isize, width: u32) -> Result<(), String> {
        self.channel
            .as_ref()
            .ok_or("패키지 연결이 필요합니다.")?
            .try_send(json!({"type":action,"target":target,"width":width}))
            .map_err(|_| "명령 전송 큐를 확인하세요.".to_string())
    }
    pub fn disconnect(&mut self) {
        self.channel = None;
        self.legacy = None;
        self.can_update = false;
        self.package_version.clear();
        if !self.detected {
            self.hidden = false;
            self.pid = 0;
        }
        self.status = if self.detected { "cli" } else { "offline" }.into();
        self.attached = false;
        self.texture = 0;
    }
    pub fn receive(&mut self, m: &Value) {
        match m["type"].as_str() {
            Some("state") => {
                if let Some(version) = m["packageVersion"].as_str().filter(|s| !s.is_empty()) {
                    self.package_version = version.to_owned();
                    self.can_update = m["canUpdate"] == true;
                    self.legacy = Some(false);
                } else if self.legacy.is_none() {
                    let legacy = updates::legacy(&self.path);
                    self.legacy = Some(legacy);
                    self.can_update = legacy;
                    if legacy {
                        self.package_version = "0.1.0".into();
                    }
                }
                if !self.update_target.is_empty() && self.package_version == self.update_target {
                    self.finish_update("패키지 업데이트 완료".into());
                }
                self.seen = Instant::now();
                self.status = m["status"].as_str().unwrap_or("waiting").into();
                self.scene = m["scene"].as_str().unwrap_or_default().into();
                self.fps = m["fps"].as_u64().unwrap_or(0) as u32;
                self.width = m["width"].as_u64().unwrap_or(0) as u32;
                self.height = m["height"].as_u64().unwrap_or(0) as u32;
                self.attached = m["attached"] == true;
                self.texture = if self.attached {
                    m["texture"].as_i64().unwrap_or(0)
                } else {
                    0
                };
            }
            Some("updateError") => {
                self.finish_update(m["message"].as_str().unwrap_or("패키지 설치 실패").into())
            }
            Some("log" | "error") => {
                let msg = m["message"].as_str().unwrap_or_default();
                let level = if m["type"] == "error" {
                    self.error = msg.into();
                    "Error"
                } else {
                    m["level"].as_str().unwrap_or("Log")
                };
                self.log(format!("{level} · {msg}"));
            }
            _ => {}
        }
    }
    fn finish_update(&mut self, message: String) {
        self.update_target.clear();
        self.submitted = None;
        self.update_message = message;
    }
    fn tick_update(&mut self) {
        if self.update_target.is_empty() {
            return;
        }
        if let Some(time) = self.submitted {
            if time.elapsed().as_secs() > 180 {
                self.finish_update("설치 확인 지연 · Unity Package Manager에서 확인하세요.".into())
            }
            return;
        }
        if self.seen.elapsed().as_secs() > 60 {
            self.finish_update("연결 지연으로 업데이트 대기를 취소했습니다.".into());
            return;
        }
        if self.channel.is_none() || self.status != "ready" || self.seen.elapsed().as_secs() > 2 {
            return;
        }
        if !self.can_update
            || !semver::Version::parse(&self.update_target)
                .is_ok_and(|v| updates::newer(&v, &self.package_version))
        {
            self.finish_update("설치 정보가 변경되어 취소했습니다.".into());
            return;
        }
        let result = if self.legacy == Some(true) {
            updates::migrate(&self.path, self.pid, &self.update_target).map(|_| {
                let _ = self.send("refresh", 0, 0);
            })
        } else {
            self.channel
                .as_ref()
                .unwrap()
                .try_send(json!({"type":"updatePackage","version":self.update_target}))
                .map_err(|_| "패키지 전송 실패".to_string())
        };
        match result {
            Ok(()) => {
                self.submitted = Some(Instant::now());
                self.update_message = "설치 중 · Unity 재연결 대기".into();
            }
            Err(e) => self.finish_update(e),
        }
    }
}

#[derive(Default)]
pub struct LitePlay {
    pub updates: Updates,
    pub projects: BTreeMap<String, Project>,
    pub selected: String,
    pub target: isize,
    requested: bool,
    width: u32,
    pub scanning: bool,
    pub closing: bool,
    pub package: String,
    sample: Option<String>,
    sample_request: u64,
    pub raise_window: bool,
}

const ACTIONS: [&str; 8] = [
    "play", "stop", "restart", "pause", "resume", "step", "refresh", "shot",
];
impl LitePlay {
    pub fn new(target: isize, package: String) -> Self {
        let sample = Self::sample_path(&package);
        Self {
            target,
            sample,
            sample_request: u64::from(std::env::args().any(|a| a == "--play-sample")),
            package,
            width: 1920,
            ..Self::default()
        }
    }
    fn sample_path(package: &str) -> Option<String> {
        let dir = std::path::Path::new(package)
            .parent()?
            .parent()?
            .join("sample");
        dir.join("Assets/InputLab.cs")
            .is_file()
            .then(|| dir.to_string_lossy().into_owned())
    }
    pub fn connect(&mut self, path: &str, pid: u32, tx: Sender<Value>) {
        let key = key(path);
        let p = self
            .projects
            .entry(key.clone())
            .or_insert_with(|| Project::new(path));
        p.disconnect();
        p.channel = Some(tx);
        p.pid = pid;
        p.hidden = editor_visibility(pid, -1).unwrap_or(false);
        p.package_installed = Some(true);
        p.status = "waiting".into();
        p.seen = Instant::now();
        if self.selected == key && self.requested {
            let _ = p.send("attach", self.target, self.width);
        }
    }
    pub fn scan(&mut self, items: &[Editor]) {
        for p in self.projects.values_mut() {
            p.detected = false;
            if p.channel.is_none() {
                p.status = "offline".into();
                p.hidden = false;
                p.pid = 0;
            }
        }
        for editor in items {
            let p = self
                .projects
                .entry(key(&editor.path))
                .or_insert_with(|| Project::new(&editor.path));
            p.detected = true;
            if p.channel.is_none() {
                p.pid = editor.pid;
                p.status = "cli".into();
                p.package_installed = editor.installed;
            }
            p.hidden = editor_visibility(p.pid, -1).unwrap_or(false);
        }
    }
    pub fn expire(&mut self) {
        for p in self.projects.values_mut() {
            if !self.closing {
                p.tick_update();
            }
            if p.channel.is_some() && p.seen.elapsed().as_secs() > 10 {
                p.status = "waiting".into();
            }
        }
    }
    pub fn package_busy(&self) -> bool {
        self.projects.values().any(|p| !p.update_target.is_empty())
    }
    pub fn snapshot(&self) -> Value {
        let git_url = option_env!("LITEPLAY_GIT_URL")
            .filter(|url| !url.is_empty())
            .unwrap_or(concat!(
                env!("CARGO_PKG_REPOSITORY"),
                ".git?path=/unity-package#v",
                env!("CARGO_PKG_VERSION")
            ));
        let sample = self.sample.as_ref().filter(|_| self.sample_request != 0);
        json!({"updates":self.updates.snapshot(),"list":self.projects.values().collect::<Vec<_>>(),"path":self.projects.get(&self.selected).map(|p|&p.path),
        "package":self.package,"sample":sample,"sampleRequest":self.sample_request,"gitPackage":git_url,"externalView":cfg!(target_os="macos")})
    }
    fn set_hidden(&mut self, id: &str, hidden: bool) -> Result<(), String> {
        if self.closing {
            return Err("LitePlay 종료 중입니다.".into());
        }
        let p = self
            .projects
            .get_mut(id)
            .ok_or("프로젝트를 찾지 못했습니다.")?;
        if p.status == "offline" || p.pid == 0 {
            return Err("실행 중인 Unity가 없습니다.".into());
        }
        p.hidden = editor_visibility(p.pid, i32::from(hidden))?;
        Ok(())
    }
    pub fn detach(&mut self) {
        self.requested = false;
        if let Some(p) = self.projects.get_mut(&self.selected) {
            let _ = p.send("detach", 0, 0);
        }
    }
    pub fn ui(&mut self, m: &Value) -> Result<(), String> {
        let action = m["type"].as_str().ok_or("명령이 없습니다.")?;
        if matches!(action, "updatePackage" | "cancelUpdate") {
            let p = self
                .projects
                .get_mut(&self.selected)
                .ok_or("프로젝트를 선택하세요.")?;
            if self.closing || m["path"] != p.path || p.submitted.is_some() {
                return Err("프로젝트 상태를 확인하세요.".into());
            }
            if action == "cancelUpdate" {
                p.finish_update("업데이트 대기 취소".into());
                return Ok(());
            }
            let target = &self
                .updates
                .latest
                .as_ref()
                .ok_or("릴리스를 먼저 확인하세요.")?
                .version;
            if m["version"] != target.to_string()
                || !self.updates.busy.is_empty()
                || !p.can_update
                || p.channel.is_none()
                || !updates::newer(target, &p.package_version)
            {
                return Err("공식 Git 패키지와 최신 버전을 확인하세요.".into());
            }
            p.update_target = target.to_string();
            p.update_message = "정지 및 컴파일 완료 대기".into();
            p.tick_update();
            return Ok(());
        }
        if matches!(action, "hide" | "show") {
            let id = key(m["path"].as_str().unwrap_or_default());
            if id != self.selected {
                return Err("선택한 프로젝트가 변경되었습니다.".into());
            }
            return self.set_hidden(&id, action == "hide");
        }
        if action == "select" {
            let key = key(m["path"].as_str().unwrap_or_default());
            if !self.projects.contains_key(&key) {
                return Err("프로젝트를 찾지 못했습니다.".into());
            }
            if self.selected != key {
                self.detach();
                self.selected = key;
            }
            self.width = if m["width"] == 1080 { 1080 } else { 1920 };
            self.requested |= m["explicitView"] == true;
        }
        let p = self
            .projects
            .get_mut(&self.selected)
            .ok_or("프로젝트를 선택하세요.")?;
        if action == "clear" {
            p.logs.clear();
            return Ok(());
        }
        if matches!(action, "play" | "restart") {
            self.requested = true;
        }
        if self.requested && matches!(action, "select" | "play" | "restart") {
            p.error.clear();
            p.send("attach", self.target, self.width)?;
        }
        if action == "select" {
            return Ok(());
        }
        if !ACTIONS.contains(&action) {
            return Err("지원하지 않는 명령입니다.".into());
        }
        if action == "stop" {
            self.requested = false;
        }
        p.send(action, 0, 0)
    }
    pub fn cli(&mut self, m: &Value) -> Value {
        let action = m["action"].as_str().unwrap_or_default();
        if matches!(action, "activate" | "sample") {
            if self.closing {
                return json!({"error":"LitePlay is closing. Please retry."});
            }
            if action == "sample" {
                let Some(path) = &self.sample else {
                    return json!({"error":"Run Debug.cmd from the sample checkout first."});
                };
                if m["project"].as_str().map(key) != Some(key(path)) {
                    return json!({"error":"The sample belongs to a different checkout."});
                }
                self.sample_request += 1;
            }
            self.raise_window = true;
            return json!({"sent":action});
        }
        if action == "list" {
            return Value::Array(self.projects.values().map(|p|json!({"path":p.path,"hidden":p.hidden,"status":p.status,"scene":p.scene,"fps":p.fps,"attached":p.attached,"width":p.width,"height":p.height})).collect());
        }
        let name = key(m["project"].as_str().unwrap_or_default());
        let keys: Vec<_> = self
            .projects
            .keys()
            .filter(|k| **k == name || k.rsplit(['/', '\\']).next() == Some(name.as_str()))
            .cloned()
            .collect();
        if keys.len() != 1 {
            return json!({"error":"프로젝트 경로를 확인하세요."});
        }
        let key = &keys[0];
        if matches!(action, "hide" | "show") {
            let hidden = action == "hide";
            return match self.set_hidden(key, hidden) {
                Ok(()) => json!({"path":self.projects[key].path,"hidden":hidden}),
                Err(e) => json!({"error":e}),
            };
        }
        if action == "logs" {
            return json!(self.projects[key].logs);
        }
        if !ACTIONS.contains(&action) {
            return json!({"error":"지원하지 않는 명령입니다."});
        }
        if action == "shot" && !self.projects[key].attached {
            return json!({"error":"게임 화면이 연결되지 않았습니다."});
        }
        if key == &self.selected && matches!(action, "play" | "stop" | "restart") {
            self.detach();
        }
        let p = self.projects.get_mut(key).unwrap();
        match p.send(action, 0, 0) {
            Ok(()) => json!({"sent":action,"path":p.path}),
            Err(e) => json!({"error":e}),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::sync::mpsc::channel;
    #[test]
    fn install_url_targets_the_versioned_package() {
        let state = LitePlay::default().snapshot();
        let url = state["gitPackage"].as_str().unwrap();
        assert!(url.starts_with("https://github.com/"));
        assert!(url.ends_with(concat!(
            ".git?path=/unity-package#v",
            env!("CARGO_PKG_VERSION")
        )));
    }

    #[test]
    fn launcher_only_arms_the_bundled_sample() {
        let mut app = LitePlay {
            sample: Some("D:/Repo/sample".into()),
            ..Default::default()
        };
        assert!(app.snapshot()["sample"].is_null());
        assert_eq!(app.cli(&json!({"action":"activate"}))["sent"], "activate");
        assert!(app.raise_window);
        assert!(
            app.cli(&json!({"action":"sample","project":"D:/Other/sample"}))["error"].is_string()
        );
        assert_eq!(app.sample_request, 0);
        let request = json!({"action":"sample","project":"D:/Repo/sample"});
        for sequence in 1..=2 {
            assert_eq!(app.cli(&request)["sent"], "sample");
            assert_eq!(app.snapshot()["sampleRequest"], sequence);
        }
    }
    #[test]
    fn visibility_never_changes_tabs_or_sends_play_commands() {
        let mut h = LitePlay::default();
        let (tx, mut rx) = channel(8);
        h.connect("/A/Game", 0, tx);
        h.ui(&json!({"type":"select","path":"/A/Game"})).unwrap();
        assert!(h.ui(&json!({"type":"hide","path":"/B/Game"})).is_err());
        assert!(h.cli(&json!({"action":"hide","project":"game"}))["error"].is_string());
        h.projects.get_mut("/a/game").unwrap().hidden = true;
        assert_eq!(h.snapshot()["list"][0]["hidden"], true);
        assert_eq!(h.snapshot()["list"][0]["path"], "/A/Game");
        assert_eq!(h.selected, "/a/game");
        assert!(rx.try_recv().is_err());
    }
    #[test]
    fn ui_reconnects_and_cli_detaches() {
        let mut h = LitePlay {
            target: 42,
            ..LitePlay::default()
        };
        let (tx, mut rx) = channel(8);
        h.connect("/A/Game", 0, tx);
        h.ui(&json!({"type":"select","path":"/A/Game","width":1080}))
            .unwrap();
        assert!(rx.try_recv().is_err());
        h.ui(&json!({"type":"play"})).unwrap();
        assert_eq!(
            rx.try_recv().unwrap(),
            json!({"type":"attach","target":42,"width":1080})
        );
        assert_eq!(rx.try_recv().unwrap()["type"], "play");
        let (tx, mut rx) = channel(8);
        h.connect("/A/Game", 0, tx);
        assert_eq!(rx.try_recv().unwrap()["type"], "attach");
        assert_eq!(
            h.cli(&json!({"action":"stop","project":"game"}))["sent"],
            "stop"
        );
        for t in ["detach", "stop"] {
            assert_eq!(rx.try_recv().unwrap()["type"], t);
        }
    }
    #[test]
    fn scan_keeps_live_sessions_and_tracks_unconnected_installs() {
        let mut h = LitePlay::default();
        let mut app = Editor {
            pid: 0,
            path: "D:/Games/One".into(),
            installed: Some(false),
        };
        h.scan(std::slice::from_ref(&app));
        assert_eq!(h.snapshot()["list"][0]["packageInstalled"], false);
        app.installed = Some(true);
        h.scan(std::slice::from_ref(&app));
        assert_eq!(h.snapshot()["list"][0]["packageInstalled"], true);
        let (tx, _rx) = channel(4);
        h.connect(r"D:\Games\One", 0, tx);
        h.scan(&[]);
        assert_eq!(h.projects.len(), 1);
        assert_eq!(h.snapshot()["list"][0]["status"], "waiting");
        h.projects.get_mut("d:/games/one").unwrap().disconnect();
        assert_eq!(h.snapshot()["list"][0]["status"], "offline");
    }
    #[test]
    fn duplicates_logs_and_capture() {
        let mut h = LitePlay::default();
        h.scan(&[
            Editor {
                pid: 0,
                path: "/A/Game".into(),
                installed: Some(true),
            },
            Editor {
                pid: 0,
                path: "/B/Game".into(),
                installed: Some(false),
            },
        ]);
        assert!(h.cli(&json!({"action":"play","project":"game"}))["error"].is_string());
        let (tx, mut rx) = channel(8);
        h.connect("/A/Game", 0, tx);
        let shot = json!({"action":"shot","project":"/A/Game"});
        assert!(h.cli(&shot)["error"].is_string());
        let p = h.projects.get_mut("/a/game").unwrap();
        for i in 0..100 {
            p.receive(&json!({"type":"log","message":i.to_string()}));
        }
        assert_eq!(p.logs.len(), 80);
        p.receive(&json!({"type":"state","attached":true,"texture":101}));
        assert_eq!(h.cli(&shot)["sent"], "shot");
        assert_eq!(rx.try_recv().unwrap()["type"], "shot");
        h.projects.get_mut("/a/game").unwrap().disconnect();
        assert_eq!(h.projects["/a/game"].texture, 0);
    }
}
