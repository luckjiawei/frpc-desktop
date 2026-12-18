import { ipcRouters, listeners } from "@/core/IpcRouter";
import { on, onListener, request, send } from "@/utils/ipcUtils";
import { defineStore } from "pinia";

const ACTIVITY_EVENTS = [
  "pointerdown",
  "pointermove",
  "keydown",
  "wheel",
  "touchstart"
] as const;

let activityBound = false;
let lastActivityAt = Date.now();
/** Last lock state confirmed to the backend; avoids duplicate IPC sends. */
let reportedLocked: boolean | null = null;

/**
 * App-lock state. The password itself never reaches this store: the renderer
 * only learns whether a password is configured and asks the backend to verify
 * what the user types.
 */
export const useAppLockStore = defineStore("appLock", {
  state: () => ({
    /** Status has been read from the backend at least once. */
    ready: false,
    enabled: false,
    lockOnStartup: true,
    /** Minutes of inactivity before locking; 0 disables auto-lock. */
    autoLockMinutes: 0,
    locked: false
  }),
  actions: {
    init() {
      on(
        ipcRouters.SYSTEM.getAppLockStatus,
        (data: AppLockStatus) => {
          // Only the first status decides whether to show the lock screen at
          // launch; later refreshes (after changing the password in Settings)
          // must not lock the app that is currently open.
          const firstStatus = !this.ready;
          this.enabled = Boolean(data?.enabled);
          this.lockOnStartup = data?.lockOnStartup !== false;
          this.autoLockMinutes = Number(data?.autoLockMinutes) || 0;
          lastActivityAt = Date.now();
          this.ready = true;
          if (!this.enabled) {
            this.locked = false;
          } else if (firstStatus) {
            // The backend owns the initial lock decision: it starts locked
            // when "lock on startup" is enabled or when the app was locked
            // the last time it exited, so killing the process cannot bypass
            // the lock screen.
            this.locked = Boolean(data?.locked);
          }
          this.reportLockState();
        },
        () => {
          // The lock cannot be verified without backend status, so do not
          // strand the user on a blank window. Do not report an unlocked
          // state here either: a failed status read must not clear the
          // persisted lock.
          this.enabled = false;
          this.locked = false;
          this.ready = true;
        }
      );
      onListener(listeners.appLock, () => this.lock());
      this.bindActivityTracking();
      send(ipcRouters.SYSTEM.getAppLockStatus);
    },
    bindActivityTracking() {
      if (activityBound) {
        return;
      }
      activityBound = true;
      const noteActivity = () => {
        if (!this.locked) {
          lastActivityAt = Date.now();
        }
      };
      ACTIVITY_EVENTS.forEach(event =>
        window.addEventListener(event, noteActivity, { passive: true })
      );
      window.setInterval(() => this.checkAutoLock(), 1000);
    },
    checkAutoLock() {
      if (
        !this.ready ||
        !this.enabled ||
        this.locked ||
        this.autoLockMinutes <= 0
      ) {
        return;
      }
      if (Date.now() - lastActivityAt >= this.autoLockMinutes * 60_000) {
        this.locked = true;
        this.reportLockState();
      }
    },
    refresh() {
      send(ipcRouters.SYSTEM.getAppLockStatus);
    },
    /**
     * Mirror the lock state to the backend so tray actions cannot start or
     * stop tunnels while the lock screen is showing.
     */
    reportLockState() {
      if (reportedLocked === this.locked) {
        return;
      }
      reportedLocked = this.locked;
      send(ipcRouters.SYSTEM.setAppLockState, { locked: this.locked });
    },
    lock() {
      if (this.enabled) {
        this.locked = true;
        this.reportLockState();
      }
    },
    async unlock(password: string): Promise<boolean> {
      try {
        const response = await request<boolean>(
          ipcRouters.SYSTEM.verifyAppLockPassword,
          { password }
        );
        if (response.bizCode === "A1000") {
          lastActivityAt = Date.now();
          this.locked = false;
          this.reportLockState();
          return true;
        }
      } catch {
        // Transport errors keep the lock screen up; the user can retry.
      }
      return false;
    }
  }
});
