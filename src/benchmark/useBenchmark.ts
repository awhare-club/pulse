import { useCallback, useEffect, useRef, useState } from "react";
import type { Run } from "../history/api";
import { benchmarkApi, type Plan, type Progress } from "./api";
import { DEFAULT_PLAN } from "./presets";

export type Benchmark = ReturnType<typeof useBenchmark>;

/**
 * The plan, a test in flight and the last one that finished. Lives in App, not the Test tab, so a
 * run keeps going and stays visible while the member looks at History. `onFinished` runs after a run is saved.
 */
export function useBenchmark(onFinished: () => void) {
  const [plan, setPlan] = useState<Plan>(DEFAULT_PLAN);
  const [running, setRunning] = useState(false);
  const [sizes, setSizes] = useState<number[]>([]);
  const [progress, setProgress] = useState<Progress | null>(null);
  const [lastRun, setLastRun] = useState<Run | null>(null);
  const [error, setError] = useState<string | null>(null);
  const finished = useRef(onFinished);
  finished.current = onFinished;

  useEffect(() => {
    const progressOff = benchmarkApi.onProgress(setProgress);
    const doneOff = benchmarkApi.onDone((done) => {
      setRunning(false);
      setProgress(null);
      if (done.run) setLastRun(done.run);
      setError(done.error ?? (done.stopped && !done.run ? "Stopped before the first size finished." : null));
      finished.current();
    });
    return () => {
      progressOff.then((off) => off());
      doneOff.then((off) => off());
    };
  }, []);

  const start = useCallback(async (plan: Plan) => {
    setError(null);
    setProgress(null);
    setSizes(plan.sizes);
    try {
      await benchmarkApi.start(plan);
      setRunning(true);
    } catch (e) {
      setError(String(e));
    }
  }, []);

  const stop = useCallback(() => benchmarkApi.stop(), []);

  return { plan, setPlan, running, sizes, progress, lastRun, error, start, stop };
}
