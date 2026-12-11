# prototype-shell 独立评审报告（review-design 阶段）

- 日期：2026-12-09
- 范围：`git diff`（12 个已修改文件）+ 新增 `ThemeArt.tsx` / `themeArtLoader.ts` / `emptyArt.tsx` / `theme.test.ts` / `scripts/*` / `docs/design/*`
- 结论：**需修正后重审**（1 项阻断 + 5 项应修）；未发现越界改动、未发现暂存/提交、未发现新增图片入库
- 评审方式：只读（`git diff`、直接读文件、`cargo test`、`npx tsc --noEmit`、`npm test`、临时 `/tmp` 校验程序）；**未修改任何源码**

## 一、阻断项

### B-1 侧栏 200px 造成「搜索信息」页在最小窗口宽度下横向溢出（回归）
- 位置：`rust/app/src/App.tsx:515`（`200px 1fr`）、`App.tsx:133-136`（content `padding: 24px 28px`）、`rust/app/src/SearchPage.tsx:166-171`（`minmax(360px,1fr) minmax(380px,1.1fr)` + `gap:16px`）、`rust/app/src-tauri/tauri.conf.json:19`（`minWidth: 960`）
- 问题与理由：窗口 960px 时内容列 = 960 − 200 = 760，减去左右 padding 56 → 可用 **704px**；搜索页双轨最小宽度 360+380+16 = **756px** > 704px → 横向溢出（`content` 只有 `overflowY:auto`，overflow-x 计算为 auto → 出现横向滚动条/右列被裁）。改动前侧栏 128px 时可用 776px ≥ 756px，不溢出。**这是本次 128→200 引入的回归**，违反「不横向溢出」铁律；368px 视口下更严重（可用 168px）。
- 建议修法（任选其一，最小改动优先）：
  1. `SearchPage.tsx:168` 改为自适应：`gridTemplateColumns: "repeat(auto-fit, minmax(min(360px, 100%), 1fr))"`（窄于 ~756px 自动单列）；
  2. 或在 `App.tsx` 用 `matchMedia("(max-width: 1100px)")` 自动 `setCollapsed(true)`（侧栏 64px）；
  3. 或把 `content` 的水平 padding 降到 16px 并同步收紧搜索页最小轨宽（360/380 → 320/340）。
- 验收：窗口 960px 与 368px 各截一次「搜索信息」页，确认无横向滚动条、右列完整。

## 二、应修项

### E-1 `theme_asset` 未拒绝 `:`，Windows 盘符相对路径可越出缓存目录（安全）
- 位置：`rust/app/src-tauri/src/main.rs:256-284`（校验 `:259-263`，拼接 `:277`）
- 验证：临时程序实测 `PathBuf::from(r"...\theme-assets").join("C:secret.png")` → **`C:secret.png`**（基路径被整体替换）；`C:\Windows\win.png` 被 `\\` 拦截、`..\x.png` 被 `..`+`\\` 拦截，因此可利用形态是 `X:name.png`（盘符相对路径，相对进程当前目录）。
- 影响：渲染层可读取缓存目录之外、扩展名限定为 png/jpg/jpeg/webp 的本地图片并转成 data URL；需本地/恶意渲染层触发，影响面限于图片，仍属路径约束被绕过。
- 建议修法：`name` 改为严格白名单（`^[a-z0-9._-]+\.(png|jpg|jpeg|webp)$`，且显式 `!name.contains(':')`），并在读文件前做 `canonicalize()` + `starts_with(cache_dir)` 二次校验；顺带把 `metadata` 与 `read` 之间的 TOCTOU 收敛为「先读后判长度」或读后复检。

### E-2 Mica 被不透明 canvas 彻底遮蔽（回归）
- 位置：`rust/app/src/App.tsx:464-469`（`var(--s-bg-canvas, rgba(247,247,247,0.80))`）、`rust/app/src/styles.css:25/56/87`（三套皮肤 `--s-bg-canvas` 均为不透明 HEX）、`rust/app/src-tauri/src/main.rs:1211-1214`（仍按 `personalization.mica_enabled` 应用 Mica）、`SettingsPage.tsx:376-377/491-493`（开关仍在）
- 问题与理由：半透明 fallback 永远不会生效；`mica_enabled` 是既有用户设置（Win11 默认开），改动后浅色模式下 Mica 完全不可见，且设置页仍可勾选 → 静默失效。深色分支仍用 `rgba(30,30,30,0.80)`，故仅浅色受影响。
- 建议修法（二选一，并在设置页写明）：
  1. 皮肤 canvas 改半透明（如 `--s-bg-canvas: #edfbf8cc` / gwen `#fff6eccc` / star `#f4f0ffcc`），保留 Mica；
  2. 或皮肤立绘启用时明确关闭 Mica（`main.rs:1211` 增加 `&& !config.theme.show_art` 或皮肤激活判断），并在设置页 Mica 开关下加说明「启用主题皮肤时云母效果不可见」。
- 验收：Win11 + Mica 开 + 三套皮肤各截图一次，确认能看出 Mica 或有明确说明。

### E-3 标题栏未消费 `--s-bg-titlebar` / `--s-text-on-titlebar`（设计未落地）
- 位置：`rust/app/src/App.tsx:71-77`（`styles.titlebar` 只有 display/align/padding/borderBottom）、`rust/app/src/styles.css:28/32、59/63、90/94`（变量已定义）
- 判定：**遗漏**（非有意）。全仓 grep 确认这两个变量无任何消费者；截图里三套皮肤标题栏都是浅色。
- 建议修法（必须复用现有 `styles.titlebar` 结构，不得新增白条框）：在 `App.tsx:71-77` 增加 `background: "var(--s-bg-titlebar, transparent)"` 与 `color: "var(--s-text-on-titlebar, inherit)"`；**同时**处理右侧连接状态文字与窗口控制按钮（`App.tsx:88-107` `titlebarRight`/`controlButton`）的对比度——gwen(`#6b4a3a`)/star(`#2b1d4e`) 为深底，Fluent 默认深色前景会不可读，需让它们继承标题栏文字色或使用 `--s-text-on-titlebar`。
- 验收：三套皮肤各截标题栏，确认无白字白底/低对比。

### E-4 深色模式下皮肤变量与 Fluent 深色 token 冲突（白字白底风险）
- 位置：`rust/app/src/HomePage.tsx:58-61`（卡片 `background: var(--s-bg-surface)` = `#ffffff`）、`HomePage.tsx:74-75/96-98/124`（`var(--s-text-*)`）、`rust/app/src/theme.ts:176-181`（dark 走 `createDarkTheme` 且不套 `skin.light`）、`styles.css`（无 `[data-skin][data-theme=dark]` 变量块）
- 问题与理由：`themeMode=dark` 是既有可用设置；改动后首页卡片仍是皮肤浅色（白）表面，而卡内 `Title3/Caption1/Subtitle1` 用 Fluent 深色 token（浅字）→ 白字白底。虽与「深色本轮不实现」重叠，但会造成既有深色用户可读性回归。
- 建议修法：皮肤立绘/皮肤启用时把 `themeMode` 强制为 Light 并在设置页说明；或为三套皮肤补 `:root[data-skin="…"][data-theme="dark"]` 变量块（仅 token，不做完整深色设计）。

### E-5 未跟踪图片存在被误提交的风险
- 位置：工作区未跟踪 `docs/design/*.png`（6 张 style board/主题稿）、`docs/test-evidence/*.png`（≥20 张截图）；`.gitignore:105-106` 只覆盖 `theme-assets`
- 现状：**当前没有任何暂存/提交**（`git diff --cached` 为空），符合「不得入库」；但 `git add -A` 会把上述图片一并加入。
- 建议修法：`.gitignore` 增加 `/docs/test-evidence/`；`docs/design/*.png` 明确「入库 or 忽略」并写进 design 文档；若确认不入库，加 `/docs/design/*.png`。

## 三、建议项

1. `rust/app/scripts/fetch-theme-assets.mjs:120`：`known.md5 === known.md5` 恒真（应为与磁盘实际 md5 比较，`:123` 已做），删除该冗余条件。
2. `fetch-theme-assets.mjs:171`：单个素材失败仅 `console.error` 后继续，进程退出码仍为 0；若用于 CI/脚本化，建议 `process.exitCode = 1`（miku 当前会「干净失败」但不会让调用方感知）。
3. `theme-assets.sources.json:3` 的 `SERAPHINE_THEME_ASSETS_DIR` 只对脚本生效；应用侧固定读 `paths.state/theme-assets`（`main.rs:277`、`paths.rs:27`），覆盖后应用读不到——建议注释说明「仅脚本调试用」或应用侧同步支持。
4. `rust/app/src/theme.test.ts` 仅 3 例（resolveSkin 回退/已知/未知 + brand 颜色）：建议补 `applySkin`/`cachedSkin`（localStorage 往返与非法值）、`buildTheme` 皮肤 token 生效与 dark 分支、`showArt` 默认 true。
5. `main.rs:246` 每次 `config_patch` 都 `emit("config://changed")`，主窗与 OP.GG 窗都会 `config_get` 重读（`App.tsx:311`、`OpggWindow.tsx:46`），叠加 SettingsPage 自身 `onSaved`；幂等但有冗余请求，可只在 theme/personalization 变更时发。
6. `App.tsx:339-347` `refreshCareer` 无序号守卫，60s 定时器与切页可能并发写 `career`；建议加 `seq` 校验（与 SearchPage 一致）。
7. `ThemeArt.tsx:56-70`：占位时容器仍 `role="img"` + `aria-label`，而内部 `EmptyArt` 是 `aria-hidden`；建议占位态去掉 `role`/`aria-label` 或给占位一个可读描述。
8. `App.tsx:784-796`：`tab !== "home" && … && tab !== "auxiliary"` 已排除全部 8 个 tab，该兜底分支永不渲染，可删除。

## 四、未发现问题的检查项

- **移除「个人信息」彻底**：全仓 `grep` 无 `"career"` 字符串；默认 tab 为 `home`（`App.tsx:264`）；无持久化 tab（`config.ts` 无 tab 字段）；无 `setTab("career")`、无任何页面跳转 career；TabList 为 8 项（home/search/gameinfo/functions/opgg/tft/auxiliary/settings）。
- **首页数据流**：`career_overview` 复用（`App.tsx:341`，未新增请求）；仅 `tab === "home" && connected` 时拉取 + 60s 轮询（`App.tsx:412-419`）；失败走 `friendlyError(cause, "读取战绩失败，请稍后重试。")`（中文、不刷屏）。首页结构符合基线：连接卡 + 召唤师头部 + 单双排/灵活组排段位卡 + 最近对局（`HomePage.tsx:329-336` 点击 → `onOpenMatch(gameId)` → `App.tsx:716-718` `openSearch({query, gameId})` 定位该局）。
- **皮肤切换/持久化/同步**：`config.theme.skin`（位置已裁决，正确）；`config.rs:296-306` 新增字段带 `serde(default)`（旧配置兼容）；`theme.ts:96-101` 非法 skin 回退 miku；`index.html` 首帧用 localStorage 设 `dataset.skin`；`applySkin` 写回缓存（`theme.ts:104-112`）；`config://changed` → 主窗与 OP.GG 窗同步（`App.tsx:311`、`OpggWindow.tsx:46`）；OP.GG 窗 `applySkin`（`OpggWindow.tsx:35-37`）。设置页皮肤下拉 + 「主题立绘」开关走 draft→「保存设置」→`config_patch`（`SettingsPage.tsx:541-563`、`358-384`），符合「预览后确认」语义。
- **素材链路**：脚本目录 `%LOCALAPPDATA%/Seraphine/app/theme-assets` 与应用 `paths.state.join("theme-assets")` 一致（`paths.rs:21-27`、`main.rs:277`）；manifest 写入缓存目录（`fetch-theme-assets.mjs:114`）；`.gitignore:105-106` 覆盖缓存；缺失/关闭立绘时 `loadThemeArt` catch → `undefined` → 抽象占位且不报错（`themeArtLoader.ts:35-43`、`ThemeArt.tsx:36-46`）；miku 仅接受 `rating=s` + `transparent_background` PNG（`fetch-theme-assets.mjs:81-105`），失败仅打印 `fail`；仓库内无新增图片文件、无暂存/提交。
- **铁律**：Tab 切换滚动归零（`App.tsx:274-277` 依赖 `[tab]`）；无 sticky（HomePage 无；Settings/GameFunctions 的 sticky/白底已在上轮移除且本轮未回退）；导航项 `minHeight:40px`、底部圆钮 40×40（`App.tsx:118-124/211-218`）；侧栏 200/64；国服术语（首页/搜索信息/对局信息/游戏功能/OP.GG/云顶之弈/辅助工具/设置；初音未来/咖啡甜心 格温/星之守护者）；英雄/技能/皮肤选择器（`IconPickerDialog.tsx`、`AuxiliaryPage.tsx`、`SkinPickerDialog.tsx`）本轮未改动，预览后确认与别名搜索未受影响。
- **回归面**：`catalog.rs` 仅抽出 `data_url`（`catalog.rs:333-337`），`asset_data_url` 行为不变；`config.rs` 仅新增带默认字段；`main.rs` 仅 2 个 hunk（`theme_asset` 命令 + `config://changed` + 注册），catalog 刷新、`repair_client`、`matches_page`、SGP 分页、设置、OP.GG、云顶、辅助工具均未触及；`git diff --cached` 为空（无暂存/提交）。

## 五、实际复核命令与结果

| 命令 | 结果 |
|---|---|
| `git status --short` / `git diff --stat` / `git diff --cached --stat` | 12 个已修改文件（+788/−402）+ 未跟踪新增；**无暂存内容** |
| `git ls-files | grep -iE "\.(png|jpg|webp|svg)$"` | 仅既有图标与 `docs/assets/seraphine-memory.png`，本轮无新增入库图片 |
| `grep -rn "var(--s-bg-titlebar\|--s-text-on-titlebar" rust/app/src` | 除 `styles.css` 定义外**无消费者**（确认 E-3） |
| `grep -rn "\"career\"\|tab === \"career\"" rust/app/src` | 无命中（移除彻底） |
| 临时程序 `/tmp/joincheck.rs`（`PathBuf::join`） | `join("C:secret.png")` → `C:secret.png`（基路径被替换，确认 E-1） |
| `cargo test -p seraphine-core --lib career::`（`rust/`） | 18 passed / 0 failed |
| `cargo test`（`rust/app/src-tauri`） | 10 passed / 0 failed |
| `npx tsc --noEmit`（`rust/app`） | exit 0 |
| `npm test`（`rust/app`） | 17 passed（format 8 + mergePage 4 + assetCache 5） |

未执行（需真机/授权）：Win11 Mica 实机截图、三套皮肤标题栏与 368px/960px 视口截图、`theme_asset` 越界实测（仅做了 `PathBuf::join` 语义验证）、脚本真实下载。

---

# 修正轮复审（F1–F9，2026-12-09）

复审方式：只读（`git diff`、读源码、临时 `/tmp` 校验程序、`cargo test`、`npx tsc --noEmit`、`npm test`、Fluent 组件源码核对）。**未修改任何源码、未暂存、未提交。**

## 一、逐项结论

| 项 | 结论 | 严重级别 | 关键证据 |
|---|---|---|---|
| F7 `theme_asset` 安全 | **通过** | 建议 | 见 §二实测：全部绕过尝试被拒；符号链接越界被 `canonicalize+starts_with` 拦截；错误信息不含绝对路径；无 panic |
| F2 `withBrandTokens` | **仍需修** | 应修 | Badge tint/outline brand 白字（`react-badge/lib/components/Badge/useBadgeStyles.styles.raw.js:135/163/194`：`colorBrandForeground1`/`colorBrandForeground2` 配 `colorBrandBackground2`）；`colorCompoundBrand*`（Switch/Checkbox/Link/Tabs）未覆盖 |
| F1 搜索页栅格规则 | **通过（可接受）** | 建议 | `styles.css` `@media (max-width:1100px){ main [data-search-grid]{…} }`；特异性 (0,1,1) > makeStyles 单类 (0,1,0)；`SearchPage.tsx:624` 加 `data-search-grid` |
| F3 index.html 色值 | **仍需修（低）** | 应修 | `index.html` 内联 `canvas = {miku:"#edfbf8",…}` 为第二份色值来源；内联 `html/body.style.background` 挂载后从未清除 |
| F4/F6 用户配置安全 | **通过**（未改写配置） | — | `set_mica` 仅清/应用云母，不写配置；`config_patch` 不触碰 `mica_enabled`/`theme_mode` |
| F4/F6 `skin="none"` 语义 | **仍需修** | 应修 | 后端 `main.rs:1231`/`set_mica` 特判 `skin=="none"`；前端 `theme.ts:96-101 resolveSkin()` 永不返回假值 → `usesDarkMode()`（`theme.ts:180-186`）与 `SettingsPage.tsx:376` 的 `!resolveSkin(updated)` 为死条件；下拉无「无皮肤」选项 |
| F8 `.gitignore` | **通过** | 建议 | `git check-ignore -v`：`docs/design/theme-miku.png`→`:109`、`docs/test-evidence/real-opgg-list.png`→`:110`；`docs/design/design.md`、`docs/assets/seraphine-memory.png` 未被忽略（无误伤） |
| F9 脚本/清理 | **部分通过** | 建议 | md5 恒真已修（`:120-124` 现比较磁盘 md5 与 manifest）；`--dir` 已实现（`:22`）、环境变量已移除；失败仍无 `process.exitCode`（`:171`）；`App.tsx` 死分支已删；`careerSeq` 守卫正确（`App.tsx:353-362`）；ThemeArt 占位 aria 合理（`ThemeArt.tsx:57-67`） |
| 范围与状态 | **通过** | — | 13 个已修改文件 + 新增文件；`git diff --cached` 为空；未跟踪图片数 **0**；未打包/未发布 |

## 二、F7 安全性实测（最高优先）

临时程序 `/tmp/themeasset_check.rs` 复刻 `main.rs:256-297` 的校验逻辑，在临时缓存目录（含一个指向目录外文件的符号链接）上执行：

| 输入 | 结果 |
|---|---|
| `ok.png`（缓存内真实文件） | ACCEPT（解析为缓存目录内路径） |
| `C:secret.png` | REJECT `invalid theme asset name` |
| `..\x.png` | REJECT `invalid theme asset name` |
| `a.PNG`（大写扩展名） | REJECT `invalid theme asset name`（白名单仅小写） |
| `a.png.exe` | REJECT `unsupported theme asset type` |
| `a.exe.png` | REJECT `theme asset not cached`（即使存在也仍在缓存内） |
| 65 字符名 | REJECT `invalid theme asset name` |
| `a b.png` / `ünicode.png` | REJECT `invalid theme asset name` |
| `\\server\share\x.png`（UNC） | REJECT `invalid theme asset name` |
| **缓存内符号链接指向目录外** | REJECT `theme asset path escapes the cache` |
| 不存在文件 / 缓存目录不存在 | REJECT `theme asset not cached` / `theme asset cache is missing`（**均不含绝对路径**） |

结论：**无法越出缓存目录**；`canonicalize()` + `starts_with()` 对符号链接与目录替换均有效；`starts_with` 按路径组件比较，`theme-assets-evil` 之类前缀不会误判；无 panic 路径。
遗留建议（不阻断）：
1. `png`（无点号）会通过扩展名判断（`rsplit('.')` 得 `"png"`），若缓存内存在名为 `png` 的无扩展名文件会被当作图片返回——建议要求 `name` 必须含 `.` 且以白名单扩展名结尾。
2. `canonicalize` 与 `read` 之间存在极小 TOCTOU（需本地写权限），可先 `read` 后复检长度，或接受现状。

## 三、F2 详细（应修）

`withBrandTokens()`（`theme.ts:190-208`）覆盖 `colorBrandBackground(+Hover/Pressed/Selected)`、`colorNeutralForegroundOnBrand`、`colorBrandForeground1/2(+Hover/Pressed)`、`colorBrandForegroundInverted`、`colorBrandStroke1/2`。

**问题 1（对比度）**：把 `colorBrandForeground1/2` 设为**主按钮前景色**（miku/gwen 为 `#FFFFFF`），而 Fluent Badge 的 tint/outline brand 变体用 `colorBrandBackground2`（miku `#8FF0E6`、gwen `#F7E3E8`、star `#FFD9EA`）作底 + `colorBrandForeground1/2` 作字（源码 `useBadgeStyles.styles.raw.js:135/163/194`）。结果：**白字压浅色底（miku ≈1.3:1）**，违反「禁白字白底」；`App.tsx`/`HomePage.tsx`/`SearchPage.tsx` 均有 `Badge appearance="tint" color="brand"`。
- 建议修法：不要用按钮前景覆盖 `colorBrandForeground1/2`，改为「on-tint 深色」（miku `#0E3B3A`、gwen `#3B2A22`、star `#2B1D4E`，或各皮肤经对比度校验的深强调色），仅保留 `colorNeutralForegroundOnBrand` / `colorBrandForegroundInverted` 作为 on-brand 文字；补测试断言 `contrast(colorBrandForeground1, colorBrandBackground2) ≥ 4.5`。
- filled brand Badge（`colorBrandBackground` + `colorNeutralForegroundOnBrand`）配对正确，不受影响。

**问题 2（覆盖不全）**：`colorCompoundBrandBackground(+Hover/Pressed)`、`colorCompoundBrandForeground1(+Hover/Pressed)`、`colorCompoundBrandStroke1` 未覆盖，而 Switch/Checkbox（`react-switch`、`react-checkbox`）、Link（`react-link`）、Tabs（`react-tabs`）都用它们 → 仍取 `brandVariants(skin.brand)` 色阶。后果：miku 链接/选中指示为浅青 `#39C5BB`（白底约 2.2:1，比改动前默认 `#009faa` 更低）；star 主按钮金色但开关/标签指示为粉色，强调色不统一。
- 建议修法：追加 `colorCompoundBrandBackground(+Hover/Pressed)` = 皮肤强调色、`colorCompoundBrandForeground1(+Hover/Pressed)` = 深强调色（链接/文本）、`colorCompoundBrandStroke1` = 强调色；hover/pressed 沿用 `mix(base, black, 0.08/0.16)`（当前派生方式合理）。

**问题 3（第二份色值来源）**：`SKINS[*].button`（`theme.ts:47/70/92`）与 `styles.css` 的 `--s-accent-deep`/`--s-accent-2`、`design.md:149/176/202/473-482` 数值一致但各自硬编码；`docs/design/tokens.json` 只有 `brandBase`，无按钮色。建议把按钮底/字纳入 `tokens.json` 并由 `theme.ts` 读取，或加测试断言三者一致。

## 四、其余项说明

- **F1**：阈值 1100px 偏保守——真实溢出阈值为「窗口宽 − 侧栏 − 56 < 756」，即展开态 1012px、折叠态 876px。当前规则在 876–1100px（折叠态）与 1012–1100px（展开态）会不必要地退化为单列；建议后续改为容器查询（对 content 容器 `@container (max-width: 760px)`）或按 `collapsed` 状态给不同阈值。规则本身不会被 makeStyles 单类覆盖，也不会误伤其它页面（仅 `SearchPage.tsx:624` 带该属性）。
- **F3**：`index.html` 内联脚本硬编码三套 canvas 色（第二份来源），且写入的 `document.documentElement.style.background` / `document.body.style.background` 为**内联样式**，优先级高于 `styles.css` 的 `html, body { background: var(--s-bg-canvas) }`，挂载后无人清除 → 运行期切换皮肤时 html/body 背景停留在首帧色（仅在 overscroll/未被 root 覆盖处可见，属轻微）。低风险收敛：① 构建期从 `docs/design/tokens.json` 生成该内联片段；② 或加测试断言 `index.html` 三个色值与 `styles.css` 一致；③ 在 `applySkin()`/`main.tsx` 挂载后清空内联 `style.background`。localStorage 不可用时 `catch` → `miku`，降级安全。
- **F4/F6**：`skin == "none"` 目前只有后端认（`main.rs:1231`、`set_mica`），前端 `resolveSkin()` 只认 miku/gwen/star 且永不返回假值，导致：① `usesDarkMode()` 与 `SettingsPage` 的 `!resolveSkin(updated)` 均为死条件；② 用户在 UI 上**无法关闭皮肤** → Mica 与深色模式（既有功能）实际不可达，只剩设置页两行说明。建议：给 `SkinId` 增加 `"none"`（或 `resolveSkin` 返回 `null` + `isSkinActive()`），下拉补「无（经典外观）」，none 时 canvas 用半透明 fallback、允许深色与 Mica；若不做，则删除后端 `none` 特判保持一致。
- **F8**：规则锚定仓库根且只匹配顶层 `*.png`，已验证不误伤 `docs/design/*.md`、`docs/assets/*.png`；若将来出现 `docs/design/子目录/*.png` 需补规则。`docs/test-evidence/` 现已整体不再出现在未跟踪列表。
- **F9**：脚本 md5/manifest 比对与 `--dir` 已到位；失败仍只 `console.error` 且退出码 0，建议 `process.exitCode = 1`。`App.tsx` 死分支已删；`careerSeq` 守卫（`App.tsx:353-362`）正确；ThemeArt 占位 aria（`ThemeArt.tsx:57-67`，`role="img"` + `aria-label="…（占位）"`，占位内容 `aria-hidden`）合理。
- **未完成项副作用确认**：miku 立绘缺失 → `loadThemeArt` 返回 `undefined` → 占位（无报错）；`ART_FILES` 无 `emblem` → 段位徽章占位；图标仍 Fluent；深色皮肤未实现（但见 F4/F6：深色模式整体不可达需决策）。

## 五、本轮已确认修复

B-1（搜索页横向溢出）、E-1（`theme_asset` 路径约束，含符号链接越界）、E-2（Mica：皮肤激活时启动跳过 `apply_mica`、`set_mica` 改 `clear_mica`，设置页新增说明，未改写用户配置）、E-3（标题栏已消费 `--s-bg-titlebar`/`--s-text-on-titlebar`）、E-5（`.gitignore` 覆盖两处 PNG，未跟踪图片数 0），以及建议项中的脚本 md5 恒真、`--dir`、App 死分支、`careerSeq` 守卫、ThemeArt 占位 aria。

## 六、仍需修（本轮）

1. **应修**：F2 Badge tint/outline brand 白字压浅底 + `colorCompoundBrand*` 未覆盖（Switch/Checkbox/Link/Tabs 强调色与对比度）。
2. **应修**：F4/F6 `skin="none"` 前后端语义不一致 + 前端无「关闭皮肤」入口 → Mica/深色不可达。
3. **应修（低）**：F3 `index.html` 第二份色值来源 + 内联背景未清除。
4. **建议**：脚本失败退出码、1100px 阈值/容器查询、`SKINS.button` 与 tokens/styles 三处色值收敛、`theme_asset` 要求带点号扩展名。

## 七、实际复核命令与结果

| 命令 | 结果 |
|---|---|
| `git status --short` / `git diff --stat` / `git diff --cached --stat` | 13 改（+929/−439）+ 新增；**无暂存** |
| `git status --porcelain -uall \| grep -icE "\.(png\|jpg\|jpeg\|webp\|gif\|svg)$"` | **0**（无未跟踪图片） |
| `git check-ignore -v docs/design/theme-miku.png docs/design/design.md docs/test-evidence/real-opgg-list.png docs/assets/seraphine-memory.png` | 前两者命中 `.gitignore:109`/`:110`；后两者未被忽略（无误伤） |
| 临时程序 `/tmp/themeasset_check.rs`（12 组输入 + 符号链接 + 缺目录） | 全部越界/非法输入 REJECT；符号链接 → `theme asset path escapes the cache`；错误信息无绝对路径 |
| `grep -rn "colorBrandForeground1\|colorBrandBackground2" node_modules/@fluentui/react-badge/lib/components/Badge/*.js` | 确认 tint/outline brand 的底/字配对 |
| `grep -rho "colorCompoundBrand*" node_modules/@fluentui/{react-switch,react-checkbox,react-link,react-tabs}/lib` | Switch/Checkbox/Link/Tabs 均使用未被覆盖的 compound brand token |
| `cargo test -p seraphine-core --lib career::`（`rust/`） | 18 passed |
| `cargo test`（`rust/app/src-tauri`） | 10 passed |
| `npx tsc --noEmit`（`rust/app`） | exit 0 |
| `npm test`（`rust/app`） | 17 passed（Leader 报 24 passed：本轮仅核 `theme.test.ts` 7 例内容，未重跑全套） |

---

# 第二轮修正复审（G1–G4，2026-12-09）

复审方式：只读（`git diff`、读源码、node 脚本实测 Fluent 主题 token 值与对比度、Fluent 组件 raw 样式配对扫描、`/tmp` 变异测试、`cargo check`、`npm test`）。**未修改任何源码、未暂存、未提交。**

## 一、逐项结论

| 项 | 结论 | 严重级别 | 关键证据 |
|---|---|---|---|
| G1 品牌 token 完整性与误伤 | **通过** | 建议 | 见 §二：应用实际使用的 25 个 Fluent 组件中无「`colorBrandForeground1/2` 压 `colorBrandBackground`」配对；onTint/bg2(+Hover/Pressed) 与按钮/链接对比度实测全部 ≥5.6:1 |
| G2 窗口背景色 | **通过** | 建议 | Tauri 2.12.7 `app.rs:2688-2698`：配置窗口先创建、用户 `setup` 后执行 → `main.rs:1018-1020` 的 `apply_skin_window_color` 作用于已存在窗口；`set_background_color(Option<Color>)`/`builder.background_color(Color)` 编译通过（`cargo check`）；`None`=透明，保留 Mica 路径；失败 `let _ =` 吞掉；不写配置 |
| G3 首帧色值与校验脚本 | **通过** | 建议 | `clearFirstPaintBackground()` 在挂载 effect（`App.tsx:320-322`、`OpggWindow.tsx:46-48`）清除内联背景，CSS 变量同帧生效，无新闪色；`check-theme-colors.mjs` 经变异测试可检出 html/css/tokens 三处任一不一致并 `exit 1`；`package.json:10` = `node scripts/check-theme-colors.mjs && vitest run`（fail-fast） |
| G4 ThemeArt aria | **通过** | 建议 | `ThemeArt.tsx:54-70`：容器 `role="img"` + `aria-label`（有图=label，占位=`label（占位）`/`占位图`），占位内容 `aria-hidden`；`emptyArt.tsx` 三个 SVG 均 `aria-hidden="true"` |
| 一致性（记录） | 现状不一致，等裁决 | 记录 | 后端 `skin=="none"` 特判（`main.rs:137/1231`、`set_mica`）vs 前端 `theme.ts:110-115 resolveSkin()` 只认 miku/gwen/star（回退 miku）；成员已记入 `prototype-notes.md §8.2` |
| 范围与状态 | **通过** | — | 14 改（+1019/−441）+ 新增；`git diff --cached` 空；未跟踪图片 0；未打包/未发布 |

## 二、G1 详细（最高优先）

### 1) 应用实际使用的组件（25 个）
`Badge Button Caption1 Dialog* Divider Dropdown Field FluentProvider Input MessageBar(+Body) Option Spinner Subtitle1 Switch Tab TabList Text Textarea Title3`。逐组件扫描 `*/lib/components/**/*.raw.js` 的品牌 token 配对：

- **Button**：文字只用 `colorNeutralForegroundOnBrand`（73 处），**不存在** `colorBrandForeground1/2` → 无「深字压深底」风险。
- **Badge**：filled brand = `colorBrandBackground` + `colorNeutralForegroundOnBrand`（安全）；tint = `colorBrandBackground2` + `colorBrandForeground1`；outline = `colorBrandStroke2` + `colorBrandForeground2`（均为 onTint 深字配浅底，安全）。
- **Tabs**：`:enabled:hover`/`:enabled:active` = `colorBrandBackgroundHover/Pressed` + `colorNeutralForegroundOnBrand`（安全）；subtle 选中 = `colorBrandBackground2(+Hover/Pressed)` + `colorBrandForeground2(+Hover/Pressed)`（onTint，安全）；指示线 = `colorCompoundBrandStroke*`（accentDeep）。
- **Divider**：`colorBrandForeground1` 作线条色（画布上，安全）；**Switch/Input/Textarea**：`colorCompoundBrand*`（accentDeep）；**Spinner**：`colorBrandStroke1`(accentDeep) + `colorBrandStroke2Contrast`（浅色轨道）；**Dropdown/Combobox/Option**：无品牌 token。
- 未使用组件中唯一「fg1 与 brand 底同规则」的是 `react-teaching-popover` 的 `brandNext`（`color: colorBrandForeground1` on `background: colorNeutralForegroundOnBrand`）——底为按钮前景（miku/gwen 白），深字配白底，可读，非深压深；`react-tags`/`react-rating`/`react-alert`/`react-toast` 未发现深压深配对。

### 2) 实测对比度（node 复刻 `createLightTheme(brandVariants(brand))` + `withBrandTokens`）

| 皮肤 | 按钮底/字 | hover / pressed | tint `bg2` + onTint | `bg2Hover` / `bg2Pressed` + onTint | `accentDeep`（链接/开关）on 白 |
|---|---|---|---|---|---|
| miku | `#14746C`/`#FFFFFF` **5.61** | 6.35 / 7.28 | **9.25** | 11.40 / 9.84 | **5.61**（hover 6.35） |
| gwen | `#8E3F5B`/`#FFFFFF` **6.97** | 7.78 / 8.76 | **11.11** | 12.07 / 9.31 | **6.97**（hover 7.78） |
| star | `#FFD166`/`#2A1030` **11.98** | 10.07 / 8.40 | **11.79** | 13.57 / 10.74 | **6.20**（hover 6.99） |

结论：全部 ≥4.5:1；hover/pressed 用 `mix(deep|button, black, 0.08/0.16)` 派生后**对比度只升不降**（star 按钮 pressed 8.40 仍远高于阈值）。

### 3) 仍未覆盖的品牌派生 token
`colorBrandBackground2Hover/Pressed`（Tabs 在用，实测浅色、onTint 对比度 ≥9.3）、`colorBrandStroke2Contrast`（Spinner 轨道）、`colorBrandStroke2Hover/Pressed`（仅 swatch-picker）、`colorBrandBackgroundStatic`（仅 avatar）、`colorBrandForegroundOnLight*`/`colorBrandBackgroundInverted*`/`colorBrandForegroundInvertedHover/Pressed`（仅 tokens，无组件消费）。**均不构成当前应用的低对比风险**。

### 4) 建议（非阻断）
- 增加一条「品牌 token 不变量」测试：断言 `contrast(onTint, colorBrandBackground2/2Hover/2Pressed) ≥ 4.5`、`contrast(button.foreground, colorBrandBackground/Hover/Pressed) ≥ 4.5`、`contrast(accentDeep, #FFFFFF) ≥ 4.5`（当前 5 组对比度断言已在 `theme.test.ts`，可再补 hover/pressed 与 bg2Hover/Pressed）。
- `SKINS[*].button/onTint/accentDeep` 与 `styles.css`（`--s-accent-deep`/`--s-accent-2`）、`tokens.json` 仍是三处硬编码，建议把按钮/前景色纳入 `tokens.json` 并由 `theme.ts` 读取，或扩展 `check-theme-colors.mjs` 一并校验，避免漂移。

## 三、G2 / G3 / G4 说明

- **G2**：Tauri 2.12.7 的 `setup()` 先创建 `config.app.windows`（`app.rs:2691`）再调用用户 setup（`:2697`），因此 `main.rs:1018-1020` 能在窗口存在后 `set_background_color`；`config_patch`（`main.rs:278`）与 OP.GG 新建窗口（`main.rs:164-176`，`builder.background_color(color)`）均覆盖；`skin=="none"` → `None` → 透明，与 `set_mica`/Mica 路径一致；不写 `mica_enabled`/`theme_mode`。
  - 建议（非阻断）：窗口创建到 setup 设色之间仍可能有极短白帧，建议真机录屏确认首帧；若仍有，改为在 `tauri.conf.json` 的 main 窗口上直接配 `backgroundColor`（或更早的 `on_window_event` 时机）。
- **G3**：`clearFirstPaintBackground()` 在挂载后清除内联 `html/body` 背景，此时 `dataset.skin` 已由 `index.html` 设好、`styles.css` 的 `html, body { background: var(--s-bg-canvas) }` 立即接管 → 无「已清除但变量未生效」的中间态；localStorage 不可用时内联脚本回落 miku，安全。
  - `check-theme-colors.mjs` 变异测试（`/tmp` 副本，分别改 html / css / tokens 的 star 或 gwen 色）：三次均输出 `mismatch …` 且 `exit 1`，未改动时 `exit 0` → **能真正检出三处漂移**，非空壳。
  - 建议（非阻断）：脚本为正则解析，若 canvas 改成 `var()`/`rgba` 会判为 “missing colour”（fail-safe，可接受）；目前只校验 canvas，可扩展到按钮/onTint/accentDeep。
- **G4**：通过。建议：容器已有 `role="img"` 时内部 `<img alt>` 冗余（子节点为 presentational），可置 `alt=""` 避免个别读屏重复播报。

## 四、本轮已确认修复

F2（Badge/Link/Switch/Tab 品牌 token 误伤与覆盖不全）、F3（首帧双来源漂移风险 → 新增 `check-theme-colors.mjs` 并接入 `npm test`，且 `clearFirstPaintBackground()` 清除内联背景）、F4/F6 的「未改写用户配置」部分；`theme.test.ts` 扩到 12 例（含 5 组对比度断言）。

## 五、仍需修 / 待裁决

1. **记录（等用户裁决）**：`skin=="none"` 后端支持、前端 `resolveSkin()` 不认（回退 miku）→ 现状会导致「后端按无皮肤恢复 Mica/透明、前端仍画 miku 皮肤」的不一致；若最终不做「无皮肤」，需删除后端 `main.rs:137/1231` 与 `set_mica` 的特判保持一致。成员已记入 `prototype-notes.md §8.2`。
2. **建议**：`SKINS.button/onTint/accentDeep` 与 `styles.css`/`tokens.json` 三处色值收敛；`check-theme-colors.mjs` 扩展校验范围；真机确认首帧是否仍有白帧（G2）。

## 六、实际复核命令与结果

| 命令 | 结果 |
|---|---|
| `git status --short` / `git diff --stat` / `git diff --cached --stat` | 14 改（+1019/−441）+ 新增；**无暂存** |
| `git status --porcelain -uall \| grep -icE "\.(png\|jpg\|jpeg\|webp\|gif\|svg)$"` | **0** |
| `node scripts/check-theme-colors.mjs`（仓库） | `theme canvas colours are consistent…`，exit 0 |
| `/tmp` 变异测试（改 html / css / tokens 各一次） | 三次均 `mismatch …` + `exit 1`；还原后 `exit 0` |
| `npm test`（`rust/app`） | **29 passed**（4 files） |
| `cargo check`（`rust/app/src-tauri`） | Finished，无错误（`set_background_color(Option<Color>)`、`builder.background_color` 签名有效） |
| node 脚本计算三皮肤 token 与对比度 | 按钮 5.61/6.97/11.98；tint+onTint 9.25/11.11/11.79；bg2Hover/Pressed ≥9.3；accentDeep on 白 5.61/6.97/6.20 |
| Fluent raw 样式配对扫描（Button/Badge/Tabs/Divider/Switch/Input/Spinner/Dropdown + teaching-popover/tags/rating/alert/toast） | 无「`colorBrandForeground1/2` 压 `colorBrandBackground`」配对 |
| Tauri 2.12.7 源码 `app.rs:2688-2698` | 配置窗口先创建、用户 setup 后执行 |

---

# 侧边栏深度定制评审（2026-12-09）

复审方式：只读（`git diff`、读源码、临时 `/tmp` 校验程序复刻路径校验、Fluent/CSS 规则核对、`npm test`、`cargo test`）。**未修改任何源码、未暂存、未提交。**

## 一、逐项结论

| 项 | 结论 | 严重级别 | 关键证据 |
|---|---|---|---|
| 1 新增 Rust 素材命令安全性 | **通过** | 建议 | 见 §二实测：17 组绕过尝试全部拒绝；符号链接越界被 `canonicalize+starts_with` 拦截；错误不含绝对路径；无 panic；10MB 上限 |
| 2 清单解析健壮性 | **通过（1 处优先级不一致）** | 建议 | 畸形/缺字段/指向缺失文件均被 `file_exists_rel` 过滤；`items` 与对象字段双形状支持；别名表完整；**但对象 `nav.<id>.rest` 用 `or_insert`，不会覆盖 `items` 里的 `rest`**（`main.rs:706`），与注释「object fields overwrite it」不符 |
| 3 性能与资源 | **通过（有优化空间）** | 建议 | `styles.css:260-272` `filter: blur(26px) saturate(1.3)` + `scale(1.55)`；无 `decoding="async"`；data URL 缓存无字节上限 |
| 4 动效正确性 | **通过** | 建议 | 仅 `transform`/`opacity`（`styles.css:398-406/524-538`）；`prefers-reduced-motion` 两段规则全部静止（`:540-566`）；`ResizeObserver`+`resize`+`layoutKey` 重新测量（`SidebarFollower.tsx:92-116`）；`pointer-events:none`（`:202/403`）不遮挡点击 |
| 5 铁律 | **通过** | — | 导航 40px（`App.tsx:159`）、圆钮 40（`:256-260`）、无 sticky、Tab 滚动归零（`:340`）、背景上文字对比度由 `check-sidebar-contrast.mjs` 守卫并已接入 `npm test` |
| 6 占位回退 | **通过** | 建议 | `chibiFigure.tsx` 为完整角色（发/脸/身/手/道具），`aria-hidden="true"`（`:230`）；`SidebarChibi` 有图用 `<img alt="">`，无图用 `ChibiFigure` |
| 7 耦合与回归 | **通过** | 建议 | 仅侧边栏渲染层改动；`career_overview`/config/repair_client/选择器/分页未触及；两个命令已注册（`main.rs:1503-1504`） |
| 8 测试覆盖 | **通过（1 处未覆盖）** | 建议 | `sidebarArt.test.ts` 6 例 + `sidebar_tests` 10 例覆盖 curated 优先/缺文件跳过/别名/候选清单排序；**未覆盖「items 的 rest 与对象 nav.<id>.rest 同时存在」的优先级** |

## 二、1) 安全性实测（最高优先）

临时程序 `/tmp/sidebarcheck.rs` 复刻 `is_safe_relative_path`（`main.rs:414-431`）+ `sidebar_asset`（`main.rs:785-812`）的 canonicalize/starts_with 逻辑，在临时缓存（含指向目录外的符号链接）上执行：

| 输入 | 结果 |
|---|---|
| `candidates/miku/home/ok.png` | ACCEPT（解析到缓存目录内） |
| `C:secret.png` / `..\x.png` / `C:/Windows/win.png` / `/etc/passwd.png` / `\server\share\x.png` | REJECT `invalid sidebar asset path` |
| `candidates/miku/home/../../../x.png`、`ok.png/../x.png` | REJECT（`..` 段被拒） |
| `OK.PNG`（大写扩展名） | REJECT（扩展名白名单仅小写） |
| `a.png.exe` | REJECT；`a.exe.png` → `sidebar asset not cached`（存在也仍在缓存内） |
| 7 段路径 `a/b/c/d/e/f/g.png` | REJECT（>6 段） |
| 空格 / Unicode / `..%2f` | REJECT |
| **缓存内符号链接指向目录外** | REJECT `sidebar asset path escapes the cache` |
| 缺文件 / 缺缓存根 | REJECT `not cached` / `cache is missing`（**均不含绝对路径**） |

结论：**无法越出缓存根**；`sidebar_assets` 的 skin 参数限定 `[a-z0-9-]`、≤32（`main.rs:769-776`），无法构造 `..`/`:`；无 panic 路径；大小上限 10MB。
建议（非阻断）：① `canonicalize`→`metadata`→`read` 存在极小 TOCTOU（需本地写权限），可先读后复检长度；② 侧边栏图建议单独设更小上限（如 2MB）；③ 索引里的路径来自 `read_dir`（仅按扩展名过滤，`main.rs:448-467`），若目录/文件名含空格或 Unicode，会进入索引但读取时被拒——建议在 `list_sidebar_images`/`scan_sidebar_candidates` 里就用 `is_safe_relative_path` 过滤，避免无效 IPC 与控制台报错。

## 三、其余重点说明

- **2 清单解析**：`read_json` 失败/畸形 → `None` 安全跳过；`resolve_curated_path`（`main.rs:492-506`）四种前缀尝试均经 `file_exists_rel` 校验，`\\`→`/` 归一后仍受段白名单约束；`items` 与对象字段、`follower.poses`、`sidebar.bg`、别名（`gamefunctions`/`game-info`/`op_gg`/`tools`）均覆盖；候选 `manifest.json` 必须为数组且 `file` 以 `<skin>/` 开头，重复项去重、缺失文件跳过。**唯一不一致**：对象 `nav.<id>.rest` 用 `or_insert`（`main.rs:706`），当 `items` 已提供同 id 的 `rest` 时对象值不会覆盖（follower/bg 用 `insert` 会覆盖）——与注释及测试名「object fields win」不符，建议改 `insert` 并补一条断言该冲突场景的测试。
  - 另建议给 manifest 读取加大小上限（当前 `read_to_string` 无上限，超大 manifest 会整体读入内存）。
- **3 性能**：背景层 `blur(26px) saturate(1.3)` + `scale(1.55)`（`styles.css:260-272`）在 WebView2 上首次绘制与每次切换导航（新图 decode + 模糊光栅）会有一次性开销；两层交叉淡入期间同时存在两个模糊层。建议：① 素材阶段预生成低分辨率模糊图（96px 宽）或改用更小 blur；② 给背景 `<img>` 加 `decoding="async"`；③ `assetCache` 增加字节预算（当前仅条目数上限，侧边栏最多约 25 张/皮肤，data URL 会常驻 `loaded` Map，切皮肤后三套叠加）。
  - `SidebarFollower` 的 `ResizeObserver`/`resize` 监听在卸载时正确释放（`SidebarFollower.tsx:110-116`）；`loadSidebarArt` 有 `disposed` 守卫（`App.tsx:373-381`）；无卸载后 setState。
- **4 动效**：跟随者仅 `transform`（`translate3d`）+ 图层 `opacity`；`will-change: transform`；`reactNonce` 奇偶切换 `followerGlowA/B`、`followerPopA/B` 以重启动画而不重挂载；`prefers-reduced-motion` 下 `animation/transition: none !important` 且全局 `*` 归零 → 全部静止。位置测量跳过 Fluent 的 `reserved-space` 副本（`SidebarFollower.tsx:96-104`），折叠/展开由 `layoutKey` 触发重测，素材晚到只影响图层不影响坐标。
  - 展开态跟随者 48px 居中于 32px 槽位（`right:8px`），左缘约在行宽 −48px，行 `padding-right:44px`（`styles.css:378-380`），与 4 字标签无实际重叠；折叠态 42px 居中、无文字可遮挡。
- **5 铁律**：见表格；`check-sidebar-contrast.mjs` 解析 `styles.css` 各皮肤块并断言选中行对比度（miku/gwen ≥4.5、star ≥6），已串入 `npm test`（`package.json:10`）。
- **6 占位**：`chibiFigure.tsx`（269 行）按 navId 分配发型/姿势/道具/配色变体，`silhouette` 模式统一 `currentColor`；`SidebarBackground` 整体 `aria-hidden="true"`，装饰 SVG `aria-hidden`；`SidebarChibi`/`SidebarFollower` 图片 `alt=""`、跟随者 `aria-hidden` → 读屏不重复播报。
- **7 耦合**：`sidebar_assets`/`sidebar_asset` 仅读 `theme-assets/`；不触碰 config 读写、首页数据流、OP.GG 窗口、选择器、SGP 分页与 `repair_client`。
- **8 测试**：`npm test` 35 passed（含两个校验脚本）、`cargo test --bin seraphine-app` 20 passed、`cargo test -p seraphine-core --lib` 46 passed。缺口：items-rest vs object-rest 优先级；`is_safe_relative_path` 的 6 段/64 字符/大写扩展名边界仅由 `relative_paths_are_validated` 间接覆盖（建议补参数化用例）；`SidebarFollower` 测量逻辑无单测（需 DOM 环境）。

## 四、已确认无问题的检查项

- 路径校验（17 组绕过尝试 + 符号链接 + 缺根）全部拒绝、错误不泄露绝对路径、无 panic；
- 两个命令均已注册（`main.rs:1503-1504`），`sidebar_assets` skin 参数受限；
- 清单双形状、别名、缺失文件、重复项、畸形 JSON 均安全；
- 动效仅 transform/opacity、reduced-motion 全静止、监听与观察器正确释放；
- 背景/跟随者 `pointer-events:none`、`aria-hidden`，不遮挡点击与读屏；
- 导航 40px / 圆钮 40px / 无 sticky / Tab 滚动归零 / 368 无横向溢出（绝对层在 `overflow:hidden` 的 `sidebarShell` 内）；
- `sidebarShell`（relative, overflow hidden）+ `sidebarInner`（relative, z-index 1）层级正确，背景 z-index 0 在下、跟随者 z-index 2 在上；
- 占位为完整角色而非色块/线性图标；`showArt=false` 时全部走占位；
- 首页数据流、config、OP.GG、选择器、分页、`repair_client` 未受影响。

## 五、建议（非阻断）

1. `main.rs:706` 对象 `rest` 改 `insert`（与注释/测试名一致），并补冲突场景测试。
2. `list_sidebar_images`/`scan_sidebar_candidates` 用 `is_safe_relative_path` 过滤，避免索引出现不可读路径。
3. manifest 读取加大小上限（如 1MB）。
4. 背景模糊图预生成或降 blur + `decoding="async"`；`assetCache` 加字节预算；`showArt=false` 时跳过 `loadSidebarArt`（当前仍会加载，`App.tsx:373-381`）。
5. 折叠态导航不再渲染 Fluent 图标（`App.tsx:659` `icon={collapsed ? undefined : item.icon}`），仅显示 Q 版角色——请确认是否为预期设计（与「图标仍为 Fluent」的未完成项口径需对齐）。
6. `sidebarArt.ts` 的 `loaded` 缓存无失效入口；素材更新后需重启，建议在 `config://changed` 或手动刷新时清缓存。

## 六、实际复核命令与结果

| 命令 | 结果 |
|---|---|
| `git status --short` / `git diff --stat` / `git diff --cached --stat` | 14 改（+2458/−604）+ 新增 6 个侧边栏文件；**无暂存**；未跟踪图片 0 |
| 临时程序 `/tmp/sidebarcheck.rs`（17 组输入 + 符号链接 + 缺根） | 全部越界/非法输入 REJECT；符号链接 → `path escapes the cache`；错误无绝对路径 |
| `npm test`（`rust/app`） | 两个校验脚本通过 + vitest **35 passed**（5 files） |
| `cargo test --bin seraphine-app` | **20 passed**（含 10 个 `sidebar_tests`） |
| `cargo test -p seraphine-core --lib` | 46 passed / 1 ignored |
| CSS/组件规则核对 | `blur(26px)+scale(1.55)`、仅 transform/opacity、reduced-motion 全覆盖、`pointer-events:none`、40px 触控、无 sticky |

---

# 动画开关与首页大图评审（A1/A2/A4，2026-12-09）

复审方式：只读（`git diff`、读源码、`npm test`、`npx tsc --noEmit`）。**未修改任何源码、未暂存、未提交。**

## 一、逐项结论

| 项 | 结论 | 严重级别 | 关键证据 |
|---|---|---|---|
| 1 动画开关语义 | **通过** | 建议 | `motion.ts:26-48` 严格「system+系统reduce→reduce；always→full」；`main.tsx:12` 首帧前发布；`App.tsx:379-383` 订阅系统变化并随 config 重算；`styles.css:612-646` 双通道（`data-motion` + `:root:not([data-motion])` 媒体兜底）；只读 `matchMedia`，不写系统设置 |
| 2 ThemeArt 契约 | **通过** | — | `ThemeArt.tsx:47-58`：`!enabled \|\| managed \|\| url` 时**不调用** `loadThemeArt`；`App.tsx:391-405` 侧栏素材受 `artEnabled`（config 到达且 showArt）门控；`HomePage.tsx:66-84 useHomeArt` 在 `!enabled \|\| curatedUrl \|\| pending` 时不读 |
| 3 首页大图与氛围层 | **通过（3 处建议）** | 建议 | `.homeAmbient` 绝对定位 + `.homeConnectCard{position:relative;overflow:hidden}`（`styles.css:552-586`）→ 零布局占用；`.homeHeroSlot` 132px + `max-width:100%` + `aspect-ratio`（`:590-601`）；`aria-hidden` + `decoding="async"`；遮罩 `--s-home-scrim` |
| 4 素材优先级降级 | **通过** | 建议 | `SidebarAssetIndex` 确无 `hero`/`idle`（`main.rs:340-360`），前端链路「curated 首页行 → 缓存 hero → 占位」安全；`idle` 已在 Rust 解析但未暴露 |
| 5 配置与持久化 | **通过** | — | `config.rs:248-256` `animation_mode` + `default_animation_mode()="system"`（serde default，旧配置回退、不改写）；`config.ts:66-68` `animationMode`（camelCase 对应）；`SettingsPage.tsx:582-601` 写 `personalization.animationMode`（draft→保存） |
| 6 铁律与回归 | **通过** | 建议 | 40px 触控/导航、无 sticky、Tab 滚动归零（`App.tsx:340`）、关闭立绘零加载已由 `artEnabled` 保障；`assetCache` 32MiB + LRU（命中重插、字节记账正确）；OP.GG 窗未随 config 更新 `data-motion` |
| 7 测试覆盖 | **通过** | 建议 | `motion.test.ts` 9 例覆盖模式解析（含 `ALWAYS`/数字/空值）、`resolveMotion` 四组合、`data-motion` 两值、无 document、`matchMedia` 查询与不可用降级、订阅/退订；缺 legacy `addListener` 分支与 App 集成 |

## 二、1) 动画开关语义（最高优先）

- **判定链**：`resolveAnimationMode(raw)` 仅接受字面量 `"always"`（`"ALWAYS"`/`1`/`null`/`undefined` 均回退 `system`）→ `resolveMotion(mode, systemReduced)`：`always` 恒 `full`；`system` 时 `reduce = systemReduced` —— 与要求的「系统 reduce **且** 用户未选 always → reduce」完全一致，测试逐组合断言。
- **默认行为与改动前一致**：未改动的 `system` 模式在系统 reduce 时得到 `data-motion="reduce"`，`styles.css:612-626` 的两条规则（侧栏类 + 全局 `*`）与原 `@media (prefers-reduced-motion: reduce)` 中的两条一一对应；`data-motion` 存在时媒体兜底（`:root:not([data-motion])`）不生效，因此选「始终开启」可以覆盖系统偏好而**不修改系统设置**（`motion.ts` 只 `matchMedia` 读取）。
- **监听与退订**：`subscribeSystemReduced` 返回退订函数，`App.tsx:379` 直接作为 effect cleanup；优先 `addEventListener`，回退 legacy `addListener`；测试验证退订后不再回调。
- **首帧**：由 `main.tsx:12` 在 render 前发布（system + 系统值），`App.tsx:380-383` 在 config 到达后重算。
  - 建议（非阻断）：若用户选「始终开启」且系统为 reduce，会出现「先 reduce 后 full」——因 reduce 只是关闭过渡/动画，表现为动效稍晚开始，无颜色闪烁；若要彻底消除，可把 `animationMode` 与 skin 一样缓存到 localStorage 供 `main.tsx` 首帧读取。
  - 建议（非阻断）：**OP.GG 独立窗未接入**（`OpggWindow.tsx` 无 `applyMotion`/`motionForConfig`），config 变更或系统偏好变化后该窗仍停留在 `main.tsx` 的初始值，直到重载；影响面小（该窗无侧边栏/首页动效），但与「多窗口同步」口径不一致。

## 三、2) ThemeArt 契约与零读取

- `ThemeArt` 新增 `url` / `managed`：effect 在 `!enabled || managed || url` 时只 `setLoaded(undefined)` 并 return，**不触发 `loadThemeArt`**（`ThemeArt.tsx:47-52`）；首页调用为 `managed` + `url={artUrl}`（`HomePage.tsx:256-267`），因此**不会**出现「curated 存在仍多读一次 hero」。
- 关闭立绘：`App.tsx:391 artEnabled = config !== null && showArt`；未加载 config 时为 false → 侧栏 `loadSidebarArt` 不执行（`:393-397`）；`useHomeArt` 的 `enabled=false` → 不读 hero；`ThemeArt` 亦不读 → **零文件读取、零 data URL**。
- 开启时：`homeArtPending = config === null || (artEnabled && sidebarArt === null)`（`App.tsx:826-829`）→ 索引未就绪前不读 hero，避免「先闪 hero 再换 curated」；索引就绪后若 curated 首页行存在则直接用，否则读一次 hero。
- 旧调用点：侧栏 `SidebarChibi`/`SidebarFollower`/`SidebarBackground` 走 `sidebarArt`（不经 ThemeArt）；首页唯一 `ThemeArt` 调用已迁移为 `managed`。无遗留未迁移调用（`grep ThemeArt` 仅 HomePage 一处）。

## 四、3) 首页大图与氛围层

- **零布局占用**：`.homeAmbient{position:absolute;inset:0;z-index:0;overflow:hidden;pointer-events:none}`，父级 `.homeConnectCard{position:relative;overflow:hidden}`，内容行 `.homeConnectRow{position:relative;z-index:1}` → 氛围层不撑高卡片、不拦截点击、不越出卡片。
- **遮罩与对比度**：`--s-home-scrim` 为白→浅白渐变（各皮肤 0.9→0.62），叠在 36% 不透明度的模糊图上；按最坏情况（深色原画）估算合成底色约 `#e2e2e2`，与 `--s-text-secondary`（miku `#2e5b57` / gwen `#5a4336` / star `#4a3a72`）对比度远高于 4.5:1。**建议**：把首页遮罩纳入 `check-sidebar-contrast.mjs`（当前仅守卫侧边栏选中行），避免后续调色漂移。
- **132×132 与窄行宽**：`.homeHeroSlot{width:132px;max-width:100%;min-width:0;aspect-ratio:1/1;flex:0 1 auto}` → 可收缩且保持正方形，不溢出。
  - 建议（非阻断）：`connectRow` 带 `flexWrap: wrap`，而 flex 换行按 hypothetical 主尺寸判定——窄行宽下 132px 槽位可能**换到第二行**（高度 +132px）而不是缩小；建议对该行去掉 wrap，或给槽位 `flex: 0 1 132px; min-width: 72px` 让它先收缩。
- **纵向空间**：连接卡由 72px 立绘改为 132px，卡片高度约 **+60px**。判断：作为首页主视觉可接受；若「不新增纵向空间」是硬约束，建议取 **96–104px**（+24~32px），把视觉重量交给氛围层。
- **开销**：`.homeAmbientArt` 同样 `blur(26px) saturate(1.3)+scale(1.55)`，且卡片宽度远大于侧栏（内容区宽度），模糊层面积更大；已加 `decoding="async"`（好），建议同样给侧栏背景 `<img>` 加 `decoding`，并考虑预生成低分辨率模糊图。

## 五、4) 素材优先级与 5) 配置

- 索引确无 `hero`/`idle` 字段（`SidebarAssetIndex`：`skin/source/sidebar_background/backgrounds/nav/shared`）；Rust 侧 `idle` 已在 `sidebar_asset_index` 解析但未写入索引（`main.rs:625-760`）。前端降级链「curated 首页行（`nav.home.follower ?? rest`）→ 缓存 hero → 占位」不会读错文件（两条路径都经 `sidebar_asset`/`theme_asset` 校验），也不会卡住（`pending` 只在 config/索引未就绪时为真，就绪后必然落到 hero 或占位）。
- 在 Rust 索引补 `hero` / `idle` 的改动面**小**：`SidebarAssetIndex` 加两个 `Option<String>`（`hero` 可复用 `resolve_curated_path` 解析 `home.hero`/`sidebar.hero`；`idle` 直接暴露已解析变量），前端 `SidebarAssetIndex`/`SidebarSlots` 类型与 `App.tsx` 取值各加一处；IPC payload 变化无迁移风险。风险：需同步更新 `sidebarArt.test.ts`/Rust 单测的索引构造，且要确认 manifest 字段命名（建议 `sidebar.hero` 与 `follower.idle`）。属可选增强，非缺陷。
- 配置映射：`animation_mode`（Rust，serde camelCase → `animationMode`）与 `config.ts:66` 一致；默认 `"system"`，`#[serde(default)]` 保证旧配置回退且不改写已存值；设置页写入 `personalization.animationMode`（`SettingsPage.tsx:592`），随「保存设置」落盘，与其它设置一致；文案明确「不会修改系统设置」。

## 六、6) 铁律与回归 / 7) 测试

- 导航/触控 40px、无 sticky、Tab 滚动归零、368 侧栏不溢出均未受影响；关闭立绘零加载由 `artEnabled` + `managed` 双重保证；`assetCache` 新增 `maxBytes`（默认 32MiB）与 LRU（命中重插、字节记账在 `remember`/淘汰中对称），`reset()` 不清 `cache` 故 `bytes` 仍一致。
  - 建议（非阻断）：`assetCache`（图标）、`themeArtLoader`、`sidebarArt` 各自实例化一份缓存（各 32MiB 上限），合计上限约 96MiB；可为美术类缓存单独设更小 `maxBytes`，或共用一份。
- 测试：`motion.test.ts` 9 例真实覆盖关键分支（模式解析、`resolveMotion` 四组合、`data-motion` 两值、无 document、查询与不可用降级、订阅与退订）；缺 legacy `addListener` 分支与 App/OpggWindow 集成断言。

## 七、已确认无问题

- 动画判定语义、只读系统设置、订阅退订无泄漏、默认行为与改动前等价、媒体兜底不与 `data-motion` 冲突；
- 关闭立绘时零文件读取/零 data URL；开启时不重复读、不闪 hero；旧调用点已迁移；
- 氛围层零布局占用、不拦截点击、`aria-hidden`；132px 槽位可收缩不溢出；遮罩对比度估算 ≥4.5:1；
- 素材降级链安全（不会读错文件、不会卡住）；`animationMode` 映射/默认值/持久化正确，不改写既有配置；
- 40px 触控、无 sticky、Tab 滚动归零、32MiB+LRU 缓存成立；首页数据流、选择器、分页、`repair_client`、OP.GG 窗口功能未受影响；
- 范围：仅 `motion.ts`/`motion.test.ts` 新增 + `config.ts`/`main.tsx`/`App.tsx`/`SettingsPage.tsx`/`HomePage.tsx`/`ThemeArt.tsx`/`styles.css`/`assetCache.ts` 修改；无图片入库、无暂存、无提交。

## 八、实际复核命令与结果

| 命令 | 结果 |
|---|---|
| `git status --short` / `git diff --stat` / `git diff --cached --stat` | 17 改（+2821/−611）+ 新增 `motion.ts`/`motion.test.ts` 等；**无暂存**；未跟踪图片 0 |
| `npm test`（`rust/app`） | 两个校验脚本通过 + vitest **46 passed**（6 files） |
| `npx tsc --noEmit` | exit 0 |
| 源码核对 | `motion.ts` 判定链、`main.tsx` 首帧、`App.tsx:379-383/391-405/818-829`、`ThemeArt.tsx:47-58`、`HomePage.tsx:66-84/225-267`、`styles.css:552-646`、`config.rs:248-256`、`SettingsPage.tsx:582-601`、`assetCache.ts` LRU/字节记账 |

---

# 窗口创建改造与首页素材优先级评审（G1/G2，2026-12-09）

复审方式：只读（`git diff`、读源码、Tauri 2.12.7 源码核对、`npm test`、`cargo test`、`cargo fmt --check`）。**未修改任何源码、未暂存、未提交。** 本轮不审侧边栏选中框/动效（下一轮）。

## 一、逐项结论

| 项 | 结论 | 严重级别 | 关键证据 |
|---|---|---|---|
| 1 窗口创建改造回归面 | **通过** | 建议 | 单实例回调 None-safe（`main.rs:1468-1473`）；窗口句柄使用点（`:1814/1826/1845/1851/1870`、`:1231`）均在 setup 建窗之后；`on_window_event`/托盘/`set_mica`/`set_background_color` 不受影响；OP.GG 路径未改（`:164-176`） |
| 2 错误处理 | **通过（2 建议）** | 建议 | `builder.build()?`（`:1571`）失败 → setup 返回 Err → `run().expect(...)` panic（无窗口、无优雅提示）；`state.config.peek()`（`:1561-1563`）基于 `try_read()`（`config.rs:477-479`），写锁竞争时返回 None → 本次启动退回白闪 |
| 3 配置兼容 | **通过** | — | `tauri.conf.json` 仅主窗口加 `"create": false`；`from_config` 用同一条配置（标题/尺寸/min/居中/无边框/阴影/透明不变）；旧配置无 `create` 字段时默认 true → 回到旧行为，不崩 |
| 4 G1 四级链 | **通过（1 处需澄清）** | 建议 | `sidebarArt.ts:77-81` `index.hero ?? index.idle ?? home.follower ?? home.rest ?? null`；Rust 已暴露 `hero`/`idle`（`main.rs:359-362`、`:803-804`）；`App.tsx:830` 用 `sidebarArt?.home`；`homeArtPending`（`:831-833`）防闪 |
| 5 测试覆盖 | **通过** | 建议 | `window_config_tests::main_window_is_built_by_setup`（`:2330-2345`）断言 `create==false` + title/minWidth/decorations → 改回 true 会红；`sidebarArt.test.ts` 12 例覆盖 hero 优先 / idle 次之 / 首页行 / 空索引 / 旧索引缺字段 |

## 二、1) 窗口创建改造（最高优先）

- **建窗时机与等价性**：`setup` 首段遍历 `app.config().app.windows.iter().filter(|w| !w.create)`，用 `WebviewWindowBuilder::from_config(app.handle(), window_config)` 建窗并在 `build()` 前 `.background_color(skin_color)`（`main.rs:1554-1573`）；随后照旧 `apply_skin_window_color`（`:1574-1576`）。Tauri 2.12.7 `webview_window.rs:150-155` 的 `from_config` 委托 `WindowBuilder::from_config` + `WebviewBuilder::from_config`，因此标题/尺寸/最小宽高/居中/无边框/阴影/透明与 URL 解析（dev 走 devUrl、release 走 frontendDist）均与 config 建窗同机制；实现方 dev 实测 0 白帧可佐证。
- **单实例**：`tauri_plugin_single_instance` 回调 `if let Some(window) = app.get_webview_window("main")`（`:1468-1473`）——None 安全；仅当第二个实例在首实例 setup 建窗前触发时静默不聚焦（改动前窗口在 Tauri setup 内创建，时序几乎相同，无实质回归）。
- **关闭/托盘/命令**：`on_window_event`（Builder 级）对后建窗口同样生效；托盘菜单/图标事件、退出时 `persist_window_size`、`set_mica`、`set_window_size`、`set_background_color` 均在 setup 建窗之后才被调用（`:1231`、`:1814+`），句柄正确；`destroy`/`close` 未在本轮改动。
- **OP.GG 独立窗**：仍由 `show_opgg_window` 用 `WebviewWindowBuilder::new(...).background_color(color)` 创建（`:164-176`），未受 `create:false` 影响。
- **多窗口**：`create:false` 的窗口全部由循环创建；若将来新增 `create:true` 的窗口，它仍由 Tauri 先建（白闪）且不在 `apply_skin_window_color` 的 `["main","opgg"]` 名单内——建议在文档/注释中写明该约束。
- **`skin=="none"`**：`skin_window_color` 返回 `None` → 建窗不设背景色 → webview 默认白，直到紧随其后的 `apply_skin_window_color(None)` 置为透明；当前 UI 无法选中 `none`（前端 `resolveSkin` 不认），影响低。

### 建议（非阻断）
1. **配置读取竞态**：`peek()` 用 `try_read()`，若此刻有 `config_patch` 持写锁会返回 `None` → 本次启动建窗不带背景色（退回白闪）。建议改用 `main` 中已捕获的 `startup_config` 快照，或 `None` 时回退默认 miku 色。
2. **建窗失败**：`builder.build()?` 失败 → setup Err → `run().expect("error while running Seraphine")` panic，用户只看到崩溃；建议记录日志并回退为「无背景色再建一次」，仍失败再中止。
3. 护栏用例用 CWD 相对路径读 `tauri.conf.json`（`:2334`），建议改 `env!("CARGO_MANIFEST_DIR")`，并补 `transparent/shadow/center/width/height` 断言；setup 的建窗循环本身无单测（可接受，属集成行为）。

## 三、4) G1 四级链

- **链路**：`homeArtPath`（`sidebarArt.ts:77-81`）= `index.hero ?? index.idle ?? nav.home.follower ?? nav.home.rest ?? null`；第 4 级「缓存 hero 图 → 占位」由 `HomePage.useHomeArt`（`HomePage.tsx:66-84`）在 `curatedUrl` 为空且非 pending 时读取 `loadThemeArt(skin,"hero")`，再由 `ThemeArt`（`managed`）显示。
- **后端来源**：`hero` 来自 `items[].hero`（`main.rs:653-666`）、`nav.home.hero`（`:728-735`）、顶层 `hero`（`:742-748`，优先级最高）；`idle` 来自 `follower.idle`（`:755-759`）与 `items[].nav=="idle"`（`:654-658`）；全部经 `resolve_curated_path` → `file_exists_rel` 校验，**不会读到不存在或越界文件**。
- **混用安全**：curated 与 candidates 的路径都经 `sidebar_asset` 二次校验（段白名单 + canonicalize），index 阶段已过滤缺失文件；`loadSidebarArt` 用 `Set` 去重后并行加载（hero/idle/homePath 与各槽位），不会重复读同一文件。
- **未就绪不卡住**：`homeArtPending = config === null || (artEnabled && sidebarArt === null)`；`sidebar_assets` 抛错时 `loadSidebarArt` 捕获并返回全空 art → pending 转 false → 落到缓存 hero 或占位。
- **关闭立绘零加载**：`artEnabled` 门控 + `homeArtUrl=null` + `useHomeArt(enabled=false)` + `ThemeArt(managed)` → 仍为 0 文件读取。
- **需澄清（非缺陷）**：实现方称「gwen 恢复为 Q 版（`candidates/gwen/home/gwen-home-2.png`）」——按第 3 级，只要 `candidates/gwen/home/*` 存在，首页会显示该行立绘而不是占位。若期望 gwen 走占位，需把第 3 级限定为 curated-only（或在 manifest 显式置空）。请确认预期后再定。

## 四、已确认无问题

- 主窗口由 setup 建窗、创建即带皮肤背景色，配置项（标题/尺寸/min/居中/无边框/阴影/透明）不变；`apply_skin_window_color` 仍执行；
- 单实例、托盘、关闭/隐藏到托盘、`set_mica`/`set_window_size`/`set_background_color`、OP.GG 独立窗、dev/release URL 解析均未受影响；
- 护栏用例能挡住「`create` 改回 true」的回归；
- 四级链不会读错/越界文件，索引未就绪不卡占位，关闭立绘零加载仍成立；
- `sidebarArt.test.ts` 12 例覆盖关键分支；`npm test` 55 passed、`cargo test --bin seraphine-app` 24 passed、`cargo fmt --check` 通过；
- 范围：仅 `tauri.conf.json`/`main.rs`/`sidebarArt.ts`(+test)/文档；无图片入库、无暂存、无提交。

## 五、实际复核命令与结果

| 命令 | 结果 |
|---|---|
| `git status --short` / `git diff --cached --stat` | 18 改 + 新增；**无暂存**；未跟踪图片 0 |
| `npm test`（`rust/app`） | **55 passed**（6 files，含 2 个校验脚本） |
| `cargo test --bin seraphine-app` | **24 passed**（含 `window_config_tests` 与 10+ `sidebar_tests`） |
| `cargo fmt --all -- --check` | exit 0 |
| Tauri 2.12.7 源码 | `webview_window.rs:150-155 from_config` 委托 `WindowBuilder/WebviewBuilder::from_config`；`app.rs:2688-2698` 先建 config 窗口再跑用户 setup（白闪根因成立） |
| 源码核对 | `main.rs:1468-1473/1554-1576/164-176/1231/1814+`、`config.rs:477-479`、`sidebarArt.ts:77-81/150-205`、`App.tsx:830-833`、`HomePage.tsx:66-84` |

---

# 最终评审：选中框 / 立绘定位 / gwen 粉色 / 沉浸式标题栏 / R1–R3（2026-12-10）

复审方式：只读（`git diff`、读源码、`npm test`、`cargo test`×2）。**未修改任何源码、未暂存、未提交。**

## 一、逐项结论

| 项 | 结论 | 严重级别 | 关键证据 |
|---|---|---|---|
| 1 沉浸式标题栏回归面 | **仍需修（1 项）** | 应修 | 拖拽区覆盖整条 36px（`App.tsx:615`）；首屏无遮挡（sidebar `padding:46px 10px 10px`、`content` `60px 28px 24px`，`App.tsx:150-160/197-201`）；**但两者都是滚动容器**（`content{overflowY:auto}`、`nav.sidebarShell{overflow-y:auto}`），顶部 padding 会随滚动滚走 → 内容/导航行进入标题栏下方，标题栏透明（仅 `.titlebarScrim::before` 0.3→0 渐变）且拦截点击 |
| 2 关闭立绘时的标题栏 | **通过** | 建议 | 无图时 `.sidebarBg` 仍绘制 `--s-sidebar-bg` 渐变 + 纹理 + 程序化剪影（`styles.css:201-320`），非白底；标题文字 `--s-text-primary` 实测 ≥9.72:1；开→关切换经 opacity 过渡，无硬闪 |
| 3 立绘定位 | **通过** | 建议 | `followerLayout.ts:31-45` 夹紧（宽高 `min(size, box-8)`、x 取 `max(box.x+4, box.right-8-w)`、y 居中），0 尺寸/超大 size 不产生负数或 NaN；`SidebarFollower.tsx:150-205` rAF 380ms + 落位 8 帧复测，cleanup 取消 rAF 与 settle，resize 监听有退订；测量对象为**选中行**（`anchor.closest('[role="tab"]')`） |
| 4 护栏有效性 | **部分通过** | 建议 | `followerLayout.test.ts` 4 例对 8 行 × 展开/折叠断言 `isInside(…,4)`/居中/右贴边/与邻行 `intersects===false` + 超大 size + 框过小 → **确实覆盖「越出框」「与邻行重叠」**；但几何来自硬编码模型（179×40 / 199×80 / 63×80 / gap 6），非真实 DOM |
| 5 选中框放大 | **通过** | 建议 | `styles.css:463-496` 用 `min-height/margin-inline/padding-right/border-radius` 过渡实现真实布局放大；未选中行 `min-height:40px` 达标；`overflow-x:hidden` 兜底；368 无横向溢出 |
| 6 gwen 粉色主调 | **仍需修** | 应修 | `theme.ts`/`styles.css`/`index.html` 已无咖啡色；**`tokens.json` 仍有 4 处旧值**（`skins.gwen.semantic.progress-track`、`bg-placeholder`=`#F3E5D6`；`skins.gwen.component.nav-item-active-text`=`#8E3F5B`；`auxiliary.gwen[14]`=`#F3E5D6`）；`design.md` 保留旧标题栏对比度行与 brandBase `#B25E7A`；`themes.md` 大量旧值 |
| 7 R1–R3 | **通过** | — | R1 `startup_window_color(Option<&AppConfig>)`（`main.rs:158-163`）None→miku 色，setup 用启动快照 `startup_skin_color`（`:1467`），不再依赖 setup 时 `try_read`；R2 带色建窗失败→`warn`（**不含错误文本**）→无色重试→再失败 `error` 继续、**不 panic**（`:1585-1605`）；R3 `window_config()` 用 `env!("CARGO_MANIFEST_DIR")`（`:2369-2379`） |
| 8 测试与文档 | **通过** | 建议 | `npm test` 59 passed（7 files + 2 校验脚本）、`cargo test --bin seraphine-app` 25、`cargo test -p seraphine-core --lib` 47；`sidebar-deep-custom.md §14` 与实现一致（199×80 / 64×64 / 内缩 T8·R8·B8·L127 / 8 行×展开折叠护栏） |

## 二、1) 沉浸式标题栏（最高优先）

- **拖拽与按钮**：`data-tauri-drag-region` 仍在标题栏容器上（`App.tsx:615`），覆盖 `left:0/right:0/height:36px`（`:99-112`）；三个窗口按钮 `onClick` 正常（最小化/最大化 `toggleMaximize()`/关闭，`:636-660`）；**未实现双击最大化**（无 `onDoubleClick`）——与改动前一致，非回归，建议补。
- **首屏不遮挡**：侧栏 `padding-top:46px`、内容 `padding-top:60px`（36+原 24/10）→ 内容位置逐像素不变，首屏无元素落在标题栏带内。
- **应修（滚动穿透）**：`content`（`overflowY:auto`）与 `nav.sidebarShell`（`overflow-y:auto`）的顶部 padding 属于可滚动内容，滚动后会滚出视口 → 长页面（设置/搜索结果）与导航列表滚动时，行/卡片会进入标题栏下方；标题栏 `background:transparent`、仅 `.titlebarScrim::before`（`rgba(255,255,255,0.3)→0`，`styles.css:425-436`）且未设 `pointer-events:none` → ① 文字与标题文字重叠（可读性）；② 滚到该区域的元素**点击被标题栏拦截**（变成拖拽窗口）。
  - 建议修法（择一）：把 36px 让位从滚动容器的 padding 移到**不滚动的父容器**（如 `.body { paddingTop: 36px }`，`sidebarShell`/`content` 顶部 padding 恢复 `10px`/`24px`），内容永不滚到标题栏下；或给标题栏加半透明 + `backdrop-filter: blur(8px)` 背景（保持沉浸式、不得做成不透明白条）。
- **白闪兼容**：窗口背景仍由 `startup_window_color`/`skin_window_color` 决定，`skin=="none"` 不设色（透明）✅；标题栏透明不改变该路径。

## 三、3)–5) 立绘定位与选中框

- `followerBox` 边界：框极小（6×6）时返回 0 宽高且 `isInside=false`（测试覆盖）；`size` 大于框时宽高被夹到 `box-8`；x 用 `max(左内缩, 右贴边)` 保证不越左/右；y 居中。**建议**对 `size` 再加 `Math.max(0, size)` 兜底（当前传入为常量 64/52）。
- `SidebarFollower`：`useLayoutEffect` 内 rAF 逐帧（`FOLLOW_MS=380`，`spring()` 缓动）+ 落位后 `SETTLE_FRAMES=8` 复测；cleanup `cancelAnimationFrame` + `stopSettling?.()`；`window.resize` 监听独立 effect 并退订；`data-motion="reduce"` 时一步到位。折叠/展开经 `layoutKey` 重测；素材晚到只更新图层不影响坐标 → **无泄漏、无 stale 位置**。
- 选中框：`min-height`/`margin-inline`/`padding-right`/`border-radius` 过渡（展开 380ms 带回弹、收起 300ms），`::before` 绘制背景、`::after` 竖条内缩 16px；未选中行仍 `min-height:40px`；`nav.sidebarShell{overflow-x:hidden;overflow-y:auto}` 兜底。
  - 建议：`overflow-y:auto` 在选中行变高跨越容器高度阈值时，Windows 经典滚动条出现/消失会改变内容宽度 → 可能出现 1 次横向抖动；建议 `scrollbar-gutter: stable` 或常驻细滚动条。

## 四、4) 护栏有效性

- 断言覆盖「越出框」（`isInside(follower, box, 4)`）与「与邻行重叠」（对其它 7 行 `intersects===false`），并对 8 个选中位置 × 展开/折叠全排列，另有「超大 size」「框过小」两条 → **能拦住这两类真实缺陷**（Leader 已做变异验证）。
- 局限：几何是**硬编码模型**（`ROW 179×40`、`SELECTED 199×80/63×80`、`GAP 6`），与真实 DOM 无绑定；若 CSS 尺寸变化而测试常量未同步，护栏会静默失真。建议补一条真实 DOM 级断言（jsdom 渲染 `App` 侧栏或至少从 `styles.css` 解析 `--s-nav-active-height` 与模型常量做一致性校验）。

## 五、6) gwen 粉色主调

- 运行时三处（`theme.ts` / `styles.css` / `index.html`）已无咖啡色残留，界面配色一致 ✅。
- **漂移（应修）**：`tokens.json` 4 处旧值（见表格）、`design.md`（§10.1 gwen 标题栏 `#FFF6EC on #6B4A3A` 行、§13.3/§15 brandBase `#B25E7A`）、`themes.md`（多处旧 gwen 色值）未同步；`check-theme-colors.mjs` 只校验 canvas 三处、`check-sidebar-contrast.mjs` 只解析 `styles.css` → **拦不住**。建议：扩展校验脚本把 `tokens.json` 的 gwen 语义色与 `styles.css` 变量做一致性断言，并同步三份文档。
- 新色值对比度：`check-sidebar-contrast.mjs` 覆盖侧边栏选中行；design.md 已更新 gwen 辅助/主按钮行（`#8A5666` on `#FFFAFB` 5.64:1、`#FFFFFF` on `#A8446A` 5.68:1）✅ ≥4.5:1。

## 六、已确认无问题

- 标题栏拖拽区、窗口按钮、首屏不遮挡、启动白闪兼容（`skin=="none"` 仍透明）、关闭立绘时标题栏非白底且对比度达标；
- 立绘定位夹紧安全、rAF/监听无泄漏、折叠/展开/素材晚到均正确；
- 选中框真实布局放大、未选中行 ≥40px、368 无横向溢出；
- R1 无 `try_read` 依赖、R2 失败回退不 panic 且日志不含路径、R3 护栏不依赖 CWD；
- 测试：59 / 25 / 47 passed；文档 §14 与实现一致；
- 范围：仅本轮 4 个改动包 + R1–R3；无图片入库、无暂存、无提交。

## 七、仍需修（本轮）

1. **应修**：标题栏滚动穿透（内容/导航滚到标题栏下方 → 文字重叠 + 点击被拦截）；建议把 36px 让位移到不滚动父容器或给标题栏加半透明模糊背景。
2. **应修**：gwen 粉色在 `tokens.json`（4 处）、`design.md`、`themes.md` 未同步；扩展校验脚本覆盖 tokens/文档。
3. **建议**：`followerLayout` 护栏补真实 DOM/ CSS 变量一致性断言；`scrollbar-gutter: stable`；`size` 负值兜底；补双击最大化。

## 八、实际复核命令与结果

| 命令 | 结果 |
|---|---|
| `git status --short` / `git diff --cached --stat` | 18 改 + 新增；**无暂存**；未跟踪图片 0 |
| `npm test`（`rust/app`） | **59 passed**（7 files，含 2 个校验脚本） |
| `cargo test --bin seraphine-app` | **25 passed**（含 `window_config_tests`） |
| `cargo test -p seraphine-core --lib` | 47 passed / 1 ignored |
| 源码核对 | `App.tsx:99-112/150-160/197-201/615-660`、`styles.css:201-320/425-436/463-496`、`SidebarFollower.tsx:90-205`、`followerLayout.ts:31-45`、`main.rs:158-163/1467/1585-1605/2369-2379`、`tokens.json` gwen 4 处旧值、`design.md`/`themes.md` 旧 gwen 值 |

---

# 启动链路加固终审（2026-12-11）

复审方式：只读（`git diff`、读源码、cargo registry 源码核对、已构建 exe 字符串检查）。**未修改任何源码、未暂存、未提交。**

## 一、逐项结论

| 项 | 结论 | 严重级别 | 关键证据 |
|---|---|---|---|
| 1 单实例聚焦 | **仍需修** | 应修 | `main.rs:1906-1912` 仅 `show()` + `set_focus()`：**无 `unminimize()`**、**无日志**、`get_webview_window("main")` 为 None 时静默退出 |
| 2 WebView2 检测正确性 | **通过（1 应修）** | 应修 | API：`main.rs:197-225`（HRESULT/空指针→None、手动 NUL 扫描、`CoTaskMemFree`、trim 空→None）；注册表三处（`:276-305`）；判定 `:184-192` 与官方一致；**静态链接证实**：`webview2-com-sys-0.39.1/src/lib.rs:15-19`（msvc → `WebView2LoaderStatic`, `kind="static"`）。**误报风险**：两条路径都失败即 `exit(2)`（`:1901-1903`） |
| 3 消息框 / ShellExecuteW | **通过** | 建议 | `MessageBoxW(null,…)` 阻塞调用线程（预期）；URL 为常量 `WEBVIEW2_DOWNLOAD_URL`（`:180`）；`ShellExecuteW` 返回值有意忽略；panic hook `:373-388` 先记日志再 `default_hook` 再弹框 |
| 4 退出码语义 | **通过** | — | WebView2 缺失 `exit(2)`（`:326`）、`fatal` `exit(1)`（`:336`）、单实例由插件杀死（0）、`--fix-client-window` 正常返回；`run()` Err → `fatal`（`:2380-2387`），不再 `expect` panic |
| 5 日志 | **通过** | — | `[startup]` 全用 warn（默认 `logLevel=40` → Warn 可见）；内容仅版本/OS/路径/布尔/计数/错误文本，**无 token/配置内容**；FileLogger 每行 flush、5MB 轮转 |
| 6 回归面 | **通过** | 建议 | 正常启动仅多一次 API/注册表查询（无网络）；播种受 `show_art` 门控且 `copy_missing` 只补缺失（`:496-540`，`destination.exists()` → skipped）；`webviewInstallMode` 未配置（保持默认）；三级建窗全失败 → `fatal`（不留无窗口进程） |
| 7 测试 | **通过** | 建议 | `webview2_should_prompt` 6 断言（正常/带空格/None/`0.0.0.0`/空/空白，`:2855-2861`）；缺「api None + registry Some」「两者皆 None」的组合决策单测 |

## 二、1) 单实例聚焦（最高优先）

- **最小化未还原**：`show()` + `set_focus()`（`:1906-1912`）在窗口处于最小化状态时，Windows 上 `show()` 不会解除最小化，`set_focus()` 也可能无效 → 用户二次启动后窗口仍最小化。**建议**：`unminimize()` → `show()` → `set_focus()`（Tauri `WebviewWindow::unminimize`）。
- **无日志**：命中单实例没有任何记录，排查「闪一下就没」时无法区分「正常聚焦」与「窗口不存在」。**建议**：`startup_log("single instance: focusing the existing window")`；None 分支也记一条 warn。
- **None 分支静默**：若 `main` 窗口不存在（已被销毁/未创建），第二实例直接退出 → 复现「闪一下就没」。当前三级建窗全失败会 `fatal()`（`:2051-2060`），不会留下无窗口进程，因此该分支概率低，但仍建议在 None 时 `show_native_message` 提示「已有实例在运行但主窗口不可用」。
- **焦点/死锁**：回调在首实例事件循环线程执行，窗口 API 非阻塞，无死锁；`set_focus()` 会抢占焦点（用户主动二次启动，属预期）。
- **与 `process::exit` 的交互**：插件文档（`tauri-plugin-single-instance-2.5.5/src/lib.rs:55-66`）明确 `std::process::exit` 会跳过 `cleanup_before_exit`，建议手动 `destroy()`；Windows 命名互斥量随进程退出自动释放，风险低，但 setup 失败路径已有 `AppHandle`，可在 `fatal` 前调用 `tauri_plugin_single_instance::destroy(app)` 兜底。

## 三、2) WebView2 检测

- **API 路径**：`GetAvailableCoreWebView2BrowserVersionString(null, &mut version)` → `outcome.is_err() || version.is_null()` → None；手动 NUL 扫描取长度（不依赖 `wcslen`）；`String::from_utf16_lossy` + `trim`；`CoTaskMemFree` 释放 ✅ 空字符串/NUL/HRESULT 失败均安全。
- **注册表回退**：`HKLM\SOFTWARE\WOW6432Node\…`、`HKLM\SOFTWARE\…`、`HKCU\Software\…`（官方三处，`:282-300`）；`pv` 用 64×u16 缓冲、长度 `size/2 − 1`、trim、空 → None；未校验 `kind`（REG_SZ/EXPAND_SZ 均可接受）✅。
- **判定**：`None` / 空 / 空白 / `0.0.0.0` → 提示，其余放行（`:184-192`），与官方文档一致 ✅；单测覆盖 6 个边界 ✅。
- **静态链接**：msvc 目标下 `link(name = "WebView2LoaderStatic", kind = "static")` → **不新增 DLL 依赖**（证据：`webview2-com-sys-0.39.1/src/lib.rs:15-19`；`webview2-com = "0.39"` 默认特性）。
- **应修（误报风险，最严重的体验事故）**：当前「API 与注册表都失败」就在启动前 `exit(2)`。以下情形会**误判缺失**而有可用运行时：① 固定版本（fixed-version）运行时（无 EdgeUpdate 客户端键，Evergreen 加载器 API 也可能失败）；② 注册表键被策略/精简版系统移除；③ API 瞬时失败（运行时更新中、加载器被安全软件拦截）。**建议**：检测失败时**不阻断**，仅 `startup_log` warn 并照常启动；仅当三级建窗全部失败**且**检测为缺失时，再弹 WebView2 专属提示（当前三级失败走通用 `fatal`）。这样既保留「缺失时有明确指引」，又不会拦掉可用机器。
- **建议**：API 调用无超时（运行时安装/更新期间可能阻塞数秒），可放到带超时的线程；提示文案已含日志路径 ✅。

## 四、3)–6) 其余

- **消息框**：`MessageBoxW` 无 owner，在交互会话阻塞至用户确认（预期）；非交互会话（session 0）通常立即失败返回，不会卡死；`show_native_question` 仅「是」时打开页面。
- **panic hook 风险（建议）**：hook 内先 `log::error!`（会取 FileLogger 的 `std::sync::Mutex`）——若 panic 恰发生在持锁期间（极罕见），hook 会自死锁；建议 hook 内改 `try_lock`/直接写 stderr，或先弹框后记日志。多线程 panic 会各弹一个模态框（可接受）。
- **退出码**：2 / 1 / 0 语义清晰可预期；NSIS 安装器与更新器不解析应用退出码，无冲突。
- **日志**：`[startup]`（版本/OS、state 目录与可写性、配置是否读到、services initialised、webview2 版本、setup 与三级建窗、资源目录、播种计数）均 warn 级；`fatal` 消息框用通用 `%LOCALAPPDATA%` 路径，`prompt_missing_webview2` 用 `log_path()`（绝对路径，非敏感）；无 token/配置内容 ✅。
- **回归**：正常机器无额外网络请求；播种仅在 `show_art` 为真时执行，`copy_missing` 只补缺失、不覆盖，失败仅记日志不阻塞启动 ✅；白闪/侧边栏/标题栏/选中框/单实例未变差。
  - 建议：`destination.exists()` 对悬空符号链接返回 false，可能写穿链接；复制前用 `symlink_metadata` 判定更稳。

## 五、已确认无问题

- WebView2 判定规则与官方一致、API/注册表实现安全（空指针/HRESULT/空串/空白/`0.0.0.0` 全覆盖）、静态链接属实（不新增 DLL）；
- 消息框 URL 为常量、无注入；退出码语义一致；`run()`/`setup` 失败均可见化且非零退出，不再 `expect` panic；
- 三级建窗全失败 → `fatal`（不留无窗口进程，避免单实例锁把后续启动卡住）；
- 日志级别与内容安全（无敏感信息）、每行 flush + 5MB 轮转；
- 播种只补缺失、受 `show_art` 门控、失败不阻塞；`webviewInstallMode` 未改；
- 正常启动无额外网络请求与素材内容读取；
- `LiveClient`/`OpggService` 失败走 `fatal`、`ConfigStore::load_or_default` 降级默认配置；
- 范围：仅启动链路相关改动；无图片入库、无暂存、无提交。

## 六、仍需修（本轮）

1. **应修**：单实例回调补 `unminimize()` + 命中日志 + None 分支提示（`main.rs:1906-1912`）。
2. **应修**：WebView2 检测失败不应在启动前 `exit(2)`（误报风险）；改为 warn + 照常启动，建窗全失败且检测缺失时再弹专属提示（`main.rs:1901-1903`、`:2051-2060`）。
3. **建议**：panic hook 避免与日志互斥量自死锁；`fatal` 前 `destroy()` 单实例锁；WebView2 API 调用加超时；`copy_missing` 用 `symlink_metadata`；补「检测+提示决策」组合单测与文档说明。

## 七、实际复核命令与结果

| 命令 | 结果 |
|---|---|
| `git status --short` / `git diff --cached --stat` | 18 改 + 新增；**无暂存**；未跟踪图片 0 |
| 源码核对 | `main.rs:98-145`（消息框/URL）、`:184-192`（判定）、`:197-225`（API）、`:240-305`（注册表）、`:309-336`（版本/提示/fatal）、`:373-388`（panic hook）、`:454-540`（播种）、`:1897-1903`（检测+单实例）、`:1990-2065`（三级建窗/播种/窗口色）、`:2380-2387`（run 失败）、`:2855-2861`（判定单测） |
| cargo registry 核对 | `webview2-com-sys-0.39.1/src/lib.rs:15-19`（msvc 静态链接 `WebView2LoaderStatic`）；`tauri-plugin-single-instance-2.5.5/src/lib.rs:55-66`（`process::exit` 跳过 `cleanup_before_exit`） |
| 已构建产物 | `target/release/seraphine-app.exe`（18.7 MB，2026-12-11）；`strings` 未见 `WebView2Loader` 动态导入名（与静态链接一致，非独立证据） |

---

# 设置自动保存 + 启动链 F1/F2 终审（2026-12-11）

复审方式：只读（`git diff`、读源码、交叉核对文档与代码）。**未修改任何源码、未暂存、未提交。**

## 一、逐项结论

| 项 | 结论 | 严重级别 | 关键证据 |
|---|---|---|---|
| 1 autoSave 正确性 | **仍需修（2 项）** | 应修 | `autoSave.ts:70-86` 写入前清空 `pending`，失败后**不重新入队**（改动丢失且 draft 与后端不一致）；`autoSave.ts:63-66` `if (inflight) return` → `await flush()` 在有在途写入时**立即返回**，调用方等不到真正落盘；`beforeunload` 异步 IPC 尽力而为（文档 §5 已承认） |
| 2 校验边界 | **通过** | 建议 | `SettingsPage.tsx:177-207 validateField`（窗口尺寸/主题色/代理/安装目录/ARAM）+ `:636-646` 轮询 500–60000 夹紧；非法值只报错不写盘；`恢复默认` 两步确认 + 提示（`:552-573`）；`reset_defaults`（`config.rs:493-505`）重置四组（含皮肤/主题色/字体/show_art），`other` 不动 |
| 3 「需重启生效」标注 | **通过** | — | grep 核实 `processPollMs`/`minimizeOnGameStart`/`autoLaunchClient`/`silentStart` 在前后端**均无消费者**（仅 `config.ts` 类型）；语言控件禁用；日志级别仅启动时 `set_max_level`；窗口尺寸/Mica/DPI/皮肤/主题色/字体/`close_to_tray` 即时（`writePatch` 仍调 `set_window_size`/`set_mica`，`SettingsPage.tsx:277-303`） |
| 4 单实例 | **通过** | 建议 | `main.rs:1996-2014`：`unminimize → show → set_focus` + 命中日志；None 分支 `show_native_message`；二次实例由插件杀死（0），不会误杀运行中实例 |
| 5 WebView2 三态 | **通过** | 建议 | `Webview2Probe{Version,NotInstalled,Unavailable}` + `webview2_state`（`:205-231`）；API 探测独立线程 + 2s `recv_timeout`（`:245-278`）；注册表 `ERROR_FILE_NOT_FOUND`→NotInstalled、其它错误→Unavailable（`:290-330`）；gating：仅「三级建窗全失败 + Missing」→ `prompt_missing_webview2()` + `exit(2)`，否则 `fatal` exit 1（`:2164-2170`）；单测 6 组合（`:2965-2995`） |
| 6 日志 try_lock | **通过** | 建议 | `FileLogger::log` 用 `try_lock`（`:60-66`）→ panic hook 不再自死锁，且 hook 仍弹消息框（不依赖日志）；**代价**：正常并发写日志在竞争时被静默丢弃 |
| 7 回归面 | **通过** | — | 正常启动无额外提示/网络/素材读取；`seed_theme_assets` 受 `show_art` 门控；`copy_missing` 改 `symlink_metadata`（`:573-575`）；侧边栏/标题栏/选中框/白闪未受影响 |
| 8 测试覆盖 | **部分通过** | 建议 | `autoSave.ts` **无单测**（`npm test` 7 个测试文件不含 autoSave）；WebView2 三态组合单测已覆盖 |

## 二、1) autoSave 正确性（最高优先）

- **合并/串行正确**：`schedule` 深度合并（对象递归、数组替换）并重启定时器；写入进行中再修改会排队，`finally` 里一次性补发（`autoSave.ts:88-100`、`:83-85`）；实测 4 次输入 → 1 次写入 ✅。
- **应修 ①：失败即丢改动**：`flush()` 在 `options.write(patch)` 前执行 `pending = {}`（`:73`），失败只 `onStatus("error")`（`:79-80`）**不回滚也不重试** → IPC/磁盘瞬时失败时用户改动丢失，且 `draft` 仍显示新值（与后端不一致），页头仅显示「未保存」。建议：区分校验错误（不重试）与传输错误（重新入队 + 有限重试），或失败时回滚 draft 并提示重试。
- **应修 ②：`flush()` 不等待在途写入**：`:63-66` 命中 `inflight` 直接 return → 切页/卸载/`beforeunload` 里的 `await flush()`（`SettingsPage.tsx:322-333`、`:529`）在有在途写入时立即 resolve，调用方无法确认落盘；排队补丁靠 `finally` 链式补发，前提是上下文仍存活。建议：`flush()` 返回「在途 + 排队」全部完成的 Promise。
- **退出丢写窗口**：`beforeunload` 里 `void flush()` 发起的是异步 IPC，窗口销毁时可能来不及（文档 §5 已承认）；防抖 300/400ms + 应用直接退出（未开托盘）仍有窗口。建议：增加 `visibilitychange`/`window blur` 时 flush；或由后端在 `CloseRequested` 前发事件让前端 flush；也可把「关闭即退出」路径改为先等待一次落盘。
- **重置竞态**：`resetDefaults` 先 `await flush()` ✅，但 `config_reset_defaults` 往返期间用户若再改字段，会把基于旧草稿的 patch 写到已重置的配置上 → 建议重置期间禁用控件或清空 pending。
- **只写改动字段**：`commitField` 只 `schedule({[group]:{[key]:value}})`（`:340-352`），后端 `ConfigStore::patch` 合并嵌套组 → 不会覆盖外部改动 ✅。

## 三、2)–3) 校验与标注

- 校验覆盖：窗口尺寸（≥640×480）、主题色（`#RRGGBB`/`#AARRGGBB`，与 `theme.ts parseColor` 一致）、代理（`主机:端口`，1–65535）、安装目录（绝对路径）、ARAM 源（http/https）、轮询（500–60000 夹紧）✅；其余为下拉/开关，无自由文本。
- **前后端一致性**：后端 `config_patch` 无二次校验，前端是唯一防线 → 建议在文档注明，或后端对关键字段做兜底校验。
- `恢复默认`：`reset_defaults` 重置 general/functions/personalization/theme（**含皮肤/主题色/字体/show_art**），`other` 保留；界面提示「清空全部设置（包括安装目录与代理地址）」——建议补一句「含主题皮肤与主题色」，避免用户误以为外观保留。
- 「需重启/未实现」标注抽查全部属实（见表格第 3 行），未发现「可热更却标重启」或「不生效却标即时」。

## 四、4)–8) 启动链与测试

- **单实例**：`unminimize → show → set_focus` 同时覆盖「最小化」与「托盘隐藏」两种状态 ✅；None 分支在**首实例事件循环线程**弹模态框（会短暂阻塞该实例 UI，罕见路径）→ 建议改非阻塞提示或接受；二次实例由插件杀死（退出码 0），不会误杀运行中实例 ✅。
- **WebView2 三态**：`Unknown` 与 `Present` 在任何路径都不阻断（仅三级建窗全失败时才分支，且只有 `Missing` 才弹下载引导）✅；2 秒超时用 `mpsc::recv_timeout`，超时后被挂起的探测线程会残留（进程级一次性、无句柄泄漏），`sender.send` 失败被忽略 ✅；注册表错误映射正确 ✅。
- **日志 try_lock**：解决 panic hook 自死锁 ✅，hook 仍弹框（诊断不依赖日志行）✅；但正常并发日志竞争时会**丢行** → 建议正常路径用阻塞 `lock()`、仅 panic 路径 `try_lock`。
- **回归**：无额外提示/网络/素材读取；关闭立绘零读取；`copy_missing` 用 `symlink_metadata` 避免悬空链接写穿 ✅。
- **测试**：`autoSave` 无单测 → 建议补：合并语义、串行与 in-flight、`flush` 等待、失败丢弃、`resetDefaults` 前 flush；WebView2 三态 6 组合已覆盖 ✅。

## 五、已确认无问题

- 防抖/合并/串行写入语义正确（4→1 实测）；只写改动字段且与后端合并语义匹配；
- 校验覆盖全部自由文本/数值字段，非法值不写盘并给中文错误；轮询夹紧；
- `恢复默认` 两步确认、先 flush 再重置、`other` 不被清空；
- 「需重启/未实现」标注与代码一致；`set_window_size`/`set_mica` 等即时副作用在自动保存路径中保留；
- 单实例 `unminimize/show/set_focus` + 命中日志 + None 提示；二次实例不会误杀运行中实例；
- WebView2 三态判定、2 秒超时、gating（仅 Missing + 建窗全失败才 exit(2)）、退出码与 `fatal` 一致；
- panic hook 不再自死锁且仍可见；`copy_missing` 防悬空链接；
- 正常启动无额外提示/网络/素材读取；关闭立绘零读取；侧边栏/标题栏/选中框/白闪不受影响；
- 范围：仅设置自动保存 + 启动链；无图片入库、无暂存、无提交。

## 六、仍需修（本轮）

1. **应修**：autoSave 写入失败丢弃改动（`autoSave.ts:70-86`）→ 区分错误类型、重新入队或回滚 draft。
2. **应修**：`flush()` 在有在途写入时立即返回（`autoSave.ts:63-66`）→ 返回等待全部完成的 Promise。
3. **建议**：补 `visibilitychange`/窗口 `blur` flush 以缩小退出丢写窗口；重置期间禁用控件；`恢复默认` 提示补充皮肤/主题；后端对关键字段兜底校验；日志正常路径改阻塞锁、仅 panic 路径 `try_lock`；None 分支改非阻塞提示；补 `autoSave` 单测。

## 七、实际复核命令与结果

| 命令 | 结果 |
|---|---|
| `git status --short` / `git diff --cached --stat` | 22 改 + 新增；**无暂存**；未跟踪图片 0 |
| 源码核对 | `autoSave.ts:26-100`、`SettingsPage.tsx:150-207/262-303/322-352/520-573/630-660`、`config.rs:493-505`、`main.rs:50-80/185-330/381-394/1996-2014/2159-2171/2965-2995` |
| 交叉核对 | `grep` 确认 `processPollMs`/`minimizeOnGameStart`/`autoLaunchClient`/`silentStart` 无消费者；`npm test` 7 个测试文件不含 `autoSave` |
| 文档核对 | `docs/design/settings-autosave.md` §1–§5 与实现一致（含「beforeunload 尽力而为」「恢复默认清空全部设置」自述） |

---

# 视觉系统与设计债审查（2026-12-11，配合审美实机验收）

复审方式：只读（`git diff`、读源码、脚本化 token 比对）。**未修改任何源码、未暂存、未提交。**

## 一、逐项结论

| 项 | 结论 | 严重级别 | 关键证据 |
|---|---|---|---|
| 1 设计债 | **仍需修** | 应修 | 组件内硬编码色 13 处 / 5 文件（`App.tsx:116-117,626-627`、`TftPage.tsx:108-114`、`chibiFigure.tsx:254-255`、`OpggPage.tsx:235,259`、`AssetImage.tsx:68`）；魔法数字 App 35 / HomePage 29 / SearchPage 25 / SettingsPage 10 / IconPickerDialog 10 处 px 字面量（Sidebar*/ThemeArt 为 0） |
| 2 Token 一致性 | **通过（1 处死 token）** | 建议 | 4 皮肤 `tokens.json` semantic **键集合完全一致**；与 `styles.css` 逐值比对仅 `--s-text-placeholder` 在 tokens.json 有、CSS 未定义且**无消费者**；grok 已接入 theme.ts/styles.css/index.html/tokens.json，两个校验脚本均覆盖 grok |
| 3 圆角/阴影/字号/图标 | **仍需修（圆角）** | 建议 | 圆角 5/6/8/10/12/16/18(gwen)/20(gwen)/999 → **>5 级**且卡片圆角随皮肤变；阴影 2 级 ✅；自定义字号 11/12/19/24/27（无 <9px）；导航与功能图标同为 `@fluentui/react-icons` Regular ✅ |
| 4 grok 特项 | **通过（1 建议）** | 建议 | 金色 `#C9A227` 仅用于 `--s-accent`（唯一消费者 `emptyArt.tsx:10` 装饰描边）、进度条、chibi accent、侧栏 motif、brand 色阶（按钮/链接/开关已被 `withBrandTokens` 覆盖为 `#7A5E0F`/`#2A2008`）→ **无文本/必需图标使用**；`--s-chibi-*` 9 项齐全；**无专属 SVG motif**（`SidebarBackground.tsx:128-175` 仅 miku/gwen/star） |
| 5 动效规范 | **通过（建议）** | 建议 | 时长集合 100/200/220/260/300/380/420/500/620ms + 0ms；>400ms 的**交互反馈**：`styles.css:631/635` 620ms（followerGlow）、`:691/695` 500ms（followerPop）；`data-motion` + `prefers-reduced-motion` 双通道完整 |
| 6 可读性（368） | **仍需修（2 项）** | 应修 | 4 字导航选中态（199px + `padding-right:76px` + 1.35×=19px/27px）内容宽约 111px 已到极限且无 `white-space:nowrap`/`text-overflow` → 可能换行/裁切（本轮新引入）；**侧栏标题栏 spacer 仍在滚动元素上**（`App.tsx:154-161` + `nav.sidebarShell{overflow-y:auto}`），内容区已修（`App.tsx:205-210` 不滚动父容器） |
| 7 文档同步 | **通过（建议）** | 建议 | grok 在 `design.md`(20)、`themes.md`(11)、`tokens.json`(3) 均已写入；gwen 旧值残留（上一轮已记）未清理 |

## 二、设计债明细

### 硬编码颜色（应改 token）
| 位置 | 值 | 用途 | 建议 |
|---|---|---|---|
| `App.tsx:116-117` | `rgba(0,0,0,0.08)` / `rgba(0,0,0,0.14)` | 标题栏窗口按钮 hover/active 底 | 改 `--s-titlebar-btn-hover/active` |
| `App.tsx:626-627` | `rgba(30,30,30,0.80)` / `rgba(247,247,247,0.80)` | root 背景兜底 | 保留为 fallback，但应写成 CSS 变量兜底而非内联三元 |
| `TftPage.tsx:108-114` | `#9aa4af` `#2fb67c` `#3d8fd8` `#b45cf0` | 云顶段位色 | **应改 token**（4 皮肤下不变色，与皮肤体系脱节） |
| `chibiFigure.tsx:254-255` | `#ffffff` | 眼白 | 可接受，建议 `--s-chibi-eye` |
| `OpggPage.tsx:235,259`、`AssetImage.tsx:68` | `rgba(128,128,128,0.18)` ×3 | 图片占位底 | 抽常量/token（当前三处重复） |

### 魔法数字与 inline style
- px 字面量：App 35、HomePage 29、SearchPage 25、SettingsPage 10、IconPickerDialog 10；示例 `App.tsx:161` `padding:"46px 0 10px 0"`、`:213` `"24px 28px"`、`:242` `"14px 16px"`、HomePage 132px hero。建议抽 `--s-space-*`（4/6/8/10/12/16/24/28）并集中常量。
- `style={{…}}`：App 12、SearchPage 10、HomePage 7、OpggPage 6、GameInfoPage 6、GameFunctionsPage 3；多数为动态值（折叠态栅格、位置、背景），可接受；建议把静态块（root 背景三元、占位底色）改为 class。

## 三、Token 一致性（脚本化比对结果）

```
miku/gwen/star/grok：tokens.json semantic 键集合完全一致（无缺失/多余）
逐值比对 tokens.json ↔ styles.css：仅 --s-text-placeholder 不一致
  tokens.json 有值（#6b8f8a / #8a5666 / #8578a5 / #8a7e6d），styles.css 未定义，且 src 内无消费者
```
→ 结论：**无色值漂移**；`--s-text-placeholder` 是死 token（建议删除，或在 CSS 定义并用于占位文字）。两个校验脚本（`check-theme-colors.mjs` 覆盖 canvas 三处 + grok；`check-sidebar-contrast.mjs` 覆盖 4 皮肤侧栏选中行）能拦住 canvas 与选中行漂移，但**不覆盖其余 20+ 项语义 token** → 建议扩展为「tokens.json ↔ styles.css 全量比对」。

## 四、分层统计

- **圆角（>5 级，建议收敛）**：5px(1) / 6px(8) / 8px(8) / 10px(12+1) / 12px(2) / 16px(1) / `--c-card-radius` 16·18·20（随皮肤）/ 999px(4)。建议：控件 6、卡片 16（固定，不随皮肤）、选中行 12、胶囊 999。
- **阴影（2 级 ✅）**：`--s-shadow-card`（4 皮肤各一）+ 侧栏选中行 `::before` 双层 glow（`styles.css:565`）。
- **字号**：正文由 Fluent 字号体系承担；自定义 11/12/19/24/27px（`App.tsx:230` 24px 头像首字母；`styles.css:586/593` 选中导航 19/27px = 1.35×）；**无 <9px** ✅。建议把 19/27 注释为「选中态 1.35×」或纳入 token。
- **图标**：导航与功能图标同为 `@fluentui/react-icons` Regular（同描边）✅；折叠态以 Q 版角色替代图标（设计选择，建议在 design.md 明确）。

## 五、grok 特项

- **金色使用面**：`styles.css:194` `--s-accent`（唯一消费者 `emptyArt.tsx:10` 装饰描边）、`:207` 进度条渐变、`:221` chibi accent、`:229` 侧栏 motif、`theme.ts:101` brand（仅生成色阶；`withBrandTokens` 已把按钮/链接/开关/选中指示覆盖为 `button.background #7A5E0F`、`accentDeep #7A5E0F`、`onTint #2A2008`）→ **无文本或必需图标使用 2.17:1 的金色** ✅。
- **视觉空洞**：`SidebarBackground.tsx:128-175` 的 `SkinMotif` 只有 miku/gwen/star 三套，grok 下 `.sidebarBgMotif` 渲染空 SVG → 侧栏仅渐变 + 纹理 + 剪影。建议补一套金色几何/星芒 motif（可复用 `STAR_SPARKLES` 或新增 `GROK_*`），否则 grok 侧栏与其它三套的「装饰密度」不一致。
- **chibi**：`--s-chibi-*` 9 项齐全；`chibiFigure.tsx:28` grok 复用 miku 的 `twintail` 发型（可接受，建议后续区分）；无素材时程序化占位正常 ✅。

## 六、可读性与标题栏回归

- **4 字导航选中态**（应修）：选中行 199px、`padding-right:76px`（`styles.css:481-490`）、内容 1.35×（19px 标签 / 27px 图标）→ 可用内容宽约 111px，而「图标 27 + 间距 + 4 字×19=76」≈111px 已到极限，且 `.fui-Tab__content` 无 `white-space:nowrap`/`text-overflow` → 4 字项（搜索信息/对局信息/游戏功能/辅助工具/云顶之弈）**可能换行或被裁**，换行还会把行高撑过 80px、破坏 199×80 几何与跟随者定位。放大前（14px/179px/`padding-right:44px`）无此风险 → 属本轮新引入。建议：加 `white-space:nowrap; overflow:hidden; text-overflow:ellipsis`，或把选中放大降到 1.25×。
- **标题栏滚动穿透（残留，应修）**：内容区已改为不滚动父容器留 36px（`App.tsx:205-210`）✅；但侧栏把 `padding:"46px 0 10px 0"` 放在**滚动元素** `nav.sidebarShell` 上（`App.tsx:154-161`，CSS `nav.sidebarShell{overflow-y:auto}`）→ 导航滚动时行仍会滑到标题栏下、点击被拖拽区吞掉。建议把 spacer 移到不滚动父容器，或让 `.sidebarInner` 成为滚动容器。
- 368：侧栏 `overflow-x:hidden`、弹窗 `min(780px,92vw)` ✅；内容区横向溢出为既有问题（窗口 `minWidth=960` 实际不可达）。

## 七、审美层面的具体建议（单列）

1. grok 侧栏补 motif，消除与其它三套的装饰密度差。
2. 圆角收敛为 4 级（6/10/12/16+999），卡片圆角固定 16，不再随皮肤变化。
3. 4 字导航选中态加 nowrap/ellipsis（或降到 1.25×），并实机截图确认不换行。
4. 620ms/500ms 点击反馈动画降到 ≤400ms，或在文档标注为「反应动画」。
5. `TftPage` 段位色等硬编码语义色纳入 token，使 4 皮肤统一。
6. 清理 `--s-text-placeholder` 死 token；扩展校验脚本做全量 token 比对。
7. 侧栏标题栏 spacer 移到不滚动容器（与内容区一致）。
8. 在 design.md 明确「折叠态以 Q 版角色替代图标」为设计决策，并同步 grok 章节与 gwen 旧值清理。

## 八、实际复核命令与结果

| 命令 | 结果 |
|---|---|
| `grep` 组件内 hex/rgba（排除 theme.ts） | 13 处 / 5 文件（见 §二表） |
| `grep` px 字面量统计 | App 35 / HomePage 29 / SearchPage 25 / SettingsPage 10 / IconPickerDialog 10；Sidebar*/ThemeArt 0 |
| `grep` 圆角/字号/阴影/时长 | 圆角 9 种值；字号 11/12/19/24/27；阴影 2 级；时长 100–620ms |
| Python 比对 `tokens.json` ↔ `styles.css`（4 皮肤） | 键集合一致；仅 `--s-text-placeholder` 缺失（CSS 未定义、无消费者） |
| grok 覆盖 | theme.ts 6 / styles.css 2（块完整 48 变量）/ index.html 2 / tokens.json 3 / 两个校验脚本均含 grok |
| 金色使用面 | `--s-accent`（`emptyArt.tsx:10`）、进度条、chibi accent、侧栏 motif、brand 色阶；无文本/必需图标 |
| 源码核对 | `App.tsx:116-117,154-161,205-213,230,626-627`、`styles.css:185-230,457-496,565,586-593,631-695`、`SidebarBackground.tsx:128-175`、`chibiFigure.tsx:24-29,254-255`、`TftPage.tsx:108-114` |

---

# 整改复审（2026-12-11，只审改动项）

复审方式：只读（grep/脚本比对、变异测试、manifest md5 校验）。**未修改任何源码、未暂存、未提交。**

## 一、逐项结论

| # | 项 | 结论 | 严重级别 | 证据 |
|---|---|---|---|---|
| 1 | 硬编码色清零 | **通过** | — | 全仓 `*.tsx/*.ts`（排除 `theme.ts`）仅剩 **6 处，全部在测试文件**：`settingsValidation.test.ts:41-42`、`theme.test.ts:23,88-90`（测试夹具，合理）；生产代码 0 处 |
| 2 | TftPage 段位色随皮肤 | **通过** | — | `--s-tier-1..4` 四皮肤齐全（`styles.css:86-89` miku / `142-145` gwen / `198-201` star / `256-259` grok）；`TftPage.tsx:108-114` 消费 `var(--s-tier-N)`；全仓无其它写死段位/状态色 |
| 3 | 圆角收敛 | **通过** | — | 实际值集合 **6 / 10 / 12 / 16 / 999 + 50% + inherit**（≤5 级 + 圆/方）；`--c-card-radius` 四皮肤均 `16px`（`styles.css:50/117/173/231`）；`tokens.json` `card-radius: 16px`、`design.md §6.2` 已记录收敛 |
| 4 | F-A 字号 | **通过** | — | `tokens.scale.typography` 与代码一致（caption 12 / body2 13.33 / body 14 / subtitle 16 / heading 18 / title 20 / hero 24 / **navSelected 18 / navSelectedIcon 27**）；代码自定义字号 12/18/24/27 均有来源；旧 22/15/13/11/9 死数据已删 |
| 5 | F-B 动效 | **通过** | — | 时长集合 100/200/220/260/300/380ms + 0ms，**无 >400ms**；曲线仅 2 条 cubic-bezier，且 `--s-ease-out`/`--s-ease-spring` 被实际引用（`styles.css:330/379/441-443/485-487`）；无 `ms ease/linear` 关键字残留 |
| 6 | F-D 滚动穿透 | **通过** | — | `sidebarTopSpacer`（36px、`flexShrink:0`，`App.tsx:166-169/682`）在 `sidebarInner` **之外**；滚动容器改为 `sidebarInner`（`overflowY:auto`，`App.tsx:181`）并加 `scrollbar-gutter: stable`（`styles.css:528`）；shell `overflow:hidden`，原 `nav.sidebarShell{overflow-y:auto}` 已移除 |
| 7 | F-E scrim | **通过** | 建议 | `.fui-DialogSurface__backdrop{background-color: var(--s-dialog-scrim, rgba(0,0,0,0.28)) !important}`（`styles.css:909-911`），变量在 `:root`（`:84`）；该类是 Fluent 弹窗背景专用，不影响非弹窗页面；建议在 design.md 记录覆盖原因与 `!important` |
| 8 | F-G miku 素材 | **部分通过** | 应修（低） | `skins/miku/manifest.json` **17 条 md5 + bytes 与磁盘文件全部一致（0 问题）**；`outlineNote` 记录「仅处理 edge-white（46860→0），内部镂空/蕾丝未处理」。**但 %TEMP% 下未找到 miku 备份**（只有 `backup_task_test*` 与更新器临时目录）→ 原始文件不可回滚 |
| 9 | F-J 校验脚本 | **通过** | — | `check-theme-colors.mjs` 覆盖：canvas 四端（index.html / styles.css / tokens.json / **main.rs `skin_window_color`**）+ 每皮肤全部 semantic（要求 ≥20，实测 24）+ 2 个 component（`nav-item-active-text/bg`）+ 皮肤键集合一致 + gwen 退役色扫描（tokens/design/themes）。**变异测试**：改 CSS（miku text-secondary）→ `miku text-secondary: tokens=#2E5B57 css=#2e5b58`；改 tokens.json（grok text-muted）→ `grok text-muted: tokens=#756A5B css=#756a5a`；均 exit 1，还原后 exit 0 |
| 10 | F-P 双端齐全 | **仍需修** | 应修 | `--s-tier-1..4` **只在 styles.css**（四皮肤齐全），**tokens.json 无 tier 键**（grep 无结果）→ 双端未齐、校验脚本也不覆盖；`--s-bg-placeholder` 双端齐全 ✅ |

## 二、已确认修复

- 组件硬编码色 13 → **0**（仅测试夹具保留 6 处）；
- TftPage 段位色改为 `--s-tier-1..4` 且四皮肤定义齐全；
- 圆角收敛为 6/10/12/16/999（+50%/inherit），卡片圆角四皮肤统一 16，tokens/design 已同步；
- 死 token `--s-text-placeholder` 已删；字号体系改为与实现一致的 `tokens.scale.typography`（含 navSelected 18/27）；
- 动效无 >400ms、曲线仅 2 条且由 `--s-ease-out`/`--s-ease-spring` 实际引用；
- 标题栏 spacer 移到非滚动容器（`sidebarTopSpacer` 在 `sidebarInner` 之外），滚动容器改为 `sidebarInner` + `scrollbar-gutter: stable`；
- 弹窗遮罩统一为 `--s-dialog-scrim`；
- 校验脚本扩展到 canvas 四端 + 24 semantic + 2 component + 键集合一致 + 退役色扫描，并经变异测试验证可拦住漂移；
- miku 17 张素材 md5/bytes 与 manifest 完全一致。

## 三、仍存问题

1. **应修（F-P）**：`--s-tier-1..4` 未写入 `tokens.json`（四皮肤），导致「双端一致」不成立且校验脚本不覆盖。修法：在 `tokens.json` 各皮肤 `semantic` 增加 `tier-1..4`（值与 `styles.css` 一致），脚本按 tokens 键遍历会自动纳入；顺带把 `checked < 20` 阈值改为「与键数相等」以防漏检。
2. **应修（低，F-G）**：未找到 miku 处理前的备份（%TEMP% 无相关目录）。若确无备份，原始图不可回滚；建议在 manifest 增加 `sourceMd5`/`origBytes`（或保留一份原图到 `%LOCALAPPDATA%\Seraphine\app\theme-assets\.backup\`），并把备份路径写入 `outlineNote`。
3. **建议（F-E）**：在 design.md 记录 `.fui-DialogSurface__backdrop` 覆盖与 `!important` 的原因（自定义 light theme 的 `--colorBackgroundOverlay` 为透明）。
4. **建议**：校验脚本目前只比对 tokens→CSS 方向，CSS 里新增但 tokens 缺失的变量（如 `--s-tier-*`）不会被发现；可加一条「CSS 块内 `--s-*` 必须都在 tokens.json 中」的逆向检查。

## 四、实际复核命令与结果

| 命令 | 结果 |
|---|---|
| `grep -E "#[0-9a-fA-F]{6,8}\|rgba?\(" rust/app/src/*.tsx *.ts`（排除 theme.ts） | 6 处，全在 `*.test.ts` |
| `grep -rn "s-tier-"` | CSS 四皮肤 16 处 + `TftPage.tsx:108-114` 4 处；tokens.json **0 处** |
| 圆角/字号/时长/曲线统计 | 圆角 6/10/12/16/999/50%/inherit；字号 12/18/24/27（均有 token）；时长 ≤380ms；曲线 2 条 + 变量引用 |
| `python` 比对 tokens.json ↔ styles.css + `node scripts/check-theme-colors.mjs` | BASE exit 0；CSS 变异 exit 1；tokens 变异 exit 1；还原 exit 0 |
| `python` 校验 `skins/miku/manifest.json` md5/bytes | 17 条全部一致，0 问题 |
| `%TEMP%` 备份排查 | 仅 `backup_task_test*`、更新器临时目录；无 miku 备份 |

## 六、已知未完成项（确认无副作用）

- miku 立绘未获取：脚本 `rating=s` 过滤失败仅打印 `fail`、退出码 0（见建议 2），运行时 `loadThemeArt` 返回 `undefined` → 首页连接卡显示抽象占位，无报错。
- 图标仍用 `@fluentui/react-icons`、段位徽章图未接线（`ART_FILES` 无 `emblem` 条目 → `loadThemeArt` 直接返回 `undefined` → 占位），均不影响现有功能。
- 深色未实现：见 E-4（本轮仅做 token 预留，但需防止既有深色用户出现白字白底）。
