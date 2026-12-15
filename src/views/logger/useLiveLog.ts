import { onListener, request } from "@/utils/ipcUtils";
import { ElMessage } from "element-plus";
import { ref } from "vue";
import { LogFormat, LogRecord } from "./log";
import { appendLogLines, parseLogSnapshot, trimLogRecords } from "./stream";

export type LiveLogOptions = {
  /** Current log format; may change with the selected tunnel/provider. */
  format: () => LogFormat;
  /** Tunnel whose log is shown. Omitted for the application log. */
  tunnelId?: () => string | undefined;
  /** Routes for subscribe/unsubscribe and one-shot snapshots. */
  watchRoute: IpcRouter;
  unwatchRoute: IpcRouter;
  snapshotRoute: IpcRouter;
  chunkListener: Listener;
  /** Called after a snapshot replaces the record list. */
  onSnapshot?: () => void;
};

/**
 * Shared live-log state for the application log page and the tunnel log
 * drawer.
 *
 * Live mode subscribes to the backend stream: the watch response is the file
 * tail at subscription time, and `tunnel:log`/`app:log` chunks append lines
 * written afterwards. Chunks that race ahead of the snapshot response are
 * buffered per subscription epoch and applied in order, so no line is lost or
 * duplicated across a (re)subscribe.
 */
export const useLiveLog = (options: LiveLogOptions) => {
  const records = ref<Array<LogRecord>>([]);
  const loading = ref(false);
  const live = ref(true);

  const isAppLog = () => !options.tunnelId;
  const currentId = () => options.tunnelId?.();
  const params = (id: string | undefined) =>
    id ? { tunnelId: id } : undefined;

  // Subscription state. `session` invalidates in-flight responses when the
  // drawer closes or switches tunnels before a watch request completes.
  let session = 0;
  let epoch: number | null = null;
  let snapshotPending = false;
  let pendingChunks: Array<LogStreamChunk> = [];
  let watchingId: string | undefined;
  let watchingApp = false;
  // Waiting for an unwatch before subscribing again keeps a rapid off/on
  // toggle from letting the old unwatch land after the new watch.
  let pendingUnwatch: Promise<unknown> | null = null;
  const cleanups: Array<() => void> = [];

  const applySnapshot = (content: string) => {
    records.value = trimLogRecords(
      parseLogSnapshot(content ?? "", options.format())
    );
    loading.value = false;
    options.onSnapshot?.();
  };

  const applyChunk = (chunk: LogStreamChunk) => {
    if (chunk.reset) {
      // The tunnel restarted and recreated its log file.
      records.value = [];
    }
    if (chunk.lines.length > 0) {
      records.value = appendLogLines(
        records.value,
        chunk.lines,
        options.format()
      );
    }
  };

  const unsubscribe = (id: string | undefined) => {
    // A failed unwatch only leaves a harmless backend subscription that the
    // next watch replaces.
    pendingUnwatch = request(options.unwatchRoute, params(id)).catch(() => {});
  };

  const stopWatching = () => {
    const id = watchingId;
    const wasApp = watchingApp;
    watchingId = undefined;
    watchingApp = false;
    session += 1;
    snapshotPending = false;
    pendingChunks = [];
    epoch = null;
    if (wasApp) {
      unsubscribe(undefined);
    } else if (id) {
      unsubscribe(id);
    }
  };

  const startLive = () => {
    const id = currentId();
    if (!isAppLog() && !id) return;

    const mySession = ++session;
    watchingId = id;
    watchingApp = isAppLog();
    snapshotPending = true;
    pendingChunks = [];
    loading.value = true;

    const gate = pendingUnwatch;
    pendingUnwatch = null;

    const sendWatch = () => {
      if (mySession !== session) return;
      request<LogWatchSnapshot>(options.watchRoute, params(id))
        .then(resp => {
          if (resp?.bizCode !== "A1000") {
            if (mySession === session) {
              snapshotPending = false;
              loading.value = false;
              ElMessage({ type: "error", message: resp?.message });
            }
            return;
          }
          if (mySession !== session) {
            // Closed or switched while the request was in flight: the backend
            // subscription it just created must be released.
            unsubscribe(id);
            return;
          }
          epoch = resp.data?.epoch ?? null;
          applySnapshot(resp.data?.content ?? "");
          snapshotPending = false;
          const buffered = pendingChunks.splice(0);
          for (const chunk of buffered) {
            if (chunk.epoch === epoch) {
              applyChunk(chunk);
            }
          }
        })
        .catch(error => {
          if (mySession !== session) return;
          snapshotPending = false;
          loading.value = false;
          ElMessage({ type: "error", message: String(error) });
        });
    };

    if (gate) {
      gate.then(sendWatch);
    } else {
      sendWatch();
    }
  };

  /** One-shot read used while live mode is off and for manual refreshes. */
  const loadSnapshot = () => {
    const id = currentId();
    if (!isAppLog() && !id) return;

    const mySession = session;
    loading.value = true;
    request<string>(options.snapshotRoute, params(id))
      .then(resp => {
        if (mySession !== session || live.value) return;
        if (resp?.bizCode !== "A1000") {
          loading.value = false;
          return;
        }
        applySnapshot(typeof resp.data === "string" ? resp.data : "");
      })
      .catch(() => {
        if (mySession === session) {
          loading.value = false;
        }
      });
  };

  /** Loads the log according to the current mode. */
  const refresh = () => {
    if (live.value) {
      startLive();
    } else {
      loadSnapshot();
    }
  };

  const clear = () => {
    session += 1;
    snapshotPending = false;
    pendingChunks = [];
    epoch = null;
    records.value = [];
    loading.value = false;
  };

  cleanups.push(
    onListener(options.chunkListener, (chunk: LogStreamChunk) => {
      if (!live.value) return;
      if (isAppLog()) {
        if (chunk.tunnelId !== undefined) return;
      } else if (chunk.tunnelId !== currentId()) {
        return;
      }
      if (snapshotPending) {
        pendingChunks.push(chunk);
        return;
      }
      if (epoch !== null && chunk.epoch !== epoch) return;
      applyChunk(chunk);
    })
  );

  const dispose = () => {
    stopWatching();
    clear();
    cleanups.splice(0).forEach(off => off());
  };

  return {
    records,
    loading,
    live,
    startLive,
    stopWatching,
    loadSnapshot,
    refresh,
    clear,
    dispose
  };
};
