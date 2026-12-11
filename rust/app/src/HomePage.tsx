import { useEffect, useState } from "react";
import { Badge, Button, Caption1, Spinner, Subtitle1, Title3 } from "@fluentui/react-components";
import { makeStyles, tokens } from "@fluentui/react-components";
import { EmptyArt } from "./emptyArt";
import { ThemeArt } from "./ThemeArt";
import { loadThemeArt } from "./themeArtLoader";
import { formatDuration, formatTime, rankText, winRate } from "./format";
import type { SkinId } from "./theme";

export interface HomeSummoner {
  gameName?: string;
  tagLine?: string;
  displayName?: string;
  summonerLevel?: number;
  profileIconId?: number;
  puuid?: string;
}

export interface HomeRankedEntry {
  tier?: string;
  division?: string;
  leaguePoints?: number;
  wins?: number;
  losses?: number;
}

export interface HomeMatch {
  gameId: number;
  queueId: number;
  queueName: string;
  gameMode: string;
  gameCreation: number;
  gameDuration: number;
  championId: number;
  championName: string;
  win: boolean;
  kills: number;
  deaths: number;
  assists: number;
}

export interface HomeCareer {
  summoner: HomeSummoner;
  ranked: { queueMap?: Record<string, HomeRankedEntry> } | null;
  matches: HomeMatch[];
}

export interface HomeStatus {
  connected: boolean;
  pid: number;
  server: string;
  epoch: number;
  websocketReceived: number;
}

/**
 * Home illustration, in priority order: the curated home row art (already
 * resolved by the sidebar, so it costs no extra read) → the cached hero image
 * → the abstract placeholder. A disabled 「主题立绘」 never reads a file and
 * never builds a data URL.
 *
 * `pending` is true while the curated index is still being resolved. The hero
 * fallback waits for it, so a skin that has curated art never reads the hero
 * file and never flashes it before the curated picture arrives.
 */
function useHomeArt(
  skin: SkinId,
  enabled: boolean,
  curatedUrl: string | null,
  pending: boolean,
): string | undefined {
  const [heroUrl, setHeroUrl] = useState<string | undefined>(undefined);
  useEffect(() => {
    if (!enabled || curatedUrl || pending) {
      setHeroUrl(undefined);
      return;
    }
    let disposed = false;
    void loadThemeArt(skin, "hero").then((value) => {
      if (!disposed) setHeroUrl(value);
    });
    return () => {
      disposed = true;
    };
  }, [skin, enabled, curatedUrl, pending]);
  return curatedUrl ?? heroUrl;
}

const useStyles = makeStyles({
  page: { display: "flex", flexDirection: "column", gap: "16px" },
  card: {
    padding: "16px 18px",
    borderRadius: "var(--c-card-radius)",
    background: "var(--s-surface-glass)",
    backdropFilter: "blur(10px)",
    border: "1px solid var(--s-border)",
    boxShadow: "var(--s-shadow-card)",
    display: "flex",
    flexDirection: "column",
    gap: "10px",
  },
  connectRow: { display: "flex", alignItems: "center", gap: "16px", flexWrap: "wrap" },
  head: { display: "flex", alignItems: "center", gap: "12px" },
  rows: {
    display: "grid",
    gridTemplateColumns: "auto 1fr",
    gap: "6px 18px",
    fontVariantNumeric: "tabular-nums",
  },
  label: { color: "var(--s-text-secondary)" },
  muted: { color: "var(--s-text-secondary)" },
  actions: { display: "flex", gap: "8px", justifyContent: "flex-end", flexWrap: "wrap" },
  summonerRow: { display: "flex", alignItems: "center", gap: "16px" },
  avatar: {
    width: "64px",
    height: "64px",
    borderRadius: "50%",
    background: "var(--s-bg-placeholder)",
    display: "grid",
    placeItems: "center",
    fontSize: "24px",
    fontWeight: 600,
    overflow: "hidden",
    flexShrink: 0,
    border: "1px solid var(--s-border-strong)",
  },
  tags: { display: "flex", gap: "8px", flexWrap: "wrap", marginTop: "6px" },
  tag: {
    height: "22px",
    padding: "0 10px",
    borderRadius: "999px",
    border: "1px solid var(--s-border-strong)",
    background: "var(--s-bg-surface-soft)",
    color: "var(--s-text-secondary)",
    fontSize: "12px",
    display: "inline-flex",
    alignItems: "center",
  },
  rankRow: { display: "grid", gridTemplateColumns: "repeat(auto-fit, minmax(240px, 1fr))", gap: "14px" },
  rankHead: { display: "flex", alignItems: "center", justifyContent: "space-between" },
  progress: {
    height: "6px",
    borderRadius: "999px",
    background: "var(--s-progress-track)",
    overflow: "hidden",
  },
  progressFill: {
    height: "100%",
    borderRadius: "999px",
    background: "var(--s-progress-fill)",
  },
  matchList: { display: "flex", flexDirection: "column", gap: "8px" },
  matchRow: {
    display: "grid",
    gridTemplateColumns: "40px 1fr auto",
    gap: "12px",
    alignItems: "center",
    padding: "10px 12px",
    borderRadius: "10px",
    background: "var(--s-bg-surface-soft)",
    borderLeftWidth: "3px",
    borderLeftStyle: "solid",
    borderTop: "none",
    borderRight: "none",
    borderBottom: "none",
    cursor: "pointer",
    width: "100%",
    textAlign: "left",
    color: "inherit",
    font: "inherit",
    minHeight: "44px",
  },
  championIcon: {
    width: "40px",
    height: "40px",
    borderRadius: "10px",
    objectFit: "cover",
    background: "var(--s-bg-placeholder)",
  },
  kda: { fontVariantNumeric: "tabular-nums", fontWeight: 600 },
  empty: {
    padding: "32px 12px",
    textAlign: "center",
    display: "grid",
    gap: "10px",
    justifyItems: "center",
  },
  hero: { display: "flex", alignItems: "center", gap: "12px" },
});

export default function HomePage({
  status,
  career,
  profileIcon,
  icons,
  connecting,
  skin,
  showArt,
  homeArtUrl = null,
  homeArtPending = false,
  onConnect,
  onDisconnect,
  onOpenMatch,
}: {
  status: HomeStatus | null;
  career: HomeCareer | null;
  profileIcon: string;
  icons: Record<number, string>;
  connecting: boolean;
  skin: SkinId;
  showArt: boolean;
  /** Curated home row art, already loaded by the sidebar; `null` when absent or disabled. */
  homeArtUrl?: string | null;
  /** True while the curated index is still being resolved. */
  homeArtPending?: boolean;
  onConnect: () => void;
  onDisconnect: () => void;
  onOpenMatch: (gameId: number) => void;
}) {
  const styles = useStyles();
  const connected = Boolean(status?.connected);
  const solo = career?.ranked?.queueMap?.RANKED_SOLO_5x5;
  const flex = career?.ranked?.queueMap?.RANKED_FLEX_5x5 ?? career?.ranked?.queueMap?.RANKED_FLEX_SR;
  const summonerName =
    career?.summoner.gameName ?? career?.summoner.displayName ?? "未获取召唤师";
  const artUrl = useHomeArt(skin, showArt, homeArtUrl, homeArtPending);

  return (
    <div className={styles.page}>
      <section className={`${styles.card} homeConnectCard`}>
        {artUrl ? (
          <div className="homeAmbient" aria-hidden="true">
            <img
              className="homeAmbientArt"
              src={artUrl}
              alt=""
              decoding="async"
            />
            <div className="homeAmbientScrim" />
          </div>
        ) : null}
        <div className={`${styles.connectRow} homeConnectRow`}>
        <div style={{ flex: 1, minWidth: 0 }}>
          <div className={styles.head}>
            <Title3>客户端连接</Title3>
          </div>
          <div className={styles.rows}>
            <Caption1 className={styles.label}>进程 PID</Caption1>
            <Caption1>{connected ? status?.pid : "-"}</Caption1>
            <Caption1 className={styles.label}>事件</Caption1>
            <Caption1>{connected ? status?.websocketReceived : "-"}</Caption1>
            <Caption1 className={styles.label}>状态</Caption1>
            <Caption1>
              {connected ? `已连接 · ${status?.server || "未知区服"}` : "客户端未连接"}
            </Caption1>
          </div>
        </div>
        <div className="homeHeroSlot">
          <ThemeArt
            skin={skin}
            kind="hero"
            enabled={showArt}
            url={artUrl}
            managed
            width="100%"
            height="100%"
            radius={0}
            label="主题立绘"
            placeholder={<EmptyArt kind="disconnected" size={96} />}
          />
        </div>
        <div className={styles.actions}>
          <Button
            appearance="primary"
            disabled={connecting}
            onClick={onConnect}
          >
            {connecting ? "连接中…" : connected ? "重新连接" : "立即连接"}
          </Button>
          <Button
            appearance="secondary"
            disabled={!connected || connecting}
            onClick={onDisconnect}
          >
            断开连接
          </Button>
        </div>
        </div>
      </section>

      {!connected && (
        <section className={styles.card}>
          <div className={styles.empty}>
            <EmptyArt kind="disconnected" />
            <Title3>等待英雄联盟客户端</Title3>
            <Caption1 className={styles.muted}>
              启动客户端后会自动连接；也可以手动重试。
            </Caption1>
          </div>
        </section>
      )}

      {connected && !career && (
        <section className={styles.card}>
          <div className={styles.empty}>
            <Spinner label="读取召唤师数据…" />
          </div>
        </section>
      )}

      {connected && career && (
        <>
          <section className={styles.card}>
            <div className={styles.summonerRow}>
            <div className={styles.avatar}>
              {profileIcon ? (
                <img
                  src={profileIcon}
                  alt={summonerName}
                  style={{ width: "100%", height: "100%", objectFit: "cover" }}
                />
              ) : (
                summonerName.slice(0, 1)
              )}
            </div>
            <div style={{ flex: 1, minWidth: 0 }}>
              <Title3>{summonerName}</Title3>
              <div className={styles.tags}>
                {career.summoner.tagLine && (
                  <span className={styles.tag}>#{career.summoner.tagLine}</span>
                )}
                <span className={styles.tag}>
                  等级 {career.summoner.summonerLevel ?? "-"}
                </span>
                <span className={styles.tag}>
                  {rankText(solo)} · {rankText(flex)}
                </span>
              </div>
            </div>
            </div>
          </section>

          <section className={styles.rankRow}>
            {[
              { label: "单双排", entry: solo },
              { label: "灵活组排", entry: flex },
            ].map(({ label, entry }) => (
              <div className={styles.card} key={label}>
                <div className={styles.rankHead}>
                  <Caption1 className={styles.muted}>{label}</Caption1>
                  <Caption1 className={styles.muted}>
                    {entry ? winRate(entry) : "本赛季暂无数据"}
                  </Caption1>
                </div>
                <Subtitle1>{rankText(entry)}</Subtitle1>
                {entry && (
                  <>
                    <Caption1>{entry.leaguePoints ?? 0} LP</Caption1>
                    <div className={styles.progress}>
                      <div
                        className={styles.progressFill}
                        style={{
                          width: `${Math.min(100, Math.max(0, entry.leaguePoints ?? 0))}%`,
                        }}
                      />
                    </div>
                  </>
                )}
              </div>
            ))}
          </section>

          <section className={styles.card}>
            <div className={styles.head}>
              <Subtitle1>最近对局</Subtitle1>
              <Caption1 className={styles.muted}>
                {career.matches.length} 场 ·{" "}
                {career.matches.filter((match) => match.win).length} 胜
              </Caption1>
            </div>
            {career.matches.length === 0 ? (
              <div className={styles.empty}>
                <EmptyArt kind="noMatches" />
                <Caption1 className={styles.muted}>暂无对局记录</Caption1>
              </div>
            ) : (
              <div className={styles.matchList}>
                {career.matches.map((match) => (
                  <button
                    type="button"
                    key={match.gameId}
                    className={styles.matchRow}
                    title="在搜索中查看这一局"
                    onClick={() => onOpenMatch(match.gameId)}
                    style={{
                      borderLeftColor: match.win
                        ? tokens.colorPaletteGreenBorder1
                        : tokens.colorPaletteRedBorder1,
                    }}
                  >
                    {icons[match.championId] ? (
                      <img
                        className={styles.championIcon}
                        src={icons[match.championId]}
                        alt={match.championName}
                      />
                    ) : (
                      <div className={styles.championIcon} />
                    )}
                    <div>
                      <span style={{ fontWeight: 600 }}>{match.championName}</span>
                      <Caption1 className={styles.muted}>
                        {" "}
                        · {match.queueName} · {formatTime(match.gameCreation)}
                      </Caption1>
                      <div>
                        <Caption1 className={styles.muted}>
                          {formatDuration(match.gameDuration)}
                        </Caption1>
                      </div>
                    </div>
                    <div style={{ textAlign: "right" }}>
                      <Badge appearance="tint" color={match.win ? "success" : "danger"}>
                        {match.win ? "胜利" : "失败"}
                      </Badge>
                      <div className={styles.kda}>
                        {match.kills} / {match.deaths} / {match.assists}
                      </div>
                    </div>
                  </button>
                ))}
              </div>
            )}
          </section>
        </>
      )}
    </div>
  );
}
