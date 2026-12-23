import { LinkBadge } from "../link/LinkBadge";
import type { Link } from "../link/useLink";

export type Tab = "test" | "history";

const TABS: { id: Tab; label: string }[] = [
  { id: "test", label: "Test" },
  { id: "history", label: "History" },
];

export function Header({ tab, onTab, link }: { tab: Tab; onTab: (tab: Tab) => void; link: Link }) {
  return (
    <header className="app-header">
      <span className="app-logo">pulse</span>
      <nav className="app-tabs" role="tablist">
        {TABS.map((t) => (
          <button
            key={t.id}
            role="tab"
            aria-selected={tab === t.id}
            className="app-tab"
            onClick={() => onTab(t.id)}
          >
            {t.label}
          </button>
        ))}
      </nav>
      <LinkBadge link={link} />
    </header>
  );
}
