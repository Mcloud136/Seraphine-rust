# 角色主题皮肤素材来源调研（立绘 / 图标 / 插画）

- 日期：2026-12-09
- 性质：ad hoc 只读调研，与正在跑的 design-system 阶段并行、互不依赖；**不属于已批准计划的阶段**。
- 交付范围：仅本文件。未修改 `rust/app/src` 或任何现有源码；未新增依赖；未把任何外部图片/图标写入仓库；未执行 `git add / commit / push / tag`；未调用 ImageGen；未登录任何网站；未修改 `docs/design/` 下其他文件。
- 验证基线：Data Dragon `16.24.1`（2026-12-09 抓取）；Community Dragon `latest`（2026-12-09 抓取）。站点内容与计数会变化，下文计数均为抓取时点值。
- 证据等级：`实测` = 本机 HTTP/样本文件检查；`检索` = 仅搜索结果/文档描述，未直连验证；`未核实` = 明确标注的空白项。

---

## 0. 调研范围与用户前提（必须保留）

### 0.1 用户前提声明

- 本工具**仅个人使用，不用于商业用途，也不用于宣传**；授权问题**暂不作为本次调研的门槛**。
- 但本仓库目前是**公开分发**的（GitHub + Gitee）。因此本文对每条来源**如实记录授权/使用条款状态**（一句话 + 来源 URL），以便以后若要公开发布时回溯。
- 本阶段**只调研、不落地**：不把任何外部素材写进仓库，不做素材包，不改代码。

### 0.2 调研范围

1. 咖啡甜心格温 / 英雄联盟官方素材：Data Dragon、Community Dragon 的 splash、loading、tile、头像、技能图标、段位/状态/UI 图标。
2. 初音未来素材：piapro / Crypton 官方、Wikimedia Commons、萌娘百科、壁纸/立绘站、GitHub 开源主题与图标包。
3. 成套图标集：Iconify 聚合（含二次元/角色相关集）、Fluent Emoji / Fluent System Icons、Remix Icon、Phosphor、game-icons 等。
4. 二次元风格插画/空态插画：unDraw、Storyset、Open Peeps、ManyPixels、いらすとや，以及 Pixiv、Danbooru/Safebooru、Anime-Pictures 等获取门槛。
5. 图片生成路线：记录 ImageGen 上一轮 403（定价问题）的事实；本轮不调用。

### 0.3 不在范围

- 不做素材下载/打包/入库；不写抓取脚本；不评估具体 UI 布局；不替代法律意见。
- 不讨论 Riot / Crypton 的商务授权流程，只记录公开条款与可得性。

---

## 1. 方法与判定

### 1.1 实际使用的手段

- 检索：WebSearch / WebFetch。
- 直连探测：`curl -sSI`（HEAD）与 `curl -sS`（GET / JSON / XML API），检查 HTTP 状态、`Content-Type`、`Content-Length`。
- 样本检查：仅对关键候选，把**单个**样本下载到系统临时目录 `%TEMP%`，用 Node 脚本读取文件头：
  - JPEG：解析 SOF 标记，得到宽高；
  - PNG：解析 IHDR，得到宽高、bit depth、color type；color type 6/4 或 palette + tRNS 视为带 alpha。
  - 检查后立即 `rm`，未写入仓库；单文件最大 3.87 MB（Safebooru 全尺寸 PNG），均小于 10 MB。
- 未使用账号登录、未提供任何凭据、未使用 API Key；未批量下载。

### 1.2 结论判定

| 标签 | 含义 |
| --- | --- |
| 可用 | 本机实测能直接拿到，格式/尺寸满足或接近需求 |
| 部分可用 | 能拿到，但存在透明底缺失、分辨率不足、需登录/需逐项确认、或授权不明等限制 |
| 不可用 | 实测拿不到，或明确无所需内容 |
| 本机不可达 | 本机网络下 curl/WebFetch 超时、DNS 失败或被 403 拒绝；不代表站点永久不可用 |

### 1.3 验证统计（详见第 7 节）

- 实际发起约 115 条验证记录（HTTP/WebFetch 与图标子请求），覆盖约 90 个不同 URL（含 JSON 目录）。
- 其中关键资源 URL 约 60 个；返回 200/302 的约 50 个。
- 下载并检查图片头 **19 个样本**，全部已删除。
- 明确失败/不可达 **10+ 个端点或站点**（超时、DNS、403、404）。
- 仅凭检索结果、未直连验证的条目 **10 条**，已在第 6.2 节逐条列出。

---

## 2. 结论摘要（先看这里）

1. **英雄联盟官方素材能拿到，而且路径稳定、可自动化。**
   - Data Dragon 提供 Gwen 全皮肤 splash（1215×717 JPG）、loading（308×560 JPG）、tile（380×380 JPG）、方形头像（128×128 PNG，**无 alpha**）、技能/被动图标（64×64 PNG，**无 alpha**）。
   - Community Dragon 提供同皮肤的 `centered / uncentered / tile` splash（1280×720 JPG）、loadscreen（308×560 JPG）、炫彩预览、ability icons（64×64 PNG，无 alpha），以及段位徽章（1280×720 PNG，**有 alpha**）、迷你段位徽章（80×80 PNG/SVG，有 alpha）、段位状态条（36×108 PNG，有 alpha）、匹配页金币/补刀等功能图标。
   - **咖啡甜心 格温 = skin num 11 / skin id 887011**（en_US：`Cafe Cuties Gwen`；zh_CN：`咖啡甜心 格温`）；炫彩为 12–19。星之守护者系列同理可得，示例：Ahri 14、Jinx 4、Lux 6（splash 均实测 200）。
   - 限制：官方 splash/loading/tile **都不是透明底**；官方没有可直接下载的“透明角色立绘 cutout”。要做 hero 立绘，只能用官方原画裁切/渐变遮罩，或使用同人透明 PNG。

2. **初音未来的官方素材有 CC BY-NC 3.0 渠道，但官方网页图分辨率不足。**
   - piapro / Crypton 官方说明：**官方原画适用 CC BY-NC 3.0**（非商业、署名）；PCL 允许非营利二次创作，但**禁止用于宣传/广告**。这与“个人使用、非商业、不宣传”前提一致。
   - 实测 piapro 角色页 `ch_img_miku.png` 仅 **519×791**（PNG，有 alpha），长边 < 1000，做首页 hero 不够；未发现官方高分辨率透明立绘下载入口。
   - **透明底、长边 ≥1000 的完整立绘确实存在，但在同人站**：Safebooru 公开 XML API（无需 Key）有 114,736 条 Miku 帖、549 条 `transparent_background`、366 条 `transparent_background + full_body`；实测样本 2195×2852、2173×2897 PNG RGBA。**版权归同人作者，站点不授予许可**，只能按用户声明作个人使用，不能当作可再分发素材。

3. **没有可用的“Miku / Gwen 角色专属成套 UI 图标集”。**
   - Iconify 搜索 `miku` / `hatsune` 均为 0；`anime` 命中的是 Android 应用图标/分类图标，不是角色素材。
   - 可用的成套方案是“通用但可换色”：Phosphor（9,072，MIT）、Fluent System Icons（20,015，MIT，项目已在用）、Remix Icon（3,188，Apache 2.0）、game-icons（4,133，CC BY 3.0，需署名）。
   - 二次元风格备选：**withicons-anime**（1,000，MIT，9 个导航项全覆盖），但它是 **UI Multicolor，填充色硬编码**（实测 `#2b2148` / `#ff5d78` 等），不能像单色图标那样整组换色。
   - Miku 专属图标包只找到 Android 图标包：28 个图标、72×72 PNG，远不足以覆盖 9 个导航 + 段位/状态/功能图标。

4. **空态/错误态：没有“二次元角色主题”现成插画库。**
   - unDraw（免费商用、免署名，禁止打包转售/训练）、Storyset（免费需署名，SVG/PNG 可改色）、Open Peeps（CC0，手绘风）、ManyPixels（检索称免费商用免署名，但官网许可页未直接核实）、いらすとや（日系可爱，免费商用但有再分发/21 点/高分辨率限制）。
   - 这些都不是 Miku/Gwen 风格；直接混用会“出戏”。深度主题的空态更建议**自制内联 SVG**，或用上述库只做中性空态并重着色。

5. **明确拿不到 / 本机不可达的项（不要用模糊表述掩盖）：**
   - Wallhaven、Pixiv、Danbooru、Anime-Pictures：**本机 curl 与 WebFetch 均超时/失败**。
   - AlphaCoders：**403 Forbidden**（Cloudflare）。
   - Community Dragon `cdn.communitydragon.org` 的**皮肤级** portrait / loadscreen / splash 路径：**404**；只有默认 champion portrait 可用。
   - 官方 Miku 高分辨率透明立绘：**未找到官方下载**；官方页仅 519×791。
   - Miku 专属完整 UI 图标集：**不存在可用来源**。
   - 二次元角色主题空态插画库：**未找到**。
   - “星之守护者 格温”皮肤：**不存在**；Gwen 的皮肤列表里没有 Star Guardian，star 主题只是“星之守护者灵感”。
   - ImageGen：上一轮返回 **403（定价问题）**；本轮未调用，未验证是否恢复。

6. **最可行组合（一句话）：** gwen/star 用 Data Dragon + Community Dragon 的官方原画与段位徽章（固定版本、运行时本地缓存、不入库）；miku 用 Safebooru 透明立绘（仅个人、不入库）+ piapro CC BY-NC 小图；功能图标统一 Phosphor/Fluent（MIT、可换色），主题化备选 withicons-anime（MIT、调色板固定）；空态用 unDraw/いらすとや重着色或自制 SVG。

---

## 3. 分类资源清单

> URL 一律写可直接访问的形式；目录型 URL 返回 JSON/HTML 列表。尺寸为实测或官方页面标注；未实测的写“未测”。

### 3.1 英雄联盟官方：Data Dragon

Data Dragon 是 Riot 官方静态数据 CDN，图片 **无需 Key、无需登录**，响应带 `Access-Control-Allow-Origin: *`（splash/loading/tile/champion icon 实测）。

| 来源 | URL | 内容 | 格式/尺寸 | 透明底 | 获取方式 | 可自动化 | 授权状态 | 结论 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Data Dragon 版本列表 | `https://ddragon.leagueoflegends.com/api/versions.json` | 当前/历史版本号 | JSON | — | 直链 GET | 是 | Riot 版权；Riot “Legal Jibber Jabber” 允许免费非商业粉丝项目，商用需授权 | 可用 |
| Data Dragon 英雄数据（en_US） | `https://ddragon.leagueoflegends.com/cdn/16.24.1/data/en_US/champion/Gwen.json` | Gwen 皮肤 num/id/name、技能图标文件名 | JSON | — | 直链 GET | 是 | 同上 | 可用 |
| Data Dragon 英雄数据（zh_CN） | `https://ddragon.leagueoflegends.com/cdn/16.24.1/data/zh_CN/champion/Gwen.json` | 国服皮肤名（实测 `咖啡甜心 格温` = num 11 / id 887011） | JSON | — | 直链 GET | 是 | 同上 | 可用 |
| 皮肤 splash 原画 | `https://ddragon.leagueoflegends.com/cdn/img/champion/splash/Gwen_11.jpg` | 咖啡甜心 格温 原画 | JPEG **1215×717**（实测 223,387 B） | 否 | 直链 GET | 是（按 skin num 拼 URL） | 同上 | 可用 |
| 皮肤 loading 图 | `https://ddragon.leagueoflegends.com/cdn/img/champion/loading/Gwen_11.jpg` | 加载页竖图 | JPEG **308×560**（实测 60,828 B） | 否 | 直链 GET | 是 | 同上 | 可用 |
| 皮肤 tile 方图 | `https://ddragon.leagueoflegends.com/cdn/img/champion/tiles/Gwen_11.jpg` | 方形皮肤图 | JPEG **380×380**（实测 52,750 B） | 否 | 直链 GET | 是 | 同上 | 可用 |
| 英雄方形头像（默认） | `https://ddragon.leagueoflegends.com/cdn/16.24.1/img/champion/Gwen.png` | Gwen 默认方形头像 | PNG **128×128，colorType 2（无 alpha）** | 否 | 直链 GET | 是 | 同上 | 可用（需圆角/底色遮罩） |
| 技能图标 Q/W/E/R | `https://ddragon.leagueoflegends.com/cdn/16.24.1/img/spell/GwenQ.png`（同规则 W/E/R） | 技能图标 | PNG **64×64，无 alpha**（实测 Q） | 否 | 直链 GET | 是 | 同上 | 可用（适合方形徽章） |
| 被动图标 | `https://ddragon.leagueoflegends.com/cdn/16.24.1/img/passive/Gwen_Passive.png` | 被动图标 | PNG **64×64，无 alpha**（实测） | 否 | 直链 GET | 是 | 同上 | 可用 |
| 星之守护者示例 | `https://ddragon.leagueoflegends.com/cdn/img/champion/splash/Ahri_14.jpg`；`.../Jinx_4.jpg`；`.../Lux_6.jpg` | 星守原画（Ahri/Jinx/Lux） | JPEG 1215×717（同规则） | 否 | 直链 GET | 是 | 同上 | 可用 |
| Riot 粉丝项目政策 | `https://www.riotgames.com/en/legal` | “Legal Jibber Jabber” 条款 | HTML | — | 直接访问 | — | 允许免费、非商业粉丝项目；Riot 可随时叫停；不得商用/暗示官方背书 | 已读（非法律意见） |

**要点：**

- splash/loading/tile 的图片路径**不带版本号**（`/cdn/img/champion/...`），只有 JSON 带版本；因此 URL 稳定，但内容会随版本更新。若要可重复构建，建议固定 Data Dragon 版本并把图片与 JSON 一起缓存。
- 技能/被动图标虽然扩展名是 `.png`，但实测 **colorType 2（无 alpha）**；不要假设透明底。若 UI 需要透明技能图标，需要自己做底图/圆角容器，或从 Community Dragon 找带 alpha 的其它资源（本次未找到 Gwen 技能带 alpha 的版本）。
- **没有官方透明角色 cutout**。官方 splash 是带背景的横向插画；hero 立绘只能裁切 + 渐变遮罩，或使用同人透明 PNG（见 3.4）。

### 3.2 英雄联盟官方/社区镜像：Community Dragon

Community Dragon 是对 Riot 客户端/游戏文件的公开导出与镜像，**不是 Riot 官方授权仓库**；文件版权仍属 Riot。目录可用 `json/` 前缀取 JSON 列表（官方文档明确说明）。

| 来源 | URL | 内容 | 格式/尺寸 | 透明底 | 获取方式 | 可自动化 | 授权状态 | 结论 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 根目录 / 文档 | `https://raw.communitydragon.org/latest/`；`https://github.com/communitydragon/docs/blob/master/assets.md` | 资源树、路径规则、常用资产说明 | HTML/MD | — | 直接访问 | 是（配合 json 列表） | Riot 版权；Community Dragon 不授予额外许可 | 可用 |
| 皮肤资源目录（JSON 列表） | `https://raw.communitydragon.org/json/latest/plugins/rcp-be-lol-game-data/global/default/assets/characters/gwen/skins/skin11/` | 该皮肤的文件清单 | JSON | — | GET | 是 | 同上 | 可用 |
| 皮肤 splash（居中/非居中/方形） | `https://raw.communitydragon.org/latest/plugins/rcp-be-lol-game-data/global/default/assets/characters/gwen/skins/skin11/images/gwen_splash_centered_11.jpg`（另有 `_uncentered_11.jpg`、`_tile_11.jpg`） | 咖啡甜心 格温 三种裁切 | JPEG **1280×720**（centered 实测 111,584 B；tile 380×380，42,723 B） | 否 | 直链 GET | 是 | 同上 | 可用 |
| 皮肤 loadscreen | `https://raw.communitydragon.org/latest/plugins/rcp-be-lol-game-data/global/default/assets/characters/gwen/skins/skin11/gwenloadscreen_11.jpg` | 加载页竖图 | JPEG **308×560**（实测 57,596 B） | 否 | 直链 GET | 是 | 同上 | 可用 |
| 炫彩预览 | 同目录 `chromapreview.chromaassetmigration.png`（JSON 列表可见） | 炫彩预览图 | PNG（尺寸未测） | 未测 | 直链 GET | 是 | 同上 | 可用（需逐项确认内容） |
| HUD 技能图标 | `https://raw.communitydragon.org/json/latest/plugins/rcp-be-lol-game-data/global/default/assets/characters/gwen/hud/icons2d/`；示例 `.../gwen_q.png` | Q/W/E/R/被动图标 | PNG **64×64，无 alpha**（实测 Q） | 否 | 直链 GET | 是 | 同上 | 可用（无 alpha） |
| 段位大徽章 | `https://raw.communitydragon.org/json/latest/plugins/rcp-fe-lol-static-assets/global/default/images/ranked-emblem/`；示例 `.../emblem-diamond.png` | 10 个段位大徽章（iron→challenger） | PNG **1280×720，有 alpha**（实测 diamond 82,008 B） | **是** | 直链 GET | 是 | 同上 | 可用 |
| 段位迷你徽章 | `https://raw.communitydragon.org/latest/plugins/rcp-fe-lol-static-assets/global/default/images/ranked-mini-crests/gold.png`；同目录有 `gold.svg` 等 | 段位小徽章（含 TFT） | PNG **80×80，有 alpha**（实测 gold 859 B）；SVG 22 个 | **是** | 直链 GET | 是 | 同上 | 可用 |
| 段位状态条 | `https://raw.communitydragon.org/latest/plugins/rcp-fe-lol-static-assets/global/default/images/rank_status_icons.png` | 段位状态/小图标条 | PNG **36×108，有 alpha**（实测） | **是** | 直链 GET | 是 | 同上 | 可用 |
| 匹配页功能图标 | `https://raw.communitydragon.org/latest/plugins/rcp-fe-lol-match-history/global/default/icon_gold.png`；`.../icon_minions.png` | 金币、补刀等 | PNG（1–2 KB，尺寸未测） | 未测 | 直链 GET | 是 | 同上 | 可用 |
| 任务/活动图标 | `https://raw.communitydragon.org/json/latest/plugins/rcp-be-lol-game-data/global/default/assets/missions/` | 任务、系列、活动图标（含 `2025_ranked-nav-icon.svg`） | PNG/SVG 混合 | 未逐项测 | 直链 GET | 是 | 同上 | 可用（需筛选） |
| 默认英雄头像 | `https://cdn.communitydragon.org/latest/champion/150/portrait` | Gwen 默认方形头像 | JPEG（实测 200） | 否 | 直链 GET | 是 | 同上 | 可用 |
| 皮肤级 portrait/loadscreen/splash | `https://cdn.communitydragon.org/latest/champion/150/portrait/11` 等 | 期望按皮肤取图 | — | — | — | — | — | **404，不可用**（改用 raw 路径或 Data Dragon） |
| 游戏内皮肤图片目录 | `https://raw.communitydragon.org/json/latest/game/assets/characters/gwen/skins/skin11/images/` | 期望游戏内 cutout | — | — | — | — | — | **404，不可用**（路径不存在） |

**要点：**

- Community Dragon 的 `latest` 会随补丁变化；官方文档也提示文件会被 Riot 重组。要做可重复构建，必须**固定补丁/日期快照**并记录校验和。
- 段位徽章是本次找到的**最适合“段位/状态图标”的官方素材**：大徽章 1280×720 带 alpha，迷你徽章 80×80 带 alpha 且有 SVG。
- Community Dragon 的 `raw.communitydragon.org` 是否带 CORS 未实测；若在 Tauri WebView 里直接 `<img>` 加载通常可行，但 `fetch()` 可能受 CORS 限制。建议下载到本地缓存后走 `convertFileSrc`。
- `cdn.communitydragon.org` 只有默认 champion portrait 可用；**不要假设它能按皮肤取图**。

### 3.3 初音未来：官方 / 百科 / 官方门户

| 来源 | URL | 内容 | 格式/尺寸 | 透明底 | 获取方式 | 可自动化 | 授权状态 | 结论 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| piapro 角色页 | `https://piapro.net/intl/en_character.html` | 六个 Piapro 角色介绍与官方角色图 | HTML；图 `https://piapro.net/images/ch_img_miku.png` 实测 **519×791 PNG，有 alpha** | 是 | 直接访问/直链图片 | 部分（图片可直链，但仅网页尺寸） | 官方页声明“官方原画适用 CC BY-NC 3.0”；具体单图是否属于“official illustration”建议人工确认 | 部分可用（分辨率不足） |
| piapro For Creators（CC 说明） | `https://piapro.net/intl/en_for_creators.html` | Crypton 对官方原画的 CC BY-NC 3.0 授权说明 | HTML | — | 直接访问 | — | 官方原画：CC BY-NC 3.0（非商业、署名）；音乐/视频/3DCG 不在 CC 范围，除非另有说明 | 已读（重要） |
| PCL 正文/摘要 | `https://piapro.jp/license/pcl`；`https://piapro.jp/license/pcl/summary` | 二次创作许可 | HTML | — | 直接访问 | — | 可创作/公开/分发二次创作；**禁止宣传/广告用途**、禁止冒名、禁止贬损；需按指定文案署名；收费同人活动需 Piapro Link 申请 | 已读（重要） |
| piapro 作品库 | `https://piapro.jp/content_list/?view=image&keyword=%E5%88%9D%E9%9F%B3%E3%83%9F%E3%82%AF`；示例作品 `https://piapro.jp/t/aojm` | 创作者上传的插画/3D 等 | 页面/缩略图；原图尺寸不一 | 视作品 | 公开浏览；原图下载/登录门槛未完全核实 | 否（无公开批量 API；需逐作品） | **逐作品许可**，默认作者保留权利；不能按 PCL/CC 一概而论 | 部分可用（需逐项确认） |
| Magical Mirai 官方门户 | `https://magicalmirai.com/` | 演唱会/活动门户 | HTML | — | 直接访问 | — | 官方版权；未见素材下载区 | 部分可用（仅参考，无立绘包） |
| Crypton 官网 | `https://www.crypton.co.jp/` | 公司/角色信息 | HTML | — | 直接访问 | — | 官方版权 | 仅参考 |
| mikuhatsune.com | `https://mikuhatsune.com/` | **粉丝站**（“Welcome to my world”），不是官方 | HTML | — | 直接访问 | — | 粉丝站，无素材许可 | 不可用作官方来源 |
| 萌娘百科 | `https://zh.moegirl.org.cn/初音未来` | 百科资料 | HTML | — | 直接访问（实测 200） | 否 | 文本通常 CC BY-NC-SA；图片多为非自由/合理使用；不能作为素材再分发源 | 仅参考，不作素材源 |

**要点：**

- **官方 CC BY-NC 3.0 是最干净的 Miku 授权路径**，但官方网页只给到 519×791；没有找到“官方高分辨率透明立绘”下载入口。
- PCL 明确禁止“宣传/广告用途”，与用户“不用于宣传”一致；但 PCL 不能覆盖第三方同人图，Safebooru 上的图仍归作者。
- piapro 作品库可公开浏览，但是逐作品许可，且没有公开批量 API；不适合作为可重复构建的素材源。

### 3.4 初音未来：图片站 / 同人站 / 壁纸站

| 来源 | URL | 内容 | 格式/尺寸 | 透明底 | 获取方式 | 可自动化 | 授权状态 | 结论 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Wikimedia Commons 分类 | `https://commons.wikimedia.org/wiki/Category:Hatsune_Miku`；API `https://commons.wikimedia.org/w/api.php?action=query&generator=categorymembers&gcmtitle=Category:Hatsune_Miku&gcmtype=file&prop=imageinfo&iiprop=url%7Csize%7Cextmetadata&format=json` | 活动照片、Cosplay、MMD 渲染、雪初音等 | 多为 JPG/PNG，常见 1920×1080 到 4000×3000 | 否（照片/渲染） | MediaWiki API/直链 | 是 | 逐文件 CC BY-SA 4.0 / CC BY 4.0 / CC BY-SA 3.0 等；需署名、同条件分享 | 可用（壁纸/背景，非透明立绘） |
| Wikimedia 示例：MMD 渲染 | `https://commons.wikimedia.org/wiki/File:20170806_01_MMD_Victorian_Feels_1920x1080.png` | MMD 初音渲染壁纸 | PNG **1920×1080**（API 元数据） | 未测（预计否） | 直链 | 是 | **CC BY-SA 4.0**（API 元数据） | 可用（需署名） |
| Safebooru API | `https://safebooru.org/index.php?page=dapi&s=post&q=index&tags=hatsune_miku&limit=1` | 同人图索引（Miku 114,736 帖；highres 68,409 帖） | XML；`file_url` 直链 | 视标签 | 公开 XML API，无需 Key | 是（有速率限制） | 同人图版权归作者；站点不授予许可；仅个人非商业使用 | 可用（个人使用） |
| Safebooru 透明标签 | `...&tags=hatsune_miku+transparent_background` | 透明底 Miku | 549 帖（抓取时点） | 是 | 公开 XML API | 是 | 同上 | 可用（个人使用） |
| Safebooru 透明全身 | `...&tags=hatsune_miku+transparent_background+full_body` | 透明底全身立绘 | 366 帖；实测样本 **2195×2852 PNG RGBA**、**2173×2897 PNG RGBA** | **是** | 公开 XML API | 是 | 同上 | 可用（个人使用；作者权利） |
| Safebooru Gwen | `...&tags=gwen_(league_of_legends)` | Gwen 同人图 | 718 帖；透明 3 帖 | 视标签 | 公开 XML API | 是 | 同上 | 可用（个人使用） |
| Safebooru 咖啡甜心格温 | `...&tags=cafe_cuties_gwen` | 咖啡甜心 格温 同人图 | 61 帖；透明 1 帖；实测 **2048×2048 PNG RGBA** | **是** | 公开 XML API | 是 | 同上（作者 ruan_chen_yue） | 可用（个人使用；仅 1 张透明） |
| Wallhaven API | `https://wallhaven.cc/api/v1/search?q=hatsune%20miku&purity=100&categories=010`；文档 `https://wallhaven.cc/help/api` | 壁纸搜索 | JSON | 壁纸通常否 | 公开 API（SFW 一般无需 Key；NSFW 需 Key，据文档/检索） | 是（若可达） | 用户上传，站点条款；逐图授权不明 | **本机不可达**（curl 超时 ×2；WebFetch 失败） |
| AlphaCoders | `https://wall.alphacoders.com/search.php?search=hatsune+miku` | 动漫壁纸 | HTML/图片 | 通常否 | 网页抓取；无公开 API | 否（且被拒） | 壁纸版权归原作者/站点；无授权说明 | **403 Forbidden（本机）** |
| Pixiv | `https://www.pixiv.net/` | 插画社区 | 页面/图片 | 视作品 | 需登录；无公开 API | 否 | 逐作品版权；多数作品需登录浏览/下载 | **本机不可达**（curl/WebFetch 均失败） |
| Danbooru | `https://danbooru.donmai.us/posts.json?tags=hatsune_miku+solo&limit=2` | 同人图索引 | JSON | 视标签 | 公开 API（文档层面） | 是（若可达） | 同人图版权归作者；站点条款 | **本机不可达**（curl/WebFetch 均失败） |
| Anime-Pictures | `https://anime-pictures.net/` | 动漫图片站 | 页面/图片 | 视作品 | 网页抓取；无公开 API | 否 | 版权归作者；站点条款 | **本机不可达**（curl/WebFetch 均失败） |

**要点：**

- **“透明底、长边 ≥1000 的完整立绘”是能拿到的，但来源是同人 API，不是官方。** 实测 Safebooru 样本为 RGBA、2195×2852；这满足技术规格，但授权只能按“作者保留权利 + 个人使用”处理。
- Safebooru API 直接给出 `file_url`，可自动化；但请控制速率、不要批量抓取，且图片随时可能被作者删除。
- Wallhaven / Pixiv / Danbooru / Anime-Pictures 在本机网络下都不可达；如果换网络/VPN，结论可能变化，但本次只能如实记录“本机不可达”。
- AlphaCoders 是明确的 403（Cloudflare），不是超时；目前不能作为来源。

### 3.5 GitHub 上的 Miku 主题 / 图标资源

| 来源 | URL | 内容 | 格式/尺寸 | 透明底 | 获取方式 | 可自动化 | 授权状态 | 结论 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Threshold-Miku（Steam 皮肤） | `https://github.com/Jack-Myth/Threshold-Miku` | Steam 新库主题；`graphics/` 有 102 个条目（TGA/PNG、目录） | TGA/PNG 等 | 未逐项测 | git clone / Release | 部分 | **仓库无 LICENSE**；素材版权未明，不建议复用 | 部分可用（仅参考布局/气质） |
| Hatsune Miku VS Code 主题 | `https://github.com/vauxe/hatsune-miku-theme` | VS Code 配色主题 | JSON/代码；**仅颜色，无立绘/图标** | — | git clone | 是 | **MIT** | 不可用作素材（只有配色） |
| Hatsune Miku Android 图标包 | `https://github.com/HatsyRei/hatsune-miku-icon-pack` | 28 个 Android 应用图标 + appfilter；`art/miku-hyoromo/` 34 个 PNG | PNG **72×72，有 alpha**（实测 phone.png） | 是 | git clone / Release | 是 | 仓库 **MIT**；README 明确原画作者 **Niboshi (にぼし)**，原主题作者 hyoromo；原画再许可未明确 | 部分可用（仅 28 个、72×72） |
| Miku GRUB 主题（示例） | `https://github.com/Thang1191/Miku-Dating-Sim-GRUB-Theme`；`https://github.com/yorunoken/hatsune-miku-grub` | GRUB 启动器主题 | 图片/配置 | 未测 | git clone | 部分 | 逐仓库未核实 | 仅参考（与桌面 UI 无关） |
| Miku Rainmeter 皮肤 | GitHub 搜索 `miku rainmeter` 返回 **0** 个仓库 | — | — | — | — | — | — | **未找到 GitHub 来源**；DeviantArt 未验证 |
| 其它 Miku 主题仓库 | GitHub 搜索 `hatsune miku theme` 共 **61** 个仓库（含 GRUB、Discord、dotfiles 等） | 多为配色/壁纸/启动器主题 | 不一 | 不一 | git clone | 部分 | 逐仓库核实 | 仅参考 |

**要点：**

- **没有可直接用于 9 个导航项 + 段位/状态/功能图标的 Miku 成套 UI 图标集。**
- 最接近的是 Android 图标包（28 个、72×72），但数量、尺寸、桌面语义都不匹配。
- Steam 皮肤有较多 TGA 资源，但仓库无 LICENSE，不能作为可复用素材；VS Code 主题只有颜色。
- Rainmeter 皮肤在 GitHub 上没搜到；DeviantArt 等站点本次未验证。

### 3.6 成套图标集（Iconify 及其聚合）

Iconify 提供统一 API：`https://api.iconify.design/<prefix>/<name>.svg`，可带 `?color=%23RRGGBB` 换色（单色图标）。以下数量/许可来自 `https://api.iconify.design/collections` 实测。

| 来源 | URL | 内容 | 格式/尺寸 | 透明底 | 获取方式 | 可自动化 | 授权状态 | 结论 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Iconify 集合索引 | `https://api.iconify.design/collections` | 289 个图标集及许可元数据 | JSON | — | 公开 API | 是 | 各集许可不同（见下） | 可用 |
| withicons-anime | `https://api.iconify.design/collection?prefix=withicons-anime`；示例 `https://api.iconify.design/withicons-anime/home.svg` | 1,000 个“Anime”风格 UI 多色图标；覆盖 home/search/settings/trophy/gamepad/user-round/wrench/puzzle-piece/sliders/check-circle/x-circle 等 | SVG（24 viewBox，带 padding） | 是（矢量） | Iconify API | 是 | **MIT**（作者 Evergrow） | 部分可用（多色硬编码，换色受限） |
| game-icons | `https://api.iconify.design/collection?prefix=game-icons`；示例 `https://api.iconify.design/game-icons/crossed-swords.svg?color=%2339C5BB` | 4,133 个游戏/奇幻图标（剑、盾、奖杯、卷轴等） | SVG（512 viewBox） | 是 | Iconify API | 是 | **CC BY 3.0**，需署名 | 可用（需署名） |
| Fluent System Icons | `https://api.iconify.design/collection?prefix=fluent` | 20,015 个微软 Fluent 系统图标 | SVG | 是 | Iconify API / npm | 是 | **MIT** | 可用（推荐；项目已在用） |
| Fluent Emoji（flat） | `https://api.iconify.design/collection?prefix=fluent-emoji-flat` | 3,145 个 Fluent Emoji 扁平版 | SVG（多色） | 是 | Iconify API | 是 | **MIT** | 可用（状态/表情，不适合导航） |
| Phosphor | `https://api.iconify.design/collection?prefix=ph`；示例 `https://api.iconify.design/ph/house.svg?color=%2339C5BB` | 9,072 个图标（多字重） | SVG | 是 | Iconify API / npm | 是 | **MIT** | 可用（推荐） |
| Remix Icon | `https://api.iconify.design/collection?prefix=ri`；示例 `https://api.iconify.design/ri/home-line.svg?color=%23B25E7A` | 3,188 个图标 | SVG | 是 | Iconify API / npm | 是 | **Apache 2.0** | 可用 |
| Material Design Icons | `https://api.iconify.design/collection?prefix=mdi` | 7,447 个图标 | SVG | 是 | Iconify API / npm | 是 | **Apache 2.0** | 可用 |
| 角色关键词搜索 | `https://api.iconify.design/search?query=miku`；`...?query=hatsune`；`...?query=anime` | Miku/Hatsune：**0**；Anime：32 条（多为 Android 应用图标/分类图标，不是角色素材） | JSON | — | 公开 API | 是 | — | Miku/Gwen 专属：**不可用** |

**9 个导航项的实测覆盖（Phosphor，全部 200）：**

| 导航项 | Phosphor 图标 | withicons-anime 对应 |
| --- | --- | --- |
| 首页 | `ph:house` | `withicons-anime:home` |
| 个人信息 | `ph:user` | `withicons-anime:user-round` |
| 搜索信息 | `ph:magnifying-glass` | `withicons-anime:search` |
| 对局信息 | `ph:game-controller` | `withicons-anime:gamepad` |
| 游戏功能 | `ph:sliders` | `withicons-anime:sliders` |
| OP.GG | `ph:trophy` | `withicons-anime:trophy` |
| 云顶之弈 | `ph:puzzle-piece` | `withicons-anime:puzzle-piece` |
| 辅助工具 | `ph:wrench` | `withicons-anime:wrench` |
| 设置 | `ph:gear` | `withicons-anime:settings` |
| 成功/失败状态 | `ph:check-circle` / `ph:x-circle`（同族） | `withicons-anime:check-circle` / `x-circle` |

**要点：**

- **推荐功能图标用 Phosphor 或 Fluent**：单色、可 `?color=` 换色、MIT、覆盖完整；Fluent 已是项目现有依赖风格，迁移成本最低。
- **withicons-anime 可作为“二次元感”备选**：MIT、覆盖 9 项，但 SVG 内是硬编码多色（实测 `#2b2148`、`#ff5d78`、`#4b2c8f` 等），只能挑选/二次编辑，不能整组主题换色。
- **game-icons 适合游戏语义**（剑、盾、奖杯、卷轴），CC BY 3.0 需在 About/licenses 里署名。
- Fluent Emoji 适合状态/情绪，不适合 9 个导航项；且多色不可换色。

### 3.7 空态/错误态插画库

| 来源 | URL | 内容 | 格式/尺寸 | 透明底 | 获取方式 | 可自动化 | 授权状态 | 结论 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| unDraw | `https://undraw.co/illustrations`；许可 `https://undraw.co/license` | 扁平风 SVG 插画，可改主色 | SVG/PNG，矢量可缩放 | 是（SVG） | 网页选择/导出；未见公开 API | 否（手动） | 免费商用、免署名；**禁止**打包转售、训练 AI、复刻服务；官方摘要对“把库本身放进 App”有保留 | 可用（少量、重着色） |
| Storyset | `https://storyset.com/`；条款 `https://storyset.com/terms`；FAQ `https://storyset.com/faqs` | 多风格插画，可改色/隐藏背景 | SVG/PNG | 是 | 网页导出；未见公开 API | 否 | 免费使用**必须署名 Storyset**；Premium（Flaticon）可免署名；禁止转售/再分发 | 部分可用（需署名） |
| Open Peeps | `https://www.openpeeps.com/` | 手绘人物插画库，可混搭 | SVG（Figma/Blush/Gumroad） | 是 | 下载包/Figma | 否 | **CC0**，可商用/修改 | 可用（手绘风，不是二次元） |
| ManyPixels | `https://www.manypixels.co/gallery` | 20,000+ 免费插画 | SVG/PNG | 是 | 网页导出；未见公开 API | 否 | 检索摘要称“免费商用、免署名、禁止打包”，但官网 `terms-of-service` 是设计服务条款，**未直接核实插画许可页** | 部分可用（许可待核实） |
| いらすとや（Irasutoya） | `https://www.irasutoya.com/`；条款 `https://www.irasutoya.com/p/terms.html` | 日系可爱插画（人物/物品/场景） | PNG，实测样本 **464×277 RGBA** | 是 | 网页右键/直链；未见公开 API | 否 | 免费商用/非商用，但禁止“以素材为主体再分发/销售”；商用设计使用 21 点以上需付费；高分辨率需付费；版权不放弃 | 部分可用（低分辨率/风格非二次元） |
| Pixiv / Danbooru / Anime-Pictures | 见 3.4 | 二次元插画 | — | 视作品 | 需登录/API/抓取 | 否 | 逐作品版权 | 本机不可达 / 不适合批量 |

**要点：**

- **没有“二次元角色主题空态插画库”**。unDraw/Storyset/ManyPixels 是欧美扁平/商务风；Open Peeps 是手绘线稿；いらすとや是日系可爱但分辨率低、且不是角色 IP。
- 如果空态要贴合 Miku/Gwen，最稳的是**自制内联 SVG**（声波、咖啡杯、樱桃、缎带等抽象元素），而不是硬套外部人物插画。
- unDraw 的许可最适合“少量、重着色、免署名”的空态；Storyset 需要署名；ManyPixels 需先确认许可。

### 3.8 图片生成路线（ImageGen）

| 项 | 事实 | 结论 |
| --- | --- | --- |
| 工具状态 | 上一轮调用返回 **403（定价问题）**；本轮按要求**未调用**，未验证是否恢复 | 当前不可依赖 |
| 若恢复后的用途 | 生成**原创**二次元风格背景/空态插画；不输入“初音未来/格温”等受版权角色名，不要求复刻具体角色 | 可降低角色近似风险，但仍需人工审查 |
| 风险 | 生成结果可能与现有角色相似；模型条款/商用限制需另核；Tauri 打包体积/离线可用性 | 只作为“原创素材”备选，不作为官方素材替代 |

---

## 4. 两套主题的缺口映射

> 说明：下表只映射“素材位 → 具体来源”；实现方式（裁切、遮罩、缓存格式）留给工程阶段。

### 4.1 miku（初音未来，默认）

| 素材位 | 首选来源（具体 URL/路径） | 规格 / 透明底 | 授权/使用 | 结论 |
| --- | --- | --- | --- | --- |
| 首页 hero 立绘 | **同人透明全身**：Safebooru `tags=hatsune_miku+transparent_background+full_body`（示例实测 2195×2852 PNG RGBA）；**官方小图**：`https://piapro.net/images/ch_img_miku.png`（519×791，alpha） | 同人：长边 ≥2000，透明；官方：519×791，透明 | 同人：作者保留权利，仅个人使用；官方：CC BY-NC 3.0（需确认单图范围、署名） | **可用（个人）/ 官方部分可用**；无官方高分辨率透明立绘 |
| 弹窗头图 | Safebooru `tags=hatsune_miku+highres`（68,409 帖，JPG/PNG）；或 Wikimedia MMD 渲染 `File:20170806_01_MMD_Victorian_Feels_1920x1080.png`（1920×1080，CC BY-SA 4.0） | 横图，通常无 alpha | 同人：个人使用；Wikimedia：CC BY-SA 4.0 署名 | 可用（背景/头图，非透明） |
| 导航图标（9 项） | Phosphor（MIT）或 Fluent（MIT）按主题色换色；二次元备选 withicons-anime（MIT，9/9 覆盖） | SVG，24/256 viewBox | MIT | **可用**；无 Miku 专属成套图标 |
| 段位/状态图标 | Community Dragon `ranked-emblem/emblem-*.png`（1280×720 alpha）、`ranked-mini-crests/*.png / *.svg`（80×80 alpha）、`rank_status_icons.png`（36×108 alpha）；或 Phosphor 状态图标 | 透明 PNG/SVG | Riot 版权（粉丝项目政策）；Phosphor MIT | **可用**；但都是 LoL/通用语义，不是 Miku 专属 |
| 空态/错误态插画 | unDraw（免署名、可改色）或いらすとや（日系可爱、464×277、有条款限制）；自制 SVG（声波/01/双马尾抽象） | SVG/PNG，透明 | unDraw：免费商用免署名；いらすとや：免费商用但有限制；自制：自有 | **无 Miku 专属来源**；建议自制或中性插画重着色 |
| 装饰纹理（可选） | 自制 CSS/SVG（声波、均衡器条、01 胶囊、缎带曲线） | 矢量 | 自有 | 可用（无需外部素材） |

**Miku 缺口结论：**

- 官方：**授权干净但分辨率不够**（519×791），不适合 hero。
- 同人：**规格够（透明、2195×2852）但授权只能个人使用**，不能作为公开仓库素材。
- 图标/空态：**没有角色专属成套来源**；必须用通用图标 + 自制装饰来“做出主题感”。

### 4.2 gwen（咖啡甜心 格温，第二主题）

| 素材位 | 首选来源（具体 URL/路径） | 规格 / 透明底 | 授权/使用 | 结论 |
| --- | --- | --- | --- | --- |
| 首页 hero 立绘 | **官方 splash**：`https://ddragon.leagueoflegends.com/cdn/img/champion/splash/Gwen_11.jpg`（1215×717 JPG）或 Community Dragon `gwen_splash_centered_11.jpg`（1280×720 JPG）；**透明同人**：Safebooru `tags=cafe_cuties_gwen+transparent_background`（实测 2048×2048 PNG RGBA，仅 1 张） | 官方：横图无 alpha；同人：2048×2048 透明 | 官方：Riot 版权/粉丝项目政策；同人：作者 ruan_chen_yue 保留权利，个人使用 | **可用**；官方无透明 cutout，透明图仅同人 1 张 |
| 弹窗头图 | Data Dragon loading `Gwen_11.jpg`（308×560）或 tile `Gwen_11.jpg`（380×380）；Community Dragon loadscreen（308×560） | JPG，无 alpha | Riot 版权 | 可用（竖图/方图） |
| 导航图标（9 项） | Phosphor/Fluent（MIT）按奶油/咖啡/玫瑰色换色；或 withicons-anime（MIT） | SVG | MIT | **可用**；无 Gwen 专属成套图标 |
| 段位/状态图标 | Community Dragon `ranked-emblem/emblem-*.png`（1280×720 alpha）、`ranked-mini-crests/*.png / *.svg`（80×80 alpha）、`rank_status_icons.png`（36×108 alpha） | 透明 PNG/SVG | Riot 版权（粉丝项目政策） | **可用（最合适）**；官方 LoL 语义与格温主题一致 |
| 技能图标 | Data Dragon `GwenQ/W/E/R.png`（64×64，无 alpha）+ `Gwen_Passive.png`（64×64，无 alpha）；Community Dragon `hud/icons2d/gwen_*.png`（64×64，无 alpha） | PNG，无 alpha | Riot 版权 | 可用（方形徽章/底色容器） |
| 头像 | Data Dragon `Gwen.png`（128×128，无 alpha）；Community Dragon `cdn.communitydragon.org/latest/champion/150/portrait`（JPG） | 方图，无 alpha | Riot 版权 | 可用（圆角遮罩） |
| 空态/错误态插画 | unDraw/Storyset 重着色为奶油/玫瑰；或自制咖啡杯/樱桃/糖点 SVG；いらすとや可作日系补充 | SVG/PNG，透明 | 见 3.7 | **无 LoL/Gwen 专属空态来源**；建议自制 |
| 炫彩（可选） | Community Dragon `chromapreview.chromaassetmigration.png`；Data Dragon 皮肤 num 12–19 的 splash/loading/tile 也可按同规则取（未逐一验证） | PNG/JPG | Riot 版权 | 部分可用（需逐项确认） |

**Gwen 缺口结论：**

- 官方图**质量足够、路径稳定、可自动化**，但**全部无 alpha**；hero 需要裁切/渐变遮罩。
- 透明 cutout 只有 Safebooru 的 1 张咖啡甜心同人图（2048×2048），个人使用可以，公开仓库不建议。
- 段位/技能/头像/功能图标都能从 Data Dragon + Community Dragon 拿到，是两套主题里“素材最完整”的。

### 4.3 star（星之守护者灵感，可选）

| 素材位 | 首选来源 | 规格 / 透明底 | 授权/使用 | 结论 |
| --- | --- | --- | --- | --- |
| hero / 头图 | Data Dragon `Ahri_14.jpg`、`Jinx_4.jpg`、`Lux_6.jpg`（均实测 200）；Community Dragon 同英雄对应皮肤目录 | JPEG 1215×717，无 alpha | Riot 版权 | 可用 |
| 段位/状态 | 同 gwen：Community Dragon ranked-emblem / mini-crests / rank_status | 透明 PNG/SVG | Riot 版权 | 可用 |
| 导航/空态 | 同通用方案：Phosphor/Fluent + 自制星点/缎带 SVG | SVG | MIT/自有 | 可用 |

**注意：** **没有“星之守护者 格温”这个皮肤**（Gwen 皮肤列表：默认、Space Groove、Cafe Cuties、Soul Fighter、Battle Queen、Rain Shepherd、Faerie Court）。star 主题是“星之守护者系列灵感”，应使用 Ahri/Jinx/Lux 等已有星守皮肤，或完全抽象化星点/缎带，不要命名为“星守格温”。

---

## 5. 推荐组合与素材包机制

### 5.1 若要做“深度主题”，推荐的素材分层

1. **功能图标层（可入库）**
   - Phosphor（MIT）或 Fluent System Icons（MIT，项目已在用）；9 个导航项全部实测可用，单色可换色。
   - 若坚持“二次元感”，用 withicons-anime（MIT）做导航，但接受其**多色硬编码**；不要和 Fluent 单色图标混在同一组导航里。
   - game-icons（CC BY 3.0）只用于游戏语义的少量装饰，需在 About/licenses 署名。

2. **段位/状态层（运行时缓存，不入库）**
   - Community Dragon `ranked-emblem`（1280×720 alpha）+ `ranked-mini-crests`（80×80 alpha，SVG）+ `rank_status_icons.png`（36×108 alpha）。
   - 这是官方 LoL 语义，适合 gwen/star；miku 也可以沿用（工具本身是 LoL 伴侣），但视觉上要用主题色容器统一。

3. **角色主视觉层（不入库）**
   - gwen：Data Dragon splash/loading/tile + Community Dragon 三种 splash；用裁切 + 渐变遮罩做 hero/头图。
   - star：Data Dragon 星守 splash（Ahri/Jinx/Lux）。
   - miku：官方 piapro 519×791（CC BY-NC，小图/装饰）或 Safebooru 透明全身（个人使用）；不要提交到公开仓库。
   - 若需要“透明 cutout”，优先用官方 splash 的**抠图/遮罩**（自有加工），而不是直接分发同人 PNG。

4. **空态/错误态层（可入库，需看许可）**
   - unDraw：少量、重着色、免署名；不要把整个库打包。
   - いらすとや：日系可爱，但 464×277 左右、条款限制多；只适合小尺寸空态。
   - Storyset：需要署名；ManyPixels：许可待核实。
   - 深度主题更建议**自制 SVG**：Miku 用声波/01/双马尾曲线；Gwen 用咖啡杯/樱桃/格纹/糖点；star 用星点/缎带。

5. **装饰/纹理层（自有）**
   - CSS 渐变、SVG 曲线、格纹、声波条；无版权风险，且体积小。

### 5.2 是否建议“构建期自动下载 / 本地缓存”？

**建议：做“本地缓存 + 显式下载”，不建议把第三方版权素材提交进公开仓库，也不建议默认在 CI 构建期打包。**

理由：

- 仓库是 GitHub + Gitee 公开分发；把 Riot/Crypton/同人图 commit 进去，等于再分发。Riot 粉丝政策、Crypton CC BY-NC、同人作者权利都不是“开源许可”，以后要回溯很困难。
- Data Dragon / Community Dragon 的 URL 可自动化，但 `latest` 会漂移；构建期下载会让产物不可重复。
- 用户前提是个人使用、非商业；本地缓存可以满足，而公开仓库保持干净。

推荐落地形态（后续工程阶段，不在本阶段实现）：

1. **运行时本地缓存**
   - 首次使用某个皮肤时，弹出“下载主题素材包（约 X MB）”确认；下载到 `%APPDATA%/Seraphine/theme-assets/<skin>/`（或 Tauri app data 目录），不写入安装目录/仓库。
   - 维护 `manifest.json`：`url`、`sha256`、`bytes`、`license`、`attribution`、`retrieved_at`、`source`。
   - 下载后校验 SHA256；离线时用缓存；缓存缺失时回退到抽象占位（现有 SVG）。
   - 不引入隐藏环境变量；用显式 UI 开关/按钮（符合“发行版开箱即用、拒绝隐藏开关”的偏好）。

2. **用户自备素材目录（最稳）**
   - 允许用户把合法获得的立绘/壁纸放入 `theme-assets/<skin>/hero.png` 等约定路径；应用只读取本地文件，不负责分发。
   - 对个人使用最友好，也避免自动抓取同人站。

3. **构建期脚本（仅开发/个人打包）**
   - 可提供显式命令（例如 `npm run fetch-theme-assets -- --skin gwen`），输出到 `target/theme-cache/` 或用户目录；**不默认执行、不提交产物**。
   - Data Dragon 固定版本（如 `16.24.1`）+ Community Dragon 固定补丁/日期快照；每次下载写 manifest。
   - 公开 Release 的安装包只带 MIT/Apache/CC0 素材与自制 SVG；Riot/Crypton/同人图走运行时下载或用户自备。

4. **可直接入库的素材**
   - Phosphor / Fluent / Remix / game-icons 的 SVG（保留 LICENSE/attribution）。
   - unDraw（少量、重着色）与自制 SVG；Storyset 若用则加署名。
   - 不建议入库：Data Dragon/Community Dragon 图片、piapro 官方原画、Safebooru 同人图、Steam 皮肤 TGA。

### 5.3 推荐组合（一句话）

**gwen/star 用 Data Dragon + Community Dragon 官方原画/段位徽章（固定版本、运行时缓存、不入库）；miku 用 Safebooru 透明立绘（仅个人、不入库）+ piapro CC BY-NC 小图；功能图标统一 Phosphor/Fluent（MIT、可换色），主题化备选 withicons-anime（MIT、调色板固定）；空态用 unDraw/いらすとや重着色或自制 SVG。**

---

## 6. 风险与未核实项

### 6.1 风险

| 风险 | 说明 | 缓解 |
| --- | --- | --- |
| 授权回溯 | 仓库公开；Riot/Crypton/同人图都不是开源许可；以后公开发布需要逐项回溯 | 第三方图不入库；manifest 记录 license/attribution；About/licenses 页 |
| 角色形象近似 | AI 生成或同人图可能被认成官方；公开使用有混淆/侵权风险 | 不输入角色名；人工审查；公开版只用抽象装饰或官方授权素材 |
| 分辨率不足 | 官方 Miku 图 519×791；いらすとや 464×277；Android 图标 72×72 | hero 用同人/官方 splash 裁切；小图只做装饰 |
| 透明底缺失 | 官方 LoL splash/loading/tile/技能/头像全部无 alpha | 渐变遮罩/圆角容器；或使用同人透明图（个人） |
| URL 漂移 | Data Dragon 版本更新；Community Dragon `latest` 重组；Safebooru 作者删图 | 固定版本/快照；SHA256；本地缓存；失败回退 |
| 站点不可达 | Wallhaven/Pixiv/Danbooru/Anime-Pictures 本机超时；AlphaCoders 403 | 不作为主来源；用 Safebooru/Wikimedia 替代 |
| 图标风格冲突 | withicons-anime 多色硬编码；与 Fluent/Phosphor 单色混用会杂乱 | 导航统一用一套；withicons-anime 只做主题化备选 |
| 空态风格冲突 | 欧美扁平/手绘/日系可爱都不是 Miku/Gwen | 自制 SVG；外部库只做中性空态 |
| 许可未核实 | ManyPixels 插画许可、piapro 作品逐项许可、Steam 皮肤无 LICENSE | 不作为主来源；使用前逐项确认 |
| 性能/体积 | splash 223 KB/张；透明立绘 3.4 MB；多皮肤缓存膨胀 | 本地缓存；按需下载；可转 WebP（个人使用） |
| 运行时 CORS | Data Dragon 实测 `Access-Control-Allow-Origin: *`；Community Dragon/Safebooru 未实测 | 下载到本地后 `convertFileSrc`；不要依赖远程热链 |
| ImageGen 不可用 | 上一轮 403（定价） | 不作为当前方案；恢复后只生成原创 |
| 星守命名 | 没有“星守格温”皮肤 | 用 Ahri/Jinx/Lux 或抽象星点；不要命名错误 |

### 6.2 未核实项（仅检索/未能直连）

1. Wallhaven API 的 Key 规则与 SFW 搜索限制（文档存在，但本机不可达）。
2. Pixiv 的登录门槛与是否存在非公开 API（本机不可达）。
3. Danbooru 公开 API 的实际可用性（本机不可达）。
4. Anime-Pictures 的获取门槛（本机不可达）。
5. ManyPixels 插画许可（官网只看到设计服务 ToS；许可文字来自搜索摘要）。
6. piapro 作品页原图下载是否必须登录（页面同时出现“ダウンロード”和“ログイン”，未登录未完成下载）。
7. GitHub 上 Miku Rainmeter 皮肤（搜索 0 结果；DeviantArt 未验证）。
8. Threshold-Miku 的素材质量与版权（只看了文件列表，未逐张打开）。
9. `ch_img_miku.png` 是否属于官方“original illustrations”范围（官方 CC 说明是页面级，单图未逐项确认）。
10. 星之守护者全系列清单（只验证了 Ahri/Jinx/Lux 三个示例）。

### 6.3 明确“拿不到/不可达”的清单（不模糊）

- Wallhaven：**本机不可达**（curl 超时 ×2，WebFetch 失败）。
- Pixiv：**本机不可达**（curl 超时，AJAX 超时，WebFetch 失败）。
- Danbooru：**本机不可达**（curl 超时，WebFetch 失败）。
- Anime-Pictures：**本机不可达**（curl 超时，WebFetch 失败）。
- AlphaCoders：**403 Forbidden**（curl 与 WebFetch 均被拒）。
- Community Dragon `cdn.communitydragon.org` 皮肤级 portrait/loadscreen/splash：**404**。
- Community Dragon `game/assets/characters/gwen/skins/skin11/images/`：**404**。
- 官方 Miku 高分辨率透明立绘：**未找到官方下载**（官方页仅 519×791）。
- Miku 专属完整 UI 图标集：**不存在可用来源**（仅 28 个 Android 图标，72×72）。
- 二次元角色主题空态插画库：**未找到**。
- “星之守护者 格温”皮肤：**不存在**。
- ImageGen：上一轮 **403（定价问题）**，本轮未调用。

---

## 7. 验证记录（自检）

### 7.1 实际 HTTP/WebFetch 验证（关键 URL）

| 类别 | 关键 URL（示例/代表） | 实测结果 | 数量 |
| --- | --- | --- | --- |
| Data Dragon | `versions.json`；Gwen en_US/zh_CN JSON；`splash/Gwen_11.jpg`；`loading/Gwen_11.jpg`；`tiles/Gwen_11.jpg`；`champion/Gwen.png`；`spell/GwenQ.png`；`passive/Gwen_Passive.png`；Ahri_14 / Jinx_4 / Lux_6 splash；loading Jinx_4 | 14 个关键 URL 全部 200；另测 Jinx_6（错误 num）403，未作为来源 | 14 |
| Community Dragon | raw 根；assets.md；skin11 JSON；centered/uncentered/tile splash；loadscreen；hud icons2d；gwen_q；ranked-mini-crests/gold.png；mini-crests JSON（22 SVG）；ranked-emblem JSON（10 PNG）；emblem-diamond；rank_status_icons；cdn portrait；cdn skin 级 404 ×4；game 路径 404 | 14×200，5×404；段位/状态带 alpha | 19 |
| piapro / Miku 官方 | piapro.net（302）；piapro.net/intl/en.html；en_character；en_for_creators；piapro.net/license（302→200）；pcl；pcl/summary；piapro.jp；content_list；/t/aojm；ch_img_miku.png；magicalmirai.com；mikuhatsune.com；crypton.co.jp；www.magicalmirai.com（DNS fail） | 14×200/302，1×DNS fail | 15 |
| Wikimedia / Safebooru / 其它 | Commons API；Safebooru API ×6（miku/highres/transparent/full_body/cafe/cafe transparent）；full PNG HEAD；Moegirl；いらすとや首页/条款/文章页 | 全部 200 | 12 |
| Iconify | collections；withicons-anime collection；home.svg；music-note.svg；9 个搜索查询；ph 9 个图标；ph/ri/game-icons 换色；game-icons collection；fluent-emoji-flat/ph/ri collection | 全部 200；换色生效 | 25+ |
| GitHub | search theme（61）；search icon（8）；search rainmeter（0）；Threshold-Miku repo/contents/graphics；HatsyRei repo/contents/README/art/sample；vauxe repo；fluentui-emoji；fluentui-system-icons | 全部 200 | 14 |
| 插画库 | unDraw/license；Storyset/terms/FAQs；OpenPeeps（curl TLS 错误，WebFetch 200）；ManyPixels/gallery/ToS；いらすとや条款 | 8×200；OpenPeeps curl TLS 异常但 WebFetch 可读；ManyPixels `/terms-of-use` 404 | 10 |
| 其它 | Riot Legal；AlphaCoders（403）；Wallhaven（超时）；Pixiv（超时）；Danbooru（超时）；Anime-Pictures（超时） | 1×200；5×失败/拒绝 | 6 |

**汇总：** 表内合计 **115 条验证记录**（约 90 个不同 URL，含图标子请求）；关键资源约 60 个，其中约 50 个返回 200/302；明确失败 10+ 个端点/站点。

### 7.2 样本下载与图片头检查（19 个，全部已删除）

| # | 样本 | 来源 | 尺寸 | 格式 / alpha | 处理 |
| --- | --- | --- | --- | --- | --- |
| 1 | Gwen_11 splash | Data Dragon | 1215×717 | JPEG，无 alpha | 已删 |
| 2 | Gwen_11 loading | Data Dragon | 308×560 | JPEG，无 alpha | 已删 |
| 3 | Gwen_11 tile | Data Dragon | 380×380 | JPEG，无 alpha | 已删 |
| 4 | Gwen champion icon | Data Dragon | 128×128 | PNG colorType 2，无 alpha | 已删 |
| 5 | GwenQ spell | Data Dragon | 64×64 | PNG colorType 2，无 alpha | 已删 |
| 6 | Gwen_Passive | Data Dragon | 64×64 | PNG colorType 2，无 alpha | 已删 |
| 7 | gwen_splash_centered_11 | Community Dragon | 1280×720 | JPEG，无 alpha | 已删 |
| 8 | gwenloadscreen_11 | Community Dragon | 308×560 | JPEG，无 alpha | 已删 |
| 9 | gwen_splash_tile_11 | Community Dragon | 380×380 | JPEG，无 alpha | 已删 |
| 10 | ranked-mini-crests/gold.png | Community Dragon | 80×80 | PNG，有 alpha | 已删 |
| 11 | gwen_q.png（HUD） | Community Dragon | 64×64 | PNG colorType 2，无 alpha | 已删 |
| 12 | emblem-diamond.png | Community Dragon | 1280×720 | PNG colorType 6，有 alpha | 已删 |
| 13 | rank_status_icons.png | Community Dragon | 36×108 | PNG colorType 6，有 alpha | 已删 |
| 14 | Miku 透明图 | Safebooru | 2173×2897 | PNG colorType 6，有 alpha | 已删 |
| 15 | Miku 透明全身 | Safebooru | 2195×2852 | PNG colorType 6，有 alpha | 已删 |
| 16 | 咖啡甜心 格温 透明 | Safebooru | 2048×2048 | PNG colorType 6，有 alpha | 已删 |
| 17 | Miku Android 图标 | GitHub HatsyRei | 72×72 | PNG colorType 6，有 alpha | 已删 |
| 18 | ch_img_miku.png | piapro.net | 519×791 | PNG palette + tRNS，有 alpha | 已删 |
| 19 | いらすとや 样本 | irasutoya | 464×277 | PNG colorType 6，有 alpha | 已删 |

> 注：上表 19 个文件均单独下载到 `%TEMP%`，检查完立即删除；未进入仓库。

### 7.3 未验证、仅检索的条目

共 **10 条**，见 6.2：Wallhaven Key 规则、Pixiv 登录/API、Danbooru API 可用性、Anime-Pictures 门槛、ManyPixels 许可、piapro 原图登录门槛、Miku Rainmeter、Threshold-Miku 素材版权、ch_img_miku 的 CC 适用范围、星守全系列清单。

### 7.4 范围合规声明

- 新增文件：仅 `docs/design/asset-sources.md`。
- 未修改 `rust/app/src` 及任何现有源码；未新增依赖。
- 未把任何外部图片/图标写入仓库；样本仅存 `%TEMP%` 并已删除。
- 未执行 `git add / commit / push / tag`；未登录任何网站；未调用 ImageGen。
- 未修改 `docs/design/` 下其他文件。

### 7.5 最终建议（再次一句话）

**官方 LoL 素材走 Data Dragon + Community Dragon（gwen/star），Miku 透明立绘走 Safebooru（仅个人、不入库）+ piapro CC BY-NC 小图；功能图标用 Phosphor/Fluent，主题化备选 withicons-anime；空态自制或 unDraw/いらすとや重着色；所有第三方版权素材运行时缓存、不入公开仓库。**
