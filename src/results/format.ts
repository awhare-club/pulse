const UNITS = ["B", "KiB", "MiB", "GiB", "TiB"];

/** 4096 → "4 KiB", 33_554_432_000 → "31.3 GiB" */
export function formatBytes(bytes: number): string {
  let value = bytes;
  let unit = 0;
  while (value >= 1024 && unit < UNITS.length - 1) {
    value /= 1024;
    unit += 1;
  }
  const digits = Number.isInteger(value) || unit === 0 ? 0 : 1;
  return `${value.toFixed(digits)} ${UNITS[unit]}`;
}

const rate = new Intl.NumberFormat("en-US", { minimumFractionDigits: 1, maximumFractionDigits: 1 });
const whole = new Intl.NumberFormat("en-US", { maximumFractionDigits: 0 });

export const formatRate = (mibPerS: number) => rate.format(mibPerS);
export const formatCount = (count: number) => whole.format(count);
export const formatMicros = (us: number) => rate.format(us);

/** +4.2% / −3.0%; empty when there is nothing to compare with */
export function formatChange(change: number | undefined): string {
  if (change === undefined || !Number.isFinite(change)) return "";
  const sign = change > 0 ? "+" : change < 0 ? "−" : "";
  return `${sign}${Math.abs(change * 100).toFixed(1)}%`;
}

export function formatDate(ms: number): string {
  return new Date(ms).toLocaleString("en-GB", { dateStyle: "medium", timeStyle: "short" });
}
