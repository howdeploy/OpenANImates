//! Resolve Windows launchers directly. Never pass a shell shim, npm's extensionless
//! Unix script or a command assembled from profile fields to CreateProcess.
use super::Launch;
use std::path::{Path, PathBuf};

pub(super) fn resolve(launch: Launch) -> Result<Launch, String> {
    if launch.runtime != "path" {
        return Ok(launch);
    }
    let path = std::env::var_os("PATH").unwrap_or_default();
    let dirs = std::env::split_paths(&path)
        .filter(|p| p.is_absolute())
        .collect::<Vec<_>>();
    for dir in &dirs {
        if let Some(found) = from_dir(dir, &dirs)? {
            return Ok(found);
        }
    }
    Err(
        "DSH не найден в PATH. Установите DeepSeek Harness или выберите переносимый комплект."
            .into(),
    )
}
fn from_dir(dir: &Path, dirs: &[PathBuf]) -> Result<Option<Launch>, String> {
    let exe = dir.join("dsh.exe");
    if exe.is_file() {
        return Ok(Some(Launch {
            runtime: "path",
            program: exe,
            entrypoint: None,
        }));
    }
    if !dir.join("dsh.cmd").is_file() {
        return Ok(None);
    }
    if let Some(root) = dir.ancestors().nth(4) {
        let program = root.join("DeepSeek Harness.exe");
        let archive = root.join("resources/app.asar");
        if dir.ends_with("resources/runtime/cli/bin") && program.is_file() && archive.is_file() {
            return Ok(Some(Launch {
                runtime: "path",
                program,
                entrypoint: Some(
                    archive.join("dsh/node_modules/@deepseek-ai/dsh-desktop-host/lib/cli.js"),
                ),
            }));
        }
    }
    let modules = if dir.ends_with("node_modules/.bin") {
        dir.parent().unwrap().to_owned()
    } else {
        dir.join("node_modules")
    };
    let js = modules.join("@deepseek-ai/dsh/lib/bin.js");
    if js.is_file() {
        let node = std::iter::once(dir)
            .chain(dirs.iter().map(PathBuf::as_path))
            .map(|p| p.join("node.exe"))
            .find(|p| p.is_file())
            .ok_or("Для DSH из npm нужен node.exe в PATH")?;
        return Ok(Some(Launch {
            runtime: "path",
            program: node,
            entrypoint: Some(js),
        }));
    }
    Err(format!(
        "Неизвестный загрузчик {}. Выберите комплект DSH или задайте команду вручную.",
        dir.join("dsh.cmd").display()
    ))
}

#[test]
fn desktop_and_npm_use_executables_not_shims() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let dir = root.join("resources/runtime/cli/bin");
    std::fs::create_dir_all(&dir).unwrap();
    let touch = |p: PathBuf| std::fs::write(p, b"").unwrap();
    touch(dir.join("dsh"));
    assert!(from_dir(&dir, &[]).unwrap().is_none());
    touch(dir.join("dsh.cmd"));
    assert!(from_dir(&dir, &[]).is_err());
    touch(root.join("resources/app.asar"));
    touch(root.join("DeepSeek Harness.exe"));
    let desktop = from_dir(&dir, &[]).unwrap().unwrap();
    assert_eq!(desktop.program, root.join("DeepSeek Harness.exe"));
    let cmd = desktop.command();
    assert!(cmd
        .as_std()
        .get_envs()
        .any(|(k, v)| k == "ELECTRON_RUN_AS_NODE" && v.unwrap() == "1"));
    let js = root.join("node_modules/@deepseek-ai/dsh/lib/bin.js");
    std::fs::create_dir_all(js.parent().unwrap()).unwrap();
    touch(js.clone());
    touch(root.join("dsh.cmd"));
    touch(root.join("node.exe"));
    let npm = from_dir(root, &[]).unwrap().unwrap();
    assert_eq!(npm.program, root.join("node.exe"));
    assert_eq!(npm.entrypoint, Some(js));
}

// Node's ESM package search in Electron cannot resolve the built-in SDK
// with a verbatim Windows DSH_HOME. Only shorten a canonical path if the
// ordinary spelling resolves back to the exact same directory.
pub(super) fn sdk_dir(path: PathBuf) -> PathBuf {
    use std::path::{Component, Prefix};
    let mut parts = path.components();
    let Some(Component::Prefix(prefix)) = parts.next() else {
        return path;
    };
    let mut normal = match prefix.kind() {
        Prefix::VerbatimDisk(letter) => PathBuf::from(format!("{}:\\", letter as char)),
        Prefix::VerbatimUNC(server, share) => Path::new(r"\\").join(server).join(share),
        _ => return path,
    };
    for part in parts {
        if let Component::Normal(name) = part {
            normal.push(name);
        }
    }
    if normal.canonicalize().ok().as_ref() == Some(&path) {
        normal
    } else {
        path
    }
}

#[test]
fn canonical_runtime_directory_is_usable_by_node_esm() {
    let dir = tempfile::tempdir().unwrap();
    let full = dir.path().canonicalize().unwrap();
    let sdk = sdk_dir(full.clone());
    assert!(!sdk.to_string_lossy().starts_with(r"\\?\"));
    assert_eq!(sdk.canonicalize().unwrap(), full);
}
