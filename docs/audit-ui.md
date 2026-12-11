# UI 审计：设置页白条与全页面显示问题

- 审计日期：2026-12-09
- 对象：已安装 Seraphine Rust 2.0.5（`%LOCALAPPDATA%\Seraphine Rust\seraphine-app.exe`）
- 环境：Windows 10.0.26200 x64，浅色主题，窗口内容区约 1096×754；游戏客户端未运行。
- 方法：UIA + 窗口截图；代码对照；`git log -S` 追踪样式来源。

## 1. 设置页/游戏功能页顶部白条

### 现象
- 设置页顶部「设置 / 保存设置」区域是一条不透明白色横条；页面其余背景为浅灰，白条与页面不融合。
- 滚动后白条保持在上方，覆盖卡片内容；顶部还能看到被白条夹在中间的灰色缝隙，视觉上像“新加了一个白色框体盖在原有内容上”。
- 游戏功能页「游戏功能 / 保存设置」复现同样问题。

### 代码证据
- `rust/app/src/SettingsPage.tsx:34-44`：
  - `position: "sticky"`、`top: 0`、`zIndex: 2`
  - `padding: "4px 0 8px"`
  - `backgroundColor: tokens.colorNeutralBackground1`
- `rust/app/src/GameFunctionsPage.tsx:28-38`：同样 sticky + 白底。
- 对照页面：
  - `TftPage.tsx:56-62` header 只有 flex 布局，无 sticky/背景；
  - `SearchPage.tsx:143-147` header 无 sticky/背景；
  - `OpggPage.tsx:147-152` header 无 sticky/背景。
- 来源：`5fc9764 fix(ui): guard async detail races...`，提交说明包含 “settings gains sticky save”，即白条是为了固定保存按钮后加的样式，不是原有页面风格。
- 标题本身：`SettingsPage.tsx:395-396` 的 `<Title3>设置</Title3>` 与 `GameFunctionsPage.tsx:277-278` 的 `<Title3>游戏功能</Title3>` 是原生标题结构；用户看到的“新加框体”是 header 的 sticky 白底，不是标题被替换。

### 结论
- 标题是原生加入；白条是后加的 sticky header 背景样式，与页面/卡片风格不一致，属于设计缺陷，不是原生视觉。

### 建议
- 复用 `TftPage/SearchPage/OpggPage` 的 header 风格：移除 `position: sticky`、`top`、`zIndex`、`backgroundColor`、额外 `padding`，保留 flex 标题 + 保存按钮。
- 若必须保持保存按钮可达，优先使用页面底部的保存区或与背景一致的 sticky 容器（不透明白底会继续出现白条），但按 UI 铁律“复用既有页面 header 风格”，本次建议直接回归普通 header。
- 底部圆形“一键修复/重启”按钮不受影响。

## 2. 其他页面检查

| 页面 | 白条/类似问题 | 说明 |
|---|---|---|
| 首页 | 无 | 标题/连接卡片正常 |
| 个人信息 | 无 | 未连接时显示等待客户端 |
| 搜索信息 | 无 sticky（代码核对） | 需连接后看战绩布局 |
| 对局信息 | 无 sticky（代码核对） | 需连接后看数据 |
| 游戏功能 | **有**，同设置页 | sticky 白底 header |
| OP.GG | 无 sticky（代码核对） | 需连接后看榜单 |
| 云顶之弈 | 无 | 标题与空态正常 |
| 辅助工具 | 无 | 未连接提示条与卡片正常 |
| 设置 | **有** | 本次主问题 |
| 全局内容区（Tab 切换） | **有**（已修复 2026-12-09） | 主内容区滚动位置跨 Tab 保留：设置页滚到底后切到游戏功能页会直接打开在中段，标题/保存按钮不可见；现在切 Tab 时对内容区执行 `scrollTo({ top: 0 })`，各页面状态/草稿不卸载 |

- 本次未发现其他已确证的显示缺陷；后续实测发现并已修复「Tab 切换保留滚动位置」（见上表），其余数据依赖页面（搜索/对局信息/OP.GG/个人信息）在无客户端时只显示空态，数据态视觉仍待审计。
- 368px 全窗口不可用（应用配置最小宽度 960）；本次按实际窗口审计，未发现横向溢出。

## 3. 证据截图

- `docs/test-evidence/ui-audit-settings-top.png`
- `docs/test-evidence/ui-audit-settings-scrolled.png`
- `docs/test-evidence/ui-audit-game-functions-top.png`

## 4. 修复优先级

1. 高：设置页/游戏功能页 sticky 白条（本次用户直接反馈）。
2. 中：分页“加载更多”无新增（见 `docs/audit-pagination.md`，属于功能缺陷，非本次 UI 白条）。
3. 低：数据态页面的视觉回归需连接客户端后另测。
