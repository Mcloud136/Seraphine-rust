/**
 * Debounced, serial configuration writer.
 *
 * Every change is merged into one pending patch; the patch is written once the
 * input has been quiet for the requested delay. Writes never overlap: while one
 * is in flight the next one waits, and everything queued meanwhile goes out as
 * a single follow-up write.
 *
 * A transport or disk failure is retried a couple of times with backoff; when
 * it still fails the patch is **not** silently dropped — the caller is told so
 * it can roll the draft back to the last value the backend accepted.
 *
 * `flush()` resolves only once the in-flight write *and* everything queued
 * behind it are on disk, so leaving the page or closing the window can await it.
 */

export type SaveStatus = "idle" | "saving" | "saved" | "error";

export interface FlushResult {
  /** False when a patch could not be written after the retries. */
  ok: boolean;
}

export interface AutoSaver {
  /** Queues a patch and (re)starts the debounce timer. */
  schedule: (patch: Record<string, unknown>, delayMs: number) => void;
  /** Writes everything queued and waits for all of it. */
  flush: () => Promise<FlushResult>;
  /** Number of writes actually sent; used by the tests and the diagnostics. */
  writes: () => number;
  /** True while a change is waiting for the timer or for an in-flight write. */
  hasPending: () => boolean;
}

/** How many times a failed write is retried before giving up. */
export const WRITE_RETRIES = 2;
/** Backoff between retries, in milliseconds. */
export const WRITE_BACKOFF_MS = 150;

export function mergePatch(
  target: Record<string, unknown>,
  patch: Record<string, unknown>,
): Record<string, unknown> {
  const result: Record<string, unknown> = { ...target };
  for (const [key, value] of Object.entries(patch)) {
    const existing = result[key];
    if (
      value &&
      typeof value === "object" &&
      !Array.isArray(value) &&
      existing &&
      typeof existing === "object" &&
      !Array.isArray(existing)
    ) {
      result[key] = mergePatch(
        existing as Record<string, unknown>,
        value as Record<string, unknown>,
      );
    } else {
      result[key] = value;
    }
  }
  return result;
}

const wait = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));

export function createAutoSaver(options: {
  write: (patch: Record<string, unknown>) => Promise<void>;
  onStatus?: (status: SaveStatus, error?: unknown) => void;
  retries?: number;
  backoffMs?: number;
}): AutoSaver {
  const retries = options.retries ?? WRITE_RETRIES;
  const backoff = options.backoffMs ?? WRITE_BACKOFF_MS;
  let pending: Record<string, unknown> = {};
  let timer: ReturnType<typeof setTimeout> | null = null;
  let inflight: Promise<boolean> | null = null;
  let writes = 0;
  // Set when a patch was given up on outside of an awaiting flush. `flush()`
  // reports it once, so a caller that awaited the flush never mistakes a
  // rolled-back draft for a saved one.
  let failed = false;

  function writeWithRetries(patch: Record<string, unknown>): Promise<boolean> {
    return (async () => {
      for (let attempt = 0; attempt <= retries; attempt += 1) {
        if (attempt > 0) await wait(backoff * attempt);
        try {
          await options.write(patch);
          writes += 1;
          options.onStatus?.("saved");
          return true;
        } catch (cause) {
          if (attempt === retries) {
            // Give up, but never pretend it worked: the caller rolls back.
            options.onStatus?.("error", cause);
            return false;
          }
        }
      }
      return false;
    })();
  }

  function runOnce(): Promise<boolean> {
    // One write at a time: callers simply await the running one.
    if (inflight) return inflight;
    if (Object.keys(pending).length === 0) return Promise.resolve(true);
    const task = (async () => {
      let ok = true;
      // The running task also drains whatever is queued while it writes, so a
      // patch scheduled mid-write is never stranded behind the timer.
      while (Object.keys(pending).length > 0) {
        const patch = pending;
        pending = {};
        options.onStatus?.("saving");
        if (!(await writeWithRetries(patch))) {
          ok = false;
          failed = true;
        }
      }
      return ok;
    })().finally(() => {
      if (inflight === task) inflight = null;
    });
    inflight = task;
    return task;
  }

  async function flush(): Promise<FlushResult> {
    if (timer !== null) {
      clearTimeout(timer);
      timer = null;
    }
    let ok = true;
    // Drain the in-flight write, then whatever got queued meanwhile.
    for (;;) {
      if (inflight) {
        ok = (await inflight) && ok;
        continue;
      }
      if (Object.keys(pending).length === 0) break;
      ok = (await runOnce()) && ok;
    }
    // A failure that surfaced outside this flush (through `onStatus`) is still
    // reported once: the draft was rolled back, so this flush must not claim
    // "ok". Later flushes start clean.
    ok = ok && !failed;
    failed = false;
    return { ok };
  }

  function schedule(patch: Record<string, unknown>, delayMs: number): void {
    pending = mergePatch(pending, patch);
    if (timer !== null) clearTimeout(timer);
    timer = setTimeout(() => {
      timer = null;
      void runOnce();
    }, delayMs);
  }

  return {
    schedule,
    flush,
    writes: () => writes,
    hasPending: () => inflight !== null || Object.keys(pending).length > 0,
  };
}
