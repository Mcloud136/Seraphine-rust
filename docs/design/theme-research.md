# 角色主题皮肤调研（可切换主题，而非三选一固定风格）

- 日期：2026-12-09
- 范围：本阶段仅调研 + 风格板；不改 `rust/app/src`、不新增依赖、不提交。
- 方法：WebSearch / WebFetch 检索公开资料；Fluent UI v9 API 用 Context7（`/microsoft/fluentui`，当前文档）核对；所有色值标注来源与置信度。
- 结论先行：把主题做成**运行时可切换的 token 皮肤**（Miku / 咖啡甜心格温 / 可选星之守护者），而不是固定选一套；组件只引用语义 token，主题只覆盖变量与装饰层。

> 版权说明：以下仅借鉴公开配色、气质与通用装饰语言；所有角色立绘、图标均为内联 SVG/CSS **抽象占位**，不复制、不描摹任何受版权保护的角色原画。

---

## 1. 初音未来（miku）

### 1.1 来源与事实

| 事实 | 来源 | 置信度 |
| --- | --- | --- |
| 代表色 `#39C5BB`（"初音绿/苍绿色"） | Vocawiki `Module:Vocalist_Colors`：<http://voca.wiki/Module:Vocalist_Colors>；萌娘百科同模块：<https://zh.moegirl.org.cn/index.php?curid=613449&diff=0&oldid=7936172&title=%E6%A8%A1%E5%9D%97:Vocalist_Colors> | 高（多个百科/社区一致） |
| `#39C5BB` 作为初音代表色的社区用法 | B 站科普：<https://www.bilibili.com/read/cv14537454/>；B 站色号帖：<https://m.bilibili.com/opus/975940092929507346> | 中高 |
| 青绿色双马尾、官方原画左肩"01"标记 | Wikipedia：<https://en.wikipedia.org/wiki/Hatsune_Miku> | 高 |
| 基础配色以 teal/黑/灰为主、粉红点缀 | Grokipedia（二手整理）：<http://grokipedia.com/page/Hatsune_Miku> | 中（二手） |

> 未核实：Crypton 官方一手角色规范页未直接抓取成功（网络受限），`#39C5BB` 的"官方标准色"表述以百科/社区一致用法为准；正式落地前建议由设计方核对 Crypton 授权素材规范。

### 1.2 配色提取（本方案采用）

| 角色 | HEX | 用途 |
| --- | --- | --- |
| Miku Teal | `#39C5BB` | 品牌主色/装饰、标题栏渐变 |
| Miku Deep | `#14746C` | 文本链接、主按钮、LP（对比度 5.61:1 on white） |
| Miku Mint | `#8FF0E6` | 浅色渐变、波形/进度条 |
| Miku Pink | `#FF6FAE` | 次强调（选中、徽章） |
| Pink Ink | `#B02A6A` | 粉色文本（6.20:1 on white） |
| Ink | `#0E3B3A` | 正文（12.31:1 on white） |
| Muted | `#4F7A75` | 次级文字（4.70:1 on `#F4FFFC`） |
| Surface | `#FFFFFF` / `#F4FFFC` | 卡片 / 侧栏 |
| Canvas | `#EDFBF8` | 应用背景 |

### 1.3 气质关键词与视觉语言

- 关键词：清透、电子、舞台、夏日、未来感、轻快。
- 形状/纹理：声波/均衡器条（CSS repeating-linear-gradient + mask）、`01` 编号胶囊、双马尾抽象缎带（SVG 曲线）、细微斜切条纹、圆形头像。
- 动效建议：波形条 300ms 呼吸；选中态 300ms 高亮；避免持续闪烁。
- 主题落点：适合作为**默认主题**（与现有 `#009FAA` 品牌青绿最接近，见 `rust/app/src/theme.ts` 的 `brandVariants` 默认基色）。

### 1.4 风险

- **版权**：初音未来角色形象受 Crypton 授权约束，不能直接使用官方立绘；只保留配色与抽象音乐/双马尾语言。
- **对比度**：`#39C5BB` 白字对比不足（约 2.1:1），只能做大面积装饰；文本/按钮必须用 `#14746C`。
- **视觉疲劳**：高饱和青绿大面积使用易疲劳；用大面积白底 + 局部青绿渐变。

---

## 2. 咖啡甜心 格温（gwen）

### 2.1 存在性确认与来源

| 事实 | 来源 | 置信度 |
| --- | --- | --- |
| 咖啡甜心 格温（Café Cuties Gwen）确实存在，2021-12 随咖啡甜心系列上线 | Surrender at 20：<https://www.surrenderat20.net/2021/12/cafe-cuties-skins-and-content-now.html>（Cafe Cuties Gwen，1350 RP，8 chromas） | 高 |
| 国服名称「咖啡甜心 格温」，2021-12-03 上线，史诗皮肤 | 百度百科：<https://baike.baidu.com/item/%E5%92%96%E5%95%A1%E7%94%9C%E5%BF%83/66312036>（搜索摘要） | 高 |
| 系列成员：安妮、巴德、格温、希维尔、索拉卡、弗拉基米尔 | Surrender at 20；RiftFeed：<https://riftfeed.gg/lol-skins/all-cafe-cuties-skins-in-lol> | 高 |
| 皮肤设定：咖啡馆店员、甜点/糕点魔法、糖果剪刀；8 款炫彩 | Surrender at 20 原文（"friendly face of customer service… immaculately-plated pastry… candy-cutting shears"）；国服炫彩礼包页：<https://www.maihaowan.com/news/D-8063.html> | 高 |
| 炫彩命名以宝石/口味为主（如国服「酒醉樱桃」） | 国服礼包页（酒醉樱桃）；Fandom `Module:SkinData/data`（宝石名） | 中高 |

> 未核实：Riot 未公布官方 HEX 色卡；下表的 HEX 是从皮肤描述与常见视觉印象**人工近似**，不是官方值。

### 2.2 配色提取（近似，非官方）

| 角色 | HEX | 用途 |
| --- | --- | --- |
| Cream | `#FFF6EC` / `#FFFDF9` | 背景/卡片 |
| Coffee | `#6B4A3A` | 标题栏、深色文本结构 |
| Coffee Deep | `#3B2A22` | 正文（13.42:1 on `#FFFDF9`） |
| Rose | `#B25E7A` | 装饰、进度条 |
| Rose Deep | `#8E3F5B` | 文本/主按钮（6.86:1 / 6.97:1） |
| Caramel | `#C9975B` | 点缀、金棕（仅装饰） |
| Icing | `#F7E3E8` | 选中底、浅粉区块 |
| Muted | `#6B5346` | 次级文字（7.00:1） |

### 2.3 气质关键词与视觉语言

- 关键词：温暖、奶油、咖啡馆、甜点、少女、手作感。
- 形状/纹理：格纹桌布（低对比 repeating-linear-gradient）、咖啡帘条纹（卡片顶部 4px 条纹）、扇贝/圆润边角（20–22px）、奶油漩涡与咖啡杯 SVG、樱桃/糖点小圆点。
- 动效建议：300–400ms 柔和淡入；避免弹跳过度。
- 主题落点：作为**第二主题**（甜品/暖色，明显区别于默认青绿）。

### 2.4 风险

- **版权**：皮肤原画/角色不可使用；只借鉴奶油/咖啡/甜点与格纹语言。
- **对比度陷阱**：奶油底上的浅棕、浅粉极易低于 4.5:1；文本统一用 `#3B2A22`/`#6B5346`，粉色只做装饰或使用 `#8E3F5B`。
- **风格过甜**：格纹与粉色的面积需克制，否则长时间使用疲劳；正文区保留大量奶白留白。

---

## 3. 可选第三主题：星之守护者（star）

> 本阶段作为"主题系统可扩展性"样例，不作为默认。

### 3.1 来源

| 事实 | 来源 | 置信度 |
| --- | --- | --- |
| 星之守护者系列使用品红、深青、紫、金等宇宙/魔法少女配色 | Riot 官方 Cosplay Guide：<https://www.riotgames.com/en/news/star-guardian-cosplay-guide-part-1>（Nilah：magenta, deep teal, purple, gold） | 高 |
| 拉克丝星之守护者：粉发 + 紫色短裙 + 星形光效；2016 初版 | 百度百科：<https://baike.baidu.com/item/%E6%98%9F%E4%B9%8B%E5%AE%88%E6%8A%A4%E8%80%85/53879942> | 高 |
| 阿狸星之守护者：粉/蓝、宇宙感 | 第三方皮肤页：<https://www.unrankedsmurfs.com/skins/star-guardian-ahri> | 中 |

### 3.2 配色提取（近似，非官方）

| 角色 | HEX | 用途 |
| --- | --- | --- |
| Lavender Canvas | `#F4F0FF` | 背景 |
| Indigo | `#2B1D4E` | 标题栏/正文（15.12:1 on white） |
| Star Pink | `#E85D9E` | 选中/强调（深字 `#2A1030` 对比 5.34:1） |
| Pink Ink | `#B02A6A` | 粉色文本（6.20:1） |
| Star Gold | `#FFD166` | 主按钮/星形（深字对比 11.98:1） |
| Gold Ink | `#8A6420` | 金色文本（5.34:1 on white） |
| Purple | `#6B4FC9` / `#5B3FB0` | 次强调/文本 |
| Muted | `#6A5C8E` | 次级文字（5.94:1） |

### 3.3 气质与风险

- 关键词：星夜、魔法少女、缎带、闪光、梦幻。
- 视觉语言：小星星（SVG）、星座连线、月牙、渐变光晕；动效 300–500ms 闪烁（低频、非循环强闪）。
- 风险：星夜深色底与"明亮"方向有张力（本板采用浅薰衣草底折中）；粉/金对比需分别用 `#B02A6A`/`#8A6420` 文本色，不能直接用亮粉/亮金写正文。

---

## 4. 主题化设计系统（落到 token 层）

### 4.1 三层 token（多来源一致结论）

- **Primitive**：只描述颜色本身（如 `--palette-teal-500`），不允许组件直接引用。
- **Semantic**：描述用途（`--bg-canvas`、`--bg-surface`、`--text-primary`、`--text-secondary`、`--accent`、`--accent-text`、`--border`、`--success`、`--danger`、`--focus-ring`）。
- **Component**：组件专属（`--button-primary-bg`、`--card-radius`、`--dialog-width`）。
- 规则：组件只引用 semantic/component；主题切换只覆盖 semantic 与装饰变量，组件零改动。
- 来源：掘金《前端项目为什么需要一份统一的 theme.css》<https://juejin.cn/post/7707250037010825243>；CSDN《CSS 变量与 Design Token》<https://m.blog.csdn.net/weixin_29003437/article/details/171136213>；百度云《多设计 Skill 合并与 Design Token 落地校验》<https://cloud.baidu.com/article/9685740>；TDesign 主题配置（CSS Variables）<https://tdesign.tencent.com/react/custom-theme>。

### 4.2 Fluent UI v9 的覆盖方式（Context7 核对）

- `createLightTheme(brandRamp)` / `createDarkTheme(brandRamp)` 生成主题；`BrandVariants` 是从 10（深）到 160（浅）的品牌色阶。
- 通过 `<FluentProvider theme={theme}>` 注入；可 `{ ...webLightTheme, tokenX: value }` 覆盖单个 token。
- 可在 `Theme` 上扩展自定义 token（`type CustomTheme = Theme & { tokenA: string }`），再用 `themeToTokensObject` 或手工构造 tokens 对象在 `makeStyles` 中引用（注意 tree-shaking 影响）。
- 来源：Context7 `/microsoft/fluentui`（当前文档）→ 原始：<https://github.com/microsoft/fluentui/blob/master/apps/public-docsite-v9/src/Concepts/Theming.mdx>、<https://github.com/microsoft/fluentui/blob/master/packages/react-components/react-components/docs/MIGRATION-NOTES.md>。
- 与现有代码的对应：`rust/app/src/theme.ts` 已在用 `createLightTheme(createDarkTheme(brandVariants(...)))` 且默认基色 `#009FAA`（青绿），可平滑扩展为"skin 选择品牌色 + 语义色覆盖"。

### 4.3 运行时切换结构（建议）

1. **数据**：每个主题一份 `ThemeSkin` 定义（id、名称、primitive 调色板、semantic 覆盖、装饰 token：hero 渐变、纹理透明度、圆角/阴影）。
2. **CSS 变量**：`<html data-skin="miku">` 或 `:root[data-skin="gwen"]` 覆盖 semantic 变量；切换只改属性。
3. **Fluent**：由 skin 的 brand 色生成 `BrandVariants` → `createLightTheme`，并把 skin 的 surface/text 覆盖合并进 `Theme` 对象，交给 `FluentProvider`。
4. **持久化**：在现有 `ThemeConfig` 中增加 `skin` 字段并 `config_patch` 保存；启动时先读配置生成主题再渲染，避免闪白。
5. **多窗口**：主窗口与 OP.GG 独立窗口共享配置；切换后通过 Tauri 事件（如 `theme://changed`）通知其它窗口重读，或轮询 `config_get`。
6. **粒度**：全应用级切换（弹窗、表格、按钮自动继承）；不做页面级局部皮肤，避免"同一窗口多种风格"。
7. **落地文件（后续阶段）**：`rust/app/src/theme.ts`（skin 注册与 buildTheme）、`rust/app/src/config.ts`（ThemeConfig.skin）、`rust/app/src/styles.css`（`data-skin` 变量块）、`App.tsx`/`OpggWindow.tsx`（应用 skin 与 Provider）；可选新增 `src/themes/` 存放各 skin 定义。

---

## 5. 可访问性（换肤后的硬约束）

- WCAG AA：正文 ≥ **4.5:1**；大文本（≥24px 或 ≥18.66px 粗体）≥ **3:1**；UI 组件/边框等非文本对比 ≥ **3:1**。
  - 来源：Microsoft Learn <https://learn.microsoft.com/zh-cn/training/modules/develop-products-with-accessible-color-contrast/3-review-accessibility-guidelines>；Figma <https://www.figma.com/color-contrast-checker/>；z.tools <https://z.tools/zh/t/color-contrast-checker>；飞书 UI 规则 <https://docs.feishu.cn/article/wiki/RdqCwNsgZi6sJCksQIOcCdT3nKf>。
- 粉彩常见陷阱（有实测案例）：
  - `#6c757d` 在白色上仅约 2.9:1，远低于 4.5；
  - `#333333` 在白底约 4.48:1，仍不达标；
  - 同一文字色在 hover/遮罩底色变化后会跌破阈值。
  - 来源：<https://m.php.cn/faq/2005177.html>
- 修正手法：
  1. 文本不用"调色板原色"，而用更深的语义文本色（如 Miku `#14746C`、Gwen `#8E3F5B`、Star `#B02A6A`/`#8A6420`）。
  2. 粉彩只用于大面积背景/装饰，文本/图标落在白/深色实体上。
  3. 不依赖颜色单独表达状态：胜负同时有文字（胜利/失败），选中态同时有描边/勾选。
  4. 主题切换后逐页跑对比度检查（本阶段已对关键组合计算，见 `themes.md` 自检表）。

---

## 6. 结论

1. 研究方向应从"三套固定外观"转为"**一套骨架 + 多套可切换皮肤**"；Miku、咖啡甜心格温、星之守护者都是同一 token 契约下的皮肤实现。
2. 三套主题的视觉语言分别落在：Miku（波形/01/青绿）、Gwen（格纹/奶油/咖啡/玫瑰）、Star（星点/星座/粉金紫）。
3. 推荐以 **Miku 为默认皮肤**（与现有青绿品牌色最接近、回归风险最低），Gwen 作为第二皮肤，Star 作为可选扩展；切换机制采用 `ThemeConfig.skin` + `data-skin` CSS 变量 + `FluentProvider` 主题对象，全应用级、运行时可切换。
4. 未核实项：Crypton 官方一手色卡、Riot 官方 HEX 色卡均未获取；三套 HEX 为"来源描述 + 人工近似"，正式设计阶段需以官方素材/色卡复核。

## 7. 来源清单

- 初音未来：#39C5BB（<http://voca.wiki/Module:Vocalist_Colors>、<https://zh.moegirl.org.cn/index.php?curid=613449&diff=0&oldid=7936172&title=%E6%A8%A1%E5%9D%97:Vocalist_Colors>）、双马尾/01（<https://en.wikipedia.org/wiki/Hatsune_Miku>）、配色整理（<http://grokipedia.com/page/Hatsune_Miku>）、社区色号（<https://www.bilibili.com/read/cv14537454/>）。
- 咖啡甜心格温：<https://www.surrenderat20.net/2021/12/cafe-cuties-skins-and-content-now.html>、<https://baike.baidu.com/item/%E5%92%96%E5%95%A1%E7%94%9C%E5%BF%83/66312036>、<https://www.maihaowan.com/news/D-8063.html>、<https://riftfeed.gg/lol-skins/all-cafe-cuties-skins-in-lol>、<https://leagueoflegends.fandom.com/wiki/Module:SkinData/data>。
- 星之守护者：<https://www.riotgames.com/en/news/star-guardian-cosplay-guide-part-1>、<https://baike.baidu.com/item/%E6%98%9F%E4%B9%8B%E5%AE%88%E6%8A%A4%E8%80%85/53879942>、<https://www.unrankedsmurfs.com/skins/star-guardian-ahri>。
- 主题系统：<https://juejin.cn/post/7707250037010825243>、<https://m.blog.csdn.net/weixin_29003437/article/details/171136213>、<https://cloud.baidu.com/article/9685740>、<https://tdesign.tencent.com/react/custom-theme>、Fluent UI 主题文档（<https://github.com/microsoft/fluentui/blob/master/apps/public-docsite-v9/src/Concepts/Theming.mdx>）。
- 可访问性：<https://learn.microsoft.com/zh-cn/training/modules/develop-products-with-accessible-color-contrast/3-review-accessibility-guidelines>、<https://www.figma.com/color-contrast-checker/>、<https://z.tools/zh/t/color-contrast-checker>、<https://m.php.cn/faq/2005177.html>。
