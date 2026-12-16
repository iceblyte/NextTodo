//! The desktop app, for macOS and Windows: the web app in a window that closing only hides, a menu
//! bar or tray icon and a global shortcut for the panel, the desktop widget, reminders while
//! it runs, updates, the server inside it for local mode, and the command line it carries. See
//! docs/desktop.md.

#[cfg(not(target_os = "linux"))]
mod app_icon;
mod attachments;
mod card;
mod certificate;
mod cli;
#[cfg(not(target_os = "linux"))]
mod clipboard;
mod frame;
mod install;
mod lan;
mod language;
mod local;
mod main_window;
mod panel;
#[cfg(windows)]
mod portable_update;
#[cfg(target_os = "linux")]
mod proxy;
mod reminders;
mod reveal;
mod safety;
mod seen;
mod shortcut;
mod startup;
mod tray_click;
mod updates;
mod widget;

use std::io::IsTerminal;
use std::sync::atomic::{AtomicBool, Ordering};

use nexttodo_core::tr;
#[cfg(target_os = "macos")]
use tauri::ActivationPolicy;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::webview::NewWindowResponse;
use tauri::{AppHandle, Emitter, Manager, RunEvent, Runtime, WebviewUrl, WebviewWindowBuilder, WindowEvent};
#[cfg(not(windows))]
use tauri_plugin_autostart::MacosLauncher;
#[cfg(windows)]
use tauri_plugin_deep_link::DeepLinkExt;
use tauri_plugin_global_shortcut::ShortcutState;
#[cfg(not(windows))]
use tauri_plugin_notification::{Action, ActionType, NotificationExt};
use tracing_subscriber::EnvFilter;

/// Started at login: in the menu bar only, without the window.
const HIDDEN: &str = "--hidden";

/// The menu bar or tray icon.
pub(crate) const TRAY: &str = "tray";

/// Double-clicked, which only Windows reports, as its second press: the release that ends it is no click.
/// Cleared by the next press too, should that release have come off the icon.
static DOUBLE: AtomicBool = AtomicBool::new(false);

fn show(app: &AppHandle) {
    // Started at login in the menu bar only, the app takes its place in the Dock with the window.
    #[cfg(target_os = "macos")]
    let _ = app.set_activation_policy(ActivationPolicy::Regular);
    let window = app.get_webview_window("main").expect("the main window is in tauri.conf.json");
    // Nothing to do about a window that the system won't show.
    let _ = seen::show(&window).and_then(|()| window.unminimize()).and_then(|()| window.set_focus());
}

/// The webview window that `window` of a window event is: every window here is one.
fn webview(window: &tauri::Window) -> tauri::WebviewWindow {
    window.get_webview_window(window.label()).expect("every window is a webview window")
}

/// What every window has. Links that would open a new window, like those in descriptions, open in the
/// default browser or mail app instead; `webcal:` ones in the calendar app, to subscribe to
/// (docs/design/ical.md). WebView2's arguments, the same for all as it requires: Tauri's own, timers
/// going on in a hidden window (src/seen.rs), and all the windows' pages in one process (docs/desktop.md#窗口和图标).
/// And on Windows 10, its page is told so.
fn common<R: Runtime, M: Manager<R>>(builder: WebviewWindowBuilder<'_, R, M>) -> WebviewWindowBuilder<'_, R, M> {
    let builder = if windows_10() { builder.initialization_script("window.nexttodoWindows10 = true;") } else { builder };
    builder
        .on_new_window(|url, _| {
            // The page decides which links open, and asks first for those to other apps (docs/ui.md#其他);
            // nothing to do about one the system won't open.
            let _ = open::that_detached(url.as_str());
            NewWindowResponse::Deny
        })
        .additional_browser_args(
            "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --disable-background-timer-throttling --process-per-site",
        )
}

/// Whether this is Windows 10, which rounds no window's corners, as 11 does (docs/desktop.md#菜单栏小窗), and
/// has no material for the desktop to show through in (docs/ui/themes.md#玻璃): a build before 11's first.
pub fn windows_10() -> bool {
    #[cfg(windows)]
    {
        static TEN: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *TEN.get_or_init(|| {
            let build = windows_registry::LOCAL_MACHINE
                .open(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion")
                .and_then(|k| k.get_string("CurrentBuildNumber"));
            build.ok().and_then(|b| b.parse::<u32>().ok()).is_some_and(|b| b < 22000)
        })
    }
    #[cfg(not(windows))]
    false
}

/// The main window of tauri.conf.json, where it is left to be made here, for what every window has; at `page` of the
/// web app, if given.
fn window(app: &AppHandle, page: Option<String>) -> tauri::Result<()> {
    let mut config = app.config().app.windows.iter().find(|w| w.label == "main").expect("the main window is in tauri.conf.json").clone();
    if let Some(page) = page {
        config.url = WebviewUrl::App(page.into());
    }
    // Clear, for the desktop to show through in the glass theme where the system has a material for it
    // (docs/ui/themes.md#玻璃); the page paints it otherwise.
    config.transparent = cfg!(any(target_os = "macos", target_os = "windows"));
    let window = common(WebviewWindowBuilder::from_config(app, &config)?).build()?;
    #[cfg(windows)]
    reveal::tell_dropped_paths(&window)?;
    if let Err(e) = main_window::restore(&window) {
        tracing::warn!("main window not put where it was left: {e}");
    }
    Ok(())
}

/// Writes `value` to `file` whole, then puts it in its place: a write cut short leaves the last one as it was.
fn write_json(file: &std::path::Path, value: &impl serde::Serialize) -> std::io::Result<()> {
    let part = file.with_extension("json.part");
    std::fs::create_dir_all(file.parent().expect("in a directory"))?;
    std::fs::write(&part, serde_json::to_vec(value).expect("plain data"))?;
    std::fs::rename(&part, file)
}

/// The main window, at `path` of the web app: for the panel, a task or what it shows; for a
/// reminder, its task.
#[tauri::command]
fn open_main(app: AppHandle, path: String) {
    show(&app);
    let _ = app.emit_to("main", "open", path);
    let _ = seen::hide(&app.get_webview_window(panel::LABEL).expect("made as the app starts"));
}

/// The main window at `path` in front of the other windows, the focus left with the app in use, for a plugin's
/// notification asking to (docs/design/plugins.md#运行). On the main thread, where the windows are.
#[cfg(not(target_os = "linux"))]
fn bring_main(app: &AppHandle, path: String) {
    let handle = app.clone();
    let brought = app.run_on_main_thread(move || {
        if let Err(e) = bring(&handle, path) {
            tracing::warn!("main window not brought to the front: {e}");
        }
    });
    if let Err(e) = brought {
        tracing::warn!("main window not brought to the front: {e}");
    }
}

/// Shows the main window in front of the other windows as `show` does, but for the focus, which `set_focus` takes by
/// force; its page goes to `path` unless something is typed or asked there (desktop.ts). Not over something full
/// screen, which the reminder card holds back for too, nor while a window of the app has the focus: the user is at
/// the app already, and the panel, say, would close on them. macOS orders it front without making the app active.
/// On Windows tao shows a hidden one, keeping track of it, and Windows leaves the focus with the app in use as for any
/// window come up from behind; Win32 restores and raises it, without activating it as tao's restore and its flags do.
#[cfg(not(target_os = "linux"))]
fn bring(app: &AppHandle, path: String) -> Result<(), Box<dyn std::error::Error>> {
    if card::busy() || in_use() {
        return Ok(());
    }
    app.emit_to("main", "bring", path)?;
    let window = &app.get_webview_window("main").expect("the main window is in tauri.conf.json");
    // In the Dock with the window, as `show` has it.
    #[cfg(target_os = "macos")]
    app.set_activation_policy(ActivationPolicy::Regular)?;
    seen::show(window)?;
    #[cfg(target_os = "macos")]
    {
        window.unminimize()?;
        if let Some(ns) = widget::ns_window(window) {
            ns.orderFrontRegardless();
        }
    }
    #[cfg(windows)]
    raise(window.hwnd()?, window.is_minimized()?)?;
    Ok(())
}

/// Whether a window of the app has the focus, the panel say, as AppKit has it: tao says yes for the reminder card, which
/// can't have it (card.rs).
#[cfg(target_os = "macos")]
fn in_use() -> bool {
    objc2_app_kit::NSApplication::sharedApplication(objc2::MainThreadMarker::new().expect("on the main thread")).keyWindow().is_some()
}

/// Whether a window of the app has the focus, the panel say, as Windows has it: tao says no while the page has it, in a
/// window of the web view's own.
#[cfg(windows)]
#[expect(unsafe_code, reason = "the windows crate marks every Win32 call unsafe; these take a handle and write a number")]
fn in_use() -> bool {
    use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
    let mut process = 0;
    // SAFETY: the window in front, null when none, for which the call only finds no process; it writes the number.
    unsafe { GetWindowThreadProcessId(GetForegroundWindow(), Some(&raw mut process)) };
    process == std::process::id()
}

/// Restores `window` if `minimized`, and puts it above the other windows but those on top of all, by Win32.
#[cfg(windows)]
#[expect(unsafe_code, reason = "the windows crate marks every Win32 call unsafe; these take a handle and flags")]
fn raise(window: windows::Win32::Foundation::HWND, minimized: bool) -> windows::core::Result<()> {
    use windows::Win32::UI::WindowsAndMessaging::{
        HWND_NOTOPMOST, HWND_TOPMOST, SW_SHOWNOACTIVATE, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SetWindowPos, ShowWindow,
    };
    if minimized {
        // SAFETY: a window handle, which, gone meanwhile, only makes the call fail; it returns whether the window was
        // visible before, nothing to check.
        let _ = unsafe { ShowWindow(window, SW_SHOWNOACTIVATE) };
    }
    // On top of all and back again: the way to the top of the others without being activated.
    for after in [HWND_TOPMOST, HWND_NOTOPMOST] {
        // SAFETY: as above.
        unsafe { SetWindowPos(window, Some(after), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE) }?;
    }
    Ok(())
}

/// This run of the app, as the time a page first asked: with the privacy lock on, the pages lock once
/// a run (docs/design.md#隐私锁).
static RUN: std::sync::LazyLock<u64> =
    std::sync::LazyLock::new(|| std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).expect("after 1970").as_millis() as u64);

#[tauri::command]
fn run_id() -> u64 {
    *RUN
}

/// The computer's name, which tells it apart among the user's devices (docs/design.md#远程锁定和解锁);
/// none where it can't be read.
#[tauri::command]
fn computer_name() -> Option<String> {
    // The name the user gave it, not the network's.
    #[cfg(target_os = "macos")]
    let name =
        std::process::Command::new("scutil").args(["--get", "ComputerName"]).output().ok().and_then(|o| String::from_utf8(o.stdout).ok());
    #[cfg(windows)]
    let name = std::env::var("COMPUTERNAME").ok();
    #[cfg(target_os = "linux")]
    let name = std::fs::read_to_string("/etc/hostname").ok();
    name.map(|n| n.trim().to_owned()).filter(|n| !n.is_empty())
}

/// On Windows reminders open their task, and the plugins' notifications their page, by a link
/// (`reminders::page_of`): the page of the web app it opens.
#[cfg(windows)]
fn linked(urls: &[tauri::Url]) -> Option<String> {
    urls.first().map(reminders::page_of)
}

/// The tray's menu, in the language spoken; first, while `waiting` reminders on the card are not handled,
/// the way back to it (docs/desktop.md#弹窗提醒).
fn menu(app: &AppHandle, waiting: usize) -> tauri::Result<Menu<tauri::Wry>> {
    let add = MenuItem::with_id(app, "add", tr!("快速添加"), true, None::<&str>)?;
    let open = MenuItem::with_id(app, "open", tr!("打开 NextTodo"), true, None::<&str>)?;
    let lock = MenuItem::with_id(app, "lock", tr!("锁定"), true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", tr!("退出"), true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let menu = Menu::with_items(app, &[&add, &open, &lock, &separator, &quit])?;
    if waiting > 0 {
        let cards = MenuItem::with_id(app, "cards", tr!("查看提醒（{{count}}）", count = waiting), true, None::<&str>)?;
        menu.prepend_items(&[&cards, &PredefinedMenuItem::separator(app)?])?;
    }
    Ok(menu)
}

/// The reminders' button, in the language spoken; a click on a reminder, or on it, opens its task.
#[cfg(not(windows))]
fn actions(app: &AppHandle) -> tauri_plugin_notification::Result<()> {
    let open = Action::builder(reminders::OPEN, tr!("打开")).build();
    app.notification().register_action_types(vec![ActionType::builder(reminders::KIND).actions(vec![open]).build()])
}

/// Puts the tray's menu and tooltip and the reminders' button in the language spoken, as it changes. The
/// page can say its language before the tray is made, as making the windows pumps messages; it's made in it
/// then.
fn worded(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    card::mark(app, reminders::waiting(app))?;
    #[cfg(not(windows))]
    actions(app)?;
    Ok(())
}

fn tray(app: &AppHandle) -> tauri::Result<()> {
    // macOS tints a one-colour image to suit the menu bar; the Windows and Linux trays show the app icon.
    #[cfg(target_os = "macos")]
    let icon = tauri::include_image!("icons/tray.png");
    #[cfg(not(target_os = "macos"))]
    let icon = app.default_window_icon().expect("tauri.conf.json has the app icon").clone();
    TrayIconBuilder::with_id(TRAY)
        .icon_templated(icon)
        .tooltip("NextTodo")
        .menu(&menu(app, 0)?)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "add" => panel::open(app),
            "open" => show(app),
            "cards" => reminders::show_cards(app),
            // The page locks, or opens the privacy lock's settings when there is none.
            "lock" => {
                let _ = app.emit_to("main", "lock", ());
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            let app = tray.app_handle();
            match event {
                TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Down, .. } => {
                    DOUBLE.store(false, Ordering::Relaxed)
                }
                TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. }
                    if !DOUBLE.swap(false, Ordering::Relaxed) =>
                {
                    // Reminders on the card closed with ×, it shows them first.
                    if reminders::cards_away(app) {
                        reminders::show_cards(app)
                    } else if tray_click::opens_main(app) {
                        show(app)
                    } else {
                        panel::clicked(app)
                    }
                }
                TrayIconEvent::DoubleClick { button: MouseButton::Left, .. } => {
                    DOUBLE.store(true, Ordering::Relaxed);
                    panel::hide_panel(app.clone());
                    show(app);
                }
                _ => {}
            }
        })
        .build(app)?;
    Ok(())
}

pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .with_writer(std::io::stderr)
        .with_ansi(std::io::stderr().is_terminal())
        .init();
    // Making the windows as the app starts pumps messages, which can bring the app started anew before the
    // main window is there; the app shows it once made, unless started at login.
    let builder = tauri::Builder::default().plugin(tauri_plugin_single_instance::init(|app, _, _| {
        if app.get_webview_window("main").is_some() {
            show(app);
        }
    }));
    // After the single instance, which hands it the links the app is started anew with.
    #[cfg(windows)]
    let builder = builder.plugin(tauri_plugin_deep_link::init());
    #[cfg(not(windows))]
    let builder = builder.plugin(tauri_plugin_notification::init());
    #[cfg(not(target_os = "linux"))]
    let builder = builder.manage(clipboard::Marked::default());
    // A page whose renderer went loads again, as it would without this.
    #[cfg(target_os = "macos")]
    let builder = builder.on_web_content_process_terminate(|webview| {
        safety::gone(webview.app_handle(), webview.label());
        if let Err(e) = webview.reload() {
            tracing::warn!("reloading a page whose renderer went: {e}");
        }
    });
    // Windows starts at login from a Startup shortcut (src/startup.rs), without writing the registry.
    #[cfg(not(windows))]
    let builder = builder.plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, Some(vec![HIDDEN])));
    builder
        .plugin(tauri_plugin_http::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                // The panel's, the only one.
                .with_handler(|app, _, event| {
                    if event.state == ShortcutState::Pressed {
                        panel::toggle(app);
                    }
                })
                .build(),
        )
        .manage(reminders::Reminders::default())
        .manage(updates::Downloaded::default())
        .manage(local::Server::default())
        .manage(panel::Hidden::default())
        .manage(attachments::Watching::default())
        .invoke_handler(tauri::generate_handler![
            open_main,
            run_id,
            computer_name,
            panel::hide_panel,
            panel::panel_pinned,
            panel::pin_panel,
            #[cfg(not(target_os = "linux"))]
            clipboard::clipboard_mark,
            #[cfg(not(target_os = "linux"))]
            clipboard::clipboard_offer,
            #[cfg(target_os = "macos")]
            clipboard::clipboard_text,
            reminders::set_reminders,
            reminders::clear_reminders,
            reminders::reminder_cards,
            reminders::place_card,
            reminders::close_card,
            reminders::dismiss_card,
            reminders::complete_card,
            reminders::snooze_card,
            reminders::open_card,
            reminders::dismiss_notice,
            reminders::open_notice,
            reminders::tap_notice,
            language::set_language,
            updates::update,
            updates::restart,
            #[cfg(target_os = "linux")]
            proxy::desktop_proxy,
            certificate::certificate_invalid,
            local::local_mode,
            local::set_local_mode,
            local::start_local,
            local::backup_local,
            local::prepare_restore,
            local::commit_restore,
            lan::lan,
            lan::switch_lan,
            lan::set_lan_port,
            lan::pairing_code,
            attachments::open_attachment,
            attachments::read_opened,
            attachments::saved_back,
            attachments::stop_saving_back,
            attachments::reveal_opened,
            attachments::listening_for_opened,
            attachments::save_attachment,
            reveal::pick_paths,
            reveal::reveal,
            #[cfg(target_os = "macos")]
            reveal::dragged_paths,
            safety::watch_page,
            safety::stuck_pages,
            cli::cli_status,
            cli::install_cli,
            install::install_kind,
            startup::startup_status,
            startup::set_startup,
            shortcut::shortcut,
            shortcut::set_shortcut,
            shortcut::pause_shortcut,
            #[cfg(not(target_os = "linux"))]
            app_icon::app_icon,
            #[cfg(not(target_os = "linux"))]
            app_icon::set_app_icon,
            tray_click::tray_opens_main,
            tray_click::set_tray_opens_main,
            widget::widgets,
            widget::add_widget,
            widget::remove_widget,
            widget::close_widget,
            widget::pin_widget,
            widget::widget_pinned,
            widget::dock_widgets,
            widget::widget_in_use,
            widget::widget_dock
        ])
        .setup(|app| {
            attachments::start(app.handle());
            #[cfg(windows)]
            {
                let handle = app.handle().clone();
                tauri::async_runtime::spawn_blocking(move || startup::refresh(&handle));
            }
            // An AppImage brings a new command line with an update: the copy installed follows.
            #[cfg(target_os = "linux")]
            if app.env().appimage.is_some() {
                let handle = app.handle().clone();
                tauri::async_runtime::spawn_blocking(move || cli::refresh(&handle));
            }
            // On Windows the page of the link the app is started with.
            #[cfg(windows)]
            let start = app.deep_link().get_current()?.as_deref().and_then(linked);
            #[cfg(not(windows))]
            let start = None;
            language::start(app.handle());
            reminders::load(app.handle());
            safety::start(app.handle())?;
            window(app.handle(), start)?;
            panel::build(app.handle())?;
            // Both are made hidden, which their pages are not told.
            #[cfg(windows)]
            for label in ["main", panel::LABEL] {
                seen::tell(&app.get_webview_window(label).expect("just made"))?;
            }
            widget::start(app.handle());
            tray(app.handle())?;
            // A click on a reminder, or on its button, opens its task; on a daily digest, 接下来.
            #[cfg(not(windows))]
            {
                actions(app.handle())?;
                let handle = app.handle().clone();
                app.notification().on_action(move |action| {
                    if !matches!(action.action_id(), "tap" | reminders::OPEN) {
                        return;
                    }
                    // A plugin's notification opens its page.
                    if let Some(page) = action.notification().and_then(|n| n.extra().get("page")).and_then(|p| p.as_str()) {
                        open_main(handle.clone(), page.to_owned());
                        return;
                    }
                    let task = action.notification().and_then(|n| n.extra().get("task")).and_then(|t| t.as_str());
                    reminders::opened(&handle, task);
                    open_main(handle.clone(), reminders::page(task));
                })?;
            }
            // On Windows by its link, which the app started anew hands over. Not before both windows
            // `open_main` uses are made: making one pumps messages, which may bring a link.
            #[cfg(windows)]
            {
                let handle = app.handle().clone();
                app.deep_link().on_open_url(move |event| {
                    let urls = event.urls();
                    reminders::opened(&handle, urls.first().and_then(reminders::task_of));
                    if let Some(page) = linked(&urls) {
                        open_main(handle.clone(), page);
                    }
                });
            }
            // One that can't be read does nothing, and the settings tell.
            let _ = shortcut::register(app.handle());
            reminders::start(app.handle().clone());
            if std::env::args().any(|a| a == HIDDEN) {
                #[cfg(target_os = "macos")]
                app.set_activation_policy(ActivationPolicy::Accessory);
                #[cfg(windows)]
                reminders::tell_started_hidden(app.handle());
            } else {
                show(app.handle());
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() == "main" && matches!(event, WindowEvent::Moved(_) | WindowEvent::Resized(_)) {
                main_window::moved(window);
            }
            match event {
                // Closing a window keeps the app in the menu bar or tray, syncing and reminding. The widget,
                // closed in the settings, stays.
                WindowEvent::CloseRequested { api, .. } => {
                    api.prevent_close();
                    if !widget::is_widget(window.label()) {
                        let _ = seen::hide(&webview(window));
                    }
                }
                WindowEvent::Moved(_) | WindowEvent::Resized(_) if widget::is_widget(window.label()) => widget::moved(window),
                WindowEvent::Focused(false) if window.label() == panel::LABEL => panel::blurred(window),
                WindowEvent::Focused(true) => {
                    #[cfg(not(target_os = "linux"))]
                    panel::focused(window);
                    local::focused(window.app_handle());
                }
                #[cfg(windows)]
                WindowEvent::Resized(_) => {
                    if let Err(e) = seen::tell(&webview(window)) {
                        tracing::warn!("telling the page whether it is in sight: {e}");
                    }
                }
                _ => {}
            }
        })
        .build({
            let mut context = tauri::generate_context!();
            // Windows builds are portable or installed by Scoop (which keeps `data` in its persist
            // directory through a junction): everything stays in `data` beside the executable.
            #[cfg(windows)]
            {
                context.config_mut().app.app_directories_override =
                    Some(tauri::utils::config::AppDirectoriesOverride::Root("./data".into()));
            }
            context
        })
        .expect("the app starts")
        .run(|app, event| match event {
            // Once the main window and the tray are there, and after a development build has put the default
            // icon in the Dock.
            #[cfg(not(target_os = "linux"))]
            RunEvent::Ready => app_icon::start(app),
            // Clicking the Dock icon brings the window back.
            #[cfg(target_os = "macos")]
            RunEvent::Reopen { .. } => show(app),
            // Unless something else has the server just then, which a goodbye is not worth waiting for.
            RunEvent::Exit => {
                if let Ok(mut running) = app.state::<local::Server>().0.try_lock() {
                    running.lan.withdraw();
                }
            }
            _ => {}
        });
}
