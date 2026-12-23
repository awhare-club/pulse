import { invoke } from "@tauri-apps/api/core";

export type LinkStatus = {
  connected: boolean;
  device: string | null;
  ramBytes: number;
  /** the folder holding vmm.dll, when pulse found one */
  library: string | null;
};

export const linkApi = {
  status: () => invoke<LinkStatus>("link_status"),
  connect: (device: string) => invoke<LinkStatus>("link_connect", { device }),
  disconnect: () => invoke<LinkStatus>("link_disconnect"),
  chooseLibrary: (folder: string) => invoke<LinkStatus>("link_choose_library", { folder }),
};
