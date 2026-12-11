import { afterEach, describe, expect, it, vi } from "vitest";
import { createAssetCache } from "./assetCache";

afterEach(() => {
  vi.useRealTimers();
});

describe("createAssetCache", () => {
  it("shares one request between concurrent loads of the same path", async () => {
    let resolveAsset: (value: string) => void = () => undefined;
    const fetchAsset = vi.fn(
      () =>
        new Promise<string>((resolve) => {
          resolveAsset = resolve;
        }),
    );
    const cache = createAssetCache({ fetchAsset });

    const first = cache.load("/icon.png");
    const second = cache.load("/icon.png");
    resolveAsset("data:image/png;base64,aa");

    await expect(first).resolves.toBe("data:image/png;base64,aa");
    await expect(second).resolves.toBe("data:image/png;base64,aa");
    expect(fetchAsset).toHaveBeenCalledTimes(1);
  });

  it("retries three times and suppresses immediate retries after failing", async () => {
    vi.useFakeTimers();
    const fetchAsset = vi.fn(async () => {
      throw new Error("boom");
    });
    const cache = createAssetCache({ fetchAsset });

    const failure = cache.load("/icon.png").then(
      () => null,
      (error: unknown) => error,
    );
    await vi.advanceTimersByTimeAsync(1200);
    await vi.advanceTimersByTimeAsync(3000);
    const error = await failure;

    expect(error).toBeInstanceOf(Error);
    expect((error as Error).message).toBe("boom");
    expect(fetchAsset).toHaveBeenCalledTimes(3);

    await expect(cache.load("/icon.png")).rejects.toThrow(
      "asset recently failed",
    );
    expect(fetchAsset).toHaveBeenCalledTimes(3);
  });

  it("requests the asset again after reset", async () => {
    const fetchAsset = vi.fn(async (): Promise<string> => {
      throw new Error("boom");
    });
    const cache = createAssetCache({ fetchAsset, retryDelays: [0] });

    await expect(cache.load("/icon.png")).rejects.toThrow("boom");
    await expect(cache.load("/icon.png")).rejects.toThrow(
      "asset recently failed",
    );

    cache.reset();
    fetchAsset.mockImplementationOnce(async () => "data:image/png;base64,bb");

    await expect(cache.load("/icon.png")).resolves.toBe(
      "data:image/png;base64,bb",
    );
    expect(fetchAsset).toHaveBeenCalledTimes(2);
  });

  it("keeps a stale generation failure from poisoning the new one", async () => {
    const pending: {
      resolve: (value: string) => void;
      reject: (error: unknown) => void;
    }[] = [];
    const fetchAsset = vi.fn(
      () =>
        new Promise<string>((resolve, reject) => {
          pending.push({ resolve, reject });
        }),
    );
    const cache = createAssetCache({ fetchAsset, retryDelays: [0] });

    const stale = cache.load("/icon.png");
    cache.reset();
    pending[0].reject(new Error("stale"));
    await expect(stale).rejects.toThrow("stale");

    const fresh = cache.load("/icon.png");
    expect(fetchAsset).toHaveBeenCalledTimes(2);
    pending[1].resolve("data:image/png;base64,cc");
    await expect(fresh).resolves.toBe("data:image/png;base64,cc");
  });

  it("evicts the least recently used entry when the byte budget is exceeded", async () => {
    // Every payload is 72 characters, so two fit in a 200-byte budget and a
    // third one forces an eviction.
    const payload = (path: string) => `data:,${path}${"x".repeat(60)}`;
    const fetchAsset = vi.fn(async (path: string) => payload(path));
    const cache = createAssetCache({ fetchAsset, maxBytes: 200 });

    await cache.load("/a.png");
    await cache.load("/b.png");
    expect(cache.size()).toBe(2);
    expect(cache.byteSize()).toBe(payload("/a.png").length * 2);

    // Touching /a.png makes /b.png the least recently used entry.
    await cache.load("/a.png");
    await cache.load("/c.png");

    expect(cache.size()).toBe(2);
    expect(cache.byteSize()).toBeLessThanOrEqual(200);
    expect(cache.getCached("/b.png")).toBeUndefined();
    expect(cache.getCached("/a.png")).toBeDefined();
    expect(cache.getCached("/c.png")).toBeDefined();
  });

  it("keeps the byte total equal to the cached payloads", async () => {
    const fetchAsset = vi.fn(async (path: string) => `data:,${path.repeat(10)}`);
    const cache = createAssetCache({ fetchAsset });

    await cache.load("/a.png");
    await cache.load("/b.png");

    expect(cache.size()).toBe(2);
    expect(cache.byteSize()).toBe(
      (cache.getCached("/a.png") ?? "").length +
        (cache.getCached("/b.png") ?? "").length,
    );
  });

  it("serves repeated loads from the success cache", async () => {
    const fetchAsset = vi.fn(async () => "data:image/png;base64,dd");
    const cache = createAssetCache({ fetchAsset });

    await expect(cache.load("/icon.png")).resolves.toBe(
      "data:image/png;base64,dd",
    );
    await expect(cache.load("/icon.png")).resolves.toBe(
      "data:image/png;base64,dd",
    );
    expect(fetchAsset).toHaveBeenCalledTimes(1);
  });
});
