import { open } from "@tauri-apps/plugin-dialog";
import { useCallback, useEffect, useState } from "react";
import { linkApi, type LinkStatus } from "./api";

const DEVICE_KEY = "pulse.device";
const OFFLINE: LinkStatus = { connected: false, device: null, ramBytes: 0, library: null };

export type Link = ReturnType<typeof useLink>;

/** The DMA device as the interface sees it: status, the device string, and the actions on it. */
export function useLink() {
  const [status, setStatus] = useState<LinkStatus>(OFFLINE);
  const [device, setDevice] = useState(() => localStorage.getItem(DEVICE_KEY) ?? "fpga");
  const [connecting, setConnecting] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    linkApi.status().then(setStatus, (e) => setError(String(e)));
  }, []);

  const run = useCallback(async (action: () => Promise<LinkStatus>) => {
    setError(null);
    try {
      setStatus(await action());
    } catch (e) {
      setError(String(e));
    }
  }, []);

  const connect = useCallback(async () => {
    localStorage.setItem(DEVICE_KEY, device);
    setConnecting(true);
    await run(() => linkApi.connect(device));
    setConnecting(false);
  }, [device, run]);

  const disconnect = useCallback(() => run(linkApi.disconnect), [run]);

  const chooseLibrary = useCallback(async () => {
    const folder = await open({ directory: true, title: "Folder that holds vmm.dll" });
    if (typeof folder === "string") await run(() => linkApi.chooseLibrary(folder));
  }, [run]);

  return { status, device, setDevice, connecting, error, connect, disconnect, chooseLibrary };
}
