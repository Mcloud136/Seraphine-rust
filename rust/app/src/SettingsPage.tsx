import { useCallback, useEffect, useRef, useState } from "react";
import { createAutoSaver, type AutoSaver, type SaveStatus } from "./autoSave";
import { validateField } from "./settingsValidation";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { friendlyError } from "./errors";
import { SKINS, type SkinId } from "./theme";
import {
  Button,
  Caption1,
  Dropdown,
  Field,
  Input,
  MessageBar,
  MessageBarBody,
  Option,
  Switch,
  Textarea,
  Title3,
  makeStyles,
  tokens,
} from "@fluentui/react-components";
import { check, type Update } from "@tauri-apps/plugin-updater";
import { relaunch } from "@tauri-apps/plugin-process";
import type {
  AppConfig,
  FunctionConfig,
  GeneralConfig,
  PersonalizationConfig,
  ThemeConfig,
} from "./config";

const useStyles = makeStyles({
  page: {
    display: "flex",
    flexDirection: "column",
    gap: "14px",
    width: "100%",
    maxWidth: "1100px",
    marginInline: "auto",
  },
  header: {
    display: "flex",
    alignItems: "center",
    justifyContent: "space-between",
    gap: "12px",
  },
  grid: {
    display: "grid",
    gridTemplateColumns: "repeat(2, minmax(0, 1fr))",
    gap: "16px",
  },
  card: {
    padding: "14px 16px",
    borderRadius: "var(--c-card-radius)",
    background: "var(--s-surface-glass)",
    backdropFilter: "blur(10px)",
    border: `1px solid ${tokens.colorNeutralStroke2}`,
    display: "flex",
    flexDirection: "column",
    gap: "10px",
    minWidth: 0,
    width: "100%",
  },
  row: {
    display: "flex",
    alignItems: "center",
    justifyContent: "space-between",
    gap: "12px",
  },
  muted: { color: tokens.colorNeutralForeground3 },
  headerActions: {
    display: "flex",
    alignItems: "center",
    gap: "8px",
    flexWrap: "wrap",
  },
  gridFieldset: {
    border: "none",
    padding: 0,
    margin: 0,
    minWidth: 0,
    display: "grid",
    gridTemplateColumns: "repeat(2, minmax(0, 1fr))",
    gap: "16px",
  },
});

const DPI_OPTIONS = ["Auto", "1", "1.25", "1.5", "1.75", "2"];
const DPI_LABELS: Record<string, string> = { Auto: "自动（跟随系统）" };
/** Debounce for switches and dropdowns. */
const TOGGLE_DELAY = 300;
/** Debounce for text and number inputs; they also commit on blur. */
const TEXT_DELAY = 400;

export default function SettingsPage({
  config,
  active = true,
  onSaved,
}: {
  config: AppConfig;
  active?: boolean;
  onSaved: (config: AppConfig) => void;
}) {
  const styles = useStyles();
  const [draft, setDraft] = useState<AppConfig>(config);
  const [pollText, setPollText] = useState(
    String(config.general.processPollMs),
  );
  const autoChecked = useRef(false);
  const [status, setStatus] = useState<SaveStatus>("idle");
  const [autostart, setAutostart] = useState(false);
  const [autostartBusy, setAutostartBusy] = useState(false);
  const [resetConfirm, setResetConfirm] = useState(false);
  const [resetting, setResetting] = useState(false);
  const [message, setMessage] = useState("");
  const [appVersion, setAppVersion] = useState("");
  const [update, setUpdate] = useState<Update | null>(null);
  const [checkingUpdate, setCheckingUpdate] = useState(false);
  const [installingUpdate, setInstallingUpdate] = useState(false);
  const [updateStatus, setUpdateStatus] = useState("");

  useEffect(() => {
    void invoke<string>("app_version")
      .then(setAppVersion)
      .catch(() => undefined);
  }, []);

  // The latest value the backend accepted; used to roll the draft back when
  // a write fails.
  const configRef = useRef(config);
  configRef.current = config;

  // The draft is the page's own source of truth, so it is only re-seeded when
  // the page becomes visible again — never while the user is typing.
  useEffect(() => {
    if (!active) return;
    setDraft(config);
    setPollText(String(config.general.processPollMs));
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [active]);

  // The scheduled task is the source of truth for autostart, so the switch is
  // re-read whenever the page becomes visible.
  useEffect(() => {
    if (!active) return;
    void invoke<boolean>("autostart_state")
      .then(setAutostart)
      .catch(() => undefined);
  }, [active]);

  useEffect(() => {
    if (!active || autoChecked.current || !config.general.enableCheckUpdate) {
      return;
    }
    autoChecked.current = true;
    void checkUpdates();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [active, config.general.enableCheckUpdate]);

  // One serial, debounced writer for the whole page. Only the fields that
  // actually changed are patched, and an invalid value never reaches it.
  const writePatch = useCallback(
    async (patch: Record<string, unknown>) => {
      const updated = await invoke<AppConfig>("config_patch", { patch });
      onSaved(updated);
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
          setDraft(configRef.current);
          setPollText(String(configRef.current.general.processPollMs));
          setMessage(friendlyError(cause, "保存设置失败，请稍后重试。"));
        } else if (next === "saved") {
          setMessage("");
        }
      },
    });
  }

  // Leaving the page, unmounting or closing the window must not lose a
  // debounced change.
  useEffect(() => {
    if (!active) void saverRef.current?.flush();
  }, [active]);
  useEffect(() => {
    const saver = saverRef.current;
    const onUnload = () => void saver?.flush();
    window.addEventListener("beforeunload", onUnload);
    return () => {
      window.removeEventListener("beforeunload", onUnload);
      void saver?.flush();
    };
  }, []);

  // V1: the window asks for a flush before it closes; acknowledge only once
  // everything is on disk, so a change made 100ms before closing survives.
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

  /** Validates, then queues the change; an invalid value only shows an error. */
  function commitField(
    group: "general" | "functions" | "personalization" | "theme",
    key: string,
    value: unknown,
    delay: number,
  ) {
    const problem = validateField(group, key, value);
    if (problem) {
      setMessage(problem);
      setStatus("error");
      return;
    }
    setMessage("");
    saverRef.current?.schedule({ [group]: { [key]: value } }, delay);
  }

  const updateGeneral = <K extends keyof GeneralConfig>(
    key: K,
    value: GeneralConfig[K],
    delay = TOGGLE_DELAY,
  ) => {
    setDraft((current) => ({
      ...current,
      general: { ...current.general, [key]: value },
    }));
    commitField("general", String(key), value, delay);
  };

  const updateFunctions = <K extends keyof FunctionConfig>(
    key: K,
    value: FunctionConfig[K],
    delay = TOGGLE_DELAY,
  ) => {
    setDraft((current) => ({
      ...current,
      functions: { ...current.functions, [key]: value },
    }));
    commitField("functions", String(key), value, delay);
  };

  const updatePersonalization = <K extends keyof PersonalizationConfig>(
    key: K,
    value: PersonalizationConfig[K],
    delay = TOGGLE_DELAY,
  ) => {
    setDraft((current) => ({
      ...current,
      personalization: { ...current.personalization, [key]: value },
    }));
    commitField("personalization", String(key), value, delay);
  };

  const updateTheme = <K extends keyof ThemeConfig>(
    key: K,
    value: ThemeConfig[K],
    delay = TOGGLE_DELAY,
  ) => {
    setDraft((current) => ({
      ...current,
      theme: { ...current.theme, [key]: value },
    }));
    commitField("theme", String(key), value, delay);
  };

  async function checkUpdates() {
    setCheckingUpdate(true);
    setUpdateStatus("");
    try {
      const result = await check();
      setUpdate(result);
      setUpdateStatus(
        result
          ? `发现新版本 ${result.version}${result.body ? `：${result.body}` : ""}`
          : "已是最新版本",
      );
    } catch (cause) {
      setUpdate(null);
      setUpdateStatus(friendlyError(cause, "检查更新失败，请检查网络后重试。"));
    } finally {
      setCheckingUpdate(false);
    }
  }

  async function installUpdate() {
    if (!update) return;
    setInstallingUpdate(true);
    try {
      await update.downloadAndInstall();
      await relaunch();
    } catch (cause) {
      setUpdateStatus(friendlyError(cause, "安装更新失败，请稍后重试。"));
    } finally {
      setInstallingUpdate(false);
    }
  }

  /** Registers or removes the elevated logon task; the task reports the result. */
  async function toggleAutostart(enabled: boolean) {
    setAutostartBusy(true);
    setMessage("");
    try {
      const next = await invoke<boolean>("set_autostart", { enabled });
      setAutostart(next);
    } catch (cause) {
      setMessage(friendlyError(cause, "设置开机自启失败，请稍后重试。"));
      const current = await invoke<boolean>("autostart_state").catch(
        () => autostart,
      );
      setAutostart(current);
    } finally {
      setAutostartBusy(false);
    }
  }

  async function resetDefaults() {
    setResetConfirm(false);
    // Flush first, then lock the page: a stale draft must never be patched on
    // top of the freshly reset configuration.
    await saverRef.current?.flush();
    setResetting(true);
    try {
      const updated = await invoke<AppConfig>("config_reset_defaults");
      setDraft(updated);
      setPollText(String(updated.general.processPollMs));
      onSaved(updated);
      setStatus("saved");
      setMessage("");
    } catch (cause) {
      setStatus("error");
      setMessage(friendlyError(cause, "恢复默认失败，请稍后重试。"));
    } finally {
      setResetting(false);
    }
  }

  return (
    <div className={styles.page}>
      <div className={styles.header}>
        <Title3>设置</Title3>
        <div className={styles.headerActions}>
          <Caption1 className={styles.muted}>
            {status === "saving"
              ? "保存中…"
              : status === "error"
                ? "未保存"
                : "设置已自动保存"}
          </Caption1>
          {resetConfirm ? (
            <>
              <Button appearance="primary" onClick={() => void resetDefaults()}>
                确认恢复默认
              </Button>
              <Button onClick={() => setResetConfirm(false)}>取消</Button>
            </>
          ) : (
            <Button appearance="secondary" onClick={() => setResetConfirm(true)}>
              恢复默认
            </Button>
          )}
        </div>
      </div>

      {resetConfirm && (
        <Caption1 className={styles.muted}>
          恢复默认会清空全部设置（包括安装目录、主题与字体），请确认。
        </Caption1>
      )}

      {message && (
        <MessageBar intent="error">
          <MessageBarBody>{message}</MessageBarBody>
        </MessageBar>
      )}

      <fieldset
        className={styles.gridFieldset}
        data-settings-grid
        disabled={resetting}
        aria-busy={resetting}
      >
        <section className={styles.card}>
          <Title3>常规</Title3>
          <Field label="启动时检查更新">
            <Switch
              checked={draft.general.enableCheckUpdate}
              onChange={(_, data) =>
                updateGeneral("enableCheckUpdate", data.checked)
              }
            />
          </Field>
          <Field label="关闭窗口时最小化到托盘">
            <Switch
              checked={draft.general.enableCloseToTray}
              onChange={(_, data) =>
                updateGeneral("enableCloseToTray", data.checked)
              }
            />
          </Field>
          <Field label="开机自启（管理员）">
            <Switch
              checked={autostart}
              disabled={autostartBusy}
              onChange={(_, data) => void toggleAutostart(data.checked)}
            />
          </Field>
          <Caption1 className={styles.muted}>
            登录 Windows 后 15 秒以管理员身份自动启动（系统任务计划）；之后从快捷方式启动会直接唤起已有窗口，不再询问
            UAC。
          </Caption1>
          <Field label="客户端轮询间隔（毫秒）">
            <Input
              type="number"
              value={pollText}
              onChange={(_, data) => {
                setPollText(data.value);
                const parsed = Number(data.value);
                if (!Number.isFinite(parsed) || data.value.trim() === "") {
                  setMessage("轮询间隔需为 500–60000 之间的数字。");
                  setStatus("error");
                  return;
                }
                const next = Math.min(60_000, Math.max(500, Math.round(parsed)));
                updateGeneral("processPollMs", next, TEXT_DELAY);
              }}
              onBlur={() => void saverRef.current?.flush()}
            />
          </Field>
          <Field label="英雄联盟安装目录（每行一个）">
            <Textarea
              value={draft.general.lolPath.join("\n")}
              onChange={(_, data) =>
                updateGeneral(
                  "lolPath",
                  data.value
                    .split(/\r?\n/)
                    .map((line) => line.trim())
                    .filter(Boolean),
                  TEXT_DELAY,
                )
              }
              onBlur={() => void saverRef.current?.flush()}
            />
          </Field>
        </section>

        <section className={styles.card}>
          <Title3>外观</Title3>
          <Field label="DPI 缩放">
            <Dropdown
              value={
                DPI_LABELS[draft.personalization.dpiScale] ??
                draft.personalization.dpiScale
              }
              selectedOptions={[draft.personalization.dpiScale]}
              onOptionSelect={(_, data) =>
                updatePersonalization("dpiScale", data.optionValue ?? "Auto")
              }
            >
              {DPI_OPTIONS.map((item) => (
                <Option key={item} value={item}>
                  {DPI_LABELS[item] ?? item}
                </Option>
              ))}
            </Dropdown>
          </Field>
          <Field label="主题">
            <Dropdown
              value={
                SKINS[(draft.theme.skin as SkinId) ?? "bat"]?.label ??
                "Grok 蝙蝠娘"
              }
              selectedOptions={[(draft.theme.skin as SkinId) ?? "bat"]}
              onOptionSelect={(_, data) =>
                updateTheme("skin", data.optionValue ?? "bat")
              }
            >
              {(Object.keys(SKINS) as SkinId[]).map((id) => (
                <Option key={id} value={id}>
                  {SKINS[id].label}
                </Option>
              ))}
            </Dropdown>
          </Field>
          <Field label="主题立绘">
            <Switch
              checked={draft.theme.showArt !== false}
              onChange={(_, data) => updateTheme("showArt", data.checked)}
            />
          </Field>
          <Field label="字体（逗号分隔）">
            <Input
              value={draft.theme.fontFamilies.join(", ")}
              onChange={(_, data) =>
                updateTheme(
                  "fontFamilies",
                  data.value
                    .split(",")
                    .map((item) => item.trim())
                    .filter(Boolean),
                  TEXT_DELAY,
                )
              }
              onBlur={() => void saverRef.current?.flush()}
            />
          </Field>
        </section>

        <section className={styles.card}>
          <Title3>对局信息</Title3>
          <Field label="英雄选择时显示 OP.GG">
            <Switch
              checked={draft.functions.autoShowOpgg}
              onChange={(_, data) =>
                updateFunctions("autoShowOpgg", data.checked)
              }
            />
          </Field>
          <Field label="OP.GG 窗口置顶">
            <Switch
              checked={draft.functions.enableOpggOnTop}
              onChange={(_, data) =>
                updateFunctions("enableOpggOnTop", data.checked)
              }
            />
          </Field>
          <Caption1 className={styles.muted}>
            段位显示、对局过滤、保留场次与 OP.GG 默认筛选已固定为产品默认值。
          </Caption1>
        </section>

        <section className={styles.card}>
          <Title3>软件更新</Title3>
          <Caption1 className={styles.muted}>
            当前版本 {appVersion || "2.0.0"}
          </Caption1>
          <div className={styles.row}>
            <Button
              size="small"
              disabled={checkingUpdate || installingUpdate}
              onClick={() => void checkUpdates()}
            >
              {checkingUpdate ? "检查中…" : "检查更新"}
            </Button>
            {update && (
              <Button
                size="small"
                appearance="primary"
                disabled={installingUpdate}
                onClick={() => void installUpdate()}
              >
                {installingUpdate ? "安装中…" : `安装 ${update.version}`}
              </Button>
            )}
          </div>
          {updateStatus && (
            <Caption1 className={styles.muted}>{updateStatus}</Caption1>
          )}
          <Caption1 className={styles.muted}>
            更新清单优先从 Gitee 获取，失败时回退 GitHub；安装完成后应用会自动重启。
          </Caption1>
        </section>
      </fieldset>

      <Caption1 className={styles.muted}>
        网络代理请自行开启系统或代理程序；应用不再内置代理设置。
      </Caption1>
    </div>
  );
}
