<script lang="ts" setup>
import IconifyIconOffline from "@/components/IconifyIcon/src/iconifyIconOffline";
import { useTunnelStore } from "@/store/tunnel";
import { onListener, request } from "@/utils/ipcUtils";
import { revealItemInDir } from "@tauri-apps/plugin-opener";
import { useClipboard } from "@vueuse/core";
import { ElMessage } from "element-plus";
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import {
  diagnosticsExportRouter,
  diagnosticsProgressListener
} from "./diagnosticsIpc";

const visible = defineModel<boolean>({ default: true });

const { t } = useI18n();
const tunnelStore = useTunnelStore();
const { copy } = useClipboard();

const scope = ref<DiagnosticsScope>("current");
const logRange = ref<DiagnosticsLogRange>("24h");
const strictPrivacy = ref(false);
const exporting = ref(false);
const progress = ref<DiagnosticsExportProgress>({
  stage: "",
  percent: 0
});
const result = ref<DiagnosticsExportResult | null>(null);
const error = ref("");
const contentRef = ref<HTMLElement | null>(null);
const resultRef = ref<HTMLElement | null>(null);
const errorRef = ref<HTMLElement | null>(null);
const listenerCleanups: Array<() => void> = [];

const tunnels = computed(() => tunnelStore.tunnels);
const tunnelCount = computed(() => tunnels.value.length);
const currentTunnel = computed(() => tunnelStore.currentTunnel);
const hasInstances = computed(() => tunnelCount.value > 0);
const canExport = computed(
  () =>
    !exporting.value &&
    hasInstances.value &&
    (scope.value === "all" || !!currentTunnel.value)
);

const progressPercent = computed(() =>
  Math.max(0, Math.min(100, Math.round(progress.value.percent ?? 0)))
);

const stageKeyMap: Record<string, string> = {
  prepare: "prepare",
  preparing: "prepare",
  collect: "collecting",
  collecting: "collecting",
  app: "collecting",
  runtime: "collecting",
  instances: "collecting",
  logs: "logs",
  log: "logs",
  reading_logs: "logs",
  redact: "redacting",
  redacting: "redacting",
  scan: "redacting",
  package: "packaging",
  packaging: "packaging",
  zip: "packaging",
  writing: "packaging",
  finalizing: "packaging",
  done: "done",
  completed: "done"
};

const progressLabel = computed(() => {
  const key = stageKeyMap[String(progress.value.stage || "").toLowerCase()];
  return t(`system.diagnostics.progress.${key ?? "prepare"}`);
});

const contentItems = computed(() => [
  {
    name: "manifest.json",
    hint: t("system.diagnostics.contents.manifestHint")
  },
  {
    name: "app/runtime.json",
    hint: t("system.diagnostics.contents.runtimeHint")
  },
  {
    name: "instances/<id>/config.toml",
    hint: t("system.diagnostics.contents.configHint")
  },
  {
    name: "logs/*",
    hint: t("system.diagnostics.contents.logsHint")
  },
  {
    name: "plugins.json",
    hint: t("system.diagnostics.contents.pluginsHint")
  }
]);

const formatBytes = (bytes: number) => {
  if (!Number.isFinite(bytes) || bytes <= 0) {
    return "0 B";
  }
  const units = ["B", "KB", "MB", "GB"];
  const index = Math.min(
    units.length - 1,
    Math.floor(Math.log(bytes) / Math.log(1024))
  );
  const value = bytes / 1024 ** index;
  return `${value.toFixed(index === 0 ? 0 : 1)} ${units[index]}`;
};

const resetState = () => {
  result.value = null;
  error.value = "";
  exporting.value = false;
  progress.value = { stage: "", percent: 0 };
};

const fallbackScope = () => {
  if (currentTunnel.value) {
    scope.value = "current";
    return;
  }
  scope.value = hasInstances.value ? "all" : "current";
};

const startExport = async () => {
  if (!canExport.value) {
    return;
  }
  result.value = null;
  error.value = "";
  exporting.value = true;
  progress.value = { stage: "prepare", percent: 0 };
  contentRef.value?.scrollIntoView({ block: "start" });
  const payload: DiagnosticsExportPayload = {
    scope: scope.value,
    instanceId: scope.value === "current" ? currentTunnel.value?.id : undefined,
    logRange: logRange.value,
    strictPrivacy: strictPrivacy.value
  };
  try {
    const response = await request<DiagnosticsExportResult>(
      diagnosticsExportRouter,
      payload
    );
    if (response.bizCode === "A1000" && response.data) {
      result.value = response.data;
      progress.value = { stage: "done", percent: 100 };
      await nextTick();
      resultRef.value?.scrollIntoView({ block: "start" });
      ElMessage.success(t("system.diagnostics.result.title"));
    } else {
      error.value = response.message || t("system.diagnostics.error.hint");
      progress.value = { stage: "", percent: 0 };
      await nextTick();
      errorRef.value?.scrollIntoView({ block: "start" });
    }
  } catch (err) {
    error.value = err instanceof Error ? err.message : String(err);
    progress.value = { stage: "", percent: 0 };
    await nextTick();
    errorRef.value?.scrollIntoView({ block: "start" });
  } finally {
    exporting.value = false;
  }
};

const openFolder = async () => {
  if (!result.value) {
    return;
  }
  try {
    await revealItemInDir(result.value.filePath);
  } catch {
    ElMessage.error(t("system.diagnostics.result.openFailed"));
  }
};

const copyPath = async () => {
  if (!result.value) {
    return;
  }
  await copy(result.value.filePath);
  ElMessage.success(t("system.diagnostics.result.copied"));
};

watch(visible, open => {
  if (open) {
    resetState();
    fallbackScope();
  }
});

watch(tunnelCount, () => {
  if (!hasInstances.value) {
    scope.value = "current";
  } else if (scope.value === "current" && !currentTunnel.value) {
    scope.value = "all";
  }
});

onMounted(() => {
  listenerCleanups.push(
    onListener(
      diagnosticsProgressListener,
      (data: DiagnosticsExportProgress) => {
        if (!exporting.value || !data) {
          return;
        }
        progress.value = {
          stage: String(data.stage ?? ""),
          percent: Number(data.percent ?? 0)
        };
      }
    )
  );
});

onUnmounted(() => {
  listenerCleanups.splice(0).forEach(off => off());
});
</script>

<template>
  <el-drawer
    v-model="visible"
    :title="t('system.diagnostics.drawerTitle')"
    size="560px"
    :close-on-click-modal="!exporting"
    :close-on-press-escape="!exporting"
    :show-close="!exporting"
  >
    <div ref="contentRef" class="flex flex-col gap-5">
      <el-alert
        v-if="!hasInstances"
        type="warning"
        :closable="false"
        show-icon
        :title="t('system.diagnostics.scope.noInstances')"
        :description="t('system.diagnostics.scope.noInstancesHint')"
      />

      <section v-if="exporting" role="status" aria-live="polite">
        <div class="flex items-center justify-between mb-1">
          <span class="font-medium">
            {{ t("system.diagnostics.progress.label") }}
          </span>
          <span class="text-xs text-text_color_secondary">
            {{ progressPercent }}%
          </span>
        </div>
        <el-progress
          :percentage="progressPercent"
          :stroke-width="8"
          :show-text="false"
        />
        <p class="diag-hint mt-1">{{ progressLabel }}</p>
      </section>

      <section v-if="result" ref="resultRef" class="diag-result" role="status">
        <div class="diag-result-head">
          <span class="diag-result-icon" aria-hidden="true">
            <IconifyIconOffline icon="check-circle-rounded" />
          </span>
          <div class="min-w-0">
            <div class="font-semibold">
              {{ t("system.diagnostics.result.title") }}
            </div>
            <p class="diag-file-name">{{ result.fileName }}</p>
          </div>
        </div>
        <dl class="diag-meta">
          <div>
            <dt>{{ t("system.diagnostics.result.size") }}</dt>
            <dd>{{ formatBytes(result.sizeBytes) }}</dd>
          </div>
          <div>
            <dt>{{ t("system.diagnostics.result.instances") }}</dt>
            <dd>{{ result.counts?.instances ?? 0 }}</dd>
          </div>
          <div>
            <dt>{{ t("system.diagnostics.result.logFiles") }}</dt>
            <dd>{{ result.counts?.logFiles ?? 0 }}</dd>
          </div>
          <div>
            <dt>{{ t("system.diagnostics.result.redactedFields") }}</dt>
            <dd>{{ result.counts?.redactedFields ?? 0 }}</dd>
          </div>
        </dl>
        <div class="flex flex-wrap gap-2">
          <el-button type="primary" @click="openFolder">
            <template #icon>
              <IconifyIconOffline icon="folder-rounded" />
            </template>
            {{ t("system.diagnostics.result.openFolder") }}
          </el-button>
          <el-button plain @click="copyPath">
            {{ t("system.diagnostics.result.copyPath") }}
          </el-button>
        </div>
      </section>

      <div v-if="error" ref="errorRef">
        <el-alert
          type="error"
          :closable="false"
          show-icon
          :title="t('system.diagnostics.error.title')"
        >
          <p class="diag-error-message">{{ error }}</p>
          <p class="diag-hint">{{ t("system.diagnostics.error.hint") }}</p>
        </el-alert>
      </div>
      <section>
        <div class="h3">{{ t("system.diagnostics.scope.label") }}</div>
        <el-radio-group
          v-model="scope"
          :disabled="exporting || !hasInstances"
          :aria-label="t('system.diagnostics.scope.label')"
          class="mt-2"
        >
          <el-radio-button value="current" :disabled="!currentTunnel">
            {{ t("system.diagnostics.scope.current") }}
          </el-radio-button>
          <el-radio-button value="all">
            {{
              tunnelCount > 1
                ? t("system.diagnostics.scope.allWithCount", {
                    count: tunnelCount
                  })
                : t("system.diagnostics.scope.all")
            }}
          </el-radio-button>
        </el-radio-group>
        <p v-if="hasInstances" class="diag-hint mt-2">
          <template v-if="scope === 'current' && currentTunnel">
            {{
              t("system.diagnostics.scope.currentHint", {
                name: currentTunnel.name
              })
            }}
          </template>
          <template v-else-if="scope === 'current'">
            {{ t("system.diagnostics.scope.noCurrent") }}
          </template>
          <template v-else>
            {{ t("system.diagnostics.scope.allHint", { count: tunnelCount }) }}
          </template>
        </p>
      </section>

      <section>
        <div class="h3">{{ t("system.diagnostics.logRange.label") }}</div>
        <el-radio-group
          v-model="logRange"
          :disabled="exporting"
          :aria-label="t('system.diagnostics.logRange.label')"
          class="mt-2"
        >
          <el-radio-button value="1h">
            {{ t("system.diagnostics.logRange.h1") }}
          </el-radio-button>
          <el-radio-button value="24h">
            {{ t("system.diagnostics.logRange.h24") }}
          </el-radio-button>
          <el-radio-button value="7d">
            {{ t("system.diagnostics.logRange.d7") }}
          </el-radio-button>
        </el-radio-group>
        <p class="diag-hint mt-2">
          {{ t("system.diagnostics.logRange.hint") }}
        </p>
      </section>

      <section class="diag-row">
        <div class="min-w-0">
          <div class="font-medium">
            {{ t("system.diagnostics.privacy.label") }}
          </div>
          <p class="diag-hint mt-1">
            {{ t("system.diagnostics.privacy.hint") }}
          </p>
        </div>
        <el-switch
          v-model="strictPrivacy"
          :disabled="exporting"
          :aria-label="t('system.diagnostics.privacy.label')"
        />
      </section>

      <section>
        <div class="h3">{{ t("system.diagnostics.contents.label") }}</div>
        <ul class="diag-file-list mt-2">
          <li
            v-for="item in contentItems"
            :key="item.name"
            class="diag-file-item"
          >
            <IconifyIconOffline
              class="diag-file-icon"
              icon="description"
              aria-hidden="true"
            />
            <div class="min-w-0">
              <code class="diag-file-name">{{ item.name }}</code>
              <p class="diag-hint">{{ item.hint }}</p>
            </div>
          </li>
        </ul>
        <div class="diag-note mt-3">
          <IconifyIconOffline
            class="diag-note-icon"
            icon="info"
            aria-hidden="true"
          />
          <div class="diag-hint">
            <p>{{ t("system.diagnostics.redaction.fields") }}</p>
            <p>{{ t("system.diagnostics.redaction.local") }}</p>
            <p>{{ t("system.diagnostics.redaction.upload") }}</p>
          </div>
        </div>
      </section>
    </div>

    <template #footer>
      <div class="flex justify-end gap-2">
        <el-button :disabled="exporting" @click="visible = false">
          {{ result ? t("common.close") : t("common.cancel") }}
        </el-button>
        <el-button
          type="primary"
          :loading="exporting"
          :disabled="!canExport"
          @click="startExport"
        >
          {{
            error
              ? t("system.diagnostics.error.retry")
              : result
                ? t("system.diagnostics.result.again")
                : t("system.diagnostics.start")
          }}
        </el-button>
      </div>
    </template>
  </el-drawer>
</template>

<style scoped lang="scss">
.diag-hint {
  margin: 0;
  color: var(--app-text-secondary);
  font-size: 12px;
  line-height: 1.6;
}

.diag-row {
  display: flex;
  gap: 16px;
  align-items: center;
  justify-content: space-between;
  padding: 12px 14px;
  border: 1px solid var(--app-border);
  border-radius: var(--app-radius);
}

.diag-file-list {
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding: 0;
  margin: 0;
  list-style: none;
}

.diag-file-item {
  display: flex;
  gap: 10px;
  align-items: flex-start;
}

.diag-file-icon {
  flex: none;
  margin-top: 2px;
  color: var(--app-primary-text);
  font-size: 18px;
}

.diag-file-name {
  font-family: var(--el-font-family-mono, monospace);
  font-size: 12px;
  word-break: break-all;
}

.diag-note {
  display: flex;
  gap: 8px;
  padding: 10px 12px;
  border-radius: 8px;
  background: var(--app-primary-soft);

  .diag-hint {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
}

.diag-note-icon {
  flex: none;
  margin-top: 1px;
  color: var(--app-primary-text);
  font-size: 16px;
}

.diag-result {
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding: 14px;
  border: 1px solid var(--app-border);
  border-radius: var(--app-radius);
}

.diag-result-head {
  display: flex;
  gap: 10px;
  align-items: center;
}

.diag-result-icon {
  display: flex;
  flex: none;
  align-items: center;
  justify-content: center;
  width: 36px;
  height: 36px;
  border-radius: var(--app-radius);
  color: var(--el-color-success);
  background: var(--el-color-success-light-9);
  font-size: 22px;
}

.diag-meta {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 8px 16px;
  padding: 0;
  margin: 0;

  dt {
    color: var(--app-text-secondary);
    font-size: 12px;
    line-height: 1.5;
  }

  dd {
    margin: 0;
    font-size: 13px;
    font-weight: 600;
    line-height: 1.5;
  }
}

.diag-error-message {
  margin: 0 0 4px;
  word-break: break-word;
}
</style>
