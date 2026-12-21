import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  Button,
  Caption1,
  Divider,
  FluentProvider,
  MessageBar,
  MessageBarBody,
  Tab,
  TabList,
  Text,
  makeStyles,
  tokens,
} from "@fluentui/react-components";
import {
  ArchiveRegular,
  ChevronLeftRegular,
  ChevronRightRegular,
  ArrowClockwiseRegular,
  DismissRegular,
  GamesRegular,
  HomeRegular,
  OptionsRegular,
  PuzzlePieceRegular,
  SearchRegular,
  SettingsRegular,
  SquareRegular,
  SubtractRegular,
  TrophyRegular,
  WrenchRegular,
} from "@fluentui/react-icons";
import SearchPage, { type SearchRequest } from "./SearchPage";
import HomePage, { type HomeCareer } from "./HomePage";
import GameFunctionsPage from "./GameFunctionsPage";
import { friendlyError } from "./errors";
import GameInfoPage from "./GameInfoPage";
import TftPage from "./TftPage";
import OpggPage from "./OpggPage";
import SettingsPage from "./SettingsPage";
import AuxiliaryPage from "./AuxiliaryPage";
import LootPage from "./LootPage";
import { SidebarBackground } from "./SidebarBackground";
import { loadWindowBackground } from "./windowBackground";
import { SidebarChibi } from "./SidebarChibi";
import { SidebarFollower } from "./SidebarFollower";
import { FOLLOWER_SIZE } from "./followerLayout";
import {
  SIDEBAR_NAV_IDS,
  loadSidebarArt,
  type SidebarArt,
  type SidebarNavId,
} from "./sidebarArt";
import type { AppConfig } from "./config";
import {
  applyMotion,
  cacheAnimationMode,
  motionForConfig,
  readSystemReduced,
  resolveAnimationMode,
  subscribeSystemReduced,
} from "./motion";
import {
  applySkin,
  applyZoom,
  buildTheme,
  cachedSkin,
  clearFirstPaintBackground,
  resolveSkin,
  usesDarkMode,
} from "./theme";

interface SessionStatus {
  connected: boolean;
  pid: number;
  port: number;
  server: string;
  epoch: number;
  websocketReceived: number;
  websocketDropped: number;
  websocketReconnects: number;
}

type SessionEventPayload =
  | { type: "connected"; info: { pid: number } }
  | { type: "disconnected"; reason: string }
  | { type: "lcu"; uri: string }
  | { type: "error"; message: string };

const useStyles = makeStyles({
  root: {
    height: "100vh",
    position: "relative",
    display: "grid",
    gridTemplateRows: "1fr",
    color: tokens.colorNeutralForeground1,
  },
  // Immersive title bar: no band of its own, it floats over the body and the
  // backgrounds below run all the way to the top of the window.
  titlebar: {
    position: "absolute",
    top: 0,
    left: 0,
    right: 0,
    height: "36px",
    zIndex: 3,
    display: "flex",
    alignItems: "center",
    justifyContent: "space-between",
    paddingLeft: "14px",
    background: "transparent",
    color: "var(--s-text-primary)",
  },
  titlebarText: { color: "var(--s-text-primary)" },
  titlebarButton: {
    color: "var(--s-text-primary)",
    ":hover": { background: "var(--s-control-hover)", color: "var(--s-text-primary)" },
    ":active": { background: "var(--s-control-active)", color: "var(--s-text-primary)" },
  },
  brand: {
    display: "flex",
    alignItems: "baseline",
    gap: "8px",
  },
  brandTitle: {
    fontSize: "12px",
    fontWeight: 700,
    letterSpacing: "1.2px",
  },
  titlebarRight: {
    display: "flex",
    alignItems: "center",
  },
  connection: {
    display: "flex",
    alignItems: "center",
    gap: "6px",
    marginRight: "12px",
  },
  statusDot: {
    width: "8px",
    height: "8px",
    borderRadius: "50%",
  },
  controlButton: {
    minWidth: "46px",
    height: "36px",
    borderRadius: 0,
  },
  body: {
    display: "grid",
    gridTemplateColumns: "200px 1fr",
    minHeight: 0,
  },
  sidebarShell: {
    position: "relative",
    overflow: "hidden",
    // The rail runs under the floating title bar. The 36px clearance is a
    // non-scrolling spacer inside the shell, so a scrolled row can never slide
    // under the drag region.
    padding: "10px 0",
    borderRight: `1px solid ${tokens.colorNeutralStroke2}`,
    display: "flex",
    flexDirection: "column",
    minHeight: 0,
  },
  sidebarTopSpacer: {
    height: "36px",
    flexShrink: 0,
  },
  sidebarInner: {
    position: "relative",
    zIndex: 1,
    display: "flex",
    flexDirection: "column",
    gap: "6px",
    minHeight: 0,
    flex: 1,
    // The scrolling element; the horizontal padding keeps the widened selected
    // row inside its padding box, so no horizontal scrollbar appears.
    paddingInline: "10px",
    overflowY: "auto",
  },
  navTab: {
    position: "relative",
    minHeight: "40px",
    width: "100%",
    minWidth: 0,
    borderRadius: "10px",
    // The selected background is painted by the row's own `::before`; the row
    // itself grows and pushes its neighbours (see styles.css).
    "&[aria-selected='true']": {
      color: "var(--c-nav-item-active-text, var(--s-text-primary))",
      fontWeight: 700,
    },
  },
  sidebarFooter: {
    display: "flex",
    flexDirection: "column",
    gap: "6px",
    // No panel: the rail background runs straight through to the buttons.
    padding: "4px 2px 8px",
    background: "transparent",
  },
  navSpacer: {
    flex: 1,
  },
  contentWrap: {
    display: "flex",
    flexDirection: "column",
    minHeight: 0,
    // Non-scrolling spacer for the floating title bar.
    paddingTop: "36px",
  },
  content: {
    flex: 1,
    padding: "24px 28px",
    overflowY: "auto",
    minHeight: 0,
  },
  header: {
    display: "flex",
    gap: "16px",
    alignItems: "center",
    marginBottom: "18px",
  },
  avatar: {
    width: "64px",
    height: "64px",
    borderRadius: "50%",
    background: tokens.colorNeutralBackground3,
    display: "grid",
    placeItems: "center",
    fontSize: "24px",
    fontWeight: 600,
    overflow: "hidden",
    flexShrink: 0,
  },
  rankRow: {
    display: "grid",
    gridTemplateColumns: "repeat(auto-fit, minmax(220px, 1fr))",
    gap: "12px",
    marginBottom: "18px",
  },
  card: {
    padding: "14px 16px",
    borderRadius: "10px",
    background: tokens.colorNeutralBackground2,
    border: `1px solid ${tokens.colorNeutralStroke2}`,
    display: "flex",
    flexDirection: "column",
    gap: "4px",
  },
  sectionTitle: {
    margin: "8px 0 12px",
  },
  matchList: {
    display: "flex",
    flexDirection: "column",
    gap: "8px",
  },
  matchRow: {
    display: "grid",
    gridTemplateColumns: "40px 1fr auto",
    gap: "12px",
    alignItems: "center",
    padding: "10px 12px",
    borderRadius: "10px",
    background: tokens.colorNeutralBackground2,
    borderLeftWidth: "3px",
    borderLeftStyle: "solid",
    cursor: "pointer",
    width: "100%",
    textAlign: "left",
    color: "inherit",
    font: "inherit",
    borderTop: "none",
    borderRight: "none",
    borderBottom: "none",
  },
  toggleButton: {
    alignSelf: "flex-start",
    minWidth: "40px",
    minHeight: "40px",
  },
  actionsRow: {
    display: "flex",
    gap: "6px",
    alignItems: "center",
    justifyContent: "flex-start",
    paddingLeft: "2px",
    paddingBottom: "4px",
  },
  actionRound: {
    minWidth: "40px",
    width: "40px",
    height: "40px",
    // Ghost buttons: transparent, one faint border, secondary icon.
    background: "transparent !important",
    border: "1px solid var(--s-border-strong) !important",
    color: "var(--s-text-secondary) !important",
    ":hover": {
      background: "var(--s-bg-surface-soft) !important",
      color: "var(--s-text-secondary) !important",
    },
  },
  championIcon: {
    width: "40px",
    height: "40px",
    borderRadius: "6px",
    objectFit: "cover",
    background: tokens.colorNeutralBackground3,
  },
  kda: {
    fontVariantNumeric: "tabular-nums",
    fontWeight: 600,
  },
  muted: {
    color: tokens.colorNeutralForeground3,
  },
  sidebarCaption: {
    color: "var(--s-text-muted)",
    whiteSpace: "nowrap",
    overflow: "hidden",
    textOverflow: "ellipsis",
  },
  empty: {
    padding: "48px 12px",
    textAlign: "center",
    display: "grid",
    gap: "12px",
    justifyItems: "center",
  },
});

function connectionLabel(status: SessionStatus | null): string {
  if (!status) return "检测中";
  if (!status.connected) return "客户端未连接";
  return `已连接 · ${status.server || "未知区服"}`;
}

/** Sidebar navigation, in display order. */
const NAV_ITEMS: {
  value: SidebarNavId;
  label: string;
  icon: React.ReactElement;
}[] = [
  { value: "home", label: "首页", icon: <HomeRegular /> },
  { value: "search", label: "搜索信息", icon: <SearchRegular /> },
  { value: "gameinfo", label: "对局信息", icon: <GamesRegular /> },
  { value: "tft", label: "云顶之弈", icon: <PuzzlePieceRegular /> },
  { value: "opgg", label: "OP.GG", icon: <TrophyRegular /> },
  { value: "functions", label: "游戏功能", icon: <OptionsRegular /> },
  { value: "auxiliary", label: "辅助工具", icon: <WrenchRegular /> },
  { value: "loot", label: "战利品", icon: <ArchiveRegular /> },
  { value: "settings", label: "设置", icon: <SettingsRegular /> },
];





export default function App() {
  const styles = useStyles();
  const [config, setConfig] = useState<AppConfig | null>(null);
  const [status, setStatus] = useState<SessionStatus | null>(null);
  const [career, setCareer] = useState<HomeCareer | null>(null);
  const [icons, setIcons] = useState<Record<number, string>>({});
  const [profileIcon, setProfileIcon] = useState("");
  const [error, setError] = useState("");
  const [repairBusy, setRepairBusy] = useState(false);
  const [tab, setTab] = useState("home");
  const [connecting, setConnecting] = useState(false);
  const [collapsed, setCollapsed] = useState(false);
  const [searchRequest, setSearchRequest] = useState<SearchRequest | null>(
    null,
  );
  const [sidebarArt, setSidebarArt] = useState<SidebarArt | null>(null);
  const [reactNonce, setReactNonce] = useState(0);
  const searchNonce = useRef(0);
  const contentRef = useRef<HTMLDivElement | null>(null);
  const [sidebarInner, setSidebarInner] = useState<HTMLDivElement | null>(null);

  // Keep each tab at the top: the content area is the scroll container, so
  // switching from a scrolled page would otherwise open the next tab mid-page.
  useEffect(() => {
    contentRef.current?.scrollTo({ top: 0 });
  }, [tab]);

  const openSearch = useCallback(
    (request: { query: string; gameId?: number }) => {
      setSearchRequest({ ...request, nonce: ++searchNonce.current });
      setTab("search");
    },
    [],
  );

  const dark = usesDarkMode(config);
  // Without a configuration the cached skin keeps the first paint consistent.
  const skin = config ? resolveSkin(config) : cachedSkin();
  const showArt = config?.theme.showArt !== false;
  const ownQuery = useMemo(() => {
    if (!career) return "";
    const name = career.summoner.gameName ?? career.summoner.displayName ?? "";
    if (career.summoner.puuid) return career.summoner.puuid;
    return name
      ? `${name}${career.summoner.tagLine ? `#${career.summoner.tagLine}` : ""}`
      : "";
  }, [career]);
  const theme = useMemo(() => buildTheme(config), [config]);

  useEffect(() => {
    applySkin(skin);
  }, [skin]);

  // The animation switch follows the system preference unless the user chose
  // 「始终开启」. The resolved value is published on the root element, where the
  // stylesheet reads it, so the system setting itself is never modified.
  const [systemReduced, setSystemReduced] = useState(readSystemReduced);
  useEffect(() => subscribeSystemReduced(setSystemReduced), []);
  const motion = motionForConfig(config, systemReduced);
  useEffect(() => {
    applyMotion(motion);
  }, [motion]);
  // Cache the mode only once the configuration is known, so a launch that has
  // not read it yet cannot overwrite the stored choice with the default.
  useEffect(() => {
    if (!config) return;
    cacheAnimationMode(
      resolveAnimationMode(config.personalization.animationMode),
    );
  }, [config]);

  useEffect(() => {
    clearFirstPaintBackground();
  }, []);

  // Artwork is only fetched once the configuration is known, so a disabled
  // 「主题立绘」 never reads a file or builds a data URL.
  const artEnabled = config !== null && showArt;
  const [windowBgUrl, setWindowBgUrl] = useState<string | null>(null);

  // D v1: one whole-window backdrop per skin. Disabled 「主题立绘」 keeps the
  // layer off *and* never reads the file.
  useEffect(() => {
    if (!artEnabled) {
      setWindowBgUrl(null);
      return;
    }
    let disposed = false;
    void loadWindowBackground(skin).then((url) => {
      if (!disposed) setWindowBgUrl(url);
    });
    return () => {
      disposed = true;
    };
  }, [skin, artEnabled]);

  useEffect(() => {
    if (!artEnabled) {
      setSidebarArt(null);
      return;
    }
    let disposed = false;
    void loadSidebarArt(skin).then((art) => {
      if (!disposed) setSidebarArt(art);
    });
    return () => {
      disposed = true;
    };
  }, [skin, artEnabled]);

  const restUrl = useCallback(
    (id: SidebarNavId) =>
      artEnabled ? (sidebarArt?.nav[id]?.rest ?? null) : null,
    [artEnabled, sidebarArt],
  );
  const followerUrl = useCallback(
    (id: SidebarNavId) =>
      artEnabled ? (sidebarArt?.nav[id]?.follower ?? null) : null,
    [artEnabled, sidebarArt],
  );
  const navBackgroundUrl = useCallback(
    (id: SidebarNavId) =>
      artEnabled ? (sidebarArt?.nav[id]?.background ?? null) : null,
    [artEnabled, sidebarArt],
  );
  const navId = (SIDEBAR_NAV_IDS as readonly string[]).includes(tab)
    ? (tab as SidebarNavId)
    : "home";

  useEffect(() => {
    void applyZoom(config?.personalization.dpiScale);
  }, [config?.personalization.dpiScale]);

  useEffect(() => {
    let disposed = false;
    const unlisten = listen("config://changed", () => {
      void invoke<AppConfig>("config_get")
        .then((value) => {
          if (!disposed) setConfig(value);
        })
        .catch(() => undefined);
    }).catch(() => () => {});
    return () => {
      disposed = true;
      void unlisten.then((stop) => stop());
    };
  }, []);

  const refreshStatus = useCallback(async () => {
    try {
      const next = await invoke<SessionStatus>("session_status");
      setStatus(next);
      if (!next.connected) {
        setCareer(null);
      }
      setError("");
    } catch (cause) {
      setError(
        friendlyError(cause, "读取客户端状态失败，请稍后重试。"),
      );
    }
  }, []);

  const careerSeq = useRef(0);
  const refreshCareer = useCallback(async () => {
    const token = ++careerSeq.current;
    try {
      const data = await invoke<HomeCareer>("career_overview");
      if (token === careerSeq.current) setCareer(data);
    } catch (cause) {
      if (token === careerSeq.current) {
        setError(friendlyError(cause, "读取战绩失败，请稍后重试。"));
      }
    }
  }, []);

  const connect = useCallback(async () => {
    setConnecting(true);
    try {
      await invoke("session_connect", { pid: null });
      await refreshStatus();
    } catch (cause) {
      setError(
        friendlyError(cause, "连接或读取数据失败，请稍后重试。"),
      );
    } finally {
      setConnecting(false);
    }
  }, [refreshStatus]);

  const disconnect = useCallback(async () => {
    setConnecting(true);
    try {
      await invoke("session_disconnect");
      await refreshStatus();
    } catch (cause) {
      setError(friendlyError(cause, "断开连接失败，请稍后重试。"));
    } finally {
      setConnecting(false);
    }
  }, [refreshStatus]);

  useEffect(() => {
    let disposed = false;
    invoke<AppConfig>("config_get")
      .then((value) => {
        if (!disposed) setConfig(value);
      })
      .catch((cause) =>
        setError(
          friendlyError(cause, "读取配置失败，请稍后重试。"),
        ),
      );

    const unlisten = listen<SessionEventPayload>("session://event", (event) => {
      const payload = event.payload;
      if (payload.type === "connected") {
        void refreshStatus();
      } else if (payload.type === "disconnected") {
        setCareer(null);
        setStatus(null);
      } else if (payload.type === "error") {
        setError(
          friendlyError(
            payload.message,
            "客户端会话异常，请检查英雄联盟客户端。",
          ),
        );
      }
    }).catch(() => () => {});

    void refreshStatus();
    const timer = window.setInterval(() => void refreshStatus(), 5000);
    return () => {
      disposed = true;
      window.clearInterval(timer);
      void unlisten.then((stop) => stop());
    };
  }, [refreshStatus]);

  useEffect(() => {
    if (!status?.connected || tab !== "home") return;
    void refreshCareer();
    const timer = window.setInterval(() => void refreshCareer(), 60_000);
    return () => window.clearInterval(timer);
  }, [refreshCareer, status?.connected, tab]);

  useEffect(() => {
    if (!career) return;
    let disposed = false;
    for (const match of career.matches) {
      if (match.championId <= 0) continue;
      if (icons[match.championId]) continue;
      void invoke<string>("asset", {
        path: `/lol-game-data/assets/v1/champion-icons/${match.championId}.png`,
      })
        .then((url) => {
          if (!disposed) {
            setIcons((previous) => ({ ...previous, [match.championId]: url }));
          }
        })
        .catch(() => undefined);
    }
    return () => {
      disposed = true;
    };
  }, [career, icons]);

  useEffect(() => {
    const iconId = career?.summoner.profileIconId;
    if (!iconId) {
      setProfileIcon("");
      return;
    }
    let disposed = false;
    void invoke<string>("asset", {
      path: `/lol-game-data/assets/v1/profile-icons/${iconId}.jpg`,
    })
      .then((url) => {
        if (!disposed) setProfileIcon(url);
      })
      .catch(() => undefined);
    return () => {
      disposed = true;
    };
  }, [career?.summoner.profileIconId]);

  return (
    <FluentProvider theme={theme} style={{ height: "100%" }}>
      <div className={`${styles.root} ${dark ? "appRootDark" : "appRoot"}`}>
        {windowBgUrl ? (
          <div className="windowBg" aria-hidden="true">
            <img src={windowBgUrl} alt="" decoding="async" />
            <div className="windowBgScrim" />
          </div>
        ) : null}
        <div className={`${styles.titlebar} titlebarScrim`} data-tauri-drag-region>
          <div className={styles.brand}>
            <Text className={styles.brandTitle}>SERAPHINE</Text>
            <Caption1 className={styles.titlebarText}>Rust</Caption1>
          </div>
          <div className={styles.titlebarRight}>
            <div className={styles.connection}>
              <span
                className={styles.statusDot}
                style={{
                  background: status?.connected
                    ? tokens.colorPaletteGreenBackground3
                    : tokens.colorPaletteRedBackground3,
                }}
              />
              <Caption1 className={styles.titlebarText}>
                {connectionLabel(status)}
              </Caption1>
            </div>
            <Button
              appearance="subtle"
              className={`${styles.controlButton} ${styles.titlebarButton}`}
              style={{ color: "var(--s-text-primary)" }}
              icon={<SubtractRegular />}
              aria-label="最小化"
              onClick={() => void getCurrentWindow().minimize()}
            />
            <Button
              appearance="subtle"
              className={`${styles.controlButton} ${styles.titlebarButton}`}
              style={{ color: "var(--s-text-primary)" }}
              icon={<SquareRegular />}
              aria-label="最大化"
              onClick={() => void getCurrentWindow().toggleMaximize()}
            />
            <Button
              appearance="subtle"
              className={`${styles.controlButton} ${styles.titlebarButton}`}
              style={{ color: "var(--s-text-primary)" }}
              icon={<DismissRegular />}
              aria-label="关闭"
              onClick={() => void getCurrentWindow().close()}
            />
          </div>
        </div>

        <div
          className={`${styles.body} appBody`}
          style={{
            gridTemplateColumns: collapsed ? "64px 1fr" : "200px 1fr",
          }}
        >
          <nav
            className={`${styles.sidebarShell} sidebarShell`}
            data-collapsed={collapsed}
          >
            <div className={styles.sidebarTopSpacer} aria-hidden="true" />
            <SidebarBackground
              skin={skin}
              baseUrl={artEnabled ? (sidebarArt?.sidebarBackground ?? null) : null}
              navBackgroundUrl={navBackgroundUrl(navId)}
              navArtUrl={followerUrl(navId)}
              silhouetteUrl={restUrl(navId)}
            />
            <div
              className={`${styles.sidebarInner} sidebarInner`}
              ref={setSidebarInner}
            >
              <Button
                appearance="subtle"
                className={styles.toggleButton}
                icon={
                  collapsed ? <ChevronRightRegular /> : <ChevronLeftRegular />
                }
                aria-label={collapsed ? "展开导航" : "收起导航"}
                onClick={() => setCollapsed((value) => !value)}
              />
              <TabList
                vertical
                selectedValue={tab}
                onTabSelect={(_, data) => {
                  setTab(String(data.value));
                  setReactNonce((value) => value + 1);
                }}
              >
                {NAV_ITEMS.map((item) => (
                  <Tab
                    key={item.value}
                    value={item.value}
                    className={styles.navTab}
                    icon={collapsed ? undefined : item.icon}
                    title={item.label}
                    aria-label={collapsed ? item.label : undefined}
                  >
                    {collapsed ? undefined : item.label}
                    <span className="navChibiSlot" data-nav-chibi={item.value}>
                      <SidebarChibi
                        skin={skin}
                        navId={item.value}
                        url={restUrl(item.value)}
                        size={collapsed ? 30 : 32}
                      />
                    </span>
                  </Tab>
                ))}
              </TabList>
              <div className={styles.navSpacer} />
              <div className={`${styles.sidebarFooter} sidebarFooter`}>
                <Divider />
                <div
                  className={styles.actionsRow}
                  style={{ flexDirection: collapsed ? "column" : "row" }}
                >
                  <Button
                    appearance="transparent"
                    shape="circular"
                    className={styles.actionRound}
                    icon={<WrenchRegular />}
                    title="一键修复客户端（窗口 + 无限加载）"
                    aria-label="一键修复客户端（窗口 + 无限加载）"
                    disabled={repairBusy}
                    onClick={() => {
                      if (repairBusy) return;
                      setRepairBusy(true);
                      void invoke<{ launched?: boolean; playAgain?: string }>(
                        "repair_client",
                        {
                          operationId: crypto.randomUUID(),
                        },
                      )
                        .then((result) => {
                          if (result?.launched === false) {
                            const message =
                              result.playAgain === "ok"
                                ? "已返回大厅；窗口修复未启动（需要管理员权限）。"
                                : result.playAgain === "failed"
                                  ? "返回大厅失败；窗口修复未启动（需要管理员权限）。"
                                  : "当前阶段未执行返回大厅；窗口修复未启动（需要管理员权限）。";
                            setError(message);
                          }
                        })
                        .catch((cause) =>
                          setError(
                            friendlyError(cause, "操作失败，请稍后重试。"),
                          ),
                        )
                        .finally(() => setRepairBusy(false));
                    }}
                  />
                  <Button
                    appearance="transparent"
                    shape="circular"
                    className={styles.actionRound}
                    icon={<ArrowClockwiseRegular />}
                    title="重启客户端"
                    aria-label="重启客户端"
                    onClick={() => {
                      void invoke("write_lcu", {
                        operationId: crypto.randomUUID(),
                        method: "POST",
                        path: "/riotclient/kill-and-restart-ux",
                        data: null,
                      }).catch((cause) =>
                        setError(
                          friendlyError(cause, "操作失败，请稍后重试。"),
                        ),
                      );
                    }}
                  />
                </div>
                {!collapsed && (
                  <>
                    {status?.connected ? (
                      <>
                        <Caption1
                          className={styles.sidebarCaption}
                          title={`PID ${status.pid} · 事件 ${status.websocketReceived}`}
                        >
                          PID {status.pid} · 事件 {status.websocketReceived}
                        </Caption1>
                        <Caption1
                          className={styles.sidebarCaption}
                          title={`epoch ${status.epoch} · 重连 ${status.websocketReconnects}`}
                        >
                          epoch {status.epoch} · 重连 {status.websocketReconnects}
                        </Caption1>
                      </>
                    ) : (
                      <Caption1
                        className={styles.sidebarCaption}
                        title="等待英雄联盟客户端"
                      >
                        等待英雄联盟客户端
                      </Caption1>
                    )}
                  </>
                )}
              </div>
              <SidebarFollower
                container={sidebarInner}
                navId={navId}
                url={followerUrl(navId)}
                skin={skin}
                size={collapsed ? FOLLOWER_SIZE.collapsed : FOLLOWER_SIZE.expanded}
                reactNonce={reactNonce}
                layoutKey={collapsed ? "collapsed" : "expanded"}
              />
            </div>
          </nav>

          <main className={styles.contentWrap}>
            <div ref={contentRef} className={`${styles.content} appContent`}>
            {error && (
              <MessageBar intent="error" style={{ marginBottom: 16 }}>
                <MessageBarBody>{error}</MessageBarBody>
              </MessageBar>
            )}

            {tab === "home" && (
              <HomePage
                status={status}
                career={career}
                profileIcon={profileIcon}
                icons={icons}
                connecting={connecting}
                skin={skin}
                showArt={showArt}
                homeArtUrl={artEnabled ? (sidebarArt?.home ?? null) : null}
                homeArtPending={
                  config === null || (artEnabled && sidebarArt === null)
                }
                onConnect={() => void connect()}
                onDisconnect={() => void disconnect()}
                onOpenMatch={(gameId) => {
                  if (ownQuery) openSearch({ query: ownQuery, gameId });
                }}
              />
            )}

            <div style={{ display: tab === "search" ? undefined : "none" }}>
              <SearchPage
                connected={Boolean(status?.connected)}
                active={tab === "search"}
                request={searchRequest}
                onRequestHandled={() => setSearchRequest(null)}
              />
            </div>

            {tab === "gameinfo" && (
              <GameInfoPage
                connected={Boolean(status?.connected)}
                reserveGameInfo={Boolean(
                  config?.functions.enableReserveGameinfo,
                )}
                showTier={Boolean(config?.functions.showTierInGameInfo)}
                onOpenSearch={openSearch}
              />
            )}

            {tab === "tft" && (
              <TftPage
                connected={Boolean(status?.connected)}
                onOpenMatch={(gameId, puuid) => {
                  const query = puuid || ownQuery;
                  if (query) openSearch({ query, gameId });
                }}
              />
            )}

            {config && (
              <>
                <div style={{ display: tab === "functions" ? undefined : "none" }}>
                  <GameFunctionsPage config={config} onSaved={setConfig} />
                </div>
                <div style={{ display: tab === "settings" ? undefined : "none" }}>
                  <SettingsPage
                    config={config}
                    active={tab === "settings"}
                    onSaved={setConfig}
                  />
                </div>
              </>
            )}

            {tab === "opgg" && (
              <OpggPage
                connected={Boolean(status?.connected)}
                defaults={
                  config
                    ? {
                        region: config.functions.opggRegion,
                        tier: config.functions.opggTier,
                        position: config.functions.opggPosition,
                      }
                    : undefined
                }
              />
            )}

            {tab === "auxiliary" && (
              <AuxiliaryPage connected={Boolean(status?.connected)} />
            )}

            <div style={{ display: tab === "loot" ? undefined : "none" }}>
              <LootPage
                connected={Boolean(status?.connected)}
                active={tab === "loot"}
              />
            </div>

            </div>
          </main>
        </div>
      </div>
    </FluentProvider>
  );
}