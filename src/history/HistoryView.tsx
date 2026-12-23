import { useState } from "react";
import { changes } from "../results/compare";
import { formatBytes, formatDate, formatRate } from "../results/format";
import { ResultActions } from "../results/ResultActions";
import { ResultsTable } from "../results/ResultsTable";
import { SpeedChart } from "../results/SpeedChart";
import { Button } from "../ui/Button";
import type { History } from "./useHistory";
import "./history.css";

const best = (mibs: number[]) => Math.max(...mibs);

/** The History tab: past runs on the left, the open one on the right. */
export function HistoryView({ history }: { history: History }) {
  const [openId, setOpenId] = useState<string | null>(null);
  const [confirming, setConfirming] = useState(false);
  const run = history.runs.find((r) => r.id === openId) ?? history.runs[0];

  if (!run) {
    return <p className="history-empty">Finished tests show up here, so you can compare cables, ports and firmware.</p>;
  }

  const clear = async () => {
    if (!confirming) return setConfirming(true);
    await history.clear();
    setConfirming(false);
  };

  return (
    <div className="history">
      <aside className="history-list">
        <ul>
          {history.runs.map((r) => (
            <li key={r.id}>
              <button className="history-item" aria-current={r.id === run.id} onClick={() => setOpenId(r.id)}>
                <span className="history-date">{formatDate(r.startedAt)}</span>
                <span className="history-meta num">
                  {r.device}, best {formatRate(best(r.results.map((x) => x.mibPerS)))} MiB/s
                </span>
              </button>
            </li>
          ))}
        </ul>
        <Button onClick={clear} onBlur={() => setConfirming(false)}>
          {confirming ? "Click again to clear" : "Clear history"}
        </Button>
      </aside>
      <section className="history-detail">
        <div className="history-head">
          <div>
            <h2 className="history-title">{formatDate(run.startedAt)}</h2>
            <p className="history-sub num">
              {run.device}, {formatBytes(run.ramBytes)} RAM, {run.secondsPerSize} s per size
              {run.stopped ? ", stopped early" : ""}
            </p>
          </div>
          <ResultActions run={run} />
        </div>
        <div className="panel history-card">
          <SpeedChart sizes={run.results.map((r) => r.size)} results={run.results} />
        </div>
        <div className="panel history-card">
          <ResultsTable results={run.results} change={changes(run, history.runs)} />
        </div>
      </section>
    </div>
  );
}
