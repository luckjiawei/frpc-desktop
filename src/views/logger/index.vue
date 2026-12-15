<script lang="ts" setup>
import Breadcrumb from "@/layout/compoenets/Breadcrumb.vue";
import { on, send } from "@/utils/ipcUtils";
import { useDebounceFn } from "@vueuse/core";
import { ElMessage } from "element-plus";
import { defineComponent, onMounted, onUnmounted, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import { ipcRouters, listeners } from "@/core/IpcRouter";
import LogView from "./LogView.vue";
import { useLiveLog } from "./useLiveLog";

defineComponent({
  name: "Logger"
});

// 左侧菜单的日志页只展示应用日志；各实例的 frpc 日志在“实例”页面的日志抽屉中查看
const { t } = useI18n();

const manualRefresh = ref(false);
const listenerCleanups: Array<() => void> = [];

const {
  records: logRecords,
  loading: logLoading,
  live,
  startLive,
  stopWatching,
  refresh,
  dispose
} = useLiveLog({
  format: () => "app",
  watchRoute: ipcRouters.LOG.watchAppLog,
  unwatchRoute: ipcRouters.LOG.unwatchAppLog,
  snapshotRoute: ipcRouters.LOG.getAppLogContent,
  chunkListener: listeners.appLog,
  onSnapshot: () => {
    if (!manualRefresh.value) return;
    ElMessage({
      type: "success",
      message: t("logger.message.refreshSuccess")
    });
    manualRefresh.value = false;
  }
});

const refreshLog = useDebounceFn(() => {
  manualRefresh.value = true;
  refresh();
}, 300);

const openLocalLog = useDebounceFn(() => {
  send(ipcRouters.LOG.openAppLogFile);
}, 1000);

watch(live, enabled => {
  if (enabled) {
    startLive();
  } else {
    stopWatching();
  }
});

onMounted(() => {
  listenerCleanups.push(
    on(ipcRouters.LOG.openAppLogFile, () => {
      ElMessage({
        type: "success",
        message: t("logger.message.openSuccess")
      });
    })
  );
  // 日志页打开即订阅应用日志的实时推送
  startLive();
});

onUnmounted(() => {
  listenerCleanups.splice(0).forEach(off => off());
  dispose();
});
</script>
<template>
  <div class="main">
    <breadcrumb />
    <div class="app-container-breadcrumb">
      <log-view :log-records="logRecords" :loading="logLoading">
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
    </div>
  </div>
</template>
