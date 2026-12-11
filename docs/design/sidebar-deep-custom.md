# 侧边栏深度定制（背景 + Q版跟随者）

- 日期：2026-12-09（第三轮：真实 curated 实跑 + 剪影默认关闭 + 白描边处理）
- 范围：仅侧边栏（`rust/app/src/App.tsx` 侧边栏部分、`styles.css`、侧边栏模块、素材槽位读取）。
- 状态：**未提交、未打包、未发布**；未修改 `docs/design/` 已有文件（本文件为新增）。
- 动因：用户否决「只换颜色」，原话「我希望你做成一个有背景，各个功能按钮在点击的时候有对应 Q版人物跟随，真正意义上的深度定制，而不是换个颜色」。

## 1. 结构

```
<nav class="sidebarShell" data-collapsed>          200px / 64px，position:relative，overflow:hidden
  <SidebarBackground/>                              z-index 0，绝对定位，不接收指针事件
  <div class="sidebarInner">                        z-index 1
    折叠按钮（40×40）
    TabList（8 项，每项 min-height 40px）
      <Tab>
        展开态：Fluent 线性图标 + 文案
        折叠态：**不渲染图标、不渲染文案**，只有居中的 Q版角色
        <span class="navChibiSlot" data-nav-chibi="<id>">   32px 常驻角色 A（选中时淡出）
    <div class="sidebarFooter">                     半透明底板（保证底部文字对比度）
    <SidebarFollower/>                              z-index 2，唯一的一个「跟随者」，用角色 B
```

## 2. 素材槽位（两个根目录，清单驱动）

所有路径相对 `%LOCALAPPDATA%\Seraphine\app\theme-assets\`。

| 根目录 | 清单 | 优先级 |
| --- | --- | --- |
| `skins/<skin>/manifest.json` | curated，两种形状都支持（见下） | **最高** |
| `candidates/<skin>/<dir>/<file>` | `candidates/manifest.json`（数组：`{ id, file, … }`） | 次之 |

curated 清单支持两种形状，**对象字段覆盖 `items` 清单**（`items` 是资产清单，不能顶掉真实槽位）：

- 对象：`follower.idle`、`follower.poses.<nav-id>` → 跟随者；`nav.<nav-id>.rest`（别名 `badge`）→ 常驻位；
  `nav.<nav-id>.bg` → 该项专属背景；`sidebar.bg` → 皮肤级背景。
- 数组：`[{ "nav": "<nav-id>|idle", "file": "…", "rest": "…", "bg": "…" }]`。

规则：`follower.poses.<id>` → 跟随者，`nav.<id>.rest` → 常驻位；`rest` 缺失时回退为与跟随者同图。
curated 一旦对某一行有话说，该行的两个槽位都来自 curated，候选被丢弃。

- 槽位语义：单项角色 `<nav-id>/`、共享池 `_shared/`（别名 `shared`/`_common`）、
  背景 `_backgrounds/`（别名 `_background`/`background`/`_bg`/`bg`）。
- `nav-id` = `home` / `search` / `gameinfo` / `functions` / `opgg` / `tft` / `auxiliary` / `settings`；
  `functions` 额外接受 `gamefunctions`、`game-functions`、`game_functions`。
- **每个槽位都与磁盘真实文件核对**：清单指向缺失文件的条目被跳过（4 个 Rust 用例覆盖）。
- curated 路径按 `skins/<skin>/<p>` → `<p>` → `skins/<p>` → `candidates/<p>` 依次尝试，取第一个真实存在的文件。
- 安全：相对路径按 `/` 分段校验（段数 ≤6、每段 ≤64 字符、仅 `[A-Za-z0-9._-]`、拒绝 `.`/`..`、
  扩展名白名单 png/jpg/jpeg/webp），再 `canonicalize` 并要求落在 `theme-assets/` 内，单文件 ≤10MB。
- `source` = `curated` / `manifest` / `scan` / `none`。

Rust 命令：`sidebar_assets(skin)` → `SidebarAssetIndex`，`sidebar_asset(rel)` → data URL。
前端：`sidebarArt.ts`（`resolveSlots` 纯函数 + `loadSidebarArt` 带缓存，失败永不抛错）。

### 2.1 每项最终用了哪张图（语义匹配度）

候选由采集成员按语义放进 `<skin>/<nav-id>/`；**第 1 张 = 常驻位 A，第 2 张 = 跟随者 B**。

**gwen**（Riot 官方 Q版表情，256×256 RGBA）

| 导航 | 常驻 A | 跟随者 B | 匹配度 |
| --- | --- | --- | --- |
| 首页 | `gwen-home-1` Gwen 剪刀手势 | `gwen-home-2` Gwen 抱小格温 | 语义匹配（待机看板娘） |
| 搜索信息 | `gwen-search-1` Neeko 找人 | `gwen-search-2` Yuumi 点赞 | 语义匹配（"找人"=搜索） |
| 对局信息 | `gwen-gameinfo-1` 剑姿势 | `gwen-gameinfo-2` Jinx 开打 | 语义匹配（持剑/战报） |
| 游戏功能 | `gwen-gamefunctions-1` 厨师 | `gwen-gamefunctions-2` 打字 | **仅风格匹配**（无扳手/工具） |
| OP.GG | `gwen-opgg-1` 图钉 | `gwen-opgg-2` Seraphine 麦克风播报 | **仅风格匹配**（无数据板） |
| 云顶之弈 | `gwen-tft-1` Gwen 坐骑 | `gwen-tft-2` 咖啡甜心 Annie 蛋糕大战 | 语义匹配（小小英雄/坐骑） |
| 辅助工具 | `gwen-auxiliary-1` Gwen 爱心手 | `gwen-auxiliary-2` Vex 递蛋糕 | **仅风格匹配**（无魔法书） |
| 设置 | `gwen-settings-1` Gwen cosplay 剪刀 | `gwen-settings-2` Vex 庆祝 | **仅风格匹配**（无齿轮） |

**star**（Riot 官方 Q版表情）

| 导航 | 常驻 A | 跟随者 B | 匹配度 |
| --- | --- | --- | --- |
| 首页 | `star-home-1` 星守 Jinx | `star-home-2` 星守 Syndra 抱星 | 语义匹配 |
| 搜索信息 | `star-search-1` Zoe | `star-search-2` Zoe 大笑 | **仅风格匹配**（无放大镜） |
| 对局信息 | `star-gameinfo-1` 星守 Jinx | `star-gameinfo-2` 星守 Syndra | 语义匹配（战报） |
| 游戏功能 | `star-gamefunctions-1` Zoe | `star-gamefunctions-2` Lux+Pengu | **仅风格匹配** |
| OP.GG | `star-opgg-1` Soraka 祈愿三星 | `star-opgg-2` Soraka 星星 | 语义匹配（数据/评分） |
| 云顶之弈 | `star-tft-1` Lux+Pengu 小小英雄 | `star-tft-2` Ahri 狐狸 | 语义匹配 |
| 辅助工具 | `star-auxiliary-1` Soraka 祈愿 | `star-auxiliary-2` Ahri | 语义匹配（辅助/魔法） |
| 设置 | `star-settings-1` Zoe | `star-settings-2` Soraka 星星 | **仅风格匹配** |

**miku**（Safebooru `hatsune_miku_graphy_collection` 系列，640×640 RGBA，**全部 rating=q**）

| 导航 | 常驻 A | 跟随者 B | 匹配度 |
| --- | --- | --- | --- |
| 首页 | `miku-home-1` 挥手 | `miku-home-2` 背包 | 语义匹配（待机） |
| 搜索信息 | `miku-search-1` 持放大镜 | `miku-search-2` 变装 | 语义匹配（放大镜） |
| 对局信息 | `miku-gameinfo-1` 持剑 | `miku-gameinfo-2` 剑动作 | 语义匹配 |
| 游戏功能 | `miku-gamefunctions-1` 魔法帽+杖 | `miku-gamefunctions-2` 魔法杖 | 语义匹配（魔法杖） |
| OP.GG | `miku-opgg-1` 持书 | `miku-opgg-2` 书本+帽 | 语义匹配（书=数据） |
| 云顶之弈 | `miku-tft-1` 小熊/月 | `miku-tft-2` 皇冠 | 语义匹配（皇冠=小小英雄） |
| 辅助工具 | `miku-auxiliary-1` 持勺 | `miku-auxiliary-2` 麦克风 | **仅风格匹配**（无魔法书） |
| 设置 | `miku-settings-1` 变装 | `miku-settings-2` 耳机麦克风 | **仅风格匹配**（无齿轮） |

**背景**：三套皮肤当前都用 `_backgrounds/` 第 1 张（`gwen-bg-1` / `star-bg-1` / `miku-bg-1`）作最底层，
没有 `nav.<id>.bg` 专属背景，因此选中项背景走「当前项角色图模糊放大 + 遮罩」。

**miku 现已全部来自 curated**（`skins/miku/`，17 张：`follower-*` 9 张 + `rest-*` 8 张），
`source = curated`；实测 8 行常驻位 = `rest-<nav>.png`、跟随者 = `follower-<nav>.png`，
与 curated 清单的 md5 逐张核对一致，不再使用 candidates 的 58 张候选。

## 3. 槽位为空时的兜底

`chibiFigure.tsx`：内联 SVG 角色（后发 / 身体 / 手臂 / 头 / 刘海 / 眼睛高光 / 腮红 / 嘴 / 发饰 / 道具）。
**仅在某个槽位完全没有图时**才会出现；三套皮肤当前 8 项都有真实素材，正常运行时不会看到它。

## 4. 背景（随选中项变化）

层序（自下而上）：

1. 皮肤渐变 `--s-sidebar-bg`（始终）；
2. 皮肤级背景图 `sidebarBgBase`（`_backgrounds` / `sidebar.bg`），`opacity .2`；
3. **当前选中项背景** `sidebarBgNav`：有 `nav.<id>.bg` 时直接铺（`isPhoto`）；否则用该项**跟随者角色图**
   做 `blur(26px) saturate(1.3) + scale(1.55) + opacity .36`；
4. 可读性遮罩 `sidebarBgScrim`（`--s-sidebar-scrim`）；
5. 底部剪影 `sidebarBgSilhouette`：**默认不渲染**（第三轮裁决）。代码与 CSS 保留，
   `SidebarBackground` 的 `showSilhouette` 属性是开关（默认 `false`）。实测开着时模糊背景 + 暗色剪影叠在一起发闷，
   关掉后下半部分是一整片干净的模糊背景，不需要额外补装饰。

## 5. 跟随者（核心）

- 只有一个 `.sidebarFollower` 元素，绝对定位在 `.sidebarInner` 内，用
  `transform: translate3d(x, y, 0)` 停在选中行的槽位上；`transition: transform 420ms cubic-bezier(.22,1,.36,1)`。
- 切换导航项 → `useLayoutEffect` 重新测量目标槽位 → 位置变化触发位移过渡。
- 两层叠放的 `.followerArt`（`.isCur` / `.isPrev` 交替），切换时旧图淡出、新图淡入。
- **常驻位用候选 A、跟随者用候选 B**，所以「跟随」读起来是另一个姿势/角色走过来，而不是把同一张图放大；
  只有 1 张候选时两者回退到同一张。
- 选中行的常驻角色同时淡出（`opacity: 0; scale(.78)`）。
- 测量时跳过 Fluent 为非选中项渲染的 `content--reserved-space` 隐藏副本。

## 6. 动效

| 效果 | 实现 | 约束 |
| --- | --- | --- |
| 位移跟随 | `.sidebarFollower` 的 `transform` 过渡 | transform |
| 点击反应 | `.followerPopA/B`（scale 0.7→1.12→0.94→1，rotate −10°→5°→−2°→0，opacity 0.2→1） | transform + opacity |
| 点击高亮 | `.followerGlowA/B`（opacity 0→0.95→0.34，scale 0.55→1.08→1） | transform + opacity |
| 空闲呼吸 | `.followerBreath`（translateY 0→−2.5px，scale 1→1.035，4.4s 无限） | transform |
| 背景交叉淡入 | `.sidebarBgNav` / `.sidebarBgSilhouette` 的 `opacity` 过渡 | opacity |
| 悬停 | 常驻角色 `opacity .8→1`、`scale 1→1.14` | transform + opacity |

角色图带静态 `filter: drop-shadow(0 1px 1.5px …)`（`--s-chibi-shadow`，随皮肤换色）——
curated 素材外围有一圈白色贴纸描边，在浅色画布上看不出，但在选中行的着色底和模糊背景上会显成一圈白晕；
加一层极淡的深色投影后，白描边读起来是「有意的贴纸边」而不是瑕疵。静态滤镜，不参与动画。

- A/B 两套**内容相同**的关键帧：切换 `animation-name` 即可重启动画，而不必卸载元素。
- 动效静止判定由根元素的 `data-motion` 接管（见 §10）；`prefers-reduced-motion: reduce`
  的媒体查询保留为**首帧兜底**，只在属性尚未写入时生效。

## 7. 本轮修掉的两个缺陷

1. **`--c-nav-item-active-text` 一直没生效**：Fluent 把选中态文字色写在内部 `.fui-Tab__content` 上
   （后代选择器，优先级高于按钮自身的 `color` 继承）。现补了
   `.sidebarShell [role="tab"][aria-selected="true"] .fui-Tab__content, … .fui-Tab__icon { color: var(--c-nav-item-active-text) }`。
   随之把 gwen 的该 token 由 `#8E3F5B` 压深到 `#6B2F45`（否则 gwen 选中行会从 11.11:1 掉到 5.68:1）。
2. **跟随者拿不到后到的素材**：交叉淡入状态只比较 `navId`，素材在首帧之后到达时被忽略，
   结果一直显示自制矢量占位。现改为同时比较 `navId` 与 `url`。

## 7.1 图标口径（现状）

- **展开态（200px）**：导航项保留 Fluent 线性图标（`@fluentui/react-icons`）+ 文案 + 右侧 Q版角色。
- **折叠态（64px）**：`App.tsx` 里 `icon={collapsed ? undefined : item.icon}`，
  **不再渲染线性图标**，也不渲染文案；该行只剩居中的 30px Q版角色，选中时由 42px 跟随者覆盖。
  折叠按钮与底部两个圆钮（修复 / 重启客户端）仍然使用 Fluent 图标，它们不是导航项。

## 8. 与既有能力的关系

- 未改 `theme.ts` 的品牌 token 修正成果；未改首页与其余页面；未新增 npm 依赖。
- 「主题立绘」关闭（`config.theme.show_art = false`）时**完全不加载侧边栏素材**：
  `App.tsx` 用 `artEnabled = config !== null && showArt` 把 `loadSidebarArt` 挡在配置读回之前，
  不调用 `sidebar_assets` / `sidebar_asset`，不读文件、不生成 data URL；重新打开后从内存缓存恢复。
- 素材缓存（`assetCache.ts`）在原有「条目数上限 600」之外增加**字节预算**：
  `maxBytes = 32 * 1024 * 1024`（按 data-URL 字符数计，base64 是 ASCII，1 字符 = 1 字节载荷）。
  超出时按 **LRU** 淘汰（Map 插入序即访问序，命中时重新插到队尾，队首先淘汰），
  直到条目数与字节数两个预算同时满足。防止长时间运行后内存只涨不降。
- 背景 `<img>` 全部带 `decoding="async"`，切换导航时不阻塞解码。
- 「主题立绘」开关（`config.theme.show_art`）关闭时，侧边栏图片槽位一并停用，只保留程序化背景与自制占位。
- Tab 切换滚动归零（`contentRef.scrollTo({top:0})`）未受影响。
- 导航项高度 40px、触控目标 40px、侧栏 200/64px、无 `position: sticky` 均保持。

## 9. 已知缺口

1. **gwen / star 是「角色聚类」不是同一角色**：官方 Q版池里 Gwen 只有 5 张、咖啡甜心只有 Annie / Vex，
   星守是 Jinx / Syndra / Zoe / Soraka / Ahri / Lux+Pengu。8 项无法由同一角色覆盖。
2. **miku 全部 rating=q**，且 Safebooru 无 author 字段，无法逐张确认作者。
3. **精确道具缺失**：扳手 / 齿轮 / 图表 / 望远镜在官方池与 miku 检索里都是 0 命中，
   相关项已在 §2.1 标注为「仅风格匹配」。
4. **专属背景槽位 `nav.<id>.bg` 当前全空**，三套皮肤都走「角色图模糊放大」。
5. **底部剪影偏灰**，与模糊背景叠在一起时仍偏闷；它是可选项，如不需要可直接删掉
   `SidebarBackground` 里的两组 `.sidebarBgSilhouette`。
6. 常驻角色只有 32px（200px 侧栏宽度所限），道具与表情细节偏小。
7. curated 的 `nav.<id>.bg` 与 `sidebar.bg` 仍为空（清单里 `sidebar.bg` 是 `null`），
   专属背景槽位这条路径只有单测覆盖，没有真实数据。
8. curated 的 miku 素材带白色贴纸描边（合集统一特征），已用 `drop-shadow` 处理；
   但在**深色背景**下白描边仍会比较显眼——侧边栏目前没有深色背景，暂未触发。

## 10. 应用内动画开关（2026-12-10）

- 配置：`personalization.animationMode`（Rust `animation_mode`，默认 `system`，旧配置缺字段时回退 `system`）。
- 判定（`src/motion.ts`）：`always` → `full`；`system` → 系统 `prefers-reduced-motion: reduce` 为真时 `reduce`，否则 `full`。
  **不修改任何系统设置**，只读取并监听 `matchMedia("(prefers-reduced-motion: reduce)")` 的变化。
- 发布：`data-motion="reduce" | "full"` 写在 `document.documentElement` 上。
  `main.tsx` 在首帧前按默认模式写一次，`App.tsx` 拿到配置后持续同步。
- 样式（`styles.css`）：`[data-motion="reduce"]` 规则接管全部静止判定；
  原 `@media (prefers-reduced-motion: reduce)` 规则加 `:root:not([data-motion])` 前缀，
  只在属性尚未写入时兜底，因此「始终开启」可以覆盖系统偏好。
- 设置页：「外观 → 动画效果」下拉（跟随系统（默认）/ 始终开启）+ 一句中文说明。
- 实测（无头 Chromium，`data-motion` 实测值）：
  `system+reduce → reduce`（位移/淡入/弹跳/呼吸全部静止）；`always+reduce → full`；
  `system+no-preference → full`；`always+no-preference → full`。
  默认模式与改造前完全一致。

## 11. 首页立绘（2026-12-10）

- 立绘由 72×72 / 圆角 12 改为 **132×132 / 圆角 16**（`.homeHeroSlot`，
  `max-width: 100%` + `aspect-ratio: 1`，行宽不足时等比缩小而不是横向溢出）。
- 「客户端连接」卡片叠加**同一张立绘**的模糊氛围层（`.homeAmbient`：绝对定位、
  `blur(26px) saturate(1.3)` + `scale(1.55)` + `opacity .36`），再盖一层可读性遮罩
  `--s-home-scrim`。两层都不占布局，不新增任何块或间距。
- 素材优先级：curated 首页行立绘（侧边栏已解析，**不额外读文件**）→ 缓存 hero 图 → 占位。
  `home.hero` 与 `follower.idle` 目前**没有**被 `sidebar_assets` 暴露（`SidebarAssetIndex`
  无对应字段），本轮纯前端无法读取，故以首页行立绘作为 curated 来源。
- 关闭「主题立绘」时零加载：`useHomeArt` 不调用 `theme_asset`，`App.tsx` 不调用
  `sidebar_assets` / `sidebar_asset`，实测 0 个 `theme-assets` 请求。
- 等待配置 / curated 索引期间（`homeArtPending`）不读 hero 文件，避免闪图与多余读取。

## 12. star curated 接入确认（2026-12-10）

- 未改代码。`skins/star/manifest.json` 的 8 个导航 id 全部为规范 id（`home` / `search` /
  `gameinfo` / `functions` / `opgg` / `tft` / `auxiliary` / `settings`），无需别名；
  清单引用的 17 个文件在磁盘上全部存在；形状（`items` + `follower.poses` + `nav.<id>.rest`）
  与 Rust 用例 `curated_object_fields_win_over_the_items_inventory` 覆盖的形状一致。
- `cargo test --bin seraphine-app` 21 passed、`cargo test -p seraphine-core --lib` 47 passed。

## 13. 评审 / 验收待修项（2026-12-10 第二轮）

### 13.1 动画开关（F1 / F4）

- **OP.GG 独立窗口接入**：`OpggWindow.tsx` 与主窗口同一套逻辑——`readSystemReduced` 初值 +
  `subscribeSystemReduced` 订阅（卸载时退订）+ `motionForConfig` → `applyMotion`，
  并在配置到达后写入缓存。实测（无头 Chromium，OP.GG 窗口）：
  `system+reduce → reduce` → 系统改为 no-preference → `full` → 改回 reduce → `reduce`
  → 收到 `config://changed`（模式改为 always）→ `full`。
- **首帧缓存**：`motion.ts` 新增 `cachedAnimationMode()` / `cacheAnimationMode()`，
  键 `seraphine.animationMode`，与 skin 的做法一致；`main.tsx` 首帧即按缓存发布。
  只有配置到达后才写缓存（避免启动时用默认值覆盖用户选择）；存储不可用时降级为 `system`。
  `motion.test.ts` 补了 legacy `addListener` 分支与缓存读写/降级用例（12 例）。

### 13.2 首页行宽（F2）

- 立绘槽位由 `width:132px; flex:0 1 auto` 改为 `flex: 1 1 0; max-width:132px; min-width:48px`：
  它的**假设主尺寸**被 `min-width` 夹到 48px，因此只要文字 + 间距 + 48px 能放进一行，
  立绘就留在首行等比缩小，不再独占一行把卡片撑高。
- 整行去掉 `flexWrap: wrap` 在 368（行宽 74px）下做不到：≥72px 立绘 + 两个按钮无法放进一行，
  只会把按钮裁掉。保留换行后实测：
  960 → 立绘 132×132、与文字同一行、卡片 166px、无溢出；
  368 → 立绘 48×48、与文字同一行、按钮换到第二行、卡片 368px（与改动前 72px 基线相同，
  比 132px 换行时的 426px 少 58px）；card 114/110、main 268/168、root 368/368 与基线完全一致。

### 13.3 选中导航行文字色（F3）

- **未复现**：生产构建与 vite dev 下，无头 Chromium 读到的选中行 `button` / `.fui-Tab__content` /
  `.fui-Tab__icon` 计算色三套皮肤分别为 `#08312f` / `#6b2f45` / `#120616`，
  全文档不存在 `rgb(36,36,36)` 节点。匹配规则里我方规则（0,4,0）排在 Fluent
  `.ffplhdr .fui-Tab__content`（0,2,0）之后并胜出。
- **加固**：选择器由「`.fui-Tab__content` / `.fui-Tab__icon`」改为
  「选中行本身 + 其所有后代」并加 `!important`——不再依赖 Fluent 内部类名，
  也不再依赖 Griffel 的注入顺序；隐藏的 `fui-Tab__content--reserved-space` 副本一并覆盖。
- **回归护栏**：`scripts/check-sidebar-contrast.mjs` 新增断言，规则必须指向
  `--c-nav-item-active-text`（已接入 `npm test`）。

### 13.4 索引补 `home.hero` / `follower.idle`（F5）

- `SidebarAssetIndex` 新增 `hero` / `idle`（各一个 `Option<String>`，camelCase 序列化）。
  `hero` 取自 `nav.home.hero`、顶层 `hero`（字符串或 `{file}`）或 `items[].hero`；
  `idle` 取自 `follower.idle` 或 `items[].nav = "idle"`。两者都经
  `resolve_curated_path` 与磁盘核对，指向缺失文件时保持 `None`。
- 前端优先级改为：curated `home.hero` → curated `follower.idle` → 缓存 hero 图 → 占位
  （`homeArtPath()` 纯函数 + 4 条断言）。实测：miku / star → `skins/<skin>/follower-idle.png`，
  gwen（无 curated）→ `gwen-hero.jpg`，注入 hero 槽位时 hero 胜出；氛围层始终用同一张图。
- Rust 新增 2 条用例（`curated_hero_and_idle_slots_are_exposed`、
  `nav_home_hero_and_missing_slots_are_skipped`），`cargo test --bin seraphine-app` 23 passed。

### 13.5 校验与解码（F6）

- `check-sidebar-contrast.mjs` 新增首页遮罩对比度：按「纯黑立绘像素 × `.homeAmbientArt` 的
  opacity → 逐个 `--s-home-scrim` 色标合成」取最暗背景，对 `--s-text-primary` /
  `--s-text-secondary` 取最小对比度。实测 miku 5.57:1、gwen 6.57:1、star 7.16:1（门槛 4.5:1）。
- 侧边栏与首页的 `<img>` 全部补 `decoding="async"`（`SidebarChibi` / `SidebarFollower` / `ThemeArt`）。

## 14. 首页素材优先级修正 + 启动白闪（2026-12-10 第三轮）

### 14.1 G1 首页立绘优先级（修 F5 回归）

F5 的新优先级让 gwen（无 curated）落到了缓存 hero 照片，丢掉了 Q版贴纸。
现改为四级：

1. curated `home.hero`；
2. curated `follower.idle`；
3. **首页行立绘**（`nav.home` 的跟随图，其次常驻图；curated 或 candidates 均可）；
4. 缓存 hero 图 → 占位。

`homeArtPath()` 是纯函数（`sidebarArt.ts`），`loadSidebarArt` 用它解析成 `SidebarArt.home`，
首页与氛围层共用同一个已解析 URL。实测：miku → `skins/miku/follower-idle.png`、
star → `skins/star/follower-idle.png`、**gwen → `candidates/gwen/home/gwen-home-2.png`（Q版恢复）**、
注入 hero 槽位时 hero 胜出；关闭立绘仍然 0 个 `theme-assets` 请求。

### 14.2 G2 启动白闪

- **Tauri 2.12.7 / tauri-utils 2.10.4 支持创建时背景色**（已查源码，不是凭记忆）：
  - `tauri-utils-2.10.4/src/config.rs`：`WindowConfig.background_color: Option<Color>`
    （`#[serde(alias = "background-color")]`），`Color` 可由 `#RRGGBB` 字符串反序列化；
  - `tauri-2.12.7/src/webview/webview_window.rs:1248`：
    `WebviewWindowBuilder::background_color(color)`，同时设置 window 与 webview 两层；
  - `tauri-2.12.7/src/app.rs` 的 `setup()`：**先**按 `WindowConfig.create` 建窗，**再**跑用户
    `setup` 钩子——这正是「窗口先白、颜色后补」的根因。
- 做法（最小改动）：`tauri.conf.json` 主窗口加 `"create": false`；
  `setup` 里用 `WebviewWindowBuilder::from_config(app.handle(), window_config)` 读**同一条**
  配置建窗（标题/尺寸/最小宽高/居中/无边框/阴影/透明全部不变），建之前
  `.background_color(skin_window_color)`。皮肤色来自启动时已读到的配置，
  `skin == "none"` 时不设置，保持原透明路径；`apply_skin_window_color` 仍照旧执行。
- 回归护栏：`window_config_tests::main_window_is_built_by_setup` 断言 `create == false`
  且标题/最小宽度/无边框未被改动。
- **真实窗口冷启动逐帧实测**（`PrintWindow` 抓窗口自身像素，不受遮挡/位置影响，
  白 = 三通道均 ≥250，采样步长 4px）：
  - 修复前（`create: true`）：**21 帧纯白，跨度 238ms**（ratio 0.972），与验收的 205–229ms 同量级；
  - 修复后（`create: false`）：**0 帧纯白**，最大 ratio 0.3462（已绘制界面里的白卡片）。
  - 复测后已把 `tauri.conf.json` 恢复为修复状态并重新构建，用户 `config.json` mtime 未变。

## 15. 选中项真实放大（2026-12-10 第四轮，用户两轮反馈后定稿，待最终确认）

上一版「绝对定位高亮框盖在选中行背后」被否决（框变大但侧边栏总高度不变、相邻菜单拥挤），
改为**选中行本身真的变大**把邻居推开；用户随后要求「面积 ≥2×、圆角收小、gwen 改粉色」。

- **移除** `SidebarHighlight.tsx` 与 `.navHighlight` 覆盖层。
- **面积 ≥2×**：选中行 **199 × 80**（15 920 px²）对比未选中行 179 × 40（7 160 px²）= **2.22×**。
  高度由 `--s-nav-active-height: 80px` 控制；宽度受轨道 padding box 限制（199px），
  用 `margin-inline: -10px` 吃满 padding box，不外溢、不产生横向滚动。
- **框体**：行自己的 `::before` 绘制（圆角 **12px** + `var(--s-sidebar-glow)` 光晕），
  用 `opacity` 淡入；**圆角由 18px 收小到 12px**，竖向强调条（Fluent 的 `::after`）
  改为 `top/bottom: 16px; left: 3px; border-radius: 999px`，不再顶到圆角弧线。
- **内容放大**：标签 14 → 19px、图标 20 → 27px、跟随者 48 → 64px（折叠态 42 → 56px）。
  约 1.35× 而非建议的 1.5×：1.5× 的图标+标签+角色需要约 212px，而框宽上限是 199px。
- **动效**：展开 380ms `cubic-bezier(0.34,1.28,0.64,1)`（轻微回弹），收起 300ms
  `cubic-bezier(0.2,0,0,1)`；过渡写在目标态上；相邻项由同一次布局变化推动，天然同步；
  文字色/光晕 200ms ease-out。跟随者逐帧测量锚点（rAF），`reduce` 时直接落位。
- **折叠态**：`margin-inline: -8px; padding-right: 10px`，框 59 × 80，`shellOverflowX = 0`。
- **实测**：三套皮肤选中行 199×80 / 未选中 179×40 / 面积比 2.22；导航列表高度 320 → 360（+40px）；
  框内文字对比度 miku 10.45:1 / gwen 7.42:1 / star 6.10:1；过渡帧 h=40→65→77→81→81→80
  （回弹后落定 80）；368 视口 `shellOverflowX=0`、`rootOverflowX=0`；reduce 下三帧均 h=80。
- **gwen 改粉色主调**（H3）：canvas `#FDEDF2`、surface `#FFFAFB`、标题栏 `#A8446A`、
  文本 `#43202B`/`#6B3A48`/`#8A5666`、强调 `#E8829F`/`#A8446A`/`#F9D6E0`、
  边框 `#F2CFD9`/`#E7B3C2`；已同步 `theme.ts`、`styles.css`、`tokens.json`、`design.md`、
  `themes.md`、`index.html` 首帧色表。两个校验脚本通过（gwen 选中行 7.42:1、首页卡 6.40:1）。

## 17. 跟随者必须落在选中框内（2026-12-10 缺陷修复 + 自动护栏）

**缺陷**：选中「搜索信息」「云顶之弈」等项时，立绘没有落在选中框内，而是挂在框的右下方、
压到下一行。

**根因**：跟随者原先按**常驻槽位**（`[data-nav-chibi]`）的中心定位。框体从 40px 长到 80px
之后，槽位中心不再是框体中心；更关键的是点击瞬间测量到的是**尚未长高的行**（40px），
`followerBox` 于是把立绘夹到 `40 − 8 = 32px`，落点偏低。

**修复**：
1. 定位改为按**选中行自身**（即框体）计算，不再用槽位：新模块 `followerLayout.ts`
   提供纯函数 `followerBox(row, size)` —— 垂直居中、贴右内边距 8px、并夹紧到
   「框宽/框高 − 2×4px」，保证永远不会越出框体。
2. 落位后**再复测 8 帧**（`SETTLE_FRAMES`）：行尺寸是在这次 commit 之后才落定的，
   单次读数可能是旧值。
3. 立绘尺寸改由布局结果驱动（`FOLLOWER_SIZE` = 展开 64 / 折叠 52，折叠时框宽 59px，
   自动夹到 51px）。

**自动护栏**（已接入 `npm test`）：`followerLayout.test.ts` 用真实轨道几何
（8 行、6px 间距、选中 199×80 / 折叠 59×80）对 **8 个导航项 × 展开/折叠** 逐一断言：
立绘 ⊆ 框体（内缩 ≥4px）、垂直居中、不超过「框高 − 8px」、与上下相邻行不相交。
变异验证：把 `y` 改成「框底 + 24px」后 4 条用例里 3 条变红，恢复后全绿。

**实测（8 项 × 3 皮肤 × 展开/折叠，全部通过）**：
展开 —— 框 199×80、立绘 64×64、内缩 T8/R8/B8/L127、与相邻行间距 8px、重叠 0；
折叠 —— 框 59×80、立绘 51×52、内缩 T14/R4/B14/L4、与相邻行间距 14px、重叠 0。
三套皮肤几何完全一致。

## 18. 沉浸式标题栏（2026-12-10，用户确认方向后实现）

- **取消独立色带**：根容器从 `grid-template-rows: 36px 1fr` 改为单行 + `position: relative`，
  标题栏改为 `position: absolute; top/left/right: 0; height: 36px; background: transparent`，
  叠在主体之上（`z-index: 3`）；侧边栏背景与内容区背景一路延伸到窗口顶部。
- **功能区布局不变**：侧边栏 `padding: 46px 10px 10px`、内容区 `padding: 60px 28px 24px`，
  各让出 36px，内容起始位置与改造前逐像素一致。
- **文字与按钮**：改用 `--s-text-primary`（不再用标题栏专用色），窗口按钮 hover 给
  `rgba(0,0,0,0.08)` 半透明底板；拖拽区 `data-tauri-drag-region` 与 36px 高度不变。
- **可读性遮罩**：`.titlebarScrim::before` 一层 `rgba(255,255,255,0.3) → 0` 的顶部渐隐，
  不是色带（向下淡出、无硬边），只为在任何立绘上兜底对比度。
- **实测**（三套皮肤 × 展开/折叠）：标题文字 10.07–12.61:1、窗口按钮 11.50–13.50:1，
  全部 ≥4.5:1；关闭立绘时 9.72:1 且 `theme-assets` 读取 0；368 视口
  `rootOverflowX=0`、`shellOverflowX=0`。
- 与启动白闪修复兼容：窗口背景色仍由 `skin_window_color()` 决定，`skin=="none"` 仍透明。

## 19. 评审收口：标题栏滚动穿透 / gwen 首帧色 / 令牌同步（2026-12-10）

- **P1 标题栏滚动穿透**：36px 让位原先放在**可滚动容器**自己的 `padding-top` 上，
  滚动后内容会进入标题栏下方并被拖拽区吞掉点击。改为放在**不滚动的父容器**：
  侧边栏 `padding: 46px 0 10px 0`（滚动移到 `.sidebarInner`，横向 padding 移入内层，
  保证加宽的选中行仍在 padding box 内、不出横向滚动条）；
  内容区新增 `contentWrap`（`padding-top: 36px`，不滚动）包住滚动的 `content`（`padding: 24px 28px`）。
  实测：滚动容器顶端恒为 y=36（三种滚动位置一致），内容首项 y=60、侧栏首行 y=92 与改造前一致；
  滚到底部时标题栏区域命中的是标题栏本身、y≥40 命中内容（点击不被拦截）。
- **P2 gwen 首帧 canvas**：`skin_window_color()` 的 gwen 由 `#FFF6EC` 改为 `#FDEDF2`。
  `check-theme-colors.mjs` 扩展为**四方一致性**（index.html / styles.css / tokens.json / main.rs）。
  沙箱实测（`LOCALAPPDATA` 指向临时目录，不碰用户配置）：gwen 冷启动首帧 `#FDEDF2`、miku `#EDFBF8`。
- **P3 令牌与文档同步**：tokens.json 的 gwen `progress-track` / `bg-placeholder` / `progress-fill` /
  `nav-item-active-bg` / `nav-item-active-text` / `decor.*` / `auxiliary.gwen` 对应项全部更新；
  design.md 与 themes.md 的旧色值全部替换。**7 个文件旧 gwen 色值扫描 0 命中**。
  校验脚本新增：gwen 语义/组件令牌 ↔ styles.css 交叉校验、gwen 令牌树旧色扫描、
  文档旧色扫描。变异验证：改坏 main.rs gwen 色 → 脚本红；恢复 → 绿。
- **P4（顺手）**：`followerBox` 对负 size 兜底；`.sidebarInner` 加 `scrollbar-gutter: stable`；
  轨道几何常量与 CSS 变量的一致性断言并入 `check-sidebar-contrast.mjs`（变异验证：改坏 → 红 → 恢复 → 绿）。

## 16. 窗口建窗加固（2026-12-10 第五轮，R1–R3）

- **R1 底色来源**：`ConfigStore::peek` 是 `try_read`，写锁竞争时返回 `None`，
  用它算底色会让本次启动退回白闪。改为在 `main` 里（builder 之前）取一次快照并算好
  `startup_skin_color` 传进 `setup`，`setup` 不再调用 `peek`。
  新增 `startup_window_color(Option<&AppConfig>)`：**配置读不到时回退 miku 画布色
  `#EDFBF8`**（绝不因为拿不到就不设色）；`skin == "none"` 仍返回 `None`，保持透明路径。
  `show_opgg_window` 同样改用该函数。
- **R2 建窗失败不 panic**：带底色的建窗失败 → 记 WARN → **回退一次不带底色的建窗**；
  仍失败 → 记 ERROR 并继续（不再 `?` 冒泡到 `run().expect(..)`）。
  日志只写窗口 label 与阶段，**不输出错误文本**（可能带路径）。
  实测：临时在配置里加一个重复 label 的窗口制造失败 → 应用未崩溃、主窗口正常存在，
  日志出现 `window main: skin background failed, retrying without it` 与
  `window main: creation failed, continuing without it`；测完已恢复配置并重建。
- **R3 护栏用例**：改用 `env!("CARGO_MANIFEST_DIR")` 定位 `tauri.conf.json`（不再依赖 CWD），
  并补齐 `width` / `height` / `minWidth` / `minHeight` / `center` / `decorations` /
  `shadow` / `transparent` 断言；新增 `startup_colour_never_leaves_the_window_white`。
  代码注释写明：**未来新增 `create: true` 的窗口仍会白闪**，需一并纳入 `setup` 建窗或接受白闪。
  实测：在 `src-tauri` 与 `/tmp` 两个工作目录下跑 `cargo test --bin seraphine-app` 均 25 passed。
