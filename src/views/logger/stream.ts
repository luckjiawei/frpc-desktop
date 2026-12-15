import { LogFormat, LogRecord, parseLogLine } from "./log";

/** Upper bound on records kept in a log view. */
export const MAX_LOG_RECORDS = 2000;

let recordSeq = 0;

const nextRecordId = () => `stream-${++recordSeq}`;

/** Parses streamed lines, giving every record a process-unique key. */
export const parseLogLines = (
  lines: Array<string>,
  format: LogFormat
): Array<LogRecord> =>
  lines
    .filter(line => line.trim().length > 0)
    .map(line => parseLogLine(line, format, nextRecordId()));

/** Parses a snapshot (full file tail) with the same unique keys. */
export const parseLogSnapshot = (
  content: string,
  format: LogFormat
): Array<LogRecord> =>
  content ? parseLogLines(content.split(/\r?\n/), format) : [];

/** Keeps only the newest records so long-running live views stay bounded. */
export const trimLogRecords = (records: Array<LogRecord>) =>
  records.length > MAX_LOG_RECORDS
    ? records.slice(records.length - MAX_LOG_RECORDS)
    : records;

export const appendLogLines = (
  current: Array<LogRecord>,
  lines: Array<string>,
  format: LogFormat
) => {
  const next = parseLogLines(lines, format);
  if (next.length === 0) return current;
  return trimLogRecords(current.concat(next));
};
