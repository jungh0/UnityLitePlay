use serde_json::Value;
use std::{collections::BTreeMap, ffi::OsString, fs, path::Path};
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

pub struct Editor {
    pub pid: u32,
    pub path: String,
    pub installed: Option<bool>,
}

pub fn key(path: &str) -> String {
    path.trim_end_matches(['/', '\\'])
        .replace('\\', "/")
        .to_lowercase()
}

fn project_path(args: &[OsString]) -> Option<String> {
    args.windows(2)
        .find(|pair| pair[0].eq_ignore_ascii_case("-projectPath"))
        .and_then(|pair| pair[1].to_str())
        .filter(|path| Path::new(path).is_absolute())
        .map(str::to_owned)
}

fn json_file(path: &Path) -> Option<Value> {
    let text = fs::read_to_string(path).ok()?;
    serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()
}

fn package_installed(project: &Path) -> Option<bool> {
    let packages = project.join("Packages");
    let id = "local.liteplay";
    if json_file(&packages.join(id).join("package.json")).is_some_and(|p| p["name"] == id) {
        return Some(true);
    }
    let manifest = json_file(&packages.join("manifest.json"));
    let locked = json_file(&packages.join("packages-lock.json"));
    let declared = manifest
        .as_ref()
        .and_then(|m| m["dependencies"].as_object())
        .map(|deps| deps.contains_key(id));
    if let Some(dep) = locked.as_ref().and_then(|m| m["dependencies"].get(id)) {
        // Ignore a stale direct lock entry after the dependency has been removed.
        if declared != Some(false) || dep["depth"].as_u64().unwrap_or(0) > 0 {
            return Some(true);
        }
    }
    declared
}

// Only request launch arguments for editor processes. The CLI can fill in missing paths.
pub fn editors(cli: &[Value]) -> Vec<Editor> {
    let mut system = System::new();
    system.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing());
    let pids: Vec<_> = system
        .processes()
        .iter()
        .filter_map(|(pid, p)| {
            let name = p.name();
            (name.eq_ignore_ascii_case("Unity.exe") || name.eq_ignore_ascii_case("Unity"))
                .then_some(*pid)
        })
        .collect();
    let mut paths = BTreeMap::new();
    system.refresh_processes_specifics(
        ProcessesToUpdate::Some(&pids),
        true,
        ProcessRefreshKind::nothing().with_cmd(UpdateKind::Always),
    );
    for pid in &pids {
        if let Some(path) = system.process(*pid).and_then(|p| project_path(p.cmd())) {
            paths.insert(pid.as_u32(), path);
        }
    }
    for entry in cli {
        if let (Some(pid), Some(path)) = (entry["pid"].as_u64(), entry["projectPath"].as_str()) {
            if pids.iter().any(|p| u64::from(p.as_u32()) == pid) && Path::new(path).is_absolute() {
                paths.insert(pid as u32, path.into());
            }
        }
    }
    paths
        .into_iter()
        .map(|(pid, path)| Editor {
            pid,
            installed: package_installed(Path::new(&path)),
            path,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_and_embedded_packages_are_distinct() {
        let root = std::env::temp_dir().join(format!("LitePlay-detection-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let packages = root.join("Packages");
        fs::create_dir(&packages).unwrap();
        fs::write(packages.join("manifest.json"), r#"{"dependencies":{}}"#).unwrap();
        assert_eq!(package_installed(&root), Some(false));
        let embedded = packages.join("local.liteplay");
        fs::create_dir(&embedded).unwrap();
        fs::write(
            embedded.join("package.json"),
            r#"{"name":"local.liteplay"}"#,
        )
        .unwrap();
        assert_eq!(package_installed(&root), Some(true));
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn reads_local_package_and_paths_with_spaces() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        assert_eq!(package_installed(&root.join("sample")), Some(true));
        assert_eq!(package_installed(&root.join("nonexistent")), None);
        let path = root.join("Game With Spaces");
        assert_eq!(
            project_path(&[
                "Unity".into(),
                "-projectpath".into(),
                path.clone().into_os_string()
            ])
            .as_deref(),
            path.to_str()
        );
        assert_eq!(key("D:\\Games\\One\\"), key("d:/games/one"));
    }
}
