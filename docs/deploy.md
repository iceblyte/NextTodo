# 部署

NextTodo 的服务端和网页端在同一个 Docker 镜像里，部署一次，网页、Android、iOS、鸿蒙、macOS、Windows 和 Linux 就都能连上；不用 Docker 的，见[不用 Docker](#不用-docker)。决策见[总体设计](design.md#部署)。

## 用 Docker 部署

需要一台装了 Docker 和 Docker Compose 的 Linux 服务器（amd64 或 arm64），以及受信任的 HTTPS 证书（[直接用 HTTP](#直接用-http) 的不用）：一般给域名申请，没有能用的域名时也可以给公网 IP 申请 Let's Encrypt 的短期证书，配置见官网的[只用 IP 地址](https://juniexd.github.io/NextTodo/guide/server#ip)。

```sh
mkdir nexttodo && cd nexttodo
curl -fsSLO https://raw.githubusercontent.com/JunieXD/NextTodo/main/deploy/compose.yaml
mkdir data && sudo chown 65534:65534 data
docker compose up -d
docker compose logs nexttodo | grep "setup code"
```

然后打开网页，创建第一个管理员，见下面的[第一个管理员](#第一个管理员)。

- 服务端以 65534 用户运行，`data/` 要归它所有，里面是 SQLite 数据库、每日快照和附件的文件（`files/`）。
- 默认只监听本机的 `127.0.0.1:8080`，交给同一台机器上的反向代理。换端口在同目录的 `.env` 里写 `NEXTTODO_PORT=8790`。
- 默认跟随最新版本（`latest`）。要固定版本，在 `.env` 里写 `NEXTTODO_IMAGE=ghcr.io/juniexd/nexttodo:<版本号>`，版本号见 [Releases](https://github.com/JunieXD/NextTodo/releases)。
- Docker Hub 上的 `juniexd/nexttodo` 是同一个镜像，NAS 的 Docker 界面搜得到。连不上 `ghcr.io` 的服务器（中国大陆常见），把 `NEXTTODO_IMAGE` 换成第三方 GHCR 镜像站上的地址，或者 Docker Hub 上的（用得上 Docker Hub 的加速；那里只有开始同步以后的版本），做法见官网的[部署服务器](https://juniexd.github.io/NextTodo/guide/server#start)。
- [AI 整理](ai.md)的配置要同步到服务器（提交后设备可以离线），在 `.env` 里写 `NEXTTODO_SECRET_KEY=<32 字节的 base64>`，可以用 `openssl rand -base64 32` 生成。服务端用它加密用户的 API 密钥，它不在 `data/` 里，数据库和快照单独泄露时密钥仍然安全。不设置时，配置只能保存在各自的设备上。换掉或丢了它，已保存的 API 密钥就解不开，要在设置里重新填写。
- 要发[邮件提醒](design/push.md)，管理员在设置 → 服务器 →“发信邮箱”里配置，见[发信邮箱](design/push.md#发信邮箱)。以前写在 `.env` 里的 `NEXTTODO_SMTP_` 开头的几项和 `NEXTTODO_MAIL_FROM` 在升级后第一次启动时导入，之后可以删掉。
- 想让 AI 整理用这台机器或它所在网络里的模型（比如 Ollama），在设置 → 服务器 →“网络”里打开“允许连接内网地址”。这样模型的接口地址可以是内网地址，也可以用 `http://`，见 [AI 整理](ai.md#保存位置和安全)。以前在 `compose.yaml` 里写的 `NEXTTODO_AI_PRIVATE_NETWORK` 在升级后第一次启动时导入，之后可以删掉。
  - 默认不行，免得这台服务器上的用户借它访问它所在的内网，所以只在信任所有用户时打开。
  - 服务端在容器里，`127.0.0.1` 是容器自己：同一台机器上的 Ollama，地址要填这台机器的局域网 IP，并让 Ollama 只监听这个地址（`OLLAMA_HOST=<局域网 IP>`）。Ollama 没有密码，不能监听公网地址。
- 要连的服务（AI 接口、群机器人和 Webhook、发信服务器、网盘）用自己的 CA 签发证书时，把 CA 证书（PEM，几个可以放在一个文件里）放进 `nexttodo` 目录，在 `compose.yaml` 的 `volumes` 下加一行 `- ./ca.pem:/ca.pem:ro`，`environment` 下加 `SSL_CERT_FILE: /ca.pem`，再 `docker compose up -d`。内置的根证书照常认，见[对外请求的证书](design.md#对外请求的证书)。
- 其他人用邀请码注册：管理员在设置“服务器”的“邀请注册”一组里生成邀请码或复制邀请链接。
- 有人忘了密码、要删除账号，见[管理账号](#管理账号)。
- 用 Portainer 这类界面部署、没有 compose 目录的，把这里命令中的 `docker compose exec nexttodo` 换成 `docker exec -it <容器名>`。少了 `-it` 无法输入密码。

### 第一个管理员

- 服务端启动时还没有任何账号，就生成一个设置码，写进日志：`no account yet: create the administrator in the web app or the app with setup code K7MX3PQA`。设置码 8 位，是大写字母和数字，不含容易看错的 0、O、1、I、L；只在内存里，服务端重启后换一个新的，写进日志；第一个管理员建好后作废，以后不再生成。
- 打开网页：服务器还没有账号时，登录页就是“创建管理员”：设置码、用户名、显示名、密码，点“创建并登录”。App 里填好服务器地址、用户名和密码点“登录”，服务端回答还没有账号，也换成这一页，填过的都留着；这时改了服务器地址就回到登录。设置码填错时，设置码一栏标红，写“设置码错误，请查看服务端日志中最新的一个”；提交时服务器已经有账号了（管理员已在服务器上建好），回到登录，写“服务器已有账号，请登录”。
- 也可以在服务器上用命令行创建：`docker compose exec nexttodo /nexttodo-server create-admin <用户名>`，会让你输两次密码。

### 管理账号

- 管理员在设置“服务器”的“用户”一组里重设别人的密码、删除账号，规则见[账号](design.md#账号)。
- 在服务器上也可以用命令行：
  - `docker compose exec nexttodo /nexttodo-server users`：列出所有账号：用户名、显示名、是不是管理员、注册和最近用过的时间。
  - `docker compose exec nexttodo /nexttodo-server reset-password <用户名>`：重设密码，输两次新密码，这个账号已登录的设备都要重新登录。管理员忘了自己的密码也用它。
  - `docker compose exec nexttodo /nexttodo-server delete-user <用户名>`：删除账号，再输一次用户名确认。
  - 命令行不在服务端的进程里，告诉不了它：服务端每 30 秒给每个连接发心跳时顺带看一次，所以重设密码、删除账号后，正连着的设备最晚 30 秒后退出登录、去掉删掉的共享。
- 在设置里升级过、镜像还是旧的，旧的服务端认不出这些命令，先按[升级](#升级)里的命令拉取新镜像。

## 不用 Docker

每次发布在 [Releases](https://github.com/JunieXD/NextTodo/releases) 里附上服务端的安装包 `nexttodo-server-linux-x64.tar.gz` 和 `nexttodo-server-linux-arm64.tar.gz`，里面的 `nexttodo/` 下是和镜像里一样的 `nexttodo-server` 和 `web/`（含 App 的更新）。用 systemd 运行的步骤见官网的[不用 Docker](https://juniexd.github.io/NextTodo/guide/server#no-docker)。

- 设置和镜像里一样用环境变量（`NEXTTODO_DATA`、`NEXTTODO_WEB`、`NEXTTODO_LISTEN`、`NEXTTODO_SECRET_KEY`、`NEXTTODO_IMAGE`），写在 systemd 的 `EnvironmentFile` 里。服务端只写数据目录。
- [在设置里升级](#在设置里升级)照常：新版本同样从 `NEXTTODO_IMAGE` 写的仓库（没写就是 GHCR）下载到数据目录的 `versions/` 里，从那里运行，所以数据目录要能写、能执行程序（`ProtectSystem=strict` 时写进 `ReadWritePaths`）。新版本起不来时进程退出，要靠 systemd 重新启动（`Restart=on-failure`），才会退回原来的版本。
- 命令行：上面的 `docker compose exec nexttodo /nexttodo-server <命令>` 换成 `sudo -u nexttodo /opt/nexttodo/nexttodo-server --data /var/lib/nexttodo <命令>`。
- 用命令升级：下载新版本的安装包，换掉原来的 `/opt/nexttodo`，重启服务。
- 要连的服务用自己的 CA 签发证书时，把 CA 装进系统（如 Debian、Ubuntu 的 `update-ca-certificates`）再重启服务，见[对外请求的证书](design.md#对外请求的证书)。

## 反向代理

反向代理负责 HTTPS，要开启 WebSocket，并把原来的 `Host` 传给服务端（或设 `X-Forwarded-Host`），网页的同步连接靠它确认是同源页面。请求体要允许 30 MB：[附件](design/attachments.md)最大 20 MB，agent 工具 `attach` 用 base64 带上它时约 27 MB；被反向代理拒绝的，界面上提示文件过大。整个域名（或 IP）都要转给 NextTodo：网页的资源和接口都从根路径开始，不能放在某个路径下。面板、NAS 和反向代理在容器里时的做法和排错，见官网的[部署服务器](https://juniexd.github.io/NextTodo/guide/server#proxy)。

Caddy 默认就满足这些要求，还会自动申请证书：

```
todo.example.com {
	reverse_proxy 127.0.0.1:8080
}
```

Nginx：

```nginx
server {
    listen 443 ssl;
    # 也收 IPv6 的请求
    listen [::]:443 ssl;
    server_name todo.example.com;
    # ssl_certificate 和 ssl_certificate_key 指向证书

    # 附件最大 20 MB，Nginx 默认只收 1 MB 的请求体
    client_max_body_size 30m;

    location / {
        proxy_pass http://127.0.0.1:8080;
        proxy_set_header Host $host;
        proxy_http_version 1.1;
        proxy_set_header Upgrade $http_upgrade;
        proxy_set_header Connection "upgrade";
    }
}
```

配好以后，浏览器打开这个域名就是网页端；App 第一次登录时在“服务器地址”里填这个域名（只用 IP 的填 IP）。

### 只有 IPv6 地址

服务器只有 IPv6 公网地址（家用宽带常见）也能用：

- 域名加一条 AAAA 记录，指向服务器的 IPv6 地址。反向代理要收 IPv6 的请求：Caddy 默认就收，Nginx 要有上面那行 `listen [::]:443 ssl;`。
- 用 Docker 时，服务端在容器里只收 IPv4，IPv6 的请求由反向代理收下再转给它，容器和 Docker 不用开 IPv6。
- 不用 Docker、也不经反向代理时，`NEXTTODO_LISTEN=[::]:8080` 同时收 IPv4 和 IPv6。
- 没有域名时，服务器地址写带方括号的 IPv6 地址。用 HTTPS（IP 地址的证书，见官网的[只用 IP 地址](https://juniexd.github.io/NextTodo/guide/server#ip)）写 `[2408:8207::1]`；[直接用 HTTP](#直接用-http) 的写全 `http://[2408:8207::1]:8080`，不写协议时公网地址按 `https://`，Docker 的 `ports` 一行照那一节改，IPv6 地址同样带方括号。
- 连它的设备也要有 IPv6：手机用流量时一般都有，有的公司、学校的网络没有，在那里连不上。

## 直接用 HTTP

不要证书和反向代理，直接用 HTTP 连服务端。适合只在家里的局域网，或 Tailscale 这类加密的组网里用。明文传输的代价和各端的做法见[总体设计](design.md#直接用-http)。

1. 把 `compose.yaml` 里 `ports` 一行开头的 `127.0.0.1` 换成这台机器在局域网（或组网）里的 IP，再 `docker compose up -d`。不写 IP 会在所有网卡上监听，机器有公网地址时公网也连得上；要经公网用 HTTP 的才这样做。用命令升级时不重新下载 `compose.yaml`，改动一直有效。
2. 浏览器打开 `http://<这台机器的 IP>:8080`。App 的服务器地址填 `<IP>:8080`：局域网地址不写协议时按 `http://`，公网 IP 要写上 `http://`。

## 升级

有新版本时，管理员在网页和 App 的设置“服务器”里会看到提示，见[总体设计](design.md#部署)。两种方法，结果一样，可以混用：

- **在设置里升级**：点“可升级到 1.0.N”旁边的“升级”，见[下文](#在设置里升级)。
- **用命令**：在服务器上运行下面的命令；在 `.env` 里固定了版本的，先把 `NEXTTODO_IMAGE` 末尾的版本号改成新的。

  ```sh
  docker compose pull && docker compose up -d
  ```

数据库在新版本启动时自动迁移。Android 和桌面 App 不用手动升级：它们从登录的服务器取更新，服务端升级后，Android 的网页部分下次打开时生效，需要换安装包时会提示；桌面 App 在后台下载，重启后生效。iOS App 从 GitHub 查新版本，在 SideStore 里更新，见 [iOS](ios.md#更新)；鸿蒙 App 也从 GitHub 查，用侧载工具重新安装，见[鸿蒙](harmonyos.md#更新)。见[总体设计](design/updates.md)。

### 在设置里升级

服务端自己下载新版本、换上，不经过 Docker：容器里的服务端碰不到宿主机的 Docker，把 `docker.sock` 交给它等于交出整台服务器。代码在 `crates/server/src/upgrade.rs`。

1. **下载**：管理员点“升级”并确认后，服务端从它所在的镜像的仓库匿名拉取这个版本里服务器架构的那一份，和 `docker compose pull` 拉的是同一份，约 55 MB。`compose.yaml` 把 `NEXTTODO_IMAGE` 交给服务端，按 Docker 的写法认出仓库：第一段带 `.`、`:` 或大写字母，或者是 `localhost`，是仓库的地址（`docker.io` 就是 Docker Hub；`localhost`、`127.*` 上的用 HTTP，同 Docker），其余在 Docker Hub（API 在 `registry-1.docker.io`）；去掉标签和摘要，换成要下载的版本号。没有 `NEXTTODO_IMAGE`（以前下载的 `compose.yaml`），或者是本机的镜像（没有 `/`，如 `deploy/switch.sh` 的 `nexttodo:<提交>`），从发布的地方 `ghcr.io/juniexd/nexttodo` 下载。按 OCI 的分发协议：先取镜像索引，挑出 `linux/<架构>` 的清单，再取清单里的两层（服务端程序和网页），令牌在仓库回 401 时按它给的地址取，过期了（Docker Hub 的只有 5 分钟）再取一次。清单和每一层下载完都按 SHA-256 摘要校验，再解压进 `data/versions/<版本号>.part/`：只能有 `nexttodo-server` 这个文件和 `web/` 下的普通文件和目录，有别的路径或文件类型就整个作废，缺了 `nexttodo-server` 或 `web/index.html` 也作废。最后运行一次新的 `nexttodo-server --version`，报出的版本号对得上，再把这些文件同步到磁盘。这期间照常服务。下载好的版本在记下切换以前一直叫 `.part`，镜像里的服务端不会交给它：这时它起不来，没有可以退回的副本。 仓库连不上、没有这个版本、内容校验不符，或者开始 10 秒后按目前的速度算还要两分钟以上，就改从 [AtomGit](design/updates.md#下载源) 下载这个版本的 `nexttodo-server-linux-<架构>.tar.gz`（和镜像的内容相同），先按旁边的 `.sig` 用更新密钥的公钥校验（公钥和桌面 App 的是同一个，编译时从 `tauri.conf.json` 读入），再解压到同一个 `.part`。
2. **切换**：像收到 SIGTERM 时一样停止服务，进行中的请求最多等 10 秒（和 Compose 停容器时一样，等模型的请求可能更久，期间谁都连不上）。然后拿住数据库的连接一直到换掉进程，还没结束的请求、同步连接和后台任务都写不进去，副本之后就不会再有确认过的改动：把数据库复制一份到 `data/snapshots/before-<版本号>.db`（只留最近一次升级的，不计入每天的 7 份）；在 `data/versions/trying` 记下要试的版本和这份副本；再把 `<版本号>.part` 改名为 `<版本号>`。每一步都同步到磁盘（连同所在目录）再做下一步，断电也不会乱了顺序。最后用 `exec` 把进程换成新版本的服务端，参数不变。进程和容器都不退出，各设备断开几秒后自动重连。
3. **确认**：新版本迁移完数据库、开始监听后，处理请求前，删掉 `trying` 并同步到磁盘，升级就算成功；`data/versions/` 里别的版本这时删掉。从 `data/versions/` 运行的服务端，用它旁边的 `web/` 提供网页，不管 `--web` 和 `NEXTTODO_WEB`。
4. **以后每次启动**：镜像里的服务端不论运行的是哪个命令（`serve`、`create-admin`、`reset-password`、`restore` 都是），先看有没有 `trying`，有就先退回（见下表最后一行，要独占数据目录锁，服务端正在运行时报错）；再看 `data/versions/`，有比自己新的版本，就用 `exec` 交给它，所以 `docker compose exec nexttodo /nexttodo-server create-admin` 照样能用；没有就自己运行，`serve` 时删掉 `data/versions/` 里不比自己新的版本（比如之后又用命令换了更新的镜像）。所以哪个新就用哪个。

**失败时**：

| 什么时候 | 怎么办 | “服务器”里写 |
|---|---|---|
| 镜像所在的仓库和 AtomGit 都连不上，或都没有这个版本 | 删掉 `.part`，照常服务 | 升级失败：无法从 ghcr.io 下载新版本，请检查服务器的网络，或用命令升级（按仓库写 `ghcr.io`、Docker Hub 或镜像站的域名） |
| 校验不符，或内容不对（AtomGit 的也不对） | 同上 | 升级失败：下载的内容不完整，请重试 |
| 新版本运行不了（比如 `data/` 所在的盘不允许执行程序） | 同上 | 升级失败：新版本无法在这台服务器上运行，请用命令升级 |
| 写不进 `data/`（比如磁盘满了） | 同上 | 升级失败：存储空间不足（按原因写） |
| 切换时复制数据库失败（比如磁盘满了） | 拿着数据库的连接退出进程，记下 `data/versions/failed`（磁盘满时可能也记不下）。容器重新启动后照常运行原来的版本，删掉下载的 `.part` | 升级到 1.0.N 失败：新版本未能启用，服务器仍是 1.0.M，原因见服务器的日志（docker compose logs）。没记下的，正看着这一行的网页和 App 见到服务器回来、版本没变，也这样写 |
| 换上后没能确认（迁移失败、启动时崩溃） | 进程退出，容器按重启策略重新启动（`compose.yaml` 里是 `restart: unless-stopped`）。镜像里的服务端看到 `trying`，就把其中的副本原样放回（不经过 `restore`：副本可能来自比镜像新的版本，`restore` 会把它迁移到镜像的版本），删掉 `-wal` 和 `-shm`、新版本，在 `data/versions/failed` 记下它，再按第 4 步启动，回到升级前的版本。每一步也都同步到磁盘，中途断电，下次启动从头再退一次。新版本处理请求前就确认了，没确认就没有写入，不丢数据 | 同上 |

前四种可以直接重试。没有设重启策略的容器，最后一种情况下会停着，手动启动一次，同样会退回；网页和 App 等 3 分钟没等到服务器回来，就写“服务器未重新启动，请在服务器上查看（docker compose ps）”。服务器重新回答以后，网页和 App 向它要版本号（[`/version`](api.md)），是新版本才算升级成功。

**限制**：

- 服务器要能连上镜像所在的仓库或 AtomGit，都连不上的用命令升级。Docker 的 `registry-mirrors` 只管 Docker 自己拉取，`NEXTTODO_IMAGE` 写 `juniexd/nexttodo` 的，这里直接连 Docker Hub。要经代理连接的，在 `compose.yaml` 的 `environment` 里加上 `HTTPS_PROXY`。
- 下载时“服务器”里写“正在下载 1.0.N，12%”；一分钟没有进展（下载得极慢时连接不会超时），后面接着写“进展缓慢”和升级方法的链接。从镜像所在的仓库下载时，一次读取 20 秒没有收到数据就改从 AtomGit 下载；从 AtomGit 下载时 60 秒才算失败。
- 以前下载的 `compose.yaml` 没有把 `NEXTTODO_IMAGE` 交给服务端的那一行，仍从 GHCR 下载；用命令升级时不重新下载 `compose.yaml`，要自己加上这一行，再用命令升级一次（这个功能以前的版本不看 `NEXTTODO_IMAGE`）；在 NAS 的界面里直接改了 `image:` 的，这一行也写同一个地址。官网的[升级](https://juniexd.github.io/NextTodo/guide/server#升级)写了做法。
- 只有 Linux 上带版本号构建（`deploy/build.sh`）的服务端能这样升级；开发版、本机模式和加上这个功能以前的版本没有“升级”按钮，照旧附升级方法的链接。
- 每个版本解压后约 90 MB，升级期间 `data/versions/` 里最多有两个。
- 想换回旧的镜像（比如用 `NEXTTODO_IMAGE` 固定一个旧版本）时，先删掉 `data/versions/`，否则启动时又会交给里面更新的版本；数据库已被新版本迁移过的，再用 `data/snapshots/before-<新版本号>.db` 恢复，见[备份和恢复](#备份和恢复)。
- 测试：`crates/server/tests/it/upgrade.rs` 用一个照 GHCR 行为的假仓库测下载和退回，用一个假的 AtomGit 测改从它下载和签名校验。换进程（`exec`）和容器的重启策略只能在真实的 Compose 部署上测：用本机的 `registry:2` 放两个版本的镜像，`NEXTTODO_IMAGE` 写成 `localhost:5000/juniexd/nexttodo:<版本号>`，试一次成功的升级和一次起不来的。容器里的 `localhost` 是容器自己，所以在 Linux 上（如 Ubuntu 虚拟机）测，给 `nexttodo` 加上 `network_mode: host`、去掉 `ports`，它和 Docker 连的才是同一个仓库。

## 备份和恢复

服务端每天在 `data/snapshots/` 留一份数据库快照，保留最近 7 份。管理员在“设置 → 服务器”的“备份”一组看得到上次快照的时间，和快照、附件的文件在服务器上的目录（Docker 里是容器里的 `/data/…`，即 `compose.yaml` 旁边的 `data/`）。要另外备份，复制这些快照和附件的文件 `data/files/`；运行中直接复制 `nexttodo.db` 不一定得到完整的副本。附件的文件写入后不再变，运行中复制也完整；删除的附件，文件留 90 天，所以 7 天内的快照用到的文件都还在。恢复：

```sh
docker compose stop
docker compose run --rm nexttodo restore /data/snapshots/snapshot-<时间>.db
docker compose start
```

- 快照先检查是不是完好的 NextTodo 数据库，不是就报错，什么都不改。现在的数据库损坏或者丢了也能恢复；它好好的却读不出来（权限、磁盘出错），或者正被别的程序读着，就报错停下。
- 被替换的数据库和它的 `-wal`、`-shm`，有哪个就原样复制哪个到 `data/before-restore-<Unix 秒>/`（已存在就加序号），不自动删除。
- `serve`、`create-admin` 和 `reset-password` 运行时共享数据目录锁 `data/lock`，`restore` 要独占它：服务端没停就运行 `restore` 会报错，什么都不改。`sqlite3` 这类直接打开数据库的程序不拿这把锁，恢复前要先关掉。中途被打断时，再运行一次即可。
- 快照之后的改动、登录和 API 令牌都会消失，快照之后才登录的设备要重新登录；快照之后退出的设备回到登录着的样子，要的话再退出一次。各设备下次连上时重新下载全部数据，还没发出的改动保留，照常发送。原理见[数据模型](data-model.md#mutations)。

### 上传到网盘

快照和附件的文件和服务器在同一块盘上，盘坏了会一起丢。管理员可以在“设置 → 服务器 → 备份”里开启“上传到网盘”：每天快照后，把它和新增的附件文件传到 WebDAV 或 S3 网盘，填法同[借网盘同步](local/drive.md)。

- 网盘的文件夹里是 `snapshots/snapshot-<Unix 秒>.db`、列出这份快照用到哪些附件文件的 `snapshots/snapshot-<Unix 秒>.files` 和 `files/<文件 ID>`，还有 WebDAV 写入时用的 `tmp/`，每次上传时清空。这些文件写好后都不再变，网盘里已经有的不再传。
- 每次上传：先传服务器上有、网盘里没有的附件文件，再传这份快照用到的文件列表和快照，然后删掉网盘里超出“保留”份数（7、30（默认）或 90 份）的旧快照，和留下的快照都用不到的附件文件。服务器上已经删掉的附件，只要还有留下的快照用到，网盘里的文件就留着；哪份留下的快照缺了文件列表，这次不删附件文件。
- 开启时先试一下网盘：建好文件夹；文件夹里除了这三个还有别的，就不开启，免得上传时删掉别人放在 `files/` 里的东西。开启后马上上传一次。“立即上传”另复制一份现在的数据库上传，不占服务器上那 7 份的位置。
- 同一时间只有一次上传。失败的写进日志，原因在设置里显示，第二天再试。
- 网盘的密码和密钥同发信邮箱的密码，存在数据库里，上传的快照里也有。
- 只有服务器上传。本机模式恢复了服务器的数据库时，留在里面的这项设置不起作用。
- 恢复：从网盘下载要用的快照放进 `data/snapshots/`，`files/` 里的文件放进 `data/files/`（已有的不用覆盖），再按上面的步骤恢复。

## 用部署脚本

从源码构建并经 ssh 部署到自己的服务器，不经过 GHCR：

```sh
NEXTTODO_HOST=myserver NEXTTODO_DIR=/srv/nexttodo NEXTTODO_PORT=8080 deploy/deploy.sh
```

- 先用 `deploy/build.sh` 构建（见[构建发布](#构建发布)），再按服务器的架构打出镜像，用 `docker save | ssh <主机> docker load` 传过去。工作区干净、`target/deploy` 已经是这个提交构建的（比如刚用 `release.sh` 发布过）时，直接用它，不再构建：`build.sh` 全部构建完，最后才在 `target/deploy/commit` 记下构建开始时的提交，构建期间有了新提交或改动就报错、不记。
- 三个环境变量都要给出：ssh 主机名、服务器上的绝对路径（只含字母、数字和 `/._-`）、本机监听的端口。端口没有默认值，免得部署时把正在运行的服务换到反向代理不知道的端口。
- 服务器上的 `NEXTTODO_DIR` 里放 `compose.yaml`、`.env` 和 `data/`。`deploy/switch.sh` 负责换版本：先检查新配置，留着旧的 `compose.yaml` 和 `.env`（`.env` 只换 `NEXTTODO_IMAGE` 和 `NEXTTODO_PORT`，其他设置如 `NEXTTODO_SECRET_KEY` 保持不变，文件只有 root 能读），新版本启动后 30 秒内首页没有响应就换回上一个。

## 构建发布

发布在 Mac（Apple 芯片）上构建，一次产出服务端镜像的内容和各端安装包。

**需要**：

| 用途 | 工具 |
|---|---|
| 服务端和命令行（Linux amd64、arm64） | Rust，`rustup target add x86_64-unknown-linux-musl aarch64-unknown-linux-musl`，`cargo-zigbuild` 和 Zig |
| 网页端 | Node.js 和 pnpm |
| 官网下的应用页 | `rustup target add wasm32-unknown-unknown`，LLVM（`brew install llvm`，编译 SQLite），和 `Cargo.lock` 同版本的 `wasm-bindgen-cli`，见[网页端的本机模式](local/web.md#做法) |
| Android | JDK 21、Android SDK 和 NDK，`rustup target add aarch64-linux-android`，`cargo-ndk`，见 [Android](android.md#构建和签名) |
| iOS | Xcode，`rustup target add aarch64-apple-ios`，见 [iOS](ios.md#构建和发布)；不签名，不要密钥 |
| 鸿蒙 | DevEco Studio，`rustup target add aarch64-unknown-linux-ohos`，见[鸿蒙](harmonyos.md#构建和发布)；不签名，不要密钥 |
| macOS、Windows 和 Linux | 见[桌面 App](desktop.md#构建)；Linux 版在 Docker 里编译，`deploy/build.sh` 要先开着 Docker Desktop |
| 镜像 | Docker（推多架构镜像要 buildx），`jq` |

**签名密钥**：从环境变量读取，不进仓库。

| 环境变量 | 内容 |
|---|---|
| `NEXTTODO_KEYSTORE`、`NEXTTODO_KEYSTORE_PASSWORD` | Android 正式版的密钥库和密码 |
| `TAURI_SIGNING_PRIVATE_KEY`、`TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | 更新密钥的私钥文件和密码，公钥在 `tauri.conf.json`。签桌面 App 的更新包，也签服务端的 `nexttodo-server-linux-*.tar.gz`（旁边的 `.sig`），服务端[在设置里升级](#在设置里升级)时从 AtomGit 下载的要用它校验 |

用自己的密钥构建时，要把 `tauri.conf.json` 里的公钥换成自己的。已经装了正式发布版的设备收不到这样构建的更新，因为签名不同。

**AtomGit 镜像**：每个版本也发到 [AtomGit](design/updates.md#下载源)，令牌放在钥匙串里，接口和 git 推送都用它。在发布用的 Mac 上设置一次：

```sh
security add-generic-password -a "$USER" -s nexttodo-atomgit -w   # 粘贴令牌（能推送代码、管理发行版）
printf 'protocol=https\nhost=atomgit.com\nusername=JunieXD\npassword=%s\n\n' "$(security find-generic-password -s nexttodo-atomgit -w)" | git credential approve
git remote set-url --add --push origin https://github.com/JunieXD/NextTodo.git
git remote set-url --add --push origin https://atomgit.com/JunieXD/NextTodo.git
```

后两行让 `origin` 有两个推送地址，一次 `git push origin` 两边都推。没这样设置的电脑只推了 GitHub，发布时 `release.sh` 会把发布的提交补推到 AtomGit。

**脚本**：

| 命令 | 做什么 |
|---|---|
| `deploy/build.sh` | 先跑全部检查（`check.sh`），再构建全部，版本 `1.0.<提交数>`；Linux 版在 Docker 里和其他平台同时构建（见[桌面 App](desktop.md#构建)）。`target/deploy` 是镜像的内容（两种架构的服务端、网页、`/app/` 下的更新和 `/cli/` 下的[命令行](design/agent-setup.md#命令行从哪下载)），`target/release-assets` 是安装包、iOS 的 SideStore 软件源 `sidestore.json`、鸿蒙 App 查新版本用的 `harmony.json`、各平台的命令行 `nexttodo-*`、[不用 Docker](#不用-docker) 的服务端 `nexttodo-server-linux-*.tar.gz`、本机模式用的更新（`android.json`、`desktop.json`、`NextTodo.app.tar.gz` 和 `NextTodo-x64.app.tar.gz`）和 `SHA256SUMS` |
| `deploy/release.sh` | 发布已推送的提交：镜像推到 GHCR 和 Docker Hub（各有版本号和 `latest` 两个标签），同样的安装包先传到 AtomGit（提交和标签推过去，建版本，逐个上传，核对文件都在，只留最近 3 个版本的文件，见[下载源](design/updates.md#下载源)），再传到 GitHub Releases（标签 `v<版本号>`，本地也打上，[提交钩子](android.md#更新)按它算），说明取 `CHANGELOG.md` 最上面一节，它的版本号要和这次发布的一样（见[更新日志](design/updates.md#更新日志)）：写这一节的提交就是要发布的，版本号是提交以后的提交数。要先 `docker login ghcr.io`、`docker login`（Docker Hub，账号 `juniexd`）、登录 `gh`，并设置好上面的 AtomGit 令牌 |
| `deploy/deploy.sh` | 见[用部署脚本](#用部署脚本) |

- 三个脚本都要求工作区干净。
- `release.sh` 推送镜像或传 AtomGit 失败时停下，不发 GitHub Release；已经推上去的标签和传上去的文件不撤回，修好后在同一个提交上重跑（AtomGit 上同名的文件会被覆盖）。
- 安装包和命令行的文件名不带版本号（`NextTodo-android.apk`、`NextTodo-ios.ipa`、`NextTodo-harmony.hap`、`NextTodo-macos-arm64.dmg`、`NextTodo-macos-x64.dmg`、`NextTodo-windows-x64-setup.exe`、`NextTodo-linux-x64.AppImage`、`NextTodo-linux-x64.deb`、`NextTodo-linux-x64.rpm`、`NextTodo-linux-arm64.deb`、`NextTodo-linux-arm64.rpm`、`nexttodo-<平台>`、`nexttodo-server-linux-<架构>.tar.gz`），`https://github.com/JunieXD/NextTodo/releases/latest/download/<文件名>` 总是下载最新版，官网、README 和 App 都用这个地址。
- 本 fork 的 Windows 发行不经过 `deploy/build.sh` / `deploy/release.sh`：用 `deploy/package-windows-portable.ps1` 在 Windows 上构建便携 zip，发布到 [portable-releases](https://github.com/iceblyte/portable-releases)，并同步 [scoop-bucket](https://github.com/iceblyte/scoop-bucket) 的 `bucket/nexttodo.json`；见[桌面 App](desktop.md#便携版和-scoopwindows)。

## 官网

官网 <https://juniexd.github.io/NextTodo/> 面向用户，介绍 NextTodo 并讲解怎么用；仓库的 `docs/` 是开发文档，官网用到其中的细节时链接过去。源码在 `apps/site`，用 VitePress 构建。

| 命令 | 做什么 |
|---|---|
| `cd apps/site && pnpm dev` | 本地预览 |
| `deploy/site.sh` | 发布：在本地构建，把构建结果作为一个提交推到 `gh-pages` 分支，GitHub Pages 从这个分支的根目录提供网页 |
| `deploy/site.sh --app` | 发版时用：同时构建[应用页](local/web.md#更新)，放进 `app/`；不加时原样保留上次发布的 `app/` |

- 不用 GitHub Actions 构建。发布要求工作区干净；和上次发布的内容相同时不提交。
- 截图用 `docs/images` 里的，和 README 共用一份；英文页和 `README.en.md` 用 `docs/images/en` 里英文界面的，文件名相同。教程里的手机截图（`guide-*.webp`）是 Android 模拟器上示例数据的界面，只有浅色；截到的界面改了要重截。
- 示意图（`modes-*.svg` 几种用法、`steps-*.svg` 几步怎么做）由 `apps/site/diagrams.mjs` 画，中英文、深浅色各一份：改图就改这个脚本，再运行 `node apps/site/diagrams.mjs`，不直接改 SVG。
- “常见问题”（`guide/faq.md`）收 QQ 群里问得多的问题：每条先给结论，步骤链接到教程里写过的地方，不另写一遍。
- “使用教程”（`apps/site/guide/`）写给什么都不懂的用户：一步步讲清怎么做，按钮和菜单的叫法和 App 里的一致；设计和实现的细节留在 `docs/`，教程链接过去。App 里的帮助链接指向这些页面（`apps/web/src/ui/help.tsx` 的调用处），改页面路径或标题锚点时一起改。
- 站内搜索用浏览器的 `Intl.Segmenter` 把中文切成词（Chrome 87、Safari 14.1、Firefox 125 起），更早的浏览器里只有搜索用不了。

### 赞助页

官网的“赞助”页（`apps/site/sponsor.md`）：一段说明、微信收款码和感谢名单。顶栏有入口，README 的“赞助”一节和 App 设置“关于”里的“赞助”链接到它。赞助页的东西都在 `apps/site/sponsors/`。

- 收款码 `qr.png` 是把微信收款码里的链接重新画成的二维码：纠错等级 H，模块用主色、相邻的连成一片、外角倒圆，中间放 NextTodo 的图标。页面上它放在白卡片上，外面一圈微信绿，顶上写“微信支付”，像微信自己的收款码，一眼认得出；不用微信的图标。换收款码时照样重画，存成 128 色的调色板 PNG（约 22 KB，和原图看不出差别），画好后先用微信扫一下确认。手机上看时，提示长按保存图片、再在微信“扫一扫”里从相册选取。
- 名单开头一句“收到 N 位朋友的 M 份心意”：人数含不具名的，份数是笔数，不说金额，也不说“几杯奶茶”（奶茶只是个说法）。
- 下面每笔一条留言：QQ 头像，旁边是付款备注的气泡，指向头像；按赞助的先后排，居中换行，气泡轮换几种淡色。同一个人的每条备注各占一条，一条备注都没写的只放一次头像。不显示名字和金额：QQ 昵称要登录才查得到，名字靠作者一个个找又太费事。
- 累计金额分三档，不写档次名：50 元以下是淡色气泡；50 元起头像大一些、带图标配色的圆环，气泡用主色；200 元起头像和字再大一些，气泡是主色渐变。
- 没留 QQ 号的、不想上名单的，头像和备注都不显示，只算进“还有 N 位不具名的朋友”。默认本人同意上名单、公开备注，不愿意的由作者改成不具名；记录时备注照抄，微信表情换成 emoji，备注里留的 QQ 号不抄。
- QQ 号不进仓库，也不出现在网页上（QQ 头像的地址里带着 QQ 号）。赞助记录放在仓库外的 `~/.config/nexttodo/sponsors.txt`，按先后一行一笔：QQ 号、金额（元，最多两位小数）、备注，用空格隔开，备注可以不写；没留 QQ 号的写 `-`，不想上名单的在 QQ 号前面加 `-`（只要有一笔加了就不上），`#` 开头的是注释。同一个 QQ 号的多笔金额相加。
- `node apps/site/sponsors/update.mjs` 读这份记录：下载上名单的人的 QQ 头像存进 `avatars/`（按第一次赞助的先后编号，文件名不带 QQ 号），写出 `sponsors.json`（每条留言的头像文件、档次和备注，以及人数、笔数和不具名的人数）。页面构建时收款码和头像都内联进页面（`.vitepress/config.ts` 的 `assetsInlineLimit`），不单独请求：国内不开代理时，github.io 上的页面文字能显示，单独请求的图片却常加载不出来。
- 加人：改记录、运行脚本、提交，再发布官网。
