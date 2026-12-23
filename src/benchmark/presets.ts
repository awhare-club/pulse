import type { Plan } from "./api";

const KiB = 1024;
const MiB = 1024 * KiB;

/** Every size the plan can toggle, smallest first. */
export const SIZE_OPTIONS = [64, 256, KiB, 4 * KiB, 16 * KiB, 64 * KiB, 256 * KiB, MiB, 4 * MiB];

export const PRESETS: { id: string; label: string; plan: Plan }[] = [
  { id: "quick", label: "Quick", plan: { sizes: [4 * KiB, 64 * KiB, MiB], secondsPerSize: 3 } },
  {
    id: "standard",
    label: "Standard",
    plan: { sizes: [4 * KiB, 16 * KiB, 64 * KiB, 256 * KiB, MiB], secondsPerSize: 6 },
  },
  { id: "thorough", label: "Thorough", plan: { sizes: SIZE_OPTIONS, secondsPerSize: 15 } },
];

export const DEFAULT_PLAN = PRESETS[1].plan;

export function presetOf(plan: Plan): string | null {
  const same = (a: number[], b: number[]) => a.length === b.length && a.every((v, i) => v === b[i]);
  return PRESETS.find((p) => p.plan.secondsPerSize === plan.secondsPerSize && same(p.plan.sizes, plan.sizes))?.id ?? null;
}

/** Each size has a 250 ms warm-up before its timed window. */
export const planSeconds = (plan: Plan) => Math.round(plan.sizes.length * (plan.secondsPerSize + 0.25));
