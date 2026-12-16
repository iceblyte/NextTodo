// The apps' updates, from the server they are signed in to (docs/design/updates.md), or in local mode
// and connected to a desktop in it from the latest release (docs/local.md#更新), on GitHub or its
// mirror (`releases.ts`): on Android, newer builds of the web app downloaded for the next
// start and newer APKs offered to install; on the desktop, newer versions downloaded for the next
// start. On iOS, newer versions told of, to update in SideStore, always from GitHub (docs/ios.md#更新); on
// HarmonyOS the same, to install again with a sideloading tool (docs/harmonyos.md#更新).
// In a browser, the service worker's new version of the web app, which the page loads once downloaded.

import { getVersion } from "@tauri-apps/api/app";
// Not `native.ts`'s: these commands fail with a kind (`Failure` there), which `failureText` puts in words.
import { Channel, invoke } from "@tauri-apps/api/core";
import { useSyncExternalStore } from "react";
import { app, desktopOs, phoneApp, serverUrl } from "./api/http";
import { CapacitorHttp } from "./capacitor";
import { NextTodo } from "./native";
import { tr } from "./i18n";
import { GITHUB, keep, latestFile, mirrors, on, type Mirror } from "./releases";

/** What waits for the user: an APK to install, a version downloaded that a restart runs, or one to
 * update to in SideStore, or to install again with a sideloading tool. */
export type Pending = { kind: "apk"; version: string; url: string } | { kind: "restart"; version: string } | { kind: "sidestore"; version: string } | { kind: "sideload"; version: string } | null;

/** Why updates could not be had, as the apps say (`Failure` in apps/desktop/src-tauri/src/updates.rs,
 * `kind` in apps/android): the place they come from out of reach, nothing to be had there for now, or
 * a version downloaded that would not install. */
export type Failure = "offline" | "unavailable" | "install";

/** When and where updates were last looked for, and why that failed if it did; whether a newer build
 * of the web app has been downloaded, for the next start. */
type Checked = { at: number; failure: Failure | null; staged: boolean; server: boolean } | null;

/** A new version downloading: how much of it has come, when its size is known. */
type Progress = { version: string; percent: number | null } | null;

let pending: Pending = null;
let progress: Progress = null;
let lastChecked: Checked = null;
let staged = false;
const listeners = new Set<() => void>();
const subscribe = (f: () => void) => {
  listeners.add(f);
  return () => listeners.delete(f);
};
const told = () => {
  for (const f of listeners) f();
};

export const usePending = () => useSyncExternalStore(subscribe, () => pending);
export const useChecked = () => useSyncExternalStore(subscribe, () => lastChecked);
export const useChecking = () => useSyncExternalStore(subscribe, () => checking);
export const useProgress = () => useSyncExternalStore(subscribe, () => progress);

/** What `p` says, as the server's upgrade has it (docs/design/updates.md). */
export const progressText = (p: NonNullable<Progress>) =>
  p.percent === null ? tr("正在下载 {{version}}…", { version: p.version }) : tr("正在下载 {{version}}，{{v1}}%", { version: p.version, v1: p.percent });

const track = (p: Progress) => {
  progress = p;
  told();
};

/** How a Windows copy of the desktop app was installed: portable zip or Scoop (docs/desktop.md#更新).
 * Elsewhere it is the standard install. */
export type InstallKind = "standard" | "portable" | "scoop";

let installKind: InstallKind = "standard";

/** Whether the desktop app is portable or installed by Scoop. */
export const installKindNow = () => installKind;

/** Asks the desktop app how it was installed, before the first update check. */
export async function loadInstallKind() {
  if (app !== "desktop") return;
  installKind = await invoke<InstallKind>("install_kind").catch((e: unknown) => {
    console.warn("install kind not read", e);
    return "standard";
  });
}

/** In a browser, the service worker that keeps the web app for opening offline; none in the apps, nor
 * where the browser gives none (docs/web.md#经-http-打开). */
let worker: ServiceWorkerRegistration | null = null;
/** Its new version: downloading, or failed to download, which it tries again with the next check; and
 * whether it has taken over, for the page to load it. */
let download: "downloading" | "failed" | null = null;
let arrived = false;

export const useWorker = () => useSyncExternalStore(subscribe, () => !!worker);
export const useDownload = () => useSyncExternalStore(subscribe, () => download);
export const useArrived = () => useSyncExternalStore(subscribe, () => arrived);

/** Whether a version was kept for offline as the page opened, or since: the first to take over only keeps
 * this one, and its download is no news. Not the controller alone, which a hard reload leaves out. */
let kept = false;

/** Registers the service worker, and follows its new versions: each downloading, the one the browser found
 * as the page opened too, and each taking over, which the page then loads (App.tsx). Taking over goes by
 * the browser's own `controllerchange`: Workbox's guesses at it miss some, one after a failed download say.
 * A browser that refuses it, Firefox's private windows say, leaves the page without offline use. */
export async function registerWorker() {
  const sw = navigator.serviceWorker;
  const scope = new URL(import.meta.env.BASE_URL, location.origin).href;
  kept = !!sw.controller;
  sw.addEventListener("controllerchange", () => {
    if (kept) {
      arrived = true;
      told();
    }
    kept = true;
  });
  // Its own, there already, at once: registering waits for a download under way to end. Not that of a path
  // above, which this gives too.
  const r = await sw
    .getRegistration(scope)
    .then((had) => {
      const own = had?.scope === scope ? had : undefined;
      if (own?.active) kept = true;
      return own ?? sw.register(`${scope}sw.js`, { scope });
    })
    // eslint-disable-next-line no-restricted-syntax -- registered again as the page next opens; meanwhile only offline use is missing
    .catch((e: unknown) => console.warn("service worker not registered", e));
  if (!r) return;
  worker = r;
  told();
  r.addEventListener("updatefound", () => follow(r.installing));
  follow(r.installing);
}

const followed = new WeakSet<ServiceWorker>();

/** Tells of the new version `w` downloading, and of its download failing; not of the first. */
function follow(w: ServiceWorker | null) {
  if (!w || followed.has(w) || !kept) return;
  followed.add(w);
  download = "downloading";
  told();
  void installed(w).then((ok) => {
    download = ok ? null : "failed";
    told();
  });
}

/** Whether service worker `w` installed, once it has or has failed to. */
const installed = (w: ServiceWorker) =>
  new Promise<boolean>((done) => {
    const look = () => {
      if (w.state !== "installing") done(w.state !== "redundant");
    };
    w.addEventListener("statechange", look);
    look();
  });

/** Whether the user signed in is the `local` one of a device in local mode, this one or one connected
 * to (docs/local/lan.md), which has no updates to give: as the latest check was told. */
let local = false;

/** Where updates come from: the server signed in to, or the latest release (`GITHUB`). A server has no iOS app, and SideStore
 * knows one source only; nor a HarmonyOS one, nor a Linux one, too big for its image (docs/design/updates.md). */
const source = () =>
  local || app === "ios" || app === "harmony" || (app === "desktop" && (desktopOs === "Linux" || installKind !== "standard"))
    ? GITHUB
    : serverUrl();

/** The JSON at `url`, failing as `check` tells of it. */
async function fetchJson<T>(url: string): Promise<T> {
  const res = await fetch(url).catch((e) => Promise.reject(new Failed("offline", tr("{{url}}：{{e}}", { url, e }))));
  if (!res.ok) throw new Failed("unavailable", tr("{{url}}：{{status}}", { url, status: res.status }));
  return res.json();
}

/** The installed app's version, which on Android the web app's updates outgrow; null in a browser. */
export const appVersion = async () => (phoneApp ? (await NextTodo.appInfo()).version : app === "desktop" ? getVersion() : null);

/** How often to look again: the web app, Android's and a browser's, changes with nearly every release;
 * the desktop app is a download of a few MB. */
export const EVERY_MS = app === "android" || !app ? 3600_000 : 6 * 3600_000;
/** Where the checks below are of: another place starts afresh. */
let from = "";
let checked = 0;
let checking = false;
/** Whether a check was asked for while one was under way, after signing in to another server say. */
let again = false;

/** Looks for updates, unless it did lately and the user did not ask (`now`). One that fails, offline
 * say, is tried again the next time. With a desktop version downloaded already, it would only
 * download that again: the app still runs the one before. One check at a time, of one place: the app
 * has one web build and one version to install at a time, wherever they come from; one asked for
 * meanwhile comes after. */
export async function check({ local: signedInLocal, now = false }: { local: boolean; now?: boolean }) {
  if (!app && !worker) return;
  local = signedInLocal;
  if (checking) {
    again = true;
    return;
  }
  if (from !== source()) {
    from = source();
    checked = 0;
    staged = false;
    if (pending?.kind === "apk") set(null);
  }
  // Scoop updates the whole app itself: nothing to download or install here.
  if (app === "desktop" && installKind === "scoop") {
    lastChecked = { at: Date.now(), failure: null, staged: false, server: false };
    told();
    return;
  }
  if ((!now && Date.now() - checked < EVERY_MS) || pending?.kind === "restart") return;
  checking = true;
  told();
  // Each on its own: a web build that fails to download does not keep back an APK that fixes it. In
  // local mode the web app comes with the APK only.
  const web = () => (from === GITHUB ? [] : [NextTodo.updateWeb({ server: from }).then((r) => (staged ||= !!r.staged))]);
  const jobs: Promise<unknown>[] =
    app === "android" ? [...web(), checkApk(from)] : app === "ios" ? [checkSideStore()] : app === "harmony" ? [checkHarmony()] : app === "desktop" ? [checkDesktop(from)] : [checkWorker(worker!)];
  const failed = (await Promise.allSettled(jobs)).filter((r) => r.status === "rejected");
  checking = false;
  for (const f of failed) console.warn("update check failed", f.reason);
  if (!failed.length) checked = Date.now();
  lastChecked = { at: Date.now(), failure: failed.length ? failureOf(failed[0].reason) : null, staged, server: !!app && from !== GITHUB };
  told();
  if (again) {
    again = false;
    return check({ local });
  }
}

/** Offers the APK `of` gives when it is newer: by its native version, the web app updating by itself;
 * in local mode by its version, the APK carrying the web app and the server too. Nothing, should the
 * app have moved elsewhere meanwhile. A server gives it relative to its address. */
async function checkApk(of: string) {
  type Apk = { native: number; versionName: string; url: string };
  const apk = of === GITHUB ? await latestFile("android.json", fetchJson<Apk>) : await fetchJson<Apk>(`${of}/app/android.json`);
  const installed = await NextTodo.appInfo();
  const offered = of === GITHUB ? newer(apk.versionName, installed.version) : apk.native > installed.native;
  if (of !== source()) return;
  set(offered ? { kind: "apk", version: apk.versionName, url: new URL(apk.url, `${of}/`).href } : null);
}

/** Tells of the version SideStore's source in the latest release lists when it is newer: its only one. */
async function checkSideStore() {
  const listed = await latestFile("sidestore.json", fetchJson<{ apps: { versions: { version: string; buildVersion: string }[] }[] }>);
  const [{ version, buildVersion }] = listed.apps[0].versions;
  set(Number(buildVersion) > (await NextTodo.appInfo()).native ? { kind: "sidestore", version } : null);
}

/** Tells of the HarmonyOS app's version in the latest release when it is newer. By native HTTP: the
 * releases' downloads allow no other origin, and there no plugin takes the page's `fetch` over. */
async function checkHarmony() {
  const { version, versionCode } = await latestFile("harmony.json", async (url): Promise<{ version: string; versionCode: number }> => {
    const res = await CapacitorHttp.request({ url, method: "GET" }).catch((e) => Promise.reject(new Failed("offline", tr("{{url}}：{{e}}", { url, e }))));
    if (res.status !== 200) throw new Failed("unavailable", tr("{{url}}：{{status}}", { url, status: res.status }));
    return JSON.parse(res.data);
  });
  set(versionCode > (await NextTodo.appInfo()).native ? { kind: "sideload", version } : null);
}

/** Downloads the web app's new version when the service worker `r` has one, which takes over once
 * downloaded (`registerWorker`). */
async function checkWorker(r: ServiceWorkerRegistration) {
  await r.update().catch((e) => Promise.reject(new Failed("offline", String(e))));
  const next = r.installing;
  if (next && !(await installed(next))) throw new Failed("unavailable", "the new service worker did not install");
}

/** Downloads the desktop version `of` gives when it is newer: the latest release's from the place it
 * comes from faster. */
async function checkDesktop(of: string) {
  const from = of === GITHUB ? { releases: mirrors() } : { server: `${of}/app/desktop.json` };
  const downloading = new Channel(track);
  // Its messages may come after the answer.
  const got = await invoke<{ version: string | null; mirror: Mirror | null }>("update", { from, progress: downloading }).finally(() => ((downloading.onmessage = () => {}), track(null)));
  if (got.mirror) keep(got.mirror);
  if (got.version) set({ kind: "restart", version: got.version });
}

/** A failure of the page's own, with what went wrong for the console. */
class Failed extends Error {
  constructor(
    readonly code: Failure,
    message: string,
  ) {
    super(message);
  }
}

/** The kind of failure `e` is: the desktop app rejects with it, Android with it as the code. Others,
 * an answer that is no manifest say, mean nothing usable is there. */
function failureOf(e: unknown): Failure {
  const kind = typeof e === "string" ? e : (e as { code?: unknown } | null)?.code;
  return kind === "offline" || kind === "install" ? kind : "unavailable";
}

/** What the user is told of `f`, which made `doing` fail. */
export function failureText(doing: string, f: Failure) {
  const why = {
    offline: source() === GITHUB ? tr("无法连接 GitHub，请检查网络后重试") : tr("无法连接服务器，请检查网络后重试"),
    unavailable: tr("暂时无法获取新版本，请稍后重试"),
    install: tr("新版本无法安装，请从官网下载最新版本"),
  };
  return tr("{{doing}}失败：{{v1}}", { doing, v1: why[f] });
}

/** Whether version `a` (`0.1.150`) is newer than `b`. */
export function newer(a: string, b: string): boolean {
  const [x, y] = [a, b].map((v) => v.split(".").map(Number));
  const i = x.findIndex((n, i) => n !== y[i]);
  return i >= 0 && x[i] > (y[i] ?? -1);
}

/** Tells the listeners about a new update, or none any more; the same found again is not news. */
function set(p: Pending) {
  if (p?.kind === pending?.kind && p?.version === pending?.version) return;
  pending = p;
  told();
}

/** On Android, says the web app has started, so that a newly downloaded build is kept. */
export function started() {
  if (app === "android") void NextTodo.webReady();
}

/** Downloads the APK `apk` offers and opens the system installer, following the download
 * (`useProgress`) and saying what goes wrong. One of the latest release comes from the place it comes
 * from faster. */
export async function install({ version, url }: { version: string; url: string }, snack: (s: string) => void) {
  if (progress) return;
  const [first, then] = mirrors();
  const released = url.startsWith(GITHUB);
  track({ version, percent: null });
  const following = await NextTodo.addListener("installProgress", ({ percent }) => track({ version, percent: percent ?? null }));
  try {
    const got = await NextTodo.installApp(released ? { url: on(url, first), elsewhere: on(url, then) } : { url });
    if (released && got.elsewhere !== undefined) keep(got.elsewhere ? then : first);
    // The app may not install apps yet: the page that allows it has opened.
    if (!got.started) snack(tr("请允许 NextTodo 安装应用，然后重试"));
  } catch (e) {
    console.warn("new version not downloaded", e);
    snack(failureText(tr("下载新版本"), failureOf(e)));
  } finally {
    await following.remove();
    track(null);
  }
}

/** Starts the desktop app again, to run the version downloaded; says so when that fails. */
export const restart = (snack: (s: string) => void) =>
  invoke("restart").catch((e) => (console.warn("restart failed", e), snack(failureText(tr("重启"), failureOf(e)))));
