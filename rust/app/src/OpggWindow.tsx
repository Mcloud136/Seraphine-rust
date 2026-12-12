import { useEffect, useMemo, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { Button, FluentProvider, Spinner } from "@fluentui/react-components";
import { DismissRegular, SubtractRegular } from "@fluentui/react-icons";
import { getCurrentWindow } from "@tauri-apps/api/window";
import OpggPage from "./OpggPage";
import { loadWindowBackground } from "./windowBackground";
import {
  applySkin,
  applyZoom,
  buildTheme,
  cachedSkin,
  clearFirstPaintBackground,
  resolveSkin,
} from "./theme";
import {
  applyMotion,
  cacheAnimationMode,
  motionForConfig,
  readSystemReduced,
  resolveAnimationMode,
  subscribeSystemReduced,
} from "./motion";
import type { AppConfig } from "./config";

export default function OpggWindow() {
  const [config, setConfig] = useState<AppConfig | null>(null);
  const [connected, setConnected] = useState(false);
  const theme = useMemo(() => buildTheme(config), [config]);
  const [bgUrl, setBgUrl] = useState<string | null>(null);

  useEffect(() => {
    let disposed = false;
    void invoke<AppConfig>("config_get")
      .then((value) => {
        if (!disposed) setConfig(value);
      })
      .catch(() => undefined);
    const refresh = () =>
      void invoke<{ connected: boolean }>("session_status")
        .then((value) => {
          if (!disposed) setConnected(Boolean(value.connected));
        })
        .catch(() => undefined);
    refresh();
    const timer = window.setInterval(refresh, 5000);
    return () => {
      disposed = true;
      window.clearInterval(timer);
    };
  }, []);

  useEffect(() => {
    applySkin(config ? resolveSkin(config) : cachedSkin());
  }, [config]);
  // The popup shows the same blurred artwork as the main window.
  useEffect(() => {
    if (!config) return;
    let disposed = false;
    void loadWindowBackground(resolveSkin(config)).then((url) => {
      if (!disposed) setBgUrl(url);
    });
    return () => {
      disposed = true;
    };
  }, [config]);

  // Same animation switch as the main window: it follows the stored mode and
  // the system preference, and the subscription is dropped on unmount.
  const [systemReduced, setSystemReduced] = useState(readSystemReduced);
  useEffect(() => subscribeSystemReduced(setSystemReduced), []);
  const motion = motionForConfig(config, systemReduced);
  useEffect(() => {
    applyMotion(motion);
  }, [motion]);
  useEffect(() => {
    if (!config) return;
    cacheAnimationMode(
      resolveAnimationMode(config.personalization.animationMode),
    );
  }, [config]);

  useEffect(() => {
    clearFirstPaintBackground();
  }, []);

  useEffect(() => {
    void applyZoom(config?.personalization.dpiScale);
  }, [config?.personalization.dpiScale]);

  // The main window changes the skin; this window follows without a restart.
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

  return (
    <FluentProvider theme={theme} style={{ height: "100%" }}>
      <div className="opggRoot">
        {bgUrl ? (
          <div className="windowBg" aria-hidden="true">
            <img src={bgUrl} alt="" decoding="async" />
            <div className="windowBgScrim" />
          </div>
        ) : null}
        <div className="opggTitlebar titlebarScrim" data-tauri-drag-region>
          <span className="opggBrand">
            SERAPHINE <span>· OP.GG</span>
          </span>
          <div className="opggTitlebarButtons">
            <Button
              appearance="subtle"
              icon={<SubtractRegular />}
              aria-label="最小化"
              onClick={() => void getCurrentWindow().minimize()}
            />
            <Button
              appearance="subtle"
              icon={<DismissRegular />}
              aria-label="关闭"
              onClick={() => void getCurrentWindow().hide()}
            />
          </div>
        </div>
        <div className="opggContent">
          {config ? (
            <OpggPage
              connected={connected}
              defaults={{
                region: config.functions.opggRegion,
                tier: config.functions.opggTier,
                position: config.functions.opggPosition,
              }}
            />
          ) : (
            <Spinner label="读取 OP.GG 设置…" />
          )}
        </div>
      </div>
    </FluentProvider>
  );
}