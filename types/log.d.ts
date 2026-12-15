/** Snapshot returned when a log view starts watching a file. */
interface LogWatchSnapshot {
  /** Subscription epoch; streamed chunks echo the epoch they belong to. */
  epoch: number;
  content: string;
}

/** Batched log lines pushed from the backend while a log view is watching. */
interface LogStreamChunk {
  epoch: number;
  lines: Array<string>;
  /** Present on `tunnel:log` chunks; absent for application logs. */
  tunnelId?: string;
  /** The tunnel restarted and recreated its log file; drop existing lines. */
  reset?: boolean;
}
