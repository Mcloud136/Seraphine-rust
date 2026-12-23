import { useCallback, useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import {
  Button,
  Caption1,
  Checkbox,
  Dialog,
  DialogActions,
  DialogBody,
  DialogContent,
  DialogSurface,
  DialogTitle,
  Field,
  Input,
  MessageBar,
  MessageBarBody,
  ProgressBar,
  Spinner,
  Title3,
  makeStyles,
  tokens,
} from "@fluentui/react-components";
import { AssetImage } from "./AssetImage";
import {
  WALLET_META,
  currencyLabel,
  executionSpecs,
  filterShardIds,
  firstIconPath,
  knownLootName,
  lootTypeLabel,
  progressStateLabel,
  recipeTypeLabel,
  rerollFamilySummary,
  type ValueDirection,
} from "./lootHelpers";
import { friendlyError } from "./errors";
import type {
  CraftPlan,
  LootBatchResult,
  LootCraftSpec,
  LootItemView,
  LootOverview,
  LootProgressEvent,
  LootRecipes,
  LootWallet,
  PlanItem,
  RecipeView,
} from "./lootTypes";

type FilterKey = "all" | "shard" | "actionable" | "material" | "permanent" | "owned";
type BatchKind = "disenchant" | "open" | "reroll";

const MAX_BATCH_ITEMS = 50;
const MAX_ITEM_REPEAT = 50;

const FILTERS: { value: FilterKey; label: string }[] = [
  { value: "all", label: "全部" },
  { value: "shard", label: "可分解碎片" },
  { value: "actionable", label: "仅可操作" },
  { value: "material", label: "材料" },
  { value: "permanent", label: "永久物" },
  { value: "owned", label: "已拥有" },
];

const MATERIAL_TYPES = new Set(["MATERIAL", "CURRENCY", "BOOST"]);
const PERMANENT_TYPES = new Set([
  "CHAMPION",
  "SKIN",
  "WARDSKIN",
  "EMOTE",
  "STATSTONE",
  "SUMMONERICON",
  "COMPANION",
  "NEXUS_FINISHER",
]);

function isActionable(item: LootItemView): boolean {
  return (
    item.disenchantEligible || item.openEligible || item.rerollEligible
  );
}

/** Upper bound of one item's repeat, depending on the action kind. */
function maxRepeatFor(item: LootItemView, kind: BatchKind): number {
  if (kind === "disenchant") return Math.min(item.count, MAX_ITEM_REPEAT);
  return 1;
}

const useStyles = makeStyles({
  page: { display: "flex", flexDirection: "column", gap: "12px", minWidth: 0 },
  wallet: {
    display: "grid",
    gridTemplateColumns: "repeat(auto-fit, minmax(150px, 1fr))",
    gap: "10px",
  },
  walletCard: {
    padding: "10px 12px",
    borderRadius: "10px",
    background: "var(--s-surface-glass)",
    backdropFilter: "blur(10px)",
    border: `1px solid ${tokens.colorNeutralStroke2}`,
    display: "flex",
    alignItems: "center",
    gap: "10px",
    minWidth: 0,
  },
  walletIcon: { flexShrink: 0 },
  walletText: { display: "flex", flexDirection: "column", gap: "2px", minWidth: 0 },
  toolbar: {
    display: "flex",
    flexWrap: "wrap",
    gap: "8px",
    alignItems: "center",
  },
  list: {
    display: "grid",
    // Three compact cards per row at the supported window widths (960px leaves
    // about 690px for the content area → ~226px per card). Narrow viewports
    // collapse to a single column so the 368px layout never overflows.
    gridTemplateColumns: "repeat(3, minmax(0, 1fr))",
    gap: "8px",
    "@media (max-width: 760px)": {
      gridTemplateColumns: "minmax(0, 1fr)",
    },
  },
  card: {
    borderRadius: "10px",
    background: "var(--s-surface-glass)",
    backdropFilter: "blur(10px)",
    border: `1px solid ${tokens.colorNeutralStroke2}`,
    padding: "8px 10px",
    display: "flex",
    gap: "8px",
    alignItems: "flex-start",
    minWidth: 0,
  },
  body: { display: "flex", flexDirection: "column", gap: "1px", minWidth: 0, flex: 1 },
  nameRow: { display: "flex", gap: "4px", alignItems: "center", minWidth: 0 },
  name: { fontWeight: 600, overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap", flex: 1 },
  meta: { color: tokens.colorNeutralForeground3, fontSize: "12px" },
  chipsRow: {
    display: "flex",
    flexWrap: "wrap",
    gap: "4px",
    marginTop: "2px",
    alignItems: "center",
  },
  recipeButton: {
    marginLeft: "auto",
    paddingInline: "6px",
    minWidth: 0,
    height: "22px",
    fontSize: "12px",
    color: tokens.colorNeutralForeground3,
  },
  cardCheckbox: { minWidth: 0, paddingLeft: 0, marginLeft: 0 },
  chip: {
    fontSize: "11px",
    padding: "1px 6px",
    borderRadius: "999px",
    background: "var(--s-accent-soft)",
    color: tokens.colorNeutralForeground1,
    whiteSpace: "nowrap",
  },
  previewRow: {
    borderBottom: `1px solid ${tokens.colorNeutralStroke2}`,
    paddingBottom: "6px",
  },
  rerollReward: {
    display: "flex",
    flexWrap: "wrap",
    gap: "8px",
    padding: "10px 12px",
    borderRadius: "10px",
    background: "var(--s-accent-soft)",
    border: `1px solid ${tokens.colorNeutralStroke2}`,
  },
  rerollRewardItem: {
    display: "flex",
    alignItems: "center",
    gap: "6px",
    fontWeight: 600,
  },
  rerollFamily: {
    display: "flex",
    flexDirection: "column",
    gap: "6px",
  },
  rewardList: {
    display: "flex",
    flexWrap: "wrap",
    gap: "6px",
  },
  rewardChip: {
    display: "flex",
    alignItems: "center",
    gap: "6px",
    padding: "4px 8px 4px 4px",
    borderRadius: "8px",
    background: "var(--s-surface-glass)",
    border: `1px solid ${tokens.colorNeutralStroke2}`,
    fontWeight: 600,
    fontSize: "12px",
  },
  rerollList: {
    maxHeight: "240px",
    overflowY: "auto",
    display: "flex",
    flexDirection: "column",
    gap: "4px",
    paddingRight: "4px",
  },
  rerollRow: {
    display: "flex",
    alignItems: "center",
    gap: "8px",
    padding: "4px 6px",
    borderRadius: "8px",
    background: "var(--s-surface-glass)",
    border: `1px solid ${tokens.colorNeutralStroke2}`,
    minWidth: 0,
  },
  rerollRowName: { flex: 1, minWidth: 0, fontWeight: 600, overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" },
  rerollGroup: {
    fontSize: "11px",
    padding: "1px 6px",
    borderRadius: "999px",
    background: "var(--s-accent-soft)",
    color: tokens.colorNeutralForeground1,
    whiteSpace: "nowrap",
  },
  stack: { display: "flex", flexDirection: "column", gap: "10px" },
  dialogSurface: { maxWidth: "640px", width: "92vw" },
});

function itemShortName(item: LootItemView): string {
  return item.name || knownLootName(item.lootId) || lootTypeLabel(item.type);
}

/** Currencies and keys are shown in the wallet strip above the list. */
function isListedItem(item: LootItemView): boolean {
  return item.type !== "CURRENCY" && item.lootId !== "MATERIAL_key";
}

function isOwnedSuggestion(item: LootItemView): boolean {
  return item.redeemableStatus === "ALREADY_OWNED" && item.disenchantEligible;
}

function displayName(
  lootName: string,
  itemById: (id: string) => LootItemView | undefined,
): string {
  const known = knownLootName(lootName);
  if (known) return known;
  const item = itemById(lootName);
  if (item) return itemShortName(item);
  return "物品";
}

export default function LootPage({
  connected,
  active = true,
}: {
  connected: boolean;
  active?: boolean;
}) {
  const styles = useStyles();
  const [overview, setOverview] = useState<LootOverview | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState("");
  const [filter, setFilter] = useState<FilterKey>("all");
  const [query, setQuery] = useState("");
  const [selected, setSelected] = useState<Record<string, number>>({});
  const [exitBlocked, setExitBlocked] = useState("");
  const [recipes, setRecipes] = useState<Record<string, LootRecipes | null>>({});
  const [iconIndex, setIconIndex] = useState<Record<string, number>>({});
  const [recipesOpen, setRecipesOpen] = useState<Record<string, boolean>>({});
  const [valueThreshold, setValueThreshold] = useState<number>(600);
  const [valueDirection, setValueDirection] = useState<ValueDirection>("ge");
  const [filterHero, setFilterHero] = useState(false);
  const [filterSkin, setFilterSkin] = useState(false);
  const [filterHint, setFilterHint] = useState("");
  const executing = useRef(false);
  const [dialog, setDialog] = useState<{
    kind: BatchKind;
    loading: boolean;
    plan: CraftPlan | null;
    error: string;
    confirmed: boolean;
    ack: boolean;
    lockedPlan: CraftPlan | null;
    batchId: string;
    busy: boolean;
    result: LootBatchResult | null;
    progress: LootProgressEvent | null;
    stopping: boolean;
    /** Item metadata captured when the dialog opens, so names/icons stay
     * visible after a refresh removes the consumed shards from the live
     * overview. */
    snapshot: Record<string, LootItemView>;
  } | null>(null);
  const previewSeq = useRef(0);

  const load = useCallback(async () => {
    if (!connected) return;
    setLoading(true);
    setError("");
    try {
      const data = await invoke<LootOverview>("loot_overview");
      setOverview(data);
      const byId = new Map(data.items.filter(isListedItem).map((item) => [item.lootId, item]));
      setSelected((current) => {
        const next: Record<string, number> = {};
        for (const [id, repeat] of Object.entries(current)) {
          const item = byId.get(id);
          if (!item || item.count <= 0) continue;
          next[id] = Math.max(1, Math.min(item.count, repeat));
        }
        return next;
      });
    } catch (cause) {
      setError(friendlyError(cause, "读取战利品失败，请稍后重试。"));
    } finally {
      setLoading(false);
    }
  }, [connected]);

  useEffect(() => {
    if (connected && active) void load();
  }, [connected, active, load]);

  useEffect(() => {
    const unlisten = listen<LootProgressEvent>("loot://progress", (event) => {
      setDialog((current) =>
        current ? { ...current, progress: event.payload } : current,
      );
    }).catch(() => () => {});
    const unlistenBlocked = listen<string>("loot://exit-blocked", (event) => {
      setExitBlocked(event.payload || "战利品批次正在执行，完成当前项后会自动停止。");
    }).catch(() => () => {});
    return () => {
      void unlisten.then((stop) => stop());
      void unlistenBlocked.then((stop) => stop());
    };
  }, []);

  const items = (overview?.items ?? []).filter(isListedItem);
  const selectedIds = Object.keys(selected);
  const itemById = (id: string) => items.find((entry) => entry.lootId === id);
  // The dialog keeps its own view of the items captured when it opened, so a
  // background refresh after execution (which removes the consumed shards)
  // cannot blank out preview rows.
  const dialogItemById = (id: string) =>
    itemById(id) ?? dialog?.snapshot[id];
  const disenchantSelected = selectedIds.some((id) => itemById(id)?.disenchantEligible);
  const openSelected = selectedIds
    .map((id) => itemById(id))
    .filter((item): item is LootItemView => Boolean(item?.openEligible));

  const toggle = (item: LootItemView, checked: boolean) => {
    setSelected((current) => {
      const next = { ...current };
      if (checked) {
        if (Object.keys(next).length >= MAX_BATCH_ITEMS) {
          setError(`单批最多 ${MAX_BATCH_ITEMS} 项，请先取消部分选择。`);
          return current;
        }
        next[item.lootId] = Math.max(1, Math.min(item.count, MAX_ITEM_REPEAT, next[item.lootId] ?? 1));
      } else {
        delete next[item.lootId];
      }
      return next;
    });
  };

  const setRepeat = (item: LootItemView, value: number) => {
    const clamped = Math.max(1, Math.min(item.count, MAX_ITEM_REPEAT, Math.floor(value || 1)));
    setSelected((current) => ({ ...current, [item.lootId]: clamped }));
  };

  const toggleRecipes = async (item: LootItemView) => {
    const open = !recipesOpen[item.lootId];
    setRecipesOpen((current) => ({ ...current, [item.lootId]: open }));
    if (!open || recipes[item.lootId] !== undefined) return;
    try {
      const data = await invoke<LootRecipes>("loot_recipes", { lootId: item.lootId });
      setRecipes((current) => ({ ...current, [item.lootId]: data }));
    } catch (cause) {
      setRecipes((current) => ({ ...current, [item.lootId]: null }));
      setError(friendlyError(cause, "读取配方失败，请稍后重试。"));
    }
  };

  const filtered = items.filter((item) => {
    const q = query.trim().toLowerCase();
    if (
      q &&
      !item.lootId.toLowerCase().includes(q) &&
      !item.name.toLowerCase().includes(q) &&
      !itemShortName(item).toLowerCase().includes(q)
    ) {
      return false;
    }
    switch (filter) {
      case "all":
        return true;
      case "shard":
        return item.disenchantEligible;
      case "actionable":
        return isActionable(item);
      case "material":
        return MATERIAL_TYPES.has(item.type);
      case "permanent":
        return PERMANENT_TYPES.has(item.type);
      case "owned":
        return isOwnedSuggestion(item);
    }
  });

  const startPreview = (kind: BatchKind, specs: LootCraftSpec[]) => {
    if (specs.length === 0) return;
    if (specs.length > MAX_BATCH_ITEMS) {
      setError(`单批最多 ${MAX_BATCH_ITEMS} 项，请减少选择后重试。`);
      return;
    }
    setExitBlocked("");
    setError("");
    const snapshot: Record<string, LootItemView> = {};
    for (const item of overview?.items ?? []) {
      snapshot[item.lootId] = item;
    }
    setDialog({
      kind,
      loading: true,
      plan: null,
      error: "",
      confirmed: false,
      ack: false,
      lockedPlan: null,
      batchId: "",
      busy: false,
      result: null,
      progress: null,
      stopping: false,
      snapshot,
    });
    const seq = ++previewSeq.current;
    void invoke<CraftPlan>("loot_preview_craft", { kind, items: specs })
      .then((plan) => {
        if (seq !== previewSeq.current) return;
        setDialog((current) =>
          current ? { ...current, loading: false, plan } : current,
        );
      })
      .catch((cause) => {
        if (seq !== previewSeq.current) return;
        setDialog((current) =>
          current
            ? { ...current, loading: false, error: friendlyError(cause, "预览失败，请稍后重试。") }
            : current,
        );
      });
  };

  const openDialog = (kind: BatchKind) => {
    const specs: LootCraftSpec[] = [];
    for (const id of selectedIds) {
      const item = itemById(id);
      if (!item) continue;
      if (kind === "disenchant" && item.disenchantEligible) {
        specs.push({ lootId: item.lootId, repeat: Math.min(item.count, selected[id] ?? 1) });
      } else if (kind === "open" && item.openEligible) {
        specs.push({ lootId: item.lootId, repeat: 1 });
      }
    }
    if (kind === "reroll") {
      // Reroll consumes exactly three shards of the same family per craft:
      // group the selected reroll-eligible shards by type and keep complete
      // groups of three (cheapest first).
      const families = new Map<string, LootItemView[]>();
      for (const item of selectedIds
        .map((id) => itemById(id))
        .filter((item): item is LootItemView => Boolean(item?.rerollEligible))) {
        const list = families.get(item.type) ?? [];
        list.push(item);
        families.set(item.type, list);
      }
      for (const list of families.values()) {
        const sorted = list.sort(
          (a, b) =>
            a.disenchantValue - b.disenchantValue ||
            a.lootId.localeCompare(b.lootId),
        );
        const usable = sorted.slice(0, sorted.length - (sorted.length % 3));
        for (const item of usable) {
          specs.push({ lootId: item.lootId, repeat: 1 });
        }
      }
      if (specs.length === 0) {
        setError("三合一需要至少选中 3 个同类型的可重随碎片。");
        return;
      }
    }
    startPreview(kind, specs);
  };

  /** One-click opening: everything the overview detected as OPEN-eligible. */
  const openAllChests = () => {
    const specs: LootCraftSpec[] = items
      .filter((item) => item.openEligible && item.count > 0 && !quarantined.has(item.lootId))
      .slice(0, MAX_BATCH_ITEMS)
      .map((item) => ({ lootId: item.lootId, repeat: 1 }));
    if (specs.length === 0) return;
    startPreview("open", specs);
  };

  /**
   * Applies the value + type filter to the selection. The value condition
   * uses an inclusive comparison (>= or <=) and the hero/skin checkboxes are
   * applied on top of it; when neither type is checked both shard families
   * are included. Only disenchant-eligible shards participate (permanent
   * champions/skins are never auto-selected). The same selection feeds the
   * disenchant preview and the 三合一 grouping.
   */
  const applyFilter = (
    direction: ValueDirection = valueDirection,
    hero: boolean = filterHero,
    skin: boolean = filterSkin,
  ) => {
    const threshold = Math.max(0, Math.floor(valueThreshold));
    const active = new Set(overview?.quarantined ?? []);
    const ids = filterShardIds(items, threshold, direction, hero, skin, active);
    const next: Record<string, number> = {};
    for (const id of ids) {
      next[id] = 1;
    }
    setSelected(next);
    const op = direction === "ge" ? "≥" : "≤";
    const scope = !hero && !skin ? "英雄与皮肤碎片" : [hero ? "英雄碎片" : "", skin ? "皮肤碎片" : ""].filter(Boolean).join("、");
    setFilterHint(
      `已勾选分解价值 ${op} ${threshold} 的${scope}（${ids.length} 项），可自行增减后预览确认。`,
    );
  };

  const chooseDirection = (direction: ValueDirection) => {
    setValueDirection(direction);
    applyFilter(direction, filterHero, filterSkin);
  };

  const closeDialog = () => {
    previewSeq.current += 1;
    setDialog(null);
  };

  const confirmAndExecute = () => {
    if (executing.current) return;
    if (!dialog?.plan || !dialog.plan.canExecute || !dialog.confirmed) return;
    if ((dialog.plan.highRisk || dialog.plan.totalValue >= 10000) && !dialog.ack) return;
    if (dialog.plan.items.length > MAX_BATCH_ITEMS) return;
    executing.current = true;
    const lockedPlan = dialog.plan;
    const batchId = crypto.randomUUID();
    setExitBlocked("");
    setDialog((current) =>
      current ? { ...current, lockedPlan, batchId, busy: true, error: "" } : current,
    );
    void invoke<LootBatchResult>("loot_craft_batch", {
      batchId,
      kind: lockedPlan.batchKind,
      items: executionSpecs(lockedPlan),
      planHash: lockedPlan.planHash,
    })
      .then((result) => {
        executing.current = false;
        setDialog((current) =>
          current ? { ...current, busy: false, result } : current,
        );
        void load();
      })
      .catch((cause) => {
        executing.current = false;
        const stale = String(cause).includes("LOOT_STALE_PREVIEW");
        setDialog((current) => {
          if (!current) return current;
          if (stale) {
            // The locked plan no longer matches live state: drop its
            // confirmation and re-open a fresh preview for the same selection.
            return {
              ...current,
              busy: false,
              error: friendlyError(cause, "预览已过期，已重新获取预览，请重新确认。"),
              plan: null,
              confirmed: false,
              ack: false,
              lockedPlan: null,
              batchId: "",
              loading: true,
            };
          }
          return { ...current, busy: false, error: friendlyError(cause, "执行失败，请稍后重试。") };
        });
        if (stale) {
          const specs: LootCraftSpec[] = executionSpecs(lockedPlan);
          const seq = ++previewSeq.current;
          void invoke<CraftPlan>("loot_preview_craft", { kind: lockedPlan.batchKind, items: specs })
            .then((plan) => {
              if (seq !== previewSeq.current) return;
              setDialog((current) =>
                current ? { ...current, loading: false, plan } : current,
              );
            })
            .catch((cause2) => {
              if (seq !== previewSeq.current) return;
              setDialog((current) =>
                current
                  ? { ...current, loading: false, error: friendlyError(cause2, "预览失败，请稍后重试。") }
                  : current,
              );
            });
        }
        void load();
      });
  };

  const stopBatch = () => {
    if (!dialog?.batchId) return;
    setDialog((current) => (current ? { ...current, stopping: true } : current));
    void invoke<boolean>("loot_stop_batch", { batchId: dialog.batchId })
      .then((accepted) => {
        if (!accepted) {
          setDialog((current) =>
            current ? { ...current, stopping: false, error: "批次已结束或无法停止，请稍候查看结果。" } : current,
          );
        }
      })
      .catch((cause) => {
        setDialog((current) =>
          current
            ? { ...current, stopping: false, error: friendlyError(cause, "停止请求失败，请稍后重试。") }
            : current,
        );
      });
  };

  const wallet: LootWallet = overview?.wallet ?? { champion: 0, cosmetic: 0, mythic: 0, key: 0 };
  const quarantined = new Set(overview?.quarantined ?? []);

  return (
    <div className={styles.page}>
      <div className={styles.toolbar}>
        <Title3>战利品</Title3>
        <Button
          size="small"
          appearance="secondary"
          disabled={loading || !connected}
          onClick={() => void load()}
        >
          刷新
        </Button>
        {loading && <Spinner size="tiny" label="读取中" />}
      </div>

      {!connected && (
        <MessageBar intent="warning">
          <MessageBarBody>请先连接英雄联盟客户端，连接后即可查看战利品。</MessageBarBody>
        </MessageBar>
      )}
      {error && (
        <MessageBar intent="error">
          <MessageBarBody>{error}</MessageBarBody>
        </MessageBar>
      )}
      {exitBlocked && (
        <MessageBar intent="warning">
          <MessageBarBody>{exitBlocked}</MessageBarBody>
        </MessageBar>
      )}
      {overview && overview.enabled === false && (
        <MessageBar intent="warning">
          <MessageBarBody>
            客户端当前未启用战利品功能（/lol-loot/v1/enabled 为 false），暂不能执行合成或分解。
          </MessageBarBody>
        </MessageBar>
      )}
      {overview && overview.warnings.length > 0 && (
        <MessageBar intent="warning">
          <MessageBarBody>{overview.warnings.join("；")}</MessageBarBody>
        </MessageBar>
      )}

      {overview && (
        <div className={styles.wallet}>
          {WALLET_META.map((entry) => {
            const item = overview.items.find((candidate) => candidate.lootId === entry.lootId);
            const icon =
              item?.iconPaths?.[0] ??
              item?.tilePath ??
              entry.fallbackIcon;
            const balance =
              entry.lootId === "CURRENCY_champion"
                ? wallet.champion
                : entry.lootId === "CURRENCY_cosmetic"
                  ? wallet.cosmetic
                  : entry.lootId === "MATERIAL_key"
                    ? wallet.key
                    : wallet.mythic;
            return (
              <div key={entry.lootId} className={styles.walletCard} title={entry.label}>
                <AssetImage
                  path={icon}
                  size={36}
                  radius={8}
                  title={entry.label}
                />
                <div className={styles.walletText}>
                  <Caption1 className={styles.meta}>{entry.label}</Caption1>
                  <strong>{balance.toLocaleString()}</strong>
                </div>
              </div>
            );
          })}
        </div>
      )}

      <div className={styles.toolbar}>
        {FILTERS.map((entry) => (
          <Button
            key={entry.value}
            size="small"
            appearance={filter === entry.value ? "primary" : "secondary"}
            onClick={() => setFilter(entry.value)}
          >
            {entry.label}
          </Button>
        ))}
        <Input
          size="small"
          placeholder="搜索战利品名称"
          value={query}
          onChange={(_, data) => setQuery(data.value)}
          style={{ maxWidth: "220px" }}
        />
      </div>

      <div className={styles.toolbar}>
        <Caption1 className={styles.meta}>按分解价值筛选：</Caption1>
        <Button
          size="small"
          appearance={valueDirection === "ge" ? "primary" : "secondary"}
          onClick={() => chooseDirection("ge")}
        >
          大于等于
        </Button>
        <Button
          size="small"
          appearance={valueDirection === "le" ? "primary" : "secondary"}
          onClick={() => chooseDirection("le")}
        >
          小于等于
        </Button>
        <span className="lootQuantityInput">
          <Input
            size="small"
            type="number"
            min={0}
            value={String(valueThreshold)}
            onChange={(_, data) => setValueThreshold(Number(data.value) || 0)}
            style={{ width: "110px" }}
          />
        </span>
        <Checkbox
          checked={filterHero}
          onChange={(_, data) => {
            const next = data.checked === true;
            setFilterHero(next);
            applyFilter(valueDirection, next, filterSkin);
          }}
          label="英雄碎片"
        />
        <Checkbox
          checked={filterSkin}
          onChange={(_, data) => {
            const next = data.checked === true;
            setFilterSkin(next);
            applyFilter(valueDirection, filterHero, next);
          }}
          label="皮肤碎片"
        />
        {filterHint && <Caption1 className={styles.meta}>{filterHint}</Caption1>}
      </div>

      <div className={styles.toolbar}>
        <Button
          size="small"
          disabled={!disenchantSelected}
          onClick={() => openDialog("disenchant")}
        >
          分解所选（{selectedIds.filter((id) => itemById(id)?.disenchantEligible).length} 项）
        </Button>
        <Button
          size="small"
          disabled={!selectedIds.some((id) => itemById(id)?.rerollEligible)}
          onClick={() => openDialog("reroll")}
        >
          三合一
        </Button>
        <Button
          size="small"
          appearance="secondary"
          disabled={!overview || openSelected.length === 0}
          onClick={() => openDialog("open")}
        >
          开启所选（{openSelected.length} 项）
        </Button>
        <Button
          size="small"
          appearance="secondary"
          disabled={
            !overview ||
            !overview.items.some(
              (item) => item.openEligible && item.count > 0 && !quarantined.has(item.lootId),
            )
          }
          onClick={openAllChests}
        >
          一键开启
        </Button>
        {selectedIds.length > 0 && (
          <Button size="small" appearance="subtle" onClick={() => setSelected({})}>
            清空选择
          </Button>
        )}
        <Caption1 className={styles.meta}>
          切换筛选不会改变已勾选项目；分解、三合一与开启分开执行，同一批次只包含同一种操作。
        </Caption1>
      </div>

      <div className={styles.list}>
        {filtered.map((item) => {
          const checked = selected[item.lootId] !== undefined;
          const iconPaths = item.iconPaths ?? [];
          const iconPosition = iconIndex[item.lootId] ?? 0;
          const icon = iconPaths[iconPosition] ?? firstIconPath(item);
          const actions: string[] = [];
          if (item.disenchantEligible) {
            actions.push(`分解 +${item.disenchantValue} ${currencyLabel(item.disenchantLootName)}`);
          }
          if (item.openEligible) {
            actions.push("可开启");
          }
          if (item.rerollEligible) {
            actions.push("可三合一");
          }
          const unavailableReasons = item.disenchantEligible ? [] : item.disenchantReasons;
          return (
            <div key={item.lootId} className={styles.card}>
              <AssetImage
                path={icon}
                size={44}
                radius={6}
                title={itemShortName(item)}
                onError={() => {
                  setIconIndex((current) => {
                    if ((current[item.lootId] ?? 0) >= iconPaths.length - 1) return current;
                    return { ...current, [item.lootId]: (current[item.lootId] ?? 0) + 1 };
                  });
                }}
              />
              <div className={styles.body}>
                <div className={styles.nameRow}>
                  <Checkbox
                    className={styles.cardCheckbox}
                    checked={checked}
                    disabled={item.count === 0 || quarantined.has(item.lootId) || !isActionable(item)}
                    onChange={(_, data) => toggle(item, data.checked === true)}
                  />
                  <span className={styles.name} title={lootTypeLabel(item.type)}>
                    {itemShortName(item)}
                  </span>
                  <Caption1 className={styles.meta}>×{item.count}</Caption1>
                </div>
                <Caption1 className={styles.meta}>
                  {lootTypeLabel(item.type)}
                  {item.disenchantEligible && item.disenchantValue > 0
                    ? ` · 分解价值 ${item.disenchantValue}`
                    : ""}
                  {item.redeemableStatus === "ALREADY_OWNED" ? " · 已拥有" : ""}
                </Caption1>
                {checked && item.disenchantEligible && (
                  <Field label={`执行数量（最多 ${maxRepeatFor(item, "disenchant")}）`}>
                    <span className="lootQuantityInput">
                      <Input
                        size="small"
                        type="number"
                        min={1}
                        max={maxRepeatFor(item, "disenchant")}
                        value={String(selected[item.lootId])}
                        onChange={(_, data) => setRepeat(item, Number(data.value))}
                      />
                    </span>
                  </Field>
                )}
                <div className={styles.chipsRow}>
                  {actions.map((action) => (
                    <span key={action} className={styles.chip}>
                      {action}
                    </span>
                  ))}
                  {actions.length === 0 && (
                    <Caption1 className={styles.meta}>
                      {unavailableReasons[0] ?? "不支持该物品"}
                    </Caption1>
                  )}
                  <Button
                    className={styles.recipeButton}
                    size="small"
                    appearance="subtle"
                    onClick={() => void toggleRecipes(item)}
                  >
                    {recipesOpen[item.lootId] ? "收起配方" : "查看配方"}
                  </Button>
                </div>
                {quarantined.has(item.lootId) && (
                  <Caption1 className={styles.meta}>
                    上次操作结果未知，隔离中，请稍后刷新核对。
                  </Caption1>
                )}
                {recipesOpen[item.lootId] && (
                  <div className={styles.stack}>
                    {recipes[item.lootId] === undefined ? (
                      <Spinner size="tiny" label="读取配方中" />
                    ) : recipes[item.lootId] === null ? (
                      <Caption1 className={styles.meta}>读取配方失败，请稍后重试。</Caption1>
                    ) : recipes[item.lootId]!.recipes.length === 0 ? (
                      <Caption1 className={styles.meta}>该物品没有可用配方。</Caption1>
                    ) : (
                      recipes[item.lootId]!.recipes.map((recipe: RecipeView) => (
                        <Caption1 key={recipe.recipeName} className={styles.meta}>
                          {recipeTypeLabel(recipe.type)}
                          {recipe.supported
                            ? `：可用（${
                                recipe.supportedKind === "disenchant"
                                  ? "分解"
                                  : recipe.supportedKind === "open"
                                    ? "开启"
                                    : "三合一"
                              }）`
                            : `：${recipe.reasons[0] ?? "请在客户端操作"}`}
                        </Caption1>
                      ))
                    )}
                  </div>
                )}
              </div>
            </div>
          );
        })}
        {!loading && overview && filtered.length === 0 && (
          <Caption1 className={styles.meta}>没有匹配的战利品。</Caption1>
        )}
      </div>

      {dialog && (
        <Dialog
          open
          onOpenChange={(_, data) => {
            if (!data.open && !dialog.busy) closeDialog();
          }}
        >
          <DialogSurface className={styles.dialogSurface}>
            <DialogBody>
              <DialogTitle>
                {dialog.kind === "disenchant"
                  ? "批量分解预览"
                  : dialog.kind === "open"
                    ? "开启预览"
                    : "三合一预览"}
              </DialogTitle>
              <DialogContent>
                {dialog.loading && <Spinner label="正在核对实时库存与配方…" />}
                {dialog.error && (
                  <MessageBar intent="error">
                    <MessageBarBody>{dialog.error}</MessageBarBody>
                  </MessageBar>
                )}
                {!dialog.loading && dialog.plan && (
                  <div className={styles.stack}>
                    {dialog.kind === "reroll" ? (
                      <>
                        {rerollFamilySummary(dialog.plan).map((family) => (
                          <div key={family.kind} className={styles.rerollFamily}>
                            <div className={styles.rerollReward}>
                              <span className={styles.rerollRewardItem}>
                                消耗 {family.shardLabel} ×{family.shardCount} →{" "}
                                {family.rewardLabel} ×{family.rewardCount}
                              </span>
                            </div>
                            <div className={styles.rerollList}>
                              {family.lootIds.map((lootId, index) => {
                                const item = dialogItemById(lootId);
                                const name = item
                                  ? itemShortName(item)
                                  : knownLootName(lootId) ?? "碎片";
                                return (
                                  <div
                                    key={`${lootId}-${index}`}
                                    className={styles.rerollRow}
                                  >
                                    <AssetImage
                                      path={item ? firstIconPath(item) : undefined}
                                      size={28}
                                      radius={5}
                                      title={name}
                                    />
                                    <span className={styles.rerollRowName} title={name}>
                                      {name}
                                    </span>
                                    <Caption1 className={styles.meta}>×1</Caption1>
                                  </div>
                                );
                              })}
                            </div>
                          </div>
                        ))}
                      </>
                    ) : (
                      dialog.plan.items.map((item: PlanItem, index) => (
                        <div key={`${item.lootId}-${index}`} className={styles.previewRow}>
                          <strong>{dialogItemById(item.lootId) ? itemShortName(dialogItemById(item.lootId)!) : knownLootName(item.lootId) ?? "物品"}</strong>{" "}
                          × {item.repeat}
                          <Caption1 style={{ display: "block", color: tokens.colorNeutralForeground3 }}>
                            消耗：
                            {item.consume
                              .map((entry) => `${displayName(entry.lootName, dialogItemById)} ×${entry.quantity * item.repeat}`)
                              .join("，")}
                            {item.produce.length > 0
                              ? `；产出：${item.produce
                                  .map(
                                    (entry) =>
                                      `${displayName(entry.lootName, dialogItemById)} ×${entry.quantity * item.repeat}`,
                                  )
                                  .join("，")}`
                              : dialog.kind === "open"
                                ? "；产出：开启后随机获得"
                                : ""}
                          </Caption1>
                        </div>
                      ))
                    )}
                    {dialog.plan.totalProduce.length > 0 && (
                      <div>
                        <strong>预计合计产出：</strong>
                        {dialog.plan.totalProduce
                          .map((entry) => `${currencyLabel(entry.lootName)} +${entry.quantity}`)
                          .join("，")}
                      </div>
                    )}
                    {dialog.plan.rejected.length > 0 && (
                      <MessageBar intent="error">
                        <MessageBarBody>
                          以下项目无法执行：
                          {dialog.plan.rejected
                            .map((entry) => `${entry.lootId ? (dialogItemById(entry.lootId) ? itemShortName(dialogItemById(entry.lootId)!) : knownLootName(entry.lootId) ?? dialogItemById(entry.lootId)?.name ?? "物品") : "批次"}（${entry.reason}）`)
                            .join("；")}
                        </MessageBarBody>
                      </MessageBar>
                    )}
                    {(dialog.plan.highRisk || dialog.plan.totalValue >= 10000) && (
                      <Checkbox
                        checked={dialog.ack}
                        disabled={dialog.busy}
                        onChange={(_, data) =>
                          setDialog((current) =>
                            current ? { ...current, ack: data.checked === true } : current,
                          )
                        }
                        label={`本批含较高价值物品（预计总价值 ${dialog.plan.totalValue}，或涉及橙色精萃），我已确认继续`}
                      />
                    )}
                    {!dialog.plan.canExecute && (
                      <Caption1 style={{ color: tokens.colorNeutralForeground3 }}>
                        {dialog.plan.reason || "预览未通过，无法执行。"}
                      </Caption1>
                    )}
                    <Checkbox
                      checked={dialog.confirmed}
                      disabled={!dialog.plan.canExecute || dialog.busy}
                      onChange={(_, data) =>
                        setDialog((current) =>
                          current ? { ...current, confirmed: data.checked === true } : current,
                        )
                      }
                      label="我已核对以上消耗与产出，确认执行"
                    />
                    {dialog.busy && exitBlocked && (
                      <MessageBar intent="warning">
                        <MessageBarBody>{exitBlocked}</MessageBarBody>
                      </MessageBar>
                    )}
                    {dialog.busy && dialog.progress && (
                      <div>
                        <ProgressBar
                          value={
                            dialog.progress.total > 0
                              ? dialog.progress.completed / dialog.progress.total
                              : 0
                          }
                        />
                        <Caption1>
                          {dialog.progress.completed}/{dialog.progress.total} ·{" "}
                          {dialog.progress.currentLootId
                            ? (() => {
                                const current = dialogItemById(dialog.progress.currentLootId);
                                return current
                                  ? itemShortName(current)
                                  : knownLootName(dialog.progress.currentLootId) ?? "物品";
                              })()
                            : "批次"}{" "}
                          · {progressStateLabel(dialog.progress.state)}
                        </Caption1>
                      </div>
                    )}
                    {dialog.result && (
                      <MessageBar
                        intent={
                          dialog.result.state === "completed"
                            ? "success"
                            : dialog.result.state === "failed"
                              ? "error"
                              : "warning"
                        }
                      >
                        <MessageBarBody>
                          {dialog.result.detail || `批次状态：${dialog.result.state}`}
                          {dialog.result.unknownLootIds.length > 0 &&
                            `；待核对物品：${dialog.result.unknownLootIds
                              .map((id) =>
                                dialogItemById(id) ? itemShortName(dialogItemById(id)!) : knownLootName(id) ?? "未知物品",
                              )
                              .join("、")}`}
                        </MessageBarBody>
                      </MessageBar>
                    )}
                    {(() => {
                      const gained = new Map<string, number>();
                      for (const item of dialog.result?.items ?? []) {
                        for (const reward of item.rewards ?? []) {
                          const current = gained.get(reward.lootName) ?? 0;
                          gained.set(reward.lootName, current + reward.quantity);
                        }
                      }
                      if (gained.size === 0) return null;
                      return (
                        <div className={styles.stack}>
                          <strong>本次获得</strong>
                          <div className={styles.rewardList}>
                            {[...gained.entries()].map(([lootId, quantity]) => {
                              const item = dialogItemById(lootId);
                              const name = item
                                ? itemShortName(item)
                                : knownLootName(lootId) ??
                                  (lootId.startsWith("CHAMPION_")
                                    ? "永久英雄"
                                    : lootId.startsWith("SKIN_")
                                      ? "永久皮肤"
                                      : lootId.startsWith("CURRENCY_")
                                        ? currencyLabel(lootId)
                                        : "物品");
                              return (
                                <span key={lootId} className={styles.rewardChip}>
                                  <AssetImage
                                    path={item ? firstIconPath(item) : undefined}
                                    size={28}
                                    radius={5}
                                    title={name}
                                  />
                                  {name} ×{quantity}
                                </span>
                              );
                            })}
                          </div>
                        </div>
                      );
                    })()}
                  </div>
                )}
              </DialogContent>
              <DialogActions>
                {dialog.busy ? (
                  <Button appearance="secondary" disabled={dialog.stopping} onClick={stopBatch}>
                    {dialog.stopping ? "将在当前项完成后停止…" : "完成当前项后停止"}
                  </Button>
                ) : (
                  <Button appearance="secondary" onClick={closeDialog}>
                    关闭
                  </Button>
                )}
                {!dialog.busy && !dialog.result && (
                  <Button
                    appearance="primary"
                    disabled={
                      !dialog.plan?.canExecute ||
                      !dialog.confirmed ||
                      ((dialog.plan.highRisk || dialog.plan.totalValue >= 10000) && !dialog.ack) ||
                      dialog.loading
                    }
                    onClick={confirmAndExecute}
                  >
                    执行
                  </Button>
                )}
              </DialogActions>
            </DialogBody>
          </DialogSurface>
        </Dialog>
      )}
    </div>
  );
}
