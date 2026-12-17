<div align="center">
  <img src="apps/web/public/icon.svg" width="88" alt="">
  <h1>NextTodo</h1>
  <p><strong>Know what comes first, focus on now</strong></p>
  <p>A to-do app built around what comes before what. Use it on one device, or run your own server and sync everywhere</p>
  <p><a href="https://juniexd.github.io/NextTodo/en/">Website</a> · <a href="https://juniexd.github.io/NextTodo/app/">Try online</a> · <a href="https://juniexd.github.io/NextTodo/en/guide/">Get started</a> · <a href="https://github.com/JunieXD/NextTodo/releases/latest">Download</a> · <a href="README.md">简体中文</a></p>
  <p>
    <a href="https://github.com/JunieXD/NextTodo/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/JunieXD/NextTodo?label=release&color=2E8E6C"></a>
    <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-2E8E6C"></a>
    <img alt="Web, Android, iOS, HarmonyOS, macOS, Windows, Linux" src="https://img.shields.io/badge/platforms-Web%20%C2%B7%20Android%20%C2%B7%20iOS%20%C2%B7%20HarmonyOS%20%C2%B7%20macOS%20%C2%B7%20Windows%20%C2%B7%20Linux-2E8E6C">
  </p>
</div>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/en/desktop-dark.webp">
  <img src="docs/images/en/desktop-light.webp" alt="Next and a task's details on a computer">
</picture>

<p align="center">
  <a href="https://www.bilibili.com/video/BV1adW76wEpD"><img src="docs/images/video-cover.webp" width="640" alt="Video: see only what you can do now"></a>
  <br>
  <a href="https://www.bilibili.com/video/BV1adW76wEpD">▶ Watch the introduction on Bilibili (2 minutes, in Chinese)</a>
</p>

## About

Tasks can depend on one another, forming a directed acyclic graph. From it NextTodo works out each task's state: one whose prerequisites have all ended (done or dropped) and whose start time has come can be started; the rest wait. The home page always lists what you can do now; finish one, and the follow-ups it unlocks appear right away.

The app can work on its own device, with no server or account, and sync between devices through a cloud drive. Or it can connect to a server you run yourself, syncing the web, Android, iOS, HarmonyOS, macOS, Windows and Linux in real time, and still working offline. Agents can manage all your tasks through the command line and MCP; every change is recorded and can be undone.

## Features

- **Only what you can do now**: Next lists the tasks you can start; finish one, and the tasks it unlocks show up.
- **Order at a glance**: a folder's tasks are listed in order, with a rail on the left drawing the dependencies; in the graph, draw lines to add more.
- **Folders and tags**: nest folders as deep as you like to keep projects apart; tags sort and filter tasks across folders.
- **Due dates, repeats and reminders**: set start and due times, repeats (by the lunar calendar and official workdays too) and several reminders, with a notification on time.
- **Calendar**: your schedule by month, by week or as a timeline, with lunar dates, festivals, days off and made-up workdays.
- **Shared folders**: share a folder to split up a project, and assign tasks to people; everyone sees only what's theirs.
- **AI**: hand a long note you jotted down to a model you set up, and it turns it into tasks in order.
- **Agents**: agents manage all your tasks through the command line, MCP and the HTTP API.
- **Plugins**: add plugins such as a Pomodoro timer or habits as you need them, or [write your own](https://juniexd.github.io/NextTodo/en/guide/plugins).
- **Undo**: 90 days of changes are on record; undo them one by one, and find what was deleted by mistake.
- **Sync, and offline**: use it on one device, or sync your devices through a cloud drive or your own server; it works offline and catches up once online.
- **Widgets and the mini window**: widgets on Android, HarmonyOS, Mac and Windows, and on computers also a mini window from the menu bar or tray, to see, check off and add tasks without opening the app.

How to use each feature is in [Basics](https://juniexd.github.io/NextTodo/en/guide/basics) on the website.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/en/graph-dark.webp">
  <img src="docs/images/en/graph-light.webp" alt="The graph">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/en/phones-dark.webp">
  <img src="docs/images/en/phones-light.webp" alt="Next, a folder and the graph on phones">
</picture>

## Get started

### 1. Install the app

| Platform | Download | Requires |
|---|---|---|
| Android | [NextTodo-android.apk](https://github.com/JunieXD/NextTodo/releases/latest/download/NextTodo-android.apk) | Android 8.0 or later |
| iOS | Add the source `https://github.com/JunieXD/NextTodo/releases/latest/download/sidestore.json` in SideStore, then install | iOS 16.4 or later |
| HarmonyOS | Install [NextTodo-harmony.hap](https://github.com/JunieXD/NextTodo/releases/latest/download/NextTodo-harmony.hap) with a sideloading tool, see [Download and install](https://juniexd.github.io/NextTodo/en/guide/install#harmonyos) | HarmonyOS 5 or later |
| macOS | [NextTodo-macos-arm64.dmg](https://github.com/JunieXD/NextTodo/releases/latest/download/NextTodo-macos-arm64.dmg) | Apple silicon, macOS 14 or later |
| macOS | [NextTodo-macos-x64.dmg](https://github.com/JunieXD/NextTodo/releases/latest/download/NextTodo-macos-x64.dmg) | Intel, macOS 14 or later |
| Windows | Download the latest `nexttodo-v<version>-windows-x64.zip` from [portable-releases](https://github.com/iceblyte/portable-releases/releases) | Windows 10 or 11, x64, run it straight from the folder |
| Windows | Install with [Scoop](https://scoop.sh): `scoop bucket add iceblyte https://github.com/iceblyte/scoop-bucket`, then `scoop install iceblyte/nexttodo` | Windows 10 or 11, x64 |
| Linux | [NextTodo-linux-x64.deb](https://github.com/JunieXD/NextTodo/releases/latest/download/NextTodo-linux-x64.deb) | Ubuntu 22.04, Debian 12 or later, x86_64 |
| Linux | [NextTodo-linux-x64.rpm](https://github.com/JunieXD/NextTodo/releases/latest/download/NextTodo-linux-x64.rpm) | Fedora 38, openSUSE Tumbleweed or later, x86_64 |
| Linux | [NextTodo-linux-x64.AppImage](https://github.com/JunieXD/NextTodo/releases/latest/download/NextTodo-linux-x64.AppImage) | Other distributions with glibc 2.39 or later, x86_64 |
| Linux | [NextTodo-linux-arm64.deb](https://github.com/JunieXD/NextTodo/releases/latest/download/NextTodo-linux-arm64.deb), [NextTodo-linux-arm64.rpm](https://github.com/JunieXD/NextTodo/releases/latest/download/NextTodo-linux-arm64.rpm) | As the two above, on ARM64 (such as UOS V25 and deepin 23) |
| Web | Open the [app page](https://juniexd.github.io/NextTodo/app/): no server, the data stays in that browser; on a phone it can be added to the home screen | No sync with other devices |
| Web | Open the server's address in a browser; it can be installed as a PWA | A server set up first |

The iOS app isn't on the App Store: install it with [SideStore](https://sidestore.io) and your own Apple ID, at no cost, renewing it in SideStore every 7 days. The HarmonyOS app isn't on Huawei's AppGallery: a sideloading tool signs and installs it with your own Huawei account; Huawei phones on HarmonyOS 4 and earlier take the Android installer. The macOS and Windows builds aren't commercially signed. macOS blocks the first launch: click "Open Anyway" in System Settings → Privacy & Security. When the Windows portable build shows SmartScreen, click "More info → Run anyway". On Linux, install the deb with `sudo apt install ./NextTodo-linux-x64.deb`, on Fedora the rpm with `sudo dnf install ./NextTodo-linux-x64.rpm`; make the AppImage executable and run it. Other platforms' installation steps are in [Download and install](https://juniexd.github.io/NextTodo/en/guide/install) on the website.

**Windows portable build and Scoop** (how this fork ships Windows):

- **Portable**: unpack and run `nexttodo-desktop.exe`. Settings, local-mode data, reminders, caches, staged updates and WebView2 data all stay in the `data\` folder beside the executable; nothing is written to the registry, and deleting the folder uninstalls the app. Requires the WebView2 Runtime (Windows 10/11 usually includes it). Built-in "Check for updates" downloads new versions from [portable-releases](https://github.com/iceblyte/portable-releases), verifies SHA-256, replaces the program files on restart and keeps `data`.
- **Scoop**: data lives in `%USERPROFILE%\scoop\persist\nexttodo\data` (or your custom Scoop root); update with `scoop update nexttodo` and uninstall with `scoop uninstall nexttodo`. When installed by Scoop, the app's "Check for updates" only points to `scoop update nexttodo`.
- **Start at login**: toggled in Settings; it only creates or removes `NextTodo.lnk` in the Startup folder, never the registry, and `scoop uninstall` removes the shortcut.
- **Command line**: bundled as `bin\nexttodo.exe`. With Scoop, Scoop's shim provides the `nexttodo` command; the portable build leaves the system PATH untouched, so use `bin\nexttodo.exe` directly. See [Desktop](docs/desktop.md#便携版和-scoopwindows) (in Chinese).

### 2. Choose how to use it

The first time the app opens, pick one of two ways; their data is kept apart:

- **Use on this device**: no server or account; the data stays on the device, with backup and restore. Several devices can sync through a cloud drive, or phones can connect to the app on a computer.
- **Connect to a server**: sync between devices, and use the web version too. Set up the server first, with Docker or without, as [Deploy a server](https://juniexd.github.io/NextTodo/en/guide/server) on the website shows; the details are in the [deployment docs](docs/deploy.md) (in Chinese).

<p>
<picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/en/modes-alone-dark.svg"><img src="docs/images/en/modes-alone-light.svg" width="49%" alt="One device: no account, the data stays on this phone or computer, backed up to a file"></picture>
<picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/en/modes-drive-dark.svg"><img src="docs/images/en/modes-drive-light.svg" width="49%" alt="Through a drive: a phone and a computer on the same cloud drive, changes arriving within tens of seconds"></picture>
<picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/en/modes-lan-dark.svg"><img src="docs/images/en/modes-lan-light.svg" width="49%" alt="Phone to computer: phones and browsers on the same network connect to the app on a computer, in real time"></picture>
<picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/en/modes-server-dark.svg"><img src="docs/images/en/modes-server-light.svg" width="49%" alt="Your own server: phones, computers and the web, other people and agents all on the server, in real time"></picture>
</p>

### 3. Connect agents

In the app, click "Copy the connect message" in Settings → Agents and send the message to an agent that can run commands (WorkBuddy, Claude Code, Codex and others): it installs the command line, connects and learns how to use NextTodo by itself. For a client that only speaks MCP, create a token by hand in the same dialog and fill in the MCP address and request header the page gives (in local mode, the `nexttodo mcp` command and environment variables). To install the command line yourself, use the desktop app's settings, or the script:

```sh
curl -fsSL https://juniexd.github.io/NextTodo/install.sh | sh
```

See [Connect agents](https://juniexd.github.io/NextTodo/en/guide/agent) on the website; the tools and the plan format are in [agent docs](docs/agent.md) (in Chinese).

More in the [guide](https://juniexd.github.io/NextTodo/en/guide/).

## Development

| What | Command |
|---|---|
| Run every check (Rust, the server built for the browser, generated types, the web app, the desktop app's shell, Android native lint, doc links), first clearing build caches not rebuilt for a while | `pnpm install --frozen-lockfile && ./check.sh` |
| Turn on the commit checks (commit messages, changes to Android's native part) | `git config core.hooksPath .githooks` |
| Start a development server (`127.0.0.1:8080`) | `cargo run -p nexttodo-server -- --data .dev-data serve` |
| Make an admin | `cargo run -p nexttodo-server -- --data .dev-data create-admin <username>` |
| Web development (`127.0.0.1:5173`, proxied to the development server) | `cd apps/web && pnpm install && pnpm dev` |
| Check the web app | `cd apps/web && pnpm check` |
| App page development ([local mode in the browser](docs/local/web.md), `/NextTodo/app/`, its server in the page) | `apps/web/scripts/wasm.sh && cd apps/web && pnpm dev --mode app` |
| Install the command line `nexttodo` | `cargo install --path crates/cli` |
| Point the command line at the development server | `nexttodo login --url http://127.0.0.1:8080` |
| Package the iOS app (an unsigned IPA) | `cd apps/web && pnpm ios:build` |
| Build a release (the server image's contents and every installer) | `deploy/build.sh` |
| Package the Windows portable build (zip and SHA-256, version from `deploy/version` plus commit count) | `powershell -NoProfile -ExecutionPolicy Bypass -File deploy/package-windows-portable.ps1` |
| Preview the website | `cd apps/site && pnpm dev` |

Building the Android, iOS and desktop apps is covered in [Android](docs/android.md#构建和签名), [iOS](docs/ios.md#构建和发布) and [Desktop](docs/desktop.md#构建), releasing in [Deployment](docs/deploy.md#构建发布). Read [AGENTS.md](AGENTS.md) before contributing. The development docs are in Chinese.

## Docs

| Doc | About |
|---|---|
| [Design](docs/design.md) | Scope, concepts and rules, sync, tech stack, deployment and updates |
| [Interface](docs/ui.md) | Layout, interactions and visual rules |
| [Data model](docs/data-model.md) | The database's tables and rules |
| [API](docs/api.md) | The REST API and the sync protocol |
| [Agents](docs/agent.md) | The command line, MCP and the tools |
| [AI](docs/ai.md) | Organizing into tasks, organizing folders, model setups |
| [Local mode](docs/local.md) | Working without a server, backup and restore, cloud drive sync |
| [Web](docs/web.md) | The front end's structure, local data and sync |
| [Android](docs/android.md) | The Android app and widgets |
| [iOS](docs/ios.md) | The iOS app, reminders and installing with SideStore |
| [Desktop](docs/desktop.md) | The macOS, Windows and Linux apps |
| [Deployment](docs/deploy.md) | Running your own server, upgrades, backups, building releases and the website |

## Community

QQ group 1135479637: [join](https://qm.qq.com/q/yz6W1Q9NFS) or scan with QQ. Questions and ideas are also welcome in [GitHub Issues](https://github.com/JunieXD/NextTodo/issues).

<img src="docs/images/qq-group.png" width="200" alt="The QQ group's QR code">

## Sponsor

NextTodo will always be free and open source. If it helps you, you can buy the author a milk tea on the website's [Sponsor](https://juniexd.github.io/NextTodo/en/sponsor) page, where the thank-you list is too.

## License

[MIT](LICENSE)

## Friends

<a href="https://linux.do"><img src="https://ld.xh.do/ld-badge.svg" width="300" alt="LINUX DO"></a>

## Star History

<a href="https://www.star-history.com/#JunieXD/NextTodo&Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=JunieXD/NextTodo&type=Date&theme=dark">
    <img src="https://api.star-history.com/svg?repos=JunieXD/NextTodo&type=Date" width="600" alt="NextTodo's stars over time">
  </picture>
</a>
