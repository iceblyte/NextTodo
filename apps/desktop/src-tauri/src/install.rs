//! How this copy of the app was installed, which decides where its data lives and how updates work
//! (docs/desktop.md#更新): on Windows a Scoop install (`apps\nexttodo\current`) or a portable
//! extract; elsewhere the usual install.

use std::path::{Component, Path, PathBuf};

use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// macOS and Linux, as installed by their usual packages.
    #[cfg(not(windows))]
    Standard,
    /// Windows: extracted from the portable zip and run in place.
    Portable,
    /// Windows: installed by Scoop under `<root>\apps\nexttodo\current`.
    Scoop,
}

pub fn current() -> Kind {
    #[cfg(windows)]
    {
        match std::env::current_exe().ok().as_deref() {
            Some(exe) if scoop_root(exe).is_some() => Kind::Scoop,
            _ => Kind::Portable,
        }
    }
    #[cfg(not(windows))]
    {
        Kind::Standard
    }
}

/// The Scoop root of an executable at `<root>\apps\nexttodo\current\...`, if it is there.
pub fn scoop_root(exe: &Path) -> Option<PathBuf> {
    let components: Vec<Component<'_>> = exe.components().collect();
    let normal = |c: &Component<'_>| c.as_os_str().to_str().map(|s| s.to_ascii_lowercase());
    for i in 0..components.len().saturating_sub(2) {
        if normal(&components[i]).as_deref() == Some("apps")
            && normal(&components[i + 1]).as_deref() == Some("nexttodo")
            && normal(&components[i + 2]).as_deref() == Some("current")
        {
            let mut root = PathBuf::new();
            for component in &components[..i] {
                root.push(component.as_os_str());
            }
            return Some(root);
        }
    }
    None
}

#[tauri::command]
pub fn install_kind() -> Kind {
    current()
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn detects_scoop_install_and_custom_root() {
        assert_eq!(
            scoop_root(Path::new(r"D:\Apps\Scoop\User\apps\nexttodo\current\nexttodo-desktop.exe")),
            Some(PathBuf::from(r"D:\Apps\Scoop\User"))
        );
        assert_eq!(
            scoop_root(Path::new(r"C:\Users\me\scoop\apps\NextTodo\current\bin\nexttodo.exe")),
            Some(PathBuf::from(r"C:\Users\me\scoop"))
        );
        assert_eq!(scoop_root(Path::new(r"D:\Games\NextTodo\nexttodo-desktop.exe")), None);
        assert_eq!(scoop_root(Path::new(r"D:\apps\other\current\nexttodo-desktop.exe")), None);
    }
}
