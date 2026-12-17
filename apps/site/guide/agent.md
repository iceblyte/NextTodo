# 接入 agent

agent 指 WorkBuddy、Claude Code、Codex 这类能在电脑上执行命令的 AI 助手。接入 NextTodo 后，可以让它拆分计划、添加事项、设置先后、截止时间（也能写农历日子或“前置完成后几天内”）和提醒、勾选完成或放弃、添加和读取附件，就像在 App 里操作一样，改动会同步到所有设备。

<img class="light-only" src="../../../docs/images/steps-agent-light.svg" width="360" alt="三步：在“设置 → agent 接入”里点“复制接入指令”；发给 agent，它自己装上命令行、换到令牌、学会用法；agent 的改动同步到各台设备，提示条上能撤销">
<img class="dark-only" src="../../../docs/images/steps-agent-dark.svg" width="360" alt="三步：在“设置 → agent 接入”里点“复制接入指令”；发给 agent，它自己装上命令行、换到令牌、学会用法；agent 的改动同步到各台设备，提示条上能撤销">

## 复制接入指令 {#connect}

1. 打开“设置 → agent 接入”，点“复制接入指令”。
2. 选“读写”或“只读”，复制下面那句话。
3. 把这句话发给电脑上的 agent。它会照着说明装上命令行，用句子里的接入码换到自己的令牌，再学会怎么用；接好后弹窗自动关上，提示“已接入“WorkBuddy””。

接入码 10 分钟内有效，只能用一次，过期了重新打开弹窗即可。手机上也能复制，再发给电脑上的 agent。

接入的 agent 列在“令牌”一组里，它做的改动旁边写着它的名字。不再使用时删除它的令牌，它随即失去访问权限。

### 在本机使用时 {#on-this-device}

App 在本机运行时也是复制接入指令，agent 用 App 自带的命令行，经它找到这次运行的 App。只在电脑上、NextTodo 运行时可用（关掉窗口也算在运行）。手机上的本机模式不能接入 agent；借网盘同步时，电脑上 agent 的改动会同步到手机上。

## 只支持 MCP 的客户端 {#mcp}

不能运行命令、只能连 MCP 的客户端，用令牌连接：

1. 在“接入 agent”弹窗底部点“手动生成令牌”。
2. 名称写客户端的名字，它会显示在这个客户端做的改动旁边；选“读写”或“只读”，点“生成”。
3. 令牌只显示这一次。在客户端里添加一个 MCP 服务器，填上页面给出的“MCP 地址”和“MCP 请求头”。

在本机使用时，App 的地址每次启动都不同，客户端要经过命令行连接：先[安装命令行](#cli)，MCP 服务器的命令写 `nexttodo mcp`（stdio），环境变量照页面上的写。

自己写的脚本也可以用这个令牌：照页面设置环境变量，再运行 `nexttodo` 的命令。

## 安装命令行 {#cli}

接入指令会让 agent 自己装好命令行，一般不用手动装；只支持 MCP 的客户端在本机使用时，或者自己写脚本时才要装。

**用桌面 App 安装（macOS、Windows 和 Linux）**：

Linux 上装 deb 的，命令行随 App 装好了。

1. 打开“设置 → agent 接入”，在“命令行”一组点“安装”。
2. macOS 上可能会弹出系统的密码框，输入登录密码确认。
3. 新打开一个终端窗口，运行 `nexttodo --version`，显示的版本应和“设置 → 关于”里的 App 版本相同。

Windows 便携版和 Scoop 版的命令行随 App 提供，不需要点“安装”：便携版直接使用程序目录下的 `bin\nexttodo.exe`（不修改系统 PATH）；Scoop 安装后由 Scoop 的 shim 提供 `nexttodo` 命令，可直接在终端运行。

版本不同，说明以前用别的方式装过命令行，终端用的是那一个：

1. 查看终端实际用的是哪个：macOS 和 Linux 上运行 `which -a nexttodo`，Windows 上运行 `where.exe nexttodo`（PowerShell 和命令提示符都适用），第一行就是。
2. 确认它是以前自己装的 NextTodo 命令行（比如用 `cargo install` 或安装脚本装的）后，按原来的方式卸载或删掉它。macOS 上也可以在 shell 配置文件里把 `/usr/local/bin` 排到它所在的目录前面。

App 更新时，命令行会一起更新。macOS 上要先把 App 移到“应用程序”文件夹，见[下载和安装](./install#macos)。

**用安装脚本（macOS 和 Linux）**：在终端里运行：

```sh
curl -fsSL https://juniexd.github.io/NextTodo/install.sh | sh
```

脚本把最新版装进 `~/.local/bin`。这个目录不在 `PATH` 里时，脚本会给出要加进 shell 配置文件的一行。以后服务器升级了，再运行一次即可更新。

**手动下载**：从 [GitHub Releases](https://github.com/JunieXD/NextTodo/releases/latest) 下载对应平台的文件，改名为 `nexttodo`（Windows 上是 `nexttodo.exe`），放进 `PATH` 里的目录。

## 撤销 agent 的改动

agent 改完后，App 的提示条会写明它做了什么，比如“Claude Code 在‘求职’中添加了 4 项”，点“撤销”即可撤回。

每次改动都有记录。错过了提示条，可以在“设置 → 改动记录”里找到这一次，点“撤销”，见[改动记录](./basics#log)；也可以让 agent 运行 `nexttodo log` 查看最近的改动，再用 `nexttodo undo <批次>` 撤销其中一次。

命令行还能用 `nexttodo export`、`nexttodo import` 导出和导入账号的数据，见[搬到服务器和搬回本机](./local#move)。

更完整的说明（工具列表、计划的格式）见开发文档 [agent 接入](https://github.com/JunieXD/NextTodo/blob/main/docs/agent.md)。
