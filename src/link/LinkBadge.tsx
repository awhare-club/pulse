import { formatBytes } from "../results/format";
import { Button } from "../ui/Button";
import type { Link } from "./useLink";
import "./link.css";

/** The header's right side: is the card connected, to what, and a way out. */
export function LinkBadge({ link }: { link: Link }) {
  const { status } = link;
  return (
    <div className="link-badge">
      <span className={`link-dot ${status.connected ? "is-on" : ""}`} aria-hidden />
      {status.connected ? (
        <>
          <span>{status.device}</span>
          <span className="link-meta num">{formatBytes(status.ramBytes)} RAM</span>
          <Button onClick={link.disconnect}>Disconnect</Button>
        </>
      ) : (
        <span className="link-meta">{link.connecting ? "Connecting" : "Not connected"}</span>
      )}
    </div>
  );
}
