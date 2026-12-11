# Miku Pixiv 高人气 contact sheet 与 Grok 皮肤素材可行性调研

- 日期：2026-12-11
- 性质：只读调研 + 候选下载/拼图到**本地缓存目录**；不入库、不改源码、不新增依赖、不 git add/commit/push/tag、不改 `docs/design/` 已有文件、未登录 Pixiv / B站 或任何账号、未使用凭据、未批量爬取、单文件 ≤10 MB、未 kill 用户客户端。
- 本地缓存根：`C:\Users\Administrator\AppData\Local\Seraphine\app\theme-assets\candidates\`
- 文档：本文件 `docs/design/asset-sources-pixiv-grok.md`（唯一新增文档）

---

## 0. 本轮用户裁决与结论

1. **用户要自己挑图**：本轮产出 Miku Pixiv 高人气候选的 **编号拼接图（contact sheet）+ index.json**，用户先看图选择；不预先下载原图（先前已下载的 3 张样本保留为样本）。
2. **本期只做 Grok 皮肤**：ChatGPT 龙娘 / DeepSeek 蓝鱼 / Claude 大小姐 **暂缓**，下文仅记为后续方向，不再展开采集。

### 0.1 核心结论表

| 项目 | 结论 |
| --- | --- |
| Miku Pixiv 候选 | 已产出 `sheet-1.png`（4×6，编号 1–24）与 `index.json`；筛选口径为 Safebooru `source:*pixiv*` + `rating=s` + 透明底标签 + 长边 ≥800，按 score 降序 |
| score 字段 | Safebooru score **真实但分值很低**（透明+Pixiv 集合 75 条中 score 0–6）；Gelbooru/Konachan/yande.re 本机不可达，Danbooru/Pixiv 不登录不抓 |
| Grok 皮肤 | 社区 Grok娘与 xAI Ani 两条线均存在；**无成套 17 张 Q版**。可拿立绘/壁纸/三视图/少量透明动态图；完整皮肤需用户提供图或截图+圆章底改造 |
| 其它三个 AI | 已确认存在（GPT 龙娘、DeepSeek 鲸鱼娘、Claude 书本娘），本轮暂缓 |

---

## 1. P1：Miku Pixiv 高人气候选 contact sheet

### 1.1 筛选口径与站点可达性

**实测结果：**

| 站点 | 结果 | score 有效性 |
| --- | --- | --- |
| Safebooru | `https://safebooru.org/index.php?page=dapi&s=post&q=index&tags=hatsune_miku+source:*pixiv*&limit=3` 实测 HTTP 200 | `score` 字段存在但普遍低：透明+Pixiv 集合样本 75 条，分值分布 `{0:39,1:19,2:13,3:3,6:1}`，最高 6 |
| Gelbooru | `curl: (35) Recv failure / Connection reset`，HTTP 000 | 未获取到 |
| Konachan | `curl: (28) Connection timed out`，HTTP 000 | 未获取到 |
| yande.re | `curl: (35) Recv failure / Connection reset`，HTTP 000 | 未获取到 |
| Danbooru / Pixiv | 按硬约束不登录/不抓；本机此前已知不可达 | 未使用 |

**最终口径（如实说明）：** 只能用 Safebooru 的公开字段；`score` 虽有效但 SampleNet 普遍低，不能等同于 Pixiv 收藏数。筛选条件：`rating=s`、`hatsune_miku`、`transparent_background`、`source:*pixiv*`、长边 ≥800、去重（md5/file_url），按 `score` 降序、`long edge` 次排序，取 top 24。透明底是**按 Safebooru 标签口径**，未逐张做像素级 alpha 校验。

### 1.2 产出文件

| 文件 | 绝对路径 | 说明 |
| --- | --- | --- |
| contact sheet | `C:\Users\Administrator\AppData\Local\Seraphine\app\theme-assets\candidates\miku-pixiv\sheet-1.png` | 1200×2040 PNG，4 列 × 6 行，编号 1–24，每格下方标注 score 与尺寸 |
| index | `C:\Users\Administrator\AppData\Local\Seraphine\app\theme-assets\candidates\miku-pixiv\index.json` | 24 条：编号 / booru id / score / width×height / hasAlpha / rating / pixiv 原链接(source) / 作者 / previewUrl / fileUrl / tags |

未把 contact sheet 或 index 写入仓库；未预先下载 24 张原图（仅用缩略图拼图；此前 3 张样本 `pixiv_*.png` 是上一轮样本，保留不动）。

### 1.3 前 5 名摘要

| 编号 | score | 尺寸 | Pixiv 原链接（source 字段） |
| --- | --- | --- | --- |
| 1 | 6 | 750×1200 | `http://img26.pixiv.net/img/takouji/10666685.png` |
| 2 | 3 | 2300×3500 | `http://i1.pixiv.net/img27/img/momonaruninja/28390209.png` |
| 3 | 3 | 1240×1754 | `http://img33.pixiv.net/img/steelleets/18015159.png` |
| 4 | 3 | 1000×750 | `http://img77.pixiv.net/img/yunikoniko/24276962_big_p2.png` |
| 5 | 2 | 1817×2625 | `http://img41.pixiv.net/img/masaki0450/22173302_big_p0.png` |

> 注意：编号 1 的 `width=750` 但 `height=1200`，长边满足 ≥800；编号 4 宽 1000、高 750，长边满足 ≥800。

### 1.4 使用方法

1. 用户打开 `sheet-1.png`，按编号挑选想要的图。
2. 从 `index.json` 查对应条目的 `source`（Pixiv 原链接）与 `fileUrl`（Safebooru 镜像）。
3. 用户选定后再下载原图；下载前检查单文件 ≤10 MB。
4. 若用户要直接接入 manifest，需要再确认每张图的透明底像素与角色构图；本轮只做候选展示。

---

## 2. P2：Grok 皮肤素材（本轮聚焦）

### 2.1 确认对象

用户说的是 xAI Grok 的拟人，主题包新增的是 Grok 皮肤，不是 ChatGPT/DeepSeek/Claude。

存在两条线（需在界面落地前确认画哪条）：

| 线 | 名称 | 形象 | 证据 |
| --- | --- | --- | --- |
| A. 社区二创 Grok娘 | ZipZipPipe《大AI和小AI们》系列 | 金色长发、黑色礼服、尖角与斧形饰物；媒体称「扛大斧头的毒舌大小姐」 | 图库 `https://genderswapai.com/zh-CN/ai-gijinka/grok`；B站视频 `BV1jbkQzYEUM` 简介；36氪/腾讯新闻 |
| B. xAI 官方 Ani | Grok 伴侣模式角色 | 金发双马尾哥特风；图库明确与社区 Grok娘分开列页 | 图库同页的 “Ani · 角色参考图”；澎湃/17173 等报道 |

**结论：两者都存在，但用户说「B站二创」更指向 A 线。落地前需用户确认。**

### 2.2 可得性

| 类型 | 实测/检索结论 | 适用性 |
| --- | --- | --- |
| 第三方图库立绘 | `grok_portrait.webp` 893×1600、`grok_wallpaper.webp` 1920×1080、`grok_turnaround.png` 1536×1024，直链下载成功 | 可做 idle/壁纸/角色档案；无透明底 |
| B站视频封面 | `api.bilibili.com/x/web-interface/view?bvid=...` 返回 `pic`，`i0/i1.hdslb.com` 直链下载成功；样本 1280×720 JPG | 可作参考或背景；无透明底、含文字/构图不可控 |
| B站动态原图 | `api.bilibili.com/x/polymer/web-dynamic/v1/detail?id=...` 可取 `i0.hdslb.com/bfs/new_dyn/...`；样本 1152×2048～2160×3840，4 张中 1 张 PNG RGBA | 唯一透明候选，但动态图是多角色合集，未逐张确认 Grok；不可依赖 |
| 成套 Q版/表情包 | **未找到**可供 8 导航项的成套 Grok Q版；图库九宫格生成器示例是原创机器人，不是 Grok娘 | 无合适来源 |
| 登录/凭据 | 视频封面与动态原图无需登录；搜索 API 实测返回风控 HTML，不能无登录检索 | 只能按已知 BVID/动态 ID 取图 |
| 贴纸/透明底 | 网络检索显示 Ani 在 X 上大量梗图/表情包，但本轮未登录/未抓取 X；B站动态透明样本不确定是否为 Grok | 未核实，不能承诺 |

### 2.3 可落地方案

1. **推荐（短期）**：若做 Grok 皮肤，先用 `grok_portrait.webp`（社区线）或用户指定的 Ani 参考图做 `follower.idle` 与角色档案；导航项暂沿用已有主题 Q版或抽象图标，避免用不透明截图硬凑。
2. **若用 B站视频帧**：只能截图；画面不透明且可能有字幕/水印。工程上用**圆章底/裁切**方案（裁成圆形徽章、加主题色描边、半透明遮罩），可视觉统一但不是“真透明 Q版跟随”。
3. **完整深度定制**：必须用户提供 17 张 Grok 图（8× rest+follower + idle），透明底 PNG 优先；用户选定 A/B 线后按其发色/服装/道具统一绘制。
4. **不建议**：自动批量抓 B站/X 表情包；无稳定 API、授权模糊、风格混乱。

---

## 3. 后续方向（本轮暂缓，不再采集）

已确认存在但本轮不展开：

- **ChatGPT 龙娘**（ZipZipPipe）：白发、龙角龙翼龙尾、白金礼服；资料最全，后续可优先。
- **DeepSeek 蓝色大肥鱼/鲸鱼娘**（上善无形原角色、ZipZipPipe 二创）：蓝发鲸尾、黑白女仆裙；图库标 CC BY-NC-SA 4.0，四者中 Q版素材最丰富，后续可优先。
- **Claude 捧书大小姐**（ZipZipPipe）：橙发、花朵发饰、层叠裙、捧书；有 CrossPet CC BY-NC-SA 4.0 表情生态。

当前缓存中这三个对象各有 2 条候选（上一阶段已下载），保留但不作为本轮交付重点。

---

## 4. 未核实项与风险

| 项 | 说明 |
| --- | --- |
| Safebooru `score` | 有效但只是 booru 分数（0–6），不等于 Pixiv 收藏/人气；contact sheet 按此口径排序 |
| 透明底标签 | 24 个候选的 hasAlpha 按 booru `transparent_background` 标签判定，未逐张像素校验 |
| B站动态图角色归属 | Grok 动态原图来自多角色合集，未逐张确认是否 Grok；透明样本不可直接依赖 |
| Grok 形象线 | A（ZipZipPipe 社区）与 B（xAI Ani）未裁决 |
| 授权 | Grok/GPT/Claude 未见统一开源许可；DeepSeek 图库标 CC BY-NC-SA 4.0；全部仅个人非商业使用 |
| 站点可达性 | Gelbooru/Konachan/yande.re 本机不可达；Danbooru/Pixiv 不登录不抓 |
| 范围 | 未批量爬取、未登录、未下载 24 张 Miku 原图、未修改源码/依赖、未 git add/commit/push/tag、未 kill 用户客户端 |

---

## 5. 候选拼接图与挑选方式（补交付）

本轮按用户要求补交**可直接看图挑选**的编号拼接图，用户只需看图选编号，不需要先打开网页或下载原图。

### 5.1 文件

| 文件 | 绝对路径 | 内容 |
| --- | --- | --- |
| top24 拼接图 | `C:\Users\Administrator\AppData\Local\Seraphine\app\theme-assets\candidates\miku-pixiv\sheet-top24.png` | 1680×2580 PNG，4 列 × 6 行，编号 1–24，非 chibi 高人气候选 |
| chibi 拼接图 | `C:\Users\Administrator\AppData\Local\Seraphine\app\theme-assets\candidates\miku-pixiv\sheet-chibi.png` | 1680×860 PNG，4 列 × 2 行，编号 25–32，8 张带 chibi 标签候选 |
| 索引 | `C:\Users\Administrator\AppData\Local\Seraphine\app\theme-assets\candidates\miku-pixiv\index.json` | 32 条，编号与两张图一一对应 |

两张图均只用 Safebooru 的 preview/thumbnail 拼成，未下载 24/8 张原图；top24 图约 1.59 MB，chibi 图约 0.53 MB，均 ≤10 MB。

### 5.2 本轮排序口径（明确）

- 数据源：上一轮同一集合 `hatsune_miku+transparent_background+source:*pixiv*`，共 75 条；本地按 `rating=s` 过滤后 74 条。
- 评分字段：**Safebooru XML `@score`**（不是 Pixiv 收藏数；分值范围实测 0–6）。Gelbooru / Konachan / yande.re 本机不可达，Danbooru / Pixiv 未登录未抓，因此没有其他评分字段可替代。
- top24：先排除 chibi，再要求长边 ≥800，去重后按 `score` 降序、`width×height` 次排序，取 24 张。
- chibi 25–32：取同一 75 条中全部 8 张带 `chibi` 标签且 `rating=s` 的图；其中 2 张长边 <800（520×520、506×600），为满足“全部 8 张”仍列入，并在 `index.json` 中保留真实尺寸，供用户自行判断。
- 透明底：`hasAlpha` 按 booru 标签 `transparent_background` 判定，未逐张做像素级 alpha 校验。

### 5.3 挑选方式

1. 打开 `sheet-top24.png` 和 `sheet-chibi.png`。
2. 记下想要的编号。
3. 在 `index.json` 里按 `no` 查：
   - `sourceUrl`：Pixiv 原链接（来自 Safebooru `source` 字段）；
   - `booruFileUrl`：Safebooru 镜像原图；
   - `artist` / `tags` / `score` / `width`×`height` / `hasAlpha`。
4. 用户选定后再下原图；下载前检查文件大小 ≤10 MB。本阶段不代下载原图。

### 5.4 前 5 名

| 编号 | score | 尺寸 | Pixiv 原链接 |
| --- | --- | --- | --- |
| 1 | 3 | 2300×3500 | `http://i1.pixiv.net/img27/img/momonaruninja/28390209.png` |
| 2 | 3 | 1240×1754 | `http://img33.pixiv.net/img/steelleets/18015159.png` |
| 3 | 3 | 1000×750 | `http://img77.pixiv.net/img/yunikoniko/24276962_big_p2.png` |
| 4 | 2 | 1817×2625 | `http://img41.pixiv.net/img/masaki0450/22173302_big_p0.png` |
| 5 | 2 | 2000×1991 | `http://img18.pixiv.net/img/bisonbison/27172441.png` |

> 上一轮曾有一张 score=6 但 `rating=q` 的图混入旧 `sheet-1.png`；本轮两张补交付图已按 `rating=s` 重新过滤，旧 `sheet-1.png` 不作为挑选依据。

---

## 6. Grok B 线参考 opus 评估

用户裁决：Grok 形象线采用 **B 线 xAI 官方 Ani（金发哥特双马尾）**，A 线黑金大斧头大小姐不再作为本皮肤方向。

### 6.1 参考 opus 抓取结果

- Opus URL：`https://www.bilibili.com/opus/1267050356349599749`，opus id `1267050356349599749`；作者 `-洛洛i-`。
- `https://api.bilibili.com/x/polymer/web-dynamic/v1/detail?id=1267050356349599749` 返回 `DYNAMIC_TYPE_ARTICLE`，动态 API 本身只给 cover；正文图片在后续 `https://api.bilibili.com/x/article/view?id=53767120&web_location=333.1387` 的 `data.opus.content.paragraphs[].pic.pics[]`。
- 实测共 **16 张图**，均为 **1024×1024 PNG**，`hasAlpha=false`（无透明通道，白色/浅色底）。
- 缓存：`C:\Users\Administrator\AppData\Local\Seraphine\app\theme-assets\candidates\grok-b\`（16 张 + `manifest.json` + `sheet.png` 预览拼图）。
- **同一角色判定：是。** 16 张全部是同一位金发蓝眼、黑色哥特蝴蝶结/头饰、精灵耳的角色，符合 B 线 Ani/Ani-like 设定。

### 6.2 姿势/表情差异与 17 张可行性

编号与差异（详见 `grok-b/sheet.png`）：

| 编号 | 姿势/表情 |
| --- | --- |
| 1 | 张嘴笑、双手/单手字母手势，星星装饰 |
| 2 | 害羞脸红、双手靠近脸，爱心装饰 |
| 3 | 眨眼鬼脸、双手扯脸 |
| 4 | 侧望/捂嘴，若有所思 |
| 5 | 全身站立、淋雨/水滴效果（唯一明显全身构图） |
| 6 | 眨眼笑脸、比 V 手势、星星 |
| 7 | 惊讶/张嘴、双手抬起 |
| 8 | 困惑、问号装饰 |
| 9 | 惊吓/大眼冒汗、双手前方 |
| 10 | 大哭/掩面 |
| 11 | 瞌睡/闭眼、手放胸前 |
| 12 | 生气/皱眉、红色生气符号 |
| 13 | 害羞捧脸、爱心 |
| 14 | 开心张嘴、双手握胸 |
| 15 | 严肃/不满、双手握物 |
| 16 | 哭泣、手挡脸 |

**结论：部分可落地，但不能严格满足「17 张全不同」。**

- 16 张均为同一角色且表情/姿势差异明显，**足够覆盖 8 个导航项的 rest/follower 配对（16 张）**。
- 17 张需求（8×2 + idle）还差 1 张不同的 idle；可暂时**复用 1 号或 5 号**作为 idle（1 号可爱挥手感，5 号全身像更接近“待机立绘”），但这属于重复复用，不是完整 17 张独立素材。
- 缺口：**1 张独立 idle**；若要求每项两个姿势都语义贴导航（搜索/设置/OP.GG 等），当前只有表情差异，缺少“放大镜/齿轮/数据板/工具箱”等明确道具语义。
- 所有图无 alpha，且为半身构图居多。落地必须用**圆章底/裁切/半透明遮罩**：把方形或圆形区域裁出，加主题色描边，避免直接露出白底。

建议映射（可直接在工程阶段参考）：

| slot | 图号 |
| --- | --- |
| idle | 1（暂复用）或 5（全身待机） |
| 首页 home | rest 6 / follower 1 |
| 搜索 search | rest 8（困惑）/ follower 7（惊讶发现） |
| 对局信息 gameinfo | rest 12（生气）/ follower 15（严肃） |
| 游戏功能 gamefunctions | rest 7（动手惊讶）/ follower 6（比 V 操作） |
| OP.GG opgg | rest 4（思考）/ follower 9（震惊数据） |
| 云顶之弈 tft | rest 14（开心）/ follower 16（哭泣，胜负情绪） |
| 辅助工具 auxiliary | rest 13（爱心捧脸）/ follower 2（害羞） |
| 设置 settings | rest 11（闭眼瞌睡）/ follower 10（大哭，错误态反馈） |

如需**严格 17 张不重复、带道具语义**，本 opus 不够，仍必须用户提供/绘制补足 1 张 idle 与道具版姿势。

---

## 7. Pixiv 选定集（G2，最终口径）

### 7.1 筛选准则（最新）

- **允许泳装 / 水着**；
- 评级 **s/q 均允许**，**e 级硬排除**：不做筛选、不下载、不展示；如候选池出现 e 级直接跳过并计数；
- 排除：线稿/草图、分辨率过低、非单角色（多人合影不再绝对排除，但降优先级；若入选在 index 标 `multiCharacter: true` 并建议裁切/取指定角色）；
- 优先顺序：同一画师/同一画风 > 高分辨率 > 透明底 > 姿势可辨认 > Safebooru `score`（字段仍是 `Safebooru XML @score`，不等于 Pixiv 收藏数；pixiv 人气未登录核验）。

### 7.2 产物与最终选集

- 选定 9 张：`C:\Users\Administrator\AppData\Local\Seraphine\app\theme-assets\candidates\miku-pixiv\selected\`
- 备选 8 张：`C:\Users\Administrator\AppData\Local\Seraphine\app\theme-assets\candidates\miku-pixiv\alternates\`
- 选定集拼接图：`C:\Users\Administrator\AppData\Local\Seraphine\app\theme-assets\candidates\miku-pixiv\sheet-selected.png`（1260×1260，3×3，编号 1–9 并标导航项名）
- 清单：`C:\Users\Administrator\AppData\Local\Seraphine\app\theme-assets\candidates\miku-pixiv\index.json`（17 条：9 selected + 8 alternates）
- 口径记录：`C:\Users\Administrator\AppData\Local\Seraphine\app\theme-assets\candidates\miku-pixiv\selection-criteria.json`
- 候选池中 **e 级计数为 0**（两个 Safebooru 查询集合内未出现 rating=e），因此“已跳过 e 级 0 张”；s/q 均允许，选定集中有 1 张 q（编号 1，泳装/水着），8 张 s。
- 本轮全部 17 条按标签均为透明底（hasAlpha=true），多人合影在排序中降优先级；最终选定/备选未收录 `multiCharacter=true` 项。
- pixiv 人气未登录核验；排序只用 Safebooru `@score` + 质量启发式，跨画师混用时风格不完全一致。

最终选定 9 张（编号 → 导航项 / 画师 / score / 尺寸 / pixiv 原链接）：

| 编号 | slot | 画师 | score | 尺寸 | Pixiv 原链接 |
| --- | --- | --- | --- | --- | --- |
| 1 | 首页/idle | takouji | 6 | 750×1200 | `http://img26.pixiv.net/img/takouji/10666685.png` |
| 2 | 首页 | momonaruninja | 3 | 2300×3500 | `http://i1.pixiv.net/img27/img/momonaruninja/28390209.png` |
| 3 | 搜索 | steelleets | 3 | 1240×1754 | `http://img33.pixiv.net/img/steelleets/18015159.png` |
| 4 | 对局信息 | yunikoniko | 3 | 1000×750 | `http://img77.pixiv.net/img/yunikoniko/24276962_big_p2.png` |
| 5 | 游戏功能 | 0811neon | 1 | 5640×4738 | `http://img78.pixiv.net/img/0811neon/25073655_big_p0.png` |
| 6 | OP.GG | 0811neon | 1 | 1600×2000 | `http://img78.pixiv.net/img/0811neon/25073655_big_p3.png` |
| 7 | 云顶 | 0811neon | 1 | 2217×900 | `http://img78.pixiv.net/img/0811neon/25073655_big_p4.png` |
| 8 | 辅助 | 0811neon | 1 | 1600×900 | `http://img78.pixiv.net/img/0811neon/25073655_big_p1.png` |
| 9 | 设置 | yunikoniko | 1 | 1000×750 | `http://img77.pixiv.net/img/yunikoniko/24276962_big_p1.png` |

> 风格说明：编号 5–8 来自 ogino/0811neon 同一组，风格最统一；1/2/3/4/9 为跨画师补充，画质/透明底优先但风格不完全一致。若后续需要更统一，可把 1/3/4/9 替换为 ogino 余下备选。

---

## 9. v2 重选（更严格口径，覆盖 v1）

用户选择 A：对 Pixiv 选定集按更严格口径重做；v1 的 `selected/` 与 `alternates/` 已移至 `C:\Users\Administrator\AppData\Local\Seraphine\app\theme-assets\candidates\miku-pixiv\_old-selected\` 备查。

### 9.1 口径

优先级：同一画师 > 单角色 > 姿势可辨认 > 角色一致 > 分辨率/透明底。

- 排除：多人合影、脸部特写/裁切头像、躺卧/侧躺、线稿/草图、分辨率长边 <800、非初音未来形象。
- 泳装可；评级 s/q 可；e 级硬排除并计数（本轮候选池 rating=e 为 0）。
- 白底可，用户统一抠图；真透明 PNG 更好。
- 最多 3 个画师；本轮最终 **只用 2 个画师**：`0811neon`（ogino）7 张 + `momonaruninja` 2 张，占选定 9 张的 **100% 两画师内**。
- 评分字段仍是 Safebooru XML `@score`，只作弱排序；pixiv 人气未登录核验。

### 9.2 产物

- 选定 9 张：`candidates\miku-pixiv\selected\`（`01-idle.png` … `09-settings.png`）
- 备选 8 张：`candidates\miku-pixiv\alternates\`（`10-alt.png` … `17-alt.png`）
- 白底拼接图：`C:\Users\Administrator\AppData\Local\Seraphine\app\theme-assets\candidates\miku-pixiv\sheet-selected-v2.png`（1260×1260，3×3，编号 1–9，标导航项名）
- 清单：`candidates\miku-pixiv\index.json`（17 条，按新字段重写）
- 口径记录：`candidates\miku-pixiv\selection-criteria-v2.json`

### 9.3 选定 9 张

| 编号 | 导航/语义 | 画师 | 同画师组 | rating | 尺寸 | 语义匹配度 | pixiv 原链接 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 待机 | 0811neon | 是 | s | 5640×4738 | 待机/工具（围裙厨房，工具近似） | `http://img78.pixiv.net/img/0811neon/25073655_big_p0.png` |
| 2 | 首页 | 0811neon | 是 | s | 1600×900 | 仅风格匹配（表情） | `http://img78.pixiv.net/img/0811neon/25073655_big_p1.png` |
| 3 | 搜索/观察 | 0811neon | 是 | s | 1600×3000 | 仅风格匹配（站姿/出行） | `http://img78.pixiv.net/img/0811neon/25073655_big_p2.png` |
| 4 | 战斗/对局 | 0811neon | 是 | s | 1600×2000 | 仅风格匹配（站姿/出行） | `http://img78.pixiv.net/img/0811neon/25073655_big_p3.png` |
| 5 | 工具/机械 | 0811neon | 是 | s | 2217×900 | 仅风格匹配（站姿） | `http://img78.pixiv.net/img/0811neon/25073655_big_p4.png` |
| 6 | 数据/图表 | 0811neon | 是 | s | 1600×2495 | 仅风格匹配（站姿） | `http://img78.pixiv.net/img/0811neon/25073655_big_p5.png` |
| 7 | 棋子/坐骑 | 0811neon | 是 | s | 1600×900 | 仅风格匹配（站姿） | `http://img78.pixiv.net/img/0811neon/25073655_big_p6.png` |
| 8 | 魔法书 | momonaruninja | 跨画师 | s | 2300×3500 | 战斗/道具（伞/姿态，非书） | `http://i1.pixiv.net/img27/img/momonaruninja/28390209.png` |
| 9 | 齿轮/设置 | momonaruninja | 跨画师 | s | 1400×1050 | 仅风格匹配（站姿） | `http://i3.pixiv.net/img27/img/momonaruninja/35213885_big_p21.png` |

跨画师情况：1–7 为 ogino/0811neon 同组；8–9 为 momonaruninja，透明底与配色接近但线条/脸型存在差异。

### 9.4 缺口与 v1 差异

- **缺口**：没有任何单一画师能在严格口径下凑出 9 张；ogino 最多 7 张，因此必须引入第 2 画师。导航语义只有“待机/工具”近似，放大镜、剑、机械、数据、棋子、魔法书、齿轮多数为“仅风格匹配”。
- **v1 被替换**：v1 编号 1（takouji，750×1200，脸部/泳装倾向）、3（steelleets）、4（yunikoniko）、9（yunikoniko）被替换为 ogino 余下 4 张与 momonaruninja 2 张；v1 编号 2、5、6、7、8 保留同类来源但重新按语义排序。
- e 级跳过计数：0（候选池无 rating=e）。
- 文件均以新 `index.json` 为准；`sheet-selected.png` 为 v1，挑选时请用 `sheet-selected-v2.png`。

---

## 10. v2b 修正（替换用户点名的 3 张不合格图）

用户看过 `sheet-selected-v2.png` 后指出 3 张仍不合格：#9 是脸特写、#7 画面有第二个蓝发角色、#5 是 2217×900 超宽横图且主体不可辨。该判断被接受。

### 10.1 处理

- 旧 `selected/` 已移到 `candidates\miku-pixiv\_v2a\` 备查。
- 新选定 9 张已写入 `candidates\miku-pixiv\selected\`。
- 新拼接图：`C:\Users\Administrator\AppData\Local\Seraphine\app\theme-assets\candidates\miku-pixiv\sheet-selected-v2b.png`（1260×1260，3×3，编号 1–9，标导航项名）。
- `index.json` 已覆盖为 v2b，旧 v2a 条目保留在 `_v2a` 的文件中，不再作为当前清单。

### 10.2 替换明细

| 编号 | 导航 | 原 v2a | v2b 替换 | 画师 | 尺寸 | 纵横比 | 头占比估计 | 去向 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 5 | 工具/机械 | 0811neon 2217×900 超宽 | 备选 #12 | takouji | 750×1200 | portrait | ≤1/3 | 旧 #5 移入备选 |
| 7 | 棋子/坐骑 | 0811neon 1600×900 多人 | 备选 #13 | steelleets | 1240×1754 | portrait | ≤1/3 | 旧 #7 移入备选 |
| 9 | 齿轮/设置 | momonaruninja 1400×1050 脸特写 | 备选 #17 | akihisadao | 1200×1691 | portrait | ≤1/3 | 旧 #9 移入备选 |

### 10.3 v2b 选定 9 张

| 编号 | 导航 | 画师 | 尺寸 | 纵横比 | 头占比估计 | pixiv 原链接 |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 待机 | 0811neon | 5640×4738 | landscape | ≈1/2 | `http://img78.pixiv.net/img/0811neon/25073655_big_p0.png` |
| 2 | 首页 | 0811neon | 1600×900 | landscape | ≈1/2 | `http://img78.pixiv.net/img/0811neon/25073655_big_p1.png` |
| 3 | 搜索/观察 | 0811neon | 1600×3000 | portrait | ≈1/3~1/2 | `http://img78.pixiv.net/img/0811neon/25073655_big_p2.png` |
| 4 | 战斗/对局 | 0811neon | 1600×2000 | portrait | ≈1/3~1/2 | `http://img78.pixiv.net/img/0811neon/25073655_big_p3.png` |
| 5 | 工具/机械 | takouji | 750×1200 | portrait | ≤1/3 | `http://img26.pixiv.net/img/takouji/10666685.png` |
| 6 | 数据/图表 | 0811neon | 1600×2495 | portrait | ≈1/3~1/2 | `http://img78.pixiv.net/img/0811neon/25073655_big_p5.png` |
| 7 | 棋子/坐骑 | steelleets | 1240×1754 | portrait | ≤1/3 | `http://img33.pixiv.net/img/steelleets/18015159.png` |
| 8 | 辅助 | momonaruninja | 2300×3500 | portrait | ≈1/2 | `http://i1.pixiv.net/img27/img/momonaruninja/28390209.png` |
| 9 | 齿轮/设置 | akihisadao | 1200×1691 | portrait | ≤1/3 | `http://i2.pixiv.net/img48/img/akihisadao/34081962_big_p1.png` |

### 10.4 差异与风险

- 同画师占比由 v2a 的 7/9 降至 **5/9（0811neon）**；另外 4 张分别来自 takouji、steelleets、momonaruninja、akihisadao。为遵守“不要为凑同画师保留不合格图”，这是可接受的下降。
- 被替换的 3 张不合格图（旧 #5/#7/#9）未删除，已作为备选保留，便于追溯。
- #1/#2 仍为 ogino 同组横构图；用户本轮只点名 #5/#7/#9，故未额外替换。若继续严格化，应优先替换这两张。
- e 级跳过计数仍为 0；未登录 pixiv、未抓取 pixiv、未提交、未改源码。

---

## 11. 停止条件确认

已产出编号拼接图、index、Grok B 线 opus 评估、Pixiv v2b 修正集；未开始界面代码。下一步等待用户确认 Grok B 线映射与 v2b 选集。
