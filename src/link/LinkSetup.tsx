import type { FormEvent } from "react";
import { Button } from "../ui/Button";
import type { Link } from "./useLink";
import "./link.css";

/** Shown until the card is connected: where MemProcFS is, which device, and Connect. */
export function LinkSetup({ link }: { link: Link }) {
  const { status } = link;
  const submit = (event: FormEvent) => {
    event.preventDefault();
    link.connect();
  };

  return (
    <form className="link-setup panel" onSubmit={submit}>
      <h2 className="link-title">Connect the DMA card</h2>
      <p className="link-lead">Pulse reads the gaming PC's RAM through MemProcFS. It never writes to it.</p>

      <div className="field">
        <span className="field-label">MemProcFS folder</span>
        <div className="link-row">
          <span className={`link-path ${status.library ? "" : "is-missing"}`}>
            {status.library ?? "No folder with vmm.dll yet"}
          </span>
          <Button onClick={link.chooseLibrary}>Choose</Button>
        </div>
      </div>

      <label className="field">
        <span className="field-label">Device</span>
        <input
          className="input"
          value={link.device}
          onChange={(e) => link.setDevice(e.target.value)}
          spellCheck={false}
          placeholder="fpga"
        />
      </label>

      {link.error && <p className="error">{link.error}</p>}

      <Button type="submit" variant="primary" disabled={link.connecting || !status.library}>
        {link.connecting ? "Connecting" : "Connect"}
      </Button>
    </form>
  );
}
