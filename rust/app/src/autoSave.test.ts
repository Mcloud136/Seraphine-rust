import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { createAutoSaver } from "./autoSave";

beforeEach(() => {
  vi.useFakeTimers();
});
afterEach(() => {
  vi.useRealTimers();
});

describe("auto saver", () => {
  it("merges debounced changes into a single write", async () => {
    const writes: Record<string, unknown>[] = [];
    const saver = createAutoSaver({
      write: async (patch) => {
        writes.push(patch);
      },
    });
    saver.schedule({ general: { a: 1 } }, 300);
    saver.schedule({ general: { b: 2 } }, 300);
    saver.schedule({ theme: { skin: "star" } }, 300);
    await vi.advanceTimersByTimeAsync(400);
    expect(writes).toHaveLength(1);
    expect(writes[0]).toEqual({
      general: { a: 1, b: 2 },
      theme: { skin: "star" },
    });
    expect(saver.writes()).toBe(1);
  });

  it("never runs two writes at the same time", async () => {
    let concurrent = 0;
    let peak = 0;
    const saver = createAutoSaver({
      write: async () => {
        concurrent += 1;
        peak = Math.max(peak, concurrent);
        await new Promise((resolve) => setTimeout(resolve, 20));
        concurrent -= 1;
      },
    });
    saver.schedule({ general: { a: 1 } }, 10);
    await vi.advanceTimersByTimeAsync(15); // first write starts
    saver.schedule({ general: { b: 2 } }, 10); // queued behind it
    await vi.advanceTimersByTimeAsync(100);
    expect(peak).toBe(1);
    expect(saver.writes()).toBe(2);
    expect(saver.hasPending()).toBe(false);
  });

  it("flush resolves only after the in-flight write finishes", async () => {
    let release!: () => void;
    const gate = new Promise<void>((resolve) => {
      release = resolve;
    });
    let started = 0;
    const saver = createAutoSaver({
      write: async () => {
        started += 1;
        await gate;
      },
    });
    saver.schedule({ general: { a: 1 } }, 10);
    await vi.advanceTimersByTimeAsync(15);
    expect(started).toBe(1);

    let done = false;
    const flushed = saver.flush().then((result) => {
      done = true;
      return result;
    });
    await vi.advanceTimersByTimeAsync(50);
    expect(done).toBe(false); // still waiting for the write
    release();
    await vi.advanceTimersByTimeAsync(5);
    const result = await flushed;
    expect(done).toBe(true);
    expect(result.ok).toBe(true);
  });

  it("drains a patch queued behind an in-flight write", async () => {
    const written: Record<string, unknown>[] = [];
    let release!: () => void;
    let gate = new Promise<void>((resolve) => {
      release = resolve;
    });
    const saver = createAutoSaver({
      write: async (patch) => {
        written.push(patch);
        await gate;
      },
    });
    saver.schedule({ general: { a: 1 } }, 10);
    await vi.advanceTimersByTimeAsync(15); // first write in flight
    saver.schedule({ general: { b: 2 } }, 10);
    gate = Promise.resolve();
    release();
    const result = await saver.flush();
    expect(written).toHaveLength(2);
    expect(result.ok).toBe(true);
  });

  it("retries a failing write and reports the failure", async () => {
    let attempts = 0;
    const statuses: string[] = [];
    const saver = createAutoSaver({
      retries: 2,
      backoffMs: 10,
      write: async () => {
        attempts += 1;
        throw new Error("disk full");
      },
      onStatus: (status) => statuses.push(status),
    });
    saver.schedule({ general: { a: 1 } }, 10);
    await vi.advanceTimersByTimeAsync(200);
    expect(attempts).toBe(3); // the first try plus two retries
    expect(statuses).toContain("saving");
    expect(statuses).toContain("error");
    expect(saver.writes()).toBe(0);
    const result = await saver.flush();
    expect(result.ok).toBe(false);
  });

  it("succeeds on a retry after a transient failure", async () => {
    let attempts = 0;
    const saver = createAutoSaver({
      retries: 2,
      backoffMs: 10,
      write: async () => {
        attempts += 1;
        if (attempts === 1) throw new Error("transient");
      },
    });
    saver.schedule({ general: { a: 1 } }, 10);
    await vi.advanceTimersByTimeAsync(200);
    expect(attempts).toBe(2);
    expect(saver.writes()).toBe(1);
  });

  it("flushes what is queued when nothing is in flight", async () => {
    const written: Record<string, unknown>[] = [];
    const saver = createAutoSaver({
      write: async (patch) => {
        written.push(patch);
      },
    });
    saver.schedule({ general: { a: 1 } }, 5000);
    const result = await saver.flush();
    expect(result.ok).toBe(true);
    expect(written).toHaveLength(1);
  });

  it("resolves an empty flush without writing", async () => {
    let calls = 0;
    const saver = createAutoSaver({
      write: async () => {
        calls += 1;
      },
    });
    const result = await saver.flush();
    expect(result.ok).toBe(true);
    expect(calls).toBe(0);
  });
});
