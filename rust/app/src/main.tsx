import React from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import ReactDOM from "react-dom/client";
import App from "./App";
import OpggWindow from "./OpggWindow";
import {
  applyMotion,
  cachedAnimationMode,
  readSystemReduced,
  resolveMotion,
} from "./motion";
import "./styles.css";

const isOpggWindow = getCurrentWindow().label === "opgg";

// Publish the motion setting before the first paint, from the cached mode, so
// 「始终开启」 does not start out frozen while the configuration is read. The
// window components keep the attribute in sync afterwards.
applyMotion(resolveMotion(cachedAnimationMode(), readSystemReduced()));

ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    {isOpggWindow ? <OpggWindow /> : <App />}
  </React.StrictMode>,
);
