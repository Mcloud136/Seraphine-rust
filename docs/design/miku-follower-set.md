# miku 侧边栏「跟随者」Q版立绘筛选报告

- 任务：为侧边栏「跟随者」挑选一套**风格统一**的 miku Q版立绘（8 个导航项各一张 + 1 张待机兜底）
- 产出目录：`%LOCALAPPDATA%\Seraphine\app\theme-assets\skins\miku\`（**素材不入库**）
- 生成时间：2026-12-09
- 本文档不含任何图片

---

## 一、候选总数与筛选漏斗

| 轮次 | 输入 | 淘汰原因 | 剩余 |
|---|---|---|---|
| 0 | Safebooru `hatsune_miku + chibi + transparent_background` | — | **274 条元数据**（3 页 XML：100 + 100 + 74，仅元数据，未下载原图） |
| 1 | 按 `creator_id` 分组 | 267 条为 `creator_id=168`（镜像导入账号），6 条 `79`，1 条 `41818` —— **无法识别真实作者** | 0（该维度不可用） |
| 2 | 改按 `source` + 合集标签分组 | 239 条同源：`app-mbga.jamx.jp/assets/v2/image/clothes/avatar/avatar_N_l.png`，且同带 `hatsune_miku_graphy_collection` 标签；其余 35 条分散在 pixiv / deviantart / twitter / 官方站等**不同作者** | **239**（唯一可用的「同一套」） |
| 3 | 敏感标签过滤 | 排除含 `breasts` / `garter_straps` / `underwear` / `corset` / `navel` / `bare_shoulders` / `high_heels` / `bikini` / `swimsuit` / `lingerie` / `cleavage` 的条目 | **193** |
| 4 | rating 约束 | `rating=s` 仅 21 条，且分散在 20+ 位不同作者（akino_coto、asai_ichiko、kenneos、hazza01、neko_sakana、kriss_sison、niboss、shou_shishi…），**无法组成统一套** | 采用 q（见第四节说明） |
| 5 | 按导航项语义标签取短名单 | 每项取前 10（home/settings 池各 137/132 条，只取分数最高的 10） | **64 条缩略图**（698 KB，仅 preview，未下原图） |
| 6 | **逐张看图**（联系表 + 白底/深底对照 + 裁切放大） | 特效遮挡（魔法阵/水刃/火焰）、发色发型明显不一致、道具语义不符、构图不适合侧栏小尺寸 | **9（8 + 1）** |

> 落选候选全部保留在 `%LOCALAPPDATA%\Seraphine\app\theme-assets\candidates\miku\`，未删除。

---

## 二、最终 8 + 1 清单

| 文件 | 导航项 | 尺寸 | 透明 | md5（前 12 位） | rating | 语义匹配度 | 说明 |
|---|---|---|---|---|---|---|---|
| `follower-home.png` | home 首页 | 640×640 | 是 | `484623578993` | q | **匹配** | 待机站姿、微笑；圣诞毛领红裙 |
| `follower-search.png` | search 搜索信息 | 640×640 | 是 | `8a4e088cd29e` | q | **匹配** | 侦探装 + 鹿猎帽，**手持放大镜**并眨眼 |
| `follower-gameinfo.png` | gameinfo 对局信息 | 640×640 | 是 | `473313c35649` | q | **匹配** | 和服 + 花纹竖旗，**横持太刀** |
| `follower-gamefunctions.png` | gamefunctions 游戏功能 | 640×640 | 是 | `858c27658d5f` | q | 仅风格匹配 | 礼帽 + 蓝裙 + **星星魔杖**（无扳手/工具箱） |
| `follower-opgg.png` | opgg OP.GG | 640×640 | 是 | `9522ea44389b` | q | 仅风格匹配 | 大蝴蝶结 + 粉和服，**手持绿色书本**（无数据板/图表） |
| `follower-tft.png` | tft 云顶之弈 | 640×640 | 是 | `3e2f09685331` | q | 仅风格匹配 | 头戴**小皇冠** + 蓝白礼服（无棋子/小小英雄） |
| `follower-auxiliary.png` | auxiliary 辅助工具 | 640×640 | 是 | `e28d1e691150` | q | **匹配** | 军帽 + 披风，**手持金色法杖** |
| `follower-settings.png` | settings 设置 | 640×640 | 是 | `9fdb1f10c51e` | q | 仅风格匹配 | 绿色贝雷帽 + 菱格和服，站姿**无道具**（无齿轮/扳手） |
| `follower-idle.png` | idle 待机兜底 | 640×640 | 是 | `e3a0684e62a9` | q | **匹配** | 红色花饰 + 粉和服，站姿微笑 |

完整字段（来源 URL、来源页、booru id、creator_id、授权、备注）见同目录 `manifest.json`。

**与并行成员候选的差异**（成员已采集 16 张 miku 候选，本轮沿用 4 项、替换 4 项、新增 1 项）：

| 导航项 | 成员候选 | 本轮选用 | 原因 |
|---|---|---|---|
| search | miku-search-1（id 6735009） | **沿用** | 放大镜语义直接命中 |
| gameinfo | miku-gameinfo-1（id 6767601） | **沿用** | 静态持刀，语义命中 |
| gamefunctions | miku-gamefunctions-2（id 6758633） | **沿用** | 合集内无工具类道具 |
| opgg | miku-opgg-1（id 6770830） | **沿用** | 合集内无图表类道具 |
| tft | miku-tft-2（id 6774060） | 换成 id 6759236 | 原候选带 `bare_shoulders` 标签，被本轮保守过滤排除 |
| auxiliary | miku-auxiliary-1（id 595457，deviantart）/ -2（id 6759258 麦克风） | 换成 id 6770816 | -1 **不属于本合集**（风格不一致）；-2 麦克风与「魔法书/法杖」语义不符 |
| home | miku-home-1（id 6875179）/ -2（id 6808091） | 换成 id 6734571 | -1 圣诞装带大量闪光特效，侧栏小尺寸下显脏；-2 叼面包，语义弱 |
| settings | miku-settings-1（id 6781595）/ -2（id 6774027） | 换成 id 6781591 | -1 与本轮 settings 撞款（同一套贝雷帽），-2 耳机与「齿轮/扳手」不符；改用同套无道具版以保持 9 张互不重复 |
| idle | — | 新增 id 6741570 | 成员未提供待机兜底 |

---

## 三、风格一致性自评（逐张看图后）

**我实际打开看过的图**：短名单 64 张缩略图（6 张联系表）、9 张入围原图（白底/深底对照表 + 裁切放大表，miku 画布底）。

### 统一的方面（成立）

1. **同一来源**：9 张全部来自 `hatsune_miku_graphy_collection`（source 均为同一游戏的 avatar 素材站），同一美术团队产出。
2. **同一头身比**：约 2 头身，大头小身，9 张一致。
3. **同一描边与上色**：黑色粗描边 + 平涂 + 少量柔和渐变，线条粗细一致。
4. **同一眼睛画法**：大号青绿眼睛、白色高光、同一表情体系。
5. **统一尺寸与透明底**：全部 640×640，透明背景，主体完整不裁切（四边留白均 ≥13px）。
6. **统一白色贴纸描边**：9 张外围都有一圈白色描边（贴纸风格），是合集的统一特征，不是单张的脏边。

### 不完全统一的方面（如实说明）

1. **发色深浅有差异**：home / search / gameinfo / opgg / idle 为青绿；**gamefunctions 带紫色挑染**（`multicolored_hair`）；**tft 偏薄荷绿**；**auxiliary 偏深青绿**。同一色系但不同色阶。
2. **服装跨度大**：圣诞红裙 / 侦探装 / 和服 / 礼帽 / 军帽 / 贝雷帽 —— 是「同一美术风格的不同服装」，不是「同一套服装」。
3. **白色贴纸描边在深色背景下可见**：在 miku 浅色画布（`#EDFBF8`）上几乎不可见；侧栏若改用深色背景或深色图片背景，会显示一圈白描边。
4. **gamefunctions 的构图偏大**（bbox 宽 465px，占画布 73%），在侧栏窄尺寸下需要缩放；其余 8 张主体宽度在 300–420px。

**结论**：风格统一（同一合集、同一画法），但**不是同一套服装**，且发色存在可见的色阶差异。

---

## 四、语义匹配度统计

- **语义匹配 5 项**：home（待机）、search（放大镜）、gameinfo（持剑）、auxiliary（法杖）、idle（待机兜底）
- **仅风格匹配 4 项**：gamefunctions（魔杖≠扳手/工具箱）、opgg（书≠数据板/图表）、tft（皇冠≠棋子/小小英雄）、settings（无道具≠齿轮/扳手）

**缺口**：合集内**不存在**放大镜以外的搜索道具、扳手/工具箱、数据板/图表、棋子/小小英雄、齿轮/扳手这五类道具；已按要求用同一风格的不同姿势代替并逐项标注，未用风格不一致的图补位。

---

## 五、版权与个人使用说明

- 9 张均为 Safebooru 镜像条目，`source` 指向 `app-mbga.jamx.jp`（某手机游戏的 avatar 立绘素材站），标签含 `game_asset` 与 `hatsune_miku_graphy_collection`。
- **作者不可考**：Safebooru 未提供 artist 字段；`creator_id=168` 为镜像导入账号（267/274 条都是它），**不是真实作者**。
- 权利方可能是原游戏公司或原画师，**不是** Safebooru。授权口径：**仅个人非商业使用，禁止再分发**。
- **rating 说明**：9 张全部 `rating=q`（Safebooru 侧评级）。集合内 253/274 为 q、仅 21 条为 s，且 s 的 21 条分散在 20+ 位不同作者，**无法组成统一套**。q 的成因疑为标签误判（Q 版游戏立绘被 `breasts` / `thigh-highs` / `pantyhose` 等标签触发）。我已逐张看图确认：**无露骨内容**，均为常规 Q 版立绘；`follower-home.png` 为圣诞毛领红裙（`detached_sleeves`，肩臂外露属常规设计，标签无 `bare_shoulders` / `garter_straps` 等）。
- 若需更保守：`follower-home.png` 可替换为 `id 6775967`（白裙花饰，成员候选中的 miku-search-2）。

---

## 六、第二备选（若用户不喜欢这套）

**备选 A：同合集「海军 / 女仆」系列**（风格同样统一，服装更集中）

| 导航项 | 建议 id | 姿势 |
|---|---|---|
| home | 6775967 | 白裙花饰，站姿微笑 |
| search | 6735004 | 侦探装（同款，无放大镜，语义弱一档） |
| gameinfo | 6767166 | 海军制服 + 持剑 |
| gamefunctions | 6770800 | 海军制服 + 持杖（侧脸） |
| opgg | 6740585 | 女仆装 + 红色书本 |
| tft | 6767171 | 皇冠 + 坐姿 |
| auxiliary | 6748562 | 耳机 + 深色制服 |
| settings | 6781595 | 贝雷帽 + 棒棒糖 |
| idle | 6741570 | 粉和服（与本轮相同） |

**备选 B：Riot 官方 Q 版表情**（`gwen` / `star` 皮肤已在用，来源 CommunityDragon）
优点：版权清晰（Riot 官方素材）、风格统一；缺点：**角色不是 miku**（是格温/星守系英雄），与 miku 皮肤不匹配。

---

## 七、未能验证的部分

1. **作者身份**：Safebooru 无 artist 字段，`creator_id` / `owner` 均为镜像账号，无法确认真实作者。
2. **授权条款**：无法从 Safebooru 侧确认这些游戏资产的具体授权（是否允许在第三方应用内展示），仅能按「个人非商业、禁止再分发」保守处理。
3. **原始分辨率**：合集内全部为 640×640，无更大版本（`sample` 字段为空），**未达到建议的长边 ≥800px**；侧栏小尺寸显示足够，若未来需要大图需另找来源。
4. **实际显示效果**：未在真实侧边栏 UI 中渲染验证（本轮只做素材筛选，界面由另一位成员实现）；建议实现后按 64px / 128px 两档实际尺寸复看白色描边与发色差异。
5. **动画版本**：合集内存在 `animated_png` 条目（如 id 6767693），本轮**全部选用静态图**，未验证动画 PNG 在应用内的表现。
6. **rating 复核**：只依据 Safebooru 的 `rating` 字段与我的看图判断，未做第三方内容审核。

---

## 八、交付物清单

- `%LOCALAPPDATA%\Seraphine\app\theme-assets\skins\miku\follower-{home,search,gameinfo,gamefunctions,opgg,tft,auxiliary,settings,idle}.png`（9 张）
- `%LOCALAPPDATA%\Seraphine\app\theme-assets\skins\miku\manifest.json`
- 本文档 `docs/design/miku-follower-set.md`（不含图片）
- 落选候选保留在 `candidates\miku\`，未删除；仓库内无任何图片入库，未提交、未 push。

---

# 九、第二张（常驻位）扩充（2026-12-09 追加）

## 9.1 目标与筛选方式

侧边栏每个导航项需要「常驻小角色」+「选中时滑过来的跟随者」两张**不同**的图。本次从**同一个合集**（`hatsune_miku_graphy_collection` / `app-mbga.jamx.jp` avatar 素材）里为 8 个导航项各挑 1 张第二张，已选 9 张保持不变。

筛选漏斗（仅元数据 + 缩略图，未批量下原图）：

| 轮次 | 输入 | 淘汰原因 | 剩余 |
|---|---|---|---|
| 1 | 合集 239 条 | 排除敏感标签（`breasts`/`garter_straps`/`underwear`/`corset`/`navel`/`bare_shoulders`/`high_heels`/`bikini`/`swimsuit`/`lingerie`/`cleavage`） | 193 |
| 2 | 再排除已用 9 张 | 避免与 follower 重复 | **184** |
| 3 | 按导航项语义标签取短名单 | 每项前 12（home/settings 池各 134/129 条） | **73 张缩略图** |
| 4 | **逐张看图**（8 张联系表 + 白底/深底对照） | 特效遮挡（魔法阵/水刃/火焰/云）、**发色明显不一致**（如 id 6751934 白蓝发、6747620/6752856 粉发）、与 follower 同图、道具语义不符 | **8** |

**8 项全部找到风格一致的第二张，无留空项。**

## 9.2 第二张清单（8 张）

| 文件 | 导航项 | booru id | md5（前 12 位） | 语义匹配度 | 与 follower 的差异 |
|---|---|---|---|---|---|
| `rest-home.png` | home | 6775967 | `be6b7e281796` | **匹配**（待机站姿） | follower 为圣诞毛领红裙；本张为白绿花饰连衣裙，**服装不同** |
| `rest-search.png` | search | 6735004 | `2c7dde16841a` | **匹配**（侦探装） | **同套服装**，但 follower 眨眼 + 手持放大镜，本张睁眼站姿、**无放大镜**（姿势/表情/道具均不同） |
| `rest-gameinfo.png` | gameinfo | 6767166 | `b6700e37526e` | **匹配**（持剑） | follower 为和服 + 花纹竖旗；本张为**海军制服** + 横持太刀，**服装不同** |
| `rest-functions.png` | functions | 6743097 | `32acb767e815` | 仅风格匹配（魔杖≠扳手/工具） | follower 为海军礼帽 + 蓝裙 + 星星魔杖；本张为**黑橙巫师帽 + 橙黑裙** + 魔杖，**服装不同** |
| `rest-opgg.png` | opgg | 6740585 | `b8b38c5f2239` | 仅风格匹配（书≠数据板） | follower 为粉和服 + 绿书；本张为**女仆装 + 红色书本**，**服装不同** |
| `rest-tft.png` | tft | 6767171 | `19e95bab991f` | 仅风格匹配（皇冠≠棋子） | follower 为站姿张开双臂；本张为**坐姿/屈膝礼**，**姿势不同**（同为皇冠） |
| `rest-auxiliary.png` | auxiliary | 6748562 | `77cfb2fcdc5a` | **匹配**（耳机/麦克风属允许语义） | follower 为军帽 + 披风 + 金色法杖；本张为**超长双马尾 + 耳机 + 深色制服**，**服装不同** |
| `rest-settings.png` | settings | 6781595 | `a58c9f631484` | 仅风格匹配（无齿轮/扳手） | **同套服装**（绿贝雷帽 + 菱格和服），但 follower 为无道具 A-pose 闭口，本张**手持红色棒棒糖、张嘴笑**（道具/表情/姿势均不同） |

全部 640×640、透明底、rating=q、来自同一合集；敏感标签复核：**8 张均无**（`breasts`/`garter_straps`/`bare_shoulders`/`high_heels` 等全部为 0 命中）。

## 9.3 风格一致性自评（17 张放在一起）

**我实际打开看过的图**：本轮 73 张缩略图（8 张联系表）+ 8 张第二张原图（白底/深底对照表）。

**仍然是一套**，理由：

1. 17 张全部来自同一合集，同一美术团队。
2. 头身比一致（约 2 头身）、黑描边粗细一致、眼睛画法一致。
3. 全部 640×640、透明底、主体不裁切（第二张四边留白 34–172px，均 ≥18px）。
4. 白色贴纸描边一致（17 张都有），是合集统一特征。

**不一致之处（如实说明）**：

1. **发色仍有色阶**：home/search/functions/opgg/auxiliary 为青绿，gameinfo 偏深墨绿，tft 偏浅青，settings 偏薄荷。
2. **两处同服装**：search 与 settings 的常驻位与跟随者是**同一套服装**（不同姿势/道具/表情）——这是合集内该语义道具稀缺导致的，已如实标注；其余 6 项为不同服装。
3. **白色贴纸描边**在深色背景下可见（miku 浅色画布上几乎不可见）。
4. `rest-auxiliary.png` 的双马尾长度明显长于其它 16 张（构图偏大，bbox 宽 552px）。

## 9.4 manifest 字段与界面约定

已按界面实现（`src-tauri/src/main.rs` 的 `sidebar_asset_index` + `src/sidebarArt.ts`）**实际读取的字段**重建 manifest：

```json
{
  "nav": { "home": { "badge": "rest-home.png", "rest": "rest-home.png" }, "...": "..." },
  "follower": { "idle": "follower-idle.png",
                "poses": { "home": "follower-home.png", "functions": "follower-gamefunctions.png", "...": "..." } },
  "items": [ 17 条完整元数据 ]
}
```

**两点必须说明**：

1. **键名**：Rust 侧读取的常驻位键是 `nav.<id>.badge`（不是任务描述里的 `rest`）。为兼容两者，已**同时写入 `badge` 与 `rest` 两个同值键**。
2. **导航 id**：界面实现使用 `SIDEBAR_NAV_IDS = [home, search, gameinfo, functions, opgg, tft, auxiliary, settings]`——**第四项是 `functions` 而非 `gamefunctions`**（旧候选目录名沿用 `gamefunctions`）。因此新文件命名为 `rest-functions.png`，而原有跟随者文件 `follower-gamefunctions.png` 通过 `follower.poses.functions` 正确映射。

> 补充：上一轮生成的 manifest 只有 `items` 数组，**缺少 `nav` / `follower` 结构**，Rust 侧不会把它当作 curated 集（`curated_used` 保持 false）。本轮已补齐。

## 9.5 校验结果

- 磁盘 PNG **17 张** = manifest `items` **17 条**，双向无孤儿（磁盘有而 manifest 无 / manifest 有而磁盘无 均为「无」）。
- md5 与宽高逐条校验：**失败 0 条**。
- 模拟 Rust `resolve_curated_path` + `sidebar_asset_index` curated 分支：8 个导航 id 的 `rest` 与 `follower` **全部解析成功**，且 **8 项的常驻位与跟随者均不是同一文件**（同图=False）；`follower.idle` 解析为 `follower-idle.png`。

## 9.6 本轮未验证

- 未在真实侧边栏 UI 中渲染验证（界面由另一位成员实现）；建议按 64px / 128px 实测同服装两项（search / settings）是否仍能读出「两个人」的区别。
- 未验证 `rest-*` 与 `follower-*` 在同一行内的相对缩放/基线对齐。
- rating 仍为合集统一的 q（合集内无 s 级），判定依据同第八节。

---

# 十、保守度复核（2026-12-09 追加）

## 10.1 复核方法

逐张打开 `skins\miku\` 的 17 张（240px 联系表 + 白底/深底对照），重点看**肩臂与腿部外露程度**，并交叉核对 Safebooru 标签（`bare_shoulders` / `garter_straps` / `shorts` / `miniskirt` / `thigh-highs` / `pantyhose` / `high_heels` 等）。

## 10.2 逐张结论

| 文件 | 服装 | 肩臂 | 腿部 | 保守度 |
|---|---|---|---|---|
| `follower-auxiliary.png` | 军帽 + 深蓝披风 + 白制服 | 披风覆盖 | 长裤 + 靴 | 保守 |
| `follower-gamefunctions.png` | 海军礼帽 + 蓝裙 + 白手套 | 手套/袖覆盖 | 白色长袜 | 较保守 |
| `follower-gameinfo.png` | 蓝色和服 + 花纹竖旗 | 和服全覆盖 | 和服覆盖 | 保守 |
| **`follower-home.png`（原）** | **圣诞毛领红裙（off-shoulder）** | **肩与上臂外露** | **短裙 + 裸腿 + 黑靴** | **最低** |
| `follower-idle.png` | 粉和服 + 红花 | 和服全覆盖 | 和服覆盖 | 保守 |
| `follower-opgg.png` | 大蝴蝶结 + 粉和服 + 紫袴 | 和服全覆盖 | 袴覆盖 | 保守 |
| `follower-search.png` | 侦探装（鹿猎帽 + 棕色外套） | 外套覆盖 | 裙 + 长袜 | 较保守 |
| `follower-settings.png` | 绿贝雷帽 + 菱格和服 | 和服全覆盖 | 和服覆盖 | 保守 |
| `follower-tft.png` | 小皇冠 + 蓝白礼服 | 短袖，**手臂外露** | 短裙 + 白袜 | 中等 |
| `rest-home.png` | 白绿花饰连衣裙 | 短袖，**手臂外露** | 短裙，**腿部外露** | 中等 |
| `rest-search.png` | 侦探外套 | 外套覆盖 | 裙 + 长袜 | 较保守 |
| `rest-gameinfo.png` | 海军制服（白外套） | 外套覆盖 | 长裤 + 靴 | 保守 |
| `rest-functions.png` | 黑橙巫师帽 + 橙黑裙 | 短袖 | 短裙 + 深色裤袜 | 中等 |
| `rest-opgg.png` | 女仆装（黑白） | 长袖覆盖 | 裙 + 白袜 | 较保守 |
| `rest-tft.png` | 皇冠 + 白蓝礼服 + 披肩 | **肩臂外露**（坐姿） | 短裙，**腿部外露** | 中等偏低 |
| `rest-auxiliary.png` | 耳机 + 深色制服 | 上衣覆盖 | 深色短裤，**腿部外露** | 中等 |
| `rest-settings.png` | 绿贝雷帽 + 菱格和服 | 和服全覆盖 | 和服覆盖 | 保守 |

**结论**：保守度最低的是 `follower-home.png`（圣诞毛领红裙，肩、上臂与腿部均外露）；次低为 `rest-tft.png`（坐姿、肩臂与腿部外露）与 `follower-tft.png` / `rest-home.png`（手臂外露）。

## 10.3 替换

| 项 | 替换前 | 替换后 |
|---|---|---|
| 文件 | `follower-home.png` | `follower-home.png`（同名覆盖） |
| booru id | 6734571 | **6762569** |
| md5 | `484623578993fa2a74b37637950510e7` | **`c02242f4befa3f6a5b15865318c689ea`** |
| 画面 | 圣诞毛领红裙，肩与上臂外露、短裙裸腿 | **粉色和服 + 大蝴蝶结 + 樱花枝，长袖、袴裙与靴子全覆盖**，站姿微笑 |
| 标签 | `detached_sleeves`、`fur-trimmed_dress` | `kimono`、`long_sleeves`、`hakama`、`boots`、`standing`、`smile`；**敏感标签 0 命中** |
| 语义 | 待机（匹配） | 待机（匹配） |
| 合集 | `hatsune_miku_graphy_collection` | 同一合集 |

替换后已重新校验：17 张 md5 **17/17 唯一**、归一化像素哈希 **17/17 唯一**；manifest 与磁盘文件一一对应（md5 + 宽高失败 0 条）；模拟 Rust `sidebar_asset_index` 解析，8 个导航 id 的 `rest` / `follower` 全部解析成功且均非同图，`follower.idle` 解析成功。

## 10.4 仍保留的中等保守度项（未替换）

`rest-tft.png`（坐姿、肩臂与腿部外露）、`follower-tft.png`（手臂外露）、`rest-home.png`（手臂与腿部外露）、`rest-auxiliary.png`（腿部外露）、`rest-functions.png`（短袖）——这些均为 Q 版常规服装设计，标签无 `bare_shoulders` / `garter_straps` 等敏感项，**本次未替换**；如需更保守可按 §10.3 的方法在同合集内替换。

## 10.5 本次未验证

- 未在真实侧边栏 UI 中渲染验证替换后的 `follower-home.png`（界面由另一位成员实现）。
- 未对「保守度」建立量化指标，本次为人工看图判断。

