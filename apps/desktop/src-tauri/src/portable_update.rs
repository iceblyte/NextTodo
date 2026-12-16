//! Updates for the portable Windows build: the latest `nexttodo-v<version>` release in
//! `iceblyte/portable-releases` is downloaded, checked against its `SHA256SUMS.txt` and unpacked
//! beside the app's data; the files are put in place as the app exits (docs/desktop.md#更新).

use std::cmp::Ordering;
use std::io::Cursor;
#[cfg(windows)]
use std::os::windows::process::CommandExt;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

use sha2::{Digest, Sha256};
use tauri::ipc::Channel;
use tauri::{AppHandle, Manager};

use crate::updates::{Failure, Progress, get};

const RELEASES: &str = "https://github.com/iceblyte/portable-releases/releases";
const ATOM: &str = "https://github.com/iceblyte/portable-releases/releases.atom";
const APP_EXE: &str = "nexttodo-desktop.exe";
/// A portable zip is about 20 MB: refuse anything far larger, as a guard against a bad archive.
const MAX_UNPACKED: u64 = 512 * 1024 * 1024;
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn updates_dir(app: &AppHandle) -> Result<PathBuf, Failure> {
    let data = app.path().app_data_dir().map_err(|e| Failure::Install.logged("finding the data directory", e))?;
    Ok(data.join("updates"))
}

fn valid_version(v: &str) -> bool {
    !v.is_empty() && v.split('.').all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_digit())) && v.split('.').count() >= 2
}

fn parsed(v: &str) -> Vec<u64> {
    v.split('.').map(|p| p.parse().unwrap_or(0)).collect()
}

fn compare(a: &str, b: &str) -> Ordering {
    let (a, b) = (parsed(a), parsed(b));
    for i in 0..a.len().max(b.len()) {
        match a.get(i).copied().unwrap_or(0).cmp(&b.get(i).copied().unwrap_or(0)) {
            Ordering::Equal => {}
            other => return other,
        }
    }
    Ordering::Equal
}

/// The versions of the `nexttodo-v<version>` releases listed in an Atom feed.
fn feed_versions(feed: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut rest = feed;
    while let Some(start) = rest.find("<title>") {
        rest = &rest[start + "<title>".len()..];
        let Some(end) = rest.find("</title>") else { break };
        let title = rest[..end].trim();
        if let Some(version) = title.strip_prefix("nexttodo-v")
            && valid_version(version)
        {
            found.push(version.to_owned());
        }
        rest = &rest[end + "</title>".len()..];
    }
    found
}

/// The newest release tag and version in `feed`.
fn latest(feed: &str) -> Option<(String, String)> {
    feed_versions(feed).into_iter().max_by(|a, b| compare(a, b)).map(|version| (format!("nexttodo-v{version}"), version))
}

/// The SHA-256 `sums` lists for `file`.
fn expected_sha(sums: &str, file: &str) -> Option<String> {
    sums.lines().find_map(|line| {
        let mut parts = line.split_whitespace();
        let hash = parts.next()?;
        let name = parts.next()?;
        (name == file && hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit())).then(|| hash.to_ascii_lowercase())
    })
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hasher.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// The version staged for the next restart, if any.
pub fn staged(app: &AppHandle) -> Option<String> {
    let dir = updates_dir(app).ok()?;
    let mut versions: Vec<String> = std::fs::read_dir(&dir)
        .ok()?
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            (valid_version(&name) && entry.path().join(".complete").is_file()).then_some(name)
        })
        .collect();
    versions.sort_by(|a, b| compare(a, b));
    versions.pop()
}

fn extract(bytes: &[u8], root: &str, into: &Path) -> Result<(), Failure> {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|e| Failure::Install.logged("unpacking the update", e))?;
    let mut files = 0usize;
    let mut total = 0u64;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| Failure::Install.logged("unpacking the update", e))?;
        let Some(path) = entry.enclosed_name() else {
            return Err(Failure::Install.logged("unpacking the update", "archive path escapes the folder"));
        };
        let mut parts = path.components();
        match parts.next() {
            Some(Component::Normal(first)) if first.to_string_lossy() == root => {}
            _ => return Err(Failure::Install.logged("unpacking the update", format!("unexpected archive path: {}", path.display()))),
        }
        let relative = parts.as_path().to_path_buf();
        if relative.as_os_str().is_empty() {
            continue;
        }
        let to = into.join(&relative);
        if entry.is_dir() {
            std::fs::create_dir_all(&to).map_err(|e| Failure::Install.logged("unpacking the update", e))?;
            continue;
        }
        total = total.saturating_add(entry.size());
        if total > MAX_UNPACKED {
            return Err(Failure::Install.logged("unpacking the update", "archive is too large"));
        }
        if let Some(parent) = to.parent() {
            std::fs::create_dir_all(parent).map_err(|e| Failure::Install.logged("unpacking the update", e))?;
        }
        let mut out = std::fs::File::create(&to).map_err(|e| Failure::Install.logged("unpacking the update", e))?;
        std::io::copy(&mut entry, &mut out).map_err(|e| Failure::Install.logged("unpacking the update", e))?;
        files += 1;
    }
    if files == 0 || !into.join(APP_EXE).is_file() {
        return Err(Failure::Install.logged("unpacking the update", "the archive has no NextTodo executable"));
    }
    Ok(())
}

fn stage(app: &AppHandle, version: &str, bytes: &[u8], tag: &str) -> Result<(), Failure> {
    let dir = updates_dir(app)?;
    std::fs::create_dir_all(&dir).map_err(|e| Failure::Install.logged("preparing the update", e))?;
    let target = dir.join(version);
    let part = dir.join(format!("{version}.part"));
    let _ = std::fs::remove_dir_all(&part);
    if let Err(e) = std::fs::remove_dir_all(&target)
        && e.kind() != std::io::ErrorKind::NotFound
    {
        return Err(Failure::Install.logged("preparing the update", e));
    }
    std::fs::create_dir_all(&part).map_err(|e| Failure::Install.logged("preparing the update", e))?;
    let root = format!("{tag}-windows-x64");
    extract(bytes, &root, &part)?;
    std::fs::write(part.join(".complete"), version).map_err(|e| Failure::Install.logged("preparing the update", e))?;
    std::fs::rename(&part, &target).map_err(|e| Failure::Install.logged("preparing the update", e))?;
    // Superceded downloads are of no use now.
    if let Ok(entries) = std::fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name != version && valid_version(&name) {
                let _ = std::fs::remove_dir_all(entry.path());
            }
        }
    }
    Ok(())
}

/// Checks `iceblyte/portable-releases` for a newer version, downloads and verifies it, and stages it
/// for the next restart. Returns the staged version when there is one newer than this build.
pub async fn update(app: &AppHandle, progress: &Channel<Progress>) -> Result<Option<String>, Failure> {
    let current = app.package_info().version.to_string();
    if let Some(version) = staged(app)
        && compare(&version, &current) == Ordering::Greater
    {
        let _ = progress.send(Progress { version: version.clone(), percent: Some(100) });
        return Ok(Some(version));
    }
    let feed = get(ATOM).await?;
    let feed = String::from_utf8(feed).map_err(|e| Failure::Unavailable.logged("checking for updates", e))?;
    let Some((tag, version)) = latest(&feed) else {
        return Err(Failure::Unavailable.logged("checking for updates", "no nexttodo release in the feed"));
    };
    if compare(&version, &current) != Ordering::Greater {
        return Ok(None);
    }
    let _ = progress.send(Progress { version: version.clone(), percent: None });
    let base = format!("{RELEASES}/download/{tag}");
    let zip_name = format!("{tag}-windows-x64.zip");
    let sums = get(&format!("{base}/SHA256SUMS.txt")).await?;
    let sums = String::from_utf8(sums).map_err(|e| Failure::Unavailable.logged("checking for updates", e))?;
    let expected = expected_sha(&sums, &zip_name)
        .ok_or_else(|| Failure::Unavailable.logged("checking for updates", format!("no checksum for {zip_name}")))?;
    let bytes = get(&format!("{base}/{zip_name}")).await?;
    let actual = sha256_hex(&bytes);
    if actual != expected {
        return Err(Failure::Install.logged("verifying the update", format!("SHA-256 mismatch for {zip_name}")));
    }
    stage(app, &version, &bytes, &tag)?;
    let _ = progress.send(Progress { version: version.clone(), percent: Some(100) });
    Ok(Some(version))
}

const APPLY: &str = r#"
$ErrorActionPreference = 'Stop'
function Clean([string]$p) {
  if ($p.StartsWith('\\?\UNC\')) { return '\\' + $p.Substring(8) }
  if ($p.StartsWith('\\?\')) { return $p.Substring(4) }
  return $p
}
try {
  $install = Clean $env:NEXTTODO_INSTALL
  $stage = Clean $env:NEXTTODO_STAGE
  $exe = Clean $env:NEXTTODO_EXE
  $log = Join-Path (Split-Path -Parent $stage) 'apply.log'
  $targetPid = [int]$env:NEXTTODO_PID
  for ($i = 0; $i -lt 120; $i++) {
    if (-not (Get-Process -Id $targetPid -ErrorAction SilentlyContinue)) { break }
    Start-Sleep -Milliseconds 250
  }
  Start-Sleep -Milliseconds 500
  $items = Get-ChildItem -LiteralPath $stage -Force | Where-Object { $_.Name -ne '.complete' }
  foreach ($item in $items) {
    $dest = Join-Path $install $item.Name
    $done = $false
    for ($try = 0; $try -lt 30; $try++) {
      try {
        if ($item.PSIsContainer) {
          New-Item -ItemType Directory -Force -Path $dest | Out-Null
          $prefix = $item.FullName.Length + 1
          Get-ChildItem -LiteralPath $item.FullName -Recurse -Force | ForEach-Object {
            $rel = $_.FullName.Substring($prefix)
            $target = Join-Path $dest $rel
            if ($_.PSIsContainer) {
              New-Item -ItemType Directory -Force -Path $target | Out-Null
            } else {
              New-Item -ItemType Directory -Force -Path (Split-Path -Parent $target) | Out-Null
              Copy-Item -LiteralPath $_.FullName -Destination $target -Force -ErrorAction Stop
            }
          }
        } else {
          Copy-Item -LiteralPath $item.FullName -Destination $dest -Force -ErrorAction Stop
        }
        $done = $true
        break
      } catch {
        Start-Sleep -Milliseconds 500
      }
    }
    if (-not $done) { throw "无法替换 $dest" }
  }
  Start-Process -FilePath $exe -WorkingDirectory $install
  Remove-Item -LiteralPath $stage -Recurse -Force -ErrorAction SilentlyContinue
} catch {
  try {
    $stagePath = if ($stage) { $stage } else { $env:NEXTTODO_STAGE }
    $log = Join-Path (Split-Path -Parent $stagePath) 'apply.log'
    "[$(Get-Date -Format o)] $($_.Exception.Message)" | Out-File -LiteralPath $log -Encoding utf8 -Append
  } catch {}
} finally {
  Remove-Item -LiteralPath $MyInvocation.MyCommand.Path -Force -ErrorAction SilentlyContinue
}
"#;

/// Paths from Tauri come with a `\\?\` verbatim prefix, which Windows PowerShell's cmdlets can fail
/// on (`Split-Path` returns nothing): hand the helper plain paths.
fn plain(path: &Path) -> PathBuf {
    let text = path.to_string_lossy();
    if let Some(rest) = text.strip_prefix(r"\\?\UNC\") {
        PathBuf::from(format!(r"\\{rest}"))
    } else if let Some(rest) = text.strip_prefix(r"\\?\") {
        PathBuf::from(rest)
    } else {
        path.to_owned()
    }
}

/// Puts the staged update in place after this process exits, then starts the new version.
pub fn apply_and_exit(app: &AppHandle, version: &str) -> Result<(), Failure> {
    let exe = std::env::current_exe().map_err(|e| Failure::Install.logged("applying the update", e))?;
    let install = exe.parent().ok_or_else(|| Failure::Install.logged("applying the update", "no install directory"))?;
    let dir = updates_dir(app)?;
    let stage = dir.join(version);
    let script = dir.join("apply.ps1");
    std::fs::create_dir_all(&dir).map_err(|e| Failure::Install.logged("applying the update", e))?;
    std::fs::write(&script, APPLY).map_err(|e| Failure::Install.logged("applying the update", e))?;
    Command::new("powershell.exe")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-ExecutionPolicy", "Bypass", "-File"])
        .arg(plain(&script))
        .env("NEXTTODO_PID", std::process::id().to_string())
        .env("NEXTTODO_STAGE", plain(&stage))
        .env("NEXTTODO_INSTALL", plain(install))
        .env("NEXTTODO_EXE", plain(&exe))
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| Failure::Install.logged("applying the update", e))?;
    app.exit(0);
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use super::*;

    fn zip_of(name: &str, contents: &[u8]) -> Vec<u8> {
        let mut bytes = Cursor::new(Vec::new());
        {
            let mut writer = zip::ZipWriter::new(&mut bytes);
            writer.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
            writer.write_all(contents).unwrap();
            writer.finish().unwrap();
        }
        bytes.into_inner()
    }

    #[test]
    fn unpacks_the_expected_top_folder_only() {
        let dir = std::env::temp_dir().join(format!("nexttodo-update-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let root = "nexttodo-v1.0.10-windows-x64";
        let bytes = zip_of(&format!("{root}/nexttodo-desktop.exe"), b"new");
        extract(&bytes, root, &dir).unwrap();
        assert_eq!(std::fs::read(dir.join("nexttodo-desktop.exe")).unwrap(), b"new");

        let wrong = zip_of("other/nexttodo-desktop.exe", b"new");
        let part = dir.join("part");
        std::fs::create_dir_all(&part).unwrap();
        assert!(extract(&wrong, root, &part).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn checksum_lines_are_parsed() {
        let sums = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa  nexttodo-v1.0.10-windows-x64.zip\n";
        assert_eq!(expected_sha(sums, "nexttodo-v1.0.10-windows-x64.zip"), Some("a".repeat(64)));
        assert_eq!(expected_sha(sums, "other.zip"), None);
    }

    #[test]
    fn feed_lists_nexttodo_releases_newest_first() {
        let feed = "<entry><title>openidea-v0.1.60</title></entry><entry><title>nexttodo-v1.0.9</title></entry><entry><title>nexttodo-v1.0.10</title></entry>";
        let (tag, version) = latest(feed).expect("a release");
        assert_eq!((tag.as_str(), version.as_str()), ("nexttodo-v1.0.10", "1.0.10"));
        assert_eq!(compare("1.0.10", "1.0.9"), Ordering::Greater);
        assert_eq!(compare("1.0.9", "1.0.9"), Ordering::Equal);
    }

    #[test]
    fn verbatim_paths_are_stripped_for_powershell() {
        assert_eq!(plain(Path::new(r"\\?\C:\Users\me\data\updates\1.0.10")), PathBuf::from(r"C:\Users\me\data\updates\1.0.10"));
        assert_eq!(plain(Path::new(r"\\?\UNC\server\share\data")), PathBuf::from(r"\\server\share\data"));
        assert_eq!(plain(Path::new(r"C:\plain\path")), PathBuf::from(r"C:\plain\path"));
    }

    #[test]
    fn versions_reject_paths() {
        assert!(valid_version("1.0.10"));
        assert!(!valid_version("../1"));
        assert!(!valid_version("1"));
        assert!(!valid_version("1.0.x"));
    }
}
