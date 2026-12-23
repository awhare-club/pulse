import type { Run } from "../history/api";
import { formatBytes, formatDate, formatMicros, formatRate } from "./format";

/** The plain-text summary Copy puts on the clipboard. */
export function summary(run: Run): string {
  const head = [
    `awhare pulse, ${formatDate(run.startedAt)}`,
    `Device ${run.device}, ${run.secondsPerSize} s per size${run.stopped ? ", stopped early" : ""}`,
    "",
  ];
  const rows = run.results.map(
    (r) =>
      `${formatBytes(r.size).padEnd(8)} ${formatRate(r.mibPerS).padStart(9)} MiB/s  ` +
      `${Math.round(r.readsPerS).toString().padStart(8)} reads/s  ${formatMicros(r.latency.meanUs).padStart(7)} µs`,
  );
  return [...head, ...rows].join("\n");
}
