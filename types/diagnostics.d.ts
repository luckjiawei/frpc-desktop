/** 诊断报告导出的实例范围 */
type DiagnosticsScope = "current" | "all";

/** 诊断报告导出的日志时间窗 */
type DiagnosticsLogRange = "1h" | "24h" | "7d";

/** diagnostics/export 请求参数 */
interface DiagnosticsExportPayload {
  scope: DiagnosticsScope;
  instanceId?: string;
  logRange: DiagnosticsLogRange;
  strictPrivacy: boolean;
  targetDir?: string;
}

/** 报告内实际打包的数量统计 */
interface DiagnosticsExportCounts {
  instances: number;
  logFiles: number;
  redactedFields: number;
}

/** diagnostics/export 返回数据 */
interface DiagnosticsExportResult {
  filePath: string;
  fileName: string;
  sizeBytes: number;
  counts: DiagnosticsExportCounts;
}

/** diagnosticsProgress 事件负载 */
interface DiagnosticsExportProgress {
  stage: string;
  percent: number;
}
