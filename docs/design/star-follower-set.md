# star 皮肤 curated 跟随者素材

- 任务：为 **star**（星之守护者）皮肤做一套 curated 跟随者素材，消除原先「3 行共用同一张图」的问题
- 产出目录：`%LOCALAPPDATA%\Seraphine\app\theme-assets\skins\star\`（**素材不入库**）
- 生成时间：2026-12-09
- 本文档不含任何图片

---

## 一、候选池与筛选漏斗

| 轮次 | 输入 | 淘汰原因 | 剩余 |
|---|---|---|---|
| 0 | Community Dragon `game/assets/loadouts/summoneremotes/tft/` 目录索引（785 个 PNG） | — | **785** |
| 1 | 仅取 `*chibi*_inventory.png`（排除 `_glow` / `_selector` / `_vfx` 特效层） | 特效层不是可展示素材 | **56** |
| 2 | 排除 gwen 已用图（16 张） | 不得与 gwen 重复 | 40 |
| 3 | 与 star 现有候选（8 张）合并后按**归一化像素哈希**去重 | 同一 URL 的 CDN 内容与候选文件**字节不同但像素相同**（见 §五） | **41** |
| 4 | 逐张看图（联系表 + 白底/深底对照 + 道具放大） | 道具与语义不符、构图不适合侧栏、发型明显不一致 | **17** |

> 说明：官方池没有独立缩略图，素材本身即 256×256（约 40–60 KB），因此直接下载入围候选查看；未批量下载整个目录。

### 候选池构成

- **star 现有候选 8 张**（`candidates/star/`，其中 2 张来自 `plugins/.../tft_accessories_*` 变体）
- **新下载 33 张**（Community Dragon 主目录，均为 `*_inventory.png`）

---

## 二、17 张清单

| 文件 | 导航项 | 槽位 | md5（前 12 位） | 尺寸 | 语义匹配度 | 说明 | 来源 id |
|---|---|---|---|---|---|---|---|
| `rest-home.png` | home | rest | `e49f8a895450` | 256×256 | **匹配** | 星之守护者 Jinx，微笑双手合十；待机看板娘 | `10078_em_chibi_jinx_starguarrdian_slysmile` |
| `follower-home.png` | home | follower | `c5eaa02e0930` | 256×256 | **匹配** | 星之守护者 Syndra，紫色系带爱心；待机/看板 | `10101_em_chibi_syndra_starguardian_huggingmulti` |
| `rest-search.png` | search | rest | `4631ebdfda45` | 256×256 | **匹配**（动作比喻） | Miss Fortune 从墙后探头窥视 = 搜索/窥探（官方池无放大镜） | `10092_em_chibi_missfortune_sneakaroundcorner` |
| `follower-search.png` | search | follower | `f6fce052617a` | 256×256 | 仅风格匹配 | Zoe 眨眼、手持红色小物（无放大镜/望远镜） | `10002_em_chibi_zoe` |
| `rest-gameinfo.png` | gameinfo | rest | `0dc02e343ef1` | 256×256 | **匹配** | Yone 黎明使者，手持长剑 | `10011_em_chibi_yone_dawnbringer` |
| `follower-gameinfo.png` | gameinfo | follower | `75935fd54d0e` | 256×256 | **匹配** | Kayle 苍穹之翼，身后扇形剑翼 + 手持剑 | `10016_em_chibi_kayle_aetherwing` |
| `rest-functions.png` | functions | rest | `b51ace1a8136` | 256×256 | 仅风格匹配 | Caitlyn 街机造型，粉色像素心帽、啜饮药水（无扳手/工具箱） | `10085_em_chibi_caitlyn_arcade_ojosanstylesipredpotion` |
| `follower-functions.png` | functions | follower | `39a47442abf1` | 256×256 | 仅风格匹配 | Jinx 灵魂斗士，头顶问号（无扳手/工具箱） | `10132_em_chibi_jinx_soulfighter_huhme` |
| `rest-opgg.png` | opgg | rest | `5d4d84e54a52` | 256×256 | **匹配** | Soraka 祈祷，气泡内三颗星 = 评分/数据 | `em_10110_chibi_soraka_banana_praying3stars` |
| `follower-opgg.png` | opgg | follower | `fd5277cdbfe9` | 256×256 | **匹配** | Janna 预报员，眼镜 + 星形仪器 + 小生物 = 数据/预报 | `10007_em_chibi_janna_forecast` |
| `rest-tft.png` | tft | rest | `3f39b9c52e3e` | 256×256 | **匹配** | Lux + 企鹅（小小英雄） | `10094_em_chibi_luxpengu_backtoback` |
| `follower-tft.png` | tft | follower | `5ae7cdb02aa6` | 256×256 | **匹配** | Tristana 龙族驯兽师，携带小龙 = 坐骑/小小英雄 | `10013_em_chibi_tristana_dragontrainer` |
| `rest-auxiliary.png` | auxiliary | rest | `53c3d24b8e17` | 256×256 | **匹配** | Ashe 宇宙女王，手持卷轴/书 = 魔法书 | `em_10115_chibi_ashe_cosmicqueen_esportswatchdrops_silentjudgement` |
| `follower-auxiliary.png` | auxiliary | follower | `aa0fa839ebfb` | 256×256 | **匹配** | Soraka 手持星形法杖 | `em_10113_chibi_soraka_esportsoperationalevent_starredup` |
| `rest-settings.png` | settings | rest | `d9bb2bcfbead` | 256×256 | 仅风格匹配 | Neeko 举牌（面板/布告）（无齿轮/扳手） | `10082_em_chibi_neeko_tftesportsfans` |
| `follower-settings.png` | settings | follower | `5c6c246d7360` | 256×256 | 仅风格匹配 | Lillia 摆弄手指 = 调整（无齿轮/扳手） | `10030_em_chibi_lillia_fingertwiddle` |
| `follower-idle.png` | idle | follower | `e8d6fec06e1f` | 256×256 | **匹配** | Prestige Morgana 星之宿敌，白紫发色、优雅平静；待机兜底 | `em_10112_prestige_chibi_morgana_starnemesis_esportscollection_piercinggaze` |

完整字段（来源 URL、授权、bytes、透明比例、PNG 模式）见同目录 `manifest.json`。

**语义匹配统计**：匹配 **12 张**（home×2、search×1、gameinfo×2、opgg×2、tft×2、auxiliary×2、idle×1）；仅风格匹配 **5 张**（search×1、functions×2、settings×2）。

---

## 三、风格一致性自评（逐张看图后）

**我实际打开看过的图**：候选池 41 张（联系表）、入围 17 张（白底/深底对照表）、关键道具放大表（Kayle / Soraka / Morgana / Ahri / Zoe）。

### 统一的方面

1. **同一来源**：17 张全部为 Riot 官方 Q版表情（Community Dragon `summoneremotes/tft`），同一渲染管线。
2. **同一规格**：全部 256×256、RGBA、透明底。
3. **同一画法**：相同头身比、相同描边与上色、相同高光处理。
4. **无脏边**：合成到深色背景上逐张检查，**没有**白色贴纸描边，也**没有**半透明脏边；官方素材外围是**柔和彩色光晕**（属美术设计）。

### 不完全统一的方面（如实说明）

1. **角色跨度大**：星之守护者（Jinx / Syndra / Soraka / Zoe / Morgana）+ 宇宙系（Ashe）+ 其他官方 Q版（Yone / Kayle / Caitlyn / Jinx / Janna / Lux / Tristana / Neeko / Lillia）。这是官方池的客观限制——**星守专属 Q版只有 7 张**（其中 2 张已被 gwen 用掉），不足以覆盖 16 个槽位。
2. **配色跨度**：整体偏粉紫（星守系），但 gameinfo 两张（Yone 深蓝、Kayle 蓝金）与 opgg 两张（白金/金）色温差异明显；functions 两张（Caitlyn 紫蓝、Jinx 白蓝）偏冷。
3. **光晕强度不一**：深色背景下各张光晕明显程度不同（星守系偏暖黄，Yone 偏冷白）。

**结论**：**画风统一**（同一官方系列、同一规格与画法），但**不是同一角色**，且配色跨度比 miku 那套大。

---

## 四、缺口与风险

### 缺口

1. **官方池缺少精确道具**：放大镜/望远镜、扳手/工具箱、齿轮在官方 Q版池中 **0 命中**；search / functions / settings 三项因此为「仅风格匹配」（search 的 rest 用「墙后窥探」作动作比喻，可视为弱语义匹配）。
2. **星守专属不足**：只有 7 张星守/星之宿敌系 Q版，无法覆盖 16 槽位，必须混用其他官方 Q版。
3. **分辨率 256×256**：低于建议的长边 ≥800px；侧栏小尺寸（30–48px）显示足够，若未来需要大图需另找来源。

### 风险

1. **光晕在深色背景下可见**：官方素材自带彩色光晕，star 皮肤当前侧栏为浅色画布（`#F4F0FF`），光晕不可见；若将来改深色侧栏背景，光晕会显形（miku 那套是白色贴纸描边，star 这套是彩色光晕，处理方式不同）。
2. **版权**：Riot 官方素材，授权口径「个人非商业粉丝使用，禁止再分发」；发布前需确认权利方许可。
3. **CDN 内容可能变动**：本次发现同一 URL 的当前内容与早先采集的候选**字节不同但像素相同**（仅 PNG 编码差异，透明区 RGB 不同，可见像素完全一致）。若未来 CDN 更新画面，需重新校验。

---

## 五、去重与校验结果

| 检查 | 结果 |
|---|---|
| 磁盘 PNG / manifest items | **17 / 17**，双向无孤儿 |
| md5 + 宽高逐条校验 | **失败 0 条** |
| 16 张（不含 idle）两两不同 | md5 唯一数 **16/16**；归一化像素哈希唯一数 **16/16** |
| 与 gwen 已用图重复 | **无**（16 张 gwen 素材逐张按归一化像素哈希比对） |
| 与 miku curated 重复 | **无** |
| 模拟 Rust `sidebar_asset_index` 解析 | 8 个导航 id 的 `rest` / `follower` **全部解析成功且均非同图**；`follower.idle` 解析成功 |

> 归一化像素哈希：把 alpha=0 的像素 RGB 归零后再哈希，用于识别「字节不同但画面相同」的同一张图。

---

## 六、未能验证

- 未在真实侧边栏 UI 中渲染验证（界面由另一位成员实现）；建议实现后确认 256×256 素材在 30/32/42/48px 各档下的清晰度与光晕表现。
- 未验证 star 皮肤下 `nav.<id>.bg` 与 `sidebar.bg`（本次均为空，仍走「跟随者图模糊放大」路径）。
- 未验证这些官方素材在不同 DPI 缩放下的表现。

---

## 七、交付物

- `%LOCALAPPDATA%\Seraphine\app\theme-assets\skins\star\follower-{home,search,gameinfo,functions,opgg,tft,auxiliary,settings,idle}.png`（9 张）
- `%LOCALAPPDATA%\Seraphine\app\theme-assets\skins\star\rest-{home,search,gameinfo,functions,opgg,tft,auxiliary,settings}.png`（8 张）
- 同目录 `manifest.json`
- 本文档 `docs/design/star-follower-set.md`（不含图片）
- 仓库内无任何图片入库；未提交、未 push。
