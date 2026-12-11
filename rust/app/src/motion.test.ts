import { describe, expect, it } from "vitest";
import {
  REDUCED_MOTION_QUERY,
  applyMotion,
  cacheAnimationMode,
  cachedAnimationMode,
  motionForConfig,
  readSystemReduced,
  resolveAnimationMode,
  resolveMotion,
  subscribeSystemReduced,
} from "./motion";
import type { AppConfig } from "./config";

function config(animationMode?: string): AppConfig {
  return {
    schemaVersion: 1,
    general: {} as AppConfig["general"],
    functions: {} as AppConfig["functions"],
    personalization: {
      ...(animationMode === undefined ? {} : { animationMode }),
    } as AppConfig["personalization"],
    theme: {} as AppConfig["theme"],
    other: {},
  };
}

interface FakeQuery {
  matches: boolean;
  listeners: Set<() => void>;
  addEventListener: (type: string, listener: () => void) => void;
  removeEventListener: (type: string, listener: () => void) => void;
}

function fakeQuery(matches: boolean): FakeQuery {
  const listeners = new Set<() => void>();
  return {
    matches,
    listeners,
    addEventListener: (type, listener) => {
      if (type === "change") listeners.add(listener);
    },
    removeEventListener: (type, listener) => {
      if (type === "change") listeners.delete(listener);
    },
  };
}

/** Installs the minimal `window` / `document` the motion helpers touch. */
function withDom<T>(
  query: FakeQuery | null,
  run: (context: {
    element: { dataset: Record<string, string> };
    queries: string[];
  }) => T,
): T {
  const globals = globalThis as unknown as {
    window?: unknown;
    document?: unknown;
  };
  const previousWindow = globals.window;
  const previousDocument = globals.document;
  const element = { dataset: {} as Record<string, string> };
  const queries: string[] = [];
  globals.window = {
    matchMedia: (value: string) => {
      queries.push(value);
      if (!query) throw new Error("matchMedia unavailable");
      return query;
    },
  };
  globals.document = { documentElement: element };
  try {
    return run({ element, queries });
  } finally {
    globals.window = previousWindow;
    globals.document = previousDocument;
  }
}

describe("animation mode", () => {
  it("is always on regardless of the stored value", () => {
    // Product decision: the animation switch was removed; motion is always on.
    expect(resolveAnimationMode("always")).toBe("always");
    expect(resolveAnimationMode("system")).toBe("always");
    expect(resolveAnimationMode(undefined)).toBe("always");
    expect(resolveAnimationMode(null)).toBe("always");
  });

  it("ignores the configuration and the system preference", () => {
    expect(motionForConfig(config("always"), true)).toBe("full");
    expect(motionForConfig(config("system"), true)).toBe("full");
    expect(motionForConfig(config(), true)).toBe("full");
    expect(motionForConfig(null, true)).toBe("full");
  });
});

describe("motion decision", () => {
  it("honours the system preference only in system mode", () => {
    expect(resolveMotion("system", true)).toBe("reduce");
    expect(resolveMotion("system", false)).toBe("full");
  });

  it("keeps the animations running when the user forces them on", () => {
    expect(resolveMotion("always", true)).toBe("full");
    expect(resolveMotion("always", false)).toBe("full");
  });
});

describe("data-motion attribute", () => {
  it("publishes both settings on the root element", () => {
    withDom(null, ({ element }) => {
      applyMotion("reduce");
      expect(element.dataset.motion).toBe("reduce");
      applyMotion("full");
      expect(element.dataset.motion).toBe("full");
    });
  });

  it("does nothing without a document", () => {
    expect(() => applyMotion("reduce")).not.toThrow();
  });
});

describe("system preference", () => {
  it("queries the reduced motion media feature", () => {
    withDom(fakeQuery(true), ({ queries }) => {
      expect(readSystemReduced()).toBe(true);
      expect(queries).toEqual([REDUCED_MOTION_QUERY]);
    });
    withDom(fakeQuery(false), () => {
      expect(readSystemReduced()).toBe(false);
    });
  });

  it("falls back to full motion when the query is unavailable", () => {
    withDom(null, () => {
      expect(readSystemReduced()).toBe(false);
      expect(() => subscribeSystemReduced(() => undefined)()).not.toThrow();
    });
  });

  it("reacts to system changes until unsubscribed", () => {
    const query = fakeQuery(false);
    withDom(query, () => {
      const seen: boolean[] = [];
      const stop = subscribeSystemReduced((reduced) => seen.push(reduced));
      query.matches = true;
      query.listeners.forEach((listener) => listener());
      query.matches = false;
      query.listeners.forEach((listener) => listener());
      expect(seen).toEqual([true, false]);
      stop();
      expect(query.listeners.size).toBe(0);
      query.matches = true;
      query.listeners.forEach((listener) => listener());
      expect(seen).toEqual([true, false]);
    });
  });

  it("falls back to the legacy listener API", () => {
    const listeners = new Set<() => void>();
    const legacy = {
      matches: true,
      addListener: (listener: () => void) => listeners.add(listener),
      removeListener: (listener: () => void) => listeners.delete(listener),
    };
    withDom(legacy as unknown as FakeQuery, () => {
      const seen: boolean[] = [];
      const stop = subscribeSystemReduced((reduced) => seen.push(reduced));
      expect(listeners.size).toBe(1);
      legacy.matches = false;
      listeners.forEach((listener) => listener());
      expect(seen).toEqual([false]);
      stop();
      expect(listeners.size).toBe(0);
    });
  });
});

describe("first frame cache", () => {
  function withStorage<T>(run: (store: Map<string, string>) => T): T {
    const globals = globalThis as unknown as { window?: unknown };
    const previous = globals.window;
    const store = new Map<string, string>();
    globals.window = {
      localStorage: {
        getItem: (key: string) => store.get(key) ?? null,
        setItem: (key: string, value: string) => {
          store.set(key, value);
        },
      },
    };
    try {
      return run(store);
    } finally {
      globals.window = previous;
    }
  }

  it("reports always-on for the first frame", () => {
    withStorage((store) => {
      expect(cachedAnimationMode()).toBe("always");
      cacheAnimationMode("always");
      expect(cachedAnimationMode()).toBe("always");
      store.set("seraphine.animationMode", "nonsense");
      expect(cachedAnimationMode()).toBe("always");
    });
  });

  it("degrades safely when storage is unavailable", () => {
    const globals = globalThis as unknown as { window?: unknown };
    const previous = globals.window;
    globals.window = {};
    try {
      expect(cachedAnimationMode()).toBe("always");
      expect(() => cacheAnimationMode("always")).not.toThrow();
    } finally {
      globals.window = previous;
    }
  });
});
