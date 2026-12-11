# Grok 蝙蝠娘皮肤（`bat`）设计规格

> 状态：素材已产出、规格已定，待实现。视觉设计由 Team Leader 主导，本文是实现契约。

## 1. 目标

新增第 5 套应用皮肤 `bat`（显示名「Grok 蝙蝠娘」），**第一套深色皮肤**。

- 角色：xAI Grok 的拟人形象「蝙蝠娘」——银发、紫瞳、黑色哥特裙、蝙蝠翼、X 标志、黑色小猫吉祥物。
- 现有 `grok` 皮肤（Grok 伴侣 Ani，金发双马尾）**保持不变**，两套并存、用户可切换。
- 顺带解决「背景图看不出来」的问题：深色玻璃卡 + 夜景插画背景，背景可见且文字可读。

## 2. 素材（已产出，位于本地缓存，**不入库**）

`%LOCALAPPDATA%\Seraphine\app\theme-assets\skins\bat\`

| 文件 | 说明 |
|---|---|
| `follower-idle.png` | 512×512 RGBA，「好耶！」 |
| `follower-{home,search,gameinfo,functions,opgg,tft,auxiliary,settings}.png` | 512×512 RGBA，选中行大图 |
| `rest-{同上 8 个}.png` | 512×512 RGBA，常驻小图 |
| `window-bg.jpg` | 1254×1254 夜景插画（模糊后作窗口背景） |
| `manifest.json` | curated 清单，字段与 `skins/grok/manifest.json` 同构 |

来源与授权（写入 manifest，**不得改动**）：

- 贴纸：作者 **Ejitu**，B 站专栏 `cv53396206`（Grok蝙蝠娘表情包・傲嬌吐槽特別版！），
  源图 `https://i0.hdslb.com/bfs/new_dyn/d5f282ee893b926951c8cf28f12c0e1d352068818.png`，
  页面 `https://www.bilibili.com/read/cv53396206`。
- 背景：同作者 `cv53993738`（Grok 蝙蝠娘暗黑聖誕風）。
- 授权备注：`B站公开文章图片；版权归作者 Ejitu；个人非商业使用`。
- 制作方式：rembg `isnet-anime` 去底 → 去除 <1.2% 面积碎片 → 1px 腐蚀 + 羽化 → 裁边 → 512×512。
  24 张贴纸中 `r3c5`（暗底卡）与 `r4c5`（纯文字卡）已剔除。

打包前必须把该目录同步到 `rust/app/src-tauri/resources/theme-assets/skins/bat/`（该路径已 gitignore）。

## 3. 配色（深色）

所有值已用 WCAG 公式核算，括号内为对比度。

### 3.1 语义 token（`styles.css` 的 `:root[data-skin="bat"]`）

| Token | 值 | 说明 |
|---|---|---|
| `--s-bg-canvas` | `#14111F` | 画布 |
| `--s-bg-surface` | `#1D192B` | 卡片 |
| `--s-bg-surface-soft` | `#241F37` | 次级面 |
| `--s-bg-titlebar` | `#0E0C16` | 标题栏 |
| `--s-text-primary` | `#F2EEFF` | 16.33 / 15.05 |
| `--s-text-secondary` | `#CBC1EE` | 10.98 / 10.11 |
| `--s-text-muted` | `#A89BD6` | 7.37 / 6.79 / 6.28 |
| `--s-text-on-titlebar` | `#E7DEFF` | 15.04 |
| `--s-accent` | `#8B5CF6` | 装饰用（进度条、选中渐变） |
| `--s-accent-deep` | `#A78BFA` | 交互用（链接/开关/复选/焦点），6.83 |
| `--s-accent-soft` | `#2E2548` | 品牌色淡底 |
| `--s-accent-2` | `#FF7AB8` | 7.73 |
| `--s-accent-2-ink` | `#FF9CC8` | |
| `--s-border` | `#322A4A` | |
| `--s-border-strong` | `#463B66` | |
| `--s-focus-ring` | `#A78BFA` | |
| `--s-state-success-bg` / `-text` | `#14261F` / `#7EE2B0` | 10.09 |
| `--s-state-danger-bg` / `-text` | `#2E1622` / `#FF9DB4` | 8.56 |
| `--s-progress-track` | `#2A2440` | |
| `--s-progress-fill` | `linear-gradient(90deg, #8B5CF6, #C4B5FD)` | |
| `--s-bg-placeholder` | `#241F37` | |
| `--s-shadow-card` | `0 10px 24px rgba(0, 0, 0, 0.35)` | |
| `--c-card-radius` / `--c-control-radius` | `16px` / `10px` | 与其他皮肤一致 |
| `--c-nav-item-active-bg` | `linear-gradient(120deg, rgba(139, 92, 246, 0.34), rgba(196, 181, 253, 0.16))` | |
| `--c-nav-item-active-text` | `#F5F0FF` | 10.73 |
| `--s-chibi-hair` / `-2` | `#D8D4E8` / `#EEEAFA` | 程序化占位 Q 版 |
| `--s-chibi-skin` | `#FFE9E0` | |
| `--s-chibi-outfit` / `-alt` / `-2` | `#1B1726` / `#2E2548` / `#C4B5FD` | |
| `--s-chibi-accent` / `--s-chibi-ink` | `#FF7AB8` / `#0E0C16` | |
| `--s-chibi-shadow` | `drop-shadow(0 1px 1.5px rgba(0, 0, 0, 0.6))` | |
| `--s-sidebar-bg` | `linear-gradient(180deg, #1B1730 0%, #161226 46%, #120F1E 100%)` | |
| `--s-sidebar-texture` | `radial-gradient(circle at 1.5px 1.5px, rgba(167, 139, 250, 0.18) 1.4px, transparent 0)` | |
| `--s-sidebar-texture-size` | `16px 16px` | |
| `--s-sidebar-silhouette` / `-opacity` | `#A78BFA` / `0.16` | |
| `--s-sidebar-motif` / `-opacity` | `#A78BFA` / `0.18` | |
| `--s-sidebar-footer` | `rgba(29, 25, 43, 0.88)` | |
| `--s-sidebar-scrim` | `linear-gradient(180deg, rgba(20, 17, 31, 0.72), rgba(20, 17, 31, 0.5))` | |
| `--s-sidebar-glow` | `rgba(167, 139, 250, 0.45)` | |
| `--s-home-scrim` | `linear-gradient(90deg, rgba(20, 17, 31, 0.92) 0%, rgba(20, 17, 31, 0.8) 52%, rgba(20, 17, 31, 0.66) 100%)` | |
| `--s-tier-1..4` | `#9A93B8` / `#8B5CF6` / `#C084FC` / `#F472B6` | |
| `--s-surface-glass` | `rgba(29, 25, 43, 0.74)` | 磨砂卡 |
| `--s-window-bg-scrim` | `linear-gradient(180deg, rgba(20, 17, 31, 0.66), rgba(20, 17, 31, 0.46))` | |
| `--s-nav-hover` | `rgba(255, 255, 255, 0.06)` | |
| `--s-control-hover` / `-active` | `rgba(255, 255, 255, 0.08)` / `rgba(255, 255, 255, 0.14)` | 深色必须覆盖 `:root` 的黑底 hover |
| `--s-dialog-scrim` | `rgba(0, 0, 0, 0.5)` | |

### 3.2 Fluent 主题

`bat` 用 **dark**：

```ts
bat: {
  id: "bat",
  label: "Grok 蝙蝠娘",
  mode: "dark",
  brand: "#8B5CF6",
  dark: {
    colorNeutralBackground1: "#1D192B",
    colorNeutralBackground2: "#1D192B",
    colorNeutralBackground3: "#241F37",
    colorNeutralForeground1: "#F2EEFF",
    colorNeutralForeground2: "#CBC1EE",
    colorNeutralForeground3: "#A89BD6",
    colorNeutralStroke1: "#322A4A",
    colorNeutralStroke2: "#322A4A",
    colorBrandStroke1: "#A78BFA",
    colorBrandBackground2: "#2E2548",
    colorPaletteGreenBackground3: "#7EE2B0",
    colorPaletteRedBackground3: "#FF9DB4",
    colorPaletteGreenBorder1: "#14261F",
    colorPaletteRedBorder1: "#2E1622",
  },
  button: { background: "#7C3AED", foreground: "#FFFFFF" }, // 5.70
  onTint: "#F2EEFF",
  accentDeep: "#A78BFA",
}
```

`buildTheme()` 必须按 `mode` 选择 `createDarkTheme` / `createLightTheme`；其余皮肤保持 light。

### 3.3 硬编码浅色需要处理的点

- `styles.css` `.titlebarScrim::before` 的白色渐变 → 改为 `var(--s-titlebar-scrim)`，`bat` 给
  `linear-gradient(180deg, rgba(20, 17, 31, 0.5), rgba(20, 17, 31, 0))`，其余皮肤给原白色渐变。
- 其余组件未发现硬编码浅色（已核：TS/TSX 无 `#hex`，`styles.css` 仅 6 处硬编码且均有 fallback）。

## 4. 需要改动的文件

| 文件 | 改动 |
|---|---|
| `rust/app/src/theme.ts` | `SkinId` 增加 `"bat"`；`SKINS.bat`；`resolveSkin` / `cachedSkin` 接受 `bat`；`SkinDefinition` 增加 `mode` 与可选 `dark`；`buildTheme` 按 mode 选主题 |
| `rust/app/src/styles.css` | 新增 `:root[data-skin="bat"]` 块（§3.1 全部 token）；`--s-titlebar-scrim` 变量化 |
| `rust/app/src/windowBackground.ts` | `bat: "skins/bat/window-bg.jpg"` |
| `rust/app/src/themeArtLoader.ts` | `bat: {}`（无 hero，走 curated idle） |
| `rust/app/src/chibiFigure.tsx` | `bat` 的占位发型（建议 `twintail` 同款或最接近的现有款） |
| `rust/app/src/SidebarBackground.tsx` | `bat` 的侧栏 motif：蝙蝠 + 月牙（复用现有 `Sparkle`/`Diamond` 之外的简单 path，坐标沿用 200×700 viewBox） |
| `rust/app/src-tauri/src/main.rs` | `skin_window_color` 增加 `"bat" => (0x14, 0x11, 0x1F)` |
| `rust/app/scripts/check-theme-colors.mjs` | `SKINS` 增加 `bat`；`theme.ts` 的 brand 解析正则加上 `bat`；深色皮肤的对比度判定按深色规则 |
| `rust/app/scripts/check-sidebar-contrast.mjs` | `SKINS` 与 `MINIMUM` 增加 `bat`（`4.5`） |
| `rust/app/src/theme.test.ts` | `resolveSkin` 接受 `bat` 的用例 |
| `docs/design/tokens.json` / `docs/design/themes.md` | 补 `bat` 的 token 与说明 |

**不得**改动：`grok` 皮肤的任何素材与 token、默认皮肤 `miku`、设置页结构、已移除的设置项。

## 5. 窗口背景

`windowBackground.ts` 指向 `skins/bat/window-bg.jpg`；沿用现有 `.windowBg img`（`opacity .55` +
`blur(18px)` + `scale(1.06)`）与 `.windowBgScrim`（用 `--s-window-bg-scrim`）。深色下背景可见度
明显高于浅色皮肤，**不要**再额外加白底。

## 6. 验证要求

1. `npx tsc --noEmit`、`npm test`（含两个守卫脚本）、`cargo test -p seraphine-core --lib`、
   `cargo test --bin seraphine-app` 全绿。
2. 实机截图（1134 / 960 / 368 三档宽度）覆盖：首页、设置、任一列表页；皮肤切到 `bat`。
   截图存 `%TEMP%\seraphine-bat\shots\`，**不入库**。
3. 逐页检查：文字对比度 ≥4.5、无白底残留、无浅色硬编码、选中行真实放大且贴纸无白边、
   背景可见但卡片可读。
4. `bat` 与其余四套皮肤来回切换无残留（CSS 变量无泄漏）。
5. **不打包、不提交、不打 tag、不发布**——本轮只做实现与验证。
