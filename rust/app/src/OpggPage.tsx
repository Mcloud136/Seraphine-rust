import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { friendlyError } from "./errors";
import {
  Badge,
  Button,
  Caption1,
  Dropdown,
  MessageBar,
  MessageBarBody,
  Option,
  Spinner,
  Text,
  Title3,
  makeStyles,
  tokens,
} from "@fluentui/react-components";
import { ArrowClockwiseRegular } from "@fluentui/react-icons";
import { AssetImage, resetAssetFailures } from "./AssetImage";
import { augmentLabel, championLabel } from "./format";
import { useCatalogRefresh } from "./useCatalogRefresh";

interface OpggEntry {
  championId?: number;
  name?: string;
  position?: string;
  winRate?: number | null;
  pickRate?: number | null;
  banRate?: number | null;
  kda?: number | null;
  tier?: number | string | null;
  rank?: number | string | null;
}

interface TierPayload {
  data: Record<string, OpggEntry[]> | OpggEntry[];
  version?: string | null;
}

interface BuildRequest {
  region: string;
  mode: string;
  tier: string;
  championId: number;
  position: string;
  name: string;
}

interface OpggItemEntry {
  icons?: string[];
  play?: number;
  win?: number;
  pickRate?: number;
}

interface OpggPerk {
  primaryIcon?: string;
  secondaryIcon?: string;
  icons?: string[];
  pickRate?: number;
}

interface OpggBuild {
  summary?: OpggEntry;
  championSkills?: {
    order?: number[];
    play?: number;
    win?: number;
    pickRate?: number;
  } | null;
  items?: {
    boots?: OpggItemEntry[];
    startItems?: OpggItemEntry[];
    coreItems?: OpggItemEntry[];
    lastItems?: string[];
    prismItems?: OpggItemEntry[];
  };
  perks?: OpggPerk[];
  classicRunes?: { runes?: { icon?: string; name?: string; count?: number }[] }[];
  counters?: {
    strongAgainst?: { championId?: number; name?: string; winRate?: number }[];
    weakAgainst?: { championId?: number; name?: string; winRate?: number }[];
  };
  augments?: unknown[] | null;
  synergies?: {
    championId?: number;
    name?: string;
    win?: number;
    play?: number;
    pickRate?: number;
  }[];
}

interface OpggAugment {
  id?: number;
  name?: string;
  icon?: string;
  pickRate?: number;
  win?: number;
  play?: number;
}

interface BuildPayload {
  data: OpggBuild;
  version?: string | null;
  mode?: string;
  position?: string;
}

const REGIONS = [
  { value: "kr", label: "韩服" },
  { value: "global", label: "全球" },
];

const MODES = [
  { value: "ranked", label: "排位" },
  { value: "aram", label: "极地大乱斗" },
  { value: "arena", label: "斗魂竞技场" },
  { value: "urf", label: "无限火力" },
  { value: "nexus_blitz", label: "极限闪击" },
  { value: "classic", label: "匹配" },
];

const TIERS = [
  { value: "all", label: "全部段位" },
  { value: "ibsg", label: "铁铜银金" },
  { value: "gold_plus", label: "黄金+" },
  { value: "platinum_plus", label: "铂金+" },
  { value: "emerald_plus", label: "翡翠+" },
  { value: "diamond_plus", label: "钻石+" },
  { value: "master", label: "大师" },
  { value: "master_plus", label: "大师+" },
  { value: "grandmaster", label: "宗师+" },
  { value: "challenger", label: "王者" },
];

const POSITIONS = [
  { value: "TOP", label: "上单" },
  { value: "JUNGLE", label: "打野" },
  { value: "MID", label: "中单" },
  { value: "ADC", label: "下路" },
  { value: "SUPPORT", label: "辅助" },
];

const useStyles = makeStyles({
  page: { display: "flex", flexDirection: "column", gap: "12px" },
  header: {
    display: "flex",
    alignItems: "center",
    justifyContent: "space-between",
    gap: "12px",
  },
  controls: { display: "flex", gap: "8px", flexWrap: "wrap", alignItems: "center" },
  table: {
    display: "flex",
    flexDirection: "column",
    gap: "2px",
  },
  row: {
    display: "grid",
    // Rank, one hero cell (avatar with the name under it), four metrics and
    // the build button. The metrics may shrink, so a 520px popup still fits.
    gridTemplateColumns: "32px 84px repeat(4, minmax(54px, 1fr)) 56px",
    gap: "8px",
    alignItems: "center",
    padding: "6px 10px",
    borderRadius: "6px",
    background: tokens.colorNeutralBackground2,
    cursor: "pointer",
  },
  head: {
    background: "transparent",
    color: tokens.colorNeutralForeground3,
    cursor: "default",
  },
  build: {
    padding: "14px",
    borderRadius: "10px",
    background: tokens.colorNeutralBackground2,
    border: `1px solid ${tokens.colorNeutralStroke2}`,
    display: "flex",
    flexDirection: "column",
    gap: "10px",
  },
  buildHeader: {
    display: "flex",
    alignItems: "center",
    justifyContent: "space-between",
    gap: "8px",
  },
  section: { display: "flex", flexDirection: "column", gap: "4px" },
  icons: { display: "flex", gap: "3px", flexWrap: "wrap", alignItems: "center" },
  group: {
    display: "flex",
    flexDirection: "column",
    gap: "2px",
    padding: "6px 8px",
    borderRadius: "6px",
    background: tokens.colorNeutralBackground3,
  },
  name: { minWidth: 0 },
  heroCell: {
    display: "flex",
    flexDirection: "column",
    alignItems: "center",
    gap: "2px",
    minWidth: 0,
  },
  heroAvatar: { position: "relative", width: "40px", height: "40px" },
  tierBadge: {
    position: "absolute",
    right: "-4px",
    bottom: "-4px",
    minWidth: "16px",
    height: "16px",
    paddingInline: "3px",
    borderRadius: "8px",
    background: tokens.colorBrandBackground,
    color: tokens.colorNeutralForegroundOnBrand,
    fontSize: "10px",
    lineHeight: "16px",
    textAlign: "center",
  },
  heroName: {
    maxWidth: "100%",
    fontSize: "12px",
    lineHeight: "1.1",
    textAlign: "center",
    whiteSpace: "nowrap",
    overflow: "hidden",
    textOverflow: "ellipsis",
  },
  numeric: { textAlign: "right", fontVariantNumeric: "tabular-nums" },
  muted: { color: tokens.colorNeutralForeground3 },
  empty: {
    padding: "40px 12px",
    textAlign: "center",
    display: "grid",
    gap: "8px",
    justifyItems: "center",
  },
});

function percentText(value: number | null | undefined): string {
  if (value === null || value === undefined) return "-";
  const normalized = value > 0 && value <= 1 ? value * 100 : value;
  return `${normalized.toFixed(2)}%`;
}

function numberText(value: number | null | undefined, digits = 2): string {
  if (value === null || value === undefined) return "-";
  return value.toFixed(digits);
}

function tierText(value: number | string | null | undefined): string {
  if (value === null || value === undefined || value === "") return "";
  return String(value).toUpperCase();
}

function OpggIcon({ spec, size = 26 }: { spec?: string; size?: number }) {
  if (!spec) {
    return (
      <div
        style={{
          width: size,
          height: size,
          borderRadius: 6,
          background: "var(--s-bg-placeholder)",
          flexShrink: 0,
        }}
      />
    );
  }
  if (spec.startsWith("lcu:")) {
    return <AssetImage path={spec.slice(4)} size={size} radius={4} />;
  }
  if (spec.startsWith("http")) {
    return (
      <img
        src={spec}
        alt=""
        style={{ width: size, height: size, borderRadius: 6, flexShrink: 0 }}
      />
    );
  }
  return (
    <div
      style={{
        width: size,
        height: size,
        borderRadius: 6,
        background: "var(--s-bg-placeholder)",
        flexShrink: 0,
      }}
    />
  );
}

const SKILL_LABELS: Record<number, string> = {
  1: "Q",
  2: "W",
  3: "E",
  4: "R",
};

export default function OpggPage({
  connected,
  defaults,
}: {
  connected: boolean;
  defaults?: { region?: string; tier?: string; position?: string };
}) {
  const styles = useStyles();
  const [region, setRegion] = useState(defaults?.region || "kr");
  const [mode, setMode] = useState("ranked");
  const [tier, setTier] = useState(defaults?.tier || "emerald_plus");
  const [position, setPosition] = useState(defaults?.position || "ADC");
  const [payload, setPayload] = useState<TierPayload | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState("");
  const [build, setBuild] = useState<BuildPayload | null>(null);
  const [buildName, setBuildName] = useState("");
  const [buildLoading, setBuildLoading] = useState(false);
  const [buildError, setBuildError] = useState("");
  const [catalogEpoch, setCatalogEpoch] = useState(0);
  const lastBuild = useRef<BuildRequest | null>(null);
  const buildVisible = useRef(false);
  const loadToken = useRef(0);
  const buildToken = useRef(0);

  const load = useCallback(async () => {
    const token = ++loadToken.current;
    setLoading(true);
    setError("");
    try {
      const data = await invoke<TierPayload>("opgg_tier_list", {
        region,
        mode,
        tier,
      });
      if (token !== loadToken.current) return;
      setPayload(data);
    } catch (cause) {
      if (token !== loadToken.current) return;
      setPayload(null);
      setError(
        friendlyError(cause, "加载 OP.GG 数据失败，请稍后重试。"),
      );
    } finally {
      if (token === loadToken.current) setLoading(false);
    }
  }, [region, mode, tier]);

  useEffect(() => {
    if (!connected) return;
    void load();
  }, [connected, load]);

  // Switching filters invalidates any open build detail; catalog refreshes
  // (catalogEpoch) intentionally do not trigger this reset.
  useEffect(() => {
    buildToken.current += 1;
    lastBuild.current = null;
    buildVisible.current = false;
    setBuild(null);
    setBuildError("");
    setBuildLoading(false);
  }, [region, mode, tier, position]);

  const entries = useMemo(() => {
    if (!payload) return [];
    if (Array.isArray(payload.data)) return payload.data;
    return payload.data[position] ?? [];
  }, [payload, position]);

  const fetchBuild = useCallback(
    async (request: BuildRequest, showSpinner: boolean) => {
      const token = ++buildToken.current;
      if (showSpinner) {
        setBuildLoading(true);
        setBuildError("");
      }
      setBuildName(request.name);
      try {
        const result = await invoke<BuildPayload>("opgg_champion_build", {
          region: request.region,
          mode: request.mode,
          tier: request.tier,
          championId: request.championId,
          position: request.mode === "ranked" ? request.position : "none",
        });
        if (token !== buildToken.current) return;
        buildVisible.current = true;
        setBuild(result);
        setBuildError("");
      } catch (cause) {
        if (token !== buildToken.current) return;
        const message =
          !showSpinner && buildVisible.current
            ? "刷新出装失败，正在显示上次结果"
            : "获取出装数据失败，请稍后重试。";
        setBuildError(friendlyError(cause, message));
        if (showSpinner) {
          buildVisible.current = false;
          lastBuild.current = null;
          setBuild(null);
        }
      } finally {
        if (token === buildToken.current) setBuildLoading(false);
      }
    },
    [],
  );

  async function openBuild(entry: OpggEntry) {
    if (!entry.championId) return;
    const request: BuildRequest = {
      region,
      mode,
      tier,
      championId: entry.championId,
      position,
      name: championLabel(entry.name),
    };
    lastBuild.current = request;
    await fetchBuild(request, true);
  }

  // The backend replaces the OP.GG service before emitting catalog://refreshed,
  // so reloading here resolves previously unresolved names/markers.
  const reloadAfterCatalog = useCallback(async () => {
    resetAssetFailures();
    setCatalogEpoch((value) => value + 1);
    await load();
    const request = lastBuild.current;
    if (!request) return;
    await fetchBuild(request, false);
  }, [fetchBuild, load]);

  useCatalogRefresh(reloadAfterCatalog);

  return (
    <div className={styles.page}>
      <div className={styles.header}>
        <Title3>OP.GG 榜单</Title3>
        <Button
          appearance="subtle"
          icon={<ArrowClockwiseRegular />}
          disabled={loading || !connected}
          onClick={() => void load()}
        >
          刷新
        </Button>
      </div>

      <div className={styles.controls}>
        <Dropdown
          aria-label="区服"
          value={REGIONS.find((item) => item.value === region)?.label ?? region}
          selectedOptions={[region]}
          onOptionSelect={(_, data) => setRegion(data.optionValue ?? "kr")}
        >
          {REGIONS.map((item) => (
            <Option key={item.value} value={item.value}>
              {item.label}
            </Option>
          ))}
        </Dropdown>
        <Dropdown
          aria-label="模式"
          value={MODES.find((item) => item.value === mode)?.label ?? mode}
          selectedOptions={[mode]}
          onOptionSelect={(_, data) => setMode(data.optionValue ?? "ranked")}
        >
          {MODES.map((item) => (
            <Option key={item.value} value={item.value}>
              {item.label}
            </Option>
          ))}
        </Dropdown>
        <Dropdown
          aria-label="段位"
          value={TIERS.find((item) => item.value === tier)?.label ?? tier}
          selectedOptions={[tier]}
          onOptionSelect={(_, data) => setTier(data.optionValue ?? "all")}
        >
          {TIERS.map((item) => (
            <Option key={item.value} value={item.value}>
              {item.label}
            </Option>
          ))}
        </Dropdown>
        {mode === "ranked" && (
          <Dropdown
            aria-label="位置"
            value={
              POSITIONS.find((item) => item.value === position)?.label ?? position
            }
            selectedOptions={[position]}
            onOptionSelect={(_, data) => setPosition(data.optionValue ?? "ADC")}
          >
            {POSITIONS.map((item) => (
              <Option key={item.value} value={item.value}>
                {item.label}
              </Option>
            ))}
          </Dropdown>
        )}
        {payload?.version && (
          <Caption1 className={styles.muted}>数据版本 {payload.version}</Caption1>
        )}
      </div>

      {error && (
        <MessageBar intent="error">
          <MessageBarBody>
            <div style={{ display: "flex", alignItems: "center", gap: 12 }}>
              <span>{error}</span>
              <Button size="small" onClick={() => void load()}>
                重试
              </Button>
            </div>
          </MessageBarBody>
        </MessageBar>
      )}

      {buildLoading && <Spinner label={`读取 ${buildName} 出装…`} />}
      {buildError && (
        <MessageBar intent="error">
          <MessageBarBody>{buildError}</MessageBarBody>
        </MessageBar>
      )}
      {build && !buildLoading && (
        <div className={styles.build}>
          <div className={styles.buildHeader}>
            <div>
              <Text weight="semibold" size={400}>
                {championLabel(build.data.summary?.name ?? buildName)}
              </Text>
              {build.data.summary && (
                <Caption1 className={styles.muted}>
                  {" "}
                  · 胜率 {percentText(build.data.summary.winRate)} · 选取率{" "}
                  {percentText(build.data.summary.pickRate)} · Ban率{" "}
                  {percentText(build.data.summary.banRate)}
                </Caption1>
              )}
            </div>
            <Button
              appearance="subtle"
              onClick={() => {
                buildToken.current += 1;
                lastBuild.current = null;
                buildVisible.current = false;
                setBuild(null);
                setBuildError("");
                setBuildLoading(false);
              }}
            >
              收起
            </Button>
          </div>

          {build.data.items && (
            <div className={styles.section}>
              <Caption1 className={styles.muted}>装备路线</Caption1>
              {(
                [
                  ["鞋子", build.data.items.boots],
                  ["起始装", build.data.items.startItems],
                  ["核心装", build.data.items.coreItems],
                  ["棱彩", build.data.items.prismItems],
                ] as [string, OpggItemEntry[] | undefined][]
              )
                .filter(([, items]) => items && items.length > 0)
                .map(([label, items]) => (
                  <div className={styles.group} key={`${label}-${catalogEpoch}`}>
                    <Caption1 className={styles.muted}>{label}</Caption1>
                    {items!.slice(0, 3).map((item, index) => (
                      <div
                        className={styles.icons}
                        key={`${label}-${index}-${catalogEpoch}`}
                      >
                        {(item.icons ?? []).map((icon, iconIndex) => (
                          <OpggIcon
                            key={`${label}-${index}-${iconIndex}-${catalogEpoch}`}
                            spec={icon}
                          />
                        ))}
                        <Caption1 className={styles.muted}>
                          选取 {percentText(item.pickRate)}
                        </Caption1>
                      </div>
                    ))}
                  </div>
                ))}
              {build.data.items.lastItems &&
                build.data.items.lastItems.length > 0 && (
                  <div className={styles.icons}>
                    <Caption1 className={styles.muted}>后期装</Caption1>
                    {build.data.items.lastItems.map((icon, index) => (
                      <OpggIcon
                        key={`last-${index}-${catalogEpoch}`}
                        spec={icon}
                        size={24}
                      />
                    ))}
                  </div>
                )}
            </div>
          )}

          {build.data.perks && build.data.perks.length > 0 && (
            <div className={styles.section}>
              <Caption1 className={styles.muted}>符文</Caption1>
              <div className={styles.icons}>
                <OpggIcon
                  key={`perk-primary-${catalogEpoch}`}
                  spec={build.data.perks[0].primaryIcon}
                  size={30}
                />
                <OpggIcon
                  key={`perk-secondary-${catalogEpoch}`}
                  spec={build.data.perks[0].secondaryIcon}
                  size={24}
                />
                {(build.data.perks[0].icons ?? []).map((icon, index) => (
                  <OpggIcon
                    key={`perk-${index}-${catalogEpoch}`}
                    spec={icon}
                    size={22}
                  />
                ))}
                <Caption1 className={styles.muted}>
                  选取 {percentText(build.data.perks[0].pickRate)}
                </Caption1>
              </div>
            </div>
          )}

          {build.data.classicRunes?.[0]?.runes &&
            build.data.classicRunes[0].runes.length > 0 && (
              <div className={styles.section}>
                <Caption1 className={styles.muted}>经典符文</Caption1>
                <div className={styles.icons}>
                  {build.data.classicRunes[0].runes.map((rune, index) => (
                    <OpggIcon
                      key={`classic-${index}-${catalogEpoch}`}
                      spec={rune.icon}
                      size={24}
                    />
                  ))}
                </div>
              </div>
            )}

          {build.data.championSkills?.order &&
            build.data.championSkills.order.length > 0 && (
              <div className={styles.section}>
                <Caption1 className={styles.muted}>技能顺序</Caption1>
                <div className={styles.icons}>
                  {build.data.championSkills.order.map((skill, index) => (
                    <Badge key={`skill-${index}`} appearance="tint" color="informative">
                      {SKILL_LABELS[skill] ?? skill}
                    </Badge>
                  ))}
                </div>
              </div>
            )}

          {build.data.counters && (
            <div className={styles.section}>
              <Caption1 className={styles.muted}>克制关系</Caption1>
              <div className={styles.icons}>
                {(build.data.counters.strongAgainst ?? []).slice(0, 6).map((counter) => (
                  <div
                    key={`strong-${counter.championId}-${catalogEpoch}`}
                    title={championLabel(counter.name)}
                  >
                    <AssetImage
                      path={
                        counter.championId
                          ? `/lol-game-data/assets/v1/champion-icons/${counter.championId}.png`
                          : undefined
                      }
                      size={26}
                    />
                  </div>
                ))}
              </div>
              <div className={styles.icons}>
                {(build.data.counters.weakAgainst ?? []).slice(0, 6).map((counter) => (
                  <div
                    key={`weak-${counter.championId}-${catalogEpoch}`}
                    title={championLabel(counter.name)}
                  >
                    <AssetImage
                      path={
                        counter.championId
                          ? `/lol-game-data/assets/v1/champion-icons/${counter.championId}.png`
                          : undefined
                      }
                      size={26}
                    />
                  </div>
                ))}
              </div>
            </div>
          )}

          {Array.isArray(build.data.augments) && build.data.augments.length > 0 && (
            <div className={styles.section}>
              <Caption1 className={styles.muted}>强化符文</Caption1>
              {(
                build.data.augments as OpggAugment[][]
              ).map((group, groupIndex) => (
                <div className={styles.icons} key={`augment-group-${groupIndex}-${catalogEpoch}`}>
                  {group.slice(0, 4).map((augment) => (
                    <div key={`augment-${groupIndex}-${augment.id}`}>
                      <OpggIcon spec={augment.icon} size={26} />
                      <Caption1 className={styles.muted}>
                        {augmentLabel(augment.name)}
                      </Caption1>
                    </div>
                  ))}
                </div>
              ))}
            </div>
          )}

          {build.data.synergies && build.data.synergies.length > 0 && (
            <div className={styles.section}>
              <Caption1 className={styles.muted}>协同英雄</Caption1>
              <div className={styles.icons}>
                {build.data.synergies.slice(0, 8).map((synergy) => (
                  <div
                    key={`synergy-${synergy.championId}-${catalogEpoch}`}
                    title={championLabel(synergy.name)}
                    style={{ textAlign: "center" }}
                  >
                    <AssetImage
                      path={
                        synergy.championId
                          ? `/lol-game-data/assets/v1/champion-icons/${synergy.championId}.png`
                          : undefined
                      }
                      size={26}
                    />
                    <Caption1 className={styles.muted}>
                      {synergy.pickRate
                        ? percentText(synergy.pickRate)
                        : ""}
                    </Caption1>
                  </div>
                ))}
              </div>
            </div>
          )}
        </div>
      )}

      {!connected && (
        <div className={styles.empty}>
          <Title3>等待英雄联盟客户端</Title3>
        </div>
      )}
      {loading && <Spinner label="读取 OP.GG 数据…" />}

      {!loading && connected && entries.length > 0 && (
        <div className={styles.table}>
          <div className={`${styles.row} ${styles.head}`}>
            <span>#</span>
            <span style={{ textAlign: "center" }}>英雄</span>
            <span className={styles.numeric}>胜率</span>
            <span className={styles.numeric}>选取率</span>
            <span className={styles.numeric}>Ban率</span>
            <span className={styles.numeric}>KDA</span>
            <span />
          </div>
          {entries.map((entry, index) => (
            <div
              className={styles.row}
              key={`${entry.championId}-${index}-${catalogEpoch}`}
              onClick={() => void openBuild(entry)}
            >
              <Caption1>{String(entry.rank ?? index + 1)}</Caption1>
              <div className={styles.heroCell}>
                <div className={styles.heroAvatar}>
                  <AssetImage
                    path={
                      entry.championId
                        ? `/lol-game-data/assets/v1/champion-icons/${entry.championId}.png`
                        : undefined
                    }
                    size={40}
                    radius={8}
                  />
                  {entry.tier && (
                    <span className={styles.tierBadge}>{tierText(entry.tier)}</span>
                  )}
                </div>
                <span className={styles.heroName} title={championLabel(entry.name)}>
                  {championLabel(entry.name)}
                </span>
              </div>
              <span className={styles.numeric}>{percentText(entry.winRate)}</span>
              <span className={styles.numeric}>
                {percentText(entry.pickRate)}
              </span>
              <span className={styles.numeric}>{percentText(entry.banRate)}</span>
              <span className={styles.numeric}>{numberText(entry.kda)}</span>
              <Button
                size="small"
                appearance="subtle"
                onClick={(event) => {
                  event.stopPropagation();
                  void openBuild(entry);
                }}
              >
                出装
              </Button>
            </div>
          ))}
        </div>
      )}

      {!loading && connected && entries.length === 0 && !error && (
        <div className={styles.empty}>
          <Caption1 className={styles.muted}>当前筛选没有数据。</Caption1>
        </div>
      )}
    </div>
  );
}