# Seraphine 整应用 Rust 迁移地图

目标：用 Rust 重写 Seraphine 全部功能（Tauri 外壳 + Rust 业务核心 + React 前端），功能等价于 Python 版，旧版保留为回退，直至全部硬门槛通过。

决策：见 [DECISIONS.md](DECISIONS.md)。术语：见 [GLOSSARY.md](GLOSSARY.md)。移植规则：见 [RULES.md](RULES.md)。

## 状态图例

`open` 未开始 · `claimed by <session> <date>` 进行中 · `done` 已通过本单元验收 · `blocked`

## 波次与单元

### Wave 0 — 基础设施与垂直切片

| 单元 | 内容 | 状态 |
| --- | --- | --- |
| W0-1 | 工具链：Node 26、Tauri CLI、WebView2、MSVC 链接器 | done (2026-11-26) |
| W0-2 | `seraphine-core`：配置、路径、LCU 会话、事件与职业页服务已抽出；sidecar 尚未改为薄壳 | open |
| W0-3 | Tauri 外壳：无边框窗口、Mica、托盘、单实例、日志、命令注册 | done (2026-11-26) |
| W0-4 | LCU 发现/连接/重连与事件流（Tauri event 推送） | done (2026-11-26) |
| W0-5 | 配置迁移：旧 `config.json` → `schemaVersion` 新格式 | done (2026-11-26) |
| W0-6 | 职业页：召唤师信息、段位、最近战绩、头像与英雄图标 | done (2026-11-26) |
| W0-7 | 打包与更新：Tauri bundle、签名清单、WebView2 检测 | done (2026-11-27，含签名 updater 与端到端安装验证；真实发布待上传) |
| W0-8 | rust-anything 单元录制：`sync.py` 导入即联网并需真实凭据，`scripts/` 不可安全桥接；`app/backend/` 为多文件单元，暂不单独 bridge | blocked |

### Wave 1 — 搜索与战绩详情

| 单元 | 内容 | 状态 |
| --- | --- | --- |
| W1-1 | 搜索页：按名称/PUUID 搜索、错误提示 | done (2026-11-26) |
| W1-2 | 战绩详情：双方阵容、装备/符文/召唤师技能、禁用、本人高亮 | done (2026-11-26) |
| W1-3 | 分页加载、队列筛选、搜索历史与段位刷新 | done (2026-11-26) |

### Wave 2 — 对局信息、BP 与 ARAM

| 单元 | 内容 | 状态 |
| --- | --- | --- |
| W2-1 | 对局信息页：己方/敌方、召唤师技能、符文、战绩 | in progress（SGP+LCU 数据与 UI 已完成，待选人/对局真机验证） |
| W2-2 | 英雄选择/BP：禁用/选用、交换、自动化（写守卫默认关） | in progress（自动禁用/选用/技能/交易/接受对局已实现；选人真机验证待做） |
| W2-3 | ARAM 加成展示与本地/远端数据更新 | in progress（本地展示与远端更新/校验/节流已实现；尚未配置真实 feed 做真机验证） |
| W2-4 | 游戏内信息条、窗口修复工具 | in progress（Live Client Data 实时卡已接入；窗口修复 2026-11-27 真机通过，已与返回大厅/修复无限加载 `POST /lol-lobby/v2/play-again` 合并为一键修复；play-again 仅在 `EndOfGame`/`PreEndOfGame`/`WaitingForStats` 触发，`None`/`Lobby`/匹配/选人/对局/重连阶段跳过、只修窗口；真机待验） |

### Wave 3 — OP.GG

| 单元 | 内容 | 状态 |
| --- | --- | --- |
| W3-1 | 榜单：位置/段位/模式筛选、英雄卡片 | done (2026-11-26，韩服翡翠+ 下路真机验证) |
| W3-2 | 出装与符文详情、图标解析 | done (2026-11-27，真机装备/技能/克制面板 + ranked perks 后端验证) |
| W3-3 | 启动时序与资源预算（沿用异步调度器） | done (2026-11-26，60s 缓存、异步调度器；按需加载不阻塞启动) |

### Wave 4 — TFT

| 单元 | 内容 | 状态 |
| --- | --- | --- |
| W4-1 | TFT 战绩列表与详情 | done (2026-11-26，真机 20 场验证) |
| W4-2 | TFT 信息条 | done (2026-11-27，TFT 战绩卡已覆盖排名/等级/单位/强化信息) |

### Wave 5 — 辅助、设置、更新

| 单元 | 内容 | 状态 |
| --- | --- | --- |
| W5-1 | 辅助工具页（改名、状态、离线等） | done (2026-11-27，含窗口修复；UAC 路径待真机验证) |
| W5-2 | 设置页全量项与即时生效 | done (2026-11-27，含名单/技能/队列筛选/客户端；语言切换按用户决定暂缓) |
| W5-3 | 自动更新（Tauri updater）与回滚 | done (2026-11-27，本地源 2.0.0→2.0.1 全链路验证) |
| W5-4 | 托盘菜单、启动游戏、关闭行为 | open |

### Wave 6 — 验收与切换

| 单元 | 内容 | 状态 |
| --- | --- | --- |
| W6-1 | 全功能核对表逐项真机验收 | open |
| W6-2 | 性能对比：启动、内存、CPU、LCU 交互延迟 | in progress（启动/CPU/内存已测，见 [PERF.md](PERF.md)；帧时间与 OP.GG 延迟待补） |
| W6-3 | 灰度发布与回退演练 | open |
| W6-4 | Python 运行时依赖移除审计 | open |

## 开放问题

- OP.GG 的“海克斯大乱斗”模式数据由上游提供，当前版本 16.15，可能滞后于客户端；界面显示数据版本，待上游更新。
- 签名证书与 Tauri updater 密钥的保管方式。
- OP.GG 图标资源是否继续缓存到 `%LOCALAPPDATA%/Seraphine`（与旧版共享只读）。
- 是否需要保留 `seraphine-sidecar` 作为第三方调用接口。

## 范围外

- macOS/Linux 支持。
- 像素级 UI 还原。

## 战利品管理（2026-12-22，首期）

- 导航：侧边栏第 9 项「战利品」（`loot`），`App.tsx`、`sidebarArt.ts`、`main.rs` 的 `SIDEBAR_NAV_IDS`/`sidebar_nav_aliases`、`chibiFigure.tsx` 同步。
- 核心：`rust/crates/seraphine-core/src/loot.rs`（解析/分类/配方校验/计划/哈希/响应证据/不等式读回）、`loot_service.rs`（审计 JSONL、隔离存储与对账）、`writes.rs` + `loot_batch.rs`（`craft_loot_batch` 批次引擎，复用守卫与 `loot_lock`）。
- 命令：`loot_overview`、`loot_recipes`、`loot_preview_craft`、`loot_craft_batch`、`loot_stop_batch`；事件 `loot://progress`、`loot://exit-blocked`。
- 写入范围：Profile D 分解（CHAMPION/SKIN/WARDSKIN/EMOTE_RENTAL、STATSTONE_SHARD）；Profile O 开启单槽宝箱；Profile R 三合一重随（`CHAMPION_reroll`/`SKIN_reroll`，三槽同类型碎片）。碎片升级成品已移除，`UPGRADE` 配方只读展示。
- 安全：`allowed()` 不放行 `/lol-loot/`；`plan_hash` 必填；逐项预检 + 响应为主 + 读回兜底（单向不等式）；Unknown 按 lootId 持久化隔离（POST 前落盘，崩溃安全；隔离落盘失败则不发 POST）；50 项上限；混批/重复/全非法拒绝；退出拦截（托盘退出与非托盘关闭）；协作式停止（完成当前项后停止）。
- 证据：`rust/crates/seraphine-core/tests/fixtures/loot/`（脱敏正样本、负样本、`probe-metadata.json`）；实机 2026-12-22 HN1：分解 CHAMPION_RENTAL_74 蓝精 12428→13058；异常路径实机：LOOT_BUSY、过期/缺失 `plan_hash` 拒绝且无 POST、关闭窗口拦截（`loot://exit-blocked`）、托盘退出拦截、协作式停止 2/3、隔离对账与 300s TTL、368 宽预览弹窗 324px 无溢出。
- 命名映射（计划原文 → 实现）：`normalize_asset_path` → `normalize_loot_asset_path`（`catalog::asset_path_allowed` 复用）；`validate_recipe_profile` → `validate_disenchant_recipe` / `validate_upgrade_recipe`；`build_craft_body` → `PlanItem::craft_body`（`plan_batch` 内构建）；`preview_batch` → `plan_from_transport` / `plan_with_map` + 纯函数 `plan_batch`；`LootCraftRequest` → `LootCraftSpec`（`craft_loot_batch` 另收 `plan_hash`）。

- 2026-12-22 新账号补充：宝箱单开（CHEST_368）、三合一（CHAMPION_reroll，3 碎片→永久 明烛）、多物品分解（repeat=2）、总览识别 6 种可开启宝箱；价值+类型联合筛选（大于等于/小于等于 + 英雄/皮肤碎片）与钥匙钱包显示。
