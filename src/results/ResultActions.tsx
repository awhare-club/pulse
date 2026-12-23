import { writeText } from "@tauri-apps/plugin-clipboard-manager";
import { useState } from "react";
import type { Run } from "../history/api";
import { Button } from "../ui/Button";
import { exportRun } from "./api";
import { summary } from "./summary";

/** Copy and Export for one run, with a short confirmation that names what happened. */
export function ResultActions({ run }: { run: Run }) {
  const [note, setNote] = useState<string | null>(null);

  const flash = (text: string) => {
    setNote(text);
    window.setTimeout(() => setNote(null), 2000);
  };

  const copy = async () => {
    try {
      await writeText(summary(run));
      flash("Copied");
    } catch (e) {
      flash(String(e));
    }
  };

  const exportFile = async () => {
    try {
      if (await exportRun(run)) flash("Exported");
    } catch (e) {
      flash(String(e));
    }
  };

  return (
    <div className="results-actions">
      {note && <span className="results-note" role="status">{note}</span>}
      <Button onClick={copy}>Copy</Button>
      <Button onClick={exportFile}>Export</Button>
    </div>
  );
}
