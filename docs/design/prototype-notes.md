# prototype-shell 实施记录（外壳 + 首页 + token/皮肤落地）

- 日期：2026-12-09
- 范围：外壳（标题栏/侧边栏）+ 首页 + token/皮肤切换落地；其余页面只跟随 token 换肤。
- 状态：**未提交、未打包、未发布**；未修改 `docs/design/` 已有文件（本文件为新增）。

## 1. 实现了什么

### 1.1 外壳
- 侧边栏宽度 `128px → 200px`（折叠仍 `64px`）。
- 底部圆钮 `34px → 40px`；折叠按钮命中区 `40×40`。
- 导航项最小高度 `40px`（原 32px），并应用皮肤选中态（`--c-nav-item-active-bg/-text`）。
- **移除「个人信息」导航项**（`tab "career"`）：`TabList` 项、`tab === "career"` 分支、默认/跳转引用、fallback 列表已全部清理；导航 9 → 8 项。
- Tab 切换滚动归零（`contentRef.scrollTo({top:0})`）保留；无 sticky。

### 1.2 首页（信息架构合并）
- `HomePage.tsx` 重写为「连接卡 + 召唤师头部（头像/名字/段位标签/等级）+ 单双排/灵活组排段位卡（含进度条）+ 最近对局列表」。
- 数据全部来自 `App.tsx` 已有的 `status` / `career` / `icons` / `profileIcon` 与 `career_overview` 拉取逻辑（**未新增请求**）；原 `HomePage` 自带的 3 秒轮询已移除，避免重复。
- 对局行点击沿用 `openSearch({ query, gameId })`（跳「搜索信息」并定位该局）。
- 空态/加载态使用自制内联 SVG（`emptyArt.tsx`）：未连接 / 无对局 / 失败。

### 1.3 皮肤（token 落地）
- `theme.ts`：`SKINS` 注册表（miku/gwen/star：品牌基色 + Fluent token 覆盖）、`resolveSkin`、`applySkin`、`cachedSkin`、`buildTheme`（皮肤 + 现有 `themeMode`/`themeColor` 共存）。
- `styles.css`：`:root[data-skin="miku"|"gwen"|"star"]` 语义变量块（与 `tokens.json` 一致）+ `prefers-reduced-motion`。
- `config.ts`：`ThemeConfig.skin?` / `showArt?`（可选，旧配置缺字段回退 miku / true）。
- `SettingsPage.tsx`：外观区新增「主题皮肤」下拉与「主题立绘」开关（写入 `config_patch`）。
- `OpggWindow.tsx` + `App.tsx`：监听 `config://changed` 事件同步配置与皮肤；配置未到达时使用首帧缓存皮肤（`localStorage`），避免闪白。
- `index.html`：首帧内联脚本读取缓存皮肤设置 `data-skin`。

### 1.4 素材（不入库）
- `rust/app/scripts/theme-assets.sources.json`：素材来源清单（URL/来源/作者/rating/授权备注）。
- `rust/app/scripts/fetch-theme-assets.mjs`：幂等下载脚本（重试 3 次、≤10MB、md5、尺寸、抓取时间），写入缓存目录并生成/更新 `manifest.json`。
- 缓存目录：`%LOCALAPPDATA%\Seraphine\app\theme-assets`（可用 `SERAPHINE_THEME_ASSETS_DIR` 覆盖）；Rust 端 `theme_asset` 命令读取同一路径。
- `.gitignore` 已加入 `/rust/app/.theme-assets/` 与 `theme-assets/`；仓库内**没有任何图片文件**。
- 运行时只读本地缓存：缺失或「主题立绘」关闭时回退抽象占位，不报错、不刷屏（`themeArtLoader.ts` + `ThemeArt.tsx`，复用 `assetCache`）。

### 1.5 最小 Rust 改动（已说明理由）
- `config.rs`：`ThemeConfig` 增加 `skin`（默认 `"miku"`）与 `show_art`（默认 `true`）——强类型结构会丢弃未知字段，不加字段无法持久化。
- `catalog.rs`：新增 `data_url(mime, bytes)` 并让 `asset_data_url` 复用（避免在 app 侧新增 `base64` 依赖）。
- `main.rs`：新增 `theme_asset` 命令（本地缓存读取、文件名白名单、扩展名白名单、≤10MB）+ `config_patch` 成功后 `emit("config://changed")`。

## 2. 与 design.md 的偏差及原因

| 项 | design.md | 实际实现 | 原因 |
| --- | --- | --- | --- |
| 侧边栏宽度 | 风格板 200px | 200px（已按裁决执行） | — |
| 圆钮 | 40px | 40px | — |
| 首页 IA | 待裁决 | 按用户确认：首页并入个人信息内容并移除导航项 | 用户裁决 |
| 导航项实现 | Fluent `Tab` | 保持 `Tab`，新增 `navTab` 类（最小高 40px + 皮肤选中态） | 不改 DOM 结构 |
| 立绘位置 | hero 右侧 ≤96px | 连接卡右侧 72px（`ThemeArt`） | 首页版式需要 |
| 段位徽章图 | 组件 token 预留 | 本轮未接线（仅文字 + 进度条），徽章图缺口留待后续 | 避免引入未核实素材 |
| 图标集 | 建议 Phosphor（`react-icons/pi`） | 使用现有 `@fluentui/react-icons` | **项目未安装 `react-icons`**；按规则不新增依赖，需裁决 |
| 主题色优先级 | design.md §12 | 自定义 `themeColor`（非默认 `#009faa`）优先于皮肤品牌色；皮肤仍驱动表面/文本/装饰 | 保留既有能力 |
| 深色 | 预留 | 未实现；`themeMode=Dark` 时只应用皮肤品牌色，不套用浅色表面覆盖 | 本轮不做 dark |

## 3. 皮肤切换方式

1. 设置 → 外观 → 主题皮肤（miku / gwen / star）→ `config_patch({ theme: { skin } })`。
2. 后端 `config_patch` 成功后 `emit("config://changed")`；主窗口与 OP.GG 独立窗口监听后重读配置。
3. 前端 `applySkin(skin)` 写 `document.documentElement.dataset.skin` 与 `localStorage["seraphine.skin"]`（首帧防闪白）。
4. Fluent 主题由 `buildTheme(config)` 生成（品牌色阶 + 皮肤 token 覆盖）；`data-skin` 变量驱动外壳与自绘组件。
5. 「主题立绘」开关写入 `theme.showArt`，关闭后 `ThemeArt` 直接回退占位。

## 4. 素材目录与 manifest

- 目录：`%LOCALAPPDATA%\Seraphine\app\theme-assets\`
  - `gwen-hero.jpg`（Data Dragon 无版本号路径，223,387 B，1215×717）
  - `star-hero.jpg`（Ahri_14，174,410 B，1215×717）
  - `manifest.json`（url / file / md5 / bytes / width / height / fetchedAt / source / author / rating / license / note）
- miku hero：**未获取**。Safebooru 在 `hatsune_miku` 前 6 页（600 条）中不存在 `rating=s` 且带 `transparent_background` 的 PNG（该标签组合下绝大多数为 `rating=q`）；按硬约束**只接受 rating=s**，因此脚本干净失败、不下载，运行时回退抽象占位。
- 复跑：`node rust/app/scripts/fetch-theme-assets.mjs [--force]`（幂等，已缓存文件跳过）。

## 5. 如何回退占位

- 素材缺失 / 读取失败 / `showArt=false` → `ThemeArt` 渲染内联 SVG 占位（`EmptyArt`），无错误提示、无日志刷屏（`themeArtLoader` 失败静默，负缓存 30s）。
- 删除缓存目录即可完全回退到占位；应用不联网下载。

## 6. 自检结果

| 项 | 结果 |
| --- | --- |
| `npx tsc --noEmit` | 通过 |
| `npm test` | 20 passed（新增 `theme.test.ts` 3 例：旧配置回退 miku / 已知皮肤 / 未知值回退） |
| `npm run build` | 通过（tsc + vite） |
| Rust `cargo check`（core + app） | 通过 |
| 侧边栏宽度 | 实测 `navWidth=200` |
| 导航项 | 8 项，高度均 40px，**无「个人信息」** |
| 底部圆钮 | 实测 `40x40`（两个）；折叠按钮 40×40 |
| sticky | 实测 `false`（全文档无 sticky） |
| 皮肤 | 三套均生效：canvas 背景 `rgb(237,251,248)` / `rgb(255,246,236)` / `rgb(244,240,255)`；选中导航底色/文字随皮肤变化 |
| Tab 滚动归零 | 代码保留（`contentRef.scrollTo`）；未做交互实测 |
| 白字白底 | 未发现（miku/gwen 主按钮为深底白字，star 为亮底深字） |
| 截图 | 三套皮肤各一张（`rust/app/dist/shot-{miku,gwen,star}.png`，dist 已被 gitignore），已逐张查看 |

截图环境说明：**未启动 Tauri 应用**（无游戏客户端、且不触碰用户进程），改用 `dist/shot.html` 外壳（桩 `__TAURI_INTERNALS__`，`config_get` 拒绝）经无头 Chromium 渲染同一份构建产物；因此截图中首页为「客户端未连接」空态并带「读取客户端状态失败」提示，属预期。真实连接态与立绘显示需 verify 阶段实机复测。

## 7. 已知问题 / 待裁决

1. **图标集**：`react-icons`（含 `pi`）未安装 → 本轮沿用 `@fluentui/react-icons`；是否新增依赖需授权。
2. **miku 立绘**：无 `rating=s` 的透明 PNG 可用 → 当前为抽象占位；是否接受 `rating=q`、换来源（如 piapro/Wikimedia）或继续占位，需裁决。
3. **段位徽章图**：未接线（本轮仅文字 + 进度条）。
4. **dark**：未实现，仅保留 token 承接位；`themeMode=Dark` 下皮肤表面覆盖不生效。
5. **首页 IA 合并后的旧入口**：原「个人信息」页内容已全部并入首页；如需恢复独立页需回滚该决策。
6. **配置字段位置**：按 design.md §12.1 落在 `config.theme.skin`（指令中的 `config.skin` 视为简写）；若需根级 `config.skin`，需再改 Rust `AppConfig`。
7. **OP.GG 窗口同步**：依赖 `config://changed` 事件；未在真实双窗口下验证。
8. 截图/度量在浏览器外壳完成，**未在 Tauri 运行时验证**（`theme_asset` 读取本地缓存、字体渲染、Mica 等）。

## 8. 第二轮修正（2026-12-09）与待裁决

### 8.1 本轮修正
- **G1 品牌前景 token**：Badge tint/outline、Tab 选中、Link、Switch/Checkbox 指示改用 on-tint 深色与 `accent-deep`；主按钮前景仅保留 `colorNeutralForegroundOnBrand` / `colorBrandForegroundInverted`；新增 `colorCompoundBrand*` 与 `colorBrandForegroundLink*` 覆盖；`theme.test.ts` 增加 5 组对比度断言。
- **G2 窗口侧白闪**：Rust 侧新增 `skin_window_color()` / `apply_skin_window_color()`，启动 setup 与 `config_patch` 时对 main/opgg 窗口调用 `set_background_color`（Tauri 2.12 `WebviewWindow::set_background_color` / `WebviewWindowBuilder::background_color`）；OP.GG 新窗口创建时直接带背景色。皮肤为 `none` 时返回 `None`，保持透明/Mica 通道。
- **G3 首帧色值双来源**：`index.html` 内联背景在 React 挂载后由 `clearFirstPaintBackground()` 清除；新增 `rust/app/scripts/check-theme-colors.mjs` 校验 index.html / styles.css / tokens.json 三处 canvas 色一致，并已接入 `npm test`。
- **G4 aria**：真实立绘与占位态使用不同 `aria-label`。

### 8.2 待裁决（未自行实现）
- **「无皮肤 / 经典外观」选项**：产品决策待确认。**当前代码现状**：后端 `main.rs` 启动 Mica 判断与 `set_mica` 命令中均存在 `skin == "none"` 特判（皮肤激活时不应用 Mica、返回前先 `clear_mica`）；前端 `SettingsPage` 保存时在皮肤激活时跳过 `set_mica` 调用。若最终**不做**「无皮肤」选项，需要删除这些特判以保持前后端一致；若**要做**，需要定义 `skin: "none"` 的外观与 token 回退（当前未定义）。**在裁决前不做任何改动。**
- 其余未完成项保持现状：miku 立绘缺失（占位回退）、图标集未换（未安装 `react-icons`）、段位徽章图未接线、深色皮肤未实现。
