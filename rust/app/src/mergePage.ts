export interface MatchPage<T extends { gameId: number }> {
  matches: T[];
  hasMore?: boolean;
  nextBegin?: number;
}

export interface MergeResult<T> {
  merged: T[];
  added: number;
  nextCursor: number;
  hasMore: boolean;
}

/// Merges one page into the currently displayed games.
///
/// `prev` must be the full visible list (first page plus already loaded
/// extras). Duplicates are dropped by `gameId`; a page that adds nothing stops
/// pagination regardless of what the backend reported for `hasMore`.
export function mergePage<T extends { gameId: number }>(
  prev: readonly T[],
  page: MatchPage<T>,
): MergeResult<T> {
  const seen = new Set(prev.map((match) => match.gameId));
  const merged = [...prev];
  let added = 0;
  for (const match of page.matches) {
    if (seen.has(match.gameId)) continue;
    seen.add(match.gameId);
    merged.push(match);
    added += 1;
  }
  const nextCursor = page.nextBegin ?? prev.length + page.matches.length;
  return {
    merged,
    added,
    nextCursor,
    hasMore: added > 0 ? (page.hasMore ?? false) : false,
  };
}
