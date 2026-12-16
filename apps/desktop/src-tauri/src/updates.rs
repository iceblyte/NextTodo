//! Updates from the server the app is signed in to, or in local mode and on Linux from the latest
//! release, on GitHub or its mirror: a newer version is downloaded, and runs from the next start. See
//! docs/desktop.md#更新, docs/local.md#更新 and docs/design/updates.md#下载源.

use std::sync::Mutex;
#[cfg(not(windows))]
use std::sync::atomic::{AtomicU8, AtomicU64, Ordering};
#[cfg(not(windows))]
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use tauri::ipc::Channel;
#[cfg(not(windows))]
use tauri::utils::config::BundleType;
use tauri::{AppHandle, Manager, State, Url};
use tauri_plugin_http::reqwest;
use tauri_plugin_updater::Update;
#[cfg(not(windows))]
use tauri_plugin_updater::UpdaterExt;

/// A version downloaded on Windows or as a deb or an rpm, installed when the app restarts: Windows's
/// installer quits the app at once, and a deb or an rpm asks for the password (`pkexec`). macOS and
/// an AppImage install it in place right away, to run from the next start.
#[derive(Default)]
pub struct Downloaded(Mutex<Option<(Update, Vec<u8>)>>);

#[cfg(not(windows))]
fn installs_on_restart() -> bool {
    matches!(tauri::utils::platform::bundle_type(), Some(BundleType::Deb | BundleType::Rpm))
}

/// Why looking for or getting a version failed, which the page tells the user in its words
/// (apps/web/src/updates.ts): the place updates come from out of reach, nothing usable there, or a
/// version downloaded that would not install. What went wrong exactly goes to the log.
#[derive(Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Failure {
    Offline,
    Unavailable,
    Install,
}

impl Failure {
    /// Offline when the place could not be reached, else unavailable; logged under `doing`. Errors
    /// are logged without their address: the server's may have been typed with a password in it, and
    /// GitHub's downloads redirect to addresses signed for a while.
    pub(crate) fn fetching(doing: &str, unreached: bool, e: impl std::fmt::Display) -> Self {
        (if unreached { Failure::Offline } else { Failure::Unavailable }).logged(doing, e)
    }

    pub(crate) fn logged(self, doing: &str, e: impl std::fmt::Display) -> Self {
        tracing::warn!("{doing}: {e}");
        self
    }
}

/// Where the page takes updates from (apps/web/src/updates.ts): the manifest a server gives at an
/// address, or the latest release's, from these places in this order.
#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
#[cfg_attr(windows, allow(dead_code, reason = "the page sends the update source on every platform; Windows builds ignore it"))]
pub enum From {
    Server(String),
    Releases(Vec<Mirror>),
}

/// Where the latest release is: on GitHub, or its mirror on AtomGit (docs/design/updates.md#下载源).
#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Mirror {
    Github,
    Atomgit,
}

/// A release's files on GitHub, as the manifests name them; on AtomGit under the same paths.
#[cfg(not(windows))]
const GITHUB: &str = "https://github.com/JunieXD/NextTodo/releases";
#[cfg(not(windows))]
const ATOMGIT: &str = "https://atomgit.com/JunieXD/NextTodo/releases";
/// AtomGit has no address for the latest release's files: its API names the release.
#[cfg(not(windows))]
const ATOMGIT_LATEST: &str = "https://api.atomgit.com/api/v5/repos/JunieXD/NextTodo/releases/latest";
/// How long a place may take to give the manifest before the other is asked.
#[cfg(not(windows))]
const PATIENCE: Duration = Duration::from_secs(10);

#[cfg(not(windows))]
impl Mirror {
    /// `url`, a file of a release on GitHub, here.
    fn on(self, url: &str) -> String {
        match self {
            Mirror::Github => url.to_owned(),
            Mirror::Atomgit => url.replacen(GITHUB, ATOMGIT, 1),
        }
    }

    /// The latest release's manifest here.
    async fn manifest(self) -> Result<(Url, serde_json::Value), Failure> {
        let url = match self {
            Mirror::Github => format!("{GITHUB}/latest/download/desktop.json"),
            Mirror::Atomgit => {
                #[derive(Deserialize)]
                struct Release {
                    tag_name: String,
                }
                let release: Release = serde_json::from_slice(&get(ATOMGIT_LATEST).await?)
                    .map_err(|e| Failure::Unavailable.logged("checking for updates", e))?;
                format!("{ATOMGIT}/download/{}/desktop.json", release.tag_name)
            }
        };
        manifest(&url).await
    }
}

/// What a look for updates found: the version downloaded, if there was a newer one; and the place of
/// the latest release that gave it, or else the manifest, to ask first next time.
#[derive(Serialize)]
pub struct Found {
    version: Option<String>,
    mirror: Option<Mirror>,
}

/// How far the download of `version` has come, for the page to show: the percent, when its size is known.
#[derive(Clone, Serialize)]
pub struct Progress {
    pub(crate) version: String,
    pub(crate) percent: Option<u8>,
}

/// Downloads the version `from` offers when it is newer, and returns it; nothing when this one is the
/// newest. The latest release's comes from the place that gives it faster. Tells `progress` how far
/// the download has come.
#[tauri::command]
pub async fn update(app: AppHandle, downloaded: State<'_, Downloaded>, from: From, progress: Channel<Progress>) -> Result<Found, Failure> {
    // `tauri dev` runs from the build folder, not a bundle: the released app would be installed over
    // the folder, and the one running would no longer be what macOS knows it as.
    if tauri::is_dev() {
        return Ok(Found { version: None, mirror: None });
    }
    // Windows builds are portable: Scoop manages their updates, and a portable copy takes the next
    // release from portable-releases (docs/desktop.md#更新).
    #[cfg(windows)]
    {
        let _ = (from, &downloaded);
        if crate::install::current() == crate::install::Kind::Scoop {
            return Ok(Found { version: None, mirror: None });
        }
        return Ok(Found { version: crate::portable_update::update(&app, &progress).await?, mirror: None });
    }
    #[cfg(not(windows))]
    {
        let ((url, manifest), mirrors) = match from {
            From::Server(url) => (manifest(&url).await?, Vec::new()),
            From::Releases(order) => released(order).await?,
        };
        let updater = app
            .updater_builder()
            .endpoints(vec![url])
            .and_then(|b| b.build())
            .map_err(|e| Failure::Unavailable.logged("checking for updates", e))?;
        let Some(mut update) = updater.restore_update(manifest).map_err(|e| Failure::Unavailable.logged("update manifest invalid", e))?
        else {
            return Ok(Found { version: None, mirror: mirrors.first().copied() });
        };
        // The plugin's client brings no TLS crypto, and panics with none installed: its own check
        // installs ring, which restoring an update skips. Installing fails only when one is already.
        let _ = rustls::crypto::ring::default_provider().install_default();
        let places: Vec<_> = if mirrors.is_empty() {
            vec![(None, update.download_url.to_string())]
        } else {
            mirrors.iter().map(|&m| (Some(m), m.on(update.download_url.as_str()))).collect()
        };
        let mut got = None;
        for (i, (mirror, at)) in places.iter().enumerate() {
            update.download_url = Url::parse(at).map_err(|e| Failure::Unavailable.logged("update address invalid", e))?;
            update.proxy = proxy(at).await?;
            match download(&update, i + 1 < places.len(), &progress).await {
                Ok(bytes) => {
                    got = Some((bytes, *mirror));
                    break;
                }
                Err(e) if i + 1 < places.len() => tracing::warn!("the update not downloaded from {mirror:?}, trying the next: {e:?}"),
                Err(e) => return Err(e),
            }
        }
        let (bytes, mirror) = got.expect("the last place's failure returned");
        let version = update.version.clone();
        if installs_on_restart() {
            *downloaded.0.lock().expect("never poisoned") = Some((update, bytes));
        } else {
            update.install(bytes).map_err(|e| Failure::Install.logged("installing the update", e))?;
        }
        Ok(Found { version: Some(version), mirror })
    }
}

/// The latest release's manifest from the first of `order` that gives it within `PATIENCE`; and the
/// places, that one first.
#[cfg(not(windows))]
async fn released(mut order: Vec<Mirror>) -> Result<((Url, serde_json::Value), Vec<Mirror>), Failure> {
    let mut failure = Failure::Unavailable;
    for i in 0..order.len() {
        match tokio::time::timeout(PATIENCE, order[i].manifest()).await {
            Ok(Ok(found)) => {
                order.rotate_left(i);
                return Ok((found, order));
            }
            Ok(Err(e)) => failure = e,
            Err(_) => failure = Failure::Offline.logged("checking for updates", format!("{:?} took over {PATIENCE:?}", order[i])),
        }
    }
    Err(failure)
}

/// The manifest at `url`, its downloads made full addresses: a server gives them relative to itself,
/// so that it does not need to know its own address; a release in full.
#[cfg(not(windows))]
async fn manifest(url: &str) -> Result<(Url, serde_json::Value), Failure> {
    let url = Url::parse(url).map_err(|e| Failure::Unavailable.logged("update address invalid", e))?;
    let mut manifest: serde_json::Value =
        serde_json::from_slice(&get(url.as_str()).await?).map_err(|e| Failure::Unavailable.logged("update manifest invalid", e))?;
    if let Some(platforms) = manifest["platforms"].as_object_mut() {
        for platform in platforms.values_mut() {
            let download = platform["url"]
                .as_str()
                .and_then(|u| url.join(u).ok())
                .ok_or_else(|| Failure::Unavailable.logged("update manifest invalid", "no download address"))?;
            platform["url"] = download.as_str().into();
        }
    }
    Ok((url, manifest))
}

/// The file at `url`.
pub(crate) async fn get(url: &str) -> Result<Vec<u8>, Failure> {
    let fetched = |e: reqwest::Error| {
        let e = e.without_url();
        Failure::fetching("checking for updates", e.is_connect() || e.is_timeout(), e)
    };
    let mut client = reqwest::Client::builder();
    if let Some(proxy) = proxy(url).await? {
        client = client.proxy(reqwest::Proxy::all(proxy).expect("a proxy reqwest takes"));
    }
    let client = client.build().map_err(|e| Failure::Unavailable.logged("checking for updates", e))?;
    let res = client.get(url).send().await.and_then(|r| r.error_for_status()).map_err(fetched)?;
    Ok(res.bytes().await.map_err(fetched)?.to_vec())
}

/// The proxy the system gives for `url` on Linux, where reqwest finds none by itself; none elsewhere.
async fn proxy(url: &str) -> Result<Option<Url>, Failure> {
    #[cfg(target_os = "linux")]
    return crate::proxy::for_url(url.to_owned()).await.map_err(|e| Failure::Offline.logged("finding the proxy", e));
    #[cfg(not(target_os = "linux"))]
    {
        let _ = url;
        Ok(None)
    }
}

/// The update downloaded, and checked against its signature. `hurried`, it gives up on a place that
/// sends nothing for 20 s, or after 10 s would at its pace take over two minutes more, for the next.
#[cfg(not(windows))]
async fn download(update: &Update, hurried: bool, progress: &Channel<Progress>) -> Result<Vec<u8>, Failure> {
    let (got, total, told) = (AtomicU64::new(0), AtomicU64::new(0), AtomicU8::new(u8::MAX));
    // A page gone meanwhile has nothing to show it on.
    let tell = |percent| drop(progress.send(Progress { version: update.version.clone(), percent }));
    tell(None);
    let fetching = async {
        let counted = |n: usize, of: Option<u64>| {
            let n = got.fetch_add(n as u64, Ordering::Relaxed) + n as u64;
            total.store(of.unwrap_or(0), Ordering::Relaxed);
            if let Some(of) = of.filter(|&of| of > 0) {
                let percent = (n * 100 / of).min(100) as u8;
                if told.swap(percent, Ordering::Relaxed) != percent {
                    tell(Some(percent));
                }
            }
        };
        update.download(counted, || {}).await.map_err(|e| match e {
            tauri_plugin_updater::Error::Reqwest(e) => {
                let e = e.without_url();
                Failure::fetching("downloading the update", e.is_connect() || e.is_timeout(), e)
            }
            e => Failure::Install.logged("downloading the update", e),
        })
    };
    if !hurried {
        return fetching.await;
    }
    tokio::pin!(fetching);
    let start = Instant::now();
    let mut grew = (0, start);
    let mut tick = tokio::time::interval(Duration::from_secs(1));
    loop {
        tokio::select! {
            done = &mut fetching => return done,
            _ = tick.tick() => {
                let (n, of, now) = (got.load(Ordering::Relaxed), total.load(Ordering::Relaxed), Instant::now());
                if n > grew.0 {
                    grew = (n, now);
                }
                let ms = now.duration_since(start).as_millis() as u64;
                let slow = ms > 10_000 && n > 0 && of.saturating_sub(n) * ms / n > 120_000;
                if slow || now.duration_since(grew.1) > Duration::from_secs(20) {
                    return Err(Failure::Offline.logged("downloading the update", format!("too slow: {n} of {of} bytes in {ms} ms")));
                }
            }
        }
    }
}

/// Starts the app again, running the version downloaded if there is one: on Windows its installer
/// does, once it has installed it; a deb or an rpm is installed first, off the thread that runs the app,
/// which would stop answering while the system asks for the password. The app exits first as when quit,
/// letting go of what it holds, such as the single instance's socket and local mode's data directory.
#[tauri::command]
pub async fn restart(app: AppHandle) -> Result<(), Failure> {
    // A portable update staged from portable-releases is put in place as this app exits.
    #[cfg(windows)]
    if let Some(version) = crate::portable_update::staged(&app) {
        crate::portable_update::apply_and_exit(&app, &version)?;
        return Ok(());
    }
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        // Held while installing, so that a second click waits for the first; kept should it fail,
        // for another try.
        let state = handle.state::<Downloaded>();
        let mut downloaded = state.0.lock().expect("never poisoned");
        if let Some((update, bytes)) = downloaded.as_ref() {
            install(update, bytes).map_err(|e| Failure::Install.logged("installing the update", e))?;
            *downloaded = None;
        }
        Ok(())
    })
    .await
    .map_err(|e| Failure::Install.logged("installing the update", e))??;
    app.request_restart();
    Ok(())
}

fn install(update: &Update, bytes: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(target_os = "linux")]
    if tauri::utils::platform::bundle_type() == Some(BundleType::Rpm) {
        return install_rpm(bytes);
    }
    Ok(update.install(bytes)?)
}

/// The plugin installs an rpm with `rpm -U`, which Fedora's rpm refuses for a package without an rpm
/// signature, as ours are: their bytes were checked against the update's own signature on download.
#[cfg(target_os = "linux")]
fn install_rpm(bytes: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
    let file = tempfile::Builder::new().suffix(".rpm").tempfile()?;
    std::fs::write(file.path(), bytes)?;
    let status = std::process::Command::new("pkexec").args(["rpm", "-U", "--nosignature"]).arg(file.path()).status()?;
    if !status.success() {
        return Err(format!("pkexec rpm -U：{status}").into());
    }
    Ok(())
}
