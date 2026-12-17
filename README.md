<div align="center">
  <img src="apps/web/public/icon.svg" width="88" alt="">
  <h1>NextTodo</h1>
  <p><strong>理清先后，专注当下</strong></p>
  <p>以先后关系为核心的待办应用，可在本机使用，也可自行部署、多端同步</p>
  <p><a href="https://juniexd.github.io/NextTodo/">官网</a> · <a href="https://juniexd.github.io/NextTodo/app/">在线体验</a> · <a href="https://juniexd.github.io/NextTodo/guide/">快速上手</a> · <a href="https://github.com/JunieXD/NextTodo/releases/latest">下载</a> · <a href="https://qm.qq.com/q/yz6W1Q9NFS">QQ 群</a> · <a href="README.en.md">English</a></p>
  <p>
    <a href="https://github.com/JunieXD/NextTodo/releases/latest"><img alt="最新版本" src="https://img.shields.io/github/v/release/JunieXD/NextTodo?label=%E7%89%88%E6%9C%AC&color=2E8E6C"></a>
    <a href="LICENSE"><img alt="MIT 许可证" src="https://img.shields.io/badge/%E8%AE%B8%E5%8F%AF%E8%AF%81-MIT-2E8E6C"></a>
    <img alt="网页、Android、iOS、鸿蒙、macOS、Windows、Linux" src="https://img.shields.io/badge/%E5%B9%B3%E5%8F%B0-%E7%BD%91%E9%A1%B5%20%C2%B7%20Android%20%C2%B7%20iOS%20%C2%B7%20%E9%B8%BF%E8%92%99%20%C2%B7%20macOS%20%C2%B7%20Windows%20%C2%B7%20Linux-2E8E6C">
  </p>
</div>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/desktop-dark.webp">
  <img src="docs/images/desktop-light.webp" alt="电脑上的“接下来”和事项详情">
</picture>

<p align="center">
  <a href="https://www.bilibili.com/video/BV1adW76wEpD"><img src="docs/images/video-cover.webp" width="640" alt="视频介绍：只看现在能做的事"></a>
  <br>
  <a href="https://www.bilibili.com/video/BV1adW76wEpD">▶ 在 B 站观看视频介绍（2 分钟）</a>
</p>

## 简介

事项之间可以设置依赖，组成一张有向无环图。NextTodo 据此算出每个事项的状态：前置都已结束（完成或放弃）、也到了开始时间的可以开始，其余的等着。首页随时列出现在能做的事，完成一项，它解锁的后续随即出现。

App 可以只在本机使用，不需要服务器和账号，几台设备之间可以借网盘同步；也可以连接自己部署的服务器，网页、Android、iOS、鸿蒙、macOS、Windows 和 Linux 实时同步，离线时照常使用。agent 可以通过命令行和 MCP 管理全部待办，每次改动都有记录，可以撤销。

## 功能

- **只看现在能做的**：“接下来”列出可以开始的事项，完成一项，它解锁的后续随即出现。
- **先后一目了然**：文件夹里的事项按先后排列，左侧的轨道画出依赖；关系图里可以直接连线添加依赖。
- **文件夹和标签**：文件夹可以无限嵌套，用来分开不同的项目；标签跨文件夹分类和筛选。
- **截止、重复和提醒**：可以设开始和截止时间、重复（也能按农历和法定工作日）和多个提醒，到点弹出通知。
- **日历**：按月、按周或按时间轴查看日程，写着农历和节日，标出放假和补班。
- **共享文件夹**：把文件夹共享给别人分工合作，事项可以指派给某人，各人只看自己要做的。
- **AI 整理**：把随手写的一大段话交给自己配置的大模型，整理成带先后关系的事项。
- **agent 接入**：agent 可以通过命令行、MCP 和 HTTP 接口管理全部待办。
- **插件**：按需添加番茄钟、习惯打卡这类插件，也可以[自己写](https://juniexd.github.io/NextTodo/guide/plugins)。
- **改动可撤销**：90 天内的改动都有记录，可以逐条撤销，误删的也能找回。
- **多端同步，离线可用**：可以只在本机使用，也可以借网盘或自己部署的服务器在各设备之间同步；断网照常使用，联网后自动补上。
- **小组件和小窗**：Android、鸿蒙、Mac 和 Windows 上有桌面小组件，电脑上还可以从菜单栏或托盘弹出小窗，不打开 App 也能查看、勾选和添加。

各功能的详细用法见官网的[基本用法](https://juniexd.github.io/NextTodo/guide/basics)。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/graph-dark.webp">
  <img src="docs/images/graph-light.webp" alt="关系图">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/phones-dark.webp">
  <img src="docs/images/phones-light.webp" alt="手机上的“接下来”、文件夹和关系图">
</picture>

## 开始使用

### 1. 安装 App

| 平台 | 下载 | 要求 |
|---|---|---|
| Android | [NextTodo-android.apk](https://github.com/JunieXD/NextTodo/releases/latest/download/NextTodo-android.apk) | Android 8.0 及以上 |
| iOS | 在 SideStore 里添加软件源 `https://github.com/JunieXD/NextTodo/releases/latest/download/sidestore.json` 后安装 | iOS 16.4 及以上 |
| 鸿蒙 | 用侧载工具安装 [NextTodo-harmony.hap](https://github.com/JunieXD/NextTodo/releases/latest/download/NextTodo-harmony.hap)，见[下载和安装](https://juniexd.github.io/NextTodo/guide/install#harmonyos) | HarmonyOS 5 及以上 |
| macOS | [NextTodo-macos-arm64.dmg](https://github.com/JunieXD/NextTodo/releases/latest/download/NextTodo-macos-arm64.dmg) | Apple 芯片，macOS 14 及以上 |
| macOS | [NextTodo-macos-x64.dmg](https://github.com/JunieXD/NextTodo/releases/latest/download/NextTodo-macos-x64.dmg) | Intel 芯片，macOS 14 及以上 |
| Windows | 从 [portable-releases](https://github.com/iceblyte/portable-releases/releases) 下载最新 `nexttodo-v<版本>-windows-x64.zip` | Windows 10 或 11，x64，解压即用 |
| Windows | 用 [Scoop](https://scoop.sh) 安装：`scoop bucket add iceblyte https://github.com/iceblyte/scoop-bucket` 后 `scoop install iceblyte/nexttodo` | Windows 10 或 11，x64 |
| Linux | [NextTodo-linux-x64.deb](https://github.com/JunieXD/NextTodo/releases/latest/download/NextTodo-linux-x64.deb) | Ubuntu 22.04、Debian 12 及更新的版本，x86_64 |
| Linux | [NextTodo-linux-x64.rpm](https://github.com/JunieXD/NextTodo/releases/latest/download/NextTodo-linux-x64.rpm) | Fedora 38、openSUSE Tumbleweed 及更新的版本，x86_64 |
| Linux | [NextTodo-linux-x64.AppImage](https://github.com/JunieXD/NextTodo/releases/latest/download/NextTodo-linux-x64.AppImage) | 其他发行版，glibc 2.39 及以上，x86_64 |
| Linux | [NextTodo-linux-arm64.deb](https://github.com/JunieXD/NextTodo/releases/latest/download/NextTodo-linux-arm64.deb)、[NextTodo-linux-arm64.rpm](https://github.com/JunieXD/NextTodo/releases/latest/download/NextTodo-linux-arm64.rpm) | 同上两种，ARM64（如统信 UOS V25、deepin 23） |
| 网页 | 打开[应用页](https://juniexd.github.io/NextTodo/app/)，不用服务器，数据存在这个浏览器里；手机上可以添加到主屏幕 | 不能和别的设备同步 |
| 网页 | 用浏览器打开服务器的地址，可以安装为 PWA | 需要先部署服务端 |

iOS App 不上架 App Store，用 [SideStore](https://sidestore.io) 和自己的 Apple ID 安装，不用花钱，但每 7 天要在 SideStore 里续签一次。鸿蒙 App 不上架华为应用市场，用侧载工具和自己的华为账号签名安装，鸿蒙 4 及以前的华为手机装 Android 的安装包。macOS 和 Windows 的安装包没有经过商业签名。macOS 首次打开会被拦下，到“系统设置 → 隐私与安全性”中点击“仍要打开”；Windows 便携版出现 SmartScreen 提示时，点击“更多信息 → 仍要运行”。Linux 上用 `sudo apt install ./NextTodo-linux-x64.deb` 安装 deb，Fedora 上用 `sudo dnf install ./NextTodo-linux-x64.rpm` 安装 rpm；AppImage 加上可执行权限后直接运行。其他平台的安装步骤详见官网的[下载和安装](https://juniexd.github.io/NextTodo/guide/install)。

**Windows 便携版和 Scoop**（本 fork 的 Windows 发布方式）：

- **便携版**：解压后运行 `nexttodo-desktop.exe`。设置、本机模式数据、提醒、缓存、更新暂存和 WebView2 数据都保存在可执行文件旁的 `data\` 目录里，不写注册表；删除整个文件夹即卸载。需要系统已有 WebView2 Runtime（Windows 10/11 通常自带）。内置的“检查更新”会从 [portable-releases](https://github.com/iceblyte/portable-releases) 下载新版本、校验 SHA-256，重启时替换程序文件并保留 `data`。
- **Scoop**：数据保存在 `%USERPROFILE%\scoop\persist\nexttodo\data`（或自定义 Scoop 根目录），用 `scoop update nexttodo` 更新、`scoop uninstall nexttodo` 卸载。检测到 Scoop 安装后，App 内的“检查更新”只提示运行 `scoop update nexttodo`。
- **开机自启**：在设置中开关，只创建或删除 Startup 文件夹里的 `NextTodo.lnk`，不写注册表；Scoop 卸载时会清理该快捷方式。
- **命令行**：随包提供 `bin\nexttodo.exe`。Scoop 安装后由 Scoop 的 shim 直接提供 `nexttodo` 命令；便携版不修改系统 PATH，可直接使用 `bin\nexttodo.exe`。详见[桌面 App](docs/desktop.md#便携版和-scoopwindows)。

### 2. 选择用法

App 第一次打开时，在两种用法之间选一种，两者的数据互不相通：

- **在本机使用**：不需要服务器和账号，数据存在这台设备上，可以备份和恢复，也可以借网盘在几台设备之间同步，或者让手机连到电脑上的 App。
- **连接服务器**：在多台设备之间同步，也可以用网页版。需要先部署服务端（用 Docker，或者直接运行），步骤见官网的[部署服务器](https://juniexd.github.io/NextTodo/guide/server)，细节见[部署文档](docs/deploy.md)。

<p>
<picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/modes-alone-dark.svg"><img src="docs/images/modes-alone-light.svg" width="49%" alt="只用一台设备：不用账号，数据只在这台手机或电脑上，可以备份成文件"></picture>
<picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/modes-drive-dark.svg"><img src="docs/images/modes-drive-light.svg" width="49%" alt="借网盘同步：手机和电脑连着同一个网盘，改动几十秒内到"></picture>
<picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/modes-lan-dark.svg"><img src="docs/images/modes-lan-light.svg" width="49%" alt="手机连电脑：同一个网络里的手机和浏览器连到电脑上的 App，实时同步"></picture>
<picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/modes-server-dark.svg"><img src="docs/images/modes-server-light.svg" width="49%" alt="自己的服务器：手机、电脑和网页、别人和 agent 都连着服务器，实时同步"></picture>
</p>

### 3. 接入 agent

在 App 的“设置 → agent 接入”里点“复制接入指令”，把那句话发给能运行命令的 agent（WorkBuddy、Claude Code、Codex 等），它会自己装上命令行、接入、学会用法。只支持 MCP 的客户端，在同一个弹窗里手动生成令牌，填上页面给出的 MCP 地址和请求头（本机模式下是 `nexttodo mcp` 命令和环境变量）。命令行也可以自己装：在桌面 App 的设置里一键安装，或者用安装脚本：

```sh
curl -fsSL https://juniexd.github.io/NextTodo/install.sh | sh
```

详见官网的[接入 agent](https://juniexd.github.io/NextTodo/guide/agent)，工具列表和计划格式见 [agent 接入](docs/agent.md)。

更多用法见[使用教程](https://juniexd.github.io/NextTodo/guide/)。

## 开发

| 做什么 | 命令 |
|---|---|
| 跑全部检查（Rust、浏览器里的服务端、生成的类型、网页端、桌面 App 的外壳、Android 原生部分的 Lint、文档链接），先清掉很久没重新编译过的缓存 | `pnpm install --frozen-lockfile && ./check.sh` |
| 启用提交检查（提交信息、Android 原生部分的改动） | `git config core.hooksPath .githooks` |
| 启动开发版服务端（`127.0.0.1:8080`） | `cargo run -p nexttodo-server -- --data .dev-data serve` |
| 创建管理员 | `cargo run -p nexttodo-server -- --data .dev-data create-admin <用户名>` |
| 网页端开发（`127.0.0.1:5173`，转发到开发版服务端） | `cd apps/web && pnpm install && pnpm dev` |
| 网页端检查 | `cd apps/web && pnpm check` |
| 应用页开发（[网页端的本机模式](docs/local/web.md)，`/NextTodo/app/`，服务端在页面里） | `apps/web/scripts/wasm.sh && cd apps/web && pnpm dev --mode app` |
| 安装命令行 `nexttodo` | `cargo install --path crates/cli` |
| 命令行连开发版 | `nexttodo login --url http://127.0.0.1:8080` |
| 打包 iOS App（不签名的 IPA） | `cd apps/web && pnpm ios:build` |
| 构建发布（服务端镜像内容和各端安装包） | `deploy/build.sh` |
| 打包 Windows 便携版（zip 与 SHA-256，版本取自 `deploy/version` 加提交数） | `powershell -NoProfile -ExecutionPolicy Bypass -File deploy/package-windows-portable.ps1` |
| 官网本地预览 | `cd apps/site && pnpm dev` |

Android、iOS 和桌面 App 的构建见 [Android](docs/android.md#构建和签名)、[iOS](docs/ios.md#构建和发布) 和[桌面 App](docs/desktop.md#构建)，发布流程见[部署](docs/deploy.md#构建发布)。参与开发前请先读 [AGENTS.md](AGENTS.md)。

## 文档

| 文档 | 内容 |
|---|---|
| [总体设计](docs/design.md) | 定位、概念和规则、同步、技术栈、部署和更新 |
| [界面](docs/ui.md) | 布局、交互和视觉规范 |
| [数据模型](docs/data-model.md) | 数据库的表和规则 |
| [API](docs/api.md) | REST 接口和同步协议 |
| [agent 接入](docs/agent.md) | 命令行、MCP 和工具接口 |
| [AI 整理](docs/ai.md) | 整理成事项、整理文件夹、模型配置 |
| [本机模式](docs/local.md) | 不连服务器时的做法、备份和恢复、借网盘同步 |
| [网页端](docs/web.md) | 前端结构、本地数据和同步 |
| [Android](docs/android.md) | Android App 和小组件 |
| [iOS](docs/ios.md) | iOS App、提醒和 SideStore 安装 |
| [桌面 App](docs/desktop.md) | macOS、Windows 和 Linux App |
| [部署](docs/deploy.md) | 自己部署、升级、备份、构建发布和官网 |

## 交流

QQ 群 1135479637，[点击加入](https://qm.qq.com/q/yz6W1Q9NFS)或用 QQ 扫码：

<img src="docs/images/qq-group.png" width="200" alt="QQ 群二维码">

## 赞助

NextTodo 会一直免费、开源。如果它帮到了你，可以到官网的[赞助](https://juniexd.github.io/NextTodo/sponsor)页请作者喝杯奶茶，那里也有感谢名单。

## 许可证

[MIT](LICENSE)

## 友情链接

<a href="https://linux.do"><img src="https://ld.xh.do/ld-badge.svg" width="300" alt="LINUX DO"></a>

## Star History

<a href="https://www.star-history.com/#JunieXD/NextTodo&Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=JunieXD/NextTodo&type=Date&theme=dark">
    <img src="https://api.star-history.com/svg?repos=JunieXD/NextTodo&type=Date" width="600" alt="NextTodo 的 Star 数随时间的变化">
  </picture>
</a>
