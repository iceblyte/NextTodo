# Download and install

NextTodo has Android, iOS, HarmonyOS, macOS, Windows and Linux apps, and without installing anything you can use the [web version](#web) in a browser. The download links below are always the latest version.

## Android

Requires Android 8.0 or later.

1. Open [NextTodo-android.apk](https://github.com/JunieXD/NextTodo/releases/latest/download/NextTodo-android.apk) in the phone's browser to download the installer.
2. Open it when it's downloaded. The first time you install an app downloaded by the browser, the system says it isn't allowed to install unknown apps: tap "Settings", turn on "Allow from this source", go back and install. The wording differs a little between brands.
3. Open NextTodo and [choose how to use it](./#modes).

### Reminders {#android-reminders}

For reminders on time:

1. Open the app's "Settings → Reminders" and allow "Notifications" as it asks; on Android 12, also "Exact reminders".
2. On Xiaomi, Redmi and other phones running HyperOS, also tap "Open settings" on the "Autostart and battery" row in "Settings → System", allow autostart, and set the battery saver to "No restrictions".

You can also adjust:

- **Sound and vibration**: tap "Open settings" on the "Sound and vibration" row in "Settings → Reminders".
- **Popping up at the top of the screen**: on HyperOS, go into the notification settings and turn on floating notifications for "Reminders".
- **Pop-up reminders**: with it on in "Settings → Reminders", a card pops up at the bottom of the screen on time; it needs "Display over other apps" (on HyperOS, floating windows).

<img src="../../../../docs/images/en/guide-reminders.webp" width="270" alt="Settings → Reminders, with Open settings on the right of the Sound and vibration row">

If notifications come without sound or a banner, the phone most likely made a newly installed app's notifications silent; see the [FAQ](./faq#silent).

### Home screen widgets {#android-widgets}

Long-press an empty spot on the home screen, choose "Widgets", find NextTodo and drag one onto the home screen. There are five:

- **Next**: lists what you can do, to check off right there; the + at the top right opens the add box with the keyboard. Offline, what you check off is kept and sent once online. It starts at 4×2 and can be resized by dragging its edges, down to 1 cell: under 3 cells tall each task takes one line without its folder, to fit more; taller, each takes two lines, the second with its folder. The settings can also show or hide folders whatever the size, see below.
- **Agenda**: tasks due in the 7 days from today, by day, overdue ones first; later times of repeating tasks are listed on their days too, marked "A later time". It's for looking: tap a task to open its details, the title "Agenda" to open the calendar.
- **Week**: pick a day to see what's due then; tap a circle to complete a task, + to add one on the day picked.
- **Timeline**: the week's tasks by the hour; tap an empty slot to add a task at that hour, a day at the top to open that day's timeline in the app.
- **Month**: what's due each day, by month, done tasks struck through; ‹ › go to the previous month and the next two, "Today" back to this month.

Next and Agenda can shrink to 1 cell, dropping the check circles and buttons when too small.

Widgets follow the app's accent color, and with "Tasks in folder colors" on, tasks take their folder's color. In the app's "Settings → Widgets" you can also set the background color, opacity, text color and size, the title bar, whether tasks name their folder ("Folders": Auto, Show, Hide), whether due dates are dates or days left ("Due date": by default following "Count down for every task" in "Appearance"), and whether Week starts today or on the first day of the week.

Each widget can show only some folders or tags, apart from Next in the app: tap it under "On the home screen" at the top of "Settings → Widgets" and tick them as in Next's filter. With just one folder picked and no tags, the widget's title is that folder's name (Month's title stays the month).

### Quick add {#android-quick-add}

To jot something down without opening the app, pop up the add box at the bottom of the screen:

- Long-press NextTodo's icon and choose "Quick add".
- Add the "Quick add" tile to the quick settings.
- Share text, images or files from another app to "NextTodo".
- Select text in another app and choose "Add to NextTodo" in the menu that pops up.

After sending, the add box closes and a line at the bottom tells you what happened: which folder it went in, "Sent to AI to add" for AI, or that it will be added later if it hasn't reached the server yet.

Gestures, a floating ball, a voice assistant or an automation tool can open the add box too, set by what the tool can do:

- **Where you can choose a shortcut**: choose NextTodo's "Quick add".
- **Where you can open a link**: open `nexttodo://add`. To fill in text, add `?text=what to remember` (URL-encoded, which most tools do for you), then tap send yourself.
- **Where you can only pick a page (Activity) of an app**: pick `cn.juniexd.nexttodo.QuickAddActivity`.

### Writing to the system calendar {#android-calendar}

Turn on "Add to system calendar" in "Settings → Plugins" and allow access to the calendar: open tasks with a due date then show in the phone's calendar, those with only a date as all-day events.

- **Which calendar**: by default a "NextTodo" calendar on this phone only, which is read-only. On Android, "Calendar written to" in "Settings → System" can switch to a Google, Xiaomi or other account's calendar; the events then sync to the cloud with the account, and an event changed or deleted there is written back from the task next time. On HarmonyOS it's this calendar only.
- **Following the tasks**: tasks done or deleted leave the calendar. Signing out or switching to a server deletes the events written.
- **No reminders**: NextTodo still sends those.

## iOS

Requires iOS 16.4 or later (iPhone 8 and later models).

NextTodo isn't on the App Store; install it with [SideStore](https://sidestore.io), which signs the app with your own Apple ID, at no cost and without jailbreaking.

1. Set up SideStore as its [installation guide](https://docs.sidestore.io/docs/installation/prerequisites) shows. It needs a computer once, and installs the LocalDevVPN it uses too.

   From then on, open LocalDevVPN first whenever SideStore installs, updates or refreshes apps.
2. Open SideStore on the iPhone, go to "Sources", tap +, and add this address:

   ```
   https://github.com/JunieXD/NextTodo/releases/latest/download/sidestore.json
   ```

3. Find NextTodo in this source and install it.
4. Open NextTodo and [choose how to use it](./#modes).

::: warning Refresh every 7 days
Apps signed with a free Apple ID expire after 7 days: they won't open until refreshed, but their data stays. SideStore refreshes them in the background; to be safe, open LocalDevVPN and SideStore every few days and tap "Refresh All" on "My Apps".

A free Apple ID can have only 3 apps signed this way at a time, SideStore itself being one.
:::

### Reminders {#ios-reminders}

The first time you set a reminder, the app asks to send notifications; tap "Allow". Notifications show on time even with the app closed; long-press one to mark the task done, or snooze it 15 minutes, 1 hour or 3 hours.

If you tapped "Don't Allow", tap "Allow" in the app's "Settings → Reminders" and turn on "Allow Notifications" in the system settings that open.

## HarmonyOS {#harmonyos}

Requires a phone or tablet on HarmonyOS 5 or later (HarmonyOS NEXT). Huawei phones on HarmonyOS 4 and earlier take the Android installer, see [Android](#android).

NextTodo isn't on Huawei's AppGallery: install it with a sideloading tool, which signs the app with your own Huawei account, at no cost.

1. Install a sideloading tool (such as Xiaobai Debug Assistant or Qingqi Installer) and sign in to your Huawei account as it explains.
2. As the tool explains, turn on developer mode and wireless debugging on the phone, and connect the tool to it.
3. Download [NextTodo-harmony.hap](https://github.com/JunieXD/NextTodo/releases/latest/download/NextTodo-harmony.hap) and install it with the tool.
4. Open NextTodo and [choose how to use it](./#modes).

::: warning Reinstall before the signature expires
Apps the tool signs expire: after 14 days with a Huawei account not verified with your real name, after 180 days with one that is. Before then, install it again with the same account in the tool; your data stays.
:::

### Reminders {#harmonyos-reminders}

HarmonyOS doesn't let sideloaded apps send reminders themselves, so NextTodo writes them into the system calendar. The first time you set a reminder, the app asks to read and write calendars: tap "Allow". Reminders go into a calendar named "NextTodo reminders", and the calendar notifies you on time, without the app running; tapping the notification opens the event in the calendar, and the notification has no "Done". If they're easy to miss, see the [FAQ](./faq#harmonyos-alerts).

### Home screen cards {#harmonyos-widgets}

Long-press the NextTodo icon on the home screen and add "Next", "Agenda", "Week", "Timeline" or "Month" from "Cards", as the Android [widgets](#android-widgets); set their look in the app's "Settings → Widgets".

## macOS

Requires macOS 14 or later.

1. Download the installer and double-click it:
   - Apple silicon (M1 and later): [NextTodo-macos-arm64.dmg](https://github.com/JunieXD/NextTodo/releases/latest/download/NextTodo-macos-arm64.dmg)
   - Intel: [NextTodo-macos-x64.dmg](https://github.com/JunieXD/NextTodo/releases/latest/download/NextTodo-macos-x64.dmg)

   Not sure which? Open the Apple menu at the top left → "About This Mac": a "Chip" row with something like Apple M1 means Apple silicon, a "Processor" row with Intel means Intel.
2. Drag NextTodo in the window into the "Applications" folder. Don't open it from that window, or the command line can't be installed later.
3. Open the "Applications" folder and double-click NextTodo. The first time, the system says it can't verify the developer:
   1. Click "Done" to close the message.
   2. Open "System Settings → Privacy & Security", find the note about NextTodo near the bottom, click "Open Anyway", and enter your login password.
   3. From then on it opens normally, without asking again.

   The message appears because NextTodo isn't notarized by Apple, which costs money; it doesn't mean anything is wrong with it.

4. [Choose how to use it](./#modes).

### Menu bar and mini window {#mac-menu-bar}

With the window closed, NextTodo stays in the menu bar, syncing and reminding; right-click the icon and choose "Quit" to quit.

Click its menu bar icon to pop up the mini window: it shows what's next, to check off tasks, quick add, and open a task's details to change them, all without opening the main window; the name at the top switches to "Agenda", "Week", "Month", "Timeline" or a folder.

- **Always on top**: click the pin at the top of the mini window, and it stays open as you switch to other apps, to copy from them and come back to add more; click it again to stop. It's still pinned the next time it pops up.
- **Icon opens the main window**: set "Clicking the menu bar icon" to "Open main window" in "Settings → System", and open the mini window with "Quick add" in the right-click menu.
- **Mini window shortcut**: set one in "Settings → System" to pop up the mini window from any app.
- **Start when you log in**: turn on "Launch at login" in "Settings → System".
- **Text too big or small**: pick an "Interface size" for the main window and the mini window in "Settings → Appearance".

### Desktop widgets {#desktop-widgets}

To keep Next, the calendar or a folder on the desktop, click "Add widget" in "Settings → Widgets" and choose "Next", "Agenda", "Week", "Month" or "Timeline"; up to 6, each showing its own.

- They can check off tasks and quick add too, and open a task's details in the widget (in the main window when the widget is very small); click the name at the top to switch views.
- Drag the top row to move one, its edges to resize it.
- To keep one above other windows, tick "Always on top" in its view menu.
- Their look is set in "Settings → Widgets": the background color, opacity, text color and size, whether tasks name their folder, and whether due dates are dates or days left.
- To show only some folders or tags, click the filter icon at its top, or its row in the settings. Each widget has its own, apart from Next in the main window; one showing a folder needs none.
- To remove one, click the remove button on its row in the settings, or choose "Remove this widget" at the end of its view menu.

## Windows

Requires Windows 10 or 11, x64. This fork ships Windows as a portable zip and a Scoop package, with no installer.

### Portable {#windows-portable}

1. Download the latest `nexttodo-v<version>-windows-x64.zip` from [portable-releases](https://github.com/iceblyte/portable-releases/releases) and unpack it.
2. Run `nexttodo-desktop.exe`. When "Windows protected your PC" appears, click "More info", then "Run anyway": the portable build isn't signed, which costs money.
3. All data (settings, local-mode data, reminders, caches and WebView2 data) stays in the `data\` folder beside the executable and nothing is written to the registry; delete the folder to uninstall. Requires the WebView2 Runtime (Windows 10/11 usually includes it).
4. Built-in "Check for updates" downloads new versions from portable-releases, verifies SHA-256, replaces the program files on restart and keeps `data`.
5. [Choose how to use it](./#modes).

### Scoop {#windows-scoop}

Run this in PowerShell:

```powershell
scoop bucket add iceblyte https://github.com/iceblyte/scoop-bucket
scoop install iceblyte/nexttodo
```

Data lives in `%USERPROFILE%\scoop\persist\nexttodo\data` (or your custom Scoop root); update with `scoop update nexttodo` and uninstall with `scoop uninstall nexttodo`. When installed by Scoop, the app's "Check for updates" only points to `scoop update nexttodo`, and Scoop's shim provides the `nexttodo` command.

### Tray and mini window {#windows-tray}

With the window closed, NextTodo stays in the tray at the bottom right of the taskbar, syncing and reminding; right-click the tray icon and choose "Quit" to quit. Click the tray icon to pop up the mini window, used as on [macOS](#mac-menu-bar).

- **Icon opens the main window**: set "Clicking the tray icon" to "Open main window" in "Settings → System".
- **Mini window shortcut, launch at login**: in "Settings → System" too.
- **Interface size**: in "Settings → Appearance" too.
- **Desktop widgets**: added in "Settings → Widgets" too; see [Desktop widgets](#desktop-widgets).

## Linux

For x86_64 computers there are three kinds of installer; pick one by distribution, and once it's installed, [choose how to use it](./#modes):

| Installer | Distributions |
| --- | --- |
| [deb](#linux-deb) | Ubuntu 22.04, Debian 12 or later, and distributions based on them |
| [rpm](#linux-rpm) | Fedora 38, openSUSE Tumbleweed or later |
| [AppImage](#linux-appimage) | Other distributions (such as Arch), with glibc 2.39 or later, which most released from 2024 on have |

ARM64 computers (such as UOS V25 and deepin 23) have the deb and the rpm: in the commands below, change `x64` in the file names to `arm64`. There's no AppImage for them.

::: warning Use one kind only
The AppImage's web component may be older than the system's, and after the deb or rpm, the AppImage can't read the data they left. On Fedora and openSUSE please use the rpm: there the AppImage can't reach HTTPS servers.
:::

### deb {#linux-deb}

Download [NextTodo-linux-x64.deb](https://github.com/JunieXD/NextTodo/releases/latest/download/NextTodo-linux-x64.deb), open a terminal in the download folder, and run:

```sh
sudo apt install ./NextTodo-linux-x64.deb
```

Then open NextTodo from the app list. To uninstall, run `sudo apt remove next-todo`.

### rpm {#linux-rpm}

Download [NextTodo-linux-x64.rpm](https://github.com/JunieXD/NextTodo/releases/latest/download/NextTodo-linux-x64.rpm), open a terminal in the download folder, and run, by distribution:

::: code-group

```sh [Fedora]
sudo dnf install ./NextTodo-linux-x64.rpm
```

```sh [openSUSE]
sudo zypper install --allow-unsigned-rpm ./NextTodo-linux-x64.rpm
```

:::

Then open NextTodo from the app list. To uninstall, run `sudo dnf remove next-todo` or `sudo zypper remove next-todo`.

### AppImage {#linux-appimage}

Download [NextTodo-linux-x64.AppImage](https://github.com/JunieXD/NextTodo/releases/latest/download/NextTodo-linux-x64.AppImage), put it in a folder it will stay in (such as `~/Applications`), open a terminal there, and run:

```sh
chmod +x NextTodo-linux-x64.AppImage
./NextTodo-linux-x64.AppImage
```

From then on, double-click it to open it. It needs no installing: deleting the file uninstalls it.

### Tray {#linux-tray}

With the window closed, NextTodo stays in the system tray, syncing and reminding. Click the tray icon for its menu:

- "Quick add" pops up the mini window, used as on [macOS](#mac-menu-bar).
- "Open NextTodo" brings back the main window.
- "Quit" quits.

Ubuntu and KDE show the tray icon as they are; Fedora and other plain GNOME need the "AppIndicator and KStatusNotifierItem Support" extension first, and without it, opening NextTodo again also brings back the main window.

- **Start when you log in**: turn on "Launch at login" in "Settings → System". If you moved the AppImage, open NextTodo from the new place, then turn "Launch at login" off and on again.
- **Interface size**: in "Settings → Appearance" too.

Linux has no mini window shortcut or desktop widgets.

## Web

With no app and no server, open the [app page](https://juniexd.github.io/NextTodo/app/) and start; it's also a way to try NextTodo first.

- The data stays in that browser, doesn't sync with other devices, and goes if the browser's data is cleared, so back it up now and then in "Settings → Local mode".
- On a phone, added to the home screen, it opens with a tap, offline too; the page says how to add it in your browser.
- Pages opened inside WeChat or QQ lose their data when the app clears its cache: tap "⋯" at the top right to open it in a browser.

Connected to a server, open the server's address in a browser and sign in. This web version can be installed as a window of its own: in Chrome and Edge, click the "Install" icon on the right of the address bar; in Safari on iPhone and iPad, tap "Share → Add to Home Screen".

The web version doesn't pop up reminders; use the app for those.

## Updates

The Android and computer apps check for updates themselves:

- **Connected to a server**: the app updates from the server, following it as it upgrades. Android usually updates only the interface part, taking effect the next time it opens, and tells you when a new installer is needed; computers download in the background and ask you to "Restart".
- **Used on the device**: the app updates from GitHub (from a mirror in China when GitHub is slow) and tells you of a new version: on Android, tap "Download and install" for each new installer; computers download in the background and ask you to "Restart" too.

The Linux app updates from GitHub either way (from the same mirror when GitHub is slow). The deb and rpm ask for the administrator password to install when you click "Restart"; the AppImage replaces its own file, so its folder must be writable.

The iOS app can't update itself: it tells you of a new version, to update on SideStore's "My Apps". The HarmonyOS app only tells you too: download the new installer and install it again with the same tool and account; your data stays.

The app page and the web version opened over HTTPS check for new versions themselves and download them in the background, saying "Downloading the new version; the page reloads when it's done" at the bottom; once done, they reload after you leave the input box, close dialogs and your changes are saved. Added to the home screen, they do the same. The web version opened over [plain HTTP](./server#http) is the new version as soon as you refresh.

The version is in "Settings → About":

- Tap "App version" ("Web version" on the app page and the web version over HTTPS) to check for updates now; the result shows below it, including when the server or GitHub can't be reached.
- Android connected to a server rarely needs a new installer, so the installer's version is often older than the app version. When they differ, the installer's is written below "App version" too.
