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
import { currencyLabel, firstIconPath, lootTypeLabel } from "./lootHelpers";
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
type BatchKind = "disenchant" | "upgrade";

const MAX_BATCH_ITEMS = 50;
const MAX_ITEM_REPEAT = 50;

const FILTERS: { value: FilterKey; label: string }[] = [
  { value: "all", label: "全部" },
  { value: "shard", label: "可分解碎片" },
  { value: "actionable", label: "仅可操作" },
  { value: "material", label: "材料 / 货币" },
  { value: "permanent", label: "永久物" },
  { value: "owned", label: "已拥有·建议分解" },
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
  return item.disenchantEligible || item.upgradeEligible;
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
    flexDirection: "column",
    gap: "2px",
    minWidth: 0,
  },
  toolbar: {
    display: "flex",
    flexWrap: "wrap",
    gap: "8px",
    alignItems: "center",
  },
  list: {
    display: "grid",
    // `min(300px, 100%)` keeps the single column inside a narrow (368px)
    // viewport instead of overflowing horizontally.
    gridTemplateColumns: "repeat(auto-fill, minmax(min(300px, 100%), 340px))",
    gap: "10px",
  },
  card: {
    borderRadius: "10px",
    background: "var(--s-surface-glass)",
    backdropFilter: "blur(10px)",
    border: `1px solid ${tokens.colorNeutralStroke2}`,
    padding: "10px",
    display: "flex",
    gap: "10px",
    alignItems: "flex-start",
    minWidth: 0,
  },
  body: { display: "flex", flexDirection: "column", gap: "2px", minWidth: 0, flex: 1 },
  nameRow: { display: "flex", gap: "6px", alignItems: "center", minWidth: 0 },
  name: { fontWeight: 600, overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap", flex: 1 },
  meta: { color: tokens.colorNeutralForeground3 },
  chipsRow: { display: "flex", flexWrap: "wrap", gap: "4px", marginTop: "2px" },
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
  stack: { display: "flex", flexDirection: "column", gap: "10px" },
  dialogSurface: { maxWidth: "640px", width: "92vw" },
});

function itemShortName(item: LootItemView): string {
  return item.name || item.lootId;
}

function isOwnedSuggestion(item: LootItemView): boolean {
  return item.redeemableStatus === "ALREADY_OWNED" && item.disenchantEligible;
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
  } | null>(null);
  const previewSeq = useRef(0);

  const load = useCallback(async () => {
    if (!connected) return;
    setLoading(true);
    setError("");
    try {
      const data = await invoke<LootOverview>("loot_overview");
      setOverview(data);
      const byId = new Map(data.items.map((item) => [item.lootId, item]));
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

  const items = overview?.items ?? [];
  const selectedIds = Object.keys(selected);
  const itemById = (id: string) => items.find((entry) => entry.lootId === id);
  const disenchantSelected = selectedIds.some((id) => itemById(id)?.disenchantEligible);
  const upgradeSelected = selectedIds.some((id) => itemById(id)?.upgradeEligible);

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
    if (q && !item.lootId.toLowerCase().includes(q) && !item.name.toLowerCase().includes(q)) {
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

  const openDialog = (kind: BatchKind) => {
    const specs: LootCraftSpec[] = [];
    for (const id of selectedIds) {
      const item = itemById(id);
      if (!item) continue;
      if (kind === "disenchant" ? item.disenchantEligible : item.upgradeEligible) {
        specs.push({ lootId: item.lootId, repeat: Math.min(item.count, selected[id] ?? 1) });
      }
    }
    if (specs.length === 0) return;
    if (specs.length > MAX_BATCH_ITEMS) {
      setError(`单批最多 ${MAX_BATCH_ITEMS} 项，请减少选择后重试。`);
      return;
    }
    setExitBlocked("");
    setError("");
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
      items: lockedPlan.items.map((item) => ({ lootId: item.lootId, repeat: item.repeat })),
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
          const specs: LootCraftSpec[] = lockedPlan.items.map((item) => ({
            lootId: item.lootId,
            repeat: item.repeat,
          }));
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

  const wallet: LootWallet = overview?.wallet ?? { champion: 0, cosmetic: 0, mythic: 0 };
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
          <div className={styles.walletCard}>
            <Caption1 className={styles.meta}>蓝色精粹</Caption1>
            <strong>{wallet.champion.toLocaleString()}</strong>
          </div>
          <div className={styles.walletCard}>
            <Caption1 className={styles.meta}>橙色精粹</Caption1>
            <strong>{wallet.cosmetic.toLocaleString()}</strong>
          </div>
          <div className={styles.walletCard}>
            <Caption1 className={styles.meta}>神话精粹</Caption1>
            <strong>{wallet.mythic.toLocaleString()}</strong>
          </div>
          <div className={styles.walletCard}>
            <Caption1 className={styles.meta}>阶段</Caption1>
            <strong>
              {overview.phase ??
                (overview.warnings.some((warning) => warning.includes("阶段"))
                  ? "未知（可能受限）"
                  : "空闲")}
            </strong>
          </div>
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
          placeholder="搜索名称或 lootId"
          value={query}
          onChange={(_, data) => setQuery(data.value)}
          style={{ maxWidth: "220px" }}
        />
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
          disabled={!upgradeSelected}
          onClick={() => openDialog("upgrade")}
        >
          升级所选
        </Button>
        {selectedIds.length > 0 && (
          <Button size="small" appearance="subtle" onClick={() => setSelected({})}>
            清空选择
          </Button>
        )}
        <Caption1 className={styles.meta}>
          切换筛选不会改变已勾选项目；升级与分解分开执行，同一批次只包含同一种操作。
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
          if (item.upgradeEligible) {
            actions.push(
              `升级（${item.upgradeEssenceValue} ${currencyLabel(item.upgradeEssenceName)}）`,
            );
          }
          const unavailableReasons = [
            ...(item.disenchantEligible ? [] : item.disenchantReasons),
            ...(item.upgradeEligible ? [] : item.upgradeReasons),
          ];
          return (
            <div key={item.lootId} className={styles.card}>
              <AssetImage
                path={icon}
                size={56}
                radius={8}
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
                    checked={checked}
                    disabled={item.count === 0 || quarantined.has(item.lootId) || !isActionable(item)}
                    onChange={(_, data) => toggle(item, data.checked === true)}
                  />
                  <span className={styles.name} title={item.lootId}>
                    {itemShortName(item)}
                  </span>
                  <Caption1 className={styles.meta}>×{item.count}</Caption1>
                </div>
                <Caption1 className={styles.meta}>
                  {lootTypeLabel(item.type)}
                  {item.value > 0 ? ` · 价值 ${item.value}` : ""}
                  {item.redeemableStatus === "ALREADY_OWNED" ? " · 已拥有" : ""}
                </Caption1>
                {checked && (
                  <Field label={`执行数量（最多 ${Math.min(item.count, MAX_ITEM_REPEAT)}）`}>
                    <Input
                      size="small"
                      type="number"
                      min={1}
                      max={Math.min(item.count, MAX_ITEM_REPEAT)}
                      value={String(selected[item.lootId])}
                      onChange={(_, data) => setRepeat(item, Number(data.value))}
                    />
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
                      首期仅支持分解碎片与升级碎片：{unavailableReasons[0] ?? "不支持该物品"}
                    </Caption1>
                  )}
                </div>
                {quarantined.has(item.lootId) && (
                  <Caption1 className={styles.meta}>
                    上次操作结果未知，隔离中，请稍后刷新核对。
                  </Caption1>
                )}
                <div className={styles.chipsRow}>
                  <Button size="small" appearance="subtle" onClick={() => void toggleRecipes(item)}>
                    {recipesOpen[item.lootId] ? "收起配方" : "查看配方"}
                  </Button>
                </div>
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
                          {recipe.recipeName}（{recipe.type}）
                          {recipe.supported
                            ? `：可用，${recipe.supportedKind === "disenchant" ? "分解" : "升级"}`
                            : `：${recipe.reasons[0] ?? "首期仅展示，请在客户端操作"}`}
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
                {dialog.kind === "disenchant" ? "批量分解预览" : "批量升级预览"}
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
                    {dialog.plan.items.map((item: PlanItem, index) => (
                      <div key={`${item.lootId}-${index}`} className={styles.previewRow}>
                        <strong>{item.lootId}</strong> × {item.repeat}
                        <Caption1 style={{ display: "block", color: tokens.colorNeutralForeground3 }}>
                          消耗：
                          {item.consume
                            .map((entry) => `${entry.lootName} ×${entry.quantity * item.repeat}`)
                            .join("，")}
                          ；产出：
                          {item.produce
                            .map((entry) => `${entry.lootName} ×${entry.quantity * item.repeat}`)
                            .join("，")}
                        </Caption1>
                      </div>
                    ))}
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
                            .map((entry) => `${entry.lootId || "批次"}（${entry.reason}）`)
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
                        label={`本批含较高价值物品（预计总价值 ${dialog.plan.totalValue}，或涉及橙色精粹），我已确认继续`}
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
                          {dialog.progress.currentLootId} · {dialog.progress.state}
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
                            `；待核对物品：${dialog.result.unknownLootIds.join("、")}`}
                        </MessageBarBody>
                      </MessageBar>
                    )}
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
