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
