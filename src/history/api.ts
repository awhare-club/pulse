import { invoke } from "@tauri-apps/api/core";
import type { SizeResult } from "../benchmark/api";

export type Run = {
  id: string;
  startedAt: number;
  device: string;
  ramBytes: number;
  secondsPerSize: number;
  stopped: boolean;
  results: SizeResult[];
};

export const historyApi = {
  list: () => invoke<Run[]>("history_list"),
  clear: () => invoke<void>("history_clear"),
};
