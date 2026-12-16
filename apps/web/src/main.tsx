import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { Router } from "wouter";
import { App } from "./App";
import { followAccent, iconChanges } from "./app-icon";
import { loadAiMode } from "./ai";
import { app, desktopOs, inCard, loadServer, native, phoneApp } from "./api/http";
import { badgesHere } from "./remind-settings";
import { showBadge } from "./badge";
import { refuseStrayDrops } from "./attach";
import * as mobile from "./mobile";
import * as desktop from "./desktop";
import { loadMode } from "./local";
import { startLock } from "./lock";
import { NextTodo, invoke } from "./native";
import { loadAccounts } from "./accounts";
import { onAccountElsewhere } from "./session";
import { loadInstallKind, registerWorker } from "./updates";
import { ErrorBoundary } from "./ui/ErrorBoundary";
import { listenForFailures } from "./ui/failures";
import { preloadMarkdown } from "./ui/lazy-markdown";
import { limitBrowserMenu } from "./ui/menu";
import { ringsByKeys } from "./ui/focus";
import { watchPinches } from "./ui/swipe";
import { Tips } from "./ui/Root";
import { arrive } from "./reload";
import { restorePage } from "./views/Panel";
import { ReminderCard } from "./views/ReminderCard";
import "./index.css";
import { applyTheme, nativeLook, onThemeChange } from "./theme";
import { keepShown } from "./prefs";
import { language, onLanguageChange } from "./i18n";
import { paintWidget } from "./paint-widget";
import { measureTextScale } from "./text-scale";
import { followZoom } from "./zoom";
import { startSafety } from "./plugins/safety";

// What fails to load from here on, the app shows, not index.html.
document.documentElement.dataset.running = "";
listenForFailures();
arrive();
if (phoneApp) void NextTodo.setLanguage({ language });
if (app === "desktop" && !desktop.inReminderCard) void desktop.setLanguage(language);
keepShown();
applyTheme();
if (mobile.widgetsHere) mobile.paintWith(nativeLook, onThemeChange);
measureTextScale();
limitBrowserMenu();
refuseStrayDrops();
ringsByKeys();
watchPinches();
// The macOS app draws under the title bar, around the window's buttons.
if (app === "desktop" && desktopOs === "macOS") document.documentElement.classList.add("macos");
if (app === "desktop" && desktopOs === "Linux") document.documentElement.classList.add("linux");
if (desktop.windows10) document.documentElement.classList.add("windows10");
// Before any plugin's frame, which keeps the touch-action it finds as it is made (styles/base.css).
if (app === "android") document.documentElement.classList.add("android");
// The reminder card is drawn at its own size, which the app sizes its window by.
if (app === "desktop" && !desktop.inReminderCard) void followZoom();
if (desktop.inPanel) {
  document.documentElement.classList.add("in-panel");
  if (desktop.inWidget) {
    document.documentElement.classList.add("in-widget");
    paintWidget();
    desktop.reportUse();
    void desktop.followDock();
  }
  restorePage();
  // A sign-in in the main window, local mode's new session too, or its leaving the account to add
  // another, loads the panel and the widget again, whatever they show, for the server and session each
  // keeps in memory (api/http.ts) to be read anew.
  onAccountElsewhere(() => location.reload());
}
// Android's quick add card shows the app it is over around its sheet. The app icon follows the accent
// from the main window on a computer, there from start to end.
if (inCard) document.documentElement.classList.add("in-card");
else if (desktop.inReminderCard) document.documentElement.classList.add("in-reminder-card");
else if (iconChanges && !desktop.inPanel) followAccent();
// A number an installed web app was left with: the session, should there be one, shows it anew.
if (app === null && badgesHere) void showBadge(0);
// The app carries its files in the package; only the web app needs a service worker for offline use, and
// only as built: Vite serves the files in development. None where the page is not a secure context.
if (!native && import.meta.env.PROD && "serviceWorker" in navigator) void registerWorker();

/** What the app needs before it shows. */
async function start() {
  await Promise.all([loadServer(), loadMode(), loadAiMode(), loadAccounts(), loadInstallKind()]);
  if (app) await (phoneApp ? mobile : desktop).listen();
  // Locked by now if left long enough, for nothing of the app to show (docs/design.md#隐私锁).
  if (!phoneApp) startLock(app === "desktop" ? await invoke<number>("run_id") : undefined);
  await startSafety();
}

const root = createRoot(document.getElementById("app")!);
// The reminder card's page shows only what the app has on it: no account, data or sync of its own. It has
// no session to follow the account's language by, as the other windows do: it hears of it from them.
if (desktop.inReminderCard) {
  onLanguageChange(() => location.reload());
  root.render(
    <StrictMode>
      <ErrorBoundary>
        <Tips>
          <ReminderCard />
        </Tips>
      </ErrorBoundary>
    </StrictMode>,
  );
} else
  start().then(
    () => {
      root.render(
        <StrictMode>
          <ErrorBoundary>
            {/* The app page is in a folder of the website (docs/local/web.md): its paths are under it. */}
            <Router base={import.meta.env.BASE_URL.replace(/\/$/, "")}>
              <App />
            </Router>
          </ErrorBoundary>
        </StrictMode>,
      );
      preloadMarkdown();
    },
    // Not started, it shows the page a crash does, rather than nothing.
    (e: unknown) => {
      console.error(e);
      root.render(<ErrorBoundary error={e instanceof Error ? e : new Error(String(e))} />);
    },
  );
