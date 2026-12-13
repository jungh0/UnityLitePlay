//! Only GitHub's release index can supply a target. WebView requests carry no URLs.
use reqwest::blocking::Client;
use semver::Version;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{Cursor, Read, Write},
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, Instant},
};
use zip::ZipArchive;

const REPO: &str = "https://github.com/jungh0/UnityLitePlay";
const INDEX: &str = "https://api.github.com/repos/jungh0/UnityLitePlay/releases?per_page=100";
pub const GIT: &str = "https://github.com/jungh0/UnityLitePlay.git?path=/unity-package#v";
const LIMIT: u64 = 64 * 1024 * 1024;

#[derive(Clone, Debug)]
pub struct Release {
    pub version: Version,
    url: String,
    hash: String,
    size: u64,
}

#[derive(Default)]
pub struct Updates {
    pub latest: Option<Release>,
    pub busy: &'static str,
    pub error: String,
    pub checked: Option<Instant>,
}

pub fn newer(target: &Version, current: &str) -> bool {
    Version::parse(current).is_ok_and(|v| target > &v)
}

// 0.1.0 predates the update command. Only migrate its exact, direct Git pin.
fn legacy_manifest(path: &Path) -> Option<String> {
    let text = fs::read_to_string(path).ok()?;
    let data: Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()?;
    let old = format!("{GIT}0.1.0");
    (data["dependencies"]["local.liteplay"] == old && text.matches(&old).count() == 1)
        .then_some(text)
}
pub fn legacy(path: &str) -> bool {
    let root = Path::new(path);
    root.is_absolute()
        && !root.join("Packages/local.liteplay").exists()
        && legacy_manifest(&root.join("Packages/manifest.json")).is_some()
}
pub fn migrate(path: &str, pid: u32, target: &str) -> Result<(), String> {
    let key = crate::discovery::key;
    if !legacy(path)
        || !crate::discovery::editors(&[])
            .iter()
            .any(|e| e.pid == pid && key(&e.path) == key(path))
    {
        return Err("Unity 프로젝트 경로를 확인할 수 없습니다. Git URL로 설치하세요.".into());
    }
    replace_pin(&Path::new(path).join("Packages/manifest.json"), target)
        .map_err(|e| format!("Git 설치 변경 실패 · {e}"))
}
fn replace_pin(path: &Path, target: &str) -> std::io::Result<()> {
    let meta = fs::symlink_metadata(path)?;
    if !meta.is_file() || meta.permissions().readonly() || path.parent().unwrap().is_symlink() {
        return Err(std::io::Error::other("읽기 전용 또는 링크된 패키지 경로"));
    }
    let original =
        legacy_manifest(path).ok_or_else(|| std::io::Error::other("기존 설치가 변경되었습니다"))?;
    let next = original.replace(&format!("{GIT}0.1.0"), &format!("{GIT}{target}"));
    let mut file = tempfile::NamedTempFile::new_in(path.parent().unwrap())?;
    file.write_all(next.as_bytes())?;
    file.as_file().set_permissions(meta.permissions())?;
    file.as_file().sync_all()?;
    if fs::read_to_string(path)? != original {
        return Err(std::io::Error::other("manifest.json 변경 감지"));
    }
    file.persist(path)?;
    Ok(())
}

impl Updates {
    pub fn matches(&self, message: &Value) -> bool {
        self.latest.as_ref().is_some_and(|r| {
            message["version"] == r.version.to_string()
                && newer(&r.version, env!("CARGO_PKG_VERSION"))
        })
    }
    pub fn snapshot(&self) -> Value {
        let version = env!("CARGO_PKG_VERSION");
        json!({"version": version, "latest":self.latest.as_ref().map(|r|r.version.to_string()),
            "available":self.latest.as_ref().is_some_and(|r|newer(&r.version, version)),
            "installed":installed().is_ok(),"busy":self.busy, "error":self.error})
    }
}

fn platform() -> &'static str {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => "win-x64",
        ("macos", "aarch64") => "macos-arm64",
        ("macos", "x86_64") => "macos-x64",
        _ => "unsupported",
    }
}

fn select(data: &Value, platform: &str) -> Option<Release> {
    data.as_array()?
        .iter()
        .filter_map(|r| {
            if r["draft"] != false {
                return None;
            }
            let tag = r["tag_name"].as_str()?;
            let version = Version::parse(tag.strip_prefix('v')?).ok()?;
            if !version.pre.is_empty()
                || !version.build.is_empty()
                || (r["prerelease"] != false && version.major != 0)
            {
                return None;
            }
            let name = format!("LitePlay-{version}-{platform}.zip");
            let url = format!("{REPO}/releases/download/{tag}/{name}");
            let asset = r["assets"].as_array()?.iter().find(|a| {
                a["name"] == name && a["browser_download_url"] == url && a["state"] == "uploaded"
            })?;
            let size = asset["size"].as_u64()?;
            let hash = asset["digest"].as_str()?.strip_prefix("sha256:")?;
            if !(1..=LIMIT).contains(&size)
                || hash.len() != 64
                || !hash.bytes().all(|b| b.is_ascii_hexdigit())
            {
                return None;
            }
            Some(Release {
                version,
                url,
                size,
                hash: hash.to_ascii_lowercase(),
            })
        })
        .max_by(|a, b| a.version.cmp(&b.version))
}

fn fetch(url: &str, limit: u64, timeout: u64) -> Result<Vec<u8>, String> {
    let response = Client::builder()
        .https_only(true)
        .user_agent("LitePlay updater")
        .connect_timeout(Duration::from_secs(8))
        .timeout(Duration::from_secs(timeout))
        .build()
        .and_then(|client| client.get(url).send())
        .and_then(|r| r.error_for_status())
        .map_err(|e| match e.status().map(|s| s.as_u16()) {
            Some(403 | 429) => "GitHub 요청 한도 초과 · 나중에 다시 확인하세요.",
            _ => "GitHub 연결 실패 · 네트워크를 확인하세요.",
        })?;
    let mut bytes = Vec::new();
    response
        .take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "다운로드가 중단되었습니다.")?;
    if bytes.len() as u64 > limit {
        return Err("허용된 다운로드 크기를 초과했습니다.".into());
    }
    Ok(bytes)
}

pub fn check() -> Result<Release, String> {
    let bytes = fetch(INDEX, 4 * 1024 * 1024, 20)?;
    let data = serde_json::from_slice(&bytes).map_err(|_| "GitHub 응답을 읽을 수 없습니다.")?;
    select(&data, platform()).ok_or("이 플랫폼의 검증 가능한 릴리스가 없습니다.".into())
}

fn installed() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    #[cfg(windows)]
    if exe.ends_with("app/LitePlay.exe") {
        return Ok(exe);
    }
    #[cfg(target_os = "macos")]
    if exe.ends_with("LitePlay.app/Contents/MacOS/LitePlay") {
        return Ok(exe.ancestors().nth(3).unwrap().to_owned());
    }
    Err("배포 ZIP에서 실행한 앱만 교체할 수 있습니다.".into())
}

fn verify(release: &Release, bytes: &[u8]) -> Result<(), String> {
    let hash = Sha256::digest(bytes)
        .iter()
        .fold(String::new(), |mut text, b| {
            use std::fmt::Write;
            write!(text, "{b:02x}").unwrap();
            text
        });
    if bytes.len() as u64 != release.size || hash != release.hash {
        return Err("업데이트 SHA-256 불일치 · 설치를 중단했습니다.".into());
    }
    Ok(())
}

// Read only fixed archive members into a fresh staging directory. Never extract arbitrary paths.
fn unpack(bytes: Vec<u8>, dir: &Path, mac: bool) -> std::io::Result<PathBuf> {
    let mut archive = ZipArchive::new(Cursor::new(bytes))?;
    let files: &[&str] = if mac {
        &[
            "LitePlay.app/Contents/MacOS/LitePlay",
            "LitePlay.app/Contents/Info.plist",
            "LitePlay.app/Contents/_CodeSignature/CodeResources",
        ]
    } else {
        &["LitePlay.exe"]
    };
    for name in files {
        let entry = archive.by_name(&format!("app/{name}"))?;
        let path = dir.join(name);
        fs::create_dir_all(path.parent().unwrap())?;
        let mut out = fs::File::create_new(&path)?;
        let size = std::io::copy(&mut entry.take(LIMIT + 1), &mut out)?;
        if size == 0 || size > LIMIT {
            return Err(std::io::Error::other("잘못된 앱 파일 크기"));
        }
        out.sync_all()?;
    }
    #[cfg(target_os = "macos")]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(dir.join(files[0]), fs::Permissions::from_mode(0o755))?;
    }
    Ok(dir.join(if mac { "LitePlay.app" } else { "LitePlay.exe" }))
}

// Release packaging embeds this pin. Reject a valid ZIP attached to the wrong tag.
fn verify_app(staged: &Path, version: &Version) -> Result<(), String> {
    let executable = if staged.is_dir() {
        staged.join("Contents/MacOS/LitePlay")
    } else {
        staged.to_owned()
    };
    let pin = format!("{GIT}{version}");
    let bytes = fs::read(executable).map_err(|e| e.to_string())?;
    if !bytes.windows(pin.len()).enumerate().any(|(i, part)| {
        part == pin.as_bytes() && !bytes.get(i + part.len()).is_some_and(u8::is_ascii_digit)
    }) {
        return Err("릴리스 태그와 앱 버전이 다릅니다.".into());
    }
    Ok(())
}

pub struct Staged {
    dir: tempfile::TempDir,
    staged: PathBuf,
    target: PathBuf,
}
pub fn prepare(release: &Release) -> Result<Staged, String> {
    let target = installed()?;
    let bytes = fetch(&release.url, release.size, 120)?;
    verify(release, &bytes)?;
    let dir = tempfile::Builder::new()
        .prefix(".liteplay-")
        .tempdir_in(target.parent().unwrap())
        .map_err(|_| "앱 폴더에 쓰기 권한이 없습니다.")?;
    let staged = unpack(bytes, dir.path(), cfg!(target_os = "macos"))
        .map_err(|e| format!("압축 해제 실패 · {e}"))?;
    verify_app(&staged, &release.version)?;
    Ok(Staged {
        dir,
        staged,
        target,
    })
}

impl Staged {
    pub fn apply(self, launch: impl FnOnce(&Path) -> std::io::Result<()>) -> Result<(), String> {
        let backup = self.dir.path().join("previous");
        fs::rename(&self.target, &backup).map_err(|e| format!("앱 교체 실패 · {e}"))?;
        let result = fs::rename(&self.staged, &self.target).and_then(|_| {
            launch(&self.target).inspect_err(|_| {
                let _ = fs::rename(&self.target, &self.staged);
            })
        });
        if let Err(error) = result {
            if fs::rename(&backup, &self.target).is_err() {
                let saved = self.dir.keep();
                return Err(format!("기존 앱 복구 필요 · {}", saved.display()));
            }
            return Err(format!("기존 앱을 복원했습니다 · {error}"));
        }
        // A running Windows executable remains locked until the old process exits.
        #[cfg(windows)]
        {
            let _ = self.dir.keep();
        }
        Ok(())
    }
}

pub fn launch(path: &Path) -> std::io::Result<()> {
    #[cfg(target_os = "macos")]
    let path = path.join("Contents/MacOS/LitePlay");
    let mut cmd = Command::new(path);
    cmd.arg("--after-update");
    if std::env::args_os().any(|s| s == "--no-discovery") {
        cmd.arg("--no-discovery");
    }
    cmd.spawn().map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    // Explicit network smoke test. Never launches or installs the downloaded executable.
    #[test]
    #[ignore = "requires access to the public LitePlay release"]
    fn public_release_download_and_digest() {
        let latest = check().unwrap();
        let bytes = fetch(&latest.url, latest.size, 120).unwrap();
        verify(&latest, &bytes).unwrap();
        let dir = tempfile::tempdir().unwrap();
        let staged = unpack(bytes, dir.path(), cfg!(target_os = "macos")).unwrap();
        verify_app(&staged, &latest.version).unwrap();
    }
    #[cfg(windows)]
    #[test]
    fn replace_running_windows_image_and_start_new_process() {
        // Use two disposable test executables. The first holds its image open until stdin closes.
        if std::env::var_os("LITEPLAY_TEST_HOLD").is_some() {
            let _ = std::io::stdin().read(&mut [0u8]);
            return;
        }
        let root = tempfile::tempdir().unwrap();
        let target = root.path().join("LitePlay.exe");
        let dir = tempfile::tempdir_in(root.path()).unwrap();
        let staged = dir.path().join("LitePlay.exe");
        let binary = std::env::current_exe().unwrap();
        fs::copy(&binary, &target).unwrap();
        fs::copy(&binary, &staged).unwrap();
        let mut old = Command::new(&target)
            .args([
                "--exact",
                "updates::tests::replace_running_windows_image_and_start_new_process",
            ])
            .env("LITEPLAY_TEST_HOLD", "1")
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let result = Staged {
            dir,
            staged,
            target,
        }
        .apply(|path| {
            let output = Command::new(path).arg("--list").output()?;
            assert!(output.status.success());
            Ok(())
        });
        assert!(old.try_wait().unwrap().is_none());
        drop(old.stdin.take());
        assert!(old.wait().unwrap().success());
        result.unwrap();
    }
    fn item(v: &str) -> Value {
        let name = format!("LitePlay-{v}-win-x64.zip");
        json!({"draft":false,"prerelease":true,"tag_name":format!("v{v}"),"assets":[{
            "name":name,"state":"uploaded","size":3,
            "digest":"sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
            "browser_download_url":format!("{REPO}/releases/download/v{v}/{name}")
        }]})
    }
    #[test]
    fn releases_use_numeric_versions_and_exact_official_assets() {
        let mut wrong = item("0.11.0");
        wrong["assets"][0]["browser_download_url"] = json!("https://example.org/file.zip");
        let mut draft = item("0.20.0");
        draft["draft"] = json!(true);
        let mut empty = item("0.12.0");
        empty["assets"][0]["digest"] = Value::Null;
        let index = json!([
            draft,
            wrong,
            empty,
            item("0.9.0"),
            item("0.10.0"),
            item("1.0.0"),
            item("0.99.0-rc.1")
        ]);
        assert!(select(&index, "macos-arm64").is_none());
        let release = select(&index, "win-x64").unwrap();
        assert_eq!(release.version.to_string(), "0.10.0");
        assert!(newer(&release.version, "0.9.0"));
        assert!(!newer(&release.version, "0.10.0"));
        assert!(!newer(&release.version, "1.0.0"));
        assert!(verify(&release, b"abc").is_ok());
        assert!(verify(&release, b"abd").is_err());
        assert!(verify(&release, b"ab").is_err());
    }
    #[test]
    fn only_the_official_legacy_pin_is_replaced() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("manifest.json");
        let before =
            format!(r#"{{"dependencies":{{"local.liteplay":"{GIT}0.1.0","other":"1.0.0"}}}}"#);
        fs::write(&path, &before).unwrap();
        replace_pin(&path, "0.2.0").unwrap();
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            before.replace("0.1.0", "0.2.0")
        );
        assert!(replace_pin(&path, "0.3.0").is_err());
        fs::write(&path, before.replace(GIT, "file:")).unwrap();
        assert!(replace_pin(&path, "0.2.0").is_err());
    }
    #[test]
    fn extraction_and_failed_launch_restore_original() {
        let root = tempfile::tempdir().unwrap();
        let target = root.path().join("LitePlay.exe");
        fs::write(&target, b"original").unwrap();
        for fail in [true, false] {
            let dir = tempfile::tempdir_in(root.path()).unwrap();
            let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
            for path in ["app/LitePlay.exe", "../unwanted"] {
                writer
                    .start_file(path, zip::write::SimpleFileOptions::default())
                    .unwrap();
                writer.write_all(b"replacement").unwrap();
            }
            let staged = unpack(writer.finish().unwrap().into_inner(), dir.path(), false).unwrap();
            assert!(!root.path().join("unwanted").exists());
            let result = Staged {
                dir,
                staged,
                target: target.clone(),
            }
            .apply(|path| {
                assert_eq!(fs::read(path)?, b"replacement");
                if fail {
                    Err(std::io::Error::other("simulated"))
                } else {
                    Ok(())
                }
            });
            assert_eq!(result.is_err(), fail);
            assert_eq!(
                fs::read(&target).unwrap(),
                if fail { "original" } else { "replacement" }.as_bytes()
            );
        }
    }
    #[test]
    fn queued_package_is_scoped_cancelable_and_confirmed_by_state() {
        use crate::lite_play::LitePlay;
        let mut app = LitePlay::default();
        app.updates.latest = select(&json!([item("0.2.0")]), "win-x64");
        let (tx, mut rx) = tokio::sync::mpsc::channel(8);
        app.connect("sample", 0, tx);
        app.ui(&json!({"type":"select","path":"sample"})).unwrap();
        let state = |status: &str, version: &str| json!({"type":"state","status":status,"packageVersion":version,"canUpdate":true});
        app.projects
            .get_mut("sample")
            .unwrap()
            .receive(&state("paused", "0.1.0"));
        let cmd = json!({"type":"updatePackage","path":"sample","version":"0.2.0"});
        assert!(app
            .ui(&json!({"type":"updatePackage","path":"other","version":"0.2.0"}))
            .is_err());
        app.ui(&cmd).unwrap();
        assert!(rx.try_recv().is_err());
        app.ui(&json!({"type":"cancelUpdate","path":"sample"}))
            .unwrap();
        assert!(!app.package_busy());
        app.ui(&cmd).unwrap();
        app.projects
            .get_mut("sample")
            .unwrap()
            .receive(&state("compiling", "0.1.0"));
        app.expire();
        assert!(rx.try_recv().is_err());
        app.projects
            .get_mut("sample")
            .unwrap()
            .receive(&state("ready", "0.1.0"));
        app.expire();
        assert_eq!(
            rx.try_recv().unwrap(),
            json!({"type":"updatePackage","version":"0.2.0"})
        );
        assert!(app.ui(&cmd).is_err());
        app.expire();
        assert!(rx.try_recv().is_err());
        app.projects
            .get_mut("sample")
            .unwrap()
            .receive(&state("ready", "0.2.0"));
        assert!(!app.package_busy());
        assert!(app.ui(&cmd).is_err());
    }
}
