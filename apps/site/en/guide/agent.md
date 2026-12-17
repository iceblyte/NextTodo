# Connect agents

Agents are AI assistants like WorkBuddy, Claude Code and Codex that can run commands on your computer. Connected to NextTodo, they can break down plans, add tasks, set their order, due dates (lunar days and "within days after the prerequisites" too) and reminders, mark them done or dropped, and add and read attachments, just as in the app; their changes sync to every device.

<img class="light-only" src="../../../../docs/images/en/steps-agent-light.svg" width="400" alt="Three steps: click &quot;Copy the connect message&quot; in Settings → Agents; send it to the agent, which installs the command line, gets its token and learns how to use NextTodo; its changes sync to every device, and Undo on the bar takes them back">
<img class="dark-only" src="../../../../docs/images/en/steps-agent-dark.svg" width="400" alt="Three steps: click &quot;Copy the connect message&quot; in Settings → Agents; send it to the agent, which installs the command line, gets its token and learns how to use NextTodo; its changes sync to every device, and Undo on the bar takes them back">

## Copy the connect message {#connect}

1. Open "Settings → Agents", and click "Copy the connect message".
2. Pick "Read and write" or "Read only", and copy the message below.
3. Send it to the agent on your computer. It follows the instructions: it installs the command line, trades the code in the message for a token of its own, and learns how to use NextTodo. Once it's connected, the dialog closes by itself and says "Connected “WorkBuddy”".

The code works once, within 10 minutes; if it runs out, open the dialog again. You can copy the message on your phone too, and send it to the agent on your computer.

Connected agents are listed in the "Token" group, and their names are shown beside the changes they make. When one is no longer needed, delete its token, and it loses access at once.

### On this device {#on-this-device}

With the app running on this device, you copy the connect message too: the agent uses the app's own command line, which finds the app as it runs now. It works only on a computer, while NextTodo is running (with its window closed too). Local mode on a phone can't connect agents; syncing through a drive, the changes an agent makes on the computer reach the phone.

## Clients that only speak MCP {#mcp}

A client that can't run commands and only connects over MCP uses a token:

1. At the bottom of the "Connect an agent" dialog, click "Create token by hand".
2. For the name, write the client's: it's shown beside the changes it makes. Pick "Read and write" or "Read only", and click "Create".
3. The token is shown only this once. In the client, add an MCP server with the "MCP address" and "MCP request header" the page gives.

With the app running on this device, its address changes each time it starts, so the client connects through the command line: first [install the command line](#cli), then give `nexttodo mcp` as the MCP server's command (stdio), and set the environment variables as the page shows.

Scripts of your own can use such a token too: set the environment variables as the page shows, then run `nexttodo` commands.

## Install the command line {#cli}

The connect message has the agent install the command line itself, so you seldom need to. You do for a client that only speaks MCP with the app running on this device, or for scripts of your own.

**With the desktop app (macOS, Windows and Linux)**:

On Linux with the deb, the command line came with the app.

1. Open "Settings → Agents", and click "Install" in the "Command line" group.
2. On macOS the system may ask for your login password to confirm.
3. Open a new terminal window and run `nexttodo --version`: it should match the "App version" in "Settings → About".

The Windows portable and Scoop builds bundle the command line with the app, with no "Install" step: the portable build uses `bin\nexttodo.exe` in the app folder (leaving the system PATH untouched); under Scoop, Scoop's shim provides the `nexttodo` command in the terminal.

If it doesn't, you installed the command line another way before, and the terminal uses that one:

1. To see which one it uses, run `which -a nexttodo` on macOS and Linux, or `where.exe nexttodo` on Windows (in PowerShell or the Command Prompt): it's the first line.
2. Once you're sure it's a NextTodo command line you installed yourself (with `cargo install` or the install script, say), uninstall or delete it the way you installed it. On macOS you can also put `/usr/local/bin` before its folder in your shell's config file.

The command line updates with the app. On macOS, move the app into the "Applications" folder first; see [Download and install](./install#macos).

**With the install script (macOS and Linux)**: run this in a terminal:

```sh
curl -fsSL https://juniexd.github.io/NextTodo/install.sh | sh
```

The script installs the latest version into `~/.local/bin`. If that folder isn't in your `PATH`, it gives you a line to add to your shell's config file. When the server upgrades, run it again to update.

**Download it yourself**: download the file for your platform from [GitHub Releases](https://github.com/JunieXD/NextTodo/releases/latest), rename it `nexttodo` (`nexttodo.exe` on Windows), and put it in a folder in your `PATH`.

## Undo an agent's changes

When an agent has made changes, the app's bar says what it did, like "Claude Code added 4 tasks in “Job hunt”"; tap "Undo" to take them back.

Every change is recorded. If you missed the bar, find the change in "Settings → History" and tap "Undo", see [History](./basics#log); or have the agent run `nexttodo log` to see recent changes, and `nexttodo undo <batch>` to undo one.

The command line can also export and import an account's data with `nexttodo export` and `nexttodo import`; see [Moving to a server and back](./local#move).

The full details (the tools, the plan format) are in the development docs' [agent docs](https://github.com/JunieXD/NextTodo/blob/main/docs/agent.md) (in Chinese).
