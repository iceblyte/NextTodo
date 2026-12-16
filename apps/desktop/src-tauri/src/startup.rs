//! Starting at login: a shortcut in the user's Startup folder on Windows, without touching the
//! registry (docs/desktop.md#开机自启); the autostart plugin elsewhere.

use tauri::AppHandle;

#[tauri::command]
pub fn startup_status(app: AppHandle) -> Result<bool, String> {
    platform::status(&app)
}

#[tauri::command]
pub fn set_startup(app: AppHandle, on: bool) -> Result<(), String> {
    platform::set(&app, on)
}

/// Rewrites the Startup shortcut to point at this copy of the app, if it is enabled: moving the
/// folder or updating a Scoop install keeps it working.
pub fn refresh(app: &AppHandle) {
    platform::refresh(app);
}

#[cfg(windows)]
mod platform {
    use std::os::windows::process::CommandExt;
    use std::path::PathBuf;
    use std::process::Command;

    use base64::Engine;
    use base64::engine::general_purpose::STANDARD;
    use nexttodo_core::tr;
    use nexttodo_server::error::for_user;
    use tauri::AppHandle;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    const STATUS: &str = r#"
$ErrorActionPreference = 'Stop'
$dir = [Environment]::GetFolderPath('Startup')
if ([string]::IsNullOrWhiteSpace($dir)) { $dir = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\Startup' }
if (Test-Path -LiteralPath (Join-Path $dir 'NextTodo.lnk')) { 'true' } else { 'false' }
"#;

    const ENABLE: &str = r#"
$ErrorActionPreference = 'Stop'
$dir = [Environment]::GetFolderPath('Startup')
if ([string]::IsNullOrWhiteSpace($dir)) { $dir = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\Startup' }
New-Item -ItemType Directory -Force -Path $dir | Out-Null
$lnk = Join-Path $dir 'NextTodo.lnk'
$shell = New-Object -ComObject WScript.Shell
$shortcut = $shell.CreateShortcut($lnk)
$shortcut.TargetPath = $env:NEXTTODO_EXE
$shortcut.Arguments = '--hidden'
$shortcut.WorkingDirectory = Split-Path -Parent $env:NEXTTODO_EXE
$shortcut.IconLocation = "$($env:NEXTTODO_EXE),0"
$shortcut.Save()
"#;

    const DISABLE: &str = r#"
$ErrorActionPreference = 'Stop'
$dir = [Environment]::GetFolderPath('Startup')
if ([string]::IsNullOrWhiteSpace($dir)) { $dir = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\Startup' }
$lnk = Join-Path $dir 'NextTodo.lnk'
if (Test-Path -LiteralPath $lnk) { Remove-Item -LiteralPath $lnk -Force }
"#;

    const REFRESH: &str = r#"
$ErrorActionPreference = 'Stop'
$dir = [Environment]::GetFolderPath('Startup')
if ([string]::IsNullOrWhiteSpace($dir)) { $dir = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\Startup' }
$lnk = Join-Path $dir 'NextTodo.lnk'
if (Test-Path -LiteralPath $lnk) {
  $shell = New-Object -ComObject WScript.Shell
  $shortcut = $shell.CreateShortcut($lnk)
  $shortcut.TargetPath = $env:NEXTTODO_EXE
  $shortcut.Arguments = '--hidden'
  $shortcut.WorkingDirectory = Split-Path -Parent $env:NEXTTODO_EXE
  $shortcut.IconLocation = "$($env:NEXTTODO_EXE),0"
  $shortcut.Save()
}
"#;

    fn exe() -> Result<PathBuf, String> {
        std::env::current_exe().map_err(|e| for_user(&tr!("读取开机自启设置"), &e))
    }

    fn run(script: &str, doing: &str, with_exe: bool) -> Result<String, String> {
        let encoded = STANDARD.encode(script.encode_utf16().flat_map(u16::to_le_bytes).collect::<Vec<_>>());
        let mut command = Command::new("powershell.exe");
        command.args(["-NoProfile", "-NonInteractive", "-EncodedCommand", &encoded]).creation_flags(CREATE_NO_WINDOW);
        if with_exe {
            command.env("NEXTTODO_EXE", exe()?);
        }
        let output = command.output().map_err(|e| for_user(doing, &e))?;
        if !output.status.success() {
            let error = std::io::Error::other(String::from_utf8_lossy(&output.stderr).trim().to_owned());
            return Err(for_user(doing, &error));
        }
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
    }

    pub fn status(_: &AppHandle) -> Result<bool, String> {
        Ok(run(STATUS, &tr!("读取开机自启设置"), false)? == "true")
    }

    pub fn set(_: &AppHandle, on: bool) -> Result<(), String> {
        if on {
            run(ENABLE, &tr!("开启开机自启"), true)?;
        } else {
            run(DISABLE, &tr!("关闭开机自启"), false)?;
        }
        Ok(())
    }

    pub fn refresh(_: &AppHandle) {
        if let Err(e) = run(REFRESH, &tr!("读取开机自启设置"), true) {
            tracing::warn!("startup shortcut not refreshed: {e}");
        }
    }
}

#[cfg(not(windows))]
mod platform {
    use nexttodo_core::tr;
    use nexttodo_server::error::for_user;
    use tauri::AppHandle;
    use tauri_plugin_autostart::ManagerExt;

    pub fn status(app: &AppHandle) -> Result<bool, String> {
        app.autolaunch().is_enabled().map_err(|e| for_user(&tr!("读取开机自启设置"), &e))
    }

    pub fn set(app: &AppHandle, on: bool) -> Result<(), String> {
        if on {
            app.autolaunch().enable().map_err(|e| for_user(&tr!("开启开机自启"), &e))
        } else {
            app.autolaunch().disable().map_err(|e| for_user(&tr!("关闭开机自启"), &e))
        }
    }

    pub fn refresh(_: &AppHandle) {}
}
