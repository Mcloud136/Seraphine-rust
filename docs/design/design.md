# Seraphine 设计系统（design-system 阶段）

- 版本：v1（2026-12-09），供下一阶段 `prototype-shell` 直接消费。
- 形态：**一套版面骨架 + 运行时可切换的角色主题皮肤**。皮肤：`miku`（默认）、`gwen`（第二）、`star`（可选扩展）、`grok`（B 线金发哥特，2026-12-11 接入）。
- 2026-12-11 增补：`grok` 皮肤（黑哥特 + 金饰）落地 `rust/app/src/theme.ts`、`styles.css`、`index.html`、`main.rs`、`tokens.json` 与 `theme-assets/skins/grok/manifest.json`；金色 `#C9A227` 仅作装饰，所有文本组合 ≥4.5:1（§10.1）。
- 本阶段只产出文档（`docs/design/design.md` + `docs/design/tokens.json`），**未修改任何正式代码、未新增依赖、未提交**。
- 色值来源仅限 `docs/design/themes.md`、`docs/design/theme-research.md` 与 `docs/design/theme-*.html` 实际写法；未新造色值。Fluent UI v9 API 已用 Context7（`/microsoft/fluentui`，当前文档）核对。
- 版权红线：**不得使用、描摹或近似还原任何受版权保护的角色原画**（初音未来受 Crypton 授权约束；英雄联盟皮肤属 Riot）。仅借鉴配色与气质语言；立绘/图标一律内联 SVG/CSS 抽象占位。

---

## 0. 输入与实际阅读的现状

### 0.1 实际阅读的源码（映射依据）

| 文件 | 读到的关键事实 |
| --- | --- |
| `rust/app/src/theme.ts` | `brandVariants(color)` 用 `mix()` 生成 10→160 色阶（权重 0.85/0.7/0.55/0.4/0.25/0.12/0/0.12/0.24/0.36/0.48/0.6/0.7/0.8/0.9/0.95）；默认基色 `[0,159,170]` = `#009FAA`；`buildTheme` = `createLightTheme/createDarkTheme(brandVariants(themeColor))` + `fontFamilyBase`（来自 `theme.fontFamilies`）；另有 `zoomFor/applyZoom` |
| `rust/app/src/config.ts` | `ThemeConfig { fontFamilies: string[]; themeColor: string; themeMode: string; [key: string]: unknown }`（有索引签名，可直接加 `skin`） |
| `rust/app/src/styles.css` | 仅 3 类全局规则：`html, body, #root { height:100%; margin:0; overflow:hidden; font-family:"Segoe UI","Microsoft YaHei" }`、`body { background: transparent }`、`* { box-sizing: border-box }`；**没有任何 CSS 变量/token** |
| `rust/app/src/App.tsx` | `root` = grid `36px 1fr`；`titlebar`（`paddingLeft 14`、下边框 `1px colorNeutralStroke2`、`data-tauri-drag-region`）；品牌 `SERAPHINE` 12px/700/letterSpacing 1.2 + `Rust`；右侧连接点 8px + `Caption1` + 三个窗口按钮（`minWidth 46 / height 36 / borderRadius 0`）；`body` = grid `collapsed ? "64px 1fr" : "128px 1fr"`；`sidebar`（padding 10、gap 6、右边框）；顶部折叠 `Button`（minWidth 32）；`TabList vertical` + 9 个 `Tab`（`@fluentui/react-icons` 图标 + 文本，折叠时只留图标与 `title`）；`navSpacer` + `Divider` + `actionsRow`（两个 `Button appearance="outline" shape="circular"`，`actionRound` = 34px）+ 侧栏状态 `Caption1`；`content`（`padding 24px 28px; overflowY auto`，`ref=contentRef`，切 Tab `scrollTo({top:0})`）；错误 `MessageBar intent="error"` 置于内容顶部；`tab === "home"` → `HomePage`；`tab === "career"` → 内联战绩（头像 64px、`rankRow` `auto-fit minmax(220px,1fr)`、`card` padding 14/16 radius 10 bg `colorNeutralBackground2` border `1px colorNeutralStroke2`、`matchList` gap 8、`matchRow` grid `40px 1fr auto`、左描边 3px、`championIcon` 40px radius 6、`kda` tabular-nums 600） |
| `rust/app/src/HomePage.tsx` | 首页=居中「客户端连接」卡：`maxWidth 368`、padding 22/24、radius 12、bg `colorNeutralBackground2`、border `1px colorNeutralStroke2`、`rows` 两列 `auto 1fr`、`actions` 右对齐 |
| `rust/app/src/IconPickerDialog.tsx` | `surface { maxWidth: 780px; width: 92vw }`；`grid` = `repeat(auto-fill, minmax(48px,1fr))`、`maxHeight 340`、`overflowY auto`、`border 1px colorNeutralStroke2`、`radius 8`；已支持 `emptyLabel`（未就绪文案）与「没有匹配项。」 |
| `rust/app/src/AssetImage.tsx` | 占位块 `background: rgba(128,128,128,0.18)`（非 token）、默认 `size 40 / radius 6`；失败 3 次重试（0/1200/3000ms）、15s 负缓存、代际 reset |
| `rust/app/src/SearchPage.tsx` | `header` 非 sticky；列表行/空态；`mergePage` 游标；错误用 `friendlyError` |
| `rust/app/src/SettingsPage.tsx` / `GameFunctionsPage.tsx` | `header` 已改为普通 flex（无 sticky/白底）；卡片网格（`columnWidth 360` / `columnCount` 响应式）；保存按钮在 header 右侧 |
| `rust/app/src/errors.ts` | `friendlyError(cause, message)`：技术细节走 `ui_log`，界面只显示中文友好文案 |

### 0.2 现状与简报/风格板的偏差（必须由下一阶段处理）

| 项 | 简报/风格板 | 实际代码 | 处理建议 |
| --- | --- | --- | --- |
| 侧边栏宽度 | 200px | `128px`，折叠 `64px` | **待裁决**：保持 128/64（改动最小）或统一到 200。本文组件规范按「导航项 40px 高、内容不换行」编写，两种宽度都成立 |
| 底部圆钮尺寸 | 40px | `actionRound` = 34px | 违反「触控目标 ≥40px」，下一阶段改为 40px |
| 「选择英雄/召唤师技能」弹窗 | 风格板把弹窗画成 368px 窄宽样例（**仅样例，非目标尺寸**） | `surface: { maxWidth: "780px", width: "92vw" }`（`IconPickerDialog.tsx:29`，响应式，非固定宽） | **保持响应式** `width: min(780px, 92vw)`（或等价写法），**不得改为固定 368px**；368 铁律的正确解读是「在 368px 视口宽度下不横向溢出」（见 §11 与 §8.9）。证据：`IconPickerDialog.tsx:29`、`readme.md:73`、`docs/test-report.md` §2.3 / §6.4 / 验收项 18–20、`docs/audit-ui.md:52` |
| 首页信息架构 | 首页=连接卡+段位卡+对局列表 | 首页=连接卡；段位/对局在「个人信息」 | **待裁决**（铁律「不重复入口」）：①首页只保留连接卡+快捷入口，段位/对局仍在个人信息；②或把段位/对局移到首页并从个人信息移除。不得两处同时存在 |
| 全局 token | 需 token 层 | `styles.css` 无变量；颜色散落在各 `makeStyles` | 下一阶段新增 `:root[data-skin]` 变量块 + FluentProvider 覆盖（§14） |
| 导航项实现 | 风格板用 `div + SVG` | Fluent `Tab/TabList`（图标 `react-icons`） | 保持 `Tab`；皮肤只覆盖其背景/文本/圆角 token，不改 DOM 结构 |
| 图片占位色 | 主题色系占位 | `rgba(128,128,128,0.18)` | 改为 `--bg-placeholder`（每皮肤一个中性浅色） |

> 以上偏差均为**现状事实**，本阶段不改代码。

### 0.2.1 解读更正记录（368px）

- **原写法（已推翻）**：把「368px 铁律」解释为「选择英雄/召唤师技能弹窗必须固定 368px 宽」，并据此在 §0.2、§4（`--c-dialog-width`）、§8.9、§11、§14 给出「改为固定 368px」的要求。
- **推翻依据**（均已实际阅读）：
  - `rust/app/src/IconPickerDialog.tsx:29` —— `surface: { maxWidth: "780px", width: "92vw" }`，为响应式宽度；同文件网格 `maxHeight: "340px"`，可容纳多列（实测 176 个英雄按钮）。
  - `readme.md:73` —— 「368 px 卡片与可折叠侧边栏」，368 指的是卡片/窄视口口径。
  - `docs/test-report.md` §2.3 / §6.4 / 验收项 18–20 —— 368 的验收方式是「把窗口/视口强制到 368 宽时弹窗不横向溢出」：实测弹窗 324px 宽、176 个按钮 `LAYOUT_OVERFLOW=NO`；并写明应用 `minWidth=960`、整窗 368 属非支持状态。
  - `docs/audit-ui.md:52` —— 「368px 全窗口不可用（应用配置最小宽度 960）」。
  - `rust/app/src/HomePage.tsx:35` —— 首页连接卡 `maxWidth: "368px"`（此处的 368 是**卡片最大宽**）。
- **正确解读**：368 = 「窄视口（368 宽）下不得横向溢出」+「首页连接卡最大宽度 368」；**不是**「弹窗固定 368px 宽」。改为固定宽度会构成功能回退（多列网格被压进窄框）。
- **风格板说明**：`docs/design/theme-*.html` 与 `style-board-*.html` 中的 368px 弹窗只是**窄宽样例**，不是目标尺寸；这些上一阶段产物保留不动。

### 0.3 现有 Fluent token 使用面（11 个，均在 `tokens.*`）

`colorNeutralStroke2`(15)、`colorNeutralBackground2`(15)、`colorNeutralForeground3`(14)、`colorNeutralBackground3`(7)、`colorBrandStroke1`(5)、`colorPaletteRedBorder1`(3)、`colorPaletteGreenBorder1`(3)、`colorPaletteRedBackground3`(1)、`colorPaletteGreenBackground3`(1)、`colorNeutralForeground1`(1)、`colorBrandBackground2`(1)。

---

## 1. Token 三层规范

### 1.1 命名规范

| 层 | 前缀 | 命名 | 示例 | 谁能引用 |
| --- | --- | --- | --- | --- |
| Primitive | `--p-` | `--p-<色相>-<明度档>` 或 `--p-neutral-<档>` | `--p-teal-500`、`--p-neutral-900` | 仅 semantic / component / decor |
| Semantic | `--s-` | `--s-<用途>-<角色>` | `--s-bg-surface`、`--s-text-primary`、`--s-accent-deep` | 组件样式（唯一允许直接引用的层） |
| Component | `--c-` | `--c-<组件>-<部件>-<状态>` | `--c-nav-item-active-bg`、`--c-rank-card-progress-fill` | 仅该组件 |
| Decor | `--d-` | `--d-<装饰名>` | `--d-hero-gradient`、`--d-pattern-opacity` | 仅装饰层（不得影响文本可读性） |

- 语义名只描述**用途**，不描述颜色（`--s-text-primary` 而不是 `--s-teal-900`），皮肤切换时只覆盖 semantic/decor。
- 组件**禁止**直接引用 primitive（`var(--p-teal-500)`）与硬编码色值；违反即视为设计系统缺陷。
- 同一语义名在四套皮肤下必须都存在（缺省时回退到 `default` 皮肤的值）。

### 1.2 继承与覆盖规则

1. `:root` 定义 `default`（= miku）语义值；`:root[data-skin="gwen"]`、`[data-skin="star"]`、`[data-skin="grok"]` 只覆盖**差异项**。
2. Fluent 组件不读 CSS 变量，而是读 `FluentProvider` 的 `Theme` 对象；因此每套皮肤同时产出：① CSS 变量块（给自绘外壳/装饰）；② `Theme` 覆盖对象（给 Fluent 组件）。两者语义名一一对应（§15）。
3. 组件级 token 优先于语义 token（例如 `--c-nav-item-active-bg` 可覆盖 `--s-accent-soft`）。
4. 禁止跨层反向引用；禁止在组件里写 `!important` 覆盖 token。

### 1.3 「新增皮肤只需加 token」约束

- 新皮肤 = 一份 `primitive` + `semantic`（+ 可选 `decor`）数据，**不改任何组件代码**。
- 验收方式：切换 `data-skin` 后，所有组件的默认/悬停/按下/选中/禁用/聚焦/加载/空态/错误态颜色均随之变化，且对比度仍达标（§12）。

---

## 2. Primitive token（原始值）

> 说明：仅登记 `themes.md` / `theme-research.md` 已列色值，以及 `theme-*.html` 实际写法中的辅助色（标注「板」）。**未新造色值**。

### 2.1 共享中性阶（每皮肤一套，由该皮肤正文/描边色推导）

| 档 | miku | gwen | star | grok |
| --- | --- | --- | --- | --- |
| `--p-neutral-0` | `#FFFFFF` | `#FFFAFB` | `#FFFFFF` | `#FFFFFF` |
| `--p-neutral-50` | `#F4FFFC` | `#FFF4F7` | `#FAF8FF` | `#FBF7F0` |
| `--p-neutral-100` | `#EDFBF8` | `#FDEDF2` | `#F4F0FF` | `#F6F2EA` |
| `--p-neutral-200` | `#CFEDE9` | `#F2CFD9` | `#E4DCF8` | `#E8DFD0` |
| `--p-neutral-300` | `#A9DED7` | `#E7B3C2` | `#CFC2EC` | `#D6C9B4` |
| `--p-neutral-500` | `#4F7A75` | `#8A5666` | `#6A5C8E` | `#756A5A` |
| `--p-neutral-700` | `#2E5B57` | `#6B3A48` | `#4A3A72` | `#5A5147` |
| `--p-neutral-900` | `#0E3B3A` | `#43202B` | `#2B1D4E` | `#2A2622` |

### 2.2 强调/状态原始色

| primitive | miku | gwen | star | grok |
| --- | --- | --- | --- | --- |
| `--p-accent-300`（浅） | `#8FF0E6` | `#F9D6E0` | `#FFD9EA`（板） | `#F2E6C4` |
| `--p-accent-500`（主） | `#39C5BB` | `#E8829F` | `#E85D9E` | `#C9A227` |
| `--p-accent-700`（深） | `#14746C` | `#A8446A` | `#B02A6A` | `#7A5E0F` |
| `--p-accent-2-500`（次强调） | `#FF6FAE` | `#F2A7B8` | `#FFD166` | `#8E2A3C` |
| `--p-accent-2-700`（次强调文本） | `#B02A6A` | `#A8446A` | `#8A6420` | `#7A1F2E` |
| `--p-titlebar`（标题栏底） | `#39C5BB`→`#5FE0D2`（板，渐变） | `#A8446A` | `#2B1D4E` | `#2C2A26` |
| `--p-titlebar-text` | `#08312F`（板） | `#FFF5F8` | `#F6F2FF` | `#F5E9CF` |
| `--p-success-bg` / `--p-success-text` | `#D9F8F2` / `#0B5A53`（板） | `#E2F3E9` / `#1F6247`（板） | `#E2F4EC` / `#17604C`（板） | `#E4F2E9` / `#1F5238` |
| `--p-danger-bg` / `--p-danger-text` | `#FCE4EA` / `#8E1F3B`（板） | `#FBE2E7` / `#8E1F3B`（板） | `#FBE2EC` / `#8E1F4B`（板） | `#FBE6E9` / `#7A1F2E` |
| `--p-danger`（图标/描边） | `#B3405A` | `#A94456` | `#B03060` | `#A03040` |
| `--p-ok`（状态点） | `#14746C` | `#2E7D5B` | `#1E7A63` | `#1F5238` |

> 「板」= 来自 `theme-*.html` 实际写法、未在 `themes.md` 正式登记的辅助色；下一阶段若采用需在评审中确认。

### 2.3 深色预留（dark，本轮不实现）

- 每个 semantic token 必须声明 `dark` 承接位（§3 表格「dark 承接」列），指向**同一皮肤**的 primitive。
- 建议方向（未验证）：`--s-bg-canvas → --p-neutral-900`、`--s-bg-surface → --p-neutral-700`、`--s-text-primary → --p-neutral-0`、`--s-text-muted → --p-neutral-300`、`--s-border → --p-neutral-700`、`--s-accent → --p-accent-300`。
- **未核实**：上述映射的对比度未计算；实现 dark 前必须逐项重算（参考 Fluent `teamsDark` 别名：`colorNeutralForeground3 → grey[68] (#adadad)`，Context7 已核对该映射存在）。

---

## 3. Semantic token（四套皮肤完整表）

### 3.1 miku（默认皮肤）

| token | 值 | 用途 | 禁用场景 |
| --- | --- | --- | --- |
| `--s-bg-canvas` | `#EDFBF8` | 应用最外层背景 | 不用于文本 |
| `--s-bg-surface` | `#FFFFFF` | 卡片/弹窗/列表行 | — |
| `--s-bg-surface-soft` | `#F4FFFC` | 侧边栏/次级面 | — |
| `--s-bg-titlebar` | `linear-gradient(90deg,#39C5BB,#5FE0D2)` | 标题栏 | 不得与正文同色导致边界消失 |
| `--s-text-primary` | `#0E3B3A` | 正文/标题 | 不用于装饰 |
| `--s-text-secondary` | `#2E5B57` | 次级文字 | — |
| `--s-text-muted` | `#4F7A75` | 辅助/时间/脚注 | 不用于关键信息 |
| `--s-text-on-titlebar` | `#08312F` | 标题栏文字 | — |
| `--s-accent` | `#39C5BB` | 装饰/大色块/进度/选中描边外圈 | **禁用于正文、禁作为白字底**（白字对比约 2.1:1） |
| `--s-accent-deep` | `#14746C` | 链接/主按钮底/焦点环/文本强调 | — |
| `--s-accent-soft` | `#8FF0E6` | 浅色渐变/选中底（配深字） | 不单独作文本色 |
| `--s-accent-2` | `#FF6FAE` | 次强调装饰 | 禁用于文本 |
| `--s-accent-2-ink` | `#B02A6A` | 次强调文本 | — |
| `--s-border` | `#CFEDE9` | 卡片/分隔线 | — |
| `--s-border-strong` | `#A9DED7` | 输入框/弹窗外框/圆钮 | — |
| `--s-focus-ring` | `#14746C` | 焦点环（2px + 2px 偏移） | — |
| `--s-state-success-bg/-text` | `#D9F8F2` / `#0B5A53` | 胜利/成功徽章 | — |
| `--s-state-danger-bg/-text` | `#FCE4EA` / `#8E1F3B` | 失败/错误徽章 | — |
| `--s-progress-track` | `#E5F8F5` | 进度槽 | — |
| `--s-progress-fill` | `linear-gradient(90deg,#39C5BB,#8FF0E6)` | 进度条填充 | — |
| `--s-bg-placeholder` | `#E5F8F5` | 图片/图标占位块 | — |

### 3.2 gwen（第二皮肤）

| token | 值 | 用途 | 禁用场景 |
| --- | --- | --- | --- |
| `--s-bg-canvas` | `#FDEDF2` | 应用背景 | 不用于文本 |
| `--s-bg-surface` | `#FFFAFB` | 卡片/弹窗/列表行 | — |
| `--s-bg-surface-soft` | `#FFF4F7` | 侧边栏/次级面 | — |
| `--s-bg-titlebar` | `#A8446A` | 标题栏（玫粉） | — |
| `--s-text-primary` | `#43202B` | 正文/标题 | — |
| `--s-text-secondary` | `#6B3A48` | 次级文字 | — |
| `--s-text-muted` | `#8A5666` | 辅助文字 | 不用于关键信息 |
| `--s-text-on-titlebar` | `#FFF5F8` | 标题栏文字 | — |
| `--s-accent` | `#E8829F` | 装饰/进度/选中 | 禁用于正文、禁白字底 |
| `--s-accent-deep` | `#A8446A` | 链接/主按钮底/焦点环 | — |
| `--s-accent-soft` | `#F9D6E0` | 选中底/浅粉区块 | 不单独作文本色 |
| `--s-accent-2` | `#F2A7B8` | 浅粉点缀 | **禁用于文本**（白底约 4.5:1 边缘，仅装饰） |
| `--s-accent-2-ink` | `#A8446A` | 次强调文本 | — |
| `--s-border` | `#F2CFD9` | 卡片/分隔（列表用虚线） | — |
| `--s-border-strong` | `#E7B3C2` | 输入/弹窗外框 | — |
| `--s-focus-ring` | `#A8446A` | 焦点环 | — |
| `--s-state-success-bg/-text` | `#E2F3E9` / `#1F6247` | 胜利 | — |
| `--s-state-danger-bg/-text` | `#FBE2E7` / `#8E1F3B` | 失败 | — |
| `--s-progress-track` | `#FBE3EA` | 进度槽 | — |
| `--s-progress-fill` | `linear-gradient(90deg,#E8829F,#F9D6E0)` | 进度条 | — |
| `--s-bg-placeholder` | `#FBE3EA` | 占位块 | — |

### 3.3 star（可选扩展：完整 primitive + 关键 semantic）

| token | 值 | 用途 | 禁用场景 |
| --- | --- | --- | --- |
| `--s-bg-canvas` | `#F4F0FF` | 应用背景 | — |
| `--s-bg-surface` / `--s-bg-surface-soft` | `#FFFFFF` / `#FAF8FF` | 卡片 / 侧栏 | — |
| `--s-bg-titlebar` | `#2B1D4E` | 标题栏（深靛蓝） | — |
| `--s-text-primary` / `--s-text-secondary` / `--s-text-muted` | `#2B1D4E` / `#4A3A72` / `#6A5C8E` | 正文 / 次级 / 辅助 | — |
| `--s-text-on-titlebar` | `#F6F2FF` | 标题栏文字 | — |
| `--s-accent` | `#E85D9E` | 装饰/选中 | 禁文本、禁白字底 |
| `--s-accent-deep` | `#B02A6A` | 链接/文本强调 | — |
| `--s-accent-soft` | `#FFD9EA` | 选中浅底/头像渐变 | 不单独作文本色 |
| `--s-accent-2` | `#FFD166` | 星形/主按钮底（配深字 `#2A1030`） | 禁白字 |
| `--s-accent-2-ink` | `#8A6420` | 金色文本 | — |
| `--s-border` / `--s-border-strong` | `#E4DCF8` / `#CFC2EC` | 描边 | — |
| `--s-focus-ring` | `#5B3FB0` | 焦点环（对比度未单独计算，prototype 验证） | — |
| `--s-state-success-bg/-text` | `#E2F4EC` / `#17604C` | 胜利 | — |
| `--s-state-danger-bg/-text` | `#FBE2EC` / `#8E1F4B` | 失败 | — |
| `--s-progress-track` / `--s-progress-fill` | `#F0E9FB` / `linear-gradient(90deg,#E85D9E,#FFB3D2)` | 进度 | — |
| `--s-bg-placeholder` | `#F0E9FB` | 占位块 | — |
| `--s-shadow-window/-card/-dialog` | `rgba(75,50,130,.18/.09/.16)` 系列 | 阴影 | — |

> star 与 miku/gwen 保持**同名语义全覆盖**（26 个 semantic token 全部存在，见 `tokens.json`）。

### 3.4 grok（B 线金发哥特）

| token | 值 | 用途 | 禁用场景 |
| --- | --- | --- | --- |
| `--s-bg-canvas` | `#F6F2EA` | 应用背景（暖象牙） | 不用于文本 |
| `--s-bg-surface` / `--s-bg-surface-soft` | `#FFFFFF` / `#FBF7F0` | 卡片 / 侧栏 | — |
| `--s-bg-titlebar` | `#2C2A26` | 标题栏（炭黑） | — |
| `--s-text-primary` | `#2A2622` | 正文/标题 | — |
| `--s-text-secondary` | `#5A5147` | 次级文字 | — |
| `--s-text-muted` | `#756A5A` | 辅助文字（canvas 4.74:1 / soft 4.96:1） | 不用于关键信息 |
| `--s-text-on-titlebar` | `#F5E9CF` | 标题栏文字（11.89:1） | — |
| `--s-accent` | `#C9A227` | 金色装饰/纹理/发光/进度 | **禁用于正文、禁白字底**；对 canvas 仅 2.17:1，属纯装饰 |
| `--s-accent-deep` | `#7A5E0F` | 链接/主按钮底/焦点环 | — |
| `--s-accent-soft` | `#F2E6C4` | 选中浅底/浅金区块（配深字） | 不单独作文本色 |
| `--s-accent-2` | `#8E2A3C` | 哥特红点缀 | 禁用于正文、禁白字底 |
| `--s-accent-2-ink` | `#7A1F2E` | 次强调文本 | — |
| `--s-border` / `--s-border-strong` | `#E8DFD0` / `#D6C9B4` | 描边/分隔 | — |
| `--s-focus-ring` | `#7A5E0F` | 焦点环 | — |
| `--s-state-success-bg/-text` | `#E4F2E9` / `#1F5238` | 胜利/成功 | — |
| `--s-state-danger-bg/-text` | `#FBE6E9` / `#7A1F2E` | 失败/错误 | — |
| `--s-progress-track` / `--s-progress-fill` | `#F2E9D8` / `linear-gradient(90deg,#C9A227,#F2E6C4)` | 进度 | — |
| `--s-bg-placeholder` | `#F2E9D8` | 占位块 | — |
| `--s-shadow-window/-card/-dialog` | `rgba(122,94,15,.18/.10/.16)` 系列 | 阴影 | — |
| `--c-nav-item-active-bg` | `linear-gradient(120deg, rgba(201,162,39,.3), rgba(242,230,196,.4))` | 选中行底（金柔光） | — |
| `--c-nav-item-active-text` | `#211A08` | 选中行文字（最亮底上 12.80:1） | — |

> grok 与其余皮肤保持同名语义全覆盖（26 个 semantic token，见 `tokens.json`）；金色 `#C9A227` 只承载装饰，所有正文/按钮/标题栏/选中行组合 ≥4.5:1（§10.1）。

### 3.5 dark 承接位（预留，未实现/未验证）

| semantic | miku dark | gwen dark | star dark | grok dark |
| --- | --- | --- | --- | --- |
| `--s-bg-canvas` | `--p-neutral-900` | `--p-neutral-900` | `--p-neutral-900` | `--p-neutral-900` |
| `--s-bg-surface` | `--p-neutral-700` | `--p-neutral-700` | `--p-neutral-700` | `--p-neutral-700` |
| `--s-bg-surface-soft` | `--p-neutral-900` | `--p-neutral-900` | `--p-neutral-900` | `--p-neutral-900` |
| `--s-text-primary` | `--p-neutral-0` | `--p-neutral-0` | `--p-neutral-0` | `--p-neutral-0` |
| `--s-text-muted` | `--p-neutral-300` | `--p-neutral-300` | `--p-neutral-300` | `--p-neutral-300` |
| `--s-border` | `--p-neutral-700` | `--p-neutral-700` | `--p-neutral-700` | `--p-neutral-700` |
| `--s-accent` | `--p-accent-300` | `--p-accent-300` | `--p-accent-300` | `--p-accent-300` |
| `--s-accent-deep` | `--p-accent-300` | `--p-accent-300` | `--p-accent-300` | `--p-accent-300` |
| `--s-bg-titlebar` | `--p-neutral-900` | `--p-neutral-900` | `--p-neutral-900` | `--p-neutral-900` |
| `--s-text-on-titlebar` | `--p-neutral-0` | `--p-neutral-0` | `--p-neutral-0` | `--p-neutral-0` |

> 本轮不实现 dark；上表仅为承接位，**对比度未验证**，实现时必须逐项重算。

---

## 4. Component token（组件级）

| token | 值（跨皮肤一致，除颜色） | 颜色来源 |
| --- | --- | --- |
| `--c-titlebar-height` | `36px` | — |
| `--c-titlebar-bg` / `--c-titlebar-text` | — | `--s-bg-titlebar` / `--s-text-on-titlebar` |
| `--c-nav-item-height` | `40px`（命中区 ≥40px） | — |
| `--c-nav-item-radius` | miku/star `10px`，gwen `10px` | — |
| `--c-nav-item-active-bg` | — | miku `--s-accent-soft` 渐变；gwen `--s-accent-soft`；star `--s-accent`（配深字） |
| `--c-nav-item-active-text` | — | miku `--s-text-primary`；gwen `--s-accent-deep`；star `#120616` |
| `--c-round-btn-size` | `40px`（现状 34px，需改） | 边框 `--s-border-strong`、底 `--s-bg-surface` |
| `--c-card-radius` | 四皮肤固定 `16px` | — |
| `--c-card-padding` | `16px 18px` | — |
| `--c-card-border` / `--c-card-shadow` | `1px --s-border` / `--s-shadow-card` | — |
| `--c-connect-avatar-size` | `50px`（现状 64px 圆形） | 渐变由 `--s-accent-soft → --s-accent` |
| `--c-rank-emblem-size` | `50px` | — |
| `--c-rank-progress-height` | `6px` | 槽 `--s-progress-track`、填充 `--s-progress-fill` |
| `--c-match-row-height` | `44px` | 分隔 `--s-border`（gwen 用虚线） |
| `--c-match-champion-size` | `30px`（列表）/ `40px`（详情） | 占位 `--s-bg-placeholder` |
| `--c-button-height` | 视觉 `32px`，**命中区 ≥40px** | 主按钮底 `--s-accent-deep`、字 `--s-text-on-accent` |
| `--c-input-height` | `36px` | 边框 `--s-border-strong`、底 `--s-bg-surface-soft` |
| `--c-dialog-width` | `min(780px, 92vw)`（**响应式，不是固定值**；现状 `maxWidth 780px; width 92vw`） | 底 `--s-bg-surface`、边框 `--s-border-strong`、阴影 `--s-shadow-dialog` |
| `--c-dialog-grid-columns` | 自适应：`repeat(auto-fill, minmax(48px, 1fr))`（**不写死列数**） | — |
| `--c-dialog-grid` | `5 列`、`gap 10px 8px`、`tile 48px` | 选中描边 `--s-accent-deep` |
| `--c-badge-height` | `20–22px`，圆角 `999px` | 胜利/失败用 `--s-state-*` |
| `--c-empty-padding` | `48px 12px` | 文案 `--s-text-muted` |

---

## 5. 字体 / 字号 / 行高 / 字重

- 字体族：`"Segoe UI Variable", "Segoe UI", "Microsoft YaHei", "微软雅黑", sans-serif`（现状 `styles.css` 为 `"Segoe UI","Microsoft YaHei"`；主题通过 `theme.fontFamilies` 覆盖 `fontFamilyBase`）。
- 禁止外部字体；主题不得改变字体族（保持可读性与体积）。

> 2026-12-11 F-A：下表已改为**实机渲染值**（Fluent v9 + 自定义），旧规格 22/15/13/11/9 已删除（未落地）。正文最小 12px。完整梯度见 `tokens.json` 的 `scale.typography`。

| 角色 | 字号 | 行高 | 字重 | 使用位置 |
| --- | --- | --- | --- | --- |
| 页面/区块标题 | 24px | 32px | 600–800 | 页面标题、首页大标题（Fluent Title / Title3） |
| 弹窗标题 | 20px | 26px | 600–700 | 选择英雄弹窗标题（DialogTitle） |
| 卡片标题 | 18px | 24px | 600–700 | 设置卡片、连接卡标题 |
| 正文 | 14px | 20px | 400–600 | 导航标签（选中 18px）、表单、列表主文案 |
| 次级正文 | 13.3333px | 18px | 400 | Fluent Caption 的次级说明 |
| 辅助 | 12px | 16px | 400–600 | Caption1、标签、时间、状态、徽章 |
| 选中导航标签 | 18px | 24px | 700 | 侧栏选中行（14 × 1.286；4 字单行） |
| 图标 | 20px | — | — | Fluent 线性图标；选中行 CSS 计算值 27px |
| 头像首字 | 24px | 32px | 600 | 无立绘时的首字占位 |

- 数字（KDA、LP、胜率）统一 `font-variant-numeric: tabular-nums`。
- 行高取自 Fluent 组件的实际计算值；自定义字号（18/24）沿用同一比例。

---

## 6. 间距 / 圆角 / 阴影 / 边框

### 6.1 间距（4px 基准）

`2 / 4 / 8 / 12 / 16 / 20 / 24 / 28 / 32 / 40 / 48`；页面级：内容区 `24px 28px`（现状一致）；卡片内 `14–18px`；列表行 `10–12px`；弹窗 `16px`；侧边栏 `10px`（现状）→ 建议 `12px`。

### 6.2 圆角

| 元素 | 值（四皮肤一致） |
| --- | --- |
| 窗口外框 | 16px |
| 卡片 | 16px（固定，不随皮肤） |
| 控件（按钮/输入/小控件） | 10px；小图标块 6px |
| 导航项 | 10px；选中框 12px |
| 徽章/chip | 999px |
| 头像 | 50%（圆）/ 6px（方） |

> 2026-12-11 收敛：全部圆角只保留 **6 / 10 / 12 / 16 / 999** 五级（另有 50% 圆形与 0 方形）；卡片固定 16，不再随皮肤变化。

### 6.3 阴影（禁止用于文本可读性判断）

| token | miku | gwen | star | grok |
| --- | --- | --- | --- | --- |
| `--s-shadow-window` | `0 26px 60px rgba(20,116,108,.18)` | `0 26px 60px rgba(107,74,58,.16)` | `0 26px 60px rgba(75,50,130,.18)` | `0 26px 60px rgba(122,94,15,.18)` |
| `--s-shadow-card` | `0 10px 24px rgba(20,116,108,.08)` | `0 10px 24px rgba(107,74,58,.08)` | `0 10px 24px rgba(75,50,130,.09)` | `0 10px 24px rgba(122,94,15,.10)` |
| `--s-shadow-dialog` | `0 22px 50px rgba(20,116,108,.16)` | `0 22px 50px rgba(107,74,58,.16)` | `0 22px 50px rgba(75,50,130,.16)` | `0 22px 50px rgba(122,94,15,.16)` |

### 6.4 边框

- 默认 `1px`；输入/弹窗外框 `1px --s-border-strong`；焦点环 `2px --s-focus-ring` + `2px` 偏移。
- 列表分隔：miku/star `1px solid`；gwen `1px dashed`（风格板写法）。
- 禁止 2px 以上粗描边用于小控件（窄视口 368px 下尤其）。

---

## 7. 动效

Fluent 动效 token（Context7 已核对 `motionTokens`）：

| token | 值 | 用途 |
| --- | --- | --- |
| `durationUltraFast` | 50ms | 瞬时反馈 |
| `durationFaster` | 100ms | 小图标 |
| `durationFast` | 150ms | 悬停 |
| `durationNormal` | 200ms | 按下/选中 |
| `durationGentle` | 250ms | 徽章/进度 |
| `durationSlow` | 300ms | 弹窗开合/面板 |
| `durationSlower` | 400ms | **皮肤切换过渡** |
| `durationUltraSlow` | 500ms | 仅大范围转场（少用） |
| `curveEasyEase` | `cubic-bezier(0.33,0,0.67,1)` | 默认曲线 |
| `curveLinear` | `cubic-bezier(0,0,1,1)` | 进度条 |

- 触发条件：悬停（150ms）、按下（100–200ms）、选中（200ms）、弹窗开合（300ms）、皮肤切换（400ms，仅背景/边框/阴影过渡，**不改变布局**）。
- 装饰动效（miku 声波条、star 星点闪烁）：单次 ≤300ms、低频、面积 ≤ 卡片 25%；不得循环强闪。
- `prefers-reduced-motion: reduce`：关闭全部装饰动效与皮肤切换过渡，状态变化改为瞬时。
- **时长预算（2026-12-11 收敛）**：所有**交互反馈**（悬停/按下/选中/展开/关闭/跟随者反应）≤400ms；当前集合 200/220/260/300/380ms，曲线仅两条（`--s-ease-out` 与选中框 overshoot `--s-ease-spring`）。**待机环境动效例外**：`followerBreath` 的 4.4s 呼吸循环不是交互反馈，不受 400ms 约束，仍受 reduced-motion 控制。
- 说明：简报建议「动效 300–500ms」，与 Fluent 细粒度 token 冲突时**以 Fluent token 为准**（悬停 150ms 更快更跟手），大转场仍取 300–500ms。

---

### 7.1 折叠态导航

- 折叠（64px）时，导航行以 **Q 版角色（chibi）替代线性图标**，文字隐藏；这是有意的设计选择，不是缺图标。展开态才同时显示图标 + 文字。素材缺失时回退到程序化 SVG 角色，不会出现空白方块。

## 8. 组件规范（状态矩阵）

> 状态：默认 / 悬停 / 按下 / 选中 / 禁用 / 聚焦 / 加载 / 空态 / 错误态。颜色一律引用 §3/§4 token。

### 8.1 标题栏（36px）

- 结构（现状）：左 `SERAPHINE` + `Rust`；右 连接点 + 状态文案 + 最小化/最大化/关闭。
- 底色 `--s-bg-titlebar`；文字 `--s-text-on-titlebar`；下边框 `1px --s-border`（深色标题栏下可省略）。
- 窗口控制按钮：`minWidth 46 / height 36 / radius 0`，悬停底 = 标题栏底色提亮 8%，关闭按钮悬停底 = `--p-danger`（配白字）。
- 连接点：8px 圆点，已连接 `--p-ok`、未连接 `--p-danger`；旁边文案「已连接 · HN1」/「客户端未连接」/「检测中」。
- 聚焦：按钮 `:focus-visible` 用 `--s-focus-ring` 2px 偏移 2px（深色标题栏上改用浅色环 `#F6F2FF`/`#FFF5F8`）。
- 禁止：标题栏不得 sticky、不得出现与内容融合不自然的白条。

### 8.2 侧边栏导航项（Fluent `Tab`）与底部圆钮

| 状态 | 表现 |
| --- | --- |
| 默认 | 文字 `--s-text-secondary`、透明底、图标 16px |
| 悬停 | 底 `--s-bg-surface-soft` 提亮/加深 6%，文字 `--s-text-primary` |
| 按下 | 底再加深 10%，`durationFaster` |
| 选中 | 底 `--c-nav-item-active-bg`、文字 `--c-nav-item-active-text`、字重 700；miku/star 加 1px `--s-border-strong` 内描边 |
| 禁用 | 文字 `--s-text-muted`（0.8 不透明度）、无指针 |
| 聚焦 | 2px `--s-focus-ring` 偏移 2px |
| 加载 | 不适用（导航不加载）；连接态文案「等待英雄联盟客户端」 |
| 空态 | 折叠时仅图标 + `title`；`aria-label` 必填 |
| 错误态 | 不适用 |

- 尺寸：高 40px、左右 padding 10px、图标与文字 gap 10px、圆角 10px。
- 底部圆钮（一键修复/重启）：40×40、圆形、底 `--s-bg-surface`、边框 1px `--s-border-strong`；悬停底提亮；按下缩放 0.98；禁用（`repairBusy`）不透明度 0.5；聚焦环同上；`title`/`aria-label` 必填（现状已有）。
- 底部状态文案（PID/事件/epoch）使用 `--s-text-muted`，`text-overflow: ellipsis`。

### 8.3 卡片（通用）

- 底 `--s-bg-surface`、边框 `1px --s-border`、圆角 `--c-card-radius`、阴影 `--s-shadow-card`、内边距 `16px 18px`。
- 悬停（可点击卡片）：边框升级为 `--s-border-strong`，阴影 +1 档；不可点击卡片无悬停态。
- 加载：骨架块（`--s-bg-placeholder`）或 `Spinner`；错误：卡片内 `MessageBar` 或整卡替换为错误态。
- 空态：居中 `Caption1`（`--s-text-muted`）+ 可选操作按钮。

### 8.4 连接状态卡

- 结构：头像 50px + 名称 + chip 行（等级/大区/PID）+ 右侧两个按钮 + 装饰占位（≤96px）。
- 状态：未连接 → 头像灰（`--s-bg-placeholder`）、名称「未连接」、按钮仅「立即连接」；连接中 → 主按钮 `disabled` + 文案「连接中…」；已连接 → 正常；错误 → 卡片下方错误文案（`friendlyError`）。
- 装饰占位（角色/立绘）仅允许出现在卡片右侧且面积 ≤ 卡片 25%，不得压字。

### 8.5 段位卡（含进度条）

- 结构：徽章 50px + 队列名（`--s-text-muted`）+ 段位（大字）+ LP 行 + 进度条 + 右侧胜率/战绩。
- 进度条：高 6px、圆角 999px、槽 `--s-progress-track`、填充 `--s-progress-fill`；**无数据时不显示进度条**（避免"空进度"误导）。
- 状态：加载 → 骨架；无数据 → 「本赛季暂无数据」；错误 → 文案「读取战绩失败，请稍后重试。」
- 徽章为占位图形（星形/甜点/星徽），不描摹官方段位图标。

### 8.6 对局行

- 结构：`30px 英雄占位` + 主文案（英雄 · 队列）+ 时间 + KDA（tabular-nums）+ 结果徽章；行高 44px。
- 状态：默认底 `--s-bg-surface`；悬停底 `--s-bg-surface-soft`；按下同悬停 + 0.98 缩放；选中（详情打开）左描边 3px `--s-accent-deep`；禁用无；聚焦 2px 环；加载行骨架；空态「没有符合筛选的对局。」；错误「读取对局详情失败，请稍后重试。」
- 结果徽章：胜利 `--s-state-success-*`、失败 `--s-state-danger-*`，**同时有文字**（不只靠颜色）。

### 8.7 按钮（主 / 次 / 危险）

| 状态 | 主 | 次 | 危险 |
| --- | --- | --- | --- |
| 默认 | 底 `--s-accent-deep`、字 `#FFFFFF`（miku/gwen）或底 `--s-accent-2` + 深字（star） | 底 `--s-bg-surface`、边框 `--s-border-strong`、字 `--s-text-secondary` | 底 `--p-danger`、字 `#FFFFFF` |
| 悬停 | 底加深 8% | 底 `--s-bg-surface-soft` | 底加深 8% |
| 按下 | 底加深 14% + 缩放 0.98 | 同上 | 同上 |
| 选中 | 不适用 | 不适用 | 不适用 |
| 禁用 | 不透明度 0.5、无阴影 | 同 | 同 |
| 聚焦 | 2px `--s-focus-ring` 偏移 2px | 同 | 同 |
| 加载 | 文案「处理中…」+ `disabled` | 同 | 同 |
| 空态 | 不适用 | — | — |
| 错误态 | 由外层 `MessageBar` 呈现 | — | — |

- 视觉高 32px，但**命中区必须 ≥40×40**（用 `::before` 扩展或外层 padding 实现）。
- 文案：动词开头（「保存设置」「立即连接」「加载更多」），不写「确定」以外的含糊词（弹窗确定除外）。

### 8.8 输入框 / 搜索框

- 高 36px、圆角 10–12px、边框 `1px --s-border-strong`、底 `--s-bg-surface-soft`、占位 `--s-text-muted`（0.8 不透明度）。
- 状态：悬停边框加深；聚焦 2px `--s-focus-ring`（偏移 0，内描边）；禁用不透明度 0.5；错误态边框 `--p-danger` + 下方 11px 错误文案；加载态右侧 `Spinner`（仅异步搜索）。
- 选择器搜索框必须支持**拼音/别名**（现状 `championAliases.ts` 关键词），并保留「没有匹配项。」与未就绪文案区分。

### 8.9 响应式选择器弹窗（选择英雄 / 召唤师技能）

- 容器：**响应式** `width: min(780px, 92vw)`（现状 `IconPickerDialog.tsx:29` 为 `maxWidth: "780px"; width: "92vw"`，保持不变或等价写法）、`box-sizing: border-box`、圆角 16–18px、内边距 16px；`max-height` 保持现状（网格区 `maxHeight: 340px`）或取 `min(560px, 80vh)`，超出时**网格区滚动**（标题/搜索/底部按钮固定）。
- **不得改为固定 368px 宽**：368 是窄视口不溢出口径（§0.2.1）；固定宽度会把多列英雄网格压进窄框，构成功能回退（现状可容纳 176 个英雄按钮）。
- 结构：标题 + 副标题 + 关闭按钮（28×28，命中区 40）；搜索框 36px；网格**列数自适应** `repeat(auto-fill, minmax(48px, 1fr))`（**不得写死 5 列**）、列/行 gap `8px/10px`、tile 48px（命中区 ≥40）；底部「取消」「确定」。
- 状态：默认 tile 底 `--s-bg-surface-soft` + 边框 `--s-border`；悬停边框 `--s-border-strong`；按下同悬停 + 0.98 缩放；选中 2px `--s-accent-deep` 外描边 + 浅底；禁用 tile 不透明度 0.4；聚焦环同上（2px + 2px 偏移）；加载 → 网格区骨架；空态 → 「没有匹配项。」（有数据但无匹配）或「英雄数据尚未就绪，请稍后重试或重连客户端」/「技能数据尚未就绪，请稍后重试或重连客户端」（数据未就绪）；错误 → 顶部 `MessageBar`。
- 键盘：打开时焦点落在搜索框；`Esc` 关闭；`Enter` 确认；方向键在网格内移动（可选，需保证不破坏 Tab 顺序）。
- 「预览后确认」：选择类弹窗必须先选中再点「确定」，不自动提交。
- **368px 视口验收方法**（与 `docs/test-report.md` §2.3 / §6.4 / 验收项 18–20 的 UIA 边界测量口径一致）：把窗口/视口强制到 `368×700`，用 UIA 读取弹窗与全部按钮的 bounding rect，判定 `LAYOUT_OVERFLOW=NO`（按钮左右边界相对弹窗不越界，现状实测弹窗 324px 宽、176 个按钮左右各内缩 25px）；有数据与空态两种弹窗都要测。整窗 368 低于 `minWidth=960` 属非支持状态，不作为失败项。

### 8.10 徽章 / 标签 / 段位图标

- 徽章：高 20–22px、圆角 999px、字号 12px、字重 700；语义色用 `--s-state-*`。
- 标签（chip）：高 20px、边框 `1px --s-border-strong`、底 `--s-bg-surface-soft`、字 `--s-text-secondary`。
- 段位图标：占位图形（不得描摹官方图标），尺寸 50px（卡片）/ 24px（列表）。

### 8.11 列表分隔与空态

- 分隔：`1px --s-border`（gwen 虚线）；首行无分隔。
- 空态统一：容器 `padding 48px 12px`、居中、`Title3` + `Caption1(--s-text-muted)` + 可选主按钮；文案示例：「等待英雄联盟客户端」「当前筛选没有数据。」「没有更多对局」。

### 8.12 错误提示（中文友好文案规则）

- 规则：① 不展示英文错误码/堆栈/URL；② 技术细节走 `ui_log`（现状 `errors.ts` 已实现）；③ 文案必须给出下一步动作；④ 不用「失败」单独成句；⑤ 统一句式「{对象}{动作}失败，请{下一步}。」。
- 既有文案（保留）：「读取客户端状态失败，请稍后重试。」「读取战绩失败，请稍后重试。」「加载更多失败，请稍后重试。」「获取出装数据失败，请稍后重试。」「请先连接英雄联盟客户端。」「未找到该玩家，请检查名称后重试。」
- 组件：`MessageBar intent="error"` 置于内容区顶部（现状），弹窗内错误置于弹窗顶部。

---

## 9. 装饰层规范

- 允许位置与面积上限：
  - 标题栏：顶部 3px 渐变线（miku/star）或纯色（gwen）；不得覆盖标题栏文字。
  - 侧边栏：无纹理（保持可读）。
  - 连接卡：右侧装饰占位 ≤96px、面积 ≤ 卡片 25%。
  - 段位卡：右侧纹理条 ≤ 卡片宽度 25%，不透明度 ≤ 0.12。
  - 页面背景：仅画布级（应用外框之外）可用渐变/纹理；内容区背景保持纯色或极浅渐变（≤8% 不透明度）。
- 禁止：装饰压住正文；装饰承担语义（不能只靠纹理区分状态）；弹窗内不使用纹理（窄视口 368px 下尤其）。
- 纹理不透明度上限：正文区域内 ≤8%，画布级 ≤15%。
- **装饰面积取舍（2026-12-11 已接受）**：侧栏底图 200×826 + 首页氛围层 878×166 的几何面积约占窗口 33%，超过 30% 目标；评审确认视觉强度低、不压字（对比度最低 5.08:1），选择**只降不透明度**（0.36→0.28，视觉强度约 9.3%）而不缩元素几何，避免改动首页/侧栏布局。
- `backdrop-filter`（**当前未使用**）：若后续引入，仅允许用于弹窗遮罩/大卡片，`blur ≤ 14px`，且必须提供实色降级（`background: rgba(…, 0.92)`）；禁止对整个窗口做 blur。
- 所有插画/立绘/图标：内联 SVG 或 CSS 形状；标注「占位」；**不得使用、描摹或近似还原受版权保护的角色原画**。

---

## 10. 无障碍

### 10.1 对比度（实测，WCAG 2.1 公式，来源 `themes.md`）

| 皮肤 / 组合 | 对比度 | 结论 |
| --- | --- | --- |
| miku 正文 `#0E3B3A` on `#FFFFFF` | 12.31:1 | ✅ |
| miku 辅助 `#4F7A75` on `#F4FFFC` | 4.70:1 | ✅（贴近阈值，见 10.2） |
| miku 强调文本 `#14746C` on `#FFFFFF` | 5.61:1 | ✅ |
| miku 主按钮白字 on `#14746C` | 5.61:1 | ✅ |
| miku 标题栏 `#08312F` on `#39C5BB` | 6.63:1 | ✅ |
| gwen 正文 `#43202B` on `#FFFAFB` | 13.73:1 | ✅ |
| gwen 辅助 `#8A5666` on `#FFFAFB` | 5.64:1 | ✅ |
| gwen 主按钮白字 on `#A8446A` | 5.68:1 | ✅ |
| gwen 标题栏 `#FFF5F8` on `#A8446A` | 5.32:1 | ✅ |
| star 正文 `#2B1D4E` on `#FFFFFF` | 15.12:1 | ✅ |
| star 辅助 `#6A5C8E` on `#FFFFFF` | 5.94:1 | ✅ |
| star 粉文本 `#B02A6A` on `#FFFFFF` | 6.20:1 | ✅ |
| star 金按钮深字 `#2A1030` on `#FFD166` | 11.98:1 | ✅ |
| star 选中导航 `#120616` on `#E85D9E` | 11.68:1 | ✅ |
| grok 正文 `#2A2622` on `#FFFFFF` | 15.01:1 | ✅ |
| grok 辅助 `#756A5A` on `#F6F2EA` | 4.74:1 | ✅（最深底色；soft 上 4.96:1） |
| grok 强调文本 `#7A5E0F` on `#FFFFFF` | 6.11:1 | ✅ |
| grok 主按钮 `#FFF8E1` on `#7A5E0F` | 5.75:1 | ✅ |
| grok 标题栏 `#F5E9CF` on `#2C2A26` | 11.89:1 | ✅ |
| grok 选中导航 `#211A08` on 金柔光叠 `#FBF7F0` | 12.80:1 | ✅ |
| grok 金色装饰 `#C9A227` on `#F6F2EA` | 2.17:1 | 仅装饰（纹理/发光），不承载文本或必需图标 |

- 阈值：正文 ≥4.5:1；大字（≥24px 或 ≥18.66px 粗体）与图标/UI 组件 ≥3:1；非文本装饰（纹理、装饰线）单独说明，不参与可读性判断。
- 禁用组合（已验证不达标，禁止使用）：miku `#39C5BB` 上白字（约 2.1:1）；miku/gwen/star/grok 亮粉/亮金上的白字；gwen 浅粉 `#F2A7B8` 作正文（约 2.4:1，仅装饰）。

### 10.1.1 弹窗遮罩（scrim）

- Fluent v9 的 `DialogSurface` 自带 `.fui-DialogSurface__backdrop`，背景取自主题变量 `--colorBackgroundOverlay`；本项目四套皮肤都基于 `createLightTheme` 的少量覆盖，该变量在自定义浅色主题下解析为透明，实测背景页面亮度不变。
- 修复：`styles.css` 末尾以 `.fui-DialogSurface__backdrop { background-color: rgba(0,0,0,.28) !important; }` 固定遮罩。**`!important` 是必要的**：Fluent 的 backdrop 样式由 Griffel 原子类在运行时注入，加载顺序晚于静态 `styles.css`，且原子类与本规则同为单类特异性；不加 `!important` 会被注入顺序覆盖。该规则只改背景色，不触碰尺寸/定位，368 弹窗不溢出不受影响。
- 遮罩值登记为 `--s-dialog-scrim: rgba(0,0,0,0.28)`（`:root` 共享），规则引用该变量。

### 10.2 风险与修正建议（不改色，仅建议）

- miku `--s-text-muted #4F7A75` 在 `--s-bg-surface-soft #F4FFFC` 上为 4.70:1，贴近 4.5 阈值；若后续把侧栏底色再调浅或加纹理，可能跌破。**建议**：辅助文字在侧栏/卡片上统一使用 `--s-text-secondary #2E5B57`（≈7:1），`--s-text-muted` 仅用于 ≥11px 且非关键信息；如需更稳，可在评审中讨论把 `--p-neutral-500` 下调一档（**未采纳，需评审**）。
- gwen `--p-accent-2 #F2A7B8` 仅作装饰，禁止文本（已在 §3 标注）。

### 10.3 焦点与键盘

- 焦点环：2px `--s-focus-ring`、偏移 2px、圆角跟随组件；`:focus-visible` 触发；深色标题栏上改用浅色环。
- 键盘：`Tab` 顺序 = 标题栏控制 → 侧边栏 → 内容；`TabList` 支持方向键（现状）；弹窗 `Esc` 关闭、焦点不逃逸；选择器打开时焦点在搜索框。
- 不得用 `outline: none` 去掉焦点而不提供替代。

### 10.4 其它

- 触控/点击目标 ≥40×40（导航 40、圆钮 40、tile 48、按钮命中区 40）。
- `prefers-reduced-motion: reduce`：关闭装饰动效与皮肤切换过渡。
- 颜色不单独表达状态：胜利/失败有文字；选中有描边/勾选。

---

## 11. UI 铁律落地清单

| 铁律 | 设计系统中的落地方式 |
| --- | --- |
| 国服术语 | 术语表固化：单双排/灵活组排/极地大乱斗/选择英雄/召唤师技能/已连接；组件文案不得出现外服或英文术语（OP.GG 除外） |
| 别名搜索 | 选择器搜索框必须支持拼音/别名关键词（现状 `championAliases.ts`）；搜索框 token 见 §8.8 |
| 预览后确认 | 选择类弹窗必须「选中 → 确定」，禁止自动提交（§8.9） |
| 368px（正确解读） | **窄视口 368px 不横向溢出** + **首页连接卡 `maxWidth 368`**；选择器弹窗为**响应式宽度**（`min(780px, 92vw)`），不得改为固定 368px。验收方法见 §8.9（UIA 边界测量，`LAYOUT_OVERFLOW=NO`） |
| 不重复入口 | 侧边栏底部仅两个圆钮；首页与「个人信息」不得同时展示段位/对局（**待裁决**，§0.2） |
| 选择器实时回填 | 目录刷新事件后立即回填；未就绪时显示「…数据尚未就绪，请稍后重试或重连客户端」 |
| 友好中文错误 | §8.12 文案规则 + `friendlyError` + `ui_log` |
| 禁白字白底 | 所有文本/按钮组合列入 §10.1；禁用组合显式登记 |
| header 不得 sticky 白条 | 页面 header 一律普通 flex（现状已修）；标题栏风格复用同一 token（§8.1） |
| Tab 切换滚动归零 | 现状 `contentRef.scrollTo({top:0})` 保留；皮肤切换不得影响该行为 |

---

## 12. 主题切换落地方案（文件级，仅方案）

> 目标：运行时可切换、全应用级、不重挂载、持久化、多窗口同步、避免首帧闪白。

1. **`rust/app/src/config.ts`**：在 `ThemeConfig` 增加 `skin: string`（`"miku" | "gwen" | "star"`），默认 `"miku"`；因接口已有索引签名，向后兼容旧配置（缺省时回退 miku）。
2. **`rust/app/src/theme.ts`**：新增 `SKINS` 注册表（id/名称/primitive/semantic/decor）与 `buildTheme(config)` 扩展：
   - 取 `skin` → 选品牌基色（miku `#39C5BB`、gwen `#E8829F`、star `#E85D9E`）→ 复用现有 `brandVariants()` 生成 10–160 色阶 → `createLightTheme` / `createDarkTheme`；
   - 合并皮肤对 Fluent token 的覆盖（§15 映射表）得到 `Theme` 对象；保留现有 `fontFamilyBase` 逻辑；
   - 导出 `skinCssVariables(skin)`（或直接写进 `styles.css`）供外壳使用。
3. **`rust/app/src/styles.css`**：新增 `:root[data-skin="miku"]`（默认，可放 `:root`）、`:root[data-skin="gwen"]`、`:root[data-skin="star"]`、`:root[data-skin="grok"]` 变量块，只覆盖差异项；变量名与 §3/§4 一致。
4. **`rust/app/src/App.tsx` / `OpggWindow.tsx`**：
   - 首帧前读取 `config_get`（或缓存）设置 `document.documentElement.dataset.skin`；`FluentProvider` 继续使用 `buildTheme(config)`；
   - 皮肤切换时只更新 `data-skin` + Provider theme，不卸载页面（保留 `contentRef` 滚动归零逻辑）；
   - 监听 `theme://changed`（由主窗口在 `config_patch` 成功后 emit）以同步 OP.GG 独立窗口。
5. **`rust/app/src/SettingsPage.tsx`**（后续阶段）：新增「主题皮肤」选择（miku/gwen/star/grok），切换即 `config_patch({ theme: { skin } })` 并 emit 事件。
6. **防闪白**：启动时先读配置 → 设置 `data-skin` → 再渲染 React；皮肤切换过渡用 `durationSlower(400ms)` 仅过渡背景/边框/阴影。
7. **粒度**：全应用级（所有页面/弹窗/表格继承）；不做页面级局部皮肤。
8. **验收**：切换皮肤后组件零改动；`data-skin` 变化即全站换肤；重启后保持上次选择。

---

## 13. 与 Fluent UI v9 的映射表

### 13.1 现有 token → 皮肤 semantic（均通过 `FluentProvider` 的 `Theme` 对象覆盖）

| 现有 `tokens.*`（使用次数） | 皮肤 semantic | 覆盖方式 |
| --- | --- | --- |
| `colorNeutralBackground2`（15） | `--s-bg-surface` | Theme 覆盖 |
| `colorNeutralStroke2`（15） | `--s-border` | Theme 覆盖 |
| `colorNeutralForeground3`（14） | `--s-text-muted` | Theme 覆盖 |
| `colorNeutralBackground3`（7） | `--s-bg-placeholder`（头像/图标占位底） | Theme 覆盖 |
| `colorNeutralForeground1`（1） | `--s-text-primary` | Theme 覆盖 |
| `colorBrandStroke1`（5） | `--s-focus-ring` / 选中描边 | Theme 覆盖 |
| `colorBrandBackground2`（1） | `--s-accent-soft` | Theme 覆盖 |
| `colorPaletteGreenBackground3`（1） | `--p-ok`（连接点） | Theme 覆盖 |
| `colorPaletteRedBackground3`（1） | `--p-danger`（未连接点） | Theme 覆盖 |
| `colorPaletteGreenBorder1`（3） | `--s-state-success-text` | Theme 覆盖 |
| `colorPaletteRedBorder1`（3） | `--s-state-danger-text` | Theme 覆盖 |

> 依据（Context7）：`Theme` 是普通对象，可 `{ ...webLightTheme, token: value }` 覆盖任意 token；`makeStyles` 中继续使用 `tokens.*`（不要直接写 CSS 变量）。

### 13.2 必须用 `makeStyles` / CSS 变量覆盖（Theme 无法表达）

| 需求 | 原因 | 落点 |
| --- | --- | --- |
| 标题栏渐变/深色底 | Fluent 无标题栏 token | `styles.css` 变量 + `App.tsx` `titlebar` |
| 侧边栏宽度/折叠 | 布局参数 | `App.tsx` `body` grid |
| 导航选中胶囊的渐变/描边 | `Tab` 选中态由内部样式控制，需 `makeStyles` 覆盖 | `App.tsx` `Tab` 样式类 |
| 卡片圆角/阴影/纹理 | 组件自绘 | 各页 `makeStyles` |
| 进度条条纹/渐变 | 自绘 | 段位卡 |
| 弹窗响应式宽度（`min(780px, 92vw)`） | `DialogSurface` 默认最大宽度不同 | `IconPickerDialog` `surface` |
| 图片占位色 | `AssetImage` 内联样式 | `AssetImage.tsx` |
| 装饰层（渐变/纹理/占位插画） | 非 token | `styles.css` + 组件内 SVG |

### 13.3 BrandVariants 生成

- 输入：皮肤品牌基色（miku `#39C5BB` / gwen `#E8829F` / star `#E85D9E`）。
- 复用现有 `brandVariants()`（`mix` 权重 0.85→0.95，键 10–160），生成后交给 `createLightTheme` / `createDarkTheme`。
- **未核实**：生成色阶下 `colorBrandForeground1`、`colorBrandBackground1` 等与白字的对比度需在 prototype 阶段逐皮肤实测；若不足，改为用 `--s-accent-deep` 显式覆盖 `colorBrandBackground1` / `colorBrandForeground1`。
- 参考（Context7）：`teamsDark` 中 `colorNeutralForeground3 → grey[68] (#adadad)`，dark 皮肤可沿用类似中性映射。

---

## 14. 下一阶段（prototype-shell）验收基线

逐条可检查：

1. 标题栏高 36px；窗口控制按钮 46×36；连接点 8px + 文案。
2. 侧边栏导航项高 40px、图标 16px、选中态用皮肤 token；折叠态仅图标 + `title`/`aria-label`。
3. 底部两个圆钮 40×40（现状 34px 需改），命中区 ≥40px，`title`/`aria-label` 保留。
4. 内容区 padding `24px 28px`；切 Tab 后 `scrollTop === 0`。
5. 页面 header 非 sticky、无白条；标题栏风格与页面 header 一致（同一 token 体系）。
6. 连接卡：头像、名称、chip、按钮、装饰占位 ≤96px 且面积 ≤25%。
7. 段位卡：徽章 50px、段位、LP、进度条（无数据不显示）、胜率/战绩。
8. 对局行：行高 44px、英雄占位 30px、KDA tabular-nums、结果徽章带文字。
9. 弹窗：响应式宽度 `min(780px, 92vw)`、网格列数自适应（`auto-fill minmax(48px,1fr)`，不写死列数）、tile 48px、搜索框支持拼音/别名、空态区分「没有匹配项。」与「数据尚未就绪」；**368px 视口下不横向溢出**（UIA 边界测量 `LAYOUT_OVERFLOW=NO`，有数据与空态都测）。
10. 按钮命中区 ≥40×40；禁用/加载/聚焦态齐全；焦点环 2px + 2px 偏移。
11. 所有文本/按钮组合对比度 ≥4.5:1（正文）与 ≥3:1（图标/UI），无白字白底。
12. 无 `position: sticky`；无外部图片/字体/网络资源；立绘为内联 SVG 占位并标注。
13. 皮肤切换：仅改 `data-skin` + Provider theme，组件零改动；切换后上述 1–12 仍成立。
14. `prefers-reduced-motion` 下无装饰动效；装饰纹理不透明度 ≤8%（内容区）。
15. 错误文案符合 §8.12；技术细节仅进 `ui_log`。
16. 术语表（国服）无外服/英文术语。

---

## 15. 未核实与待用户裁决

### 15.1 未核实（Context7/联网受限）

- Fluent UI v9 文档在 Context7 无 v9 专属索引，返回的是当前官方文档；`createLightTheme/createDarkTheme/BrandVariants/motionTokens/tokens.*` 已按该文档核对，但**未在本地实际运行验证**（本阶段不写代码）。
- 四套皮肤生成的 `BrandVariants` 色阶与白字对比度未逐一实测；其中主按钮、徽章、链接、开关、选中指示器已由 `theme.test.ts` 全皮肤断言 ≥4.5:1（§13.3）。
- dark 承接位（§3.5）对比度未计算。
- 官方色卡：Crypton 一手规范未抓取；Riot 皮肤官方 HEX 未公布；`themes.md` 色值为人工近似。

### 15.2 待用户裁决

1. **侧边栏宽度**：保持现状 128/64px，还是统一为 200px（风格板按 200px 绘制）。
2. **首页信息架构**：段位/对局留在「个人信息」（首页只做连接卡+快捷入口），还是移到首页并从个人信息移除（铁律「不重复入口」）。
3. **深色**：本轮不实现；是否在下一阶段或更晚补齐 dark 皮肤。
4. **正式立绘/图标素材方案**：授权素材、原创绘制或继续抽象占位（当前全部为占位，且禁止描摹受版权保护原画）。
5. **star 是否保留**：作为可选扩展皮肤继续投入，还是仅保留 token 位。
6. **miku 辅助文字色**：是否按 §10.2 建议在侧栏/卡片改用 `--s-text-secondary`。

---

## 16. `tokens.json` 说明

- 字段与本文一致：`scale`（spacing/radius/shadow/border/typography/motion）、`skins.<id>.primitive|semantic|component|decor`、每项含 `value` 与 `ref`（指向 primitive 时用 `{primitive.xxx}` 语法）、`dark`（预留承接位）、`meta`（来源/置信度）。
- `auxiliary` 字段收录风格板辅助色（标注 `board-only`，需评审确认）。
- 下一阶段可直接 `import`/读取该 JSON 生成 CSS 变量与 `Theme` 覆盖对象。

---

## 11. 2026-12-11 二轮 UI 调整（用户逐条确认）

### 11.1 侧栏悬停 / 选中（A）

- **hover**：圆角 10px、只叠一层 `--s-nav-hover` 微亮底色（`rgba(0,0,0,.045)`）、**`box-shadow: none`**；Fluent 自带的悬停底色被覆盖，避免与选中态混淆。
- **selected**：圆角 12px、单层柔光 `0 6px 16px -10px var(--s-sidebar-glow)`；原先的第二层 `0 0 22px` 大光晕已删除（80px 行高下曾读作胶囊）。
- 守卫：`check-sidebar-contrast.mjs` 断言 hover 规则含 `box-shadow: none` 且全表无 `0 0 22px`；运行时 hover 实测 `boxShadow: none`、`borderRadius: 10px`。

### 11.2 设置页响应式（B）

- 网格：`repeat(auto-fill, minmax(320px, 1fr))`、gap 16px；页面 `max-width: 1100px` 居中；`≤959px` 显式单列。
- 实测列数（卡片起点去重）：1134→2、960→2、768→1、368→1；`overflow-x: hidden` 防止窄视口出现内部横向滚动条。
- 卡片高度自适应、内容不再写死 `maxWidth: 368`。

### 11.3 设置分区与固定默认（C）

- **常规**：启动时检查更新 / 关闭窗口时最小化到托盘 / 客户端轮询间隔 / 英雄联盟安装目录。
- **外观（4 项）**：DPI 缩放 / **主题**（miku・gwen・star・grok 四选一，即时生效并持久化）/ 主题立绘 / 字体。
  - 「主题皮肤」与「主题模式（深/浅）」两个重复/多余入口已删除：**「主题」就是角色主题选择**。`themeMode` 字段保留兼容，UI 不暴露，行为维持浅色（浅色实现，不做深色）。
- **对局信息**：英雄选择时显示 OP.GG / OP.GG 窗口置顶。其余字段固定默认：显示段位=开、对局过滤=全队列、保留对局信息（20 场上限）、ARAM 自动更新=开、ARAM 数据源=官方、OP.GG 默认=all/all/all。
  - 运行期由 `seraphine-core::config::apply_runtime_locks` 在 `snapshot`/`peek`/命令返回值上强制，**不写回磁盘**：旧配置字段保留，磁盘值不被改写。
- **软件更新**：整块保留（含手动「检查更新」）。
- 网络与代理、对局筛选、OP.GG 默认值三块移除；网络代理字段保留但运行期锁定 `false`/空，文档提示用户自行开启系统或代理程序。
- **动画效果**删除：`animationMode` 默认 **always**（产品决策），`data-motion` 恒为 `full`，不随系统 `prefers-reduced-motion` 关闭；`motion.ts` 的解析函数保留兼容旧配置。

### 11.4 整窗背景 v1（D，待用户看效果）

- 每皮肤一张整窗背景（miku：`skins/miku/follower-idle.png`；gwen：`gwen-hero.jpg`；star：`star-hero.jpg`；grok：`skins/grok/follower-idle.png`），`sidebar_asset` 读取。
- 层级：背景图（`opacity .55` + blur 18px）→ `--s-window-bg-scrim`（canvas 色渐变）→ 内容。`≤959px` 媒体查询隐藏背景层；「主题立绘」关闭时不加载（关闭立绘零读保持）。
- 卡片半透明磨砂：`--s-surface-glass`（82% surface）+ `backdrop-filter: blur(10px)`；弹窗/列表行保持实色。
- 对比度最坏情况（背景图全黑像素、scrim 底端 0.55、卡片 82%）：四皮肤正文 11.06–13.53、次级 6.86–8.78、页面标题 6.40–7.50、标题栏 7.94–9.42、主按钮 5.61–11.98，全部 ≥4.5。
- 首字占位字色从 `--s-text-muted` 提到 `--s-text-secondary`，避免磨砂底上踩线。

### 11.5 首页连接卡状态（E）

- 右侧状态文本删除；左侧 rows 在「进程 PID / 事件」后新增「状态：已连接 · HN1 / 客户端未连接」一行；卡片高度仅微增（多一行 6px gap），右侧只保留立绘与两个按钮。

### 11.6 侧栏底部（F）

- 白色面板底删除；两个 40×40 圆钮改为 ghost：透明底 + `1px var(--s-border-strong)` 弱边框 + `--s-text-secondary` 图标，hover 用 `--s-bg-surface-soft`。
- 底部状态文字改为 `--s-text-muted`（Caption1 12px），折叠态隐藏；折叠时按钮垂直排列，风格一致。
