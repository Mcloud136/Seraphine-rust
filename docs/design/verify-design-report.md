# verify-design 独立验收报告（prototype-shell 第一轮）

- 验收日期：2026-12-09
- 被测对象：工作区未提交的「UI 重设计第一轮（外壳 + 首页 + 可切换角色主题皮肤）」实现
- 基线：已发布 2.0.7（HEAD `33cc6c5`）；本轮改动未提交
- 验收方式：真实 Tauri 实例（临时 identifier `com.seraphine.desktop.verifydesign`，隔离 `LOCALAPPDATA`）+ WebView2 CDP（DOM/计算样式/截图）+ Win32 窗口度量 + 屏幕抓取
- 环境：Windows 10.0.26200 x64；cargo 1.100.0；Node v24.22.1；Vite 6.4.6；Vitest 5.1.2
- 截图目录：`C:\Users\Administrator\AppData\Local\Temp\seraphine-verify\shots\`（系统临时目录，**未入库**）
  - 截图含用户召唤师名与对局内其他玩家昵称，本报告不转录任何账号信息。

---

## 一、结论与范围

**结论：有条件通过（PASS with conditions）。** 外壳/导航/首页/三套皮肤/立绘/368px 弹窗/回归项全部通过；**存在 3 项违反验收基线的缺陷**（主按钮对比度 < 4.5:1、皮肤强调色不生效、冷启动白闪）。

| 编号 | 检查项 | 结论 |
|---|---|---|
| A | 构建与测试 | 通过 |
| B | 外壳与布局（侧栏/导航/圆钮/sticky/白条/白字白底） | 通过 |
| C | 三套皮肤（切换/持久化/强调色/OP.GG 同步） | 部分通过（强调色失败；OP.GG 独立窗口未验证） |
| D | 对比度 ≥4.5:1 | **失败**（主按钮 1.95–3.59:1） |
| E | 368px 视口（有数据 + 空态） | 通过 |
| F | 回归（选择器/分页/各页面/滚动归零/对局行跳转） | 通过（分页本轮无法复现，标未验证） |
| G | 素材（立绘/占位/开关/缺失回退） | 通过 |
| H | 首帧防闪白 | **失败**（3 次冷启动中 2 次出现 58–210ms 近全白帧） |

### 本轮未修改源码

`git status --porcelain` 验收前后一致（12 个 M 文件 + 7 个未跟踪路径），未产生任何源码改动。

> **副作用披露**：执行 `npm run build` 会清空 `rust/app/dist/`，其中 prototype 阶段生成的 `shot.html` 与 `shot-miku/gwen/star.png` 被本次构建清除。`dist/` 已被 `.gitignore` 忽略，且可由 `npm run build` 重新生成；如需该桩页面需由实现方重新提供。

---

## 二、A. 构建与测试

| 检查 | 命令 | 结果 |
|---|---|---|
| 单元测试 | `npm test`（rust/app） | **通过**：4 files / **20 passed**（assetCache 5、mergePage 4、format 8、theme 3） |
| 类型检查 | `npx tsc --noEmit` | **通过**：exit 0，无输出 |
| 生产构建 | `npm run build` | **通过**：exit 0，`dist/assets/index-*.js` 696.28 kB（Vite 提示 >500 kB 分包警告，非错误） |
| Rust 构建 | `cargo build`（src-tauri） | **通过**：debug 构建成功（为并行实例曾用 `TAURI_CONFIG` 覆盖 identifier，验收后已还原默认构建） |

---

## 三、B. 外壳与布局（DOM + 计算样式实测）

窗口 1096×754，skin=miku，连接态。

| 指标 | 期望 | 实测 | 结论 |
|---|---|---|---|
| 侧边栏宽（展开） | 200px | `nav` rect x=0 y=36 **w=200** h=718；`main` x=200 w=896 | 通过 |
| 侧边栏宽（折叠） | 64px | 点击「收起导航」后 `nav` **w=64**；`main` w=1032 | 通过 |
| 导航项数 | 8，无「个人信息」 | **8** 项：首页/搜索信息/对局信息/游戏功能/OP.GG/云顶之弈/辅助工具/设置 | 通过 |
| 导航项高度 | ≥40px | 8 项全部 **h=40**（展开 w=179，折叠 w=43） | 通过 |
| 底部两个圆钮 | 40×40 | 「一键修复客户端」「重启客户端」均 **40×40**，border-radius 10000px | 通过 |
| 折叠钮 | 40×40 | 「收起导航」/「展开导航」均 **40×40** | 通过 |
| sticky 白条 | 无 | 全文档 `position:sticky` 元素 **0 个**（`fixed` 2 个为 Fluent 弹层容器） | 通过 |
| 标题栏白条 | 无 | titlebar 1096×36，`background-color: rgba(0,0,0,0)`、`background-image: none`，仅 `border-bottom: 1px solid rgb(207,237,233)` | 通过 |
| 白字白底 | 无 | 逐皮肤扫描全部可见文本节点：**0 处**（miku/gwen/star 均 0） | 通过 |
| Tab 切换滚动归零 | 归零 | 设置页滚到 `scrollTop=1284` → 切到首页后 **scrollTop=0** | 通过 |

**观察（不判失败）**

1. 导航项可访问名重复：`aria-label` 缺省时 `textContent` 为「搜索信息搜索信息」。原因是 Fluent v9 `Tab` 额外渲染 `.fui-Tab__content--reserved-space`（`visibility:hidden`，但无 `aria-hidden`）。视觉无影响，读屏/UIA 会重复朗读；**非本轮引入**（2.0.7 基线同样结构）。
2. `--s-bg-titlebar` / `--s-text-on-titlebar` 在三套皮肤中均有定义，但**没有任何组件引用**（`grep` 仅命中 styles.css 定义处），标题栏实际使用画布色。当前不产生白条，但皮肤标题栏底色设计未落地。

---

## 四、C. 三套皮肤

### C.1 切换与持久化

| 检查 | 方法 | 结果 |
|---|---|---|
| 设置页可切三套皮肤 | 真实 UI：设置 →「主题皮肤」下拉 → 选「咖啡甜心 格温」→ 保存设置 | 通过：`documentElement.dataset.skin` 由 `miku` → `gwen`，提示「设置已保存」 |
| 切到 star | 同上 | 通过：`data-skin=star`，画布 `rgb(244,240,255)` |
| 重启后保持 | 切换 star → 停止实例 → 重启 | **通过**：重启后 `data-skin=star`、`localStorage['seraphine.skin']=star`、画布 `rgb(244,240,255)` |
| 旧配置兼容 | 用户真实配置无 `skin`/`showArt` 字段 | 通过：回退 miku + 立绘开启（`resolveSkin` + `default_theme_skin`） |

### C.2 背景色 / 文字色 / 强调色实际值

| 变量 | miku | gwen | star |
|---|---|---|---|
| `--s-bg-canvas` | `#edfbf8` | `#fff6ec` | `#f4f0ff` |
| `--s-bg-surface` | `#ffffff` | `#fffdf9` | `#ffffff` |
| `--s-text-primary` | `#0e3b3a` | `#3b2a22` | `#2b1d4e` |
| `--s-text-secondary` | `#2e5b57` | `#5a4336` | `#4a3a72` |
| `--s-text-muted` | `#4f7a75` | `#6b5346` | `#6a5c8e` |
| `--s-accent` | `#39c5bb` | `#b25e7a` | `#e85d9e` |
| 导航激活背景 | 渐变 `rgba(57,197,187,.28)→rgba(143,240,230,.36)` | `#f7e3e8` | `#e85d9e` |
| **主按钮实际背景** | **`rgb(31,171,180)`** | **`rgb(31,171,180)`** | **`rgb(31,171,180)`** |
| **导航激活图标实际色** | `rgb(31,171,180)` | `rgb(31,171,180)` | `rgb(31,171,180)` |

> 皮肤切换后画布/卡片/文字/边框/导航激活背景均按皮肤变化；**强调色（主按钮、导航图标、品牌描边）三套皮肤完全相同**，见缺陷 D1。

### C.3 OP.GG 独立窗口同步

**未验证。** OP.GG 窗口仅在 `ChampSelect` 阶段且 `auto_show_opgg=true` 时由 `show_opgg_window()` 创建（`main.rs:1078-1099`、`1142-1148`），无独立命令入口；本次验收不进入英雄选择阶段（不得干扰用户对局）。

静态证据：`OpggWindow.tsx` 监听 `config://changed` → `config_get` → `setConfig` → `applySkin(resolveSkin(config))`，与主窗口一致；主窗口保存设置时 Rust 侧 `app.emit("config://changed")`（`main.rs:246`）。机制上应可同步，但**未经实机验证**。

---

## 五、D. 对比度（实测，判定 ≥4.5:1）

扫描口径：遍历全部可见文本节点，取 `color` 与逐层向上合成的实际背景色，按 WCAG 相对亮度计算。

| 皮肤 | 文本节点 | 最低对比度 | 低于 4.5:1 的项 | 白字白底 |
|---|---|---|---|---|
| miku（默认主题色） | 38 | **2.78:1** | 主按钮「重新连接」白字 / `rgb(31,171,180)` | 0 |
| gwen（默认主题色） | 38 | **2.78:1** | 同上 | 0 |
| star（默认主题色） | 38 | **2.78:1** | 同上 | 0 |
| miku（皮肤品牌色生效） | 38 | **1.95:1** | 主按钮白字 / `rgb(81,204,195)` | 0 |
| gwen（皮肤品牌色生效） | 38 | **3.59:1** | 主按钮白字 / `rgb(187,113,138)` | 0 |
| star（皮肤品牌色生效） | 38 | **2.83:1** | 主按钮白字 / `rgb(235,112,170)` | 0 |

正文/次级文本实测（均达标）：

| 组合 | miku | gwen | star |
|---|---|---|---|
| 正文 `colorNeutralForeground1` / 画布 | 11.58:1 | 12.75:1 | 13.51:1 |
| 次级 `--s-text-secondary` / 画布 | 7.18:1 | 6.66:1 | 5.31:1 |
| 次要按钮「断开连接」 | — | — | 15.12:1 |

**结论：失败。** 主按钮（白字 + 品牌色）在任何皮肤/任何主题色状态下均 < 4.5:1（1.95–3.59:1）。详见缺陷 D2。

---

## 六、E. 368px 视口（弹窗响应式）

方法：Win32 `SetWindowPos` 将实例窗口强制为 **368×700**（低于 `minWidth=960`，与 `docs/test-report.md` §2.3/§6.4 口径一致），页面视口实测 352×691；用 DOM 边界矩形相对 `DialogSurface` 计算 `overflowLeft/Right` 与 `LAYOUT_OVERFLOW`。

| 场景 | 弹窗宽 | 按钮数 | overflowLeft | overflowRight | LAYOUT_OVERFLOW | 结论 |
|---|---|---|---|---|---|---|
| 英雄选择器（有数据） | **323.8px** | 174 项 + 确定/取消 = **176** | 30 | 45 | **NO** | 通过 |
| 技能选择器（有数据） | **323.8px** | 11 项 + 确定/取消 = **13** | 30 | 30 | **NO** | 通过 |
| 英雄选择器（空 catalog） | **323.8px** | 0 项 + 2 | 25 | 25 | **NO** | 通过 |
| 技能选择器（空 catalog） | **323.8px** | 0 项 + 2 | 25 | 25 | **NO** | 通过 |

- 弹窗宽度与基线（324px）一致；`IconPickerDialog` 样式为 `maxWidth: 780px; width: 92vw`，等效 `min(780px, 92vw)`。
- 空态文案为友好中文：英雄「英雄数据尚未就绪，请稍后重试或重连客户端」、技能「技能数据尚未就绪，请稍后重试或重连客户端」。
- 空态复现方式：清空隔离 catalog（`{}` + 只读）后重启实例；测完已恢复（用户真实 catalog 全程未改动，1,001,899 B / 1,014,853 B）。

---

## 七、F. 回归（不得被本轮改坏）

| 检查 | 方法 | 结果 |
|---|---|---|
| 英雄选择器 · 别名搜索 | 输入 `js` | 通过：8 项命中，含「无极剑圣 #11」「虚空恐惧 #31」「炼金术士 #27」等拼音缩写 |
| 英雄选择器 · 空态 | 输入 `zzzz不存在` | 通过：0 项 + 「没有匹配项。」 |
| 选择器 · 预览后确认 | 选「黑暗之女」→ 出现 chip 预览 → 点「确定」 | 通过：弹窗关闭，名单出现「黑暗之女」；点「取消」则不写入 |
| 搜索信息 · 分页 20→40→60 | 实机账号仅 1 场对局 | **未验证**（本轮无法复现）。`SearchPage.tsx` 本轮**未修改**（不在 `git status` 修改列表），上一轮已在真实客户端验证 20→40→耗尽 |
| 对局行跳转 | 首页点击对局行 | 通过：选中页签变为「搜索信息」，按本人 puuid 发起搜索，**该局详情面板展开**（对局记录 1 条 + 详情内 10 名玩家） |
| 对局信息 | 切页 | 通过：渲染「等待英雄选择或对局」空态，无报错 |
| 游戏功能 | 切页 | 通过：完整表单渲染，含「修复客户端」侧栏圆钮（`aria-label` 存在；未点击，避免 UAC/写操作） |
| OP.GG | 切页 | 通过：渲染「OP.GG 榜单」，数据版本 16.23，当前筛选「当前筛选没有数据。」（无报错） |
| 云顶之弈 | 切页 | 通过：渲染「暂无 TFT 战绩」空态 |
| 辅助工具 | 切页 | 通过：完整渲染 |
| 设置页 · Mica 开关 | 关闭 → 保存 → 开启 → 保存 | 通过：状态切换生效，提示「设置已保存」，`set_mica` 调用无错误 |
| Tab 切换滚动归零 | 见 B | 通过 |

---

## 八、G. 素材

| 检查 | 方法 | 结果 |
|---|---|---|
| gwen 立绘显示 | skin=gwen，首页连接卡 `[aria-label="主题立绘"]` | 通过：`<img>` 加载成功（`data:image/jpeg`，naturalWidth 1215×naturalHeight 717，complete=true），无 SVG 占位 |
| star 立绘显示 | skin=star | 通过：同上（naturalWidth 1215×717） |
| miku 回退占位 | skin=miku（缓存无 `miku-hero.png`） | 通过：`hasImg=false`、`hasSvg=true`（抽象占位），**UI 无任何错误提示** |
| 「关闭主题立绘」开关 | 设置 →「主题立绘」关 → 保存 | 通过：占位 SVG 显示（`hasImg=false`）；再开启保存后恢复图片 |
| 缓存缺失安静回退 | 将隔离缓存 `gwen-hero.jpg` 移走 → 切 gwen | 通过：显示占位、**无错误横幅**；测后已恢复（223,387 B） |
| 缓存文件 | `%LOCALAPPDATA%\Seraphine\app\theme-assets` | `gwen-hero.jpg` 223,387 B、`star-hero.jpg` 174,410 B（与声明一致）、`manifest.json` 1,304 B |

**已知差异确认（不算失败）**

- miku 无立绘 → 抽象占位，行为符合预期；
- 图标仍为 Fluent 图标：`package.json` 无 `react-icons` 依赖；
- 段位徽章未接线：`themeArtLoader.ts` 的 `ART_FILES` 仅定义 `hero`，`emblem` 未提供文件；
- 深色主题未实现：`buildTheme` 在 dark 分支不套用 `skin.light`。

---

## 九、H. 首帧防闪白

方法：冷启动（先结束实例再启动），**真实屏幕抓取**（`CopyFromScreen` 采样窗口矩形 20×20 网格），共 3 次冷启动（2 次 Mica 开启、1 次 Mica 关闭）。

| 场景 | 首帧表现 | 结论 |
|---|---|---|
| Mica **关闭**（第 3 次） | 帧 0–2（**70ms / 170ms / 210ms**）均值 `(255,251,249)`、**white=0.975**（近乎全白）；帧 3（262ms）起为应用界面 | **失败** |
| Mica **开启**（第 2 次） | 帧 0–1（**58ms 起**）均值 `(254,254,254)`、**white=0.961**；帧 2 起为应用界面 | **失败** |
| Mica **开启**（第 1 次） | 全程 50 帧（52ms–约 2.5s）**无近全白帧**；首帧即为 Mica 背景（均值 `(201,232,221)`，white=0） | 通过 |

**结论：失败（可复现）。** 3 次冷启动中有 2 次观察到 58–210ms 的近乎全白帧；Mica 开启并不必然消除白闪（窗口创建与 Mica 应用的时序决定了是否先露出白底）。

**根因（静态核对）**

- `styles.css`：`body { background: transparent }`，`html/body/#root` 仅设置高度与 `overflow`，**无背景色**；
- 画布色 `--s-bg-canvas` 由 React 挂载后通过内联 `style` 写入 `styles.root`；
- `index.html` 内联脚本只设置 `documentElement.dataset.skin`，**未设置任何背景色**，因此在 React 挂载前 `#root` 为空、页面透明，露出 WebView 默认白底。

**影响**：冷启动时可能出现约 60–190ms 的白闪，Mica 开启时亦可复现（2/3 次）。

**证据**：`shots/screen-00.png`～`screen-02.png`（Mica 关闭，白帧）、`shots/micaon-00.png`～`micaon-01.png`（Mica 开启，白帧）；Mica 开启且未出现白闪的那次仅保留数值日志（截图已被后续运行覆盖）。

**测量局限**：屏幕抓取依赖窗口置顶时序，且 `Page.captureScreenshot` 默认以白底合成页面，因此 CDP 截图不作为白闪判据，仅采用真实屏幕抓取结果。

---

## 十、缺陷清单

### D1（失败，阻断 D/C 验收）皮肤强调色不生效

- **复现**：使用默认或旧配置（`theme.themeColor = "#ff009faa"`，即 `default_theme_color()` 的值），在设置页依次切换 miku / gwen / star 并保存。
- **期望**：主按钮、导航图标、品牌描边随皮肤品牌色变化（miku `#39C5BB` / gwen `#B25E7A` / star `#E85D9E`）。
- **实际**：三套皮肤主按钮背景恒为 `rgb(31,171,180)`、导航激活图标同色；皮肤 `brand` 字段从未被使用。
- **原因**：`theme.ts` 中 `const brand = custom && custom !== DEFAULT_THEME_COLOR ? custom : skin.brand;`，而 `DEFAULT_THEME_COLOR = "#009faa"` 与实际默认值 `"#ff009faa"`（8 位含 alpha）**不相等**，因此永远走 custom 分支；`parseColor` 截掉 alpha 后得到 `#009faa`。
- **影响**：皮肤切换只改变背景/文字/边框，不改变强调色；视觉上三套皮肤的品牌识别被削弱。
- **是否阻断验收**：是（C「记录背景色/强调色实际值」与 D 按钮对比度均受影响）。

### D2（失败）主按钮文字对比度 < 4.5:1

- **复现**：任意皮肤，首页「重新连接」按钮（`appearance="primary"`）。
- **期望**：白字对品牌背景 ≥ 4.5:1。
- **实际**：默认主题色 2.78:1；皮肤品牌色生效时 miku 1.95:1 / gwen 3.59:1 / star 2.83:1。
- **影响**：主操作按钮可读性不足。
- **是否阻断验收**：是（D 项明确要求按钮组合 ≥4.5:1）。

### D3（失败）冷启动白闪

- **复现**：完全退出应用 → 重新启动（3 次冷启动中 2 次复现）。
- **期望**：首帧不出现白色闪烁。
- **实际**：启动后 58ms–210ms 出现 2–3 帧近乎全白（white=0.961–0.975），随后才绘制皮肤界面；Mica 开启时同样可复现。
- **原因**：见第九节根因。
- **是否阻断验收**：是（H 项要求首帧无闪白）。

### D4（观察，低危）激活态导航图标与激活背景同色系

- **复现**：star 皮肤，鼠标移开状态下观察选中的导航项。
- **实际**：图标 `rgb(235,112,170)` 与背景 `rgb(232,93,158)` 对比约 1.1:1；gwen 图标 `rgb(187,113,138)` 对 `#f7e3e8` 为 2.93:1。
- **影响**：激活项图标几乎不可见（star 最明显）。
- **是否阻断验收**：否（图标非文本，D 项未覆盖），但建议修复。

### D5（观察）标题栏皮肤变量未使用

`--s-bg-titlebar` / `--s-text-on-titlebar` 在三套皮肤中定义但无组件引用，标题栏无皮肤底色。当前不产生白条。

### D6（观察，非本轮引入）导航项可访问名重复

Fluent `Tab` 的 `.fui-Tab__content--reserved-space` 未加 `aria-hidden`，读屏/UIA 名称为「搜索信息搜索信息」。2.0.7 基线已存在。

---

## 十一、覆盖缺口与后续建议

| 未验证项 | 原因 | 建议补充检查 |
|---|---|---|
| OP.GG 独立窗口皮肤同步 | 窗口仅在 ChampSelect 阶段创建，本次不进入该阶段 | 在真实英雄选择阶段打开 OP.GG 窗口，主窗口切换皮肤后确认其跟随 |
| 搜索信息分页 20→40→60 | 实机账号仅 1 场对局；`SearchPage.tsx` 本轮未改动 | 用有多场对局的账号验证，或在 SGP 正常时复测 |
| 对局行「定位」是否滚动到可见区 | 已确认详情面板展开与行高亮，未测滚动位置 | 对局数较多时确认目标行在可视区内 |
| 真实客户端下的 Mica + 皮肤组合观感 | 本次使用隔离配置（Mica 开/关各测一次） | 在用户默认配置下复测首帧 |
| 安装/升级路径 | 本轮不打包、不安装 | 发布前按既有发布验收流程执行 |

---

## 十二、验收方法与证据索引

- 测试实例：临时 identifier `com.seraphine.desktop.verifydesign`（`TAURI_CONFIG` 构建期覆盖，未改仓库 `tauri.conf.json`）；隔离 `LOCALAPPDATA=%TEMP%\seraphine-verify\local`，配置中**全部写操作开关关闭**（自动接受/禁用/选用/设置技能/保留对局信息/自动显示 OP.GG 均为 false），避免对用户客户端产生任何写操作。
- 取证通道：WebView2 CDP（`--remote-debugging-port=9333`，经 `additionalBrowserArgs` 注入）、Win32 `SetWindowPos`/`GetWindowRect`、屏幕抓取 `CopyFromScreen`。
- 未触碰：用户安装版 `seraphine-app.exe`（PID 37912）、`LeagueClientUx.exe`（PID 32856）全程保持运行，未 kill / 未重启 / 未关闭。
- 验收结束后：已停止自建实例、已还原默认 identifier 的 debug 构建、已清理 `rust/app/dist/` 中的临时桩文件。
- 关键截图（临时目录）：
  - `01-miku-disconnected.png`、`home-gwen.png`、`home-star.png`、`home-star-skinbrand.png`
  - `sidebar-collapsed.png`、`search-after-match-click.png`、`search-state.png`
  - `368-champion-dialog.png`、`368-spell-dialog.png`、`368-champion-empty-catalog.png`、`368-spell-empty-catalog.png`
  - `art-off.png`、`gwen-missing-art.png`
  - `screen-00.png`～`screen-05.png`（Mica 开启冷启动）、`cold2-00.png`～`cold2-05.png`（白帧）

---

# 十三、修正轮复测（F1–F9，2026-12-09 第二轮）

## 13.1 范围与方法

- 复测对象：修正轮（工作区未提交改动，含 `SearchPage.tsx`、`theme.ts`、`styles.css`、`index.html`、`main.rs`、`SettingsPage.tsx` 等）。
- 测试实例：临时 identifier `com.seraphine.desktop.verifydesign` + 隔离 `LOCALAPPDATA=%TEMP%\seraphine-verify\local`（写操作开关全关）。
- **为避免 `npm run build` 清空 `rust/app/dist/`（内含修正轮新生成的 `shot.html` 与 `shot-*.png`），本轮未执行该命令**；生产产物改用 `npx vite build --outDir %TEMP%\seraphine-verify\dist-prod` 生成（688.08 kB JS / 2.95 kB CSS），并通过 `TAURI_CONFIG` 覆盖 `build.devUrl` 让实例加载该生产产物，确保冷启动与首帧结论对应**发布形态**而非 dev server（dev server 的 CSS 由 JS 注入，不能代表发布首帧）。
- 基线复跑：`npm test` **24 passed**（`theme.test.ts` 7 例）；`npx tsc --noEmit` exit 0。
- 未修改任何源码；`git status` 与本轮开始时一致（13 个 M 文件 + 未跟踪路径）。

## 13.2 结论

**修正轮：F1 / F2 / F4 / F5 / F6 与回归项全部通过；F3 部分通过（页面侧已修复，窗口侧白闪仍复现）。**

| 编号 | 检查项 | 结论 |
|---|---|---|
| F1 | 960px 横向溢出（8 Tab + 折叠 + 搜索网格列数） | 通过 |
| F2 | 皮肤强调色 + 主按钮对比度（含 hover/pressed/disabled、其它品牌组件） | 通过 |
| F3 | 冷启动白闪 | **部分通过**（页面侧通过；窗口侧 50–489ms 白闪仍复现） |
| F4/F6 | Mica 不生效 + 用户配置安全 + 中文说明 | 通过 |
| F5 | 标题栏背景/文字/窗口按钮图标对比度 | 通过 |
| 回归 | 368px 弹窗、滚动归零、sticky、白字白底、别名搜索、预览确认、对局行跳转、导航、立绘 | 通过 |
| 补测 | OP.GG 独立窗口同步 / SGP 分页 | 未验证 |

## 13.3 F1 横向溢出（真实最小宽度 960px）

窗口由配置 `windowSize=960,754` 启动，页面视口实测 **960×754**；1280 场景用 `SetWindowPos` 调整。

| 场景 | 8 个 Tab 的 `document` scrollW/clientW | `main` scrollW/clientW | 越界元素 | 结论 |
|---|---|---|---|---|
| 960px，侧栏展开 200px | 960 / 960（全部 8 Tab） | 760 / 760（游戏功能、辅助工具、设置为 745/745） | **0** | 通过 |
| 960px，侧栏折叠 64px | 960 / 960（全部 8 Tab） | 896 / 896（部分页 881/881） | **0** | 通过 |
| 1280px | 1280 / 1280 | 1065 / 1065 | **0** | 通过 |

搜索页网格 `[data-search-grid]`：

| 视口 | 列数 | `grid-template-columns` | scrollW / clientW | 结论 |
|---|---|---|---|---|
| 960px | **1** | `689px` | 689 / 689 | 通过（单列，无裁切） |
| 1280px | **2** | `472.844px 520.156px` | 1009 / 1009 | 通过（双列，无裁切） |

证据：`shots2/f1-960-search.png`、`shots2/f1-960-search-grid.png`。

## 13.4 F2 皮肤强调色 + 主按钮对比度

主按钮背景已随皮肤变化（上一轮恒为 `rgb(31,171,180)`）：

| 皮肤 | 主按钮背景 | 文字 | 对比度 | hover | pressed |
|---|---|---|---|---|---|
| miku | `rgb(20,116,108)` `#14746C` | `#FFFFFF` | **5.61:1** | 6.35:1 | 7.28:1 |
| gwen | `rgb(142,63,91)` `#8E3F5B` | `#FFFFFF` | **6.97:1** | 7.78:1 | 8.76:1 |
| star | `rgb(255,209,102)` `#FFD166` | `#2A1030` | **11.98:1** | 10.07:1 | 8.40:1 |

与成员声称值（5.61 / 6.97 / 11.98）完全一致。

- **disabled**：主题未定义 `colorBrandBackgroundDisabled`；实测 disabled 令牌为 `colorNeutralForegroundDisabled #bdbdbd` / `colorNeutralBackgroundDisabled #f0f0f0` = **1.65:1**，辅助工具页真实 disabled 按钮（应用背景皮肤、观战该玩家）实测同为 1.65:1。WCAG 1.4.3 对非活动组件豁免，判定不失败。
- **其它品牌色组件未变差**：导航选中项（miku 渐变 + `#0E3B3A`；gwen `#F7E3E8`+`#3B2A22` = 11.11:1；star `#E85D9E`+`#2B1D4E` = **4.67:1**）；徽章 5.89:1；设置页成功 MessageBar 14.18:1；各页面未发现链接元素。
- **全 8 页低对比扫描**：启用态文本 **0 处**低于 4.5:1（最低 5.61:1）；仅 disabled 按钮 2 处（豁免）。

## 13.5 F3 冷启动白闪

### 页面侧（已修复）

CDP `addScriptToEvaluateOnNewDocument` 记录（生产构建，`link[rel=stylesheet]` 1 个在 head）：

| 阶段 | t | html 背景 | body 背景 | `#root` 子元素 |
|---|---|---|---|---|
| rAF-1（首个动画帧） | 11ms | `rgb(244,240,255)` | `rgb(244,240,255)` | 0 |
| DOMContentLoaded | 28ms | 同上 | 同上 | 0 |
| load | 29ms | 同上 | 同上 | 0 |
| t+300ms | 307ms | 同上 | 同上 | **1**（React 已挂载） |

→ 页面首个绘制帧即为皮肤画布色，**页面自身不再绘制白底**；`index.html` 内联脚本 + `html, body { background: var(--s-bg-canvas) }` 生效。

### 窗口侧（仍复现）

方法：生产构建 + 真实屏幕抓取（`CopyFromScreen`），`SetWindowPos(HWND_TOPMOST)` **仅置顶不移动**，窗口按面积最大者选取（避免误选 16×16 辅助窗口），后期帧校验为皮肤色。

| 皮肤 | 近全白帧数 | 首个白帧 | 最后白帧 | 应用界面出现 | 白闪时长 |
|---|---|---|---|---|---|
| miku | 11 | 54ms | **489ms** | 518ms | **≈435ms** |
| gwen | 10 | 50ms | **453ms** | 560ms | **≈403ms** |
| star | 10 | 51ms | **480ms** | 604ms | **≈429ms** |

白帧为**纯白**（mean `(253~254,253~254,253~254)`，white 0.962–0.977，左上角与中心均为 `255,255,255`），非桌面透出。

**结论：F3 部分通过。** 修正轮解决了「页面首帧」，但用户可见白闪来自 **WebView/窗口在页面首次绘制前的默认白底**，页面侧 CSS/内联脚本无法覆盖；上一轮实测 58–210ms，本轮（发布形态 + 本地静态服务）实测 50–489ms。彻底消除需在 Rust 侧设置 webview/窗口背景色（例如 `WebviewWindowBuilder::background_color`），不属于本轮修正范围。

证据：`shots/c5-miku-00~07.png`、`shots/c5-gwen-00~07.png`、`shots/c5-star-00~07.png`、`shots/c5-*-30.png`（后期帧为皮肤界面）。

## 13.6 F5 标题栏

| 皮肤 | 标题栏背景 | 文字 / 窗口按钮图标 | 最差对比度 |
|---|---|---|---|
| miku | 渐变 `#39C5BB → #5FE0D2` | `#08312F` | **6.63:1** |
| gwen | `#6B4A3A` | `#FFF6EC` | **7.37:1** |
| star | `#2B1D4E` | `#F6F2FF` | **13.73:1** |

窗口按钮（最小化/最大化/关闭）图标与标题文字同色，内联 `color` 生效；上一轮的 1.28/1.5 已消除。证据：`shots2/f5-titlebar-*.png`。

## 13.7 F4 / F6 行为与用户配置安全

| 检查 | 方法 | 结果 |
|---|---|---|
| 皮肤激活时 Mica 不生效 | 配置 `micaEnabled=true` + `skin=miku` 启动 | 通过：界面为不透明皮肤画布（`innerBg rgb(237,251,248)`、标题栏渐变），无桌面透出；`main.rs` 在 `skin != "none"` 时跳过 `apply_mica`、`set_mica` 走 `clear_mica` |
| `mica_enabled` 未被改写 | 启动前后对比隔离配置 SHA-256 与 mtime | 通过：`1dd7780cc9086e58` 一致，mtime 未变（启动不改写）；保存设置后仍为 `true` |
| `theme_mode=Dark` 启动后为浅色 | 配置写 `Dark` 后启动 | 通过：`innerBg rgb(237,251,248)`（浅色），设置页「主题模式」显示「深色」、Mica 开关保持勾选 |
| 保存值未被改写 | 点击「保存设置」（不改动任何开关）后读取配置 | 通过：`themeMode=Dark`、`micaEnabled=true`、`skin=miku`、`themeColor=#ff009faa` 全部保持 |
| 两处中文说明 | 设置页文本 | 通过：「启用角色皮肤时不使用 Mica（皮肤为不透明背景）；开关状态会保留。」「启用角色皮肤时固定使用浅色模式（深色皮肤尚未实现）。」 |
| 用户真实数据 | 只读检查 | 用户 config（mtime 05:07:37 / 2920 B）、catalog（1,001,899 B / 1,014,853 B）全程未变 |

## 13.8 回归抽检

| 检查 | 结果 |
|---|---|
| 368px 英雄弹窗（有数据） | 通过：323.8px，174 项 + 2 = **176** 按钮，overflowLeft 30 / overflowRight 45，`LAYOUT_OVERFLOW=NO` |
| 368px 技能弹窗（有数据） | 通过：323.8px，11 项 + 2 = **13** 按钮，30 / 30，`NO` |
| 368px 空 catalog（英雄/技能） | 通过：均 323.8px、0 项 + 2 按钮、25 / 25，`NO`；文案「英雄数据尚未就绪，请稍后重试或重连客户端」「技能数据尚未就绪，请稍后重试或重连客户端」 |
| 别名搜索 | 通过：输入 `js` → 8 项（含「无极剑圣 #11」「虚空恐惧 #31」等） |
| 选择器空态 | 通过：0 项 + 「没有匹配项。」 |
| 预览后确认 | 通过：选中出现 chip 预览，点「确定」后名单出现「黑暗之女」，「取消」不写入 |
| Tab 切换滚动归零 | 通过：`scrollTop` 1302 → 0 |
| sticky | 通过：全文档 `position:sticky` **0** 个 |
| 白字白底 | 通过：0 处（34 个文本节点） |
| 导航 | 通过：**8 项**、无「个人信息」、高度 40、侧栏 200px |
| 对局行跳转 | 通过：选中页签「搜索信息」，该局详情面板展开 |
| 立绘 | 通过：miku 占位（SVG）、gwen/star 图片（natural 1215×717）、关闭开关→占位、恢复→图片 |

## 13.9 补测（未验证）

- **OP.GG 独立窗口皮肤同步**：窗口仅在 `ChampSelect` 阶段创建，本轮不进入该阶段（不得干扰用户对局）。
- **SGP 分页 20→40→60**：实机账号仅 1 场对局，无法复现；`SearchPage.tsx` 本轮仅 2 行改动（`data-search-grid` 相关）。

## 13.10 本轮新增观察（低危，不阻断）

1. **ThemeArt 的 `aria-label` 恒为「主题立绘（占位）」**：即使已加载真实立绘（gwen/star 实测 `hasImg=true`），`aria-label` 仍带「（占位）」后缀，读屏用户会误判为占位图。
2. **内联背景在配置到达后不更新**：`index.html` 内联脚本按 `localStorage` 缓存皮肤写 `html/body` 背景，配置到达后仅 `applySkin` 改 `data-skin`，未同步内联 `style`。实测缓存 star + 配置 miku 时 `htmlBg/bodyBg` 仍为 `rgb(244,240,255)`。因根容器覆盖全屏，当前不可见；但若缓存与配置不一致，首帧会是「缓存皮肤色」而非配置色（不是白闪）。

## 13.11 复测环境与清理

- 未 kill / 未重启 / 未关闭用户安装版（PID 37912）与 `LeagueClientUx.exe`（PID 32856）。
- 复测结束后：已停止自建实例、已停止 Vite dev server 与临时静态服务、已还原默认 identifier 的 debug 构建、已恢复隔离 catalog（用户真实 catalog 未改动）、`rust/app/dist/` 未被清除（`shot.html` 与三张 shot PNG 完好）。
- `git status` 与复测开始时一致，无源码改动。

---

# 十四、第二轮修正复测（G1–G4，2026-12-09 第三轮）

## 14.1 范围与方法

- **G1**：临时模块 `rust/app/dist/verify-brand.tsx`（gitignore，**测完已删除**）用应用真实 `buildTheme()` 挂载 Fluent `Badge`(tint/outline/filled)、`Link`、`Switch`、`Checkbox`、`TabList`、`Button`(primary)、`MessageBar`，在页面内 **DOM 级读计算样式**实测对比度（不是 token 级推断）。三套皮肤各一组。
- **G2**：生产构建（`npx vite build --outDir %TEMP%\seraphine-verify\dist-prod2` + 本地静态服务 41731 + `TAURI_CONFIG` 覆盖 `build.devUrl`）+ `SetWindowPos(HWND_TOPMOST)` 仅置顶不移动 + 按面积选主窗口 + 真实屏幕抓取。
- **G3b 变异测试**：备份 `index.html`（SHA-256 `389568d2a528eb686c4828f570638bda7818c46bfac60ccbf0f2af20ab5c3728`）→ 改 `miku: "#edfbf8"` → `"#edfbf9"` → `npm test` → 还原 → 校验哈希 → 复跑。
- 基线复跑：`npm test` **29 passed**（`theme.test.ts` 12 例，且 `node scripts/check-theme-colors.mjs` 串在 `npm test` 前）；`npx tsc --noEmit` exit 0。
- 未修改任何源码（`git status` 与开始时一致）。

## 14.2 结论

**G1 / G3 / G4 与全部回归项通过；G2 部分通过（窗口背景色已按皮肤设置，白闪仍复现但时长约减半）。**

| 编号 | 检查项 | 结论 |
|---|---|---|
| G1 | 品牌 token 对比度（DOM 级，三皮肤） | 通过 |
| G2 | 窗口侧冷启动白闪 + 窗口背景色 | **部分通过**（背景色正确；白闪 48–277ms 仍复现，上一轮 50–489ms） |
| G3 | 首帧色值/内联背景 + 变异测试 | 通过 |
| G4 | 立绘 aria | 通过 |
| 回归 | 960px 溢出、368px 弹窗、滚动归零、sticky、白字白底、主按钮/标题栏对比度、导航、立绘、开关、配置安全 | 通过 |
| 补测 | OP.GG 独立窗口同步 / SGP 分页 | 未验证 |

## 14.3 G1 品牌组件对比度（DOM 实测，全部 ≥4.5:1）

| 组件 | miku | gwen | star |
|---|---|---|---|
| Badge tint | 9.25（`#0E3B3A` / `#8FF0E6`） | 11.11（`#3B2A22` / `#F7E3E8`） | 11.79（`#2B1D4E` / `#FFD9EA`） |
| Badge outline | 11.58 | 12.75 | 13.51 |
| Badge filled | 5.61（白 / `#14746C`） | 6.97（白 / `#8E3F5B`） | 11.98（`#2A1030` / `#FFD166`） |
| Link | **5.28**（`#14746C`） | 6.52（`#8E3F5B`） | **5.54**（`#B02A6A`） |
| Switch 标签 | 11.58 | 12.75 | 13.51 |
| Checkbox 标签 | 11.58 | 12.75 | 13.51 |
| Tab 选中 | 11.58 | 12.75 | 13.51 |
| Tab 未选 | 9.45 | 9.40 | 8.98 |
| 主按钮（回归对照） | 5.61 | 6.97 | 11.98 |
| MessageBar | 11.54 | 12.78 | 14.18 |

- Switch / Checkbox 选中指示器：miku `#14746C`、gwen `#8E3F5B`、star `#B02A6A`（= `accentDeep`），指示器内白色勾选标记对背景 ≥6.2:1。
- Link 颜色已由 `colorBrandForegroundLink` 覆盖为 `accentDeep`（三皮肤分别实测 `#14746C` / `#8E3F5B` / `#B02A6A`）。
- 最低值 5.28:1（miku Link），**全部 ≥4.5:1**；既有项（主按钮、MessageBar、Tab）未变差。
- 证据：`shots3/g1-brand-miku.png`、`g1-brand-gwen.png`、`g1-brand-star.png`。

## 14.4 G2 窗口侧冷启动白闪

| 皮肤 | 近全白帧 | 白帧区间 | white 比例 | 窗口背景色帧（页面绘制前） | 页面界面出现 |
|---|---|---|---|---|---|
| miku | 6 | **48→277ms** | 0.944 | `rgb(237,251,248)` = `#EDFBF8`（canvasLike 0.835→0.941） | ~464ms |
| gwen | 5 | **52→255ms** | 0.978–0.983 | `rgb(255,246,236)` = `#FFF6EC`（canvasLike 0.965） | 之后 |
| star | 6 | **49→272ms** | 0.976–0.984 | `rgb(244,240,255)` = `#F4F0FF`（canvasLike 0.963） | 之后 |

- **窗口背景色 = 皮肤 canvas 色：确认。** 页面尚未绘制时，整窗像素即为该皮肤 canvas 色（左上角像素与 `--s-bg-canvas` 完全一致），说明 `skin_window_color()` / `apply_skin_window_color()` 生效。
- **白闪仍复现**，但较上一轮明显缩短：上一轮 miku 54→489ms（≈435ms）、gwen 50→453ms（≈403ms）、star 51→480ms（≈429ms）；本轮 **≈203–229ms**（约减半）。白帧出现在窗口创建后、`set_background_color` 生效前。
- 用户配置未被改写：隔离配置启动前后 SHA-256 一致（`ffe1cb60e4f8cafe`）、mtime 未变；用户真实 config mtime 05:07:37 / 2920 B 未变。
- 证据：`shots/c5-miku-00~07.png`、`c5-gwen-00~07.png`、`c5-star-00~07.png`（00–04/05 为白帧，其后为 canvas 色整窗帧，30/59 帧为应用界面）。

## 14.5 G3 首帧色值与内联背景

### ① 运行期切换后内联背景已清除

| 时点 | `html` 内联 style | `body` 内联 style | 计算背景 | `--s-bg-canvas` |
|---|---|---|---|---|
| 启动后（未切换） | `""` | `""` | `rgb(244,240,255)` | `#f4f0ff` |
| 切到 gwen 后 | `""` | `""` | `rgb(255,246,236)` | `#fff6ec` |
| 切到 star 后 | `""` | `""` | `rgb(244,240,255)` | `#f4f0ff` |
| 切到 miku 后 | `""` | `""` | `rgb(237,251,248)` | `#edfbf8` |

→ `clearFirstPaintBackground()` 生效，内联首帧色不再残留；html/body 背景完全由 CSS 变量驱动（overscroll 场景同样显示当前皮肤色）。上一轮的「内联背景不更新」观察已消除。

### ② 变异测试（`scripts/check-theme-colors.mjs`）

| 步骤 | 结果 |
|---|---|
| 备份 `index.html` | SHA-256 `389568d2a528eb686c4828f570638bda7818c46bfac60ccbf0f2af20ab5c3728`，1039 B |
| 变异 `miku: "#edfbf8"` → `"#edfbf9"` | — |
| `npm test` | **失败（exit 1）**：`theme colour sources disagree: - miku: mismatch html=#edfbf9 css=#edfbf8 tokens=#edfbf8` |
| 还原 | SHA-256 **完全一致**（`389568d2…`），1039 B，内容含 `miku: "#edfbf8"` |
| 复跑 `npm test` | **通过（exit 0）**：4 files / **29 passed**（`theme.test.ts` 12 例），脚本输出「theme canvas colours are consistent…」 |

→ 脚本确实能拦住三处色值漂移，且已完整还原。

## 14.6 G4 立绘 aria

| 状态 | `aria-label` | `<img alt>` | 占位 SVG | 占位包裹元素 |
|---|---|---|---|---|
| gwen / star（真实立绘） | **`主题立绘`** | `主题立绘` | 无 | — |
| miku（无立绘 → 占位） | **`主题立绘（占位）`** | — | `aria-hidden="true"` | `<span aria-hidden="true">` |
| 「关闭主题立绘」后 | `主题立绘（占位）` | — | `aria-hidden="true"` | `<span aria-hidden="true">` |

→ 真实立绘与占位态 aria 明确区分且准确；占位 SVG 与其包裹元素均为 `aria-hidden`。上一轮「恒为（占位）」的问题已修复。证据：`shots3/g4-hero-gwen.png`、`g4-hero-star.png`。

## 14.7 回归抽检

| 检查 | 结果 |
|---|---|
| 960px 下 8 个页面横向溢出 | 通过：8 Tab 全部 `document` 960/960、`main` scrollW=clientW、越界元素 **0**；侧栏折叠 64px 同样 0；搜索网格 960px 为 **1 列**（689px，scrollW=clientW） |
| 368px 英雄弹窗（有数据） | 通过：323.8px，174 项 + 2 = **176** 按钮，30 / 45，`LAYOUT_OVERFLOW=NO` |
| 368px 技能弹窗（有数据） | 通过：323.8px，11 项 + 2 = **13** 按钮，30 / 30，`NO` |
| 368px 空 catalog（英雄/技能） | 通过：均 323.8px、0 项 + 2 按钮、25 / 25，`NO`；文案「英雄/技能数据尚未就绪，请稍后重试或重连客户端」 |
| Tab 切换滚动归零 | 通过：`scrollTop` 1302 → 0 |
| sticky | 通过：全文档 **0** 个 |
| 白字白底 | 通过：**0** 处（38 个文本节点；启用态最低 4.67:1，无低于 4.5 项） |
| 三皮肤主按钮（应用内实测） | 通过：miku 5.61 / gwen 6.97 / star 11.98（hover 6.35/7.78/10.07，pressed 7.28/8.76/8.40），与上一轮一致未变差 |
| 三皮肤标题栏 | 通过：miku 6.63 / gwen 7.37 / star 13.73 |
| 导航 | 通过：**8 项**、无「个人信息」、高度 40、侧栏 200px |
| 立绘加载 | 通过：gwen / star 图片（natural 1215×717），miku 回退占位 |
| 「关闭主题立绘」开关 | 通过：关闭→占位，恢复→图片 |
| 用户 config 未被改写 | 通过：隔离配置启动前后哈希一致；用户真实 config（mtime 05:07:37 / 2920 B）未变 |
| 别名搜索 / 空态 / 预览后确认 | 通过：`js`→8 项；「没有匹配项。」；chip 预览 + 确定写入、取消不写入 |

## 14.8 用户审阅素材（三套皮肤连接态首页，含立绘位置）

绝对路径（系统临时目录，未入库）：

- `C:\Users\Administrator\AppData\Local\Temp\seraphine-verify\review\review-home-miku.png`（连接态，miku 立绘为抽象占位）
- `C:\Users\Administrator\AppData\Local\Temp\seraphine-verify\review\review-home-gwen.png`（连接态，gwen 立绘已加载）
- `C:\Users\Administrator\AppData\Local\Temp\seraphine-verify\review\review-home-star.png`（连接态，star 立绘已加载）

三张均为 1096×754 视口整窗截图，连接态（`已连接 · HN1`），立绘位于「客户端连接」卡片右侧。**截图含用户召唤师名与对局信息，仅存临时目录，未入库。**

## 14.9 补测（未验证）

- **OP.GG 独立窗口皮肤同步**：窗口仅在 `ChampSelect` 阶段创建，本轮不进入该阶段（不得干扰用户对局）。`main.rs` 已对 opgg 窗口调用 `apply_skin_window_color`、新窗口用 `builder.background_color(color)`（代码级），但未经实机验证。
- **SGP 分页 20→40→60**：实机账号仅 1 场对局，无法复现。

## 14.10 副作用披露

- **本轮期间 `rust/app/dist/` 被重新构建（`index.html` 与 `assets/` 时间戳 10:22），其中的 `shot.html` 与 `shot-miku/gwen/star.png` 已不在该目录。** 本轮我**未执行** `npm run build`（G2 使用的是 `vite build --outDir` 到 `%TEMP%\seraphine-verify\dist-prod2`），触发原因未能定位。该目录已被 `.gitignore` 忽略，产物可由实现方重新生成；**G2/G3 的结论基于 `dist-prod2` 独立构建，不受影响**（窗口背景色为皮肤 canvas 色即为 G 修复生效的直接证据）。
- G1 临时模块 `rust/app/dist/verify-brand.tsx` 已删除；`dist/` 现仅含 `index.html` 与 `assets/`。

## 14.11 复测环境与清理

- 未 kill / 未重启 / 未关闭用户安装版（PID 37912）与 `LeagueClientUx.exe`（PID 32856）；用户真实 config 与 catalog 全程未改动（catalog 1,001,899 B / 1,014,853 B）。
- 复测结束后：已停止自建实例、Vite dev server 与临时静态服务；已还原默认 identifier 的 debug 构建；已恢复隔离 catalog；`git status` 与复测开始时一致（14 个 M 文件 + 未跟踪路径），无源码改动。

---

# 十五、侧边栏深度定制验收（2026-12-09 第四轮）

## 15.1 范围与方法

- 被测：侧边栏深度定制三轮实现（背景层 / 每项 Q版角色 / 选中跟随 / 点击反应 / 空闲呼吸 / curated 素材接入 / 白描边处理）。
- 环境：**真实 Tauri 窗口 + WebView2**（临时 identifier `com.seraphine.desktop.verifydesign`，隔离 `LOCALAPPDATA=%TEMP%\seraphine-verify\local`，写操作开关全关）。**本轮全部测量均在真实窗口下完成，未使用无头外壳**。
- 素材：隔离目录同步自用户真实 `theme-assets`（`skins/miku` 17 张 + `candidates/{gwen,star,miku}` + 根目录 hero）。
- 取证：CDP（DOM 计算样式 / 帧采样 / `Performance.getMetrics` / `Emulation.setEmulatedMedia`）+ 像素级截图分析（PIL）。
- 未修改任何源码；未提交、未打包、未发布。

## 15.2 结论

**必测项 1–9 全部通过（1 项含已知非支持态说明）；发现 2 项需知悉事项（环境 reduced-motion、star 行间共用图片）。**

| # | 检查项 | 结论 |
|---|---|---|
| 1 | 三套皮肤 × 展开/折叠（度量 + 368 视口） | 通过（368 主内容区横向滚动为已知非支持态） |
| 2 | miku 选中 3 项：常驻/跟随/背景三者变化 + 连续帧 | 通过 |
| 3 | 点击反应 / 空闲呼吸 / reduced-motion | 通过（**本机默认即 reduce**） |
| 4 | 背景上文字对比度（三皮肤） | 通过 |
| 5 | 素材来源 md5 校验 | 通过 |
| 6 | 缺失素材回退 | 通过（已恢复并校验 md5） |
| 7 | 性能（帧间隔 / blur / 20 次切换内存） | 通过 |
| 8 | 真实 Tauri 窗口 | 通过（全程真实窗口） |
| 9 | 回归（页面 / 滚动归零 / 导航 / config） | 通过 |

## 15.3 必测项 1：三套皮肤 × 展开/折叠

| 皮肤 | 侧栏宽 | 导航项数 | 导航项高 | 折叠钮 | 圆钮 | sticky | 1096 视口 docScrollW/clientW |
|---|---|---|---|---|---|---|---|
| miku 展开 | **200** | 8 | 40 ×8 | 40×40 | 40×40 ×2 | **0** | 1096 / 1096 |
| miku 折叠 | **64** | 8 | 40 ×8 | 40×40 | 40×40 ×2 | **0** | 1096 / 1096 |
| gwen 展开/折叠 | 200 / 64 | 8 | 40 ×8 | 40×40 | 40×40 ×2 | 0 | 1096 / 1096 |
| star 展开/折叠 | 200 / 64 | 8 | 40 ×8 | 40×40 | 40×40 ×2 | 0 | 1096 / 1096 |

折叠态导航项宽 43px、展开态 179px；折叠态圆钮纵向排列（y=646 / 692）。

**368 视口（窗口强制 368×700，页面视口 352×691）**：

| 对象 | 结果 | 结论 |
|---|---|---|
| `document` | scrollW 352 = clientW 352 | 通过 |
| 侧栏 `.sidebarShell` | 200px，scrollW 199 = clientW 199；8 项均 40px；越界元素 2 个且均为 `.sidebarBgNavArt`（背景图被 shell 的 `overflow:hidden` 裁切，属设计内） | 通过 |
| 主内容区 `main` | **scrollW 303 > clientW 137，98 个元素越界** | **已知非支持态**（窗口 `minWidth=960`，368 整窗为历史报告 §6.4 已记录的非支持状态） |

截图：`sidebar\sidebar-{miku,gwen,star}-{expanded,collapsed}.png`、`sidebar\ovf-368.png`。

## 15.4 必测项 2：miku 选中 3 项 + 连续帧

### 三者随选中项变化（miku，settled 状态 md5 指纹）

| 选中项 | 常驻位 rest | 跟随者 follower | 背景 bg |
|---|---|---|---|
| 首页 | `be6b7e2817` | `4846235789` | `4846235789` |
| 搜索信息 | `2c7dde1684` | `8a4e088cd2` | `8a4e088cd2` |
| 对局信息 | `b6700e3752` | `473313c356` | `473313c356` |

→ **三项两两不同**（rest 3/3 不同、follower 3/3 不同、bg 3/3 不同），且**每项 rest ≠ follower**；背景使用该项跟随者图做 `blur(26px) saturate(1.3)` + `opacity .36`（`nav.<id>.bg` 为空时的设计路径）。选中行常驻位 `opacity:0` + `scale(0.78)`（按设计淡出）。

### 跟随连续帧（强制 `prefers-reduced-motion: no-preference`）

选中「搜索信息」（自首页 y=88 出发）：

| t | follower y | 角色层 cur/prev opacity | 背景层 cur/prev opacity |
|---|---|---|---|
| 2ms | 88 | 0 / 1 | 0 / 1 |
| 99ms | 112.1 | 0.423 / 0.576 | 0.204 / 0.795 |
| 125ms | 117.1 | 0.609 / 0.39 | 0.337 / 0.662 |
| 207ms | 125.3 | 0.928 / 0.071 | 0.705 / 0.294 |
| 312ms | 127.7 | 1 / 0 | 0.923 / 0.076 |
| 420ms | **128**（到位） | 1 / 0 | 0.996 / 0.003 |
| 459ms | 128 | 1 / 0 | **1 / 0**（到位） |

→ 位移 420ms、角色交叉淡入 260ms、背景交叉淡入 420ms，三条曲线均实测到渐进变化。
帧截图：`sidebar\frames2\搜索信息-00…28.png`、`对局信息-00…28.png`（每 4 帧一张）。

## 15.5 必测项 3：点击反应 / 空闲呼吸 / reduced-motion

| 检查 | 实测 | 结论 |
|---|---|---|
| 点击反应 | `.followerPop` = `followerPopB`、`.followerGlow` = `followerGlowB`；2ms→117ms 采样：scale 0.689→0.768→0.909→0.965→1.048→1.098→1.128→1.142，opacity 0.2→0.34→0.60→0.70→0.86→0.96→1；glow opacity 0→0.056→0.162→0.212→0.310→0.401→0.488→0.550 | 通过 |
| 空闲呼吸 | `.followerBreath` `animation: followerBreath 4.4s`；静置后 30 次采样 **30/30 个 transform 各不相同**（如 `matrix(1.03495,0,0,1.03495,0,-2.49662)` → scale 1.035 / translateY −2.5px） | 通过 |
| reduced-motion | 强制 `reduce` 后：follower transition `none`、art transition `none`、breath `none`、bg transition `none`；点击后 60ms 已到位（y=128，arts 1/0，bgs 0/1），**无任何动画** | 通过 |

> **重要环境发现**：本机 `window.matchMedia('(prefers-reduced-motion: reduce)').matches === true`（用户系统已关闭动画）。因此**实际运行时侧边栏动画默认全部静止**，上表「正常动效」数据是在 CDP 强制 `no-preference` 下取得的。若用户期望看到跟随动画，需在系统设置中开启「显示动画」。

## 15.6 必测项 4：背景上文字对比度（像素级实测）

背景取每行文本**上方 3px 无文字条带**的中位色（已含模糊背景图 + 遮罩层），文字色取计算样式：

| 皮肤 | 选中行 | 未选中行 | 底部状态文字 | 最低值 |
|---|---|---|---|---|
| miku | **11.26**（最差 10.76） | 9.18（8.61） | 7.44（7.32） | 7.32 |
| gwen | **8.08** | 8.54（8.34） | 6.73（6.67） | 6.67 |
| star | **5.90** | 8.02（7.85） | 5.72（5.68） | **5.68** |

→ 全部 ≥4.5:1（最低 star 底部 5.68）。截图：`sidebar\contrast-{miku,gwen,star}.png`。

## 15.7 必测项 5：素材来源校验（md5 逐张比对）

方法：读取 DOM 中 8 行常驻位 `<img>` 与当前跟随者 `<img>` 的 data URL，base64 解码后计算 md5，与磁盘文件比对。

| 皮肤 | 结果 |
|---|---|
| **miku** | 8 行常驻位 md5 与 `skins\miku\rest-<nav>.png` **逐张一致**（home `be6b7e2817`、search `2c7dde1684`、gameinfo `b6700e3752`、functions `32acb767e8`、opgg `b8b38c5f22`、tft `19e95bab99`、auxiliary `77cfb2fcdc`、settings `a58c9f6314`）；跟随者 `4846235789` = `follower-home.png` → **全部来自 curated** |
| **gwen** | 8 行常驻位与跟随者 md5 全部命中 `candidates\gwen\`（home→`home/gwen-home-1.png`、search→`search/gwen-search-1.png`、gameinfo→`gameinfo/gwen-gameinfo-1.png`、functions→`gamefunctions/gwen-gamefunctions-1.png`、opgg→`opgg/gwen-opgg-1.png`、tft→`tft/gwen-tft-1.png`、auxiliary→`auxiliary/gwen-auxiliary-1.png`、settings→`settings/gwen-settings-1.png`；跟随者=`home/gwen-home-2.png`） |
| **star** | 8 行常驻位与跟随者 md5 全部命中 `candidates\star\` |

> **star 行间共用图片（源于候选数据，非实现缺陷）**：star 的 16 个槽位只有 8 张不同图片，导致 `gameinfo` 与 `home` 同图（`e49f8a8954`）、`functions` 与 `search` 同图（`f6fce05261`）、`auxiliary` 与 `opgg` 同图（`5d4d84e54a`）。gwen 的 8 行常驻位则两两不同。

## 15.8 必测项 6：缺失素材回退

| 步骤 | 结果 |
|---|---|
| 移走隔离目录的 `skins\miku\rest-home.png`（原 md5 `be6b7e281796f544c8c31be915e062f7`） | — |
| 重启实例后观察首页行 | **安静回退**：该行改用跟随者图（md5 `4846235789` = `follower-home.png`），`img.complete=true`、natural 640×640；**无错误横幅**、**无白屏**（body 背景 `rgb(237,251,248)`、`#root` 有子元素）、**无纯色块** |
| 恢复文件 | md5 = `be6b7e281796f544c8c31be915e062f7`，**与原值一致**；无残留 `.moved` 文件；用户真实 `skins\miku\rest-home.png` 全程未触碰（md5 `be6b7e2817`） |
| 重启复验 | 首页行恢复为 `rest-home.png`（md5 `be6b7e2817`） |

截图：`sidebar\fallback-missing.png`。

## 15.9 必测项 7：性能

方法：CDP 注入 rAF 帧记录器 + `Performance.getMetrics`；工作负载 = **连续切换 20 次导航**（间隔 120ms，强制 `no-preference`）。

| 场景 | 帧数 / 时长 | 平均帧间隔 | p50 | p95 | 最大帧 | >50ms | >100ms |
|---|---|---|---|---|---|---|---|
| 带背景 blur（默认） | 757 帧 / 3571ms | 4.72ms | 4.2 | 4.3 | **83.4ms** | **1** | 0 |
| 关闭背景 blur（对照，注入样式） | 789 帧 / 3504ms | 4.45ms | 4.2 | 4.3 | 29.2ms | 0 | 0 |

- **切换无卡顿**：均值/p95 均在 4.2–4.7ms，仅 1 帧超过 50ms，无超过 100ms 的帧。
- **blur 影响**：带 blur 时出现 1 次 83.4ms 长帧，关闭 blur 后最长帧降至 29.2ms；均值差异很小（4.72 vs 4.45ms）。
- **20 次切换后资源**：`<img>` 元素数稳定 **22**；DOM `Nodes` 第二轮增长 **0**；`JSHeapUsedSize` 第一轮 −6.0MB（GC 回收）、第二轮 +143KB → **无泄漏迹象**。
- 限制：rAF 均值 4.2–4.7ms 表明本环境刷新率高于 60Hz 或 rAF 未限帧，**绝对帧间隔不可直接换算为 60Hz 显示器上的观感**；仅相对比较（blur 开/关）有效。

## 15.10 必测项 8：真实 Tauri 窗口

本轮全部测量（DOM 度量、帧采样、像素对比度、素材 md5、性能）**均在真实 Tauri 窗口 + WebView2 下完成**，未使用无头外壳，因此不存在「无头 vs 真实」差异需要记录。窗口为 `decorations:false`、`minWidth:960` 的真实配置。

## 15.11 必测项 9：回归

| 检查 | 结果 |
|---|---|
| 页面渲染 | 搜索信息 / 对局信息 / 游戏功能 / OP.GG / 云顶之弈 / 辅助工具 / 设置 7 页均正常渲染（字符数 37–771），无错误横幅（仅历史「设置已保存」残留） |
| Tab 切换滚动归零 | 通过：`scrollTop` 1352 → 0 |
| 导航 8 项、无「个人信息」 | 通过：`.sidebarShell [role="tab"]` = **8** 项、标题为 首页/搜索信息/对局信息/游戏功能/OP.GG/云顶之弈/辅助工具/设置。（全文档 `role="tab"` 为 10 是因对局信息页内另有「己方/敌方」2 个页内 Tab，非侧栏项） |
| 用户 config 未被改写 | 通过：用户真实 config mtime 05:07:37 / 2920 B 全程未变（隔离配置因本次测试的皮肤切换而更新，属预期） |
| 白描边处理 | 通过：`.chibiArt` 计算样式 `filter: drop-shadow(rgba(11, 74, 70, 0.42) 0px 1px 1.5px)`（静态滤镜，随皮肤换色） |
| 底部剪影 | 默认关闭（`.sidebarBgSilhouette` 未渲染） |
| 遮罩层 | `.sidebarBgScrim` 使用渐变 `var(--s-sidebar-scrim)`（miku `rgba(255,255,255,.74)→(.46)`） |

## 15.12 需知悉事项（非失败）

1. **本机 `prefers-reduced-motion: reduce` 为 true**：默认运行时侧边栏跟随/淡入/呼吸/点击反应**全部静止**；本报告的动效数据是在强制 `no-preference` 下测得。
2. **star 有 3 行与其它行共用图片**（gameinfo=home、functions=search、auxiliary=opgg），源于候选池只有 8 张不同图片覆盖 16 个槽位（设计文档「已知缺口 1」已说明）；miku（curated）与 gwen 无此问题。
3. **368 整窗下主内容区横向滚动**：与历史报告 §6.4 一致，属低于 `minWidth=960` 的非支持态；侧栏自身无溢出。

## 15.13 未能验证

- 未在真实 60Hz 显示器上做帧率对照（仅相对比较）。
- 未验证 WebView2 内部图片解码缓存是否随切换增长（仅验证 DOM `<img>` 数、DOM 节点数与 JS 堆）。
- 未验证 `nav.<id>.bg` 专属背景路径（当前全空，仅单测覆盖）。
- 未验证 `show_art=false` 时侧栏槽位停用后的表现。

## 15.14 证据索引（绝对路径）

- `C:\Users\Administrator\AppData\Local\Temp\seraphine-verify\sidebar\sidebar-{miku,gwen,star}-{expanded,collapsed}.png`
- `C:\Users\Administrator\AppData\Local\Temp\seraphine-verify\sidebar\frames2\搜索信息-00…28.png`、`对局信息-00…28.png`
- `C:\Users\Administrator\AppData\Local\Temp\seraphine-verify\sidebar\sel-{首页,搜索信息,对局信息}.png`
- `C:\Users\Administrator\AppData\Local\Temp\seraphine-verify\sidebar\contrast-{miku,gwen,star}.png`
- `C:\Users\Administrator\AppData\Local\Temp\seraphine-verify\sidebar\assets-{miku,gwen,star}.png`
- `C:\Users\Administrator\AppData\Local\Temp\seraphine-verify\sidebar\fallback-missing.png`
- `C:\Users\Administrator\AppData\Local\Temp\seraphine-verify\sidebar\ovf-368.png`

## 15.15 环境与清理

- 未 kill / 未重启 / 未关闭用户安装版（PID 37912）与 `LeagueClientUx.exe`（PID 32856）；未替用户启动游戏客户端。
- 验收结束后：已停止自建实例与 Vite dev server、已还原默认 identifier 的 debug 构建、已恢复被移走的素材并校验 md5；`git status` 与验收开始时一致，无源码改动，无图片入库。

---

# 十六、收尾小修复测（S1–S4，2026-12-09 第五轮）

## 16.1 范围与方法

- 被测：S1（curated 对象字段覆盖语义）、S2（`show_art=false` 零读取）、S3（缓存字节预算 + `decoding="async"`）、S4（折叠态不渲染 Fluent 线性图标）。
- 环境：**真实 Tauri 窗口 + WebView2**（临时 identifier `com.seraphine.desktop.verifydesign` + 隔离 `LOCALAPPDATA`），写操作开关全关；**本轮全部测量在真实窗口下完成**。
- 关键取证手段：CDP `Network` 域捕获 IPC 请求（`http://ipc.localhost/<cmd>`，仅统计 POST），可精确统计 `sidebar_assets` / `sidebar_asset` / `theme_asset` 调用次数与响应字节；`Performance.getMetrics`；像素与 DOM 计算样式。
  - 注：`window.__TAURI_INTERNALS__.invoke` 是原型访问器，直接赋值包装**无效**（实测 `Object.keys` 仅含 `plugins`），因此改用 CDP Network 计数。
- 未修改任何源码；未提交、未打包、未发布。

## 16.2 结论

**S1 / S2 / S3 / S4 与全部回归项通过**（S2 附 1 项观察）。

| # | 检查项 | 结论 |
|---|---|---|
| S1 | curated 对象字段覆盖 + Rust 用例 | 通过 |
| S2 | `show_art=false` 零素材读取 | 通过（附 1 项观察） |
| S3 | 缓存字节预算 / LRU / `decoding="async"` | 通过 |
| S4 | 折叠态无 Fluent 线性图标 | 通过 |
| 回归 | 侧栏度量 / 对比度 / 368 / 滚动归零 / config / 动效 | 通过 |

## 16.3 S1：curated 对象字段覆盖语义

| 检查 | 方法 | 结果 |
|---|---|---|
| Rust 用例 | `cargo test --bin seraphine-app` | **21 passed / 0 failed**，含 `sidebar_tests::curated_object_rest_overrides_the_items_rest` |
| miku 8 行仍来自 curated | DOM data URL → base64 解码 → md5，与 `skins\miku\rest-*.png` 比对 | **8/8 一致**：home `be6b7e2817`、search `2c7dde1684`、gameinfo `b6700e3752`、functions `32acb767e8`、opgg `b8b38c5f22`、tft `19e95bab99`、auxiliary `77cfb2fcdc`、settings `a58c9f6314`；跟随者 `4846235789` = `follower-home.png` |
| **实机冲突验证** | 在**隔离目录**构造临时清单：`items[home].rest = rest-home.png`，同时 `nav.home.rest = rest-search.png`、`nav.home.badge = rest-home.png`；重启实例 | 首页行显示 **`2c7dde1684`（rest-search.png）** → **对象字段优先于 `items` 清单，也优先于 `badge` 别名** |
| 还原 | 恢复隔离清单并重启 | 首页行回到 `be6b7e2817`；`items` 中临时 `rest` 字段已清除；真实 curated 目录全程未改动（17/17 md5 校验通过） |

## 16.4 S2：`show_art=false` 零素材读取

| 场景 | `sidebar_assets` | `sidebar_asset` | `theme_asset` | 结论 |
|---|---|---|---|---|
| 冷启动（页面重载，配置 `showArt=false`） | **0** | **0** | 1（见观察） | 通过 |
| 8 次导航切换后 | **0** | **0** | 0 | 通过 |
| 重新开启立绘（设置页开关 + 保存） | 1 | 17 | 0 | 立绘正常恢复 |

DOM 状态（`show_art=false`）：

| 项 | 实测 |
|---|---|
| 侧栏 `<img>` 数 | **0** |
| 两个 `.followerArt` 交叉淡出层 | 均为 **SVG**（自制 ChibiFigure），`img=false`、`svg=true`；cur opacity 1 / prev opacity 0 |
| 破损图片 | **0**（`brokenImgs` 为空） |
| 可见错误横幅 | **0** |
| 白屏 / 纯色块 | 无：body 背景 `rgb(237,251,248)`、`#root` 有子元素；`sidebarBgBase` 与 `sidebarBgNavArt` 均无 src |
| 开启后 | 侧栏 `<img>` 18 个、data URL 20 个、破损 0；跟随者 cur 层为 img |

> **观察（不在 S2 要求范围内）**：`theme_asset` 仍有 **1 次**调用，来自**首页「主题立绘」**（`ThemeArt`），原因是 `showArt = config?.theme.showArt !== false` 在 config 尚未加载时求值为 `true`；miku 下该调用指向不存在的 `miku-hero.png` 并失败回退占位，**不产生 data URL**。S2 明确要求的 `loadSidebarArt` / `sidebar_assets` / `sidebar_asset` 均为 **0**。

截图：`sidebar\s2-showart-off.png`、`sidebar\s2-showart-on.png`。

## 16.5 S3：缓存字节预算 / LRU / `decoding="async"`

### 合成实例（页面内 `import('/src/assetCache.ts')`，与生产同一模块）

| 用例 | 结果 |
|---|---|
| 字节预算（4 MiB × 10 条，预算 32 MiB） | `byteSize() = 29,360,282 ≤ 33,554,432`；`size() = 7`；`k0`/`k1` 已被淘汰（`getCached` 为 undefined），`k9` 保留 |
| 条目数上限 + LRU（`maxCache=5`） | `size() = 5`；先加载 c0–c4，**触碰 c0** 后加载 c5 → **c1 被淘汰**、c0/c4/c5 保留 → LRU 顺序正确 |

### 实机（CDP Network 统计 IPC）

| 场景 | IPC 总数 | 素材类调用 | 响应字节 |
|---|---|---|---|
| 冷启动（页面重载） | 55 | `sidebar_assets` 1、`sidebar_asset` **17**、`theme_asset` 1、`asset` 4 | **3.0 MiB**（3,150,864 B） |
| 6 次皮肤切换 + 24 次导航切换 | 54 | `sidebar_assets` **0**、`sidebar_asset` **0**、`theme_asset` **0** | 2.73 MiB（均为 catalog/opgg/tft 等其它命令） |

→ 冷启动后所有素材均命中缓存，**再次切换皮肤/导航不再产生任何素材读取**；实机累计素材字节约 3 MiB，**远低于 32 MiB 预算**，正常使用时不会触发淘汰（预算与 LRU 逻辑本身已由合成实例 + 新增 2 个单测验证）。

### `decoding="async"`

- `.sidebarBgBase`、`.sidebarBgNavArt` 均带 `decoding="async"` 属性且 `src` 正常。
- 背景交叉淡入正常（miku，强制 `no-preference`）：cur 0 → 0.023 → 0.144 → 0.269 → 0.447 → 0.6 → 0.743 → 0.826 → 0.882 → 0.928 → 0.95 → 0.976 → 0.994 → **0.999**（416ms），prev 1 → **0**；两层 art 的 data URL 长度不同（61702 / 43906），确认内容确实切换。

## 16.6 S4：折叠态不渲染 Fluent 线性图标

| 状态 | 8 行 Fluent SVG 数 | Q版槽位 | 槽位尺寸 | 折叠钮 SVG | 圆钮 SVG |
|---|---|---|---|---|---|
| 展开（`data-collapsed=false`，200px） | **每行 1 个** | 有（img） | 32×32（选中行 25×25 = 32×0.78） | 1 | [1, 1] |
| 折叠（`data-collapsed=true`，64px） | **每行 0 个** | 有（img） | 30×30（选中行 23.4 = 30×0.78） | 1 | [1, 1] |

→ 折叠态确实只有 Q版角色、无 Fluent 线性图标；展开态图标仍在；折叠钮与底部两个圆钮在两种状态下都保留 Fluent 图标。截图：`sidebar\s4-collapsed.png`、`sidebar\s4-expanded.png`。

## 16.7 回归

| 检查 | 结果 |
|---|---|
| 三套皮肤侧栏宽度 | miku / gwen / star 展开 **200**、折叠 **64** |
| 导航项 | **8 项**，全部 **40px**；无「个人信息」 |
| 触控目标 | 折叠钮 **40×40**；底部圆钮 **40×40 ×2** |
| sticky | 全文档 **0** |
| 侧栏自身横向溢出 | 展开 `scrollWidth 199 = clientWidth 199`；折叠 `63 = 63`；368 视口（352×691）下仍为 `199 = 199`、8 项 40px，越界元素 2 个且均为 `.sidebarBgNavArt`（背景图被 shell `overflow:hidden` 裁切，属设计内） |
| 背景上文字对比度 | miku 13.25 / 9.45 / 10.05；gwen 8.08 / 9.40 / 9.89；star 6.10 / 8.98 / 10.05 → **全部 ≥4.5:1** |
| Tab 切换滚动归零 | `scrollTop` 1352 → **0** |
| 用户 config 未被改写 | 真实 config mtime 05:07:37 / 2920 B / md5 `7cfcf9c7a090` 全程未变；真实 curated 素材 17/17 md5 校验通过 |
| 动效仍在（强制 `no-preference`） | 跟随位移 y 88 → 105 → 132 → 142 → 152 → 158 → 163 → 166 → 167；角色层 0/1 → 1/0；`followerPop` = `followerPopA`；miku 下背景交叉淡入 416ms 正常 |

> 说明：**star 下切换「首页 ↔ 对局信息」时背景不会交叉淡入**——因 star 候选池中这两项共用同一张图（见第十五章 §15.7），内容未变则不触发淡入，属数据特性而非缺陷；miku 下淡入正常。

## 16.8 证据索引（绝对路径）

- `C:\Users\Administrator\AppData\Local\Temp\seraphine-verify\sidebar\s2-showart-off.png`
- `C:\Users\Administrator\AppData\Local\Temp\seraphine-verify\sidebar\s2-showart-on.png`
- `C:\Users\Administrator\AppData\Local\Temp\seraphine-verify\sidebar\s4-collapsed.png`
- `C:\Users\Administrator\AppData\Local\Temp\seraphine-verify\sidebar\s4-expanded.png`

## 16.9 未能验证

- 未在真实 60Hz 显示器上做帧率对照（本轮未做性能帧采样，性能结论沿用第十五章）。
- 未验证 WebView2 内部图片解码缓存的实际占用（仅统计 IPC 响应字节与 DOM）。
- 未验证「`show_art=false` 且 config 未加载」的瞬时窗口是否会造成首页立绘闪烁（本轮仅观察到 1 次失败调用）。

## 16.10 环境与清理

- 未 kill / 未重启 / 未关闭用户安装版（PID 37912）与 `LeagueClientUx.exe`（PID 32856）；未替用户启动游戏客户端。
- 验收结束后：已停止自建实例与 Vite dev server、已还原默认 identifier 的 debug 构建、已恢复隔离目录的临时清单（`manifest-orig.json` 备份已核对）、隔离配置已通过设置页恢复为 `showArt=true`；真实 config 与真实 curated 素材全程未改动；`git status` 与开始时一致，无源码改动，无图片入库。



---

# 十七、动画开关与首页大图验收（2026-12-10）

## 17.1 环境

- **真实 Tauri 窗口 + WebView2**，不是无头外壳：临时 identifier `com.seraphine.desktop.verifydesign`（`TAURI_CONFIG` 构建期覆盖，未改仓库 `tauri.conf.json`）、`additionalBrowserArgs=--remote-debugging-port=9333`、隔离 `LOCALAPPDATA=%TEMP%\seraphine-verify\local` 与 `APPDATA=%TEMP%\seraphine-verify\roaming`。
- 为带上本轮 Rust 改动（`personalization.animation_mode`），重新执行 `cargo build`（debug，`seraphine-app.exe` 2026-12-10 12:01）。
- 前端用 `rust/app/dist`（2026-12-10 11:57 生产产物），由 `http://127.0.0.1:41740/` 静态服务提供，经 `TAURI_CONFIG` 覆盖 `build.devUrl` 加载，确保测的是发布形态。
- 窗口 1134×826（隔离 config `windowSize: "1134, 826"`，与 `tauri.conf.json` 默认一致）；本机 `devicePixelRatio = 1`。
- 本机**没有**英雄联盟客户端进程（`Get-CimInstance Win32_Process` 无结果）；未启动、未 kill、未关闭用户安装版。
- 用户真实 config `%LOCALAPPDATA%\Seraphine\app\config.json`：md5 `7cfcf9c7a090d739edfe99d43485d32c`、mtime `2026-12-09 05:07:37`、2920 B —— **验收前后完全一致**。
- 取证产物全部在 `%TEMP%\seraphine-verify\`（`a1/`、`a2/`、`a4/`、`zero/`、`regress/`），仓库内无图片、无截图。

## 17.2 A1 动画开关四种组合 —— **通过**

测量方式：真实窗口下用 CDP `Emulation.setEmulatedMedia` 切换系统 `prefers-reduced-motion`，模式通过**真实设置页**「外观 → 动画效果」下拉 + 「保存设置」写入（`config_patch` 真实执行）；每次组合都 `Page.reload` 后重新取样。动效用 `requestAnimationFrame` 连续帧采样（每组合 216–218 帧）读取 `getComputedStyle` 的当前动画值。

| 模式 | 系统偏好 | `data-motion` | 跟随者 transition | 呼吸 | 点击弹跳 | 光晕 | 背景交叉淡入 transition | 跟随位移取值数 | 背景 opacity 取值数 | 弹跳 transform 取值数 | 光晕 opacity 取值数 | 呼吸 transform 取值数 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 跟随系统 | reduce | **reduce** | `0s` / `none` | `none` | `none` | `none` | `0s` | 2 | 2 | 1 | 1 | 1 |
| 跟随系统 | no-preference | **full** | `0.42s transform` | `followerBreath 4.4s` | `followerPopA 0.5s` | `followerGlowA` | `0.42s` | 98 | 103 | 121 | 150 | 625 |
| 始终开启 | reduce | **full** | `0.42s transform` | `followerBreath 4.4s` | `followerPopA 0.5s` | `followerGlowA` | `0.42s` | 98 | 103 | 122 | 150 | 625 |
| 始终开启 | no-preference | **full** | `0.42s transform` | `followerBreath 4.4s` | `followerPopA 0.5s` | `followerGlowA` | `0.42s` | 98 | 103 | 121 | 150 | 625 |

- 「跟随位移连续帧」：首页 → 对局信息，跟随者 `matrix(1,0,0,1,131,42)` → `matrix(1,0,0,1,131,122)`；reduce 下只有起点/终点 2 个取值（瞬移），full 下 98 个中间取值（连续过渡）。
- 「背景交叉淡入连续帧」：reduce 下 `isCur/isPrev` 的 opacity 只有 0/1 两组；full 下 103 组中间值。
- 「点击弹跳与呼吸」：reduce 下 `.followerPop` / `.followerGlow` / `.followerBreath` 的 `animation-name` 全部为 `none`（`getComputedStyle` 实测），transform/opacity 全程 1 个取值；full 下分别 121/150/625 个取值。
- **「跟随系统」与改动前一致**：默认模式（隔离 config 无 `animationMode` 字段 → 回退 `system`）在系统 reduce 下 `data-motion=reduce`、全部动效静止；系统 no-preference 下 `data-motion=full`、动效恢复。`styles.css` 中 `:root[data-motion="reduce"]` 的选择器列表与 `@media (prefers-reduced-motion: reduce)` 兜底块的选择器列表逐条相同，另有等价的 `*` 规则。
- **「始终开启」可覆盖系统偏好**：系统 reduce 为真时 `data-motion` 仍为 `full`，四类动效全部恢复；未修改任何系统设置（仅 `matchMedia` 读取）。
- 截图：`%TEMP%\seraphine-verify\a1\{system,always}-{reduce,no-preference}.png`；原始数据 `a1\a1.json`。

## 17.3 A1 持久化 —— **通过**

| 步骤 | 结果 |
|---|---|
| 设置页选「始终开启」→ 保存 | 隔离 config 写入 `personalization.animationMode = "always"`（真实 `config_patch`） |
| **真实重启应用进程** | `data-motion = full`，同时真实系统 `prefers-reduced-motion: reduce` 仍为 `true`（本轮未做模拟） |
| 设置页改回「跟随系统（默认）」→ 保存 | 隔离 config 写入 `"system"` |
| **真实重启应用进程** | `data-motion = reduce` |

- 用户真实 config 的 md5 与 mtime 在整个验收前后未变（见 §17.1），**未被改写**。
- 「旧配置缺字段」路径已实测：隔离 config 初始无 `animationMode`，`resolveAnimationMode(undefined) → system`。

## 17.4 A2 首页大图 —— **通过**

| 项 | 1134×826 | 960×826 | 368×826 |
|---|---|---|---|
| `.homeHeroSlot` 实测尺寸 | 132×132，圆角 16px | 132×132，圆角 16px | **59×59**（等比缩小，不溢出） |
| `.homeAmbientArt` | 存在，1358×254 | 存在，1088×254 | 存在，147×634 |
| 氛围层滤镜 / 不透明度 | `blur(26px) saturate(1.3)` / `0.36` | 同左 | 同左 |
| `.homeAmbientScrim` | `linear-gradient(90deg, rgba(255,253,249,.9) 0%, … 0.62 100%)`（gwen 实测；miku/star 为各自 token） | 同左 | 同左 |
| 文档横向溢出 | 0 | 0 | 0 |
| 侧栏横向溢出 | 0 | 0 | 0 |
| 内容区横向溢出 | 0 | 0 | **2px（既有问题）** |

- 三套皮肤（miku / star / gwen）在三个视口下**均无新增横向溢出**：文档与侧栏溢出恒为 0。368 下内容区 2px 溢出在**关闭立绘后仍为 2px**（`zero/zero.json` → `offOverflow`），证明与 A2 无关。
- 截图：`%TEMP%\seraphine-verify\a2\home-{miku,star,gwen}-{1134,960,368}.png`。
- **卡片内文字对比度**（字形掩码法：同一视图拍「正常」与「全部文字透明」两张图，逐像素求差得到真实字形掩码，再与该像素处的真实背景算对比度）：三套皮肤 × 三个视口共 72 个文本节点，**启用态最小 5.56:1**（miku「立即连接」白字 `rgb(255,255,255)` on `rgb(54,114,108)`），其余 7.05–14.63:1，均 ≥ 4.5:1。唯一低于 4.5 的是**禁用态**「断开连接」1.65:1（`rgb(189,189,189)` on `rgb(240,240,240)`）——禁用控件不适用 WCAG 对比度要求。原始数据 `a2\contrast.json`。
- **连接卡高度增量**：把 `.homeHeroSlot` 宽临时改回 72px（运行时样式，未改源码）后重测，连接卡高度 106px → 166px，**恰为 +60px**，与前提一致（`a2\hero-delta.json`）。
- **默认窗口 1134×826 首屏**（内容滚动区高度 790px）：因无客户端，首页不渲染生涯卡片，本项用**页面级 fetch 桩**只注入两个只读展示命令（`career_overview`、`session_status`）的响应，其余命令（`sidebar_assets` / `sidebar_asset` / `config_patch` / `config_get` 等）全部走真实 Rust；桩只作用于当前页面，不改源码。

| | 连接卡 | 召唤师卡 | 段位卡（单双/灵活） | 对局列表卡 | 完整可见对局行 | 半行可见 |
|---|---|---|---|---|---|---|
| 当前（立绘 132） | 24–190 | 206–304 | 320–450 | 466–1890 | **4** | 0 |
| 改动前（立绘 72） | 24–130 | 146–244 | 260–390 | 406–1830 | **4** | 1 |

  - 结论：**段位卡与对局列表（含「最近对局」标题与前 4 场完整对局行）仍在首屏**，没有被挤出；相比改动前只少了第 5 场的「半行可见」。数据 `a2\firstscreen-delta.json`。

## 17.5 关闭立绘零加载 —— **通过**

设置页关闭「主题立绘」→ 保存 → **重启应用** → 冷启动前端，CDP `Network` 域统计真实 `http://ipc.localhost/<cmd>` POST：

| 命令 | 关闭立绘 | 重新开启（对照） |
|---|---|---|
| `sidebar_assets` | **0** | 1 |
| `sidebar_asset` | **0** | 17 |
| `theme_asset` | **0** | 0 |
| `asset`（英雄/头像图标，非主题素材） | 8 | 8 |

- 关闭态 DOM：`navChibiSlot img` 0 / `svg` 15（自制 Q 版矢量）、`sidebarFollower img` 0 / `svg` 2、`sidebarBgNavArt` 0、`.homeHeroSlot img` 0 / `svg` 1（`EmptyArt` 占位）、`.homeAmbientArt` 0；`body` 背景 `rgb(244,240,255)`，侧栏 `background-image: none`。**无白屏、无纯色块**。
- 重新开启后恢复：`sidebar_assets` 1、`sidebar_asset` 17，`navChibiSlot img` 15、`.homeAmbientArt` 恢复。
- 截图：`%TEMP%\seraphine-verify\zero\art-off-1134.png`、`art-on-1134.png`；数据 `zero\zero.json`。

## 17.6 A4 star curated 接入 —— **通过**

在 star 皮肤下逐个切换 8 个导航项，读取真实 `sidebar_asset` 返回的 data URL 字节并做 md5，与磁盘文件比对：

| 导航 id | 常驻图 md5（= `skins/star/rest-<id>.png`） | 跟随图 md5（= `skins/star/follower-<id>.png`） | 背景 md5 |
|---|---|---|---|
| home | `e49f8a8954503ffae209d399c32e2e5c` | `c5eaa02e09307dec595aba51d4316f65` | `c5eaa02e09307dec595aba51d4316f65` |
| search | `4631ebdfda45a8f9eaa4c5165a8df881` | `f6fce052617a2e8b10c2780942f8ef51` | `f6fce052617a2e8b10c2780942f8ef51` |
| gameinfo | `0dc02e343ef185dc9c9437639618fc3a` | `75935fd54d0e888ca653a531f3fd5f56` | `75935fd54d0e888ca653a531f3fd5f56` |
| functions | `b51ace1a8136c9274ca28875458d7b0f` | `39a47442abf17dac0580ab6d3ae51731` | `39a47442abf17dac0580ab6d3ae51731` |
| opgg | `5d4d84e54a521884ac61b7bcc6b101d5` | `fd5277cdbfe9173b3bb031690e824348` | `fd5277cdbfe9173b3bb031690e824348` |
| tft | `3f39b9c52e3e80917f3194acd66c4210` | `5ae7cdb02aa6ba032d89a0942375d4d0` | `5ae7cdb02aa6ba032d89a0942375d4d0` |
| auxiliary | `53c3d24b8e177d2927d4dab7901448e8` | `aa0fa839ebfb8d56fe35b52fa590961d` | `aa0fa839ebfb8d56fe35b52fa590961d` |
| settings | `d9bb2bcfbeade972f4c8ac412cbf02d3` | `5c6c246d7360d3d90157b9658205d99a` | `5c6c246d7360d3d90157b9658205d99a` |

- 16 个槽位 → **16 个唯一 md5**（两两不同），且 16/16 与 `skins\star\` 磁盘文件一致；每行常驻 ≠ 跟随。
- 切换导航时**角色与背景都变化**：跟随者 8 张互不相同，背景 8 张互不相同（背景取自该行跟随图，`nav.<id>.bg` 仍为空）。
- 数据 `a4\a4.json`；截图 `a4\star-<id>.png`。

## 17.7 回归 —— **通过**

| 项 | 实测 | 结论 |
|---|---|---|
| 侧栏宽度 | 展开 200px / 折叠 64px（1134 与 368 视口均如此） | 通过 |
| 导航项 | 8 项，高度全部 40px | 通过 |
| `position: sticky` | 0 个元素 | 通过 |
| 368 侧栏溢出 | 侧栏 0 / 文档 0 | 通过 |
| Tab 切换滚动归零 | 设置页滚到 `scrollTop=1232` → 切首页 → `scrollTop=0` | 通过 |
| 背景上文字对比度（侧栏导航） | miku 最小 8.09 / star 最小 7.39 / gwen 最小 8.05；选中行 11.87 / 12.37 / 13.21 | 通过（≥4.5:1） |
| 英雄选择器 | 弹窗 780×546，176 项（174 英雄 + 确定/取消） | 通过 |
| 选择器别名搜索 | 输入 `js` → 10 项（8 命中 + 2 按钮） | 通过 |
| 选择器空态 | 输入 `zzzz不存在` → 「没有匹配项。」+ 2 按钮 | 通过 |
| 预览后确认 | 点「取消」→ 弹窗关闭且名单未写入 | 通过 |

## 17.8 观察项（不影响本轮结论，建议编码方复核）

**选中导航行的文字没有使用 `--c-nav-item-active-text`。** 三套皮肤下实测选中行 `.fui-Tab__content` 的 `color` 都是 `rgb(36,36,36)`（Fluent 的 `--colorNeutralForeground1`），而 token 分别是 miku `#08312f` / gwen `#6b2f45` / star `#120616`。

- 按钮自身 `color` 是 token 值（`rgb(107,47,69)`，gwen），说明变量与 `App.tsx` 的 `navTab` 样式生效；
- CDP `CSS.getMatchedStylesForNode` 显示 `styles.css` 的 `.sidebarShell [role="tab"][aria-selected="true"] .fui-Tab__content` 规则**确实匹配**、且排在 Fluent `.ffplhdr .fui-Tab__content` 之后、选择器优先级更高；
- 运行时注入**同选择器 + 同声明**的临时样式可立即生效（`rgb(107,47,69)`），说明选择器与变量都可用；
- 关闭/重开静态样式表可改变该值（`rgb(36,36,36)` ↔ `rgb(59,42,34)`），说明静态表参与其中，但这条规则本身未生效。原因**未定位**。
- 影响：选中行对比度仍为 11.87–13.21:1，远高于 4.5:1，**不改变本轮任何验收结论**。A1/A2 未触碰该规则，本轮无法判定它是否由本轮改动引入（无改动前构建可对照）。

## 17.9 未能验证

- **OP.GG 独立窗口皮肤同步**：该窗口只能由「自动显示 OP.GG」在对局选人阶段触发（`main.rs:158 show_opgg_window`），UI 无手动入口；本机无游戏客户端 → **未验证**。
- **SGP 分页 / 搜索分页**：`matches_page` 依赖客户端连接，无客户端 → **未验证**（按要求如实记录）。
- 未在真实 60Hz 显示器上做帧率对照（本轮只做 rAF 连续帧采样，未做性能帧统计）。
- 未验证不同 DPI（本机 `devicePixelRatio = 1`）。
- `home.hero` / `follower.idle` 索引字段仍缺失（首页素材优先级前两档未实现，属已知未完成项）；本轮实测 `theme_asset` 在开/关两种状态下都是 0 次调用，与「curated 首页行立绘优先」的设计一致。
- 首屏结论（§17.4）基于页面级 fetch 桩注入的只读展示数据，仅 `career_overview` / `session_status` 两个命令被替换；其余命令均为真实 Rust 执行。

## 17.10 环境与清理

- 未 kill / 未重启 / 未关闭用户安装版；未替用户启动游戏客户端（本机本来就没有客户端进程）。
- 验收用自建实例（临时 identifier）与静态服务在验收结束后停止；隔离目录 `%TEMP%\seraphine-verify\` 保留取证产物。
- 用户真实 config（md5 `7cfcf9c7a090d739edfe99d43485d32c`、mtime `2026-12-09 05:07:37`）与真实 curated 素材全程未改动。
- `git status` 与本轮开始时一致：**无源码改动、无图片入库、无暂存、无提交、无 tag**。

---

# 十八、启动白闪与首页素材优先级验收（2026-12-10）

## 18.1 环境

- **发布口径构建**：`cargo build --release --features tauri/custom-protocol`（内嵌 `frontendDist`，不走 dev server），配 `TAURI_CONFIG` 覆盖：临时 identifier `com.seraphine.desktop.verifydesign`、`additionalBrowserArgs=--remote-debugging-port=9334`，窗口项**保留 `"create": false`**（否则 `setup` 的 `filter(|w| !w.create)` 会跳过建窗）。未签名、未打包、未发布。
- **前端**：`npx tsc --noEmit` 通过；`npx vite build`（`dist` 13:10，JS 707.37 kB / CSS 12.20 kB）。
- **debug 对照构建**：`cargo build` + `TAURI_CONFIG` 覆盖 `build.devUrl=http://127.0.0.1:41740/`（静态服务提供 `dist`），同一份 `main.rs`。
- 隔离 `LOCALAPPDATA=%TEMP%\seraphine-verify\local`、`APPDATA=%TEMP%\seraphine-verify\roaming`；本机**没有**英雄联盟客户端进程；未 kill / 未关闭用户安装版。
- 源码快照（构建时）：`main.rs` 12:50、`tauri.conf.json` 12:59、`sidebarArt.ts` 12:49、`App.tsx` 13:05、`styles.css` 13:06、`SidebarHighlight.tsx` 13:04。**侧边栏「选中项框体放大 + 过渡动画」由另一位成员在做，本轮不验收**。
- 用户真实 config `%LOCALAPPDATA%\Seraphine\app\config.json`：md5 `7cfcf9c7a090d739edfe99d43485d32c`、mtime `2026-12-09 05:07:37`、2920 B —— **验收前后一致**。
- 取证全部在 `%TEMP%\seraphine-verify\`（`white/`、`g1/`、`f3/`、`window/`、`regress/`）。

## 18.2 发布口径白闪复测 —— **通过（release 0 帧）**

口径：`SetWindowPos(HWND_TOPMOST)` + `PrintWindow(hwnd, hdc, PW_RENDERFULLCONTENT=0x2)` 逐帧抓窗口像素，白 = 三通道均 ≥250，90 帧，采样网格 24×24；计时从「找到主窗口并置顶」起算，首帧约 31 ms。

| 构建 | 皮肤 | 近全白帧数 | 白帧跨度 | 最大 white 比例 | 首帧中心均值 |
|---|---|---|---|---|---|
| **release（内嵌资源）** | miku | **0** | 0 ms | 0.4149 | (237,251,248) = `#EDFBF8` |
| **release（内嵌资源）** | star | **0** | 0 ms | 0.4097 | (244,240,255) = `#F4F0FF` |
| **release（内嵌资源）** | gwen | **0** | 0 ms | 0.4115 | (255,246,236) = `#FFF6EC` |
| debug（devUrl） | miku | 4 | 31→165 ms（**134 ms**） | 0.9583 | (255,255,255) |
| debug（devUrl） | star | 6 | 31→213 ms（**182 ms**） | 0.9583 | (255,255,255) |
| debug（devUrl） | gwen | 6 | 31→217 ms（**186 ms**） | 0.9583 | (255,255,255) |
| release + `skin="none"`（**方法对照**） | — | **10** | 31→318 ms（**287 ms**） | 0.9583 | (255,255,255) |

- **窗口创建即带皮肤底色**：release 三套皮肤的首帧中心均值与 `skin_window_color()` 的返回值逐字节一致（miku `#EDFBF8` / star `#F4F0FF` / gwen `#FFF6EC`），第 0 帧起就不是白色。
- **方法有效性已验证**：在同一 release 构建上把 `theme.skin` 设为 `none`（`skin_window_color` 返回 `None`）后，同一口径测到 **10 帧 / 287 ms 纯白**（首帧中心均值 255,255,255）。说明该口径确实能检出白闪，release 的 0 帧不是漏检。
- **与 debug 口径对比**：debug + devUrl 仍有 4–6 帧 / 134–186 ms 白闪（WebView2 在经 HTTP 取页面期间显示白色背景）；release 走内嵌资源，页面几乎立即绘制，白闪被消除。**实现方给出的「debug 修复后 0 帧」在我这里复现不出来**（我用的是静态服务 41740 提供 `dist`，不是 Vite dev server）。
- 截图：`%TEMP%\seraphine-verify\white\r2-{miku,star,gwen}-{00,89}.png`、`dbg-{miku,star,gwen}-{00..05,30}.png`、`rel-skinnone-00.png`。

## 18.3 窗口行为回归 —— **通过**

| 项 | 实测 | 结论 |
|---|---|---|
| 标题 | `Seraphine` | 通过 |
| 尺寸 | 外框 1150×835；`window.innerWidth/innerHeight` = **1134×826** | 通过 |
| 最小尺寸 | `SetWindowPos(800×500)` 被拒绝，窗口保持 1150×835（minWidth 960 / minHeight 640 生效） | 通过 |
| 窗口样式 | `STYLE=0x14CF0000`：WS_CAPTION / WS_THICKFRAME / WS_SYSMENU / WS_MINIMIZEBOX / WS_MAXIMIZEBOX 均为真，WS_POPUP 为假；`EXSTYLE=0x40110`，WS_EX_LAYERED / WS_EX_TRANSPARENT 均为假 | 通过 |
| 无边框与拖拽区 | 1 个 `[data-tauri-drag-region]`，矩形 0,0,1134×36 | 通过 |
| 标题栏控件 | `最小化` / `最大化` / `关闭` 三个 aria-label 齐全 | 通过 |
| 最小化 | 点击后 `ICONIC=true`（160×28）；恢复后回到 1150×835 | 通过 |
| 最大化 | 点击后 `ZOOMED=true`（2576×1568）；再点回到 1150×835 | 通过 |
| 单实例 | 再次启动同一 exe，进程列表仍只有 1 个（PID 不变）、窗口数 1 | 通过 |
| 关闭（`enableCloseToTray=false`） | 点「关闭」→ 进程退出、窗口消失 | 通过 |
| 关闭到托盘（`enableCloseToTray=true`） | 点「关闭」→ 窗口 `VISIBLE=false`、进程仍在 | 通过 |
| `set_mica` | 通过页面调用真实命令 `set_mica{enabled:true}` / `{enabled:false}` 均返回 ok | 通过 |
| `skin=="none"` 透明通道 | 代码路径保留（`skin_window_color` 返回 `None`，不强制颜色）；但窗口配置 `transparent: false`，**实测冷启动仍是纯白 10 帧 / 287 ms** | 见 §18.7 |
| OP.GG 独立窗口 | 无法触发 | **未验证** |

- 关闭路径全部走**正常关闭**（点击标题栏「关闭」按钮或 `WM_CLOSE`），未用 `taskkill`。
- 设置页「Mica 效果（Windows 11）」开关在皮肤激活时不生效，UI 已写明「启用角色皮肤时不使用 Mica（皮肤为不透明背景）；开关状态会保留」；`resolveSkin()` 恒返回皮肤 id，因此保存时前端不会调用 `set_mica`（命令本身可用，见上表）。
- 数据 `window\window.json`。

## 18.4 G1 首页素材优先级 —— **通过**

| 皮肤 | 首页最终用图 | 氛围层 | `theme_asset` 调用 | `sidebar_assets` 索引 |
|---|---|---|---|---|
| miku | `skins/miku/follower-idle.png`（curated idle） | 同一张（md5 相同） | **0** | — |
| star | `skins/star/follower-idle.png`（curated idle） | 同一张（md5 相同） | **0** | `source=curated`、`hero=null`、`idle=skins/star/follower-idle.png` |
| gwen | `candidates/gwen/home/gwen-home-2.png`（**Q版首页行跟随图**） | 同一张（md5 相同） | **0** | `source=manifest`、`hero=null`、`idle=null`、`nav.home.follower=candidates/gwen/home/gwen-home-2.png` |

- gwen 用的是 Q版首页行立绘，**不是** `gwen-hero.jpg`（`theme_asset` 全程 0 次调用）。
- 立绘槽 132×132，氛围层与所选图 md5 完全一致。
- **索引未就绪不卡死**：用 CDP `Fetch` 拦截 `sidebar_assets` 并人为延迟 2.5 s 后放行。延迟期间（902 ms）页面已完整渲染——侧栏外壳在、全部文案在、首页显示占位 SVG、无错误条；延迟结束后（约 6.0 s）立绘与氛围层出现，`navChibiSlot img` 15 张。
- **关闭立绘仍为 0 读取**：设置页关闭「主题立绘」→ 保存 → 重载后冷启动计数 `sidebar_assets` 0 / `sidebar_asset` 0 / `theme_asset` 0；DOM 全部为自制矢量占位。
- 数据 `g1\g1.json`、`g1\g1b.json`；截图 `g1\home-{miku,star,gwen}.png`、`g1\during-delay.png`、`g1\art-disabled.png`。

## 18.5 F3 复测 —— **通过**

在真实 WebView2 窗口、同一节点（`.sidebarShell [role="tab"][aria-selected="true"] .fui-Tab__content`）重新测量，首页与设置两个选中态都测：

| 皮肤 | token | 选中行文字实测 | 图标 | 结论 |
|---|---|---|---|---|
| miku | `#08312f` | `rgb(8, 49, 47)` | 同 | 通过 |
| star | `#120616` | `rgb(18, 6, 22)` | 同 | 通过 |
| gwen | `#6b2f45` | `rgb(107, 47, 69)` | 同 | 通过 |

上一轮实测到的 `rgb(36,36,36)` 已消失；`styles.css:380-382` 的 `!important` 加固生效。数据 `f3\f3.json`；截图 `f3\selected-{miku,star,gwen}-{home,settings}.png`。

## 18.6 既有回归 —— **通过**

| 项 | 实测 | 结论 |
|---|---|---|
| 侧栏宽度 | 展开 200px / 折叠 64px（1134 与 368 视口） | 通过 |
| 导航项 | 8 项，高度全部 40px | 通过 |
| `position: sticky` | 0 个元素 | 通过 |
| 368 侧栏溢出 | 侧栏 0 / 文档 0 | 通过 |
| Tab 切换滚动归零 | 设置页滚到 `scrollTop=1232` → 切首页 → `scrollTop=0` | 通过 |
| 背景上文字对比度（侧栏 8 个标签） | miku 最小 7.89、star 最小 **5.90**（选中行）、gwen 最小 6.84；全部 ≥ 4.5:1 | 通过 |
| 英雄选择器 | 780×546，176 项（174 英雄 + 确定/取消） | 通过 |
| 选择器别名搜索 | `js` → 10 项（8 命中 + 2 按钮） | 通过 |
| 选择器空态 | `zzzz不存在` → 「没有匹配项。」+ 2 按钮 | 通过 |
| 预览后确认 | 取消 → 弹窗关闭且名单未写入 | 通过 |
| 用户真实 config | md5 `7cfcf9c7a090d739edfe99d43485d32c`、mtime `2026-12-09 05:07:37` 未变 | 通过 |
| 搜索 / SGP 分页 | 无客户端 | **未验证** |

## 18.7 风险与观察

1. **release 构建在本机不稳定（发布风险，建议在发布机复核）**。`cargo build --release`（默认 `opt-level=3`）连续 3 次 rustc 崩溃：2× `0xc0000005 STATUS_ACCESS_VIOLATION`、1× `0xc000001d STATUS_ILLEGAL_INSTRUCTION`；改用 `CARGO_PROFILE_RELEASE_OPT_LEVEL=2` 后也崩过一次（`0xc000001d`）才成功。工具链 `rustc 1.100.0` / `cargo 1.100.0`，机器空闲内存约 18 GB，非内存不足。**本轮所有 release 数据来自 `opt-level=2` 构建**——窗口创建与背景色路径与优化级别无关，但严格意义上不是默认 release profile 的产物。
2. **debug + devUrl 仍有白闪**（4–6 帧 / 134–186 ms），与实现方「修复后 0 帧」的结论不一致；release（内嵌资源）口径为 0 帧。差异来源应为页面加载路径（HTTP vs 内嵌资源），不是窗口创建方式。
3. **`skin=="none"` 仍会白闪**：`skin_window_color` 确实返回 `None`（不强制颜色），但窗口配置是 `transparent: false`，窗口不透明，WebView2 默认白底直接可见 → 实测 10 帧 / 287 ms。该状态目前 UI 不可达（皮肤下拉只有 3 项，`resolveSkin()` 对其它值回退 miku），属未来「无皮肤模式」的遗留问题。
4. 侧边栏「选中项框体放大 + 过渡动画」由另一位成员在做，本轮按要求**未验收**；§18.6 的侧栏指标反映的是当前工作树状态。

## 18.8 未能验证

- **OP.GG 独立窗口创建与皮肤同步**：该窗口只能由「自动显示 OP.GG」在对局选人阶段触发（`main.rs:158 show_opgg_window`），UI 无手动入口，本机无游戏客户端。
- **搜索 / SGP 分页**：`matches_page` 依赖客户端连接。
- 未验证不同 DPI（本机 `devicePixelRatio = 1`）。
- debug 对照用的是静态服务提供 `dist`，不是真实的 Vite dev server。

## 18.9 环境与清理

- 未 kill / 未重启 / 未关闭用户安装版；未替用户启动游戏客户端（本机本来就没有客户端进程）。
- 关闭路径优先走正常关闭（标题栏「关闭」按钮 / `WM_CLOSE`），未用 `taskkill`。
- 验收用自建实例与静态服务已停止；**默认 debug 构建已还原**（`target/debug/seraphine-app.exe` 13:20）。`target/release/seraphine-app.exe` 仍是验收用的「临时 identifier + `opt-level=2`」构建（gitignore 产物，默认 release profile 本机当前构建不出）。
- 用户真实 config 与真实 curated 素材全程未改动。
- `git status` 中**没有本轮引入的改动**；无图片入库、无暂存、无提交、无 tag。仓库中新增的 `rust/app/src/SidebarHighlight.tsx` 来自另一位成员。

---

# 十九、最终验收（2026-12-10）

## 19.1 环境

- **发布口径构建**：`cargo build --release --features tauri/custom-protocol` + `CARGO_PROFILE_RELEASE_OPT_LEVEL=2`（本机默认 release profile 的 rustc 崩溃问题见 §19.7）+ `TAURI_CONFIG` 覆盖：临时 identifier `com.seraphine.desktop.verifydesign`、`additionalBrowserArgs=--remote-debugging-port=9334`，窗口项**保留 `"create": false`**。未签名、未打包、未发布。产物 2026-12-10 21:49。
- **前端**：`npx tsc --noEmit` 通过；`npx vite build`；`npm test` 独立复核 **59 passed / 7 个测试文件**，两个校验脚本（`check-theme-colors.mjs`、`check-sidebar-contrast.mjs`）均通过。
- 隔离 `LOCALAPPDATA=%TEMP%\seraphine-verify\local`、`APPDATA=%TEMP%\seraphine-verify\roaming`；本机**没有**英雄联盟客户端进程；未 kill / 未关闭用户安装版。
- 用户真实 config `%LOCALAPPDATA%\Seraphine\app\config.json`：md5 `7cfcf9c7a090d739edfe99d43485d32c`、mtime `2026-12-09 05:07:37`、2920 B —— **验收前后一致**。
- 取证全部在 `%TEMP%\seraphine-verify\final\`（另有 `white/`、`regress/`）。

## 19.2 标题栏沉浸式 —— **通过（拖拽位移未验证）**

**结构**（三套皮肤 × 展开/折叠，6 组全部一致）：

| 项 | 实测 |
|---|---|
| 拖拽区 `[data-tauri-drag-region]` | 1 个，矩形 0,0,**1134×36** |
| 定位 | `position: absolute`、`z-index: 3` |
| 自身背景 | `rgba(0, 0, 0, 0)`（透明，无独立色带） |
| `.titlebarScrim::before` | `linear-gradient(rgba(255,255,255,0.3), rgba(255,255,255,0))`（向下淡出） |
| `.sidebarShell` 顶 / 内容滚动区顶 | **0 / 0**（改造前为 36） |
| 侧栏首个导航行绝对 y / 首个标签 y | **92 / 102** —— 与改造前实测（标签 y=102）一致，**内容位置未变** |
| 标题栏元素 | 3 段文字（SERAPHINE / Rust / 连接状态）+ 3 个按钮（最小化 / 最大化 / 关闭） |

- 截图：`%TEMP%\seraphine-verify\final\titlebar-{miku,star,gwen}-{expanded,collapsed}.png`

**功能**：

| 项 | 实测 | 结论 |
|---|---|---|
| 双击标题栏 | 第一次 → `ZOOMED=true` 2576×1568；第二次 → 还原 1150×835 | 通过 |
| 最小化按钮 | → `ICONIC=true`（160×28）；恢复 → 1150×835 | 通过 |
| 最大化按钮 | → 2576×1568；再点 → 1150×835 | 通过 |
| 关闭按钮 | → 进程退出、窗口消失（正常关闭路径） | 通过 |
| 拖拽标题栏移动窗口 | mousedown 命中 `[data-tauri-drag-region]`（button 0 / detail 1），真实 `plugin:window\|start_dragging` IPC 触发 2 次；**窗口位移 DELTA=(0,0)** | **未验证** |

- 拖拽位移未复现的原因：合成输入下 `GetForegroundWindow()` 始终不等于目标窗口（`SetWindowPos(TOPMOST)` + `SetForegroundWindow` + 先点击聚焦均无效），Windows 的模态拖拽循环没有启动。CDP 合成拖拽、PowerShell `mouse_event`、`SendInput`（绝对坐标）三种方式结果一致。**拖拽区域本身的功能链路（mousedown → 真实 `start_dragging` 命令）已验证**。

**对比度**（字形掩码法：正常图 vs 文字透明图逐像素差，6 个元素 = 3 段文字 + 3 个按钮）：

| 皮肤 | 最差值 | 最差元素 |
|---|---|---|
| miku | **11.57** | 最大化按钮 |
| star | **12.77** | SERAPHINE |
| gwen | **11.85** | SERAPHINE |
| miku（关闭立绘） | **9.76** | SERAPHINE |

- 关闭立绘时标题栏背景仍是 `rgba(0,0,0,0)`，页面底色 `rgb(237,251,248)`（miku canvas），**不是白底**；素材读取 0（见 §19.5）。
- 368 视口：文档溢出 0、侧栏溢出 0、内容区溢出 0（此前记录的 2px 既有问题本次实测为 0）。
- 数据 `final\titlebar.json`、`final\titlebar-contrast.json`；截图 `final\tb-normal-*.png` / `tb-backdrop-*.png`。

## 19.3 选中框与立绘 —— **通过**

8 个导航项 × 3 套皮肤 × 展开/折叠（48 组）：

| 项 | 展开 | 折叠 |
|---|---|---|
| 选中框 | **199×80**，圆角 **12px**，`min-height: 80px` | 59×80，圆角 12px |
| 未选中行 | **179×40** | 43×40 |
| 面积比 | 15 920 / 7 160 = **2.22×** | — |
| 内容放大 | 标签 **19px**（14px→1.357×）、图标 **27px**（20px→1.35×） | 标签 19px |
| 竖条内缩 | `::after` top **16px** / bottom **16px** / left 3px / width 3px | 同左 |
| 立绘尺寸 | 64×64 | 51×52（被框宽夹紧） |
| 立绘内缩（最小值） | L127 / T8 / R8 / B8 → **最小 8px** | L4 / T14 / R4 / B14 → **最小 4px** |
| 与相邻行相交 | **false（48/48）** | 同左 |
| 导航列表高度 | **360px**（320 → 360） | 360px |

- **立绘完全落在框内**：48 组全部满足内缩 ≥4px；与相邻行无任何相交。
- 未选中行高度 40px，触控目标达标。
- **过渡与 reduced-motion**（首页 → 对局信息 / 云顶之弈，rAF 连续帧）：
  - 始终开启（`data-motion=full`，本机系统 reduce 为真）：选中行高度 **31** 个不同取值、跟随者 Y **22** 个不同取值；跟随者最后位置变化在 **428 ms**（380 ms 位移 + 落位复测），最终 y=300。
  - 跟随系统（`data-motion=reduce`）：选中行高度 **1** 个取值、跟随者 Y **3** 个取值（落位后复测帧），即**一步到位、无动画**。
- 数据 `final\box.json`、`final\transition.json`；截图 `final\box-{miku,star,gwen}-{expanded,collapsed}.png`。

## 19.4 gwen 粉色主调 —— **部分通过**

**一致性（`theme.ts` / `styles.css` / `tokens.json` / `index.html`）**：

| 值 | index.html | styles.css | tokens.json | theme.ts |
|---|---|---|---|---|
| canvas | `#fdedf2` | `#fdedf2` | `#FDEDF2` | — |
| 标题栏底 | — | `#a8446a` | `#A8446A` | — |
| 标题栏文字 | — | `#fff5f8` | `#FFF5F8` | — |
| brand / accent | — | `--s-accent: #e8829f` | `brandBase #E8829F` | `brand: "#E8829F"` |
| accent-deep / 按钮 | — | `#a8446a` | `accent.700 #A8446A` | `button.background "#A8446A"` |
| 主文字 | — | `#43202b` | `#43202B` | `colorNeutralForeground1 "#43202B"` |

- **首帧 canvas 未同步（失败项）**：`main.rs` 的 `skin_window_color()` 对 gwen 仍返回 `(0xFF, 0xF6, 0xEC)` = **`#FFF6EC`**（旧咖啡色），应为 `#FDEDF2`。实测冷启动首帧中心均值 `(255,246,236)`，与该旧值逐字节一致。`scripts/check-theme-colors.mjs` 只校验 index.html / styles.css / tokens.json，**不覆盖 `main.rs`**，因此这条漂移没有被护栏拦住。后果不是白闪（仍是彩色），而是启动瞬间一次「奶油色 → 粉色」的跳变。
- **tokens.json 残留 4 处咖啡色（与 styles.css 不一致）**：
  - `semantic.progress-track.value = #F3E5D6`（CSS `#fbe3ea`）
  - `semantic.bg-placeholder.value = #F3E5D6`（CSS `#fbe3ea`）
  - `semantic.progress-fill.value = linear-gradient(90deg,#B25E7A,#E7A9BC)`（CSS `linear-gradient(90deg, #e8829f, #f9d6e0)`）
  - `component.nav-item-active-text = #8E3F5B`（CSS `#6b2f45`）
  - **运行时无残留**：对 13 个旧咖啡色值扫描 `styles.css` 的 gwen 块、`theme.ts` 的 gwen 段、`index.html`，命中均为 0。
- **对比度**（全部 ≥4.5:1）：侧栏 8 个标签 miku 最差 7.56 / star 7.09 / **gwen 5.87（选中行）**；标题栏 gwen 最差 11.85；`npm test` 校验脚本报 gwen 选中行 7.42:1、首页卡 6.40:1。

## 19.5 回归 —— **通过**

| 项 | 实测 | 结论 |
|---|---|---|
| 启动白闪（release 口径） | miku / star / gwen **各 0 帧**；MAX_WHITE 0.4132 / 0.4115 / 0.4115；首帧中心均值 `#EDFBF8` / `#F4F0FF` / `#FFF6EC` | 通过 |
| 侧栏宽度 | 展开 200px / 折叠 64px（1134 与 368） | 通过 |
| 导航项 | 8 项（7×40px + 选中 80px）；无「个人信息」条目 | 通过 |
| `position: sticky` | 0 个 | 通过 |
| 368 溢出 | 侧栏 0 / 文档 0 / 内容区 0 | 通过 |
| Tab 滚动归零 | 设置页 `main` 滚到 `scrollTop=3432` → 切首页 → `scrollTop=0` | 通过 |
| 侧栏文字对比度 | miku 7.56 / star 7.09 / gwen 5.87（均 ≥4.5:1） | 通过 |
| 英雄选择器 | 780×546，176 项（174 + 确定/取消） | 通过 |
| 选择器别名搜索 | `js` → 10 项（8 命中 + 2 按钮） | 通过 |
| 选择器空态 | `zzzz不存在` → 「没有匹配项。」+ 2 按钮 | 通过 |
| 预览后确认 | 取消 → 弹窗关闭且名单未写入 | 通过 |
| 关闭立绘零加载 | `sidebar_assets` / `sidebar_asset` / `theme_asset` **全部 0**；DOM 全为矢量占位；标题栏仍透明 | 通过 |
| 用户真实 config | md5 `7cfcf9c7a090d739edfe99d43485d32c`、mtime `2026-12-09 05:07:37` 未变 | 通过 |

## 19.6 动画开关 —— **通过**

| 模式 | `data-motion` | 选中行高度取值数 | 跟随者 Y 取值数 | 结论 |
|---|---|---|---|---|
| 跟随系统（本机系统 reduce=true） | `reduce` | 1 | 3 | 动效静止，一步到位 |
| 始终开启（系统 reduce 仍为 true） | `full` | 31 | 22 | 动效恢复（位移 + 尺寸 + 落位复测 428 ms） |

- 两种模式来回切换后行为一致（`system → always → system` 复测值相同）。四种组合的完整矩阵见第十七章。

## 19.7 风险与观察

1. **gwen 首帧 canvas 未同步**（§19.4）：`main.rs` 仍是 `#FFF6EC`，护栏脚本不覆盖 `main.rs`。表现为启动瞬间奶油色 → 粉色的跳变（非白闪）。
2. **tokens.json gwen 残留 4 处咖啡色**（§19.4）：仅文档/设计令牌漂移，不影响运行时（运行时读 `styles.css` / `theme.ts`）。
3. **release 构建在本机仍不稳定**：`cargo build --release` 默认 `opt-level=3` 此前连续崩溃（rustc 1.100.0）；本轮继续使用 `CARGO_PROFILE_RELEASE_OPT_LEVEL=2`，本次一次通过。窗口创建与背景色路径与优化级别无关，但严格意义上不是默认 release profile 的产物，建议在发布机复核。
4. **标题栏拖拽位移未能实机复现**（§19.2）：拖拽区域功能链路已验证，位移本身受合成输入无法取得前台所限。

## 19.8 未能验证

- **拖拽标题栏移动窗口的实际位移**（功能链路已验证，位移未复现）。
- **OP.GG 独立窗口创建与皮肤同步**：只能由「自动显示 OP.GG」在选人阶段触发，UI 无手动入口，本机无客户端。
- **搜索 / SGP 分页**：`matches_page` 依赖客户端连接。
- 未验证不同 DPI（本机 `devicePixelRatio = 1`）。
- `skin=="none"` 前端未支持（已知未完成项）；debug + devUrl 仍有少量白闪（已知未完成项）。

## 19.9 环境与清理

- 未 kill / 未重启 / 未关闭用户安装版；未替用户启动游戏客户端（本机本来就没有客户端进程）。
- 全部结束路径走**正常关闭**（点击标题栏「关闭」按钮），未用 `taskkill`。
- 验收用自建实例与静态服务已停止（端口 9333 / 9334 / 41740 均已释放）；**默认 debug 构建已还原**。
- 用户真实 config 与真实 curated 素材全程未改动。
- `git status` 中**没有本轮引入的改动**；无图片入库、无暂存、无提交、无 tag。

---

# 二十、设置自动保存与启动链验收（2026-12-11）

## 20.1 环境

- **发布口径构建**：`cargo build --release --features tauri/custom-protocol` + `CARGO_PROFILE_RELEASE_OPT_LEVEL=2`（本机默认 release profile 的 rustc 崩溃见 §20.5）+ `TAURI_CONFIG` 覆盖：临时 identifier `com.seraphine.desktop.verifydesign`、`additionalBrowserArgs=--remote-debugging-port=9336`，窗口项保留 `"create": false`。产物 2026-12-11 03:34；验收后已用默认配置重建还原（03:44）。
- 前端：`npx tsc --noEmit` 通过；`npx vite build`（dist 03:33）。
- 隔离 `LOCALAPPDATA=%TEMP%\seraphine-verify\f1\local`、`APPDATA=...\f1\roaming`；theme-assets 复制自真实目录（含新增 candidates，共 211 文件；包内 148）。本机无英雄联盟客户端进程；未动用户已安装的 2.1.0。
- 用户真实 config `%LOCALAPPDATA%\Seraphine\app\config.json`：md5 `7cfcf9c7a090d739edfe99d43485d32c`、2920 B —— 验收前后未变。
- **安装包**：`Seraphine Rust_2.1.0_x64-setup.exe`，**11,069,623 B**，SHA-256 `3cec5c67e349f8ca284c6308498c13772abe4082054a8b3ffd066ce4fa5263bb` —— 与派发值一致。按指示**未安装**（用隔离目录跑 release 产物）。

## 20.2 设置自动保存 —— **主要通过，关闭窗口 flush 失败**

| 子项 | 实测 | 结论 |
|---|---|---|
| 改皮肤立即生效 | 设置页选「星之守护者」→ `data-skin` 于 **734 ms** 内变为 `star`（300 ms 去抖 + 写入 + 重渲染），config `theme.skin=star`，状态显示「设置已自动保存」 | 通过 |
| 改动画模式立即生效 | 选「始终开启」→ `data-motion=full`（系统 reduce 仍为 true），`personalization.animationMode=always`，无需重启 | 通过 |
| 重启后保持 | 重启后 `data-skin=star`、`data-motion=full`，config 与运行态一致 | 通过 |
| 连续输入只写一次 | 主题色连发 4 个值（`#ff0000`→`#ff0001`→`#ff0002`→`#ff0003`，间隔 60 ms）→ **`config_patch` 1 次**，最终 `#ff0003` | 通过 |
| 非法主题色 | `zzz` → 0 次写入、config md5/mtime **不变**、提示「主题色需为 #RRGGBB 或 #AARRGGBB 格式。」、状态「未保存」 | 通过 |
| 非法窗口尺寸 | `800, 400` → 0 次写入、文件不变、提示「窗口尺寸格式不正确，请填写“宽, 高”，且不小于 640 × 480。」 | 通过 |
| 非法代理端口 | `127.0.0.1:99999` → 0 次写入、文件不变、提示「代理端口需在 1–65535 之间。」 | 通过 |
| 切页时落盘 | 输入后 60 ms（去抖窗口内）切到首页 → **1 次写入**，config 已含新值 | 通过 |
| **关闭窗口时落盘** | 输入后 100 ms / 300 ms（均在 400 ms 去抖窗口内）点「关闭」→ **配置仍是旧值，修改丢失**；进程正常退出、日志无错误。**2/2 复现** | **失败** |
| 恢复默认（两步确认） | 点「恢复默认」→ 出现「确认恢复默认」「取消」+ 说明文字；确认后 `skin=miku`、`showArt=true`、`fontFamilies=[Segoe UI, Microsoft YaHei, PingFang SC]`（= `default_fonts()`）、`themeColor=#ff009faa`（= `default_theme_color()`）、`windowSize=1134, 826`（= `default_window_size()`）、`data-skin=miku` | 通过 |
| 恢复默认 · 取消 | 点「取消」→ 按钮复原，skin 与主题色均不变 | 通过 |
| 外部修改不覆盖草稿 | 草稿里输入 `#00aa55`（未失焦）时从外部 `config_patch` 改 `processPollMs=3500`：草稿仍为 `#00aa55`（未被 `config://changed` 覆盖）；随后草稿写入后 config 为 `themeColor=#00aa55` **且** `processPollMs` 仍为 3500（未被回滚） | 通过 |

- 关闭窗口 flush 的失败与代码注释「closing the window must not lose a debounced change」相悖：`beforeunload` 与卸载时的 `void saver?.flush()` 都是 fire-and-forget，WebView2 销毁后 IPC 无法完成；Rust 侧 `CloseRequested` 只 `patch_blocking(windowSize)`，不含前端待写补丁。
- 截图：`%TEMP%\seraphine-verify\f1\shots\{skin-star, invalid-values, invalid-color, invalid-size, invalid-proxy, reset-confirm, after-reset, draft-vs-external}.png`
- 数据：`f1\shots\autosave.json`、`messages.json`、`external2.json`、`reset-cancel.json`、`close-flush.json`、`close-flush2.json`

## 20.3 启动链 —— **通过**

**正常启动日志（INFO 级即可见，全部以 WARN 输出）**：
```
[startup] Seraphine Rust 2.1.0 (windows) starting
[startup] state dir: ...\Seraphine\app
[startup] state dir writable: yes
[startup] configuration read: yes
[startup] services initialised
[startup] webview2 runtime: present (158.0.4370.61)
[startup] setup hook running; config windows: 1
[startup] window main: created with the skin background
[startup] bundled artwork: \\?\...\target\release\theme-assets
[startup] artwork seeding: 0 copied, 148 already present, 0 failed
```
- `webview2 runtime: present (158.0.4370.61)`，**无原生提示框**，窗口正常创建。

| 子项 | 实测 | 结论 |
|---|---|---|
| 最小化 → 二次启动 | 最小化后 `ICONIC=True SIZE=160x28`；二次启动进程（pid 5904）自行退出；主窗口 `ICONIC=False VISIBLE=True 1150x835`；日志 `[startup] single instance hit: main window restored and focused`；进程仍只有原 pid | 通过 |
| 托盘隐藏 → 二次启动 | `closeToTray=true`（config 确认），`WM_CLOSE` → `VISIBLE=False` 且进程存活；二次启动 → `VISIBLE=True`；同一条日志命中；进程仍只有一个 | 通过 |
| 关闭立绘零读取 | 设置页关掉「主题立绘」→ 重载后冷启动计数 `sidebar_assets` 0 / `sidebar_asset` 0 / `theme_asset` 0；DOM 全为矢量占位（navSvg 15、heroSvg、无 ambient） | 通过 |
| 白闪（release） | miku / star / gwen 各 **0 帧**（90 帧/皮肤，MAX_WHITE 0.4097 / 0.4115 / 0.3611） | 通过 |

- 数据：`f1\shots\chain.json`、`zero.json`；白闪截图 `f1\white\wf-*-00.png`

## 20.4 回归 —— **通过（选中框宽度有偏差）**

| 项 | 实测 | 结论 |
|---|---|---|
| 侧栏宽度 | 展开 200 / 折叠 64（1134 与 368） | 通过 |
| 导航项 | 8 项（选中 80px、其余 40px），`position: sticky` 0 个，无横向溢出 | 通过 |
| **选中框尺寸** | **184×80**（未选中 164×40）；上轮为 199×80 / 179×40 | **偏差，见 §20.5** |
| 选中框其他指标 | 圆角 12px、立绘 64×64、内缩最小 **8px**（L/T/R/B 均 ≥8）、与相邻行**不相交**（8/8） | 通过 |
| 面积比 | 184×80 / 164×40 = **2.24×**（规格 2.22×） | 通过 |
| Tab 滚动归零 | 960×560 下设置页 `scrollTop=3502` → 切首页再回设置 → **0** | 通过 |
| 选择器 | 780×546 / 176 项；`js` → 10 项；`zzzz不存在` → 2 项 +「没有匹配项。」；取消不写入 | 通过 |
| 首页立绘 | 132×132，`skins/miku/follower-idle.png`（curated idle），氛围层同图（md5 一致） | 通过 |
| 沉浸式标题栏 | 0,0,1134×36，`position: absolute`、背景 `rgba(0,0,0,0)`，三按钮齐全，侧栏顶 = 0 | 通过 |
| 搜索 / SGP 分页 | 无客户端 | **未验证** |

## 20.5 风险与观察

1. **关闭窗口会丢失去抖窗口内的修改（需修复）**：文本 400 ms、开关 300 ms 去抖；在这段时间内点「关闭」，修改不会落盘（2/2 复现）。与实现注释的意图相反。修复方向：`CloseRequested` 先 `prevent_close`，让前端 flush 完成后再关（或前端改同步写）。
2. **选中框宽度 199 → 184**：`.sidebarInner` 新增 `scrollbar-gutter: stable`，`offsetWidth 199 → clientWidth 184`（预留 15px 滚动条槽），未选中行同步 179 → 164。面积比仍 2.24×（≈规格 2.22×）、圆角/内缩/不相交均正常；若设计要求严格 199×80，需要另行确认这 15px 的取舍。
3. **release 构建本机仍不稳**：本轮首次 `cargo build --release`（opt-level=2 + TAURI_CONFIG）再次 `rustc` 崩溃（`0xc0000005 STATUS_ACCESS_VIOLATION`），重试一次即成功。验收最后已用**默认配置 + opt-level=2** 重建 `target/release/seraphine-app.exe`（18,766,336 B），与团队 02:47 的原产物不是同一二进制；**安装包未受影响**（SHA-256 仍为 `3cec5c67…a5263bb`）。

## 20.6 未能验证

- 搜索 / SGP 分页（`matches_page` 依赖客户端连接）。
- 「关闭窗口丢失修改」在真实键盘输入下未复核（本轮用程序化 input 事件驱动，行为与真实输入一致）。
- 不同 DPI（本机 `devicePixelRatio = 1`）。

## 20.7 环境与清理

- 测试实例已全部停止；隔离目录保留在 `%TEMP%\seraphine-verify\f1\`（`local/`、`roaming/`、`shots/`、`white/`）。
- 用户真实 config 未改动（md5 `7cfcf9c7a090d739edfe99d43485d32c`）。
- 未提交、未打包、未签名、未发布；`updater/latest.json` 未动；未碰英雄联盟客户端或用户安装版。
- 安装包按指示未安装。

---

# 二十一、审美实机验收（2026-12-11）

## 21.1 环境与构建

- **真实 Tauri 窗口**（非无头）：`cargo build --release --features tauri/custom-protocol` + `CARGO_PROFILE_RELEASE_OPT_LEVEL=2` + `TAURI_CONFIG` 临时 identifier `com.seraphine.desktop.verifydesign`、CDP `--remote-debugging-port=9336`、`"create": false`。构建前已备份团队 04:58 的 release 产物（`%TEMP%\seraphine-verify\backup-exe\seraphine-app-team.exe`）。
- 隔离数据目录 `%TEMP%\seraphine-verify\f2\local`，`theme-assets` 取自 `rust/app/src-tauri/resources/theme-assets`（**166 文件**，含 `skins/grok` 17 槽位）。
- 安装包校验：`Seraphine Rust_2.1.0_x64-setup.exe` **34,769,898 B**，SHA-256 `e7689a38846e272e2010ec33d26b3722f5e6e4fb76bac33c365a08e21e5ea2c9` —— 与派发值一致。
- 4 套皮肤：miku / gwen / star / **grok（金发哥特 Ani）**。
- **DPI**：在真实窗口中用 `Emulation.setDeviceMetricsOverride({ width: 1134, height: 826, deviceScaleFactor })` 分别以 **1.25 / 1.5** 渲染（等价于 Windows 125% / 150% 缩放下同一逻辑窗口），另测 960 / 368 逻辑宽度。
- 截图全部在 `%TEMP%\seraphine-verify\f2\shots\`。

## 21.2 A. 视觉系统一致性（客观）

**1. 语义 token / 无硬编码色 —— 基本通过**
- `App.tsx / HomePage.tsx / SettingsPage.tsx / SearchPage.tsx / IconPickerDialog.tsx` 的 `makeStyles` 与 inline style 中 **hex 色值 0 处**。
- 仅 `App.tsx` 有 4 处 `rgba()` 字面量：`rgba(0,0,0,0.08)` / `rgba(0,0,0,0.14)`（标题栏按钮 hover/active 的中性叠加）、`rgba(247,247,247,0.80)`（`--s-bg-canvas` 回退）、`rgba(30,30,30,0.80)`（深色回退，皮肤激活时不可达）。**无品牌色硬编码**。

**2. 对比度 ≥4.5:1 —— 通过**（字形掩码法：正常截图 vs 文字全透明截图逐像素差）

| 皮肤 | 标题栏 | 侧栏（含页脚） | 选中行标签 | 正文 | 次级 | 主按钮（启用） |
|---|---|---|---|---|---|---|
| miku | **11.57** | 7.37 | 8.05 | 7.08 | ≥7.08 | 5.56 |
| gwen | **11.85** | 5.42 | 5.87 | 8.13 | ≥8.13 | 5.84 |
| star | **12.77** | 5.67 | 11.68 | 9.36 | ≥9.36 | 11.99 |
| grok | **13.44** | 5.08 | 9.60 | 7.20 | ≥7.20 | 5.76 |

- 唯一低于 4.5 的是**禁用态**「断开连接」1.65:1（`rgb(189,189,189)` on `rgb(240,240,240)`）——禁用控件豁免。

**3. 字号统一 scale（22/15/13/11/9）—— 不通过**
- 实测渲染字号：**12 / 13.3333 / 14 / 16 / 18 / 19 / 20 / 24 / 27** px（19/27 = 选中行 14/20 的 1.35×）。
- `docs/design/tokens.json` 的 `scale.typography`（h1 22 / cardTitle 15 / body 13 / muted 11 …）在 `styles.css` 与组件中**引用次数为 0**（`grep typography|--f-|fontSizeBase` 无结果）。UI 实际用的是 Fluent 的字阶。**规格与实现不一致**。

**4. 间距 4px 基准 —— 部分通过**
抽查：卡片内边距 `16px 18px`、区块间距 `16px`、侧栏 `padding 46px 0 10px`、`sidebarInner gap 6px` / `padding 0 10px`、标题栏 `paddingLeft 14px`、卡片内 `gap 10px`、`rows gap 6px 18px`、主区 `padding 36px 0 0`。
- 在 4 网格上：16 / 8 / 12 / 20 / 24 / 36；
- 不在 4 网格上：**6 / 10 / 14 / 18**（均属 2px 子网格，即 Fluent 的 spacing 体系）。抽查 20 处中约 6 处不在 4 网格。

**5. 圆角 ≤5 级 —— 通过（边界）**
数值级别：**4 / 8 / 10 / 12 / 16–20（卡片，按皮肤）** 共 5 级；另有 `999px`（pill）与 `50%`（圆点/头像）两种形状。弹窗 8px、控件 `--c-control-radius 10–12px`、选中框 12px、卡片 16/18/20px。

**6. 阴影 ≤3 级 —— 通过**
卡片阴影 1 级：`0 10px 24px rgba(品牌色, 0.08–0.10)`（4 套皮肤几何完全一致，只是同色系着色不同）；弹窗为 Fluent 的 `0 0 8px rgba(0,0,0,.12), 0 32px 64px rgba(0,0,0,.14)`，共 **2 级**，均为柔和低透明度。

**7. 图标同套 —— 通过**
16 个可见 SVG：**13 个 20×20** + 1 个 27×27（选中行 1.35×）+ 装饰性 96px 空态图 / 199×826 侧栏底纹。全部来自 `@fluentui/react-icons` 的线性图标，没有 16/18/24 混用。

## 21.3 B. 现代感（截图评审）

**8. 层级可辨 —— 部分通过**
画布（皮肤底色）→ 表面（白色卡片，半径 16–20 + 柔光阴影）→ 悬浮（弹窗白面 + 32/64px 阴影）三级清晰。
**但弹窗没有遮罩层（scrim）**：`[role="dialog"]` 的父链只有 `DialogSurface → FluentProvider`，高 z-index 元素里没有半透明背板，背景页面保持原亮度，层级只能靠阴影区分。

**9. 留白 —— 通过**
卡片内边距 16/18（≥12）；区块间距 16（≥16）；内容区左右各约 28px 边距；无贴边元素；标题栏 `paddingLeft 14`。

**10. 装饰克制 —— 部分通过**
装饰层几何面积：侧栏底图 199×826（占窗口 **17.5%**）+ 首页连接卡氛围层 878×166（**15.6%**）≈ **33%**，略高于 30%。
但氛围层 `opacity .36` + 白色遮罩 `0.9→0.62`，实际视觉很淡；文字对比度最低 5.08:1，**没有压字**。

**11. 动效 ≤400ms / 缓动统一 —— 不通过（严格口径）**
- 时长分布：`300ms`×7、`380ms`×7、`220ms`×4、`200ms`×4、`260ms`×1、**`420ms`×2、`500ms`×2、`620ms`×2**（跟随者位移/光晕/弹跳）。
- 缓动：`ease`×7、`cubic-bezier(.34,1.28,.64,1)`×7、`ease-out`×6、`cubic-bezier(.2,0,0,1)`×6、`cubic-bezier(.2,.9,.3,1.3)`×2、`ease-in-out`×1 —— **5 种曲线**。
- 命中项：hover / active 有底色反馈（标题栏按钮 `rgba(0,0,0,.08/.14)`）；`reduced-motion` 下 `0ms` 静止（此前已验证）。

**12. 选中态与留白协调 —— 部分通过**
选中行 184×80、圆角 12、相邻行被真实推开、立绘 64×64 内缩 8px、无相交、面积比 2.24×。
**但 4 字标签折行**：`游戏功能` 在选中行内渲染为 72×40（19px / 行高 20px / 两行），出现孤字「能」，视觉上不整齐。

**13. 角色立绘透明 —— 部分通过**

| 皮肤 | 立绘 | 尺寸 / 透明比 | 贴透明边缘的白色像素 | 判定 |
|---|---|---|---|---|
| miku | `skins/miku/follower-idle.png` | 640×640 / 77.3% | **1,612**（占不透明 1.7%） | **有白色贴纸描边** |
| gwen | `candidates/gwen/home/gwen-home-2.png` | 256×256 / 28.4% | **0** | 通过 |
| star | `skins/star/follower-idle.png` | 256×256 / 25.8% | **0** | 通过 |
| grok | `skins/grok/follower-idle.png` | 1024×1024 / 32.4% | **0** | 通过 |

- 四张图四角 alpha 均为 0（无白块背景）。miku 的白边来自其素材合集（Safebooru 贴纸风），现有 `drop-shadow` 未消除。

## 21.4 C. 布局

**14. 三档无横向溢出 —— 通过**

| 视口 | 文档溢出 | 侧栏溢出 | 内容区溢出 | 最小字号 |
|---|---|---|---|---|
| 1134×826 | 0 | 0 | 0 | 12px |
| 960×826 | 0 | 0 | 0 | 12px |
| 368×826 | 0 | 0 | 0 | 12px |
| 368 + 选择器弹窗 | 0 | 0 | 0 | 弹窗 339×594 @ (15,116)，右/下均不出界 |

DPI 1.25 / 1.5（同一 1134×826 逻辑视口）：文档/侧栏/内容溢出仍全为 0。

**15. 首屏密度 / 字号 ≥9 —— 通过（密度偏低）**
最小渲染字号 **12px**（≥9）。首屏只有「客户端连接」卡（166px）+「等待英雄联盟客户端」空态卡（262px），内容区高 790px，约 **40% 空白**，信息密度偏低。

## 21.5 D. 实机

**16. 截图清单 —— 通过**

每套皮肤：`<skin>-home-expanded.png`、`<skin>-home-collapsed.png`、`<skin>-settings.png`、`<skin>-picker.png`；另有 `<skin>-home-backdrop.png`（文字透明，供对比度计算）。

DPI / 布局对照：`dpi-125-home.png`、`dpi-150-home.png`、`layout-1134-home.png`、`layout-960-home.png`、`layout-368-home.png`、`layout-368-picker.png`、`label-wrapped.png`、`darkmode-preference.png`、`collapsed-strip.png`、`pickers-grid.png`、`hero-montage.png`。

**深色模式**：把 `theme.themeMode` 置为 `Dark` 后，画布仍为皮肤浅色（grok `#f6f2ea`）、`body` 背景 `rgb(246,242,234)`、无 dark class —— **皮肤强制浅色，行为符合预期**。

绝对路径：`C:\Users\Administrator\AppData\Local\Temp\seraphine-verify\f2\shots\`

## 21.6 16 条结论表

| # | 项目 | 结论 | 关键证据 |
|---|---|---|---|
| 1 | 语义 token / 无硬编码色 | 基本通过 | 5 组件 hex 0 处；App.tsx 4 处中性 rgba |
| 2 | 对比度 ≥4.5 | **通过** | 标题栏 11.57–13.44；侧栏 5.08–7.37；选中行 5.87–11.68；正文 7.08–9.36；主按钮 5.56–11.99 |
| 3 | 字号统一 scale | **不通过** | 实测 12/13.33/14/16/18/19/20/24/27；tokens 字阶引用 0 次 |
| 4 | 间距 4px 基准 | 部分通过 | 6/10/14/18 为 2px 子网格，抽查 20 处约 6 处离网 |
| 5 | 圆角 ≤5 级 | 通过（边界） | 4/8/10/12/16–20 共 5 级 + pill/50% |
| 6 | 阴影 ≤3 级 | **通过** | 卡片 1 级同几何同色系；弹窗 2 层 = 共 2 级 |
| 7 | 图标同套 | **通过** | 13×20px + 1×27px（选中 1.35×），全 Fluent 线性 |
| 8 | 层级可辨 | 部分通过 | 三级清楚，但**弹窗无 scrim** |
| 9 | 留白 | **通过** | 卡片内边距 16/18；区块间距 16；无贴边 |
| 10 | 装饰克制 | 部分通过 | 装饰几何面积 ≈33%（>30%），但视觉强度低、不压字 |
| 11 | 动效 ≤400ms / 缓动统一 | **不通过** | 420/500/620ms 超时；5 种缓动曲线 |
| 12 | 选中态协调 | 部分通过 | 184×80 + 内缩 8px；4 字标签孤字换行 |
| 13 | 立绘透明无白边 | 部分通过 | gwen/star/grok 白边像素 0；**miku 1,612** |
| 14 | 三档无溢出 / 弹窗不溢出 | **通过** | 三档溢出均 0；368 弹窗 339×594 在视口内 |
| 15 | 首屏密度 / 字号 ≥9 | 通过（密度偏低） | 最小字号 12px；首屏约 40% 空白 |
| 16 | 截图清单 + 深色 | **通过** | 4 皮肤 × 4 视图 + DPI/布局/深色共 30 张 |

## 21.7 审美扣分项与建议

| 优先级 | 问题 | 建议 |
|---|---|---|
| 高 | 字号体系未落地（tokens 22/15/13/11/9 与 Fluent 字阶不一致） | 二选一：把 `tokens.json` 改成 Fluent 梯度（12/14/16/20/24）并删除未用字阶；或用 CSS 变量把 h1/cardTitle/body 强制到 22/15/13 |
| 高 | 动效三档超 400ms（420/500/620）+ 5 条缓动 | 统一到 ≤400ms；进入用 overshoot、退出用 `ease-out`，其余场景复用同一曲线 |
| 中 | 4 字导航项孤字换行（游戏功能 → 「游戏功/能」） | 选中行内容区加宽，或选中态在 2 行时居中并禁止孤字（`text-wrap: balance`）；或把选中字号 19 → 17px 保持单行 |
| 中 | miku 立绘白描边（1,612 px） | 换无白边素材，或用内描边羽化（现有 `drop-shadow` 无效） |
| 中 | 弹窗无遮罩 | 加 `rgba(0,0,0,0.28)` scrim，弹窗层级更清楚 |
| 中 | 无客户端时选择器是 174 个空白方块 | 空图标时显示英雄名/首字占位或骨架，避免"空白网格"观感 |
| 低 | 间距 2px 子网格（6/10/14/18） | 若要严格 4px：6→8/4、10→8/12、14→12/16、18→16/20 |
| 低 | 装饰面积 33% | 侧栏底图略收窄或降不透明度到 0.28 |
| 低 | 首屏 ~40% 空白 | 空态卡缩小或并排一行提示，提高首屏密度 |

## 21.8 未能验证 / 环境

- **未能验证**：真实 Windows 显示缩放（125%/150%）下的**物理**像素渲染——本轮用 WebView2 的 `deviceScaleFactor 1.25/1.5` 等价模拟（CSS 视口不变、设备像素加倍），不是修改系统 DPI 后的重启实测。
- 未验证有客户端时的真实数据密度（无 LCU 连接，选择器/对局页为占位）。
- 未使用安装包安装（按要求用 release 产物 + 隔离数据目录）；安装包仅校验 SHA-256 与大小。

**环境与清理**
- 测试实例已停止；隔离目录保留在 `%TEMP%\seraphine-verify\f2\`。
- `target/release/seraphine-app.exe` 为验收用（临时 identifier + CDP）构建；团队 04:58 原产物已备份在 `%TEMP%\seraphine-verify\backup-exe\seraphine-app-team.exe`（SHA-256 `be63fbab…73cc5c`）。安装包未受影响（`e7689a38…e5ea2c9`）。
- 未改动仓库源码；未提交、未打包、未签名、未发布；未动 `updater/latest.json`；未碰英雄联盟客户端或用户安装版。

---

# 二十二、审美整改复验（2026-12-11）

## 22.1 环境与新包

- **真实 Tauri 窗口**：`cargo build --release --features tauri/custom-protocol` + `CARGO_PROFILE_RELEASE_OPT_LEVEL=2` + `TAURI_CONFIG` 临时 identifier + CDP `9336` + `"create": false`；隔离数据目录 `%TEMP%\seraphine-verify\f3\local`（theme-assets 166 文件，取自 `resources/theme-assets`）。
- **新包校验**：`Seraphine Rust_2.1.0_x64-setup.exe` **35,875,311 B**，SHA-256 `a5c70d0db0540d7167d0ab6cee1a59c149fb97060f3dea37672d16061da4d0f6` —— 与派发值一致。
- 团队原 release 产物已备份（`%TEMP%\seraphine-verify\backup-exe2\seraphine-app-team.exe`，SHA-256 `49774e17…079097`），复验后已还原。

## 22.2 逐项复验

**F-A 字号 —— 通过（1 处例外）**

| 位置 | 实测字号集合 |
|---|---|
| 首页（全部元素） | 12 / 13.3333 / 14 / 16 / 18 / 20 / 24 / 27 |
| 设置页 | 12 / 13.3333 / 14 / 16 / 18 / 20 / 24 / 27 |
| 选择器弹窗 | 12 / **13** / 14 / 18 / 20 / 24 |

- 与 `tokens.scale.typography`（caption 12 / body2 13.3333 / body 14 / subtitle 16 / heading 18 / title 20 / hero 24 / navSelected 18 / navSelectedIcon 27）**完全一致**；正文最小 12px ✓。
- **例外**：弹窗里无图标时的首字回退字号是 **13px**（`AssetImage` 的 `Math.max(11, round(size*0.32))`，size 40 → 13），不在梯度上（应取 12 或 13.3333）。

**F-B 动效 —— 通过**
- `data-motion=full` 下活跃 transition 时长：`0.38s`×9、`0.3s`×56、`0.26s`×2、`0.22s`×30、`0.2s`×16、`1e-05s`×8 → **最大 380ms ≤ 400ms** ✓（原 420/500/620 已消失）。
- 活跃曲线**只有 2 条**：`cubic-bezier(0.2, 0, 0, 1)`（106，`--s-ease-out`）、`cubic-bezier(0.34, 1.28, 0.64, 1)`（7，`--s-ease-spring`）✓。元素默认的 `transition-timing-function: ease` 是 CSS 初始值，不是实际使用的曲线。
- 动画：`followerGlowA 0.38s`、`followerPopA 0.38s`、`followerBreath 4.4s`（无限循环的待机呼吸，非交互动效）。
- `data-motion=reduce` 下全部 `0ms`（沿用前几轮结论）。

**F-C 4 字导航 —— 通过**

8 项 × 4 皮肤，选中态实测：

| 导航 | 宽度 | 字号 | 行高 | 行数 | 截断 | 与跟随者重叠 |
|---|---|---|---|---|---|---|
| 搜索信息 / 对局信息 / 游戏功能 / 云顶之弈 / 辅助工具 | 76px | 18px | 20px | 1 | 否（scrollWidth == clientWidth） | 否 |
| 首页 / 设置 | 40px | 18px | 20px | 1 | 否 | 否 |
| OP.GG | 55px | 18px | 20px | 1 | 否 | 否 |

- 行宽 184、`white-space: nowrap`，不再出现孤字换行。

**F-D 侧栏滚动穿透 —— 通过**
- 用 3 份克隆行强制溢出（`scrollTop 0 → 835`，maxScroll 835）：`.sidebarInner` 顶 = **46px**（36px 固定 spacer + 10px padding），首个完全可见行 top = 90。
- `elementFromPoint(100, 30)` = **DIV（`data-tauri-drag-region`）**，不是导航行；`elementFromPoint(100, 120)` = `BUTTON.fui-Tab`（点击不被拖拽区吞）。
- 滚到底的截图 `scroll-bottom.png`：标题栏区域没有出现任何导航行。

**F-E 弹窗遮罩 —— 通过**
- `.fui-DialogSurface__backdrop` 存在，`background-color: rgba(0, 0, 0, 0.28)`（`--s-dialog-scrim`）✓。
- 368 视口：弹窗 339×594 @ (15,116)，右侧余 15px、底部余 116px，文档溢出 0 ✓。

**F-F 硬编码色 + TftPage 段位色 —— 通过（页面级未验证）**
- 6 个组件 hex / rgba **全部为 0**（App / HomePage / SettingsPage / SearchPage / IconPickerDialog / TftPage）✓（上轮 App.tsx 的 4 处 rgba 也已清除）。
- `TftPage.tierColor()` 返回 `var(--s-tier-1..4)`；运行时变量值：

| 皮肤 | tier-1 | tier-2 | tier-3 | tier-4 |
|---|---|---|---|---|
| miku | `#6b8f8a` | `#14746c` | `#2f6f9e` | `#7b4fa8` |
| gwen | `#8a5666` | `#2e7d5b` | `#4a7fb5` | `#a8446a` |
| star | `#6a5c8e` | `#1e7a63` | `#5b3fb0` | `#b02a6a` |
| grok | `#756a5a` | `#1f5238` | `#3d6f8e` | `#7a1f2e` |

- 四套皮肤各不相同 ✓。**页面级未验证**：无 LCU 数据时 TFT 页只有空态（「最近 0 场 · 等待英雄联盟客户端」），没有段位卡片可看。

**F-G miku 白描边 —— 通过**
- 17 张 miku 素材逐像素检查（不透明近白像素且与透明区相邻）：合计 **6 个像素**（仅 `rest-gameinfo.png` 6，其余 16 张 0）。此前为 46,860 → 清除率 99.99%。
- 32px 侧栏与 132px 首页立绘肉眼无白边/白圈（`miku-edge-check.png`）。

**F-H 圆角 —— 通过**

| 皮肤 | 卡片圆角 |
|---|---|
| miku / gwen / star / grok | **16px** / **16px** / **16px** / **16px** |

- 控件 10px、弹窗 8px、选中框 12px；四皮肤卡片一致。

**F-I 装饰 —— 通过**
- 氛围层 `opacity: 0.28`（原 0.36）✓；装饰几何面积仍约 33%（只看不透明度）。
- 对比度未降：正文 7.17 / 8.23 / 9.50 / 7.33（上轮 7.08 / 8.13 / 9.36 / 7.20），侧栏 7.41 / 5.39 / 5.71 / 5.12。

**F-L 选择器首字 —— 通过**
- 无客户端时 174 个格子**全部显示英雄首字**（暗 / 傲 / 奥 / 百 …），底色 `--s-bg-placeholder`、字色 `--s-text-muted`、字号 13px（见 F-A 例外）。

## 22.3 必测回归

| 项 | 实测 | 结论 |
|---|---|---|
| 4 皮肤 × 展开/折叠 | 8 张截图齐全（`<skin>-home-{expanded,collapsed}.png`） | 通过 |
| 选中框 | 184×80、圆角 12px | 通过 |
| 立绘在框内 | 64×64，内缩 left 112 / top 8 / right 8 / bottom 8（最小 8 ≥ 4） | 通过 |
| 对比度（4 皮肤） | 标题栏 11.57/11.95/12.99/13.44；侧栏 7.41/5.39/5.71/5.12；选中行 8.05/5.87/11.68/9.60；正文 7.17/8.23/9.50/7.33；主按钮 5.56/5.84/11.99/5.76 | 通过 |
| 1134 / 960 / 368 | 文档·侧栏·内容溢出均 0；368 弹窗 339×594 不出界 | 通过 |
| DPI 1.25 / 1.5 | dpr 1.25 / 1.5，溢出均 0 | 通过 |
| 白闪（release） | miku/gwen/star/grok 各 **0 帧**（MAX_WHITE 0.4097/0.3611/0.4080/0.4097） | 通过 |
| 关闭立绘零读取 | `sidebar_assets` / `sidebar_asset` / `theme_asset` 全 0 | 通过 |
| 单实例 | 最小化 → 二次启动 `ICONIC=False 1150x835`；托盘隐藏 → 二次启动 `VISIBLE=True`；日志 `single instance hit: main window restored and focused`；全程只有 1 个进程 | 通过 |
| R1–R3 启动链 | 日志 `state dir / writable: yes / configuration read: yes / webview2 runtime: present (158.0.4370.61) / window main: created with the skin background / artwork seeding: 0 copied, 148 already present` | 通过 |
| 深色偏好 | `themeMode=Dark` 时画布仍为皮肤浅色、无 dark class | 通过 |
| **关闭窗口 flush（上轮失败项）** | 输入后 100ms 内点关闭 → 配置写入成功（`#5a9b3c`）；日志 `close requested: waiting for the settings flush`，1000ms 超时兜底 | **已修复** |

## 22.4 结论表（10 项整改 + 回归）

| 编号 | 项目 | 结论 | 实测值 |
|---|---|---|---|
| F-A | 字号对齐 tokens | 通过（1 例外） | 页面 12/13.33/14/16/18/20/24/27 = tokens；弹窗首字 13px 不在梯度 |
| F-B | 动效 ≤400ms + 2 曲线 | **通过** | 最大 380ms；活跃曲线 2 条 |
| F-C | 4 字导航单行 | **通过** | 8/8 单行、无截断、无重叠 |
| F-D | 侧栏滚动不穿透 | **通过** | 滚动边界 46px；y=30 命中 drag region |
| F-E | 弹窗遮罩 | **通过** | `rgba(0,0,0,0.28)`；368 不出界 |
| F-F | 无硬编码色 + 段位色 | 通过（页面级未验证） | 6 组件 hex/rgba = 0；4 套 tier 变量不同 |
| F-G | miku 白边 | **通过** | 边缘白像素 46,860 → **6** |
| F-H | 卡片圆角统一 | **通过** | 4 皮肤均 16px |
| F-I | 装饰更克制 | **通过** | opacity 0.36 → 0.28；对比度未降 |
| F-L | 选择器首字 | **通过** | 174 格显示首字 |
| 回归 | 12 项 | 全部通过 | 见 §22.3（含关闭 flush 已修复） |

## 22.5 残留问题 / 建议

1. **弹窗首字字号 13px 不在 tokens 梯度**（`AssetImage` 的 `Math.max(11, round(size*0.32))`）。建议改为 12px（caption）或 13.33px（body2），或在 tokens 里显式登记该尺寸。
2. **TftPage 段位色的页面级验证缺失**：无客户端时 TFT 页只有空态。变量已确认四皮肤不同，但「真实 UI 里切换皮肤看到段位色变化」需要在有对局数据的机器上补验。
3. **待机呼吸动画 `followerBreath` 4.4s 无限循环**：不属于交互动效，但若「动效 ≤400ms」按字面口径执行，它仍超时；建议在文档里明确「交互动效 ≤400ms，待机环境动效除外」。
4. 装饰层几何面积仍约 33%（本轮只降了不透明度）；如需严格 ≤30%，可再收窄侧栏底图。

## 22.6 未验证 / 清理

**未验证**
- TftPage 段位色的真实卡片渲染（无对局数据）。
- 真实系统 DPI 缩放（仍用 `deviceScaleFactor 1.25/1.5` 等价模拟）。
- 安装包未安装（仅校验 SHA-256 与大小）。

**清理**
- 测试实例已停止；隔离目录 `%TEMP%\seraphine-verify\f3\` 保留取证（`shots/`、`white/`）。
- 团队 release 产物已还原（SHA-256 `49774e17…079097`）；新安装包未受影响（`a5c70d0d…da4d0f6`）。
- 未改源码；未提交/打包/签名/发布；未动 `updater/latest.json`；未碰英雄联盟客户端或用户安装版。
