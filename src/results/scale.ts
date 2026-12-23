/** The chart's top: the next round number at or above the largest value (1, 2, 2.5, 5 × 10ⁿ). */
export function niceMax(value: number): number {
  if (value <= 0) return 100;
  const step = 10 ** Math.floor(Math.log10(value));
  const factor = [1, 2, 2.5, 5, 10].find((f) => f * step >= value) ?? 10;
  return factor * step;
}

export const ticks = (max: number) => [0.25, 0.5, 0.75, 1].map((share) => share * max);
