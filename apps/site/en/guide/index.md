# Get started

NextTodo is a to-do app. Unlike most, its tasks can come before one another: "Write the website's docs" only after "Build the website". From that, NextTodo lists in Next only what you can do now; finish one, and the tasks it unlocks appear right away.

## 1. Install the app

| Platform | Download | Requires |
|---|---|---|
| Android | [NextTodo-android.apk](https://github.com/JunieXD/NextTodo/releases/latest/download/NextTodo-android.apk) | Android 8.0 or later |
| iOS | Install with SideStore, see [Download and install](./install#ios) | iOS 16.4 or later |
| HarmonyOS | Install [NextTodo-harmony.hap](https://github.com/JunieXD/NextTodo/releases/latest/download/NextTodo-harmony.hap) with a sideloading tool, see [Download and install](./install#harmonyos) | HarmonyOS 5 or later |
| macOS | [NextTodo-macos-arm64.dmg](https://github.com/JunieXD/NextTodo/releases/latest/download/NextTodo-macos-arm64.dmg) | Apple silicon, macOS 14 or later |
| macOS | [NextTodo-macos-x64.dmg](https://github.com/JunieXD/NextTodo/releases/latest/download/NextTodo-macos-x64.dmg) | Intel, macOS 14 or later |
| Windows | Download the latest `nexttodo-v<version>-windows-x64.zip` from [portable-releases](https://github.com/iceblyte/portable-releases/releases), see [Download and install](./install#windows) | Windows 10 or 11, x64 |
| Windows | Install `iceblyte/nexttodo` with [Scoop](https://scoop.sh), see [Download and install](./install#windows) | Windows 10 or 11, x64 |
| Linux | [NextTodo-linux-x64.deb](https://github.com/JunieXD/NextTodo/releases/latest/download/NextTodo-linux-x64.deb) | Ubuntu 22.04, Debian 12 or later, x86_64 |
| Linux | [NextTodo-linux-x64.rpm](https://github.com/JunieXD/NextTodo/releases/latest/download/NextTodo-linux-x64.rpm) | Fedora 38, openSUSE Tumbleweed or later, x86_64 |
| Linux | [NextTodo-linux-x64.AppImage](https://github.com/JunieXD/NextTodo/releases/latest/download/NextTodo-linux-x64.AppImage) | Other distributions with glibc 2.39 or later, x86_64 |
| Linux | [NextTodo-linux-arm64.deb](https://github.com/JunieXD/NextTodo/releases/latest/download/NextTodo-linux-arm64.deb), [NextTodo-linux-arm64.rpm](https://github.com/JunieXD/NextTodo/releases/latest/download/NextTodo-linux-arm64.rpm) | As the two above, on ARM64 (such as UOS V25 and deepin 23) |

The links always download the latest version. The system may block the first launch; see [Download and install](./install) for what to do.

## 2. Choose how to use it {#modes}

The first time the app opens, pick one of two ways: use it on this device, or connect to a server. On the device, several devices can sync through a cloud drive, or phones can connect to the computer:

<div class="modes">
<img class="light-only" src="../../../../docs/images/en/modes-alone-light.svg" alt="One device: no account, the data stays on this phone or computer, backed up to a file">
<img class="dark-only" src="../../../../docs/images/en/modes-alone-dark.svg" alt="One device: no account, the data stays on this phone or computer, backed up to a file">
<img class="light-only" src="../../../../docs/images/en/modes-drive-light.svg" alt="Through a drive: a phone and a computer on the same cloud drive, changes arriving within tens of seconds">
<img class="dark-only" src="../../../../docs/images/en/modes-drive-dark.svg" alt="Through a drive: a phone and a computer on the same cloud drive, changes arriving within tens of seconds">
<img class="light-only" src="../../../../docs/images/en/modes-lan-light.svg" alt="Phone to computer: phones and browsers on the same network connect to the app on a computer, in real time">
<img class="dark-only" src="../../../../docs/images/en/modes-lan-dark.svg" alt="Phone to computer: phones and browsers on the same network connect to the app on a computer, in real time">
<img class="light-only" src="../../../../docs/images/en/modes-server-light.svg" alt="Your own server: phones, computers and the web, other people and agents all on the server, in real time">
<img class="dark-only" src="../../../../docs/images/en/modes-server-dark.svg" alt="Your own server: phones, computers and the web, other people and agents all on the server, in real time">
</div>

| | Use on this device | Connect to a server |
|---|---|---|
| Good for | Trying it out, or not running a server | Real-time sync between devices and the web version, or sharing folders with others |
| Needs | Only the app, or the [app page](./install#web) in a browser | A server of your own; with access over the internet, ideally an HTTPS certificate too |
| Account | None | A username and password |
| Several devices | Sync through a cloud drive, arriving within tens of seconds; or connect phones to the app on a computer, in real time | Real-time sync |
| Where the data is | On the device, with backup and restore; with cloud drive sync, also on the drive | On your server, with a copy on each device |

- **Use on this device**: tap "Use on this device" to start, good for trying it out. Devices can sync through a cloud drive like Nutstore, or phones can connect to the app on a computer. See [Use on this device](./local).
- **Connect to a server**: set up a server as [Deploy a server](./server) shows, then tap "Connect to a server" and sign in with the server's address, a username and password.

The two keep their data apart. You can start on the device and move to a server later; the data doesn't move by itself, but a backup file can carry it over, see [Moving to a server and back](./local#move).

## 3. Start

1. Write something to do in the add box and press Enter. The add box is at the bottom of the screen on phones, and under the title on computers.
2. Open it, and pick the tasks that come first under "Prerequisites".
3. Go back to Next, which lists only what you can do now.

See [The basics](./basics).

## 4. More

- [FAQ](./faq): questions people often ask, like syncing through Nutstore, finding a task, or reminders without sound.
- [Shared folders](./share): split up a project between several people, each seeing only their own tasks.
- [AI](./ai): hand a long note to AI to turn it into tasks in order.
- [Connect agents](./agent): let AI assistants like Claude Code and Codex manage your tasks.
- [Use plugins](./using-plugins): add plugins such as a Pomodoro timer or habits as you need them, or [write your own](./plugins).
