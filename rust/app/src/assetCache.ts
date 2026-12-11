export interface AssetCacheOptions {
  fetchAsset: (path: string) => Promise<string>;
  retryDelays?: number[];
  failureTtlMs?: number;
  /** Entry count ceiling. */
  maxCache?: number;
  /**
   * Payload ceiling, measured in data-URL characters (a base64 data URL is
   * ASCII, so one character is one byte of payload). Without it a long session
   * only ever grows: every skin switch adds a few megabytes that are never
   * released.
   */
  maxBytes?: number;
  maxFailures?: number;
}

export interface AssetCache {
  load(path: string): Promise<string>;
  getCached(path: string): string | undefined;
  reset(): void;
  /** Payload currently held, in data-URL characters. */
  byteSize(): number;
  /** Number of cached entries. */
  size(): number;
}

const DEFAULT_RETRY_DELAYS = [0, 1200, 3000];
const DEFAULT_MAX_BYTES = 32 * 1024 * 1024;

/// Icon loader shared by every AssetImage instance.
///
/// Successful images are cached, concurrent requests for the same path share a
/// single in-flight promise, and failures are suppressed for a short window so
/// retries from many components cannot stampede the backend. `reset()` starts a
/// new generation: stale results can still fill the cache but can no longer
/// record failures or clear newer in-flight entries.
export function createAssetCache({
  fetchAsset,
  retryDelays = DEFAULT_RETRY_DELAYS,
  failureTtlMs = 15_000,
  maxCache = 600,
  maxBytes = DEFAULT_MAX_BYTES,
  maxFailures = 256,
}: AssetCacheOptions): AssetCache {
  // Insertion order is the recency order: a hit is re-inserted at the end, so
  // the first key is always the least recently used one.
  const cache = new Map<string, string>();
  const failures = new Map<string, number>();
  const inflight = new Map<string, { generation: number; promise: Promise<string> }>();
  let generation = 0;
  let bytes = 0;

  function remember(path: string, url: string) {
    const existing = cache.get(path);
    if (existing !== undefined) bytes -= existing.length;
    cache.delete(path);
    cache.set(path, url);
    bytes += url.length;
    // Evict least recently used entries until both budgets hold.
    while (cache.size > maxCache || bytes > maxBytes) {
      const oldest = cache.keys().next().value;
      if (oldest === undefined) break;
      const value = cache.get(oldest);
      cache.delete(oldest);
      if (value !== undefined) bytes -= value.length;
    }
  }

  function load(path: string): Promise<string> {
    const cached = cache.get(path);
    if (cached !== undefined) {
      cache.delete(path);
      cache.set(path, cached);
      return Promise.resolve(cached);
    }

    const failedAt = failures.get(path);
    if (failedAt !== undefined) {
      if (Date.now() - failedAt < failureTtlMs) {
        return Promise.reject(new Error("asset recently failed"));
      }
      failures.delete(path);
    }

    const pending = inflight.get(path);
    if (pending && pending.generation === generation) return pending.promise;

    const requestGeneration = generation;
    const promise = (async () => {
      let lastError: unknown;
      for (let attempt = 0; attempt < retryDelays.length; attempt += 1) {
        if (attempt > 0) {
          await new Promise((resolve) =>
            setTimeout(resolve, retryDelays[attempt]),
          );
        }
        try {
          const value = await fetchAsset(path);
          remember(path, value);
          if (requestGeneration === generation) failures.delete(path);
          return value;
        } catch (cause) {
          lastError = cause;
        }
      }
      if (requestGeneration === generation) {
        if (failures.size > maxFailures) failures.clear();
        failures.set(path, Date.now());
      }
      throw lastError ?? new Error("asset load failed");
    })();

    const entry = { generation: requestGeneration, promise };
    inflight.set(path, entry);
    const cleanup = () => {
      if (inflight.get(path) === entry) inflight.delete(path);
    };
    void promise.then(cleanup, cleanup);
    return promise;
  }

  function reset() {
    generation += 1;
    failures.clear();
    inflight.clear();
  }

  return {
    load,
    reset,
    getCached: (path: string) => cache.get(path),
    byteSize: () => bytes,
    size: () => cache.size,
  };
}
