import type { History } from "../history/useHistory";
import { LinkSetup } from "../link/LinkSetup";
import type { Link } from "../link/useLink";
import { changes } from "../results/compare";
import { ResultActions } from "../results/ResultActions";
import { ResultsTable } from "../results/ResultsTable";
import { SpeedChart } from "../results/SpeedChart";
import { LiveMeter } from "./LiveMeter";
import { PlanPanel } from "./PlanPanel";
import type { Benchmark } from "./useBenchmark";

/** The Test tab: the plan on the left; on the right, connect first, then the live run and its result. */
export function TestView({ link, history, bench }: { link: Link; history: History; bench: Benchmark }) {
  const { plan, setPlan } = bench;
  const connected = link.status.connected;
  const run = bench.lastRun;
  const chartSizes = bench.running ? bench.sizes : (run?.results.map((r) => r.size) ?? plan.sizes);
  const live = bench.progress ? { size: bench.progress.size, mibPerS: bench.progress.mibPerS } : undefined;

  return (
    <div className="test">
      <PlanPanel
        plan={plan}
        onPlan={setPlan}
        running={bench.running}
        canStart={connected}
        onStart={() => bench.start(plan)}
        onStop={bench.stop}
      />
      <section className="test-main">
        {!connected && !bench.running ? (
          <div className="test-center">
            <LinkSetup link={link} />
          </div>
        ) : (
          <>
            {bench.running && <LiveMeter progress={bench.progress} />}
            {bench.error && <p className="error">{bench.error}</p>}
            <div className="panel test-card">
              <SpeedChart
                sizes={chartSizes}
                results={bench.running ? (bench.progress?.finished ?? []) : (run?.results ?? [])}
                live={live}
              />
            </div>
            {run && !bench.running ? (
              <div className="panel test-card">
                <div className="test-card-head">
                  <h2 className="test-title">Last run{run.stopped ? ", stopped early" : ""}</h2>
                  <ResultActions run={run} />
                </div>
                <ResultsTable results={run.results} change={changes(run, history.runs)} />
              </div>
            ) : (
              !bench.running && <p className="test-empty">Start a test to fill the chart, one bar per read size.</p>
            )}
          </>
        )}
      </section>
    </div>
  );
}
