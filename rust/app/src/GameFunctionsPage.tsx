import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  Badge,
  Button,
  Caption1,
  Dropdown,
  Field,
  Input,
  MessageBar,
  MessageBarBody,
  Option,
  Switch,
  Title3,
  makeStyles,
  tokens,
} from "@fluentui/react-components";
import { DismissRegular } from "@fluentui/react-icons";
import { AssetImage } from "./AssetImage";
import { IconPickerDialog, type PickerItem } from "./IconPickerDialog";
import { friendlyError } from "./errors";
import { createAutoSaver, type AutoSaver, type SaveStatus } from "./autoSave";
import { listen } from "@tauri-apps/api/event";
import { CHAMPION_KEYWORDS } from "./championAliases";
import type { AppConfig, FunctionConfig } from "./config";
import { useCatalogRefresh } from "./useCatalogRefresh";

const useStyles = makeStyles({
  page: { display: "flex", flexDirection: "column", gap: "12px" },
  header: {
    display: "flex",
    alignItems: "center",
    justifyContent: "space-between",
    gap: "12px",
  },
  grid: {
    display: "block",
    columnGap: "12px",
    columnCount: 1,
    "@media (min-width: 720px)": { columnCount: 2 },
    "@media (min-width: 1180px)": { columnCount: 3 },
  },
  card: {
    padding: "14px 16px",
    borderRadius: "10px",
    background: "var(--s-surface-glass)",
    backdropFilter: "blur(10px)",
    border: `1px solid ${tokens.colorNeutralStroke2}`,
    display: "flex",
    flexDirection: "column",
    gap: "10px",
    minWidth: 0,
    width: "100%",
    maxWidth: "368px",
    breakInside: "avoid",
    marginBottom: "12px",
  },
  muted: { color: tokens.colorNeutralForeground3 },
});

const BAN_KEYS = {
  general: "autoBanChampion",
  TOP: "autoBanChampionTop",
  JUNGLE: "autoBanChampionJug",
  MID: "autoBanChampionMid",
  ADC: "autoBanChampionBot",
  SUPPORT: "autoBanChampionSup",
} as const;

const SELECT_KEYS = {
  general: "autoSelectChampion",
  TOP: "autoSelectChampionTop",
  JUNGLE: "autoSelectChampionJug",
  MID: "autoSelectChampionMid",
  ADC: "autoSelectChampionBot",
  SUPPORT: "autoSelectChampionSup",
} as const;

const SPELL_KEYS = {
  general: "autoSetSummonerSpell",
  TOP: "autoSetSummonerSpellTop",
  JUNGLE: "autoSetSummonerSpellJug",
  MID: "autoSetSummonerSpellMid",
  ADC: "autoSetSummonerSpellBot",
  SUPPORT: "autoSetSummonerSpellSup",
} as const;

const POSITION_LABELS: Record<string, string> = {
  general: "通用",
  TOP: "上单",
  JUNGLE: "打野",
  MID: "中单",
  ADC: "下路",
  SUPPORT: "辅助",
};

type NumberKey =
  | "careerGamesNumber"
  | "autoAcceptMatchingDelay"
  | "autoBanDelay";

const NUMBER_RANGES: Record<NumberKey, [number, number]> = {
  careerGamesNumber: [1, 20],
  autoAcceptMatchingDelay: [0, 3600],
  autoBanDelay: [0, 3600],
};

export default function GameFunctionsPage({
  config,
  onSaved,
}: {
  config: AppConfig;
  onSaved: (config: AppConfig) => void;
}) {
  const styles = useStyles();
  const [draft, setDraft] = useState<FunctionConfig>(config.functions);
  const [numberText, setNumberText] = useState<Record<NumberKey, string>>({
    careerGamesNumber: String(config.functions.careerGamesNumber),
    autoAcceptMatchingDelay: String(config.functions.autoAcceptMatchingDelay),
    autoBanDelay: String(config.functions.autoBanDelay),
  });
  const [status, setStatus] = useState<SaveStatus>("idle");
  const [message, setMessage] = useState("");
  const [listPosition, setListPosition] = useState("general");
  const [champions, setChampions] = useState<Record<string, string>>({});
  const [spells, setSpells] = useState<
    Record<string, { name?: string; iconPath?: string }>
  >({});
  const [picker, setPicker] = useState<{
    title: string;
    kind: "champion" | "spell";
    selected: number[];
    multiple: boolean;
    onConfirm: (ids: number[]) => void;
  } | null>(null);

  // The latest value the backend accepted; used for the rollback on a failed
  // write and as the seed source when no local edit is waiting.
  const configRef = useRef(config);
  configRef.current = config;

  const writePatch = useCallback(
    async (patch: Record<string, unknown>) => {
      const saved = await invoke<AppConfig>("config_patch", { patch });
      onSaved(saved);
    },
    [onSaved],
  );

  const saverRef = useRef<AutoSaver | null>(null);
  if (!saverRef.current) {
    saverRef.current = createAutoSaver({
      write: writePatch,
      onStatus: (next, cause) => {
        setStatus(next);
        if (next === "error") {
          const accepted = configRef.current.functions;
          setDraft(accepted);
          setNumberText({
            careerGamesNumber: String(accepted.careerGamesNumber),
            autoAcceptMatchingDelay: String(accepted.autoAcceptMatchingDelay),
            autoBanDelay: String(accepted.autoBanDelay),
          });
          setMessage(friendlyError(cause, "保存失败，请稍后重试。"));
        } else if (next === "saved") {
          setMessage("");
        }
      },
    });
  }

  // Re-seed only when the page is not holding a newer edit, otherwise the
  // echo of a completed write could clobber a switch toggled right after it.
  useEffect(() => {
    if (saverRef.current?.hasPending()) return;
    setDraft(config.functions);
    setNumberText({
      careerGamesNumber: String(config.functions.careerGamesNumber),
      autoAcceptMatchingDelay: String(config.functions.autoAcceptMatchingDelay),
      autoBanDelay: String(config.functions.autoBanDelay),
    });
  }, [config]);

  // Leaving the page or closing the window must not lose a debounced change.
  useEffect(() => {
    const saver = saverRef.current;
    const onUnload = () => void saver?.flush();
    window.addEventListener("beforeunload", onUnload);
    return () => {
      window.removeEventListener("beforeunload", onUnload);
      void saver?.flush();
    };
  }, []);

  useEffect(() => {
    let disposed = false;
    const unlisten = listen("settings://flush", () => {
      void (async () => {
        await saverRef.current?.flush();
        if (!disposed) {
          await invoke("settings_flush_done").catch(() => undefined);
        }
      })();
    }).catch(() => () => {});
    return () => {
      disposed = true;
      void unlisten.then((stop) => stop());
    };
  }, []);

  const loadCatalog = useCallback(async () => {
    try {
      const catalog = await invoke<{
        champions?: Record<string, string>;
        spells?: Record<string, { name?: string; iconPath?: string }>;
      }>("catalog_get");
      setChampions(catalog.champions ?? {});
      setSpells(catalog.spells ?? {});
    } catch {
      // Keep the previous snapshot; a later catalog refresh retries.
    }
  }, []);

  useEffect(() => {
    void loadCatalog();
  }, [loadCatalog]);

  useCatalogRefresh(loadCatalog);

  const championItems = useMemo<PickerItem[]>(
    () =>
      Object.entries(champions).map(([id, name]) => ({
        id: Number(id),
        name,
        icon: `/lol-game-data/assets/v1/champion-icons/${id}.png`,
        keywords: CHAMPION_KEYWORDS[Number(id)] ?? [],
      })),
    [champions],
  );

  const spellItems = useMemo<PickerItem[]>(
    () =>
      Object.entries(spells)
        .map(([id, spell]) => ({
          id: Number(id),
          name: spell.name || `技能 ${id}`,
          icon: spell.iconPath,
        }))
        .filter((spell) => spell.id !== 54 && spell.name !== "占位"),
    [spells],
  );

  function update<K extends keyof FunctionConfig>(
    key: K,
    value: FunctionConfig[K],
    delay = 300,
  ) {
    setDraft((current) => ({ ...current, [key]: value }));
    saverRef.current?.schedule({ functions: { [key]: value } }, delay);
  }

  /** Typing a number writes the clamped value after the input goes quiet. */
  function onNumberChange(key: NumberKey, text: string) {
    setNumberText((current) => ({ ...current, [key]: text }));
    const parsed = Number(text);
    if (text.trim() === "" || !Number.isFinite(parsed)) return;
    const [min, max] = NUMBER_RANGES[key];
    const next = Math.min(max, Math.max(min, Math.round(parsed)));
    if (next !== draft[key]) update(key, next, 400);
  }

  function commitNumber(key: NumberKey) {
    const [min, max] = NUMBER_RANGES[key];
    const parsed = Number(numberText[key]);
    const next = Number.isFinite(parsed)
      ? Math.min(max, Math.max(min, Math.round(parsed)))
      : draft[key];
    setNumberText((current) => ({ ...current, [key]: String(next) }));
    if (next !== draft[key]) update(key, next, 400);
  }

  const banKey = BAN_KEYS[listPosition as keyof typeof BAN_KEYS];
  const selectKey = SELECT_KEYS[listPosition as keyof typeof SELECT_KEYS];
  const spellKey = SPELL_KEYS[listPosition as keyof typeof SPELL_KEYS];
  const banList = (draft[banKey] as number[] | undefined) ?? [];
  const selectList = (draft[selectKey] as number[] | undefined) ?? [];
  const spellList = (draft[spellKey] as number[] | undefined) ?? [54, 54];

  function renderChampionList(listKey: string, values: number[]) {
    return (
      <div style={{ display: "flex", flexDirection: "column", gap: 6 }}>
        <div style={{ display: "flex", gap: 4, flexWrap: "wrap" }}>
          {values.map((id) => (
            <Badge key={id} appearance="tint" color="informative">
              {champions[String(id)] ?? `#${id}`}
              <Button
                size="small"
                appearance="transparent"
                icon={<DismissRegular />}
                aria-label="移除"
                onClick={() =>
                  update(
                    listKey as keyof FunctionConfig,
                    values.filter((value) => value !== id) as never,
                  )
                }
              />
            </Badge>
          ))}
          {values.length === 0 && (
            <Caption1 className={styles.muted}>尚未选择英雄</Caption1>
          )}
        </div>
        <Button
          appearance="secondary"
          onClick={() => {
            void loadCatalog();
            setPicker({
              title: "选择英雄",
              kind: "champion",
              selected: values,
              multiple: true,
              onConfirm: (ids) =>
                update(listKey as keyof FunctionConfig, ids as never),
            });
          }}
        >
          选择英雄…
        </Button>
      </div>
    );
  }

  return (
    <div className={styles.page}>
      <div className={styles.header}>
        <Title3>游戏功能</Title3>
        <Caption1 className={styles.muted}>
          {status === "saving"
            ? "保存中…"
            : status === "error"
              ? "未保存"
              : "设置已自动保存"}
        </Caption1>
      </div>
      {message && (
        <MessageBar intent={message.startsWith("已") ? "success" : "error"}>
          <MessageBarBody>{message}</MessageBarBody>
        </MessageBar>
      )}

      <div className={styles.grid}>
        <section className={styles.card}>
          <Title3>对局与自动化</Title3>
          <Field label="职业战绩场次">
            <Input
              type="number"
              min={1}
              max={20}
              value={numberText.careerGamesNumber}
              onChange={(_, data) => onNumberChange("careerGamesNumber", data.value)}
              onBlur={() => commitNumber("careerGamesNumber")}
            />
          </Field>
          <Field label="自动接受对局">
            <Switch
              checked={draft.enableAutoAcceptMatching}
              onChange={(_, data) =>
                update("enableAutoAcceptMatching", data.checked)
              }
            />
          </Field>
          <Field label="自动接受延迟（秒）">
            <Input
              type="number"
              min={0}
              value={numberText.autoAcceptMatchingDelay}
              onChange={(_, data) => onNumberChange("autoAcceptMatchingDelay", data.value)}
              onBlur={() => commitNumber("autoAcceptMatchingDelay")}
            />
          </Field>
          <Field label="自动重连">
            <Switch
              checked={draft.enableAutoReconnect}
              onChange={(_, data) => update("enableAutoReconnect", data.checked)}
            />
          </Field>
          <Field label="对局结束自动返回房间">
            <Switch
              checked={draft.enableAutoPlayAgain}
              onChange={(_, data) =>
                update("enableAutoPlayAgain", data.checked)
              }
            />
          </Field>
          <Field label="自动接受换位（楼层交换）">
            <Switch
              checked={draft.autoAcceptCeilSwap}
              onChange={(_, data) => update("autoAcceptCeilSwap", data.checked)}
            />
          </Field>
          <Field label="自动接受英雄交换">
            <Switch
              checked={draft.autoAcceptChampTrade}
              onChange={(_, data) =>
                update("autoAcceptChampTrade", data.checked)
              }
            />
          </Field>
          <Field label="选人超时自动锁定">
            <Switch
              checked={draft.enableAutoSelectTimeoutCompleted}
              onChange={(_, data) =>
                update("enableAutoSelectTimeoutCompleted", data.checked)
              }
            />
          </Field>
          <Field label="禁用时避开队友预选">
            <Switch
              checked={draft.prententBan}
              onChange={(_, data) => update("prententBan", data.checked)}
            />
          </Field>
        </section>

        <section className={styles.card}>
          <Title3>自动禁用 / 自动选用名单</Title3>
          <Field label="分路">
            <Dropdown
              value={POSITION_LABELS[listPosition]}
              selectedOptions={[listPosition]}
              onOptionSelect={(_, data) =>
                setListPosition(data.optionValue ?? "general")
              }
            >
              {Object.entries(POSITION_LABELS).map(([value, label]) => (
                <Option key={value} value={value}>
                  {label}
                </Option>
              ))}
            </Dropdown>
          </Field>
          <Field label="自动禁用英雄">
            <Switch
              checked={draft.enableAutoBanChampion}
              onChange={(_, data) =>
                update("enableAutoBanChampion", data.checked)
              }
            />
          </Field>
          <Field label="自动禁用延迟（秒）">
            <Input
              type="number"
              min={0}
              value={numberText.autoBanDelay}
              onChange={(_, data) => onNumberChange("autoBanDelay", data.value)}
              onBlur={() => commitNumber("autoBanDelay")}
            />
          </Field>
          <Caption1 className={styles.muted}>自动禁用名单</Caption1>
          {renderChampionList(banKey, banList)}
          <Field label="自动选用英雄">
            <Switch
              checked={draft.enableAutoSelectChampion}
              onChange={(_, data) =>
                update("enableAutoSelectChampion", data.checked)
              }
            />
          </Field>
          <Caption1 className={styles.muted}>自动选用名单</Caption1>
          {renderChampionList(selectKey, selectList)}
          <Field label="自动设置召唤师技能">
            <Switch
              checked={draft.enableAutoSetSpells}
              onChange={(_, data) => update("enableAutoSetSpells", data.checked)}
            />
          </Field>
          <Caption1 className={styles.muted}>自动召唤师技能（D / F）</Caption1>
          <div style={{ display: "flex", gap: 8 }}>
            {[0, 1].map((index) => {
              const spellId = spellList[index] ?? 54;
              const spell = spells[String(spellId)];
              const empty =
                spellId === 54 || !spell?.name || spell.name === "占位";
              return (
                <Button
                  key={`spell-${index}`}
                  appearance="secondary"
                  icon={
                    <AssetImage
                      path={empty ? undefined : spell?.iconPath}
                      size={20}
                      radius={4}
                      title={empty ? "未选择" : spell?.name}
                    />
                  }
                  onClick={() => {
                    void loadCatalog();
                    setPicker({
                      title: `选择召唤师技能（${index === 0 ? "D" : "F"}）`,
                      kind: "spell",
                      selected: [spellId],
                      multiple: false,
                      onConfirm: (ids) => {
                        if (!ids.length) return;
                        const next = [
                          spellList[0] ?? 54,
                          spellList[1] ?? 54,
                        ];
                        next[index] = ids[0];
                        update(spellKey as keyof FunctionConfig, next as never);
                      },
                    });
                  }}
                >
                  {empty ? "未选择" : spell?.name}
                </Button>
              );
            })}
          </div>
          <Caption1 className={styles.muted}>
            按分路保存；写入前会校验阶段并读回确认。
          </Caption1>
        </section>
      </div>

      {picker && (
        <IconPickerDialog
          open
          title={picker.title}
          items={picker.kind === "champion" ? championItems : spellItems}
          selected={picker.selected}
          multiple={picker.multiple}
          emptyLabel={
            picker.kind === "champion"
              ? "英雄数据尚未就绪，请稍后重试或重连客户端"
              : "技能数据尚未就绪，请稍后重试或重连客户端"
          }
          onConfirm={picker.onConfirm}
          onClose={() => setPicker(null)}
        />
      )}
    </div>
  );
}