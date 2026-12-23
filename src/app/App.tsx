import { useState } from "react";
import { TestView } from "../benchmark/TestView";
import { useBenchmark } from "../benchmark/useBenchmark";
import { HistoryView } from "../history/HistoryView";
import { useHistory } from "../history/useHistory";
import { useLink } from "../link/useLink";
import { Header, type Tab } from "./Header";
import "./app.css";

/** The window: a header with the link and tabs, then the open tab. State lives in hooks, one per domain. */
export function App() {
  const [tab, setTab] = useState<Tab>("test");
  const link = useLink();
  const history = useHistory();
  const bench = useBenchmark(history.reload);

  return (
    <div className="app">
      <Header tab={tab} onTab={setTab} link={link} />
      <main className="app-main">
        {tab === "test" ? <TestView link={link} history={history} bench={bench} /> : <HistoryView history={history} />}
      </main>
    </div>
  );
}
