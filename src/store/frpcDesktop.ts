import i18n from "@/lang";
import { on, onListener, request, send } from "@/utils/ipcUtils";
import { renderMarkdown } from "@/utils/markdown";
import { isNewerVersion } from "@/utils/version";
import { ElLoading, ElMessage, ElMessageBox } from "element-plus";
import { defineStore } from "pinia";
import { h } from "vue";
import { ipcRouters, listeners } from "@/core/IpcRouter";
import pkg from "../../package.json";

const RELEASE_PAGE = "https://github.com/luckjiawei/frpc-desktop/releases";

const releaseUrl = (version?: string | null) => {
  const normalized = (version || "").replace(/^v/i, "").trim();
  return normalized
    ? `${RELEASE_PAGE}/tag/v${normalized}`
    : `${RELEASE_PAGE}/latest`;
};

export const useFrpcDesktopStore = defineStore("frpcDesktop", {
  state: () => ({
    versions: [] as FrpcVersion[],
    lastRelease: null as Record<string, any> | null,
    language: null,
    updateInfo: null as AppUpdateInfo | null,
    checkingUpdate: false,
    installingUpdate: false
  }),
  getters: {
    /** 已下载的 frpc 版本（不含 cloudflared） */
    downloadedVersions: state =>
      state.versions.filter(v => (v.provider ?? "frpc") === "frpc"),
    downloadedCloudflaredVersions: state =>
      state.versions.filter(v => v.provider === "cloudflared"),
    frpcDesktopLastRelease: state => state.lastRelease,
    frpcDesktopLanguage: state => state.language,
    /** 应用内更新清单优先；回退到 GitHub Release 检查的结果 */
    frpcDesktopLatestVersion(state): string | null {
      if (state.updateInfo?.available && state.updateInfo.version) {
        return state.updateInfo.version.replace(/^v/i, "");
      }
      const tagName = state.lastRelease?.["tag_name"];
      return tagName ? String(tagName).replace(/^v/i, "") : null;
    },
    frpcDesktopHasUpdate(): boolean {
      const latest = this.frpcDesktopLatestVersion;
      return !!latest && isNewerVersion(latest, pkg.version);
    }
  },
  actions: {
    onListenerDownloadedVersion() {
      on(ipcRouters.VERSION.getDownloadedVersions, data => {
        this.versions = data;
      });
    },
    refreshDownloadedVersion() {
      send(ipcRouters.VERSION.getDownloadedVersions);
    },
    /**
     * 展示版本弹窗。应用内更新可用时确认按钮直接安装；否则打开下载页。
     */
    showUpdateDialog(options: {
      version: string;
      notes?: string | null;
      canAutoUpdate: boolean;
      htmlUrl?: string;
    }) {
      const version = options.version.replace(/^v/i, "");
      const url = options.htmlUrl || releaseUrl(version);
      const notes = (options.notes || "").trim();
      const summary = notes || i18n.global.t("about.update.autoHint");
      const markdown = `${summary}\n\n[${i18n.global.t("about.update.viewRelease")}](${url})`;
      const content = h(
        "div",
        { class: "release-notes" },
        renderMarkdown(markdown, {
          onLinkClick: link => send(ipcRouters.SYSTEM.openUrl, { url: link })
        })
      );

      ElMessageBox.alert(
        content,
        i18n.global.t("about.update.newVersion", { version: `v${version}` }),
        {
          showCancelButton: true,
          cancelButtonText: options.canAutoUpdate
            ? i18n.global.t("about.update.later")
            : i18n.global.t("common.close"),
          confirmButtonText: options.canAutoUpdate
            ? i18n.global.t("about.update.install")
            : i18n.global.t("about.update.download"),
          closeOnClickModal: false
        }
      )
        .then(() => {
          if (options.canAutoUpdate) {
            this.installUpdate();
          } else {
            send(ipcRouters.SYSTEM.openUrl, { url });
          }
        })
        .catch(() => {
          // 用户取消
        });
    },
    /**
     * GitHub Release 检查。用于应用内更新不可用或清单请求失败时回退，
     * 只提示新版本并打开下载页，不执行安装。
     */
    async checkGithubRelease(manual: boolean) {
      try {
        const res = await request<{ manual: boolean; version: any }>(
          ipcRouters.SYSTEM.getFrpcDesktopGithubLastRelease,
          { manual }
        );
        if (res.bizCode !== "A1000") {
          throw new Error(res.message);
        }

        const release = res.data?.version;
        if (!release) {
          throw new Error("No release found");
        }
        this.lastRelease = release;

        // tagName相对固定
        const tagName = String(release["tag_name"] || "").replace(/^v/i, "");
        if (!tagName) {
          return;
        }

        if (isNewerVersion(tagName, pkg.version)) {
          this.showUpdateDialog({
            version: tagName,
            notes: release.body,
            canAutoUpdate: false,
            htmlUrl: release["html_url"]
          });
        } else if (manual) {
          ElMessage({
            message: i18n.global.t("about.tips.latestVersion"),
            type: "success"
          });
        }
      } catch {
        if (manual) {
          ElMessage({
            message: i18n.global.t("about.update.checkFailed"),
            type: "error"
          });
        }
      }
    },
    async checkNewVersion(manual: boolean) {
      if (this.checkingUpdate || this.installingUpdate) {
        return;
      }
      this.checkingUpdate = true;
      try {
        const res = await request<AppUpdateInfo>(ipcRouters.SYSTEM.checkUpdate);
        if (res.bizCode !== "A1000" || !res.data) {
          throw new Error(res.message);
        }

        const info = res.data;
        if (!info.supported) {
          await this.checkGithubRelease(manual);
          return;
        }

        this.updateInfo = info;
        // 应用内更新结果优先，避免残留的回退结果影响版本展示
        this.lastRelease = null;
        if (!info.available || !info.version) {
          if (manual) {
            ElMessage({
              message: i18n.global.t("about.tips.latestVersion"),
              type: "success"
            });
          }
          return;
        }

        this.showUpdateDialog({
          version: info.version,
          notes: info.body,
          canAutoUpdate: true
        });
      } catch {
        // 开发模式、清单缺失或网络异常时退回 GitHub 检查
        await this.checkGithubRelease(manual);
      } finally {
        this.checkingUpdate = false;
      }
    },
    async installUpdate() {
      if (this.installingUpdate) {
        return;
      }
      this.installingUpdate = true;

      const loading = ElLoading.service({
        lock: true,
        text: i18n.global.t("about.update.preparing")
      });
      let received = 0;
      let total: number | null = null;
      const off = onListener(
        listeners.updateProgress,
        (progress: AppUpdateProgress) => {
          if (!progress) {
            return;
          }
          if (progress.event === "progress") {
            received += progress.chunkLength ?? 0;
            if (progress.contentLength) {
              total = progress.contentLength;
            }
            loading.setText(
              total
                ? i18n.global.t("about.update.downloading", {
                    percent: Math.min(100, Math.round((received / total) * 100))
                  })
                : i18n.global.t("about.update.downloadingUnknown")
            );
          } else if (progress.event === "installing") {
            loading.setText(i18n.global.t("about.update.installing"));
          } else if (progress.event === "installed") {
            loading.setText(i18n.global.t("about.update.restarting"));
          }
        }
      );

      try {
        const res = await request<{ installed: boolean; reason?: string }>(
          ipcRouters.SYSTEM.installUpdate
        );
        if (res.bizCode !== "A1000") {
          throw new Error(res.message);
        }

        if (res.data?.installed) {
          window.setTimeout(() => {
            loading.close();
            send(ipcRouters.SYSTEM.relaunchApp);
          }, 1200);
          return;
        }

        loading.close();
        this.updateInfo = null;
        ElMessage({
          message: i18n.global.t("about.tips.latestVersion"),
          type: "success"
        });
      } catch (err) {
        loading.close();
        const message = err instanceof Error ? err.message : String(err);
        ElMessageBox.alert(
          i18n.global.t("about.update.failed", { message }),
          i18n.global.t("about.update.failedTitle"),
          {
            confirmButtonText: i18n.global.t("common.close")
          }
        ).catch(() => {
          // 用户关闭提示
        });
      } finally {
        off();
        this.installingUpdate = false;
      }
    },
    onListenerFrpcDesktopLanguage() {
      on(ipcRouters.SERVER.getLanguage, data => {
        this.language = data;
        i18n.global.locale = data;
      });
    },
    getLanguage() {
      send(ipcRouters.SERVER.getLanguage);
    }
  }
});
