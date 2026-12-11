# 侧边栏深度定制：Q版（chibi）角色素材候选采集

- 日期：2026-12-09
- 性质：只读调研 + 候选素材下载到**本地缓存目录**；与界面代码工作并行，本阶段不写 UI。
- 用户原话：「侧边栏功能按钮在点击的时候有对应 Q版人物跟随，真正意义上的深度定制，而不是换个颜色」。
- 目标：每套皮肤 × 8 个导航项，每项至少 2 张 Q版角色候选；每套皮肤至少 2 张侧边栏竖版背景。

## 0. 前提、范围与合规

- **仅个人使用、非商业、不宣传**；授权问题不作为本次调研门槛，但每条来源如实记录作者与条款。
- **素材绝对不入库**：所有候选图片只写到 `%LOCALAPPDATA%\Seraphine\app\theme-assets\candidates\`，仓库内只新增本文档（`docs/design/chibi-assets.md`）。
- ImageGen 本轮用户已实测仍 **403（定价问题）**，未调用。
- 上次结论仍有效：Wallhaven / Pixiv / Danbooru / Anime-Pictures 本机不可达；AlphaCoders 403；Safebooru 公开 API 可用；Data Dragon 图片用**无版本号路径**（带版本号一律 403）；Community Dragon 可用。
- 未登录任何网站；未批量爬取；单文件均 ≤10 MB；**优先 rating=s**，但 Safebooru 上的 Miku 图实际全部是 **rating=q**（见风险节）。
- 未修改 `rust/app/src`、未新增依赖、未执行 `git add / commit / push / tag`、未修改 `docs/design/` 下已有文件、未 kill/重启/关闭英雄联盟客户端。

## 1. 交付物位置

### 1.1 本地候选（不入库）

根目录：`C:\Users\Administrator\AppData\Local\Seraphine\app\theme-assets\candidates\`

```
candidates/
├── manifest.json                 # 58 条候选记录（字段见任务要求）
├── gwen/
│   ├── _shared/                  # 原始下载（去重前的官方 Q版表情池）
│   ├── _backgrounds/             # 竖版 loading 背景
│   ├── home/    gwen-home-1.png, gwen-home-2.png
│   ├── search/  gwen-search-1.png, gwen-search-2.png
│   ├── gameinfo/ ...
│   ├── gamefunctions/ ...
│   ├── opgg/ ...
│   ├── tft/ ...
│   ├── auxiliary/ ...
│   └── settings/ ...
├── star/ (同样的目录结构)
└── miku/ (同样的目录结构)
```

- **实际下载成功：58 个候选**（每套皮肤：16 个导航 Q版 + 2~4 个背景；gwen 19、star 19、miku 20）。
- 每个文件在 `manifest.json` 中有：`id`、`file`、`url`、`author`、`rating`、`width`、`height`、`hasAlpha`、`bytes`、`md5`、`fetchedAt`、`license`、`note`。
- 校验：所有 58 个文件均存在且 >1000 字节；尺寸/alpha 由 Node 读 PNG IHDR（含 tRNS）与 JPEG SOF 得到，md5 由文件内容计算。

### 1.2 下载失败的候选（未写入 manifest）

| 尝试 | 结果 | 原因 |
| --- | --- | --- |
| `em_10140_chibi_zoe_starnemesis_sofunnyicannot_inventory.tft_accessories_1618.png`（`game/assets/` 路径） | HTTP 404，下载得到 162 B 错误页，已删除 | 该变体只存在于 `plugins/rcp-be-lol-game-data/.../assets/` 路径；改用正确路径后成功（manifest 中为 `star-search-2` / `star-settings-1`） |
| Safebooru `hatsune_miku+chibi+transparent_background+hammer` | 检出 1 张 2520×2520，但 tags 显示 6+boys/6+girls 的**拼图**，不是单角色 | 未下载，判定无合适来源 |
| Safebooru `hatsune_miku+rating:s` 相关（tall/portrait/wallpaper 等） | 计数均为 0 | Safebooru 上 Miku 图几乎全部 rating=q；无法获得 s 级 |

## 2. 关键发现：Riot 官方 Q版表情（最佳来源）

Community Dragon 导出的客户端资源中有大量**官方 Q版表情（summoner emotes）**，这是本次最理想的来源：

- 目录：`game/assets/loadouts/summoneremotes/tft/`（以及 `plugins/rcp-be-lol-game-data/global/default/assets/loadouts/summoneremotes/tft/`）。
- 完整文件清单：`https://raw.communitydragon.org/latest/cdragon/files.exported.txt`（实测 755,572 行）。
- 筛选关键词：`chibi`、`cafecuties`、`starguardian`（注意官方文件名里 star guardian 有时拼作 `starguarrdian`）。
- 实测格式：**PNG 256×256，colorType 6（RGBA，带透明通道）**，单文件 39–80 KB，主体完整、无裁切，构图为正方形居中，适合放在导航项旁做「点击后跟随」的小立绘。
- 与主题直接相关的官方 Q版：
  - **gwen**：`gwen_crystalrose_scissorgesture`、`gwen_crystalrose_needaride`、`gwen_huggingmicrogwen`、`gwen_crystalrose_lovehands`、`gwencosplay_scissorsgesture`（水晶玫瑰/cosplay，非咖啡甜心皮肤本体，但同为 Gwen 的 Q版造型）。
  - **咖啡甜心系列**：`annie_cafecuties_cakefight`、`vex_cafecuties_cakeforyou`、`vex_cafecuties_woocelebrationwoo`。
  - **星之守护者**：`jinx_starguarrdian_slysmile`、`syndra_starguardian_huggingmulti`。
  - **其它星/魔法系**：`soraka_praying3stars`、`soraka_starredup`、`zoe_starnemesis`、`ahri_prestige_fox`、`luxpengu_backtoback`。
- 授权：Riot Games 版权；个人非商业粉丝使用（见 `https://www.riotgames.com/en/legal`）。

**结论：gwen 与 star 两套的 8 个导航项，全部可以用官方 Q版表情，风格统一、质量高、带 alpha。**

## 3. 每个导航项的「角色/道具」映射建议

> 用户给的建议设定基本保留；因素材池的实际姿势，做了少量调整，并在表内说明。

| 导航项 | 建议设定 | gwen 皮肤实际映射 | star 皮肤实际映射 | miku 皮肤实际映射 |
| --- | --- | --- | --- | --- |
| 首页 home | 待机看板娘 | Gwen 剪刀手势 / 抱小 Gwen | 星守 Jinx 坏笑 / 星守 Syndra 抱星 | Miku 挥手 / 背包 Miku |
| 搜索信息 search | 拿放大镜/望远镜 | Neeko「找人」/ Yuumi 点赞 | Zoe 基础 / Zoe 大笑 | Miku 持放大镜 / Miku 变装 |
| 对局信息 gameinfo | 持剑或战报 | Riven 飞剑姿势 / Jinx 开打 | 星守 Jinx / 星守 Syndra | Miku 持剑 / Miku 剑动作 |
| 游戏功能 gamefunctions | 拿扳手/工具箱 | Tahm 厨师 / Aatrox 疯狂打字（工具/操作比喻） | Zoe / Lux+Pengu 组合 | Miku 魔法帽+杖 / 魔法杖 |
| OP.GG opgg | 数据板/图表 | Tahm 图钉 / Seraphine 麦克风播报 | Soraka 祈愿三星 / Soraka 星星评分 | Miku 持书 / 书本+帽 |
| 云顶之弈 tft | 棋子/小小英雄 | Gwen 坐骑 / 咖啡甜心 Annie 蛋糕大战 | Lux+Pengu / Ahri 狐狸 | Miku 小熊/月 / Miku 皇冠 |
| 辅助工具 auxiliary | 魔法书/法杖 | Gwen 爱心手 / 咖啡甜心 Vex 递蛋糕 | Soraka 祈愿 / Ahri | Miku 持勺 / Miku 麦克风 |
| 设置 settings | 齿轮/扳手 | Gwen cosplay 剪刀 / Vex 庆祝 | Zoe 大笑 / Soraka 星星 | Miku 变装 / Miku 耳机麦克风 |

**说明：**

- Riot 官方 Q版表情里**没有**「扳手」「齿轮」「图表」「望远镜」这类精确道具的 Gwen/星守 Q版，因此 gamefunctions / OP.GG / settings 用「动作/工具比喻」替代；这是素材池限制，不是随意凑数。
- miku 的放大镜、剑、书、魔法杖、麦克风是 Safebooru 上真实存在的 `hatsune_miku + chibi + transparent_background + <prop>` 命中项；扳手/齿轮/图表为 0 命中，故用其它姿势代替。
- miku 的 Q版来自同一套 `hatsune_miku_graphy_collection` 风格系列（640×640、黑描边、透明底），风格统一度较高。

## 4. 侧边栏竖版背景建议

| 皮肤 | 候选 | 尺寸 | 构图与建议 |
| --- | --- | --- | --- |
| gwen | `gwen-bg-1`（咖啡甜心格温 loading）；`gwen-bg-2`（灵魂斗士）；`gwen-bg-3`（战斗女王） | 308×560 | Data Dragon 官方 loading 竖图；主体在下半部，上中部适合放导航项；建议做暗化/模糊并降低透明度（≤0.25） |
| star | `star-bg-1`（星守阿狸）；`star-bg-2`（星守金克丝）；`star-bg-3`（星守拉克丝） | 308×560 | 同上；配色为粉/紫/金，与 star 主题一致 |
| miku | `miku-bg-1`（1536×2048）；`miku-bg-2`（1080×1687）；`miku-bg-3`（1138×2048）；`miku-bg-4`（1200×1500） | 见左 | Safebooru 同人竖版壁纸，rating=q；主体位置不一，需逐张裁切确认导航留白；建议做高模糊+低透明度处理 |

**注意：** Data Dragon loading 图是 **308×560 JPG，无 alpha**，不能直接当透明立绘；作为背景需要叠加半透明遮罩。Safebooru 竖图为 JPG，同样无 alpha。

## 5. 候选清单表（摘要）

> 完整 58 行（含 md5、字节数、fetchedAt）见本地 `candidates/manifest.json`。下表按皮肤/用途汇总，每个候选均在 manifest 中有独立 id。

### 5.1 gwen（19 条）

| 导航/用途 | 候选 id | 来源 | 作者 | rating | 尺寸 | alpha | 推荐用途 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| home | gwen-home-1 / gwen-home-2 | Community Dragon TFT emote | Riot Games | N/A | 256×256 | 是 | 待机看板娘 |
| search | gwen-search-1 / gwen-search-2 | Community Dragon TFT emote | Riot Games | N/A | 256×256 | 是 | 搜索/结果 |
| gameinfo | gwen-gameinfo-1 / gwen-gameinfo-2 | Community Dragon TFT emote | Riot Games | N/A | 256×256 | 是 | 对局/战报 |
| gamefunctions | gwen-gamefunctions-1 / gwen-gamefunctions-2 | Community Dragon TFT emote | Riot Games | N/A | 256×256 | 是 | 工具/操作 |
| opgg | gwen-opgg-1 / gwen-opgg-2 | Community Dragon TFT emote | Riot Games | N/A | 256×256 | 是 | 数据/播报 |
| tft | gwen-tft-1 / gwen-tft-2 | Community Dragon TFT emote | Riot Games | N/A | 256×256 | 是 | 小小英雄 |
| auxiliary | gwen-auxiliary-1 / gwen-auxiliary-2 | Community Dragon TFT emote | Riot Games | N/A | 256×256 | 是 | 辅助/魔法 |
| settings | gwen-settings-1 / gwen-settings-2 | Community Dragon TFT emote | Riot Games | N/A | 256×256 | 是 | 设置/反馈 |
| 背景 | gwen-bg-1 / gwen-bg-2 / gwen-bg-3 | Data Dragon loading | Riot Games | N/A | 308×560 | 否 | 竖版背景 |

### 5.2 star（19 条）

| 导航/用途 | 候选 id | 来源 | 作者 | rating | 尺寸 | alpha | 推荐用途 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| home | star-home-1 / star-home-2 | Community Dragon TFT emote | Riot Games | N/A | 256×256 | 是 | 星守待机 |
| search | star-search-1 / star-search-2 | Community Dragon TFT emote | Riot Games | N/A | 256×256 | 是 | 搜索/反馈 |
| gameinfo | star-gameinfo-1 / star-gameinfo-2 | Community Dragon TFT emote | Riot Games | N/A | 256×256 | 是 | 战报 |
| gamefunctions | star-gamefunctions-1 / star-gamefunctions-2 | Community Dragon TFT emote | Riot Games | N/A | 256×256 | 是 | 功能 |
| opgg | star-opgg-1 / star-opgg-2 | Community Dragon TFT emote | Riot Games | N/A | 256×256 | 是 | 数据/评分 |
| tft | star-tft-1 / star-tft-2 | Community Dragon TFT emote | Riot Games | N/A | 256×256 | 是 | 小小英雄 |
| auxiliary | star-auxiliary-1 / star-auxiliary-2 | Community Dragon TFT emote | Riot Games | N/A | 256×256 | 是 | 辅助/魔法 |
| settings | star-settings-1 / star-settings-2 | Community Dragon TFT emote | Riot Games | N/A | 256×256 | 是 | 设置/反馈 |
| 背景 | star-bg-1 / star-bg-2 / star-bg-3 | Data Dragon loading | Riot Games | N/A | 308×560 | 否 | 竖版背景 |

### 5.3 miku（20 条）

| 导航/用途 | 候选 id | 来源 | 作者 | rating | 尺寸 | alpha | 推荐用途 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| home | miku-home-1 / miku-home-2 | Safebooru | 未标注（同人） | **q** | 640×640 | 是 | 待机 |
| search | miku-search-1 / miku-search-2 | Safebooru | 未标注 | **q** | 640×640 | 是 | 放大镜/变装 |
| gameinfo | miku-gameinfo-1 / miku-gameinfo-2 | Safebooru | 未标注 | **q** | 640×640 | 是 | 持剑/剑动作 |
| gamefunctions | miku-gamefunctions-1 / miku-gamefunctions-2 | Safebooru | 未标注 | **q** | 640×640 | 是 | 魔法帽+杖 |
| opgg | miku-opgg-1 / miku-opgg-2 | Safebooru | 未标注 | **q** | 640×640 | 是 | 书本/数据 |
| tft | miku-tft-1 / miku-tft-2 | Safebooru | 未标注 | **q** | 640×640 | 是 | 小熊/皇冠 |
| auxiliary | miku-auxiliary-1（500×565）/ miku-auxiliary-2 | Safebooru | 未标注 | **q** | 640×640 / 500×565 | 是 | 勺/麦克风 |
| settings | miku-settings-1 / miku-settings-2 | Safebooru | 未标注 | **q** | 640×640 | 是 | 变装/耳机 |
| 背景 | miku-bg-1 ~ miku-bg-4 | Safebooru | 未标注 | **q** | 1080–1536 宽，1500–2048 高 | 否 | 竖版背景 |

## 6. 缺口清单（确实找不到合适素材的项）

| 皮肤 | 缺口 | 说明 |
| --- | --- | --- |
| gwen / star | **咖啡甜心格温 Q版表情** | Riot 官方 TFT Q版 Gwen 是「水晶玫瑰」/cosplay 造型，不是咖啡甜心皮肤本体；咖啡甜心系列只有 Annie / Vex 的 Q版。**没有咖啡甜心格温的官方 Q版**。 |
| gwen / star | **精确道具：扳手 / 齿轮 / 图表 / 望远镜** | 官方 Q版表情池没有这些道具；已用「厨师 / 打字 / 图钉 / 麦克风 / 星星」等动作比喻替代。 |
| miku | **rating=s 的 Q版** | Safebooru 上 Miku 图几乎全为 rating=q；所有 miku 候选均为 q 级，已单独标注。 |
| miku | **扳手 / 齿轮 / 云顶棋子 / 数据图表** | `hatsune_miku+chibi+transparent_background+{wrench,gear,chess,chart,game_controller}` 计数均为 0；已用其它姿势代替。 |
| 全部 | **竖版背景的“主体不压中上部”保证** | loading 图主体通常在下半部，基本符合；Safebooru 竖版壁纸需逐张人工裁切确认，本阶段只做了尺寸检查，未做像素级构图判定。 |

## 7. 风险与未核实项

1. **授权**：Riot 官方表情与 loading 图版权归 Riot；Safebooru 同人图版权归作者（Safebooru API 无 author 字段，无法逐张确认作者）。全部仅个人非商业使用；**素材不得入库**。
2. **rating=q**：所有 miku 候选来自 Safebooru 且 rating=q（questionable，Safebooru 站内相对温和的分级，不等于 NSFW）。用户要求「优先 s、q 级单独标注」，已逐条标注；若个人接受度更低，应弃用 miku 候选。
3. **角色一致性**：gwen 皮肤里混用了 Gwen、Annie、Vex、Neeko、Riven 等 Q版；star 里混用了 Jinx、Syndra、Zoe、Soraka、Ahri、Lux+Pengu。不是“同一角色 8 种姿势”，而是“风格统一的角色聚类”。若要求“同一角色”，gwen 只有 5 张 Gwen 本身 Q版，star 各角色 Q版数量更少，无法独立覆盖 8 项。
4. **分辨率**：Riot 官方 Q版 256×256，放大到侧栏 64–96 px 足够；若做更大尺寸（>128 px）会模糊。
5. **Data Dragon HEAD 403 / GET 200**：本机实测 HEAD 请求对 loading 图片返回 403，但 GET 正常；本阶段全部用 GET 下载。
6. **未验证**：Safebooru 竖版背景的构图留白（未逐张像素检查）；miku 作者身份（Safebooru 无 author 字段）；`hatsune_miku_graphy_collection` 系列是否全部同作者。
7. **不构成法律意见**：授权状态只是公开条款的如实记录。

## 8. 推荐的「一整套搭配」

- **gwen（深度定制）**：8 个导航项全部用 Community Dragon 官方 Q版表情（256×256、RGBA），首页=Gwen 剪刀手势、搜索=Neeko 找人、对局=Riven 飞剑、工具=Tahm 厨师、OP.GG=Seraphine 播报、TFT=Gwen 坐骑、辅助=Vex 递蛋糕、设置=Gwen cosplay；侧栏背景用 `gwen_cafe_loading.jpg`（308×560）做低透明度底图。
- **star**：同样 8 项全部用官方 Q版：首页=星守 Jinx、搜索=Zoe、对局=星守 Syndra、工具=Lux+Pengu、OP.GG=Soraka 三星、TFT=Ahri 狐狸、辅助=Soraka 祈愿、设置=Zoe 大笑；背景用 `jinx_sg_loading.jpg` 或 `ahri_sg_loading.jpg`。
- **miku**：用 Safebooru `hatsune_miku_graphy_collection` 系列 640×640 透明 Q版：放大镜=搜索、剑=对局、魔法杖=游戏功能、书=OP.GG、皇冠=云顶、麦克风=辅助/设置；背景用 `miku_tall1.jpg`（1536×2048）高模糊低透明度。注意全部 rating=q，仅个人使用。
- **共性**：所有 Q版为 PNG RGBA，适合做「点击导航项 → 对应 Q版淡入并轻微跟随/弹跳」；背景为 JPG 无 alpha，必须叠加遮罩。

## 9. 停止条件确认

- 完成候选采集（58 个）与本文档；未开始写界面代码；未提交/推送；未入库任何图片。
