import { formatBytes, formatRate } from "../results/format";
import type { Progress } from "./api";

/** The running test: the speed right now, which size, and how far along the whole run is. */
export function LiveMeter({ progress }: { progress: Progress | null }) {
  if (!progress) {
    return (
      <div className="meter">
        <span className="meter-value num is-waiting">Warming up</span>
      </div>
    );
  }
  const sizeShare = Math.min(1, progress.elapsedMs / progress.totalMs);
  const runShare = (progress.step + sizeShare) / progress.steps;
  return (
    <div className="meter">
      <div className="meter-head">
        <span className="meter-value num">
          {formatRate(progress.mibPerS)}
          <span className="meter-unit">MiB/s</span>
        </span>
        <span className="meter-step num">
          Reading {formatBytes(progress.size)}, size {progress.step + 1} of {progress.steps}
        </span>
      </div>
      <div
        className="meter-track"
        role="progressbar"
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={Math.round(runShare * 100)}
      >
        <div className="meter-fill" style={{ transform: `scaleX(${runShare})` }} />
      </div>
    </div>
  );
}
