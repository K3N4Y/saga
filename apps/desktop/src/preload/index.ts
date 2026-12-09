import { contextBridge } from "electron";
import type { DesktopApi } from "../shared/api";

const api: DesktopApi = {
  platform: process.platform,
};

contextBridge.exposeInMainWorld("saga", api);
