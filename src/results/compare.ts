import type { Run } from "../history/api";

/** Throughput change per size against the newest earlier run that measured the same size. */
export function changes(run: Run, history: Run[]): Map<number, number> {
  const earlier = history.filter((other) => other.startedAt < run.startedAt);
  const result = new Map<number, number>();
  for (const size of run.results) {
    const previous = earlier.find((other) => other.results.some((r) => r.size === size.size));
    const before = previous?.results.find((r) => r.size === size.size);
    if (before && before.mibPerS > 0) result.set(size.size, size.mibPerS / before.mibPerS - 1);
  }
  return result;
}
