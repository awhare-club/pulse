import { useState } from "react";
import type { SizeResult } from "../benchmark/api";
import { formatBytes, formatRate } from "./format";
import { niceMax, ticks } from "./scale";
import "./chart.css";

type Live = { size: number; mibPerS: number };

/**
 * Throughput per read size. Each planned size has a slot: finished sizes are bars, the size being
 * read grows live, sizes still to come are empty. The fastest bar is wisteria.
 */
export function SpeedChart({ sizes, results, live }: { sizes: number[]; results: SizeResult[]; live?: Live }) {
  const [hover, setHover] = useState<number | null>(null);
  const valueOf = (size: number) =>
    results.find((r) => r.size === size)?.mibPerS ?? (live?.size === size ? live.mibPerS : undefined);
  const values = sizes.map(valueOf).filter((v): v is number => v !== undefined);
  const max = niceMax(Math.max(0, ...values));
  const best = Math.max(0, ...results.map((r) => r.mibPerS));
  const shown = hover ?? live?.size ?? null;
  const shownValue = shown === null ? undefined : valueOf(shown);

  return (
    <figure className="chart">
      <figcaption className="chart-readout num" aria-live="polite">
        {shown !== null && shownValue !== undefined ? (
          <>
            <span className="chart-readout-value">{formatRate(shownValue)}</span> MiB/s at {formatBytes(shown)}
          </>
        ) : (
          "Throughput per read size, MiB/s"
        )}
      </figcaption>
      <div className="chart-plot">
        {ticks(max).map((tick) => (
          <div key={tick} className="chart-grid num" style={{ bottom: `${(tick / max) * 100}%` }}>
            <span>{formatRate(tick).replace(/\.0$/, "")}</span>
          </div>
        ))}
        <div className="chart-bars">
          {sizes.map((size) => {
            const value = valueOf(size);
            const isLive = live?.size === size && !results.some((r) => r.size === size);
            const state = isLive ? "is-live" : value === best && value !== undefined ? "is-best" : "";
            return (
              <div
                key={size}
                className={`chart-slot ${hover === size ? "is-hover" : ""}`}
                onMouseEnter={() => value !== undefined && setHover(size)}
                onMouseLeave={() => setHover(null)}
              >
                <div className={`chart-bar ${state}`} style={{ height: `${((value ?? 0) / max) * 100}%` }} />
              </div>
            );
          })}
        </div>
      </div>
      <div className="chart-labels num">
        {sizes.map((size) => (
          <span key={size} className={shown === size ? "is-shown" : ""}>
            {formatBytes(size)}
          </span>
        ))}
      </div>
    </figure>
  );
}
