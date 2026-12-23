import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { Run } from "../history/api";

export type Latency = { meanUs: number; medianUs: number; p99Us: number; maxUs: number };

export type SizeResult = {
  size: number;
  bytes: number;
  reads: number;
  failed: number;
  seconds: number;
  mibPerS: number;
  readsPerS: number;
  latency: Latency;
};

export type Plan = { sizes: number[]; secondsPerSize: number };

export type Progress = {
  step: number;
  steps: number;
  size: number;
  elapsedMs: number;
  totalMs: number;
  /** throughput over the last moment, not the size's average */
  mibPerS: number;
  finished: SizeResult[];
};

export type Done = { run: Run | null; stopped: boolean; error: string | null };

export const benchmarkApi = {
  start: (plan: Plan) => invoke<void>("benchmark_start", { plan }),
  stop: () => invoke<void>("benchmark_stop"),
  onProgress: (handle: (p: Progress) => void): Promise<UnlistenFn> =>
    listen<Progress>("benchmark://progress", (e) => handle(e.payload)),
  onDone: (handle: (d: Done) => void): Promise<UnlistenFn> =>
    listen<Done>("benchmark://done", (e) => handle(e.payload)),
};
