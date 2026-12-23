import { useCallback, useEffect, useState } from "react";
import { historyApi, type Run } from "./api";

export type History = ReturnType<typeof useHistory>;

/** Runs kept on this PC, newest first. */
export function useHistory() {
  const [runs, setRuns] = useState<Run[]>([]);

  const reload = useCallback(() => {
    historyApi.list().then(setRuns, () => setRuns([]));
  }, []);

  const clear = useCallback(async () => {
    await historyApi.clear();
    setRuns([]);
  }, []);

  useEffect(reload, [reload]);

  return { runs, reload, clear };
}
