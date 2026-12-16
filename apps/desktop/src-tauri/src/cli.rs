//! The command line the app carries, put where a terminal finds it from the settings. See
//! docs/desktop.md#命令行.

use std::path::PathBuf;
#[cfg(target_os = "macos")]
use std::process::{Command, Output};

use nexttodo_core::tr;
use nexttodo_server::error::for_user;
use serde::Serialize;
use tauri::AppHandle;

/// Where the command line stands. On macOS and in an AppImage its place may hold another one: `by`
/// says what, and installing replaces it only when told to.
#[derive(Serialize)]
#[serde(tag = "state", rename_all = "lowercase")]
pub enum Status {
    Installed,
    #[cfg(not(windows))]
    Missing,
    #[cfg(windows)]
    Portable {
        path: String,
    },
    #[cfg(not(windows))]
    Taken {
        by: String,
    },
}

/// Next to the app's own executable: where `externalBin` puts it on macOS and Linux, and the directory
/// of it that `resources` makes on Windows.
fn carried(name: &str) -> Result<PathBuf, String> {
    Ok(std::env::current_exe().map_err(|e| for_user(&tr!("查找命令行"), &e))?.with_file_name(name))
}

#[tauri::command]
pub fn cli_status(app: AppHandle) -> Result<Status, String> {
    platform::status(&app)
}

#[tauri::command]
pub async fn install_cli(app: AppHandle, replace: bool) -> Result<(), String> {
    // Waits on the system's password dialog on macOS: off the thread that runs the app.
    tauri::async_runtime::spawn_blocking(move || platform::install(&app, replace)).await.map_err(|e| for_user(&tr!("安装命令行"), &e))?
}

#[cfg(target_os = "linux")]
pub use platform::refresh;

/// What to tell the user when a command failed: what it said goes to the log.
#[cfg(target_os = "macos")]
fn failed(output: &Output) -> String {
    tracing::warn!("installing the command line: {}", String::from_utf8_lossy(&output.stderr).trim());
    tr!("安装命令行失败，请稍后重试")
}

#[cfg(target_os = "macos")]
mod platform {
    use std::io::ErrorKind;

    use super::*;

    const LINK: &str = "/usr/local/bin/nexttodo";

    /// Links to the command line, leaving a downloaded app's quarantine as it is: once opened, the app
    /// may be changed only by programs the user allowed App Management, which this one is not, as
    /// root neither. Run from a terminal, the command line is checked by Gatekeeper as the app it is
    /// in, and runs once the user opened that (docs/desktop.md#命令行).
    const SCRIPT: &str = r#"mkdir -p /usr/local/bin && ln -sfn "$1" /usr/local/bin/nexttodo"#;

    pub fn status(_: &AppHandle) -> Result<Status, String> {
        let link = match std::fs::symlink_metadata(LINK) {
            Ok(m) if m.is_symlink() => std::fs::read_link(LINK).map_err(|e| for_user(&tr!("读取命令行的状态"), &e))?,
            Ok(_) => return Ok(Status::Taken { by: tr!("是一个文件") }),
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Status::Missing),
            Err(e) => return Err(for_user(&tr!("读取命令行的状态"), &e)),
        };
        Ok(match link == carried("nexttodo")? {
            true => Status::Installed,
            false => Status::Taken { by: tr!("指向 {{path}}", path = link.display()) },
        })
    }

    pub fn install(app: &AppHandle, replace: bool) -> Result<(), String> {
        if let Status::Taken { by } = status(app)?
            && !replace
        {
            return Err(tr!("{{path}} 已存在，{{by}}", path = LINK, by = by));
        }
        let carried = carried("nexttodo")?;
        // Opened from the disk image or Downloads, the app runs from a random path that goes away.
        if carried.to_string_lossy().contains("/AppTranslocation/") {
            return Err(tr!("请先将 NextTodo 移到“应用程序”文件夹，再安装命令行"));
        }
        let run = |command: &mut Command| command.arg(&carried).output().map_err(|e| for_user(&tr!("安装命令行"), &e));
        if run(Command::new("/bin/sh").args(["-c", SCRIPT, "sh"]))?.status.success() {
            return Ok(());
        }
        // Only an administrator may write there on most Macs: the system asks for the password.
        let ask = r#"do shell script "/bin/sh -c " & quoted form of item 2 of argv & " sh " & quoted form of item 3 of argv with prompt item 1 of argv with administrator privileges"#;
        let prompt = tr!("NextTodo 需要安装命令行 nexttodo。");
        let output = run(Command::new("/usr/bin/osascript").args(["-e", "on run argv", "-e", ask, "-e", "end run", &prompt, SCRIPT]))?;
        match output.status.success() {
            true => Ok(()),
            false if String::from_utf8_lossy(&output.stderr).contains("(-128)") => Err(tr!("已取消安装命令行")),
            false => Err(failed(&output)),
        }
    }
}

#[cfg(windows)]
mod platform {
    use super::*;

    fn portable() -> Result<Status, String> {
        let path = carried("bin")?.join("nexttodo.exe");
        Ok(Status::Portable { path: path.display().to_string() })
    }

    /// A Scoop install has Scoop's shim in the PATH (`scoop\shims\nexttodo.exe`); a portable copy
    /// does not touch PATH, and its bundled `bin\nexttodo.exe` is where it says.
    pub fn status(_: &AppHandle) -> Result<Status, String> {
        if crate::install::current() == crate::install::Kind::Scoop
            && let Ok(exe) = std::env::current_exe()
            && let Some(root) = crate::install::scoop_root(&exe)
        {
            let shims = root.join("shims");
            if ["nexttodo.exe", "nexttodo.cmd", "nexttodo.ps1"].iter().any(|name| shims.join(name).is_file()) {
                return Ok(Status::Installed);
            }
        }
        portable()
    }

    /// Never writes the user's PATH: Scoop's shim or the bundled `bin\nexttodo.exe` is used instead.
    pub fn install(_: &AppHandle, _replace: bool) -> Result<(), String> {
        Ok(())
    }
}

#[cfg(target_os = "linux")]
mod platform {
    use std::io::ErrorKind;
    use std::os::unix::fs::{PermissionsExt, symlink};

    use tauri::Manager;

    use super::*;

    /// The deb and the rpm put the command line in /usr/bin: there is nothing to install. An AppImage is mounted
    /// only while it runs, so a link goes to a copy of it in the app's data, kept up to date as the
    /// app starts (`refresh`).
    fn appimage(app: &AppHandle) -> bool {
        app.env().appimage.is_some()
    }

    fn copy(app: &AppHandle) -> Result<PathBuf, String> {
        Ok(app.path().app_data_dir().map_err(|e| for_user(&tr!("查找 App 的数据目录"), &e))?.join("bin/nexttodo"))
    }

    fn link(app: &AppHandle) -> Result<PathBuf, String> {
        Ok(app.path().home_dir().map_err(|e| for_user(&tr!("查找主目录"), &e))?.join(".local/bin/nexttodo"))
    }

    /// The copy as the app carries it, written beside it and moved in place, so that a `nexttodo mcp`
    /// running keeps the one it started with.
    fn write(app: &AppHandle) -> Result<(), String> {
        let (carried, copy) = (carried("nexttodo")?, copy(app)?);
        let bytes = std::fs::read(&carried).map_err(|e| for_user(&tr!("读取命令行"), &e))?;
        if std::fs::read(&copy).is_ok_and(|old| old == bytes) {
            return Ok(());
        }
        let new = copy.with_extension("new");
        std::fs::create_dir_all(copy.parent().expect("in the data directory"))
            .and_then(|()| std::fs::write(&new, &bytes))
            .and_then(|()| std::fs::set_permissions(&new, std::fs::Permissions::from_mode(0o755)))
            .and_then(|()| std::fs::rename(&new, &copy))
            .map_err(|e| for_user(&tr!("复制命令行"), &e))
    }

    /// As an AppImage starts: the copy installed, if any, becomes this version's. Failing, it is in the
    /// log (`for_user`).
    pub fn refresh(app: &AppHandle) {
        if copy(app).is_ok_and(|c| c.exists()) {
            let _ = write(app);
        }
    }

    pub fn status(app: &AppHandle) -> Result<Status, String> {
        if !appimage(app) {
            return Ok(Status::Installed);
        }
        let link = link(app)?;
        let to = match std::fs::symlink_metadata(&link) {
            Ok(m) if m.is_symlink() => std::fs::read_link(&link).map_err(|e| for_user(&tr!("读取命令行的状态"), &e))?,
            Ok(_) => return Ok(Status::Taken { by: tr!("是一个文件") }),
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Status::Missing),
            Err(e) => return Err(for_user(&tr!("读取命令行的状态"), &e)),
        };
        let copy = copy(app)?;
        Ok(if to != copy {
            Status::Taken { by: tr!("指向 {{path}}", path = to.display()) }
        } else if copy.exists() {
            Status::Installed
        } else {
            Status::Missing
        })
    }

    pub fn install(app: &AppHandle, replace: bool) -> Result<(), String> {
        let link = link(app)?;
        match status(app)? {
            Status::Taken { by } if !replace => return Err(tr!("{{path}} 已存在，{{by}}", path = link.display(), by = by)),
            Status::Taken { .. } => std::fs::remove_file(&link).map_err(|e| for_user(&tr!("替换命令行"), &e))?,
            Status::Installed | Status::Missing => {}
        }
        write(app)?;
        let copy = copy(app)?;
        std::fs::create_dir_all(link.parent().expect("in ~/.local"))
            .and_then(|()| match symlink(&copy, &link) {
                Err(e) if e.kind() == ErrorKind::AlreadyExists => Ok(()),
                done => done,
            })
            .map_err(|e| for_user(&tr!("安装命令行"), &e))
    }
}
