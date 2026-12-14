import { ipcRouters, listeners } from "@/core/IpcRouter";

type DiagnosticsRouters = {
  DIAGNOSTICS?: {
    exportReport?: IpcRouter;
  };
};

type DiagnosticsListeners = Record<string, Listener | undefined>;

// IpcRouter.ts 由后端分支 feat/diagnostics-export-core 注册。合并前按冻结契约
// 回退到同一 path / event，避免前端分支改动共享路由文件；后端注册落地后自动生效。
export const diagnosticsExportRouter: IpcRouter = (
  ipcRouters as unknown as DiagnosticsRouters
).DIAGNOSTICS?.exportReport ?? {
  path: "diagnostics/export",
  controller: "diagnosticsController.exportReport"
};

export const diagnosticsProgressListener: Listener = (
  listeners as DiagnosticsListeners
).diagnosticsProgress ?? {
  listenerMethod: "diagnostics.progress",
  channel: "diagnostics:progress"
};
