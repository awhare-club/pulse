import { invoke } from "@tauri-apps/api/core";
import { save } from "@tauri-apps/plugin-dialog";
import type { Run } from "../history/api";

/** Asks where to save, then writes JSON or CSV by the extension picked. False when the member cancels. */
export async function exportRun(run: Run): Promise<boolean> {
  const stamp = new Date(run.startedAt).toISOString().slice(0, 16).replace(/[T:]/g, "-");
  const path = await save({
    defaultPath: `pulse-${stamp}.csv`,
    filters: [
      { name: "CSV", extensions: ["csv"] },
      { name: "JSON", extensions: ["json"] },
    ],
  });
  if (!path) return false;
  const format = path.toLowerCase().endsWith(".json") ? "json" : "csv";
  await invoke("report_save", { path, format, run });
  return true;
}
