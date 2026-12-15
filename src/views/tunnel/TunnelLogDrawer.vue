<script lang="ts" setup>
import { on, send } from "@/utils/ipcUtils";
import { useDebounceFn } from "@vueuse/core";
import { ElMessage } from "element-plus";
import { onMounted, onUnmounted, watch } from "vue";
import { useI18n } from "vue-i18n";
import { ipcRouters, listeners } from "@/core/IpcRouter";
import LogView from "@/views/logger/LogView.vue";
import { useLiveLog } from "@/views/logger/useLiveLog";

const visible = defineModel<boolean>({ required: true });
const props = defineProps<{
  tunnel: TunnelSummary | null;
}>();

const { t } = useI18n();
const listenerCleanups: Array<() => void> = [];

const {
  records,
  loading,
  live,
  startLive,
  stopWatching,
  loadSnapshot,
  refresh,
  clear,
  dispose
} = useLiveLog({
  format: () =>
    props.tunnel?.provider === "cloudflared" ? "cloudflared" : "frpc",
  tunnelId: () => props.tunnel?.id,
  watchRoute: ipcRouters.LOG.watchFrpLog,
  unwatchRoute: ipcRouters.LOG.unwatchFrpLog,
  snapshotRoute: ipcRouters.LOG.getFrpLogContent,
  chunkListener: listeners.tunnelLog
});

const refreshLog = useDebounceFn(refresh, 300);

const openLocalLog = useDebounceFn(() => {
  if (!props.tunnel) return;
  send(ipcRouters.LOG.openFrpcLogFile, { tunnelId: props.tunnel.id });
}, 1000);

watch(
  () => [visible.value, props.tunnel?.id],
  ([open]) => {
    // 释放上一个实例的订阅（打开/切换/关闭都要处理）
    stopWatching();
    clear();
    // 抽屉打开时订阅实例日志，关闭后立即退订，不再轮询拉取
    if (open && props.tunnel) {
      if (live.value) {
        startLive();
      } else {
        loadSnapshot();
      }
    }
  },
  { immediate: true }
);

watch(live, enabled => {
  if (!visible.value || !props.tunnel) return;
  if (enabled) {
    startLive();
  } else {
    stopWatching();
  }
});

onMounted(() => {
  listenerCleanups.push(
    on(ipcRouters.LOG.openFrpcLogFile, () => {
      ElMessage({
        type: "success",
        message: t("logger.message.openSuccess")
      });
    })
  );
});

onUnmounted(() => {
  listenerCleanups.splice(0).forEach(off => off());
  dispose();
});
</script>

<template>
  <el-drawer
    v-model="visible"
    :title="t('tunnel.log.title', { name: tunnel?.name ?? '' })"
    size="min(960px, 92%)"
    class="tunnel-log-drawer"
  >
    <log-view :log-records="records" :loading="loading">
      <template #toolbar>
        <el-switch
          v-model="live"
          size="small"
          :active-text="t('logger.live')"
          class="log-switch"
        />
        <el-button
          text
          size="small"
          class="log-tool"
          :aria-label="t('logger.refresh')"
          :title="t('logger.refresh')"
          @click="refreshLog"
        >
          <IconifyIconOffline icon="refresh-rounded" />
        </el-button>
        <el-button
          text
          size="small"
          class="log-tool"
          :aria-label="t('logger.openFile')"
          :title="t('logger.openFile')"
          @click="openLocalLog"
        >
          <IconifyIconOffline icon="file-open-rounded" />
        </el-button>
      </template>
    </log-view>
  </el-drawer>
</template>

<style lang="scss">
.tunnel-log-drawer .el-drawer__body {
  display: flex;
  padding-top: 0;
}
</style>
