# Seraphine Rust

简体中文 · Windows 10/11 x64 · **v2.2.5**

> 英雄联盟战绩查询与辅助工具：Rust / Tauri 2 重写，支持国服 HN1、OP.GG、云顶之弈（TFT）、极地大乱斗（ARAM）、实时对局信息与自动化。启动更快、内存更低，写操作带允许清单、阶段校验与读回确认。

[下载安装](#下载与安装) · [2.1.1 更新](#211-更新) · [性能对比](#性能对比) · [功能](#功能) · [常见问题](#常见问题) · [更新机制](#更新机制) · [从源码构建](#从源码构建) · [致谢](#致谢)

[![License](https://img.shields.io/github/license/Mcloud136/Seraphine-rust?label=License)](LICENSE)
[![Release](https://img.shields.io/github/v/release/Mcloud136/Seraphine-rust?label=Release)](https://github.com/Mcloud136/Seraphine-rust/releases/latest)
[![Platform](https://img.shields.io/badge/Windows-10%2F11%20x64-0078D6?logo=windows)](https://github.com/Mcloud136/Seraphine-rust/releases/latest)
[![Tech](https://img.shields.io/badge/Tauri%202-Rust%20%2B%20React-24C8DB?logo=tauri)](https://tauri.app/)
[![Gitee](https://img.shields.io/badge/Gitee-wxbns%2Fseraphine--rust-c71d23)](https://gitee.com/wxbns/seraphine-rust)

## 简介

- **技术栈**：Tauri 2 + Rust 业务核心 + React 18 + Fluent UI v9；前端跑在 WebView2（Edge Chromium）里，主题由 CSS 变量与图片层组成。
- **开箱即用**：无需环境变量或隐藏开关；自动接受默认开启，自动禁用/选用/技能在「游戏功能」中按需启用。所有写入仍经过允许清单、阶段校验、读回确认与写守卫。
- **角色主题**：两套皮肤——深色的「Grok 蝙蝠娘」（默认）与「Grok 金发哥特」（Ani）。主题素材按显示尺寸重编码为 WebP（约 **680 KiB**），经 Tauri 资源协议直接加载，首帧更快；滚动条随皮肤配色。
- **双源分发**：GitHub 负责构建与签名，Gitee 提供国内下载与更新；更新检查 Gitee 优先、GitHub 回退。
- **安装包**：NSIS 自动更新包（约 **5.15 MiB**）与全中文 Inno Setup 安装包（约 **6.78 MiB**），两者都自带主题素材。
- **许可**：MIT；安装包内含中文用户协议。

## 2.2.5 更新

- **管理员权限**：修复嵌入清单的 XML 声明前多出空格导致 Windows 忽略 `requireAdministrator` 的问题；程序启动时若检测到未提权，会自动通过 `runas` 重新拉起（UAC 拒绝时以普通权限继续运行）。
- **对局结束自动返回房间**：自动完成 `PreEndOfGame` 的结算画面序列（荣誉、升级、任务、排位庆祝）后调用 `play-again` 回到房间，可在「游戏功能」中关闭（默认开启）。
- **云顶之弈自动接受**：`ReadyCheck` 时识别 TFT/团队构筑队列，优先调用 team-builder 接受接口并回退 matchmaking。

## 2.2.4 更新

- **三合一修复**：多组三合一此前只发送了每组首个碎片，导致后端在发出任何请求前报「物品或配方数据无效」；现在按每组 3 个碎片完整发送，并修正组间配方变化导致后续组被判为「预览已过期」的问题。
- **三合一预览**：按英雄/皮肤碎片汇总显示「消耗碎片 ×数量 → 随机永久英雄/皮肤 ×数量」，下方为可滚动的消耗碎片清单，不再逐组编号；英雄与皮肤混选时分为两个清单。
- **执行结果**：三合一与开启宝箱完成后展示本次获得的物品（图标与中文名）；执行后刷新列表时预览清单不再丢失已消耗碎片名称。

## 2.2.3 更新

- **价值筛选改为分解价值**：战利品筛选与卡片展示统一使用分解价值（`disenchantValue`），不再使用官方标定价值；默认阈值 600。
- **其他**：沿用 2.2.2 的三列卡片布局、宝箱开启修复与 2.2.1 的战利品功能改进。

## 2.2.2 更新

- **宝箱开启修复**：`CHEST_champion_mastery` 等「宝箱 + 海克斯科技钥匙」两槽开启配方现可识别为可开启，预览消耗列出宝箱与钥匙各 1，钥匙不足时会拒绝执行并提示。
- **战利品列表布局**：卡片改为每行三列等宽，图标与操作行更紧凑，「查看配方」并入状态行。
- **其他**：沿用 2.2.1 的分解、三合一、一键开启、价值/类型筛选与主题改进。

## 2.2.1 更新

- **战利品管理**：新增独立「战利品」侧边栏页，支持读取战利品清单、精萃与钥匙余额、碎片分解价值，批量分解、开启宝箱与三合一（重随）均走预览确认与写守卫。
- **筛选与快捷操作**：按价值（大于等于/小于等于一个输入值）加英雄/皮肤碎片类型勾选自动勾选符合条件的碎片，同一选择用于分解与三合一；自动识别可开启宝箱，提供「开启所选」与「一键开启」。
- **中文与图标**：货币/钥匙/宝箱/碎片类型/配方类型与进度状态全部使用官方中文名，货币与钥匙集中显示在顶部钱包栏并补上官方图标。
- **主题**：滚动条随皮肤配色；默认皮肤改为「Grok 蝙蝠娘」（深色），新安装与重置默认值即生效。
- **界面**：战利品数量与阈值输入框改为主题化样式并去掉原生数字箭头；不再提供碎片升级成品入口。

## 2.2.0 更新

- **以管理员身份运行**：应用清单请求 `requireAdministrator`，由 Windows 在启动时提权（关闭 UAC 的机器静默）。原因：客户端经 WeGame 启动时以管理员运行，普通权限进程读不到它的 lockfile 与凭据，就会连不上。
- **开机自启（管理员）**：设置 →「常规」新增开关（默认关闭）。开启后注册系统任务计划，登录 Windows 15 秒后以最高权限启动；之后从快捷方式启动只唤起已有窗口，不再弹 UAC。NSIS 与 Inno 两种安装包卸载时都会删除该任务。
- 「修复客户端窗口 / 一键修复」不再单独弹 UAC（主进程已提权）。

## 2.1.1 更新

**修复**

- **OP.GG「获取失败」**：锁定的默认参数被写成非法值（`region=all`），OP.GG 弹窗每次请求都被参数校验拒绝。现改为 `kr / emerald_plus / ADC`，并在错误信息中带出具体参数，便于定位。
- **重复卸载项**：Inno 版与 NSIS 版安装到同一目录时会出现两条「应用和功能」记录。Inno 安装程序现在会先静默卸载旧 NSIS 版并清理其残留卸载器，列表只保留一条。
- 中文安装包不再残留上一版的 PNG 素材目录。

**改进**

- **OP.GG 弹窗沉浸式**：无边框窗口，自绘 36px 拖拽条（品牌 + 最小化/关闭），使用皮肤配色与主题背景；英雄名移到头像下方，段位角标置于头像右下角。
- **设置自动保存**：「常规 / 外观 / 对局信息」与「游戏功能」全部即改即存（保存中 / 已保存 / 未保存提示），关闭窗口前先落盘。
- 窗口背景可见度提升（透明度 0.55 → 0.65），磨砂卡片上的文字对比度仍 ≥ 4.5:1。

**体积**

- 只保留 Grok 两套主题；素材从 1024/512/256 混用的 PNG（约 32.3 MiB）改为按显示尺寸的 WebP（约 680 KiB）。
- 启动时会替换变化的素材并清理不再随包发布的文件；本机实测缓存从 192 MB 降到 772 KB。

## 性能对比

测试机：Intel i9-14900HX，Windows 11 x64。对比对象为仓库内 Python/PyQt 原版与 Rust/Tauri 2.0.2 release 构建。

| 指标 | Python/PyQt 原版 | Rust/Tauri 2.0.2 | 变化 |
| --- | ---: | ---: | ---: |
| 启动到窗口（5 次中位数） | 750 ms | 62 ms | 12.1× 更快 |
| 冷启动到窗口 | 4,479 ms | 289–305 ms | 约 15× 更快 |
| 主进程内存（任务管理器截图） | 148.2 MB | 50.7 MB | 约 -66% |
| 主进程 Working Set（启动后 8 s） | 262.0 MB | 107.2 MB | 约 -59% |
| 空闲 CPU（20 s，单核百分比） | 2.73% | 1.25% | 约 -54% |

### 游戏内帧时间 A/B

同一局匹配对局内做两对相邻窗口的「应用运行 / 停止应用」切换，PresentMon 采样 60 s：

| 采样 | 应用 | 平均 FPS | p50 | p95 | p99 | >50 ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 第 1 对 | 运行 | 235.12 | 4.19 | 5.09 | 6.16 | 0 |
| 第 1 对 | 停止 | 232.04 | 4.21 | 5.26 | 6.36 | 0 |
| 第 2 对 | 运行 | 232.26 | 4.21 | 5.34 | 6.42 | 0 |
| 第 2 对 | 停止 | 234.18 | 4.19 | 5.19 | 6.34 | 0 |

结论：p50/p95/p99 差异在 0.1–0.2 ms 内，两对方向不一致，属于对局阶段噪声；两对均无 >50 ms 停顿。常驻应用没有引入可测量的帧时间退化。

更完整的说明、功能清单与边界见 [Seraphine Rust 升级总结](docs/Seraphine-Rust-升级总结.md)。

## 功能

### 战绩与查询

- 召唤师信息、段位、最近战绩与对局详情。
- 名称 / PUUID 搜索、分页、队列筛选；对局与参与者可直接跳到该玩家本局详情。
- 对局信息（己方/敌方/近况）、实时对局 KDA/装备/等级。
- 云顶之弈战绩、前四率、平均排名、单位与强化符文。
- OP.GG 榜单、出装、符文与竞技场强化；段位与模式文案汉化。
- ARAM 加成展示与远端数据更新。

### 自动化与游戏功能

- 自动接受对局（含云顶之弈 / 团队构筑队列）；事件驱动 + 1 秒兜底轮询，漏事件也能补上。
- 自动禁用：在 `BAN_PICK` 第一秒执行两步 PATCH；客户端会静默丢弃 `PLANNING` 阶段的 ban。
- 对局结束自动返回房间：自动完成赛后结算画面序列后调用 `play-again` 回到房间，可在「游戏功能」中开关（默认开启）。
- 自动选用、自动设置分路召唤师技能、接受换位/交易。
- 每局 nonce、请求哈希、读回确认、`OutcomeUnknown` 阻断与 30 天写守卫。
- 一键锁定游戏设置、观战、重连、重启客户端、一键修复客户端窗口与无限加载（仅在赛后阶段尝试返回大厅，避免误触排队/选人；其他阶段只修窗口）。

### 战利品

- 独立侧边栏「战利品」页：读取战利品清单、蓝色/橙色/神话精萃余额与钥匙数量（顶部钱包栏显示官方图标与中文名，货币与钥匙不在列表中重复展示）与每个碎片的分解价值；宝箱等条目使用官方中文名与图标。
- 批量分解碎片（CHAMPION/SKIN/WARDSKIN/EMOTE 租借碎片与永恒星碑碎片）、开启单槽宝箱与三合一（三种同类型碎片重随为随机永久道具）；碎片升级成品已移除。
- 预览后确认；计划哈希校验；高价值/橙色精萃二次确认；逐项进度、完成后停止与退出拦截；结果未知时按物品隔离并核对。
- 货币兑换等其它配方只读展示，请在客户端操作。

### 国服化体验

- 英雄搜索支持称号、玩家常用昵称、全拼、首字母与英文别名。
- 英雄 → 皮肤两步选择，大图预览与返回；支持「联盟不朽阿狸」签名版。
- 国服术语、正式服图标、中文段位；368 px 卡片与可折叠侧边栏。
- 用户看到友好错误文案，技术细节只写入日志。

## 下载与安装

| 渠道 | 安装包 | 说明 |
| --- | --- | --- |
| **在线安装器（推荐）** | [SeraphineRust-Online-Installer.exe](https://gitee.com/wxbns/seraphine-rust/raw/main/installer/online/SeraphineRust-Online-Installer.exe) · [GitHub](https://github.com/Mcloud136/Seraphine-rust/raw/main/installer/online/SeraphineRust-Online-Installer.exe) | 约 1 MB，运行后自动下载并启动最新版中文安装包；仅需下载一次 |
| Gitee（离线包） | [SeraphineRust-2.2.5-setup-zh.exe](https://gitee.com/wxbns/seraphine-rust/releases/download/v2.2.5/SeraphineRust-2.2.5-setup-zh.exe) | 全中文 Inno Setup 向导，适合首次安装 |
| Gitee | [v2.2.5 Release](https://gitee.com/wxbns/seraphine-rust/releases/tag/v2.2.5) | 中文包、NSIS、签名与 ARAM 数据 |
| GitHub | [Seraphine.Rust_2.2.5_x64-setup.exe](https://github.com/Mcloud136/Seraphine-rust/releases/download/v2.2.5/Seraphine.Rust_2.2.5_x64-setup.exe) | NSIS 自动更新包，与更新器下载的是同一个 |
| GitHub | [v2.2.5 Release](https://github.com/Mcloud136/Seraphine-rust/releases/tag/v2.2.5) | 全部构建产物与源码 |
| 最新版 | [Releases / latest](https://github.com/Mcloud136/Seraphine-rust/releases/latest) | 始终指向当前最新版本 |

安装前请确认已安装 **Microsoft Edge WebView2 Runtime**（Windows 10/11 通常已自带；缺失时安装程序会提示）。两种安装包统一安装到：

- `%LOCALAPPDATA%\Seraphine Rust`

两种安装包使用同一目录与同一用户数据：建议同一台机器只保留一种安装包，切换时先卸载旧包再装新包。用户数据位于 `%LOCALAPPDATA%\Seraphine` 与 `%APPDATA%\Seraphine`；卸载程序不会删除这些数据。

## 常见问题

**该选 NSIS 还是 Inno 安装包？**
两者内容相同、都自带主题素材。NSIS 是自动更新通道（更新器下载的就是它）；Inno 提供全中文向导，适合首次安装或从 Gitee 手动下载。

**运行需要管理员权限吗？**
需要。应用清单请求 `requireAdministrator`：客户端（尤其经 WeGame 启动时）以管理员运行时，普通权限进程读不到它的 lockfile 与凭据，也就连不上。Windows 会在启动时请求一次 UAC（关闭了 UAC 的机器直接以管理员令牌启动）；安装程序本身仍是按用户安装，不需要提权。

**启动后任务栏闪一下就没窗口？**
确认没有另一个实例在运行（单实例会把旧窗口唤到前台）；若仍无窗口，查看 `%LOCALAPPDATA%\Seraphine\app\log\seraphine.log` 与启动时弹出的原生提示。缺少 WebView2 Runtime 时安装程序会提示下载。

**开机自启会弹 UAC 吗？**
设置 →「常规」里开启「开机自启（管理员）」后，会注册一个系统任务计划：登录 Windows 15 秒后以最高权限启动一次；之后从快捷方式启动只会唤起已有窗口，不再弹 UAC。关闭开关或卸载程序（NSIS 与 Inno 两种安装包都带清理）会删除该任务。默认关闭。

**OP.GG 显示获取失败？**
先确认能正常打开 `op.gg`；应用使用系统网络设置，需要代理时请自行开启系统代理或代理程序。2.1.1 已修复锁定默认值导致的参数错误；若仍失败，日志会记录具体参数。

**为什么有两个 msedgewebview2.exe？**
这是 WebView2（Edge Chromium）的多进程模型，所有主题与界面都在其中渲染，属正常现象。

**卸载会删掉我的设置和缓存吗？**
不会。卸载只移除程序目录；`%LOCALAPPDATA%\Seraphine` 与 `%APPDATA%\Seraphine` 需要你手动删除。

## 在线安装器

`SeraphineRust-Online-Installer.exe`（约 1 MB）是复用式引导器：每次运行读取 `updater/latest.json`（Gitee 优先、GitHub 回退），默认下载最新版中文 Inno 安装包，校验 SHA-256 后直接启动安装程序；中文包不可用时会回退到带签名校验的 NSIS 自动更新包。它不需要随版本重建，发布流水线会把它一并附在 Release 资产中。

## 更新机制

- 更新清单使用固定标签 `updater`，由 Tauri updater 校验 minisign 签名。
- 清单使用固定 raw 地址（Gitee 优先、GitHub 回退），发布时随版本提交原子更新；清单里的安装包地址指向 Gitee 下载源。
- 回退发生在清单获取阶段；一旦拿到 Gitee 清单，下载地址就是清单中的 Gitee 安装包。
- Gitee 原始文件可能缓存 1–5 分钟；发布后短时间内检查更新可能仍读到上一版，稍后重试即可。

固定地址：

```text
Gitee  https://gitee.com/wxbns/seraphine-rust/releases/download/updater/latest.json
GitHub https://github.com/Mcloud136/Seraphine-rust/releases/download/updater/latest.json
```

## 从源码构建

前置条件：Windows 10 1809+ x64、Node.js 22+（CI 使用 26）、Rust stable、Visual Studio Build Tools（C++ 桌面开发）、WebView2 Runtime。

```bash
git clone https://github.com/Mcloud136/Seraphine-rust.git
cd Seraphine-rust/rust/app
npm ci
npx tauri build
```

运行 Rust 测试：

```bash
cd ..
cargo test --release --workspace
```

构建中文 Inno Setup 安装包（需安装 Inno Setup 7.x；CI 固定使用 7.1.1 并校验 SHA-256）：

```text
cd ..
set SERAPHINE_INSTALLER_VERSION=2.2.5
"C:\Program Files\Inno Setup 7\ISCC.exe" installer\seraphine-rust.iss
```

签名构建需要本机的 updater 私钥；私钥不进入仓库，也不要在日志或截图中暴露：

```bash
export TAURI_SIGNING_PRIVATE_KEY="$(cat "$HOME/.seraphine/updater.key")"
export TAURI_SIGNING_PRIVATE_KEY_PASSWORD=""
npx tauri build
```

旧 Python/PyQt 版已归档在 GitHub 的 `legacy-python` 分支；`main` 只维护 Rust/Tauri 与 Rust 发布工具，不再包含 Python 应用或 PowerShell 脚本。

## 项目结构

```text
rust/
  app/                  Tauri 2 工程（src-tauri + React 前端）
  crates/seraphine-core 配置、LCU/SGP、战绩、搜索、OP.GG、ARAM、自动化
  tools/aram-data       ARAM 数据生成 CLI（Wiki / jsdelivr）
  tools/release         latest.json 生成与 Gitee Release 发布
  sidecar/              旧 Python 后端的 Rust sidecar（保留）
  resources/data        ARAM 内置快照与清单
  resources/images      图标回退资源
installer/              Inno Setup / NSIS 相关资源
docs/                   升级总结与设计文档
.github/workflows/      Rust 构建、发布与 Gitee 镜像
```

## 安全与合规

- Seraphine 只使用英雄联盟客户端 API（LCU）与公开数据接口；除用户主动使用「锁定游戏设置」会切换客户端配置文件的只读属性外，不修改游戏内容文件、不读取游戏内存。
- 客户端写操作默认开启，但受允许清单、阶段校验、请求哈希、读回确认与 30 天写守卫约束；失败或结果未知时不会盲目重试。
- LCU API 的使用仍存在账号风险；本项目不保证不会被处罚，请自行评估并在自己的账号上使用。
- Seraphine 不是 Riot Games 官方产品，也未获得 Riot Games 认可；Riot Games、League of Legends 及相关资产归 Riot Games, Inc. 所有。

## 致谢

本项目实际使用或参考了以下开源项目与数据源：

- **Riot Games / League of Legends**：LCU API、Data Dragon 与游戏资源。
- **[League of Legends Wiki](https://wiki.leagueoflegends.com/)**：ARAM 加成数据来自 `Module:ChampionData/data`（CC BY-SA 3.0），由 CI 生成版本化快照。
- **[nomi-san/balance-buff-viewer](https://github.com/nomi-san/balance-buff-viewer)**（MIT）：Wiki 不可达时的预解析数据回退来源。
- **[CommunityDragon](https://raw.communitydragon.org/latest/)**：客户端资源与图标参考。
- **腾讯游戏**：国服英雄列表与部分资源（`game.gtimg.cn`）。
- **[OP.GG](https://op.gg/)**：榜单、出装与符文数据（非官方接口）。
- **[Tauri](https://tauri.app/)**、**[React](https://react.dev/)**、**[Fluent UI](https://react.fluentui.dev/)**、**[Vite](https://vite.dev/)**、**[TypeScript](https://www.typescriptlang.org/)**：桌面外壳与界面。
- **Rust 生态**：tokio、serde、reqwest、tokio-tungstenite、sha2、thiserror、minisign-verify 等。
- **[Intel PresentMon](https://github.com/GameTechDev/PresentMon)**：游戏帧时间 A/B 测量。
- **[Inno Setup](https://jrsoftware.org/isinfo.php)** 与 NSIS/Tauri bundler：安装包。
- **主题素材**：B 站作者 Ejitu（Grok 蝙蝠娘贴纸与夜景）、-洛洛i-（Ani 表情包）等同人作品，版权归原作者，仅个人非商业使用。
- **[GitHub Actions](https://github.com/features/actions)** 与 **[Gitee](https://gitee.com/)**：构建、镜像与分发。
- 感谢所有通过 issue、日志和实机对局反馈问题的玩家。

## 许可

本项目使用 [MIT License](LICENSE)。安装包内另附中文用户协议；第三方数据、游戏资源与同人素材遵循其各自许可与权利归属。
