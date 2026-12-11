import { describe, expect, it } from "vitest";
import {
  parseWindowSize,
  validateField,
  validateInstallPaths,
  validateProxyAddress,
} from "./settingsValidation";

describe("settings validation", () => {
  it("accepts a sane window size and rejects the rest", () => {
    expect(parseWindowSize("1134, 826")).toEqual({ width: 1134, height: 826 });
    expect(parseWindowSize("640,480")).toEqual({ width: 640, height: 480 });
    expect(parseWindowSize("400, 300")).toBeNull();
    expect(parseWindowSize("abc")).toBeNull();
    expect(parseWindowSize("")).toBeNull();
  });

  it("accepts host:port proxies only", () => {
    expect(validateProxyAddress("")).toBeNull();
    expect(validateProxyAddress("127.0.0.1:7890")).toBeNull();
    expect(validateProxyAddress("proxy.local:8080")).toBeNull();
    expect(validateProxyAddress("127.0.0.1")).not.toBeNull();
    expect(validateProxyAddress("127.0.0.1:0")).not.toBeNull();
    expect(validateProxyAddress("127.0.0.1:70000")).not.toBeNull();
  });

  it("accepts absolute install paths only", () => {
    expect(validateInstallPaths([])).toBeNull();
    expect(validateInstallPaths(["D:/League of Legends"])).toBeNull();
    expect(validateInstallPaths(["C:\\Riot Games"])).toBeNull();
    expect(validateInstallPaths(["\\\\nas\\share"])).toBeNull();
    expect(validateInstallPaths(["League"])).not.toBeNull();
  });

  it("routes every field group to the right check", () => {
    // A rejected value is exactly what keeps an invalid field off the disk:
    // the page never schedules a patch when this returns a message.
    expect(validateField("personalization", "windowSize", "400, 300")).not.toBeNull();
    expect(validateField("personalization", "windowSize", "1134, 826")).toBeNull();
    expect(validateField("theme", "themeColor", "zzz")).not.toBeNull();
    expect(validateField("theme", "themeColor", "#39C5BB")).toBeNull();
    expect(validateField("theme", "themeColor", "#ff009faa")).toBeNull();
    expect(validateField("general", "githubProxyAddr", "nope")).not.toBeNull();
    expect(validateField("general", "opggProxyAddr", "127.0.0.1:7890")).toBeNull();
    expect(validateField("general", "lolPath", ["relative"])).not.toBeNull();
    expect(validateField("general", "lolPath", ["D:/League"])).toBeNull();
    expect(validateField("functions", "aramDataFeedUrl", "ftp://x")).not.toBeNull();
    expect(validateField("functions", "aramDataFeedUrl", "https://x/y.json")).toBeNull();
    expect(validateField("general", "enableSilent", true)).toBeNull();
  });
});
