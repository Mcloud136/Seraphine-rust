import { describe, expect, it } from "vitest";
import { mergePage } from "./mergePage";

interface Game {
  gameId: number;
}

const game = (gameId: number): Game => ({ gameId });

describe("mergePage", () => {
  it("treats a fully duplicated page as no new games", () => {
    const result = mergePage([game(1), game(2)], {
      matches: [game(1), game(2)],
      nextBegin: 20,
      hasMore: true,
    });
    expect(result.merged.map((match) => match.gameId)).toEqual([1, 2]);
    expect(result.added).toBe(0);
    expect(result.nextCursor).toBe(20);
    expect(result.hasMore).toBe(false);
  });

  it("appends only the non-overlapping tail", () => {
    const result = mergePage([game(1), game(2)], {
      matches: [game(2), game(3)],
      nextBegin: 13,
      hasMore: true,
    });
    expect(result.merged.map((match) => match.gameId)).toEqual([1, 2, 3]);
    expect(result.added).toBe(1);
    expect(result.nextCursor).toBe(13);
    expect(result.hasMore).toBe(true);
  });

  it("follows the backend hasMore when new games were added", () => {
    const result = mergePage([game(1)], {
      matches: [game(2)],
      nextBegin: 11,
      hasMore: false,
    });
    expect(result.added).toBe(1);
    expect(result.hasMore).toBe(false);
  });

  it("starts a new search from an empty previous page", () => {
    const result = mergePage([], {
      matches: [game(10), game(9)],
      nextBegin: 20,
      hasMore: true,
    });
    expect(result.merged.map((match) => match.gameId)).toEqual([10, 9]);
    expect(result.added).toBe(2);
    expect(result.nextCursor).toBe(20);
    expect(result.hasMore).toBe(true);
  });
});
