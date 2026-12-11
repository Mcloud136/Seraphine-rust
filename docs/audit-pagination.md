# 对局分页（首页 5 条 / 加载更多无新战绩）审计

- 日期：2026-12-09
- 范围：`career_overview` / `player_overview` / `matches_page` / `SearchPage.loadMore`
- 性质：只读审计（未改代码）；结论区分「代码已证实」与「需真机确认」

## 1. 结论摘要

1. **首屏条数不是硬编码**：由设置项 `functions.careerGamesNumber`（1–20，默认 20）决定；`career_overview`（App「对局信息」）与 `player_overview`（搜索页）共用该值。代码中不存在 5 的硬编码。
   - 证据：`rust/crates/seraphine-core/src/config.rs:335-337`（默认 20）、`rust/app/src-tauri/src/main.rs:298`、`:324`（`clamp(1,20)`）、`rust/crates/seraphine-core/src/career.rs:92`（`match_history(0, limit)`）。
   - 本机 `%LOCALAPPDATA%\Seraphine\app\config.json` 实测 `careerGamesNumber=20`（mtime 2026-11-28）。若报告设备显示 5 且设置为 20，则**首屏 LCU 只返回了 ≤5 条**，需日志确认（见 §5）。
2. **「加载更多」不前进属于设计缺陷，与 LCU 语义叠加放大**：
   - 游标取 UI 去重后的 `matches.length`（`SearchPage.tsx:468`），不是 LCU 原始偏移；任何重复/过滤都会让游标卡住。
   - 后端把 `begin` 直接当 LCU `begIndex`，并用「取回前 `limit` 条」+`matches.len() >= limit` 推断 `hasMore`（`career.rs:103-113`）。若 LCU 忽略/不完整支持 `begIndex>0`（社区示例几乎都用 `begIndex=0`），返回的是从头开始的窗口 → 去重后 0 新增，而 `hasMore` 仍为 true，形成「点不完、加不出」。
   - 首屏没有 `hasMore` 信号，按钮初始恒显示（`SearchPage.tsx:291`、`:673`），即使后端只有 5 条也会显示。
3. **修复方向不是改 `hasMore` 边界，而是「原始游标 + 从 0 扩窗 + 只对新增切片拉详情 + 0 新增即停」**（方案 A′，§3）。SGP 可作为后续数据源升级（方案 B），不建议本次为修 bug 直接切换。

## 2. 现状链路（代码证据）

| 环节 | 行为 | 位置 |
|---|---|---|
| 首屏（对局信息） | `career_overview` → `overview_for_puuid(limit)` → `match_history(0, limit)` → `summarize_history(limit)` | `main.rs:293-301`、`career.rs:66-101` |
| 首屏（搜索） | `player_overview` → 同上，limit 同配置 | `main.rs:317-329`、`SearchPage.tsx:372-378` |
| 加载更多 | `begin = matches.length`；`end = begin + 9`；`matches_page(puuid, begin, end)` | `SearchPage.tsx:464-478` |
| 后端分页 | `begIndex=begin&endIndex=end`；`limit=end-begin+1`；`take(limit)`；`hasMore = len >= limit` | `career.rs:103-113`、`:116-151` |
| 详情 | 每页对 `selected`（≤limit）逐条 `get /lol-match-history/v1/games/{id}`，并发 6 | `career.rs:116-151` |
| 合并 | 前端按 `gameId` 去重后展示；`hasMore = page.hasMore && page.matches.length>0` | `SearchPage.tsx:315-326`、`:474` |
| 首屏无 hasMore | `hasMore` 初始 true，按钮在 `filter==="all"` 时恒显示 | `SearchPage.tsx:291`、`:673` |

补充事实：
- 详情缓存 `ttl_for("/lol-match-history/v1/games/…")` 为 24h（`rust/crates/lcu/src/cache.rs:93-100` 及测试 `:203`），列表 `/matches` 为 5s；缓存总上限 8MB / 64 条（`:8-9`）。
- TFT 使用独立端点 `products/tft/…?begin=0&count=N`（`tft.rs:27-28`），不受本次影响。
- 旧 Python `connector.getSummonerGamesByPuuid(0,4)` 与 `gameinfo.rs:411` 的 `match_history(0,4)+take(5)` 都按 **endIndex 含端点** 的用法，说明现有 `limit=end-begin+1` 的口径与项目内经验一致；不是首要问题。

## 3. 根因判断

### 已证实（代码层，确定性）
- 游标来自**去重后的 UI 长度**，非原始偏移；重复/无效条目会使游标与 LCU 偏移脱节。
- `hasMore` 依赖「摘要条数 ≥ 请求窗口」，既可能误判（整页重复仍 true），也无法区分「服务端上限」与「暂无更多」。
- 首屏没有 `hasMore`/总量信息，按钮恒显示，用户必然点到一个不前进的状态。
- `matches_page` 未校验 `puuid`/`begin/end`（`main.rs:332-342`、`career.rs:103`）；前端 `if (!puuid) return` 为静默无反馈（`SearchPage.tsx:465`）。
- 若 LCU 对 `begIndex>0` 返回重叠窗口，后端 `take(limit)` 会取窗口**开头**的重复项，去重后 0 新增——与报告现象完全一致。

### 待真机确认（高概率推断）
- **H1（主假设）**：国服 LCU 的 `products/lol/{puuid}/matches` 对 `begIndex>0` 不可靠（忽略或只接受 0），返回从头开始的窗口。社区示例均为 `begIndex=0`；需日志确认真实窗口起点。
- **H2**：客户端本地 product 只加载了少量（如 5 条），`endIndex` 增大也不回源；此时任何以该端点为基础的分页都无数据可翻，应转 SGP。
- **H3（次要）**：`endIndex` 为排他语义时 `limit` 多算 1，导致 `hasMore` 提前变 false；与「无新增」不符，不作为主因。
- 其它已排除：`puuid` 为空会走提前返回（静默，但不是本报告主路径）；`gameId` 缺失过滤最多导致少行，不会产生「按钮常驻却 0 新增」。

## 4. 方案对比

| 方案 | 改动面 | 正确性 | 性能 | 回归风险 | 结论 |
|---|---|---|---|---|---|
| **A. 后端 nextBegin/rawCount + 前端独立游标** | `career.rs` 返回 `nextBegin/rawTotal/hasMore`；`SearchPage` 用游标 ref | 修复游标脱节；若 LCU 忽略 begIndex 仍可能重叠（靠「0 新增即停」兜底） | 列表请求不变；详情仍 10/页 | 低 | 可行，但需与 A′ 合并 |
| **A′（推荐）从 0 扩窗 + 切片 + 只对新增拉详情** | `matches_page` 内部改 `match_history(0, end + 1)`（含探测条），对 `games[begin..=end]` 切片后 `summarize`；返回 `nextBegin=end+1`、`rawTotal`、`hasMore`（rawTotal>end+1） | **与 begIndex 是否被支持无关**；首屏也可返回 hasMore/总量 | 列表 payload 随 end 增长（摘要，通常 ≤ 数十 KB）；详情仍只取切片 10 条；命中 24h 详情缓存 | 低-中（改动集中在 `matches_page`；`overview` 不动） | **推荐** |
| B. SGP `startIndex/count`（参考 `gameinfo.rs:277` 的 `/match-history-query/v1/products/lol/player/{puuid}/SUMMARY`） | 新 SGP 解析 + 可用性回退 | 数据源更权威，分页语义明确 | 摘要更小；详情仍需 LCU/SGP 拉取 | 中-高（SGP 不可用地区/离线需回退；字段差异） | 后续升级项，不作为本次修 bug 首选 |
| C. 仅修 `hasMore` 边界 | 1 行（`limit=end-begin`） | 只处理排他语义；不解决重复/0 新增 | 无 | 低 | **不足以修复报告问题** |

推荐落地顺序：
1. **先加诊断日志**（不改行为）：后端记录 `begin/end/rawLen/gameCount/firstGameId/lastGameId/summarized/nextBegin/hasMore`；前端 `ui_log` 记录请求窗口、返回条数、去重后新增数。一次真机点击即可判定 H1/H2。
2. 按 A′ 实现（见 §5），若日志证实 begIndex 可用，A′ 仍正确（只是列表请求略大于最小窗口）。
3. SGP（B）作为后续可选增强：LCU 上限/可用性实测不满足时再切，保留 LCU 回退。

## 5. 推荐设计（A′ 细节）

- 后端 `matches_page(session, catalog, puuid, begin, count)`：
  - 校验 `puuid.trim()` 非空、`count` clamp 1..=20、`end = begin + count - 1`（含端点，与现有经验一致）。
  - 请求 `match_history(0, end + 1)`（多取一条探测，**不再依赖 begIndex**）；`all = games.games`。
  - 若 `all.len() <= begin` → `matches=[]`、`nextBegin=begin`、`hasMore=false`。
  - 否则 `slice = all[begin ..= min(end, all.len()-1)]`；只对 slice 调 `summarize_history`（详情并发 6，条数 ≤ count）。
  - 返回 `{ matches, nextBegin: end+1, rawTotal: all.len(), hasMore: all.len() > end+1 }`；`gameCount` 若响应含则一并返回便于判断上限。
- 首屏 `overview_for_puuid`：同样返回 `hasMore`（`rawTotal > limit`）与 `rawTotal`，前端据此决定按钮初始可见性。
- 前端 `SearchPage`：
  - 用 `cursorRef` 保存 `nextBegin`；`loadMore` 传 `{begin: cursor, count: 10}`；成功后 `cursor = page.nextBegin`。
  - 去重仅用于展示；若 `page.matches` 去重后新增 0 → `setHasMore(false)` 并提示「没有更多对局」。
  - 新搜索时重置 cursor/extra/hasMore；`puuid` 为空时禁用按钮并提示，而非静默 return。
- 若 LCU 连 `endIndex` 都忽略（H2，固定返回 5）：一次点击后 `rawTotal<=end+1` → `hasMore=false`，按钮消失，行为诚实；此时记为「数据源限制」，后续用 SGP 解决。

## 6. 性能与回归风险

- 每页详情数不变（≤10，并发 6 → 2 波）；详情 24h 缓存，重复窗口的详情命中缓存。A′ 不会增加详情请求；只可能让列表请求的 `endIndex` 增大（摘要数组，成本低）。
- 8MB/64 条 LRU：详情体量大时仍可能淘汰；建议实测一页 10 条详情后的 cache 命中率，必要时提高上限或对分页详情做短 TTL 复用。**这不是本次回归，但需监控**。
- `overview`（对局信息/首页）路径不改请求窗口（仍 0..limit），避免影响首屏；只新增返回字段，前端兼容。
- 搜索页筛选（`filter`）只影响展示，不参与游标；A′ 保持。
- TFT（`tft_recent`）与 `gameinfo`（SGP + 0..4）不走 `matches_page`，无回归。
- 若 H2 成立，把 `begIndex` 换成 0..end 后列表请求增大，但仅在用户点击时发生，且 5s 列表缓存可吸收重复点击。

## 7. 测试计划

### 单元（`career.rs`）
将「取历史 → 切片 → 摘要」分解为可注入的纯函数（如 `page_slice(history, begin, count)` + `build_page(fetch_detail, slice)`），覆盖：
1. 满窗口：`rawTotal = end+1` → `hasMore=true`，`nextBegin=end+1`。
2. 短 product（如 5 条）：请求 0..9 → 返回 5，`hasMore=false`。
3. 忽略 begIndex 的响应（每次返回同一窗口）→ 切片仍前进、`nextBegin` 单调、无重复推进失败。
4. 忽略 endIndex（固定 5 条）→ 第二次 begin>=5 → 空页、`hasMore=false`。
5. 窗口内 `gameId` 缺失/重复 → 展示去重、游标不受影响。
6. `puuid` 空、`count=0/过大`、`begin` 超 total → 明确错误/空页。
7. 首屏 `overview_for_puuid` 返回 `hasMore/rawTotal` 与 `limit` 一致。
（现有 `career.rs:236-300` 已有 `summarize_game` 两个用例可复用。）

### 前端（Vitest，项目已有）
抽出纯 `mergePage(prev, page) -> { merged, added, nextCursor, hasMore }` 并测试：
- 重复页 → `added=0` → `hasMore=false`；
- 部分重叠 → added>0、cursor 前进；
- 新搜索重置。

### 真机（必须）
报告账号上连续点击 3 次「加载更多」，采集日志（见 §8）并确认：
1. 首屏 `rawLen` 与设置 20/5 的关系；
2. `begIndex>0` 时返回窗口的 `firstGameId` 是否等于第 1 页开头（H1）；
3. `endIndex` 增大时 `rawLen` 是否增长（H2）；
4. `gameCount`（若存在）是否 > 当前条数；
5. 每次点击「去重后新增」是否为 0 及其发生页；
6. 隐藏战绩/新号/大号各 1 次。

## 8. 需新增的 debug 日志字段（诊断阶段）

后端 `matches_page`：
`log::debug!("matches_page begin={begin} end={end} rawLen={} gameCount={:?} first={:?} last={:?} summarized={} nextBegin={} hasMore={}", …)`（不含 puuid/昵称）。
前端 `loadMore`：`ui_log("matches_page request begin=… end=… returned=… added=… hasMore=…")`（仅计数与 id 尾号，避免输出个人信息）。

## 9. 需真机确认项（验收门）

- [ ] 报告设备 `careerGamesNumber` 实际值（若是 5，首屏 5 条属配置；改 20 复测）。
- [ ] LCU 是否支持 `begIndex>0`（H1）。
- [ ] `endIndex` 增大能否取到更多（H2/上限）。
- [ ] 详情 10 条/页时 8MB LRU 命中率与耗时。
- [ ] SGP 摘要端点在该账号可用性与字段完整性（B 方案前置）。

## 10. 结论

- **首屏 5 条**：配置项驱动（默认 20；本机为 20），非硬编码。若报告设备设置为 20 仍只显示 5，则首屏 LCU 返回不足，需按 §8 日志定性。
- **加载更多无新增**：必然存在的游标/`hasMore` 设计缺陷 + 高度疑似 LCU `begIndex>0` 不生效；**推荐 A′（从 0 扩窗、原始游标、切片拉详情、0 新增即停）**，先加日志再改，避免盲改边界。SGP 为后续数据源升级，非本次首选。
