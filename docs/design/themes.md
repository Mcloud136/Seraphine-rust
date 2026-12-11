# 可切换角色主题：对比与建议

- 日期：2026-12-09
- 性质：UI 重设计第一阶段（风格板选型）；仅新增 `docs/design/` 文档与主题板，不改正式代码、未提交。
- 主题形态：**一套版面骨架 + 多套可切换皮肤（theme skin）**，不再做"三选一固定外观"。
- 证据与来源见 `docs/design/theme-research.md`；上一轮 `style-board-a/b/c.*` 保留供对照，未删除。

## 1. 交付文件

| 主题 | HTML | 截图（1440×900） | 定位 |
| --- | --- | --- | --- |
| miku 初音未来 | `docs/design/theme-miku.html` | `docs/design/theme-miku.png` | 默认候选：青绿/波形/01 |
| gwen 咖啡甜心格温 | `docs/design/theme-gwen.html` | `docs/design/theme-gwen.png` | 粉色第二皮肤：粉/玫瑰 |
| star 星之守护者（可选） | `docs/design/theme-star.html` | `docs/design/theme-star.png` | 扩展样例：薰衣草/粉金/星点 |
| grok 金发哥特（B 线，2026-12-11） | —（无独立风格板；素材为 B 站同人 Ani 表情） | `rust/app/src-tauri/resources/theme-assets/skins/grok/`（16 表情 + idle） | 黑哥特 + 金饰：暖象牙底 / 炭黑标题栏 / 金 `#C9A227` |
| bat Grok 蝙蝠娘（深色，2026-12-11） | —（无独立风格板；素材为 Ejitu 的 B 站表情包 + 夜景插画） | `rust/app/src-tauri/resources/theme-assets/skins/bat/`（17 表情 + 窗口背景） | 夜紫深色：银发紫瞳蝙蝠娘 / 夜景背景 / 紫 `#8B5CF6` |

四套使用**同一骨架**：36px 标题栏；200px 侧边栏（9 导航 + 底部两个 40px 圆形按钮）；内容区 24/28 padding；首页连接卡 + 单双排/灵活组排 + 4 条最近对局；右侧 368px「选择英雄」弹窗（5 列网格 + 搜索 + 取消/确定）。**信息密度与结构完全一致，只有 token/装饰不同。**

## 2. 调色板

### miku

| 语义 | HEX |
| --- | --- |
| canvas | `#EDFBF8` |
| surface / soft | `#FFFFFF` / `#F4FFFC` |
| text primary | `#0E3B3A` |
| text secondary | `#2E5B57` |
| text muted | `#4F7A75` |
| accent（装饰） | `#39C5BB` |
| accent deep（文本/按钮） | `#14746C` |
| accent light | `#8FF0E6` |
| secondary pink | `#FF6FAE` / 文本 `#B02A6A` |
| border | `#CFEDE9` / `#A9DED7` |
| danger | `#B3405A` |

### gwen

| 语义 | HEX |
| --- | --- |
| canvas | `#FDEDF2` |
| surface / soft | `#FFFAFB` / `#FFF4F7` |
| text primary | `#43202B` |
| text secondary | `#6B3A48` |
| text muted | `#8A5666` |
| rose deep（标题栏底） | `#A8446A` |
| pink（装饰） | `#E8829F` |
| rose deep（文本/按钮） | `#A8446A` |
| light pink（仅装饰） | `#F2A7B8` |
| icing | `#F9D6E0` |
| border | `#F2CFD9` / `#E7B3C2` |
| danger | `#A94456` |

### star（可选）

| 语义 | HEX |
| --- | --- |
| canvas | `#F4F0FF` |
| surface / soft | `#FFFFFF` / `#FAF8FF` |
| text primary | `#2B1D4E` |
| text secondary | `#4A3A72` |
| text muted | `#6A5C8E` |
| indigo（标题栏） | `#2B1D4E` |
| star pink | `#E85D9E` / 文本 `#B02A6A` |
| star gold | `#FFD166` / 文本 `#8A6420` |
| purple | `#6B4FC9` / 文本 `#5B3FB0` |
| border | `#E4DCF8` / `#CFC2EC` |
| danger | `#B03060` |

> 以上 HEX 为来源描述 + 人工近似；Riot/Crypton 官方 HEX 色卡未获取（见 research 文档"未核实"）。

### grok（B 线金发哥特，2026-12-11）

| 语义 | HEX |
| --- | --- |
| canvas | `#F6F2EA` |
| surface / soft | `#FFFFFF` / `#FBF7F0` |
| text primary | `#2A2622` |
| text secondary | `#5A5147` |
| text muted | `#756A5A`（canvas 4.74:1） |
| 标题栏 | `#2C2A26` / 文字 `#F5E9CF`（11.89:1） |
| 金装饰 accent | `#C9A227`（仅装饰，禁文本） |
| accent deep（文本/按钮） | `#7A5E0F`（白底 6.11:1；白字按钮 5.75:1） |
| accent soft | `#F2E6C4` |
| 哥特红点缀 | `#8E2A3C` / 文本 `#7A1F2E` |
| border | `#E8DFD0` / `#D6C9B4` |
| 选中行 | 金柔光渐变 + `#211A08`（12.80:1） |
| danger | `#A03040` |

### bat（Grok 蝙蝠娘，深色，2026-12-11）

第一套**深色**皮肤：银发紫瞳蝙蝠娘 + 夜景插画背景；素材为 Ejitu 的 B 站表情包合集（cv53396206）与夜景插画（cv53993738）。

| 语义 | HEX |
| --- | --- |
| canvas | `#14111F` |
| surface / soft | `#1D192B` / `#241F37` |
| text primary | `#F2EEFF`（canvas 16.33:1） |
| text secondary | `#CBC1EE`（10.98:1） |
| text muted | `#A89BD6`（7.37:1） |
| 标题栏 | `#0E0C16` / 文字 `#E7DEFF`（15.04:1） |
| accent（装饰） | `#8B5CF6`（仅装饰，禁文本） |
| accent deep（交互/链接） | `#A78BFA`（canvas 6.83:1） |
| accent soft | `#2E2548` |
| 粉色点缀 | `#FF7AB8` / 文本 `#FF9CC8` |
| border | `#322A4A` / `#463B66` |
| 选中行 | 紫柔光渐变 + `#F5F0FF`（10.09:1） |
| 按钮 | `#7C3AED` + 白字（5.70:1） |
| danger | `#2E1622` / `#FF9DB4` |

## 3. 形状 / 阴影 / 字体 / 密度

| 维度 | miku | gwen | star | grok |
| --- | --- | --- | --- | --- |
| 窗口圆角 | 16px | 16px | 16px | 16px |
| 卡片圆角 | 16px | 16px | 16px | 16px |
| 控件圆角 | 10px | 10px | 10px | 10px |
| 标题栏 | 青绿渐变 + 深色字 | 玫粉 + 浅粉字 | 深靛蓝 + 浅字 | 炭黑纯色 + 象牙金字 |
| 阴影 | 青绿柔光 `rgba(20,116,108,.18)` | 粉柔光 `rgba(168,68,106,.16)` | 紫柔光 `rgba(75,50,130,.18)` | 金柔光 `rgba(122,94,15,.18)` |
| 纹理/装饰 | 声波条、01 胶囊、双马尾抽象缎带 | 桌布格纹、咖啡帘条、奶油漩涡/咖啡杯 | 星点、星座、星形徽章、缎带 | 金色斜纹、金饰发光、哥特红点缀 |
| 字体 | Segoe UI Variable / 微软雅黑 | 同左 | 同左 | 同左 |
| 标题字号/字重 | 24 / 600–800 | 同左 | 同左 | 同左 |
| 正文字号 | 12–14（选中导航 18） | 同左 | 同左 | 同左 |
| 辅助字号 | 9–11 | 9–11 | 9–11 | 9–11 |
| 间距 | 4px 基准，gap 14–16 | 同左 | 同左 | 同左 |
| 密度 | 中 | 中（更圆润、留白略大） | 中 | 中 |

## 4. 优缺点与适用

### miku
- 优点：最贴合"明亮二次元/角色主题"；青绿与现有品牌色（`theme.ts` 默认 `#009FAA`）最接近，迁移成本最低；波形/01 语言辨识度高。
- 缺点：青绿大面积使用易疲劳；`#39C5BB` 不能做文本/白字底；需要正式立绘素材才能体现角色感。
- 适合：默认主题、首页/个人页。

### gwen
- 优点：粉色主调与咖啡甜心官方/同人原画一致，甜点/格纹语言温柔；段位卡、对局卡的帘条细节有记忆点。
- 缺点：奶油底对比度最易踩线（浅棕/浅粉不能写正文）；格纹 + 粉色面积过大易甜腻；角色素材不可用。
- 适合：第二皮肤、偏好暖色的用户。

### star（可选）
- 优点：粉/金/紫的魔法少女语言与星点装饰，视觉最"梦幻"；深色标题栏提供明暗层次。
- 缺点：与"明亮"方向有张力；粉/金必须使用深文本 token；星点动效过多会干扰阅读。
- 适合：作为主题系统扩展样例，或后续"夜间/星夜"变体。

### grok（B 线金发哥特）
- 优点：黑金对比强，金色点缀辨识度高；炭黑标题栏与暖象牙底层次清晰；Q 版表情丰富（16 张），跟随者/常驻都能用同人素材。
- 缺点：金色 `#C9A227` 对浅底仅 2.17:1，只能做纯装饰；黑金大面积易显沉重，需控制金色面积；同人素材授权为个人非商业。
- 适合：偏好冷峻哥特风格的用户。

## 5. 与现有 UI 铁律的核对

| 铁律 | miku | gwen | star | grok | 处理 |
| --- | --- | --- | --- | --- | --- |
| 国服术语 | 单双排/灵活组排/极地大乱斗/选择英雄/已连接·HN1 | 同 | 同 | 同 | 保持 |
| 禁白字白底 | 主按钮白字 on `#14746C`（5.61:1） | 白字 on `#A8446A`（5.68:1） | 深字 on `#FFD166`（11.98:1） | 暖白字 on `#7A5E0F`（5.75:1） | 全部达标 |
| 正文 ≥4.5:1 | `#0E3B3A` on white 12.31；muted 4.70 | `#43202B` 13.73；muted 5.64 | `#2B1D4E` 15.12；muted 5.94 | `#2A2622` 15.01；muted 4.74 | 全达标 |
| 大字/图标 ≥3:1 | 徽章/进度条 ≥4.5 | 同 | 同 | 同（金色仅装饰） | 达标 |
| header 禁 sticky | 无 sticky | 无 sticky | 无 sticky | 无 sticky | 保持 |
| 368px 弹窗不溢出 | 固定 368 + 5 列 48px 网格 + 16px padding | 同 | 同 | 同 | 达标 |
| 点击目标 ≥40px | 导航 40 / 圆钮 40 / tile 48 | 同 | 同 | 同 | 达标 |
| 不重复入口 | 仅底部两个圆钮 | 同 | 同 | 同 | 保持 |
| 无外部资源 | 无 http/@import/外链字体 | 同 | 同 | 同 | 已 grep 验证 |
| 占位标注 | 脚注 + aria-label | 同 | 同 | 同 | 已标注 |

## 6. 实测对比度（WCAG 2.1 公式）

| 主题 / 组合 | 对比度 |
| --- | --- |
| miku ink on white | **12.31:1** |
| miku muted on `#F4FFFC` | **4.70:1** |
| miku teal-deep on white | **5.61:1** |
| miku white on primary `#14746C` | **5.61:1** |
| miku titlebar `#08312F` on `#39C5BB` | **6.63:1** |
| gwen ink on surface | **13.73:1** |
| gwen muted on surface | **5.64:1** |
| gwen white on primary `#A8446A` | **5.68:1** |
| gwen titlebar `#FFF5F8` on `#A8446A` | **5.32:1** |
| star ink on white | **15.12:1** |
| star pink text `#B02A6A` on white | **6.20:1** |
| star gold button text `#2A1030` on `#FFD166` | **11.98:1** |
| star active nav `#120616` on `#E85D9E` | **11.68:1** |
| grok ink on white | **15.01:1** |
| grok muted `#756A5A` on canvas `#F6F2EA` | **4.74:1** |
| grok white-ish `#FFF8E1` on primary `#7A5E0F` | **5.75:1** |
| grok titlebar `#F5E9CF` on `#2C2A26` | **11.89:1** |
| grok active nav `#211A08` on gold wash over `#FBF7F0` | **12.80:1** |

> 均为普通文本阈值（≥4.5:1）。UI 边框/装饰线等非文本元素按 ≥3:1 单独校验；纯装饰纹理允许低于 3:1。

## 7. 推荐默认主题与切换机制

### 推荐
- **默认主题：miku**。理由：与现有默认品牌青绿（`#009FAA`）最接近，视觉迁移风险最低；同时最符合"明亮二次元"方向。
- **第二主题：gwen**（暖色，覆盖不同审美）。
- **可选：star**（验证主题系统的扩展性；也可作为夜间/星夜变体）。
- 第四皮肤 **grok**（B 线金发哥特）：黑金视觉、同人 Q 版素材；金色仅装饰，文本组合全部 ≥4.5:1。
- 用户可在设置中切换，**不必重启**；启动时应用上次选择。

### 切换机制（方案，不在本阶段写代码）
1. **数据模型**：在现有 `ThemeConfig`（`rust/app/src/config.ts`）增加 `skin: string`（`"miku" | "gwen" | "star"`），保留 `themeMode`（light/dark）与 `themeColor`（自定义品牌色，可与 skin 叠加或作为"custom"）。
2. **主题注册**：新增 `ThemeSkin` 定义（id、名称、primitive 调色板、semantic 覆盖、装饰 token：hero 渐变、纹理透明度、圆角/阴影）。建议放在 `rust/app/src/theme.ts` 或新目录 `rust/app/src/themes/`。
3. **构建主题**：`buildTheme(config)` 读取 `skin` → 选择品牌色生成 `BrandVariants` → `createLightTheme`/`createDarkTheme` → 合并 skin 的 surface/text 覆盖 → 传给 `FluentProvider`（与现有 `theme.ts` 结构一致）。
4. **CSS 变量**：在 `styles.css` 定义 `:root[data-skin="miku"] { --bg-canvas: … }` 等语义变量；外层壳、渐变纹理、装饰条只读变量；切换时只改 `<html data-skin>`，组件不重挂载。
5. **持久化**：设置页切换 → `config_patch({ theme: { skin } })`；启动时在首帧前应用，避免闪白（可在 `main.tsx` 读取配置后先设置 `data-skin` 再渲染）。
6. **多窗口**：OP.GG 独立窗口启动时读取同一配置；主窗口切换后通过 Tauri 事件（如 `theme://changed`）通知其它窗口刷新 `data-skin` 与 `FluentProvider`。
7. **粒度**：全应用级（所有页面、弹窗、表格、按钮统一继承）；不提供页面级局部皮肤。
8. **落地文件（后续阶段）**：`theme.ts`（skin 注册/buildTheme）、`config.ts`（ThemeConfig.skin）、`styles.css`（data-skin 变量块）、`App.tsx`/`OpggWindow.tsx`（应用 skin + Provider + 事件监听）；`SettingsPage.tsx` 增加主题选择（本阶段不做）。

### 为什么不是"三选一固定风格"
- 主题是数据（token），组件只认语义变量；新增主题只需加一份 token + 装饰定义，不改布局与组件。
- 用户可随时切换，避免"发布即固化"；Miku/Gwen/Star 只是首批皮肤。

## 8. 未核实与风险

- **官方色卡**：Crypton 未直接核验一手色卡；Riot 未公布皮肤 HEX。三套 HEX 为来源描述 + 人工近似，正式设计阶段需以官方素材复核。
- **角色素材**：本阶段全部为抽象 SVG/CSS 占位；正式立绘/图标需授权素材或原创绘制（版权风险）。
- **玻璃/纹理性能**：miku/gwen 的纹理与渐变较轻；若后续加 backdrop-filter，需按主题控制 blur ≤14px 并提供实色降级。
- **长时间使用**：miku 青绿与 gwen 粉色均需控制面积；建议默认低饱和背景 + 局部强调。
- **多窗口一致性**：OP.GG 独立窗口需要监听主题事件，否则切换后需重开窗口（实现阶段需验证）。
- 旧 `style-board-a/b/c.*` 保留对照，不属于本轮主题交付。
