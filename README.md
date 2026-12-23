<div align="center">

# 🌸 塔吉多每日自动签到

<p align="center">
  <strong>高性能、单文件绿色运行的塔吉多（幻塔 / 异环等）全自动化签到与资产托管系统</strong>
</p>

<p align="center">
  <a href="https://github.com/LianXia233/taygedo-CI/releases/latest"><img src="https://img.shields.io/github/v/release/LianXia233/taygedo-CI?style=flat-square&color=3b82f6&label=%E7%89%88%E6%9C%AC" alt="Latest Release"></a>
  <a href="Cargo.toml"><img src="https://img.shields.io/badge/Language-Rust%202021-dea584?style=flat-square&logo=rust" alt="Rust 2021"></a>
  <a href="#-分平台安装与运行"><img src="https://img.shields.io/badge/Platform-Windows%20%7C%20Linux%20%7C%20OpenWrt%20%7C%20Docker-lightgrey?style=flat-square" alt="Platform"></a>
  <a href="#-双层安全加密传输与存储"><img src="https://img.shields.io/badge/Security-X25519%20%2B%20Ed25519%20%2B%20XChaCha20-green?style=flat-square" alt="Security"></a>
  <a href="https://github.com/LianXia233/taygedo-CI/actions/workflows/build.yml"><img src="https://img.shields.io/github/actions/workflow/status/LianXia233/taygedo-CI/build.yml?branch=main&style=flat-square&logo=githubactions&logoColor=white" alt="Build Status"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-GPL--3.0-blue.svg?style=flat-square" alt="License"></a>
  <a href="https://github.com/LianXia233/taygedo-CI/stargazers"><img src="https://img.shields.io/github/stars/LianXia233/taygedo-CI?style=flat-square&logo=github" alt="GitHub Stars"></a>
</p>

<p align="center">
  <em>深度适配 OpenWrt LuCI 原生界面 · 独立部署自带 WebUI · X25519+XChaCha20 链路端到端加密 · 静态落盘密文保护 · 零运行时依赖</em>
</p>

<p align="center">
  <a href="#quick-start">🚀 快速上手</a> •
  <a href="#architecture">🌐 双轨架构</a> •
  <a href="#features">🌟 核心特性</a> •
  <a href="#install">📦 安装教程</a> •
  <a href="#security">🔒 双层加密</a> •
  <a href="#env">⚙️ 环境变量</a> •
  <a href="#faq">❓ 常见问题</a> •
  <a href="#license">📜 开源协议</a>
</p>

---

</div>

<a id="architecture-notice"></a>

> [!IMPORTANT]
> ### 📢 v0.7.2 起的构建形态说明（必读）
>
> **同一份源码，三个互斥的编译产物**——形态由 Cargo feature 在编译期决定，
> 运行期不再做任何探测（`TAYGEDO_EDITION` 已移除）：
>
> | 形态 | 构建命令 | 产物 | 入口 |
> | :--- | :--- | :--- | :--- |
> | `webui`（默认） | `cargo build --release` | Debian / Docker / 静态 Linux | 内置 WebUI |
> | `openwrt` | `cargo build --release --no-default-features --features openwrt` | `*.tar.gz`（`-openwrt` 后缀） | 仅 LuCI |
> | `desktop` | `cargo build --release --no-default-features --features desktop`（服务库）<br>`cd desktop && cargo build --release`（单包） | Windows 单包 `taygedo.exe` | 原生 GPUI 窗口 |
>
> 1. **🌐 OpenWrt 形态**：**LuCI 界面是唯一的图形交互入口**（「服务 ➔ 塔吉多签到」）。
>    该产物里**不存在**首页、登录/登出/改密接口、静态资源与握手端点——不是
>    "注册了路由再返回 404/410"，而是这些代码根本没有被编译进去。浏览器不直连
>    服务端口、不持有加密材料；数据由服务端的 rpcd ucode 内部通道（`luci.taygedo`）
>    以已认证 LuCI 会话身份回环请求 `http://127.0.0.1:<port>`，后端只监听回环。
> 2. **🐧 Debian / 🐳 Docker 形态**：**自带内置 WebUI**
>    （`http://127.0.0.1:8787`），账号密码登录，业务接口需 Bearer token。首次启动
>    生成随机口令，仅在启动横幅打印一次。浏览器与后端之间走应用层加密 v2
>    （X25519 + Ed25519 + XChaCha20-Poly1305），并配合 Ed25519 签名的静态资源
>    清单做前端完整性校验——**没有静默明文降级**。
> 3. **🪟 Windows 桌面形态**：**放弃 WebUI**，交互层改为原生 Rust 的 GPUI
>    界面，且服务端以库的形式编进**同一个 exe**（`desktop/` crate，单包发布）。
>    服务只暴露本机回环 REST API，不编译首页、静态资源、登录/改密、加密握手与
>    浏览器侧加密资产；**无需鉴权，打开即用**，安全边界是「只监听回环 + 只接受
>    回环来源」与 Windows 账户隔离（DPAPI 保护主密钥）。该形态不提供远程 / LAN
>    访问。界面结构与交互流程（页头 / 统计 / 账号卡片 / 日志筛选 / 添加账号与
>    全局设置弹窗 / Toast / 明暗主题）与 WebUI 保持一致。
>
> 三者共用同一套业务 API、存储层与平台抽象层（`src/platform/`）；差异只在
> "交互层在哪、鉴权边界在哪"。架构契约见
> [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)。

---

<a id="quick-start"></a>
## 🚀 三步极速上手

<div align="center">
  <img src="docs/images/install-path.svg" alt="安装路径选择" width="800" style="max-width: 100%; height: auto;" />
  <p><sub>图 1：按运行环境选择安装方式与管理形态</sub></p>
</div>

| 步骤 | 🌐 OpenWrt (软路由 / 硬件路由) | 🪟 Windows | 🐧 Debian / Ubuntu |
| :---: | :--- | :--- | :--- |
| **① 获取制品** | 下载对应架构的 `.ipk` 或 `.apk` | 下载解压 `taygedo-rs-windows-x86_64.zip`（单个 `taygedo.exe`） | 下载对应架构的 `taygedo-rs_*.deb` |
| **② 部署运行** | `opkg install` 或 `apk add`<br>*(自动注册守护进程并开机拉起)* | **双击 `taygedo.exe`**<br>*(界面与回环服务同进程，无子进程)* | `sudo dpkg -i taygedo-rs_*.deb`<br>`sudo systemctl enable --now taygedo-rs` |
| **③ 交互管理** | 进入 LuCI 菜单：**服务 ➔ 塔吉多签到**<br>*(唯一管理入口；鉴权完全由 OpenWrt 负责)* | GPUI 原生窗口，**打开即用、无需登录** | 浏览器访问 `http://<服务器IP>:8787`<br>*(内置 WebUI，账号密码登录)* |

---

<a id="architecture"></a>
## 🌐 三形态管理架构对比

```mermaid
flowchart TD
    subgraph OpenWrtTrack["🌐 OpenWrt 路由器环境 (原生 LuCI 集成)"]
        CLIENT_OW["用户浏览器"]
        LUCI["OpenWrt LuCI 控制台<br/>(服务 ➔ 塔吉多签到)"]
        RPCD["rpcd ucode 桥接 (luci.taygedo)<br/>• 校验 ubus 会话合法性<br/>• 方法级细粒度 ACL 鉴权"]
        CORE_OW["taygedo-rs 后端守护进程<br/>(只监听 127.0.0.1 回环端口)"]

        CLIENT_OW -->|"OpenWrt 原生鉴权会话"| LUCI
        LUCI -->|"ubus call (JSON 载荷)"| RPCD
        RPCD -->|"回环安全透传 (HTTP Loopback)"| CORE_OW
    end

    subgraph DesktopTrack["🪟 Windows (desktop 单包：GPUI 界面 + 内嵌服务)"]
        CLIENT_DT["taygedo.exe · GPUI 界面<br/>打开即用，无登录态"]
        CORE_DT["同进程内嵌 axum 服务<br/>仅 127.0.0.1 + 回环来源校验"]
        CLIENT_DT -->|"进程内调用（不经网络栈之外）"| CORE_DT
    end

    subgraph StandaloneTrack["🐧 Debian / 🐳 Docker (webui 形态：自带 WebUI)"]
        CLIENT_ST["浏览器 WebUI / 外部 API 客户端"]
        ENVELOPE["应用层端到端加密 v2 (强制)<br/>• X25519 临时密钥协商<br/>• XChaCha20-Poly1305 AEAD<br/>• Ed25519 全 Transcript 签名<br/>• 签名清单校验前端资源"]
        FIREWALL["来源准入 + 登录鉴权<br/>• 仅放行回环与 lan_cidrs<br/>• Bearer token (7 天有效)"]
        CORE_ST["taygedo-rs 服务<br/>(GET / 下发 WebUI，首次随机口令)"]

        CLIENT_ST --> ENVELOPE --> FIREWALL --> CORE_ST
    end

    subgraph BackendCore["⚙️ 核心引擎能力 (共享)"]
        SCHED["精确 UTC+8 任务调度器<br/>(开机与断网自动补签)"]
        CRYPTO["静态落盘加密 (XChaCha20-Poly1305)<br/>(DPAPI / systemd 凭据 / 0600 密钥)"]
        TAYGEDO_API["🌸 塔吉多服务端 API<br/>(幻塔 / 异环 / 金币 / 云时长)"]

        CORE_OW --> SCHED
        CORE_OW --> CRYPTO
        CORE_ST --> SCHED
        CORE_ST --> CRYPTO
        CORE_DT --> SCHED
        CORE_DT --> CRYPTO
        SCHED --> TAYGEDO_API
    end

    style OpenWrtTrack fill:#eff6ff,stroke:#93c5fd,stroke-width:1px
    style DesktopTrack fill:#fdf4ff,stroke:#d8b4fe,stroke-width:1px
    style StandaloneTrack fill:#f8fafc,stroke:#cbd5e1,stroke-width:1px
    style BackendCore fill:#f0fdf4,stroke:#86efac,stroke-width:1px
```

---

<a id="features"></a>
## 🌟 核心特性

<div align="center">
  <img src="docs/images/signin-flow.svg" alt="每日签到执行流程" width="800" style="max-width: 100%; height: auto;" />
  <p><sub>图 2：全链路自动化签到与任务时序流</sub></p>
</div>

### 1. 账号体系与双模态登录
- **多账号相互隔离**：支持配置管理任意数量的游戏账号，独立存储凭据、各自分配定时任务，互不干扰。
- **密码登录（向下兼容）**：账号密码在本地经过 `scrypt + AES-256-GCM` 加密落盘，兼容上游数据格式。
- **短信验证码直登**：OpenWrt LuCI 界面与 API 支持一键下发短信验证码并自动完成授权绑定。
- **全自动多级凭据续期**：`accessToken` 失效 $\rightarrow$ 自动调用 `refreshToken` $\rightarrow$ 失败时利用 `laohuToken` 重建会话 $\rightarrow$ 仍失败则通过加密落盘凭据执行静默重登，长期免维护。

### 2. 自动化任务与防翻车机制
- **精确 UTC+8 时钟调度**：内置调度器强制锁死**北京时间（UTC+8）**计算，消除跨平台/跨时区宿主机偏差。
- **开机与断网自动补签**：若设定打卡时刻设备处于离线、断电或路由器时钟未校准（无 RTC 电池开机回到 1970 年），调度器会**先等时钟与网络就绪再触发，期间不消耗重试次数**，恢复后立即自动补签；只有真正签成功的账号才写入“今日已签”，部分成功或失败的未完成项会按指数退避继续补做。
- **全任务自动化覆盖**：
  - 塔吉多 APP 每日签到与福利领取；
  - 逐游戏签到打卡（**幻塔 1256**、**异环 1289** 等，自动展示对应游戏中文名）；
  - 金币任务全自动闭环（每日打卡、帖子浏览、动态点赞、一键分享）；
  - 云异环每日免费云游戏时长托管领取。
- **幽灵角色阻断机制**：优先采用 `getGameRecordCards` 战绩卡信息关联角色，彻底绕过 `getGameRoles` 偶发返回幽灵角色触发整账号 `code=5050` 崩溃的问题。

### 3. 双层企业级安全防护
- **传输层（端到端应用层加密）**：独立部署对外提供基于 **X25519 + Ed25519 + XChaCha20-Poly1305** 的密文信封传输，在非 HTTPS 环境下依然防范抓包嗅探。
- **存储层（静态落盘加密）**：核心数据文件采用 **XChaCha20-Poly1305** 全密文存储，主密钥依托系统原生底座（DPAPI / systemd-creds / 0600 文件）隔离。

---

<a id="install"></a>
## 📦 分平台安装与运行

### 平台包格式速查

| 平台环境 | 预编译包文件名格式 | 适用场景说明 |
| :--- | :--- | :--- |
| **OpenWrt (x86_64 软路由)** | `luci-app-taygedo_<版本>-1_x86_64.ipk`<br>`luci-app-taygedo_<版本>-r1_x86_64.apk` | 常见 PC 软路由、虚拟机（PVE/ESXi） |
| **OpenWrt (ARM64 路由)** | `luci-app-taygedo_<版本>-1_aarch64_cortex-a53.ipk`<br>`luci-app-taygedo_<版本>-r1_aarch64_cortex-a53.apk` | MT7986、RK3568、RK3588、高通等现代硬件路由器 |
| **Windows (x86_64)** | `taygedo-rs-windows-x86_64.zip` | 含单个 `taygedo.exe`（GPUI 界面 + 同进程内嵌服务），绿色解压即用 |
| **Debian / Ubuntu (amd64)** | `taygedo-rs_<版本>_amd64.deb` | 集成 systemd 服务管理与开机自启 |
| **Linux 通用 (musl)** | `taygedo-rs-<arch>-unknown-linux-musl.tar.gz` | 纯静态链接单文件，适用于 Alpine、Docker 或其他 Linux |

---

### 一、OpenWrt 路由器（首选推荐）

#### 1. 安装软件包
```sh
# apk 系统（OpenWrt 24.10 / 25.12+ / ImmortalWrt SNAPSHOT）
apk add --allow-untrusted /tmp/luci-app-taygedo_0.8.1-r1_x86_64.apk

# opkg 系统（OpenWrt 23.05 及更早分支）
opkg install /tmp/luci-app-taygedo_0.8.1-1_x86_64.ipk
```

#### 2. 开箱即用
安装完成后，脚本自动注册并拉起后台守护服务：
- 登录路由器 Web 管理页，进入「**服务 ➔ 塔吉多签到**」即可直接配置并使用；
- 后端固定仅监听 `127.0.0.1`，鉴权直接由当前 LuCI 会话接管，安全无忧。

#### 3. 常用运维指令
```sh
# 查看运行日志
logread | grep taygedo

# 服务启停控制
/etc/init.d/taygedo restart
/etc/init.d/taygedo status
```

---

### 二、Windows 平台（GPUI 桌面单包）

Windows 端**不再提供 WebUI**：交互层是原生 Rust 的 GPUI 窗口，服务端以库的形式
编进同一个可执行文件，**发布物只有一个 exe**。

> **为什么是单包**：早期版本发布 `taygedo-rs.exe` + `taygedo-desktop.exe` 两个
> 文件，由客户端拉起服务子进程。客户端退出后子进程继续常驻，Windows 因此锁住
> `taygedo-rs.exe` 的映像文件，用户连解压目录都删不掉。单包形态下服务与界面同
> 进程，关窗口即进程退出，文件句柄随之释放。

1. **下载解压**：在 [Releases](https://github.com/LianXia233/taygedo-CI/releases/latest)
   下载 `taygedo-rs-windows-x86_64.zip` 并解压，得到单个 `taygedo.exe`。
2. **启动运行**：双击 `taygedo.exe`。程序在**自身进程内**启动回环服务
   （`127.0.0.1:8787`）后直接打开界面，不派生任何子进程，也不闪黑窗。
   数据默认写在 exe 同目录的 `data/`；要换位置就设环境变量：
   ```powershell
   $env:TAYGEDO_DATA_DIR = "D:\taygedo-data"
   .\taygedo.exe
   ```
   若已有一个实例在运行，新启动的窗口会**复用**该实例的端口，不会互相抢占。
3. **打开即用**：GPUI 窗口**无需鉴权**，不收集口令、不签发 token。
   安全边界是「只监听回环 + 只接受回环来源」与 Windows 账户隔离；
   **请勿把该形态用于远程 / LAN 访问**，需要远程管理请用 Linux / Docker 的
   `webui` 形态。
4. **验证连通性**：
   ```powershell
   curl http://127.0.0.1:8787/api/meta
   ```
   输出包含 `"edition":"desktop"`、`"webui_enabled":false`、
   `"auth_mode":"loopback"` 即表示内嵌服务正常运行。
5. **卸载 / 删除**：关闭窗口后进程即退出，直接删除整个目录即可。
   若任务管理器里仍有残留的 `taygedo.exe`，结束该进程后再删。

> 本地构建：`cd desktop && cargo build --release --locked`（该 crate 会把主仓库
> 作为库依赖，一次产出单包）。GPUI 依赖栈与平台要求见
> [desktop/README.md](desktop/README.md)，架构契约见
> [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)。

---

### 三、Debian / Ubuntu 平台

1. **安装 deb 软件包**：
   ```bash
   sudo dpkg -i taygedo-rs_0.8.1_amd64.deb
   sudo apt-get install -f # 补齐依赖（静态单文件通常零依赖）
   ```
2. **启用 systemd 服务**：
   ```bash
   sudo systemctl enable --now taygedo-rs
   sudo systemctl status taygedo-rs
   ```
3. **查看实时日志**：
   ```bash
   sudo journalctl -u taygedo-rs -f
   ```
4. **打开界面**：浏览器访问 `http://<服务器IP>:8787`。首次启动的随机口令在启动日志里只出现一次：
   ```bash
   sudo journalctl -u taygedo-rs | grep -A3 "首次启动"
   ```
   也可以在安装前用 `TAYGEDO_WEB_PASSWORD` 指定初始口令（见下方环境变量表）。

---

### 四、Docker 容器化部署

> 完整手册（端口与反代、数据备份、密钥轮换、排障表）见 **[docs/docker.md](docs/docker.md)**。
> 这里只放最短路径。

**方式 A：直接拉取成品镜像（推荐）**

GitHub Actions 会把镜像发布到 GitHub Container Registry，`linux/amd64` 与 `linux/arm64` 双架构：

```bash
# 一行起服务
mkdir -p ./data && sudo chown -R 10001:10001 ./data
docker run -d --name taygedo-rs \
  -p 8787:8787 \
  -v "$PWD/data:/data" \
  --restart unless-stopped \
  ghcr.io/lianxia233/taygedo-rs:latest

# 或者用仓库里的 compose（已指向 GHCR）
docker compose up -d
```

首次启动的随机口令**只打印一次**：

```bash
docker logs taygedo-rs
```

也可以启动时用 `-e TAYGEDO_WEB_PASSWORD='你的口令'` 直接指定。
注意这个变量优先级最高，**每次启动都会把口令对齐成它**，重置完记得去掉。

可用标签：

| 标签 | 含义 |
| :--- | :--- |
| `latest` | 最新正式版（对应 `v*` tag） |
| `0.8.1` / `0.8` | 具体版本，适合钉住不升级 |
| `edge` | 跟随 `main` 主干，含未发版改动 |
| `sha-abc1234` | 某次提交的精确产物，最适合复现问题 |

```bash
# 生产建议钉 digest，tag 被重推也不会变
docker pull ghcr.io/lianxia233/taygedo-rs@sha256:7583aa49...

# 确认架构匹配当前机器
docker image inspect ghcr.io/lianxia233/taygedo-rs:latest --format '{{.Architecture}}'
```

**方式 B：本地从源码构建**

```bash
docker compose build          # 或 docker build -t taygedo-rs:local .
# 国内网络下让 cargo 走 rsproxy 镜像
docker build --build-arg CARGO_MIRROR=keep -t taygedo-rs:local .
```

服务在 `http://<宿主机IP>:8787` 同时暴露 REST API 与内置 WebUI。

**镜像与数据**

| 项目 | 值 |
| :--- | :--- |
| 基础镜像 | Debian `bookworm-slim`（与 `.deb` 同一套 glibc），约 80.7 MB |
| 运行用户 | `taygedo`，uid/gid `10001`，非 root |
| 数据卷 | `/data`，内含 `config.json` / `keyring.json` / `accounts.json` / `state.json` 与 `keys/master.key` |
| 健康检查 | 每 30 s 探测 `/api/meta`，`docker ps` 显示 `healthy` |
| 镜像内工具 | 只有 `sh` 与 `wget`，排障用 `docker exec -it taygedo-rs sh` |

> [!IMPORTANT]
> `/data` 里的业务文件全是 XChaCha20-Poly1305 密文，`keys/master.key` 是唯一钥匙。
> 备份要整个目录一起打包（含 `keys/master.key`），单独拷 `accounts.json` 没有意义。

> [!NOTE]
> 业务接口要求来源命中 `lan_cidrs`（默认含 RFC1918 私网段），否则返回 403
> `untrusted_source`。默认 bridge 网络下服务看到的是网桥网关 `172.17.0.1`，
> 属于私网，所以开箱即用；`--network host` 或反代跨网段时需要显式加白名单，
> 详见 [docs/docker.md](docs/docker.md#4-网络与访问控制)。

---

<a id="security"></a>
## 🔒 双层安全加密传输与存储

项目建立了从“外部调用传输”到“本地数据落地”的双层独立安全防线：

<div align="center">
  <img src="docs/images/crypto-architecture.svg" alt="应用层加密架构" width="800" style="max-width: 100%; height: auto;" />
  <p><sub>图 3：应用层端到端加密与密钥派生全链路</sub></p>
</div>

### 1. 传输层加密（面向独立部署的 API 客户端）

| 环节 | 采用算法 / 机制 | 安全设计亮点 |
| :--- | :--- | :--- |
| **服务端身份锚点** | **Ed25519** 长期身份签名 | 密钥安全封存于 `keyring.json`，对外呈现固定 Key ID |
| **密钥协商** | **X25519** 临时 ECDH | 每次握手动态生成随机公私钥对，实现前向保密（PFS） |
| **密钥派生** | **HKDF-SHA256** | 绑定完整握手 Transcript，双向分离派生 `c2s` / `s2c` 对称密钥 |
| **正文密文传输** | **XChaCha20-Poly1305** | 24 字节大 Nonce，彻底杜绝 Nonce 碰撞与反射攻击 |
| **防篡改与防重放** | **AAD 强绑定 + 4096 滑窗** | AAD 绑定请求方法、路径、序列号与会话 ID；滑动窗口严格防重放 |

> [!NOTE]
> 独立部署的内置 WebUI 与外部 API 客户端**都走**上述信封层：页面加载 `taygedo-crypto.js` 后先验签资源清单、再握手验签，登录口令与业务数据一律加密传输，`crypto_policy` 要求加密时明文请求直接 `428`（不存在"失败后降级明文"的旁路）。
> OpenWrt 内部通信走回环内部通道（127.0.0.1），由 LuCI 会话校验接管，不强制使用信封层。

---

### 2. 本地存储加密（静态落盘加密）

<div align="center">
  <img src="docs/images/key-derivation.svg" alt="本地存储密钥派生" width="800" style="max-width: 100%; height: auto;" />
  <p><sub>图 4：本地多域隔离密钥派生链</sub></p>
</div>

- **全密文落地**：`accounts.json`、`config.json`、`state.json`、`keyring.json` 文件头部包含 `TGDENV01` 标识，正文由 XChaCha20-Poly1305 密文存储，并绑定文件逻辑身份。即便整机磁盘或备份镜像被盗，无法解密明文。
- **平台主密钥原生防护**：
  - **Windows**：调用 Windows DPAPI（`CryptProtectData`），密钥与系统登录用户或机器绑定；
  - **Linux**：优先尝试 systemd 加密凭据（TPM2），回落至 `root:root 0600` 专用文件保护；
  - **OpenWrt**：由 `0600` 严格权限密钥文件保护。

---

<a id="env"></a>
## ⚙️ 环境变量配置参考

独立运行 `taygedo-rs` 时，支持通过环境变量灵活控制运行时行为：

| 环境变量 | 默认值 | 功能说明 |
| :--- | :--- | :--- |
| `TAYGEDO_LISTEN` | `0.0.0.0:8787` (webui) / `127.0.0.1:8787` (openwrt / desktop) | HTTP 服务监听地址与绑定端口 |
| `TAYGEDO_DATA_DIR` | `data`（独立 / 桌面单包为 exe 同目录 `data/`）/ `/etc/taygedo` (OpenWrt) | 数据持久化存放目录路径 |
| `TAYGEDO_LAN_CIDRS` | RFC1918 网段全集 | 受信来源 IP 网段白名单（CIDR），未命中来源一律拦截 403；`desktop` 形态不放宽到内网 |
| `TAYGEDO_CRYPTO_POLICY` | `auto` | 传输加密准入策略：`auto`（局域网明文/外网强制加密）、`always`、`never`；**仅 `webui` 产物生效**（OpenWrt / desktop 都不挂信封中间件） |
| `TAYGEDO_WEB_PASSWORD` | 随机生成 | （仅 `webui` 产物）首次启动的 WebUI 初始口令，账号固定 `admin`；不设置则随机生成并只在启动横幅打印一次 |
| `TAYGEDO_NO_AUTH` | 关闭 | （仅 `openwrt` 产物的排障路径）免鉴权放行；`webui` 产物里该变量**连代码都不存在** |
| `TAYGEDO_API_BASE` | `http://127.0.0.1:8787` | （桌面单包）覆盖界面连接的回环地址；一般不需要改，仅在端口被其他实例占用且需指向别处时使用 |
| `TAYGEDO_HOST_KIND` | 自动探测 | 平台层宿主类型覆盖：`openwrt` / `linux` / `macos`；容器或交叉环境可显式声明，避免依赖固件标记文件 |
| `TAYGEDO_BROWSER` | 平台默认 | （Unix）打开 URL 所用程序；Windows 走系统 GUI 处理器，均不依赖 Shell |
| `TAYGEDO_OPEN_BROWSER` | 关闭 | （仅 `webui`）启动时自动打开浏览器，由平台抽象层完成；`desktop` 形态无浏览器入口 |
| `TAYGEDO_DEFAULT_SCHEDULE`| 无 | 覆盖全局默认签到执行时间（格式：`HH:MM`） |
| `TAYGEDO_COIN_TASKS` | 无 | 覆盖金币打卡任务全局开关（`true` / `false`） |
| `TAYGEDO_CLOUD_DURATION` | 无 | 覆盖云异环免费时长全局开关（`true` / `false`） |
| `TAYGEDO_LUCI_SESSION_CHECK` | `true` | （仅 `openwrt` 产物）是否强校验 LuCI 会话，设为 `false` 退回仅回环放行 |
| `TAYGEDO_LAN_NO_AUTH` | `true` | （仅 `openwrt` 产物）内网来源免鉴权放行，配合 `TAYGEDO_NO_AUTH` 使用 |
| `TAYGEDO_ALLOWED_ORIGINS` | 无 | 额外放行的跨域来源，逗号分隔 |
| `TAYGEDO_SHARE_PLATFORM` | `qq` | 分享任务平台 |

> Docker 镜像里已预设 `TAYGEDO_DATA_DIR=/data`、`TAYGEDO_LISTEN=0.0.0.0:8787`，
> 一般不用改；容器专属的用法（数据卷、反代、密钥轮换）见
> [docs/docker.md](docs/docker.md#6-配置项)。

> 形态相关变量不会互相"串味"：`TAYGEDO_WEB_PASSWORD` 在 OpenWrt / desktop
> 产物里没有读取点，`TAYGEDO_NO_AUTH` / `TAYGEDO_LUCI_SESSION_CHECK` 在
> `webui` 产物里也没有。`desktop` 形态免鉴权，不接受任何口令变量。
> 设置错产物对应的变量不会有任何效果，也不会报错。

---

<a id="faq"></a>
## ❓ 常见问题 (FAQ)

<details>
<summary><strong>Q: 在浏览器打开 <code>http://127.0.0.1:8787</code> 返回 404 Not Found？</strong></summary>

> 这是 **OpenWrt 形态**的正常现象：该产物里没有 WebUI 路由，入口是 LuCI 菜单「**服务 ➔ 塔吉多签到**」。
> 在 **Windows / Debian / Docker** 下，同一地址应直接打开登录界面；若也返回 404，
> 说明装错了产物——请确认二进制是用默认 feature（`webui`）编译的，
> `curl http://127.0.0.1:8787/api/meta` 的 `edition` 字段会直接告诉你答案。
</details>

<details>
<summary><strong>Q: 忘了 WebUI 登录口令怎么办？</strong></summary>

> 用环境变量覆盖，**不需要**删数据目录：
> ```bash
> TAYGEDO_WEB_PASSWORD='新的口令' taygedo-rs   # 或写进 systemd / docker-compose 的环境变量
> ```
> `TAYGEDO_WEB_PASSWORD` 是显式优先项：设置即以它为准并覆盖存储口令，不设置才沿用 UI 里改过的口令。改完记得移除该变量，或在 UI 里重新设置一个。
</details>

<details>
<summary><strong>Q: 如果签到设定的时间电脑关机或路由器断网了怎么办？</strong></summary>

> **无需担心**。
> 系统内置状态化补签机制（以磁盘上的 `state.json` 是否“今日已签”为幂等依据，重启不失忆）：
> - **时钟门禁**：开机早期系统时间早于 2025-01-01（无 RTC 电池回到 1970 年）时不触发，等 NTP 校时完成后自动按当天时间判断；
> - **网络门禁**：有待签到账号时先探测业务 API 域名 DNS + TCP 443 连通性，断网期间只等待、不消耗重试次数，网络恢复后下一轮 15 秒心跳立即补签（修改签到时间/重试次数会通过 `Notify` 即时唤醒，无需等心跳）；
> - **失败退避**：签到失败或部分成功（`partial`）时按 5 / 10 / 20 / 30 / 60 分钟退避重试，额外重试上限由 `max_retries` 控制（默认 5 次额外补签，可在 LuCI 设置中调 0-20）；修改签到时间或当天补签次数会立即唤醒调度器重排；
> - **手动签到不卡桥接**：LuCI 手动签到改为后台异步执行（HTTP 接口立即返回），前端通过 `/api/status` 轮询真实签到结果与进度，不再因 curl 15 秒超时误报失败。
>
> 运行日志由后端 2000 条**内存环形缓存**持续累积（字段含单调递增序号、分类、级别与结构化账号字段），打开 LuCI 页面即可回看本次进程启动以来的日志，不再“只显示打开前端之后”的日志；支持按账号、分类、级别筛选，翻阅历史时不会被自动拽到底部。进程重启后内存缓存清空并重新累积属正常设计。
</details>

<details>
<summary><strong>Q: 启动报错 <code>[fatal] 主密钥缺失</code> 怎么救？</strong></summary>

> 本地数据文件全部经过强加密存储，必须持有对应的主密钥（`keys/master.key` 或 DPAPI 文件）方可解密。
> - 若有备份：请将备份的密钥文件放回 `data/keys/` 目录并恢复 `0600` 权限；
> - 若未备份且密钥已丢失：由于算法杜绝任何后门，无法恢复历史数据，请清空数据目录重新录入账号。
</details>

<details>
<summary><strong>Q: 手机移动端可以访问管理吗？</strong></summary>

> **完全支持**。
> 在 OpenWrt 部署环境下，原生 LuCI 视图对移动端做了全尺寸响应式适配，使用手机浏览器登录路由器后台即可随时随地管理；
> 独立部署的内置 WebUI 同样是移动优先的响应式布局（含 `viewport-fit=cover` 刘海屏适配），手机浏览器直连 `http://<IP>:8787` 即可操作。
</details>

---

<a id="license"></a>
## 📜 开源协议与鸣谢

| 模块范围 | 适用开源许可证 | 说明 |
| :--- | :--- | :--- |
| **本项目 Rust 完整实现与 LuCI 扩展** | **GPL-3.0-only** | 详细条款参见根目录 [`LICENSE`](./LICENSE) |
| **上游业务算法与逻辑参考源** | **MIT License** | 参考源：[zzstar101/taygedo-auto-attendance](https://github.com/zzstar101/taygedo-auto-attendance) |

- 本项目由 [zzstar101/taygedo-auto-attendance](https://github.com/zzstar101/taygedo-auto-attendance)（TypeScript 版，MIT 协议）完整基于 Rust 进行重构与安全加固。
- 保留上游版权声明，衍生与工程实现整体遵循 **GPL-3.0** 开源发布。

<div align="center">

**如果这个项目为你省去了每日繁琐的打卡操作，欢迎点一个 ⭐️ Star 给予支持！**

</div>
