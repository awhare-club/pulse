import type { SizeResult } from "../benchmark/api";
import { formatBytes, formatChange, formatCount, formatMicros, formatRate } from "./format";
import "./results.css";

/** One row per size. The fastest size's throughput is the one figure in wisteria. */
export function ResultsTable({ results, change }: { results: SizeResult[]; change: Map<number, number> }) {
  const best = Math.max(...results.map((r) => r.mibPerS));
  return (
    <table className="results-table num">
      <thead>
        <tr>
          <th>Size</th>
          <th>MiB/s</th>
          <th>vs last</th>
          <th>Reads/s</th>
          <th>Mean µs</th>
          <th>p99 µs</th>
          <th>Failed</th>
        </tr>
      </thead>
      <tbody>
        {results.map((r) => {
          const delta = change.get(r.size);
          return (
            <tr key={r.size}>
              <td>{formatBytes(r.size)}</td>
              <td className={r.mibPerS === best ? "is-best" : ""}>{formatRate(r.mibPerS)}</td>
              <td className={delta === undefined ? "" : delta >= 0 ? "is-up" : "is-down"}>
                {formatChange(delta) || "–"}
              </td>
              <td>{formatCount(r.readsPerS)}</td>
              <td>{formatMicros(r.latency.meanUs)}</td>
              <td>{formatMicros(r.latency.p99Us)}</td>
              <td className={r.failed > 0 ? "is-down" : "is-quiet"}>{formatCount(r.failed)}</td>
            </tr>
          );
        })}
      </tbody>
    </table>
  );
}
