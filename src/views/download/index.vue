<script lang="ts" setup>
import Breadcrumb from "@/layout/compoenets/Breadcrumb.vue";

import cloudflareLogo from "@/assets/cloudflare.svg";
import frpLogo from "@/assets/frp.svg";
import { useFrpcDesktopStore } from "@/store/frpcDesktop";
import { on, send } from "@/utils/ipcUtils";
import { useClipboard, useDebounceFn } from "@vueuse/core";
import { ElMessage, ElMessageBox } from "element-plus";
import moment from "moment";
import { defineComponent, onMounted, onUnmounted, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import { useRoute } from "vue-router";
import { ipcRouters } from "@/core/IpcRouter";

defineComponent({
  name: "Download"
});

const { t } = useI18n();

const route = useRoute();
/** 当前浏览的工具；cloudflared 实例配置中的“去下载”会带上 ?provider=cloudflared */
const provider = ref<TunnelProvider>(
  route.query.provider === "cloudflared" ? "cloudflared" : "frpc"
);
const providerOptions = [
  {
    value: "frpc" as const,
    logo: frpLogo,
    label: "tunnel.provider.frpc"
  },
  {
    value: "cloudflared" as const,
    logo: cloudflareLogo,
    label: "tunnel.provider.cloudflared"
  }
];
const versions = ref<Array<FrpcVersion>>([]);
const loading = ref(1);
const downloadPercentage = ref(0);
const downloading = ref<Map<number, number>>(new Map<number, number>());
const viewMode = ref<"card" | "list">("card");
const currMirror = ref("gh-jwinks");
const mirrors = ref<Array<GitHubMirror>>([
  {
    id: "github",
    name: "GitHub"
  },
  {
    id: "gh-jwinks",
    name: "Jwinks",
    prefix: "https://gh.jwinks.com/file/"
  }
]);
const frpcDesktopStore = useFrpcDesktopStore();
const listenerCleanups: Array<() => void> = [];

const getDownloadUrl = (version: FrpcVersion) => {
  const mirror = mirrors.value.find(item => item.id === currMirror.value);
  if (!mirror?.prefix) {
    return version.browserDownloadUrl;
  }
  return `${mirror.prefix}${version.browserDownloadUrl}`;
};

/**
 * 获取版本
 */
const handleLoadAllVersions = () => {
  send(ipcRouters.VERSION.getVersions, { provider: provider.value });
};

watch(provider, () => {
  versions.value = [];
  loading.value++;
  handleLoadAllVersions();
});

/**
 * 下载
 * @param version
 */
const handleDownload = useDebounceFn((version: FrpcVersion) => {
  send(ipcRouters.VERSION.downloadVersion, {
    githubReleaseId: version.githubReleaseId,
    mirrorId: currMirror.value,
    provider: version.provider
  });
  downloading.value.set(version.githubReleaseId, 0);
}, 300);

const handleCopyDownloadLink = useDebounceFn((version: FrpcVersion) => {
  const { copy, copied } = useClipboard();
  copy(getDownloadUrl(version));
  ElMessage({
    type: "success",
    message: t("download.message.copyDownloadLinkSuccess")
  });
}, 300);

/**
 * 删除下载
 * @param version
 */
const handleDeleteVersion = useDebounceFn((version: FrpcVersion) => {
  ElMessageBox.alert(
    t("download.alert.deleteConfirm.message", { name: version.name }),
    t("download.alert.deleteConfirm.title"),
    {
      type: "warning",
      confirmButtonType: "danger",
      showCancelButton: true,
      cancelButtonText: t("download.alert.deleteConfirm.cancel"),
      dangerouslyUseHTMLString: true,
      confirmButtonText: t("download.alert.deleteConfirm.confirm")
    }
  ).then(() => {
    send(ipcRouters.VERSION.deleteDownloadedVersion, {
      githubReleaseId: version.githubReleaseId
    });
  });
}, 300);

const isVersionDownloading = (version: FrpcVersion) => {
  return downloading.value.has(version.githubReleaseId);
};

const getDownloadProgress = (version: FrpcVersion) => {
  return downloading.value.get(version.githubReleaseId) ?? 0;
};

onMounted(() => {
  handleLoadAllVersions();

  listenerCleanups.push(
    on(ipcRouters.VERSION.getVersions, (data: FrpcVersion[]) => {
      loading.value = Math.max(loading.value - 1, 0);
      // 切换工具后，之前请求的迟到响应不覆盖当前列表
      if (data.some(m => (m.provider ?? "frpc") !== provider.value)) return;
      versions.value = data.map(m => {
        m.githubCreatedAt = moment(m.githubCreatedAt).format("YYYY-MM-DD");
        return m as FrpcVersion;
      }) as Array<FrpcVersion>;
    })
  );

  listenerCleanups.push(
    on(ipcRouters.VERSION.downloadVersion, data => {
      const { githubReleaseId, completed, percent } = data;
      if (completed) {
        downloading.value.delete(githubReleaseId);
        const version: FrpcVersion | undefined = versions.value.find(
          f => f.githubReleaseId === githubReleaseId
        );
        if (version) {
          version.downloaded = true;
        }
      } else {
        downloading.value.set(
          githubReleaseId,
          Number(Number(percent * 100).toFixed(2))
        );
      }
      frpcDesktopStore.refreshDownloadedVersion();
    })
  );

  listenerCleanups.push(
    on(ipcRouters.VERSION.deleteDownloadedVersion, () => {
      loading.value++;
      ElMessage({
        type: "success",
        message: t("download.message.deleteSuccess")
      });
      handleLoadAllVersions();
      frpcDesktopStore.refreshDownloadedVersion();
    })
  );
});

onUnmounted(() => {
  listenerCleanups.splice(0).forEach(off => off());
});
</script>
<template>
  <div class="main">
    <breadcrumb />
    <div class="page-filter-bar">
      <el-radio-group
        v-model="provider"
        :aria-label="t('download.provider.label')"
      >
        <el-radio-button
          v-for="item in providerOptions"
          :key="item.value"
          :value="item.value"
        >
          <span class="inline-flex gap-1 items-center">
            <span
              class="download-provider-logo"
              :class="`is-${item.value}`"
              aria-hidden="true"
            >
              <img :src="item.logo" alt="" />
            </span>
            {{ t(item.label) }}
          </span>
        </el-radio-button>
      </el-radio-group>
      <el-select
        v-model="currMirror"
        class="download-mirror-select"
        :placeholder="t('download.mirror.placeholder')"
      >
        <template #prefix>
          <IconifyIconOffline icon="download" />
        </template>
        <el-option
          v-for="mirror in mirrors"
          :key="mirror.id"
          :label="mirror.name"
          :value="mirror.id"
        />
      </el-select>
      <el-radio-group v-model="viewMode" class="ml-auto">
        <el-radio-button value="card">
          <span class="inline-flex gap-1 items-center">
            <IconifyIconOffline icon="dashboard" />
            {{ t("download.viewMode.card") }}
          </span>
        </el-radio-button>
        <el-radio-button value="list">
          <span class="inline-flex gap-1 items-center">
            <IconifyIconOffline icon="table-rows" />
            {{ t("download.viewMode.list") }}
          </span>
        </el-radio-button>
      </el-radio-group>
    </div>
    <div v-loading="loading > 0" class="pr-2 app-container-breadcrumb">
      <div class="w-full">
        <template v-if="versions && versions.length > 0">
          <el-row v-if="viewMode === 'card'" :gutter="15">
            <el-col
              v-for="version in versions"
              :key="version.githubAssetId"
              :lg="6"
              :md="8"
              :sm="12"
              :xl="6"
              :xs="12"
              class="mb-[15px]"
            >
              <article class="version-card app-panel">
                <header class="flex gap-2 items-center">
                  <h3 class="version-name">{{ version.name }}</h3>
                  <el-tag
                    v-if="version.downloaded"
                    class="ml-auto"
                    size="small"
                    type="success"
                    effect="plain"
                  >
                    {{ t("download.version.downloaded") }}
                  </el-tag>
                </header>
                <dl class="version-meta">
                  <dt>{{ t("download.version.downloadCount") }}</dt>
                  <dd>{{ version.versionDownloadCount }}</dd>
                  <dt>{{ t("download.version.publishTime") }}</dt>
                  <dd>{{ version.githubCreatedAt }}</dd>
                  <dt>{{ t("download.version.size") }}</dt>
                  <dd>{{ version.size }}</dd>
                </dl>
                <footer class="version-actions">
                  <template v-if="version.downloaded">
                    <el-button
                      text
                      size="small"
                      type="danger"
                      @click="handleDeleteVersion(version)"
                    >
                      <template #icon>
                        <IconifyIconOffline icon="delete-rounded" />
                      </template>
                      {{ t("common.delete") }}
                    </el-button>
                  </template>
                  <template v-else>
                    <div
                      v-if="downloading.has(version.githubReleaseId)"
                      class="flex-1 px-1"
                    >
                      <el-progress
                        :percentage="downloading.get(version.githubReleaseId)"
                        :text-inside="false"
                      />
                    </div>
                    <el-button
                      v-else
                      text
                      size="small"
                      type="primary"
                      @click="handleDownload(version)"
                    >
                      <template #icon>
                        <IconifyIconOffline icon="download" />
                      </template>
                      {{ t("download.version.download") }}
                    </el-button>
                    <el-button
                      text
                      size="small"
                      class="ml-auto"
                      @click="handleCopyDownloadLink(version)"
                    >
                      <template #icon>
                        <IconifyIconOffline icon="link" />
                      </template>
                      {{ t("download.version.downloadLink") }}
                    </el-button>
                  </template>
                </footer>
              </article>
            </el-col>
          </el-row>
          <el-table
            v-else
            :data="versions"
            border
            class="download-list-table"
            stripe
          >
            <el-table-column
              :label="
                provider === 'cloudflared'
                  ? t('tunnel.cloudflared.version.label')
                  : t('config.form.frpcVerson.label')
              "
              min-width="180"
              prop="name"
              show-overflow-tooltip
            >
              <template #default="scope">
                <span class="font-bold text-primary">{{ scope.row.name }}</span>
              </template>
            </el-table-column>
            <el-table-column
              :label="t('download.version.size')"
              width="110"
              prop="size"
            />
            <el-table-column
              :label="t('download.version.downloadCount')"
              width="120"
              prop="versionDownloadCount"
            />
            <el-table-column
              :label="t('download.version.publishTime')"
              width="140"
              prop="githubCreatedAt"
            />
            <el-table-column :label="t('common.status')" width="150">
              <template #default="scope">
                <el-progress
                  v-if="isVersionDownloading(scope.row)"
                  :percentage="getDownloadProgress(scope.row)"
                  :text-inside="false"
                />
                <el-tag v-else-if="scope.row.downloaded" type="success">
                  {{ t("download.version.downloaded") }}
                </el-tag>
                <el-tag v-else type="info">
                  {{ t("download.version.notDownloaded") }}
                </el-tag>
              </template>
            </el-table-column>
            <el-table-column
              :label="t('common.operation')"
              align="right"
              fixed="right"
              width="210"
            >
              <template #default="scope">
                <div class="download-table-actions">
                  <template v-if="scope.row.downloaded">
                    <el-button
                      link
                      type="danger"
                      size="small"
                      @click="handleDeleteVersion(scope.row)"
                    >
                      <template #icon>
                        <IconifyIconOffline icon="delete-rounded" />
                      </template>
                      {{ t("common.delete") }}
                    </el-button>
                  </template>
                  <template v-else>
                    <el-button
                      v-if="!isVersionDownloading(scope.row)"
                      link
                      type="primary"
                      size="small"
                      @click="handleDownload(scope.row)"
                    >
                      <template #icon>
                        <IconifyIconOffline icon="download" />
                      </template>
                      {{ t("download.version.download") }}
                    </el-button>
                    <el-button
                      link
                      type="primary"
                      size="small"
                      @click="handleCopyDownloadLink(scope.row)"
                    >
                      <template #icon>
                        <IconifyIconOffline icon="link" />
                      </template>
                      {{ t("download.version.downloadLink") }}
                    </el-button>
                  </template>
                </div>
              </template>
            </el-table-column>
          </el-table>
        </template>
        <div
          v-else
          class="flex overflow-hidden justify-center items-center p-2 w-full h-full app-panel"
        >
          <el-empty
            :description="
              provider === 'cloudflared' && loading === 0
                ? t('download.cloudflaredUnsupported')
                : t('download.version.noVersions')
            "
          />
        </div>
      </div>
    </div>
  </div>
</template>

<style lang="scss" scoped>
.download-table-actions {
  display: inline-flex;
  align-items: center;
  justify-content: flex-end;
  gap: 12px;
  white-space: nowrap;

  :deep(.el-button) {
    margin-left: 0;
  }
}

.download-mirror-select {
  width: 160px;
}

/* 工具切换的品牌图标：与 ProviderBadge 保持同一套底色 */
.download-provider-logo {
  display: inline-flex;
  flex: none;
  align-items: center;
  justify-content: center;
  width: 16px;
  height: 16px;
  border-radius: 50%;

  img {
    display: block;
    width: 11px;
    height: 11px;
    object-fit: contain;
  }

  &.is-frpc {
    background: rgba(48, 127, 236, 0.14);
  }

  &.is-cloudflared {
    background: rgba(244, 129, 31, 0.16);
  }
}

.version-card {
  display: flex;
  flex-direction: column;
  height: 100%;
  padding: 14px 16px 8px;

  .version-name {
    font-size: 15px;
    font-weight: 600;
    color: var(--el-text-color-primary);
  }
}

.version-meta {
  display: grid;
  grid-template-columns: auto minmax(0, 1fr);
  column-gap: 12px;
  row-gap: 4px;
  margin: 10px 0;
  font-size: 12px;

  dt {
    color: var(--el-text-color-secondary);
    white-space: nowrap;
  }

  dd {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--el-text-color-regular);
    font-variant-numeric: tabular-nums;
  }
}

.version-actions {
  display: flex;
  align-items: center;
  gap: 2px;
  min-height: 34px;
  margin-top: auto;
  padding-top: 6px;
  border-top: 1px solid var(--app-border);

  :deep(.el-button) {
    margin-left: 0;
  }
}
</style>
