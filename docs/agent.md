# agent 接入

agent 和脚本使用 NextTodo 的方式。产品层的定位见[总体设计](design.md#agent-接入)。

## 三个入口，一组工具

服务端实现一组工具，三个入口调用的是同一份实现，参数、行为和输出完全一致：

| 入口 | 适合 | 说明 |
|---|---|---|
| 命令行 `nexttodo` | 有终端的 agent（Claude Code、Codex）、脚本、人 | 每个子命令对应一个工具，只负责把参数发给服务端、打印结果 |
| MCP `/mcp` | 支持 MCP 的客户端 | Streamable HTTP，无状态 |
| 工具接口 `/api/v1/tools` | 其他程序 | 普通 HTTP，见[工具接口](#工具接口) |

工具的改动走同一条改动管线，和在 App 里操作一样实时同步到所有设备，记进改动记录，能撤销。

能运行终端命令的 agent 最省事的接法是[一句话接入](design/agent-setup.md)：在“设置 → agent 接入”里复制一句话发给它，它自己装上命令行、用里面的接入码换到令牌、学会用法。

## 引用

- **事项**用编号：`12` 或 `#12`。别人[共享](design/sharing.md)给我的文件夹里的事项用共享人的编号，前面加上共享人的用户名：`@alice#42`。
- **文件夹**用路径：`/工作/网站改版`，根目录是 `/`。输入时开头的 `/` 可以省略；文件夹名本身像数字时（如 `2026`）必须带 `/`，否则会被当成事项编号。别人共享给我的文件夹从共享人的用户名开始：`@alice/装修`、`@alice/装修/水电`。
- **人**用用户名：`bob`。
- YAML 计划里以 `@` 开头的值要加引号（`"@alice#42"`）。
- **开始时间**写法同截止时间（农历的也一样）：`2026-11-14` 或 `2026-11-14 09:30`，没到时事项等着，不能晚于截止，见[总体设计](design/dates.md#开始时间)。
- **截止时间**写成 `2026-11-20` 或 `2026-11-20 18:00`。按[农历](design/repeat.md#农历)说的写 `农历八月十五`、`农历腊月廿三 18:00`，是今天（`today`）起最近的那一天（今天的几点已过的算下一次，“现在”同开始时间），存下的是换算出的公历日期；月份也可以写数字（`农历8月15`），闰月写 `农历闰六月初一`；小月没有三十，取最后一天，所以除夕写 `农历腊月三十`；不写月份的 `农历初一` 是今天起的第一个初一。配上按农历每个月几号的重复（`1lm:1,15`）时，从写的那个月起（不写月份或写的是本月的，从现在起）、不早于开始时间，取这几天里最先到的那天；要定下第一次的，截止时间写公历日期。**提醒**可以有多个：提前多久写 `"30m"`、`"2h"`、`"1d"`、`"1w"`（提前 30 分钟、2 小时、1 天、1 周，可以组合，如 `"2h30m"`）或分钟数，`0` 是截止时，要有带具体时间的截止（只有日期的截止上，整天的 `"1d"`、`"1w"`、`0` 是提前那么多天的 09:00，同 App 里自定义提醒的默认时间）；`"1d 20:00"` 是提前 1 天的 20:00（也可以按周，`"1w 09:00"`），`"09:00"`（即 `"0d 09:00"`）是截止那天的 9 点，只有日期的截止也能设。按开始时间算的前面加 `start`：`"start 0"` 是开始时，`"start 30m"`、`"start 1d 20:00"`、`"start 09:00"`（开始那天的 9 点），要有开始时间；提前几分钟、几小时的要有带几点的开始，只有日期的开始上整天的同截止，是提前那么多天的 09:00。某个时刻提醒一次的写日期和几点，如 `"2026-12-15 10:00"`（写法同截止时间，农历的也行），没有截止也能设；它只是提醒，事项不因此有截止，要那时做完的设截止时间加 `0`。一个直接写，几个写成列表，如 `remind: [60, "1d 20:00"]`，也可以写在一个字符串里用逗号隔开，命令行写 `--remind 60 "1d 20:00"`。这些写法照着模型自然会写的定，见 [AI 整理](ai.md#提示词和结果)。`remind` 一次给全部三种，整个换掉原来的。`show` 里写成“提醒：前一天 20:00、提前 1 小时、开始前 30 分钟、2026-12-15 10:00”。见[总体设计](design/dates.md#提醒)。
- **前置完成后多久以内截止**写成 `due_after: 30d`（天）、`2w`（周）或 `3d 18:00`，代替 `due`：前置都完成的那天起算，`0d` 是当天；没有前置、或前置已经都完成的，从今天算。“拿到发票后 30 天内报销”就是前置“拿到发票”加 `due_after: 30d`；从今天算的“三天后”照样写成 `due` 的日期。提醒照样给，不能和重复一起用。还没定下时 `show` 和列表写“截止：前置完成后 30 天内”，定下以后写日期，后面注明“（前置完成后 30 天内）”；数据里另有 `due_after`。见[总体设计](design/dates.md#前置完成后的截止)。
- **重复**写成间隔数加单位：`1d`、`2w`、`3m`、`1y`（每天、每两周、每三个月、每年；`1y` 就是 `12m`）；按周的可以在冒号后写周几（`1` 是周一，`7` 是周日），如 `1w:1,2,3,4,5`（每个工作日，即周一到周五）、`1w:1,3,5`（每周一三五）、`2w:2,4`（每两周的周二和周四）；每个法定工作日（周一到周五，跳过放假、算上补班，见[总体设计](design/repeat.md#重复)）写 `workdays`，按设置里[节假日](design/repeat.md#其他地区)选的地区（`prefs` 的 `holiday_region`）算，设好以后改了地区也照旧，用户说“每个工作日”的一般就是它；按月的可以在冒号后写几号（1–31，没有这天的月份取最后一天），如 `1m:1,15`（每月 1 号和 15 号）、`1m:31`（每月最后一天）。按[农历](design/repeat.md#重复)的在单位前加 `l`，可以在冒号后写几号（1–30，初一到三十），不写的就是截止日期的农历日子（截止日期写成农历的按写的那天，所以 `农历腊月三十` 加 `1ly` 是每年除夕，腊月小的年份是廿九），如 `1ly`（每年农历的这一天）、`1lm:1,15`（农历每月初一、十五）、`1ly:15`（每年农历的十五，在截止日期的那个农历月）；截止日期直接写成农历日期最省事（`due: 农历八月十五`、`repeat: 1ly`），`show` 和列表在这样的截止日期后面写出农历，如 `2027-09-15（农历八月十五）`。只有带截止时间的事项能设；`repeat_from` 是 `due`（按截止日期，默认）或 `done`（从完成那天）；`repeat_until` 是重复到哪天（`2026-12-19`，含这天），不给就一直重复，做完最后一次事项就完成了。规则见[总体设计](design/repeat.md#重复)。
- **今天和现在**：所有工具都可以带 `today` 和 `time`，用户当地的日期（`YYYY-MM-DD`）和几点几分（`HH:MM`），用来判断开始时间到了没有；重复事项完成时用 `at` 的日期；不带 `at` 时才用 `today`。命令行自动带上本机的日期和时间。只带 `today` 的，那天开始的都算已经到了；都不带的按 UTC 的现在算，完成重复的事项且没带 `at` 时必须带 `today`。`at`、`done_at` 的当地时刻换算需要同时带 `today` 和 `time`，未同时带时按 UTC 换算。`time` 要和 `today` 一起给。
- **批次**是改动记录里的序号，写操作的输出和 `log` 里都会给出，撤销时用它。

## 工具

| 工具 | 命令行 | 参数 | 作用 |
|---|---|---|---|
| `tree` | `tree` | | 文件夹树，每个文件夹里（含子文件夹）的待办数和可做数，有[描述](design.md#文件夹)的带上描述的第一行；共享的文件夹注明成员（只读的注明），别人共享给我的列在后面 |
| `list` | `ls [文件夹] [--all] [--limit 条数]` | `folder?`、`all?`、`limit?` | 文件夹的子文件夹和事项，按[文件夹内顺序](design.md#排序)；默认不含已完成；文件夹有描述时开头列出全文；文件夹里有 [AI 整理](ai.md)请求时开头注明；在共享的文件夹里时开头写共享人和成员 |
| `next` | `next [--folder 路径…] [--tag 标签…] [--within 天数] [--limit 条数] [--plugin ID…]` | `folders?`、`tags?`、`within?`、`limit?`、`plugins?` | 接下来：[我的事项](design/sharing.md)里可做的，按[接下来的顺序](design.md#排序)；给了 `folders` 只列这些文件夹（含子文件夹）里的，有 `/` 时就是全部；[不在“接下来”中显示](design.md#接下来)的文件夹不列，`folders` 里有它或它里面的文件夹时照样列；给了 `tags` 只列带其中任一个标签的，同[筛选](design/tags.md#筛选)；给了 `within` 只列[要赶的截止](design/dates.md#后续的截止)在今天起这么多天以内的，已逾期的也列，没有截止的不列：0 是已逾期和今天，7 同“接下来”的“7 天内”分组及以前；给了 `plugins` 时，事项另带这些插件放在标题后面的[小标签](design/plugins.md#运行)，小组件用 |
| `agenda` | `agenda [--from 日期] [--days 天数] [--done] [--folder 路径…] [--tag 标签…] [--plugin ID…]` | `from?`、`days?`、`done?`、`folders?`、`tags?`、`plugins?` | 日程：从 `from`（默认今天，可以早于今天）起几天（默认 7，最多 140）每天截止的[我的事项](design/sharing.md)，和共享的文件夹里[日历里别人的事项](design/sharing.md)，[重复](design/repeat.md#重复)事项以后的每一次也算，同[日历](design.md#日历)；前面另列截止日期在今天和 `from` 以前、还没完成的（`from` 以后的列在各自那天）；`done` 时每天另列截止在那天、已经完成或放弃的事项，和重复事项截止在那天的那一次的完成记录，同 App 日历在格子里写标题时；也写出这几天的[节日、节气和放假、补班](design/repeat.md#节日和放假)，写在日期后面，如“2027-02-05（明天，除夕，放假）：”，没有事项的日子只有这一行；`folders`、`plugins` 同 `next`，`plugins` 还给出这些插件这几天在日历上的[标记](design/plugins.md#运行) |
| `recap` | `recap [--from 日期] [--to 日期] [--folder 路径…] [--tag 标签…]` | `from?`、`to?`、`folders?`、`tags?` | [回顾](ui/recap.md)：从 `from`（默认本周的第一天，按 `prefs` 的一周的第一天）到 `to`（默认今天，最多 366 天）我的事项里完成了什么、还有什么逾期，同“已完成”页的回顾视图。完成的按文件夹分组：不重复的按完成时刻所在的当地日期（同时给了 `today` 和 `time` 时按当地时间换算，否则按 UTC），重复的按每次的完成记录合成一行，写次数和最近一次的日期；放弃的不算。已逾期是截止在这段时间里、已经过了、还没完成的，按截止先后。写日报、周报和总结时用 |
| `show` | `show <事项>` | `task` | 事项详情：标签、负责人、开始、截止、提醒、完成或放弃的时间（完成的带[用时](design.md#完成时间)）、完成次数和最近的完成记录（重复的事项）、前置、后续、附件（ID、名称、类型、大小）、来源、描述 |
| `search` | `search <关键词> [--limit 条数]` | `query`、`limit?` | 标题、描述或附件的名称里包含关键词的事项（不区分大小写），附件的名称对上的列出那些附件；关键词里的 `#早上` 是带这个标签的，见[标签](design/tags.md#搜索) |
| `graph` | `graph [文件夹] [--all] [--mermaid]` | `folder?`、`all?`、`mermaid?` | 文件夹（含子文件夹）里的事项和依赖，按先后顺序；连到外面的事项也列出并注明文件夹 |
| `log` | `log [批次] [-n 条数] [--before 批次] [--deleted] [--plugin 插件ID]` | `batch?`、`limit?`、`before?`、`deleted?`、`plugin?` | 最近的改动批次，默认 10，最多 100；包括别的成员在共享的文件夹里做的，写明是谁。每类变化最多写 3 个事项。`before` 只列这个批次之前的，用来往前翻；`deleted` 只列删除了事项、文件夹或附件的；`plugin` 只列这个插件做的；给了 `batch` 只看这一个批次，逐样列出改了什么，每样下面写改了的字段，改前和改后（添加、删除的写当时有值的字段；描述只写开头，全文在 `--json` 里），其他参数不起作用 |
| `tags` | `tags` | | 我的[标签](design/tags.md)：看得到的事项上的和在设置里建的、设了颜色、标记的，用得多的在前，各有几项待办，所在的[分组](design/tags.md#分组和顺序)、颜色、是否在月历上标出和倒数日 |
| `prefs` | `prefs` | | [跟着账号的设置](ui/settings.md#跟着账号的设置)：新事项默认带的提醒、放假补班的地区、所有事项显示倒数日、保留最近完成的事项数和一串做完前留不留在原处、快速添加放进的文件夹、标签的颜色和标记、保存的筛选 |
| `jobs` | `jobs` | | [AI 整理](ai.md)的请求：等待、整理中和失败的，失败的带原因，以及建议待用户确认的整理文件夹；整理完的请求已经变成事项，不在这里 |
| `plugins` | `plugins` | | 用户的[插件](design/plugins.md)：内置的日历、农历、节假日、倒数日、AI 整理、每日汇总、附件、回顾、日历订阅、邮件和推送，和装上的插件（名称、版本，加的主题，能退回的上一个版本，等用户同意的新版本，在停用名单上的原因，关掉了的自动更新，只能读写的文件夹），各自的 ID 和在哪些设备上启用（所有设备、所有手机、所有电脑、未启用，或列出的几台），有给 agent 的[动作](design/plugins.md#agent-和插件)的写它的说明和动作（ID、做什么、参数）；删除了、留着数据的插件的 ID；隐私锁和写入系统日历只能在那台设备上开关 |
| `devices` | `devices` | | 用户的设备：名称（有备注的后面写“备注：…”）、手机还是电脑、哪种 App、ID。网页和桌面 App 能[远程锁定](design.md#远程锁定和解锁)，另写开没开隐私锁、锁着还是开着；锁定请求还没回应的写“正在锁定，等待该设备联网”，2 分钟内的解锁请求写“正在解锁”。手机有自己的锁屏，锁它报错 |
| `ai_usage` | `usage [--days 天数] [--kind 种类] [--plugin 插件 ID] [--model 模型] [--before ID]` | `days?`、`kind?`、`plugin?`、`model?`、`before?` | AI 整理和插件调用模型的[用量](ai.md#用量)：近几天（默认 30，最多 90）的合计，和每次调用的种类、模型、token 数、用时和速度，新的在前，一次 50 条；`kind` 是 `organize`、`tidy`、`test` 或 `plugin`，`plugin` 只列这个插件的，`before` 只列这个 ID 之前的，用来往后翻 |
| `attachment` | `download <附件 ID> [-o 路径]` | `id` | 读一个[附件](design/attachments.md)：PNG、JPEG、WebP、GIF 图片（5 MB 以内）在 MCP 里作为图片返回，agent 能直接看；UTF-8 的文本文件（`text/` 开头的和 JSON，1 MB 以内）返回内容；其他文件只给名称、类型和大小。命令行的 `download` 不经过这个工具，直接下载文件，存到 `-o` 给的文件或目录，不给时存到当前目录；存到目录时用附件的名称（按[桌面 App](desktop.md#附件)的规则改成能用的文件名）。已有同名文件时报错，不覆盖 |
| `attachments` | `attachments [文件夹] [--name 关键词] [--limit 条数]` | `folder?`、`name?`、`limit?` | 文件夹（含子文件夹，不给时是看得到的全部）里事项的[附件](design/attachments.md)，完成、放弃了的事项也算，按添加的时间从新到旧：ID、名称、类型、大小、添加时间、所在事项的编号和标题；给了 `name` 只列名称里包含它的（不区分大小写）。同[附件页](ui/attachments.md#附件页) |
| `sync` | `sync` | | [本机模式](local.md#agent-接入)借网盘同步时[立即同步](local/drive.md#立即同步)：读完网盘里别的设备的改动、写完这台设备排着的再回答，之后读到的就是最新的；最多等 15 秒，没同步完的说明还在同步。同步受阻时报错并写明原因。连服务器、没在同步时直接回答 |
| `add` | `add <标题> [--folder] [-d 描述] [--start] [--due \| --due-after] [--remind] [--repeat [--repeat-from] [--repeat-until]] [--assign 用户名…] [--tag 标签…] [--after 编号…] [--before 编号…]` | `title`、`folder?`、`description?`、`start?`、`due?`、`due_after?`、`remind?`、`repeat?`、`repeat_from?`、`repeat_until?`、`assign?`、`tags?`、`after?`、`before?` | 添加一个事项；文件夹不存在时一起新建 |
| `edit` | `edit <事项> [--title] [-d 描述 \| --replace 原文 新文… \| --append 文本] [--start \| --no-start] [--due \| --due-after \| --no-due] [--remind \| --no-remind] [--repeat [--repeat-from] [--repeat-until] \| --no-repeat] [--this-time] [--assign 用户名…] [--unassign 用户名…] [--tag 标签…] [--untag 标签…] [--done-at 时间]` | `task`、`title?`、`description?`、`replace?`、`append?`、`start?`、`due?`、`due_after?`、`remind?`、`repeat?`、`repeat_from?`、`repeat_until?`、`this_time?`、`assign?`、`unassign?`、`tag?`、`untag?`、`done_at?` | 修改事项；`due`、`due_after`、`remind`、`repeat` 给 `null` 表示清除；按截止日期算的重复事项改 `due` 的日期时，`this_time` 为 true 是[仅修改本次](design/repeat.md#重复)，下一次仍按原来的日子算，`show` 里写“仅修改本次，原为 2026-12-15”，不给是修改本次及以后；描述的改法见[同时修改](#同时修改)；负责人、标签在现有的上面加、减；`done_at` 改已结束的事项的完成时间，重复事项只改最晚完成的那条记录（只用日期，改其他记录用 [HTTP API](api.md#改动)），写法同 `done` 的 `at`；只给日期时，已结束的事项保留原来的钟点 |
| `done` | `done <事项…> [--end-repeat] [--at 日期 [时间]]` | `tasks`、`today?`、`end_repeat?`、`at?` | 标为完成，输出因此变成可做的事项；重复的事项改为顺延，输出下一次的截止时间；做的是 `repeat_until` 前的最后一次的，直接完成。有重复事项且不给 `at` 时，必须给 `today`（用户当地的日期），命令行自动带上本机日期。`end_repeat` 让重复的事项结束重复、直接完成，用于打卡的长期事项全部做完时，见[总体设计](design/repeat.md#重复)。`at` 是完成于哪天（`2026-11-26`）或哪个时刻（`2026-11-26 14:00`），用于忘了勾、过后补记，日期不能早于 1970-01-01，也不能晚于现在；只给日期时钟点用现在的；重复的事项记为那天的完成，从完成那天算的从那天顺延，见[完成时间](design.md#完成时间) |
| `skip` | `skip <事项…>` | `tasks`、`today` | 跳过重复事项的这一次：和完成一样顺延到下一次，但不算完成，见[总体设计](design/repeat.md#重复)。已是最后一次的报错，用 `done --end-repeat`；不重复的事项报错。命令行自动带上本机日期 |
| `pause` | `pause <事项…>` | `tasks` | [暂停](design/repeat.md#暂停)重复的事项：不进 `next`、日历，不提醒，不挡着后续，截止日期不变。不重复的、已结束的报错，已暂停的不变 |
| `resume` | `resume <事项…>` | `tasks`、`today` | 恢复暂停的重复事项：截止已经过了的从今天接着算下一次，输出新的截止时间。没暂停的报错。命令行自动带上本机日期 |
| `drop` | `drop <事项…> [--with-after]` | `tasks`、`with_after?` | [放弃](design.md#放弃)：不做了，和完成一样不再挡着后续，输出因此变成可做的事项；重复的事项整个结束，只是这次不做用 `skip`。`with_after` 连同还没结束的后续（后续的后续也算）一起放弃。已经结束的报错 |
| `reopen` | `reopen <事项…>` | `tasks` | 重新打开已完成或放弃的事项；还在重复的事项撤销最近一次完成，同详情里的[“撤销上一次完成”](ui/dialogs.md)，找不到能撤销的那次时报错 |
| `mkdir` | `mkdir <路径> [-d 描述]` | `path`、`description?` | 新建文件夹，路径上缺的层级一起建；已存在时报错；`description` 是最后一层的描述 |
| `rename` | `rename <文件夹> <新名字>`、`rename --attachment <附件 ID> <新名字>` | `folder?`、`attachment?`、`name` | 文件夹或附件改名，`folder` 和 `attachment` 正好给一个 |
| `move` | `mv <事项或文件夹…> <目标文件夹>` | `tasks?`、`folders?`、`to` | 移动到已有的文件夹，`/` 是根目录；移进、移出共享的文件夹时去掉连到外面的依赖和看不到的负责人，并换成新主人的编号，输出里写明 |
| `style` | `style <文件夹> [--color 颜色 \| --no-color] [--icon 图标 \| --no-icon]` | `folder`、`color?`、`icon?` | 设文件夹的[颜色和图标](ui.md#文件夹的颜色和图标)，`null`（`--no-color`、`--no-icon`）改回默认；颜色和图标的取值见[数据模型](data-model.md#folders) |
| `sort` | `sort <文件夹> <manual\|due\|start\|created>` | `folder`、`by` | 设文件夹（`/` 是根目录）里事项的[排序方式](design.md#排序)：`manual` 自定义（手动顺序），`due` 按截止，`start` 按开始，`created` 按创建时间（新的在前）；有先后关系的一串照样排在一起。根目录的跟着账号的设置，不进改动记录 |
| `describe` | `describe <文件夹> <描述>`、`describe <文件夹> --clear` | `folder`、`description` | 改文件夹的[描述](design.md#文件夹)，Markdown，整段换掉；空字符串是清除 |
| `set_prefs` | `prefs [--language zh\|en \| --no-language] [--remind-timed 提醒… \| --no-remind-timed] [--remind-dated 提醒… \| --no-remind-dated] [--week-start monday\|sunday] [--holiday-region 地区] [--countdown-all true\|false] [--keep-done 0–20] [--keep-chains true\|false] [--add-to 路径 \| --no-add-to] [--new-tasks top\|bottom] [--hidden-from-next 路径… \| --no-hidden-from-next] [--calendar-only-mine 路径… \| --no-calendar-only-mine] [--tidy-prompts 名字=内容… \| --no-tidy-prompts] [--filters 名字=条件… \| --no-filters] [--ai-pictures keep\|drop\|auto]` | `language?`、`remind_timed?`、`remind_dated?`、`week_start?`、`holiday_region?`、`countdown_all?`、`keep_done?`、`keep_chains?`、`add_to?`、`new_tasks?`、`hidden_from_next?`、`calendar_only_mine?`、`tidy_prompts?`、`filters?`、`ai_pictures?` | 改[跟着账号的设置](ui/settings.md#跟着账号的设置)，只改给出的；有 `--no-…` 的几项给 `null` 改回默认，开关、`week_start`、`holiday_region`、`keep_done` 和 `ai_pictures` 直接给默认值；`holiday_region` 是[地区代码](api.md#跟着账号的设置)；`countdown_all` 是倒数日插件开着时所有事项都写还有几天；农历、节假日和倒数日开不开用 `enable`；提醒的写法同 `add` 的 `remind`，按开始算的写 `start …`，不能写指定时间；有具体时间的只能提前多久，只有日期的要写几点（整天的 `1d` 是提前一天 09:00）；`add_to` 是文件夹路径，`null` 改回用上次选的；`hidden_from_next` 是[不在“接下来”中显示](design.md#接下来)的文件夹的路径，整组换掉，`null` 一个不留；`calendar_only_mine` 是共享的文件夹的路径，日历和 `agenda` 里只列这些文件夹里我的事项，整组换掉；`tidy_prompts` 是“AI 整理事项”的快捷指令 `[{name, text}]`，整组换掉，`[]`（命令行只写 `--tidy-prompts`）一条不留，`null` 改回自带的那条；`filters` 是[保存的筛选](design/tags.md#保存的筛选) `[{name, folders?, tags?}]`，`folders` 是文件夹路径，整组换掉，命令行写成 `名字=/工作,#早上`；`ai_pictures` 是 AI 整理[识别过的图片](ai.md#附件)整理后留不留，`keep`、`drop`，`auto`（默认）由模型判断。命令行不给选项时同 `prefs`。不进改动记录，不能撤销 |
| `tag` | `tag <标签> [--rename 新名字] [--group 分组 \| --no-group \| --before 标签] [--color 颜色 \| --no-color] [--mark true\|false] [--countdown true\|false] [--delete]` | `name`、`rename?`、`group?`、`before?`、`color?`、`mark?`、`countdown?`、`delete?` | 标签[改名](design/tags.md#颜色和日历标记)（改成已有的就是合并）、放进[分组](design/tags.md#分组和顺序)（`group`，排在那一组最后，`null` 移到未分组）或排到另一个标签前面（`before`，进它的分组，和 `group` 不能一起给）、设颜色（取值同 `style`，`null` 改回默认）、是否在月历上标出和[倒数日](design/tags.md#颜色和日历标记)，或删除；只给名字时[新建](design/tags.md#标签是什么)这个标签（已有的报错），还没有事项带着也列在 `tags` 里。改名和删除只改我能编辑的事项，连同我的颜色、标记、倒数日和保存的筛选，可以撤销；新建、只改分组、顺序、颜色、标记和倒数日时同 `set_prefs`，不进改动记录。`delete` 不能和其他参数一起给 |
| `copy` | `cp <事项或文件夹> [目标文件夹] [--name 名字]` | `task?`、`folder?`、`to?`、`name?` | `task` 和 `folder` 正好给一个。[复制一份事项](design.md#事项)：副本是待办，带着附件，不连依赖；放在目标文件夹的最后，不给 `to` 就是原事项所在的文件夹，不在同一个共享的文件夹里就去掉负责人；`name` 只用于文件夹，改标题用 `edit`。[复制文件夹](design.md#文件夹)：连同子文件夹、事项、附件和它们之间的依赖，事项都是待办；放在目标文件夹的最后，不给 `to` 就在原文件夹的同一层（别人共享给我的文件夹在根目录）；不给 `name` 时用原名，那里已有同名的就叫“原名 副本”“原名 副本 2”…… |
| `delete` | `rm <事项或文件夹…>` | `tasks?`、`folders?` | 删除；文件夹连同里面的一切 |
| `dep_add` | `dep add <前置> <后续>` | `before`、`after` | 加依赖，成环时拒绝并列出环上的事项 |
| `dep_remove` | `dep rm <前置> <后续>` | `before`、`after` | 删依赖 |
| `attach` | `attach <事项> <文件…> [--name 名称]` | `task`、`name`、`data`、`type?` | 给事项加一个附件：`data` 是文件内容的 base64，最多 20 MB；`type` 不给时按扩展名推断，推断不出是 `application/octet-stream`。命令行每个文件一个批次，`--name` 只能和一个文件一起给。原样保存，不压缩 |
| `detach` | `detach <附件 ID…>` | `attachments` | 删除附件，可撤销 |
| `apply` | `apply <文件或 -> [--dry-run]` | `plan`、`dry_run?` | 按[计划](#计划)批量新建文件夹、事项和依赖 |
| `share` | `share <文件夹> <用户名…> [--view]` | `folder`、`users`、`view?` | 共享人把文件夹共享给这些人，或添加成员；已是成员的改成这次的[权限](design/sharing.md)：默认可编辑，`view` 时只读 |
| `unshare` | `unshare <文件夹> [用户名…]` | `folder`、`users?` | 共享人移除这些成员，不写就是停止共享；成员不写用户名就是自己退出 |
| `enable` | `enable <插件> <范围…>` | `plugin`、`on` | 设插件在哪些设备上启用：`plugin` 是 `plugins` 里的 ID 或名称；`on` 是 `all`（所有设备）、`phones`、`computers`（这三种包括以后登录的设备）、`none`（停用），或一台设备的名称或 ID、几台的列表（同 `lock` 的写法）；日历订阅、邮件和推送由服务端运行，只能 `all` 或 `none`。不进改动记录，不能撤销 |
| `auto_update` | `auto-update <插件> on\|off` | `plugin`、`on` | 设从 GitHub 装的插件是否每天自动更新：`plugin` 是 `plugins` 里的 ID 或名称，`on` 为 `false` 时有新版本记为等用户同意的（[安装和更新](design/plugins.md#安装和更新)）。仅在用户明确要求时用。不进改动记录，不能撤销 |
| `scope` | `scope <插件> [文件夹…]` | `plugin`、`folders?` | 设要了 `read`、`write` 权限的插件能读写哪些文件夹（[范围](design/plugins.md#权限)），其余的事项它读不到、改不了：`plugin` 是 `plugins` 里的 ID 或名称，`folders` 是文件夹的路径，连同子文件夹，不给时为所有事项。仅在用户明确要求时用。不进改动记录，不能撤销 |
| `install` | `install <plugin.zip 或 GitHub 仓库> [--on 范围…]` | `data` 或 `repo`、`on?` | [安装](design/plugins.md#安装和更新)插件，或给装上的换上新版本：`data` 是插件包 `plugin.zip` 的 base64，最多 20 MB，从文件安装；`repo` 是 GitHub 仓库 `所有者/仓库名` 或它的地址，安装它最新的 Release；检查同 [`POST /plugins/check`](api.md#插件)。命令行给的是存在的文件时从文件安装，否则当作仓库；`on` 写法同 `enable`，不给时新装的按插件适配的设备，只应在一台设备上运行的先不启用，换版本的不变。结果列出插件要的权限；装之前要向用户说明，经用户同意。等用户同意的新版本也用它装：从仓库再装一次。不进改动记录，不能撤销 |
| `rollback` | `rollback <插件>` | `plugin` | 把插件[退回上一个版本](design/plugins.md#安装和更新)：`plugin` 是 `plugins` 里的 ID 或名称；它的数据和小标签回到更新前，用新版本以后记下的会丢掉，之后不再自动更新到退掉的版本。只有更新过、留着上一个版本的能退回。退回前要向用户说明，经用户同意。不进改动记录，不能撤销 |
| `uninstall` | `uninstall <插件> [--keep-data]` | `plugin`、`keep_data?` | 删掉装上的插件和它的小标签，`plugin` 是 `plugins` 里的 ID 或名称；它的数据一起删掉，`keep_data` 时留着，重新安装后接着用；删除了、留着数据的用 ID 再删一次就删掉数据。内置插件不能删，用 `enable` 停用。不进改动记录，不能撤销 |
| `plugin_run` | `plugin-run <插件> <动作> [JSON 参数]` | `plugin`、`action`、`args?` | 运行插件给 agent 的[动作](design/plugins.md#agent-和插件)：`plugin` 是 `plugins` 里的 ID 或名称，`action` 是动作的 ID，`args` 是参数对象，按动作的 `params`。在用户开着 NextTodo、插件启用着、没锁定的一台设备上运行，最多等 30 秒，回答动作的结果；没有这样的设备时，能排队的（`queue`）排着等，回答“已排队”，其余报错，请用户打开 NextTodo 后再试。只读的动作（`changes: false`）只读的令牌也能用。动作做的改动同插件自己做的一样，按[插件的文件夹](design/plugins.md#插件的文件夹)的规则进改动记录、能撤销，来源写插件和令牌名；一个动作可能分几批改，不保证全做或全不做。没有改动 ID，见[重试](#重试) |
| `device` | `device <设备> [--name 名称 \| --no-name] [--note 备注 \| --no-note]` | `device`、`name?`、`note?` | 改一台设备的名称或备注，`device` 同 `lock` 的。`name` 是新名称，`null` 改回设备自己报的名称；`note` 是备注（最多 100 字，如“办公室的电脑”），`null` 去掉；至少给一个。改了名的，经它登录的会话在已登录的设备里也是这个名字。不进改动记录，不能撤销 |
| `lock` | `lock <设备> [--unlock]` | `device`、`unlock?` | [远程锁定或解锁](design.md#远程锁定和解锁)一台设备，`device` 是 `devices` 里写的名称（起了名的是起的名）或 ID，同名的几台用 ID。锁定在那台设备联网后生效；解锁只在 2 分钟内送到时生效，过了作废。锁屏上写的请求方是令牌名，用本人登录的命令行（如本机模式）写“命令行”。不进改动记录，不能撤销 |
| `undo` | `undo <批次>` | `batch` | 撤销一个批次，撤销本身也是一个新批次；看得到全部改动、也有权做的批次才能撤销，别的成员的也行 |

- 命令行里 `mv`、`rm` 的参数像编号的是事项，其余是文件夹。
- `list`、`next`、`search`、`attachments` 最多列出 `limit` 项，默认 50，最多 500；没列完时最后一行说明还有多少项。`list` 先列未完成的，再列已完成的。
- `edit` 的 `start` 给 `null`（命令行 `--no-start`）清除开始时间，`due` 同样；只写日期的 `start` 去掉原来的几点。改了截止或开始，开始晚于截止时报错。
- `edit` 给了 `due` 就不再是前置完成后的，给了 `due_after` 就不再按日期；两个不能一起给。只改 `remind` 时前置完成后的照旧。
- `add` 和 `apply` 的计划不给 `remind` 时，有截止、开始的带上[默认提醒](design/dates.md#提醒)；给 `[]` 的不带。
- `edit` 给了 `remind` 就整个换掉原来的提醒。只改 `due` 不给 `remind` 时，按截止算的提醒[跟着截止变](design/dates.md#提醒)：原来没有截止的带上默认提醒；有没有几点变了时，正好是原来那一行默认的换成另一行的，不是的保留，去掉几点时去掉提前多久的；清除截止时一起清除按它算的；开始时间同样；重复总是保留，清除截止时间时一起清除；新截止晚于 `repeat_until` 时报错。`repeat_from`、`repeat_until` 只能和 `repeat` 一起给：给了 `repeat` 就整个换掉，没给的按默认。
- 负责人只能是共享人和成员，只有共享的文件夹里的事项能设。`assign`、`unassign` 在服务端当时的负责人上加、减，两个人同时设也不会互相覆盖。
- [标签](design/tags.md)不用先建，加上就有；参数里写不写 `#` 都行。`tag`、`untag` 同 `assign`，在当时的标签上加、减；一个事项最多 10 个。
- 依赖只能连在同一处：私人的事项之间，或同一个共享的文件夹里的事项之间，见[依赖](design.md#依赖)。
- 每个写操作是一个批次，全部生效或全部不生效；重发不会重复生效，见[重试](#重试)。`plugin_run` 除外，它做什么由插件定。
- 只读令牌只能用前 18 个工具（查询和 `sync`），和 `plugin_run` 运行只读的动作。

## 计划

`apply` 的输入，命令行里写成 YAML 文件，MCP 和工具接口里是同样结构的 JSON：

```yaml
folder: /工作/网站改版        # 可选，默认根目录；不存在就新建，缺的层级一起建
tasks:
  - ref: design              # 可选，计划内的临时名字，供 after、before 引用
    title: 出设计稿           # 必填
    due: 2026-11-20 18:00
    remind: 60
    repeat: 1w                # 可选，写法同 add；repeat_from、repeat_until 也可以写
  - ref: review
    title: 根据评审意见改稿
    after: [design]
    due_after: 3d             # 可选，代替 due：前置都完成后 3 天内
  - ref: api
    title: 写接口
    folder: 后端              # 可选，相对上面的 folder；以 / 开头是完整路径，以 @ 开头是别人共享给我的（@alice/装修）；不存在就新建
    description: |
      - [ ] 登录
      - [ ] 列表
  - title: 联调
    after: [design, api, 42]  # 前置：计划里的 ref，或已有事项的编号（42 或 "#42"）
    before: [43]              # 后续，写法同上
```

- 事项按列出的顺序排在各自文件夹的最后。
- `ref` 在计划内不能重复，也不能写成编号的样子（`42`、`#42`、`@alice#42`），免得和已有事项混淆；引用可以指向列表里靠后的事项。
- 共享的文件夹里的事项可以写负责人 `assign: [bob, carol]`，规则同 `add`；标签写 `tags: [早上, 电话]`。
- 一个计划最多产生 1000 个操作。
- `--dry-run`（`dry_run: true`）完整校验一遍并输出会发生的变化，但不保存。

## 同时修改

agent 和用户可能同时在改同一项：

- 每个写操作在服务端的一个事务里完成，编号、路径和描述都按那一刻的数据解析，全部生效或全部不生效。
- 修改只涉及给出的字段：agent 改截止时间、用户同时改标题，两边都保留。
- 改描述时用 `replace` 或 `append`，不要读出整段、改完再整段写回：
  - `replace` 是 `[{old, new}, …]`（命令行 `--replace 原文 新文`，可以重复），在服务端当时的描述上依次替换。`old` 必须恰好出现一次：找不到说明那里已被改过，报冲突，先 `show` 再改；出现多次时报错，多带一些上下文。
  - `append` 在描述末尾另起一行追加。
  - 两者可以同时给，先替换再追加。只发改动的那一段，用户同时改了描述的其他地方也不会被覆盖。
  - `description` 仍然整段替换，适合新写或重写，不能和前两者同时给。
- 撤销按字段进行：一个字段在那个批次之后又被改过，就保留现在的值，不会撤掉别人后来的修改。
- 用户在 App 里编辑标题或描述时，它在别处被改了的话，保存时 App 会提示，让用户选用哪一份，见[详情](design.md#详情)。

## 输出

默认输出简洁的中文文本，给人和 agent 读；命令行加 `--json` 输出结构化数据。

事项一行一个，依次是编号、状态（`next` 里都可做，不写；`agenda` 里重复事项以后的一次也不写）、标题，后面用 ` · ` 接文件夹（在 `next`、`agenda`、`search` 和连到外面的事项上）、负责人（“负责 bob、carol”）、截止时间、[关联进度](design.md#关联进度)（在 `next` 上）、解锁数、标签（“标签 早上、电话”）、要赶的[后续的截止](design/dates.md#后续的截止)（在 `next` 上，“后续 #14 交报告 2026-11-27 截止”，设了截止但晚于后续的是“截止晚于后续 #14 交报告（2026-11-27）”）：

```text
$ nexttodo ls 工作/网站改版
/工作/网站改版
  AI 整理：等待 1、失败 1（用 jobs 查看）
  后端/（待办 1，可做 1）
  #12 [可做] 出设计稿 · 截止 2026-11-20 18:00 · 解锁 1 项
  #16 [等 2 项] 联调

$ nexttodo next
#12 出设计稿 · /工作/网站改版 · 截止 2026-11-20 18:00 · 第 1/3 步 · 解锁 1 项
#15 写接口 · /工作/网站改版/后端 · 第 1/3 步

$ nexttodo graph 工作
#12 [可做] 出设计稿
#15 [可做] 写接口 · /工作/网站改版/后端
#16 [等 2 项] 联调 ← #12, #15
#20 [等 1 项] 上线 · /生活 ← #16
```

- 状态：`[可做]`、`[等 N 项]`（还有 N 个前置没完成）、`[2026-11-14 09:30 开始]`（还没到开始时间，没设几点的写 `[2026-11-14 开始]`；两样都等的是 `[等 N 项，2026-11-14 开始]`）、`[已完成]`。“第 2/5 步”是沿着先后关系，这一项是第 2 步、共 5 步。“解锁 N 项”是做完它就能开始的后续数。
- 列表没列完时，最后一行是 `另有 N 项未列出，可调大 limit`。
- 别人共享给我的文件夹里的事项，编号写成 `@alice#42`，文件夹写成 `@alice/装修`，和输入时一样。
- 列表里的标题是全文；写操作的结果、`log` 和 `show` 的前置、后续只是提到事项，标题超过 30 字时截成前 30 字加“…”，全文用 `show` 看。
- 写操作输出实际发生的变化，同类合并成一行，最后一行是批次：

  ```text
  新建文件夹 /工作/网站改版
  添加 3 项：#57 出设计稿、#58 写接口、#59 联调
  添加 3 条依赖：#57 → #59、#58 → #59、#42 → #59
  批次 128，可撤销
  ```

- 时间显示为“3 分钟前”“2 天前”，不涉及时区；截止时间按原样显示。
- 出错时输出服务端的错误说明，命令行退出码为 1。

`--json` 的数据：

| 工具 | 数据 |
|---|---|
| 事项 | `{id, number, title, status, folder}`；`status` 是 `ready`、`waiting`、`paused`、`done`、`dropped`（`paused` 见[暂停](design/repeat.md#暂停)），`folder` 是路径；别人共享给我的文件夹里的事项另有 `owner`（共享人的用户名，引用写成 `@owner#number`），有负责人时另有 `assignees`（用户名），有标签时另有 `tags`；`waiting_on`（还在等的前置数）、`unlocks`（解锁数）不为 0 时才有，`start`、`due`、`due_after`（同 API 的写法 `{days, time, reminders}`）、`start_reminders`、`remind_at`（同 API）、`done_at`、`completions`（`{count, last}`，重复的事项完成过时，同 API：做过几次，含删除了[完成记录](design/repeat.md#重复)的那几次，App 按它认是哪一次；`show` 的文字里不算删除了的）有值时才有 |
| `tree` | `[{path, name, depth, pending, ready}]`，先序排列，第一项是根目录，别人共享给我的文件夹在最后；共享的文件夹另有 `owner`、`members` 和其中只读的 `viewers`（用户名），设了颜色或图标的另有 `color`、`icon`，有描述的另有 `description`（第一行） |
| `list` | `{folder, folders: [{path, name, pending, ready}], tasks: [事项], total}`，`total` 是没截断时的事项数；文件夹有描述时另有 `description`（全文）；[排序方式](design.md#排序)不是自定义时另有 `sort_by`（`due`、`start`、`created`）；有 AI 整理请求时另有 `jobs: {waiting, running, failed, ready}`，只含不为 0 的；在共享的文件夹里时另有 `owner`、`members` 和 `viewers` |
| `next` | `{tasks: [事项], total}`；有前置或后续的事项另有 `step: [2, 5]`（第几步、共几步）；要赶[后续的截止](design/dates.md#后续的截止)的另有 `due_by: {date, time?, number, title, tags?}`（那一项的截止和编号、标题、标签）；我的事项和[日历里别人的事项](design/sharing.md)里有还没到开始时间的，或者有后续没结束、没[暂停](design/repeat.md#暂停)的[重复事项](design/repeat.md#重复)这一次还没开始的（包括交给别人的，它开始时，前面的事项要赶的截止可能变；暂停的都不算），另有 `next_start`：其中最早的那个时刻（`2026-11-14` 或 `2026-11-14 09:30`），到时列表、顺序、`due_by` 或日程里哪些能做可能变，可以再取一次；它不受 `folders` 和 `limit` 限制；给了 `plugins` 时，有这些插件放在标题后面的小标签的事项另有 `badges: [{plugin, text, color}]`，按 `plugins` 的先后 |
| `agenda` | `{overdue: [事项], days: [{date, tasks: [事项], done?: [事项]}], marks}`：`overdue` 是截止日期在今天和 `from` 以前、还没完成的，按截止时间；`days` 只有有事项的日子，按日期；`done` 只在给了 `done` 时有，那天没有就不写，按截止时间，完成记录另有 `done_on`（那一次完成的日期）；每天里有具体时间的按时间排在前面；重复事项以后的一次另有 `later: true`，它的 `due` 仍是现在这一次的，有开始时间的另有那一次的开始日期 `later_start`（同完成时一样随截止日期[顺延](design/repeat.md#重复)，[月历小组件](android/widgets.md#月历)按它画跨天的横条）；不是我的事项的另有 `mine: false`，只读文件夹里的另有 `editable: false`；`marks` 是这几天里有节日、节气或放假、补班的日子，`{date, name?, festival?, term?, holiday?}`，按日期，`holiday` 是 `off`（放假）或 `work`（补班），按设置里的[节假日](design/repeat.md#其他地区)，不标时没有；`name` 是中国大陆以外的地区那天的假期名，如“独立日补假”，和节日同名的不另写 `festival`；不受 `folders` 限制；给了 `plugins` 时，事项同 `next` 带 `badges`，另有 `plugin_marks: [{date, plugin, text, color}]`，这几天里这些插件标记的日子，同一天按 `plugins` 的先后取第一个，按日期 |
| `recap` | `{from, to, done: [事项], overdue: [事项]}`：`done` 按文件夹再按最近一次完成的日期，每项另有 `times`（这段时间里完成了几次）和 `last_done`（最近一次的日期）；`overdue` 按截止时间 |
| `show` | 事项加上 `created_at, updated_at`；`description`、`created_by`、`updated_by`（用户名，自己时没有）、`created_via`、`updated_via`（令牌名，没用令牌时没有）、`before: [事项]`、`after: [事项]` 有内容时才有 |
| `search` | `{tasks: [事项], total}`；附件的名称对上的事项另有 `attachments: [{id, name}]` |
| `attachments` | `{attachments: [{id, name, type, size, created_at, task: {number, title, status}}], total}`，`created_at` 是毫秒；别人共享给我的文件夹里的事项另有 `owner` |
| `graph` | `{tasks: [事项], edges: [{before, after}]}`，边用编号，别人共享给我的文件夹里的事项写成 `"@alice#42"` |
| `log` | `[{batch, id, user, actor, plugin, source, created_at, summary, head, changes, undoes, undone}]`，`id` 是这个改动的 ID（API 的 `undo` 操作用它）；`user` 是做的人的用户名，自己为 `null`；`actor` 是令牌名，没用令牌为 `null`；`plugin` 是做的插件的 ID，不是插件做的为 `null`；`source` 是文字里写的来源，如“本人（iPhone）”“插件“番茄钟””；`head` 是[改动记录](ui/history.md)的列表里这一条的写法 `{kind, verb, title, detail, task}`：`kind` 是主要的那类变化，如 `task_created`、`task_done`、`task_edited`、`task_moved`、`folder_deleted`，撤销一个批次的为 `undo`；`verb` 是它的说法（“完成”）；`title` 是改的东西的名字，改了好几样的是总数（“添加 12 项”）；`detail` 是做了什么（“修改截止、提醒”）或是哪几样，还改了别的后面写“，连同其他 N 处改动”；同一样东西改了几次的算一样；`task` 是这一批只改了一个事项时它的 id（同步数据里事项的 `id`），否则为 `null`；`changes` 是每类变化一行，列出的事项和 `summary` 一样多；`undoes` 是撤销的批次号，只有整批就是撤销一个批次时才有（应用里的撤销都是这样），否则、或那个批次已不在记录里的为 `null`；`undone` 是已经撤销了（同[改动记录](design/history.md)：撤销和撤销的撤销连成一串，和最新的一次方向相反的）。给了 `batch` 时另有 `items: [{text, change, fields: [{field, name, before, after}]}]`：改的每样东西一项，按改动的先后，`text` 是它的那一行（如“修改 #8 整理报销单”，事项的标题写全），`change` 是 `created`、`updated` 或 `deleted`：添加的事项、文件夹、依赖、附件、AI 整理请求和成员是 `created`，删除、移除的是 `deleted`；`name` 是字段的中文名（如“截止”），`field` 是 `title`、`description`、`folder`、`number`、`start`、`due`、`reminders`、`repeat`、`assignees`、`tags`、`completions`、`order`、`name`、`parent`、`color`、`icon`、`sort_by`、`show`（插件的文件夹出现在哪里，如“日历、提醒”，全部是“各处”）、`holder` 之一，`before`、`after` 是文字里的写法（如“2026-11-20 18:00”“提前 1 小时、当天 09:00”“每周一”），颜色和图标是代码，没有值、或者是添加（删除）的另一边为 `null`，`order` 两边都是 `null` |
| `tags` | `{tags: [{name, open, all, group?, color?, mark?, countdown?}]}`：`open` 是带它的待办数，`all` 连已完成的；`group`、`color`、`mark`、`countdown` 设了才有；顺序同文字（我排的顺序在设置的 `tag_styles` 里） |
| `prefs` | `{language, remind_timed, remind_dated, week_start, holiday_region, countdown_all, keep_done, keep_chains, add_to, new_tasks, root_sort_by, hidden_from_next, calendar_only_mine, tidy_prompts, tag_styles, filters, ai_pictures}`，写法同 `set_prefs`，没设的是默认值；`root_sort_by` 用 `sort` 改，自定义为 `null`；`tag_styles` 是 `[{name, group?, color?, mark?, countdown?}]`，按标签的顺序，`filters` 是 `[{name, folders, tags}]`，`folders` 是路径；`add_to` 是文件夹路径，不固定时为 `null`；固定的文件夹删了或退出了共享时也是 `null`，另有 `add_to_gone: true` |
| `jobs` | `[{id, kind, start, folder, state, updated_at}]`，`kind` 是 `organize` 或 `tidy`，`start` 是原文开头，`state` 是 `waiting`、`running`、`failed`、`ready`，失败的另有 `error` |
| `plugins` | `[{id, name, on}]`，`on` 是 `all`、`phones`、`computers`、`none` 或设备 ID 的列表；装上的插件另有 `version`、`description`、`permissions`、`network`、`screens`，同 [`plugin.json`](design/plugins.md#插件包)，和 `themes`（加的主题 `[{id, name}]`）、`previous`（能退回的上一个版本）、`pending`（等用户同意的新版本：要更多权限的，或关掉了自动更新时的）、`blocked`（在停用名单上的原因）、`auto_update`（关掉了自动更新时为 `false`）、`scope`（只能读写的文件夹的路径，见[范围](design/plugins.md#权限)）、`agent`（给 agent 的说明和动作 `{about?, actions: [{id, description, params, changes?, queue?}]}`，文字用界面的语言），没有时不写 |
| `devices` | `[{id, name, app, kind, pin, alias?, note?, locked, request?}]`，`alias` 是用户给它起的名字（文字里写它），`note` 是备注，`app` 是哪种 App，`kind` 是手机还是电脑，`pin` 是开了隐私锁（没开的锁上后用账号密码解锁），`request` 是还没回应的请求 `{lock, by, at}`：锁定还是解锁、请求方、请求的时间（毫秒） |
| `plugin_run` | `{result}`，`result` 是动作给的 JSON；排队的是 `{queued: true}` |
| `ai_usage` | 同接口 `GET /ai/usage` 的回复，见[用量](ai.md#用量) |
| `sync` | `{syncing, done, synced_at}`：`syncing` 是在不在借网盘同步，为 false 时没有另外两项；`done` 是这次在 15 秒内同步完没有；`synced_at` 是上次同步完的时间，毫秒 |
| 写操作 | `{batch, changes: [变化]}`，预览时 `batch` 为 `null`；完成事项后有事项因此可做时另有 `unlocked: [事项]` |
| `device`、`lock` | `{batch, device}`，`device` 同 `devices` 的一项 |
| `attach`（命令行） | 每个文件一项写操作的数据，按给出的顺序组成一个数组；中途失败时只列已经加上的，再报错，退出码为 1 |
| `download`（命令行） | `{id, name, path}`：附件 ID、附件的名称、实际存到的路径 |

写操作的变化只说做了什么，不带事项的内容。一处改动同时做了几件事（比如撤销时一项既重新打开又改回了标题，一个文件夹既改名又移动），每件各列一条，文件夹都用这处改动之前的路径：

| `kind` | 其他字段 |
|---|---|
| `folder_created`、`folder_sorted`、`folder_deleted` | `folder`：路径 |
| `folder_renamed` | `folder`：原路径；`name`：新名字 |
| `folder_sort_by` | `folder`：路径；`sort_by`：改成的[排序方式](design.md#排序)，自定义是 `null` |
| `folder_styled` | `folder`：路径；`color`、`icon`：改成的值，改回默认的是 `null`，没改的没有 |
| `folder_moved` | `folder`：原路径；`to`：新路径 |
| `folder_described` | `folder`：路径 |
| `folder_shown` | `folder`：路径；`show`：插件改成的[出现的位置](design/plugins.md#插件的文件夹)，全部是 `null` |
| `task_created`、`task_done`、`task_dropped`、`task_reopened`、`task_paused`、`task_resumed`、`task_deleted` | `task`：编号；`task_paused`、`task_resumed` 是[暂停](design/repeat.md#暂停)和恢复 |
| `task_moved` | `task`；`to`：文件夹路径；换了编号时另有 `number`：新编号 |
| `task_repeated` | `task`；`due`：重复事项完成、跳过或[恢复](design/repeat.md#暂停)后顺延到的截止日期；按完成日算的提前完成时，可能和原来同一天或更早 |
| `task_edited` | `task`；`fields`：改了的字段，`title`、`description`、`start`（开始日期或时刻）、`due`（含按截止算的提醒）、`reminders`（按开始时间算的和指定时间的提醒）、`completions`（重复事项完成的次数，撤销一次完成时会变）、`assignees`、`order`（在同一文件夹里的顺序）。改一条完成记录的，`fields` 是 `["completion"]`，另有 `number`（事项编号）、`due`、`again`、`done`：改日子的还有 `before`（原来的日子），删除、恢复的还有 `deleted` |
| `attachment_added`、`attachment_deleted` | `attachment`：附件 ID；`name`：名称；`task`：所属事项的编号，属于 AI 整理请求的是 `null` |
| `attachment_renamed` | `attachment`；`name`：新名称 |
| `attachment_saved` | `attachment`；`task`：所属事项的编号。电脑上改了[存回](design/attachments.md#电脑上改了自动存回)，换了内容 |
| `attachment_moved` | `attachment`；`task`：移到的事项编号，移回 AI 整理请求的是 `null` |
| `member_added`、`member_removed` | `folder`：路径；`user`：用户名 |
| `member_role` | `folder`：路径；`user`：用户名；`role`：`edit`（可编辑）或 `view`（只读） |
| `person_renamed` | `user`：用户名；`name`：新的显示名 |
| `dep_added`、`dep_removed` | `before`、`after`：编号 |
| `job_created`、`job_started`、`job_retried`、`job_ready`、`job_deleted` | `job`：请求 ID |
| `job_failed` | `job`；`error`：原因 |

需要改动前后完整内容的程序用 [`/changes`](api.md#端点)。

## 命令行

安装：

- **桌面 App**：在设置的“命令行”一组点“安装”，App 更新时命令行一起更新，见[桌面 App](desktop.md#命令行)。
- **从服务器**：服务端带着同一版本的命令行和安装脚本，[一句话接入](design/agent-setup.md#命令行从哪下载)用的就是它们：macOS、Linux 上 `curl -fsSL <服务器>/install.sh | NEXTTODO_FROM=<服务器> sh`，Windows 的 PowerShell 里 `$env:NEXTTODO_FROM = "<服务器>"; irm <服务器>/install.ps1 | iex`。
- **macOS 和 Linux**：运行安装脚本（`apps/site/public/install.sh`，随官网发布）。它下载最新版到 `~/.local/bin`，这个目录不在 `PATH` 里时，给出要加进 shell 配置文件的一行：

  ```sh
  curl -fsSL https://juniexd.github.io/NextTodo/install.sh | sh
  ```

- **手动下载**：从 [Releases](https://github.com/JunieXD/NextTodo/releases/latest) 下载对应平台的文件，改名为 `nexttodo`（Windows 是 `nexttodo.exe`），放进 `PATH` 里的目录。macOS 会拦下用浏览器下载的文件，下载后运行 `xattr -d com.apple.quarantine <文件>`。

  | 平台 | 文件 |
  |---|---|
  | macOS（Apple 芯片） | `nexttodo-macos-arm64` |
  | macOS（Intel） | `nexttodo-macos-x64` |
  | Linux x64 | `nexttodo-linux-x64` |
  | Linux arm64 | `nexttodo-linux-arm64` |
  | Windows x64 | `nexttodo-windows-x64.exe` |

  Windows 上在资源管理器里双击它（不带参数，窗口是为它开的）时，它不打印帮助就关掉，而是说明这是命令行工具、App 要下载 `NextTodo-windows-x64-setup.exe`，按回车再关：发布页上两个文件挨着，有人下错了以为 App 打不开。

  本 fork 的 Windows 便携版和 Scoop 版把命令行随 App 提供（`bin\nexttodo.exe`，Scoop 下为 `nexttodo` shim），不需要单独下载 `nexttodo-windows-x64.exe`；见[桌面 App](desktop.md#命令行)。

- **从源码**：装了 Rust 的，运行 `cargo install --git https://github.com/JunieXD/NextTodo nexttodo-cli`。

装好后登录，再把 skill 装给 agent：

```sh
nexttodo login --url https://todo.example.com --name "Claude Code"
nexttodo skill install                   # 见 Skill
```

- 命令行和服务端用同一个版本：服务端升级后，桌面 App 里装的随 App 更新，其他方式装的重新装一次；`nexttodo --version` 显示版本。
- 也可以不登录，在 App 的“接入 agent”弹窗里手动生成令牌，用它设置下面的环境变量，令牌页面会给出填好的写法。

- `login` 用用户名和密码登录，生成一个以 `--name` 命名（默认“命令行”）的读写令牌，加 `--read-only` 生成只读令牌。令牌存在 `~/.config/nexttodo/config.json`（权限 600），登录用的会话随即注销。
- `login --code <接入码>` 不用用户名和密码，用[一句话接入](design/agent-setup.md#接入码)里的接入码换令牌，权限由接入码定。`--url local` 时连这台电脑上本机模式的 App，只能用接入码。
- 配置文件只存一份登录，后登录的覆盖先登录的。环境变量 `NEXTTODO_URL`、`NEXTTODO_TOKEN` 优先于配置文件，可以给不同的 agent 用不同的令牌，改动记录里就能分清是谁做的。
- `NEXTTODO_URL` 写 `local`（或配置文件里存的是 `local`）时，连这台电脑上[本机模式](local.md#agent-接入)的 App。
- 网络出错时，写操作用同一个改动 ID 自动重试两次，不会重复生效；`--request-id` 指定改动 ID，见[重试](#重试)。
- `nexttodo export [<文件>]` 把这个账号的数据下载成备份文件，默认存成当前目录下的 `NextTodo-<用户名>-<日期>.tar`，不覆盖已有的文件（先写 `.partial`，下完再改名；`.partial` 已经有了就停下，可能是另一个导出正在写）；`nexttodo import <备份文件>` 把本机模式的备份（或导出的文件）加进这个账号，输出加了多少和批次号，用 `nexttodo undo <批次>` 撤销；没收到回复时提示加上 `--request-id` 重发，不会导入两次。连本机模式时这两个命令提示用 App 的备份和恢复。见[搬到服务器和搬回本机](local/backup.md#搬到服务器和搬回本机)。

## MCP

- 地址 `https://todo.example.com/mcp`，请求头 `Authorization: Bearer <令牌>`。
- [本机模式](local.md#agent-接入)下地址每次启动都变，改用命令行的 `nexttodo mcp` 转接（stdio）：它把每条消息转给 `NEXTTODO_URL` 指向的服务端。
- 连接时服务端给出一段使用说明（MCP 的 `instructions`），是 [Skill](#skill) 的要点：只接 MCP、不装 skill，agent 也知道该怎么用。
- 工具的结果是上面的文本；出错时返回 `isError` 和错误说明。`attachment` 读到图片时，结果里在文本后面另有一个图片内容块。
- 查询工具标注为只读，`delete` 标注为破坏性，客户端可以据此决定是否需要确认。

Claude Code：

```sh
claude mcp add --transport http nexttodo https://todo.example.com/mcp --header "Authorization: Bearer <令牌>"
```

Codex（`~/.codex/config.toml`）：

```toml
[mcp_servers.nexttodo]
url = "https://todo.example.com/mcp"
bearer_token_env_var = "NEXTTODO_TOKEN"
```

## 工具接口

- `GET /api/v1/tools`：工具列表，每项 `{name, description, input_schema}`，和 MCP 的 `tools/list` 相同。
- `POST /api/v1/tools/{name}`：请求体是参数 JSON（最大 28 MB，够 `attach` 带上 20 MB 文件的 base64），返回 `{text, data}`；`attachment` 的 `data` 里，图片的内容是 base64 的 `image`，文本文件的是 `text`；读工具还返回 `seq`：结果包含到这个序号为止的全部改动，编号同 [`/changes`](api.md#端点)。错误格式同 [API](api.md#错误)。
- 写操作的改动 ID 用请求头 `Idempotency-Key: <uuidv7>` 或参数 `request_id` 给，见[重试](#重试)。

## 重试

每个写操作都有一个改动 ID。用同一个 ID 重发，生效过的不会再生效一次，原样返回第一次的结果（90 天内；超过保留期，或者这个 ID 是 App 提交的改动 ID 时，只返回批次号）。

| 入口 | 改动 ID |
|---|---|
| 命令行 | 每条写命令自动生成，网络出错时用它自动重试两次；都没有回应，或者网关（反向代理）代为回答 502、503、504 时，错误里给出它；`--request-id <uuidv7>` 指定 |
| MCP | 写工具的参数 `request_id`（UUIDv7），不给时服务端生成 |
| 工具接口 | 请求头 `Idempotency-Key` 或参数 `request_id`，都给时必须相同，否则 400 |

`plugin_run` 没有改动 ID：调用一次就运行一次动作，命令行也不自动重试。没收到回应，或者回答说设备断开、插件没在 30 秒内回答时，动作可能已经或稍后生效，看改动记录确认后再决定是否重发。

[本机模式](local/drive.md#排定先后)借网盘同步时，有改动 ID 的写操作最多等 15 秒，还没写进网盘的返回 503：

- `unavailable`：还没发出，没有生效，可以直接重发。
- `outcome_unknown`：已经发出，网盘没有回应，可能已经生效。`details.mutation_id` 是这次的改动 ID，MCP 的错误说明末尾写作“request_id：<ID>”，命令行的写作“--request-id <ID>”。用它原样重发：已经生效的返回第一次的结果，还在等网盘的再等一次。

## Skill

`skills/nexttodo/SKILL.md` 教 agent 什么时候用、怎么用 NextTodo，`skills/nexttodo-plugin/SKILL.md` 教它写 NextTodo 的[插件](design/plugins.md#开发)。命令行带着同一版本的这两份，用它安装：

```sh
nexttodo skill install                   # 装到本机已有的 Claude Code、Codex：~/.claude/skills、~/.codex/skills
nexttodo skill install --dir <目录>       # 装到其他 agent 的 skill 目录，可以给多个
```

- 写到 `<目录>/nexttodo/SKILL.md` 和 `<目录>/nexttodo-plugin/SKILL.md`，覆盖已有的；升级命令行后再运行一次。
- 不支持 skill 的 agent 运行 `nexttodo skill show`（写插件的是 `nexttodo skill show nexttodo-plugin`），它打印同一份内容，由 agent 记进自己的长期记忆或规则文件。
- `<目录>/<名字>` 是链接时跳过，比如开发时把它链接到了仓库里的 `skills/nexttodo`。
