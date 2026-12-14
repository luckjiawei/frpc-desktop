<script lang="ts" setup>
import IconifyIconOffline from "@/components/IconifyIcon/src/iconifyIconOffline";
import Breadcrumb from "@/layout/compoenets/Breadcrumb.vue";
import { useAppLockStore } from "@/store/appLock";
import { useFrpcDesktopStore } from "@/store/frpcDesktop";
import { normalizeLanguage } from "@/lang";
import { on, request, send } from "@/utils/ipcUtils";
import { useDebounceFn } from "@vueuse/core";
import { ElMessage, ElMessageBox } from "element-plus";
import type { FormInstance, FormRules } from "element-plus";
import { computed, nextTick, onMounted, onUnmounted, reactive, ref } from "vue";
import { useI18n } from "vue-i18n";
import { ipcRouters } from "@/core/IpcRouter";
import DiagnosticsExportDrawer from "./DiagnosticsExportDrawer.vue";

defineOptions({
  name: "SystemPage"
});

const { t } = useI18n();
const frpcDesktopStore = useFrpcDesktopStore();
const appLockStore = useAppLockStore();
const loading = ref(true);
const saving = ref(false);
const diagnosticsVisible = ref(false);
const formData = ref<FrpcSystemConfiguration>({
  launchAtStartup: false,
  silentStartup: false,
  autoConnectOnStartup: false,
  language: "en-US",
  appLogLevel: "info",
  lockOnStartup: true,
  autoLockMinutes: 0
});

const appLogLevels = ["error", "warn", "info", "debug"] as const;
const autoLockOptions = [0, 1, 5, 10, 15, 30, 60];
const autoLockLabel = (minutes: number) =>
  minutes === 0
    ? t("system.security.appLock.autoLockOff")
    : t("system.security.appLock.autoLockMinutes", { count: minutes });
const listenerCleanups: Array<() => void> = [];

const loadConfig = () => {
  loading.value = true;
  send(ipcRouters.SYSTEM.getSystemConfig);
};

// 系统设置为全局开关，修改后立即保存
const handleChange = useDebounceFn(() => {
  saving.value = true;
  send(ipcRouters.SYSTEM.saveSystemConfig, {
    ...formData.value,
    // 回退到旧版本后，数据库里可能保存着当前版本不认识的语言；
    // 提交前归一化，避免其它设置的保存被语言校验拒绝。
    language: normalizeLanguage(formData.value.language)
  });
}, 200);

const handleOpenDataFolder = useDebounceFn(() => {
  send(ipcRouters.SYSTEM.openAppData);
}, 300);

const handleResetAll = () => {
  ElMessageBox.confirm(
    t("system.alert.resetAll.message"),
    t("system.alert.resetAll.title"),
    {
      type: "warning",
      confirmButtonText: t("system.alert.resetAll.confirm"),
      confirmButtonType: "danger",
      cancelButtonText: t("system.alert.resetAll.cancel")
    }
  )
    .then(() => send(ipcRouters.SERVER.resetAllConfig))
    .catch(() => {});
};

const passwordDialogVisible = ref(false);
const passwordFormRef = ref<FormInstance>();
const passwordSaving = ref(false);
const passwordError = ref("");
const passwordForm = reactive({
  currentPassword: "",
  newPassword: "",
  confirmPassword: ""
});
const isChangingPassword = computed(() => appLockStore.enabled);

const passwordRules = computed<FormRules>(() => ({
  currentPassword: appLockStore.enabled
    ? [
        {
          required: true,
          message: t("system.security.appLock.currentRequired"),
          trigger: "blur"
        }
      ]
    : [],
  newPassword: [
    {
      required: true,
      message: t("system.security.appLock.newRequired"),
      trigger: "blur"
    },
    {
      min: 6,
      max: 128,
      message: t("system.security.appLock.newLength"),
      trigger: "blur"
    }
  ],
  confirmPassword: [
    {
      required: true,
      message: t("system.security.appLock.confirmRequired"),
      trigger: "blur"
    },
    {
      validator: (_rule, value: string, callback) => {
        if (value !== passwordForm.newPassword) {
          callback(new Error(t("system.security.appLock.confirmMismatch")));
          return;
        }
        callback();
      },
      trigger: "blur"
    }
  ]
}));

const openPasswordDialog = () => {
  passwordForm.currentPassword = "";
  passwordForm.newPassword = "";
  passwordForm.confirmPassword = "";
  passwordError.value = "";
  passwordDialogVisible.value = true;
  nextTick(() => passwordFormRef.value?.clearValidate());
};

const submitPassword = async () => {
  if (!passwordFormRef.value || passwordSaving.value) {
    return;
  }
  try {
    await passwordFormRef.value.validate();
  } catch {
    return;
  }
  const wasEnabled = appLockStore.enabled;
  passwordSaving.value = true;
  passwordError.value = "";
  try {
    const response = await request(ipcRouters.SYSTEM.setAppLockPassword, {
      currentPassword: passwordForm.currentPassword || undefined,
      newPassword: passwordForm.newPassword
    });
    if (response.bizCode === "A1000") {
      passwordDialogVisible.value = false;
      ElMessage.success(
        t(
          wasEnabled
            ? "system.security.appLock.changeSuccess"
            : "system.security.appLock.setSuccess"
        )
      );
      appLockStore.refresh();
    } else if (response.bizCode === "B1009") {
      passwordError.value = t("system.security.appLock.incorrect");
    } else {
      passwordError.value = response.message;
    }
  } catch (error) {
    passwordError.value =
      error instanceof Error ? error.message : String(error);
  } finally {
    passwordSaving.value = false;
  }
};

const removeDialogVisible = ref(false);
const removePassword = ref("");
const removeSaving = ref(false);
const removeError = ref("");

const openRemoveDialog = () => {
  removePassword.value = "";
  removeError.value = "";
  removeDialogVisible.value = true;
};

const submitRemove = async () => {
  if (removeSaving.value) {
    return;
  }
  if (!removePassword.value) {
    removeError.value = t("system.security.appLock.removeRequired");
    return;
  }
  removeSaving.value = true;
  removeError.value = "";
  try {
    const response = await request(ipcRouters.SYSTEM.removeAppLockPassword, {
      password: removePassword.value
    });
    if (response.bizCode === "A1000") {
      removeDialogVisible.value = false;
      ElMessage.success(t("system.security.appLock.removeSuccess"));
      appLockStore.refresh();
    } else if (response.bizCode === "B1009") {
      removeError.value = t("system.security.appLock.incorrect");
    } else {
      removeError.value = response.message;
    }
  } catch (error) {
    removeError.value = error instanceof Error ? error.message : String(error);
  } finally {
    removeSaving.value = false;
  }
};

onMounted(() => {
  listenerCleanups.push(
    on(ipcRouters.SYSTEM.getSystemConfig, (data: FrpcSystemConfiguration) => {
      if (data) {
        formData.value = {
          ...data,
          language: normalizeLanguage(data.language)
        };
      }
      loading.value = false;
    })
  );
  listenerCleanups.push(
    on(
      ipcRouters.SYSTEM.saveSystemConfig,
      () => {
        saving.value = false;
        ElMessage({
          type: "success",
          message: t("config.message.saveSuccess")
        });
        frpcDesktopStore.getLanguage();
        appLockStore.refresh();
      },
      (_bizCode: string, message: string) => {
        saving.value = false;
        ElMessage({ type: "error", message });
        loadConfig();
      }
    )
  );
  listenerCleanups.push(
    on(ipcRouters.SYSTEM.openAppData, () => {
      ElMessage({
        type: "success",
        message: t("config.message.openAppDataSuccess")
      });
    })
  );
  listenerCleanups.push(
    on(ipcRouters.SERVER.resetAllConfig, () => {
      ElMessageBox.alert(
        t("config.alert.resetConfigSuccess.message"),
        t("config.alert.resetConfigSuccess.title"),
        {
          type: "success",
          closeOnClickModal: false,
          showClose: false,
          confirmButtonText: t("config.alert.resetConfigSuccess.confirm")
        }
      ).then(() => {
        send(ipcRouters.SYSTEM.relaunchApp);
      });
    })
  );
  loadConfig();
});

onUnmounted(() => {
  listenerCleanups.splice(0).forEach(off => off());
});
</script>

<template>
  <div class="main">
    <Breadcrumb />
    <div v-loading="loading" class="pr-2 app-container-breadcrumb">
      <div class="p-4 w-full app-panel">
        <el-form
          :model="formData"
          :disabled="saving"
          label-position="right"
          label-width="150"
        >
          <el-row :gutter="10">
            <el-col :span="24">
              <div class="h2">{{ t("config.title.systemConfiguration") }}</div>
            </el-col>
            <el-col
              v-for="item in [
                { key: 'launchAtStartup', i18n: 'systemLaunchAtStartup' },
                { key: 'silentStartup', i18n: 'systemSilentStartup' },
                {
                  key: 'autoConnectOnStartup',
                  i18n: 'systemAutoConnectOnStartup'
                }
              ] as const"
              :key="item.key"
              :xs="24"
              :md="8"
            >
              <el-form-item :label="t(`config.form.${item.i18n}.label`)">
                <template #label>
                  <div class="flex items-center mr-1 h-full">
                    <el-popover placement="top" width="300" trigger="hover">
                      <template #default>
                        <div v-html="t(`config.form.${item.i18n}.tips`)"></div>
                      </template>
                      <template #reference>
                        <IconifyIconOffline
                          class="text-base"
                          color="var(--app-primary-text)"
                          icon="info"
                        />
                      </template>
                    </el-popover>
                  </div>
                  {{ t(`config.form.${item.i18n}.label`) }}
                </template>
                <el-switch
                  v-model="formData[item.key]"
                  :active-text="t('common.yes')"
                  :inactive-text="t('common.no')"
                  inline-prompt
                  @change="handleChange"
                />
              </el-form-item>
            </el-col>
            <el-col :span="24">
              <el-form-item :label="t('config.form.systemLanguage.label')">
                <el-select
                  v-model="formData.language"
                  class="!w-[200px]"
                  @change="handleChange"
                >
                  <el-option
                    :label="t('config.form.systemLanguage.options.zhCN')"
                    value="zh-CN"
                  />
                  <el-option
                    :label="t('config.form.systemLanguage.options.zhTW')"
                    value="zh-TW"
                  />
                  <el-option
                    :label="t('config.form.systemLanguage.options.enUS')"
                    value="en-US"
                  />
                </el-select>
              </el-form-item>
            </el-col>
            <el-col :span="24">
              <el-form-item :label="t('config.form.appLogLevel.label')">
                <div class="flex flex-col gap-1 items-start">
                  <el-select
                    v-model="formData.appLogLevel"
                    class="!w-[200px]"
                    @change="handleChange"
                  >
                    <el-option
                      v-for="level in appLogLevels"
                      :key="level"
                      :label="t(`logger.level.${level}`)"
                      :value="level"
                    />
                  </el-select>
                  <span class="text-xs text-text_color_secondary">
                    {{ t("config.form.appLogLevel.tips") }}
                  </span>
                </div>
              </el-form-item>
            </el-col>

            <el-col :span="24">
              <div class="h2">{{ t("system.title.security") }}</div>
            </el-col>
            <el-col :span="24">
              <el-form-item :label="t('system.security.appLock.label')">
                <div class="flex flex-col gap-3 items-start">
                  <div class="flex flex-wrap items-center gap-2">
                    <el-tag
                      :type="appLockStore.enabled ? 'success' : 'info'"
                      size="small"
                      effect="plain"
                    >
                      {{
                        t(
                          appLockStore.enabled
                            ? "system.security.appLock.enabled"
                            : "system.security.appLock.disabled"
                        )
                      }}
                    </el-tag>
                    <span class="text-xs text-text_color_secondary">
                      {{ t("system.security.appLock.description") }}
                    </span>
                  </div>
                  <div class="flex flex-wrap items-center gap-2">
                    <el-button @click="openPasswordDialog">
                      {{
                        t(
                          appLockStore.enabled
                            ? "system.security.appLock.change"
                            : "system.security.appLock.set"
                        )
                      }}
                    </el-button>
                    <el-button
                      v-if="appLockStore.enabled"
                      type="danger"
                      plain
                      @click="openRemoveDialog"
                    >
                      {{ t("system.security.appLock.remove") }}
                    </el-button>
                  </div>
                </div>
              </el-form-item>
            </el-col>
            <el-col :span="24">
              <el-form-item :label="t('system.security.appLock.lockOnStartup')">
                <div class="flex flex-col gap-1 items-start">
                  <el-switch
                    v-model="formData.lockOnStartup"
                    :active-text="t('common.yes')"
                    :inactive-text="t('common.no')"
                    inline-prompt
                    :disabled="!appLockStore.enabled"
                    @change="handleChange"
                  />
                  <span class="text-xs text-text_color_secondary">
                    {{ t("system.security.appLock.lockOnStartupHint") }}
                  </span>
                </div>
              </el-form-item>
            </el-col>
            <el-col :span="24">
              <el-form-item :label="t('system.security.appLock.autoLock')">
                <div class="flex flex-col gap-1 items-start">
                  <el-select
                    v-model="formData.autoLockMinutes"
                    class="!w-[200px]"
                    :disabled="!appLockStore.enabled"
                    @change="handleChange"
                  >
                    <el-option
                      v-for="minutes in autoLockOptions"
                      :key="minutes"
                      :label="autoLockLabel(minutes)"
                      :value="minutes"
                    />
                  </el-select>
                  <span class="text-xs text-text_color_secondary">
                    {{ t("system.security.appLock.autoLockHint") }}
                  </span>
                </div>
              </el-form-item>
            </el-col>

            <el-col :span="24">
              <div class="h2">{{ t("system.title.data") }}</div>
            </el-col>
            <el-col :span="24">
              <el-form-item :label="t('config.button.openData')">
                <el-button @click="handleOpenDataFolder">
                  <template #icon>
                    <IconifyIconOffline icon="folder-rounded" />
                  </template>
                  {{ t("config.button.openData") }}
                </el-button>
              </el-form-item>
            </el-col>
            <el-col :span="24">
              <el-form-item :label="t('system.diagnostics.label')">
                <div class="diagnostics-entry">
                  <div class="min-w-0">
                    <div class="font-medium">
                      {{ t("system.diagnostics.title") }}
                    </div>
                    <p class="m-0 text-xs leading-5 text-text_color_secondary">
                      {{ t("system.diagnostics.description") }}
                    </p>
                  </div>
                  <el-button
                    type="primary"
                    plain
                    class="shrink-0"
                    @click="diagnosticsVisible = true"
                  >
                    <template #icon>
                      <IconifyIconOffline icon="export" />
                    </template>
                    {{ t("system.diagnostics.action") }}
                  </el-button>
                </div>
              </el-form-item>
            </el-col>
            <el-col :span="24">
              <el-form-item :label="t('config.button.resetAll')">
                <div class="flex flex-col gap-1 items-start">
                  <el-button type="danger" plain @click="handleResetAll">
                    <template #icon>
                      <IconifyIconOffline icon="deviceReset" />
                    </template>
                    {{ t("config.button.resetAll") }}
                  </el-button>
                  <span class="text-xs leading-5 text-text_color_secondary">
                    {{ t("system.resetAllHint") }}
                  </span>
                </div>
              </el-form-item>
            </el-col>
          </el-row>
        </el-form>

        <el-dialog
          v-model="passwordDialogVisible"
          width="440px"
          :close-on-click-modal="!passwordSaving"
          :close-on-press-escape="!passwordSaving"
          :show-close="!passwordSaving"
        >
          <template #header="{ titleId, titleClass }">
            <div class="flex gap-3 items-center pr-6">
              <span class="app-lock-dialog-icon" aria-hidden="true">
                <IconifyIconOffline icon="lock-outline" />
              </span>
              <h2 :id="titleId" :class="titleClass" class="font-semibold">
                {{
                  t(
                    isChangingPassword
                      ? "system.security.appLock.changeTitle"
                      : "system.security.appLock.setTitle"
                  )
                }}
              </h2>
            </div>
          </template>
          <el-form
            ref="passwordFormRef"
            :model="passwordForm"
            :rules="passwordRules"
            label-position="top"
            @submit.prevent
          >
            <el-form-item
              v-if="isChangingPassword"
              :label="t('system.security.appLock.currentPassword')"
              prop="currentPassword"
            >
              <el-input
                v-model="passwordForm.currentPassword"
                type="password"
                show-password
                autocomplete="current-password"
                @keyup.enter="submitPassword"
              />
            </el-form-item>
            <el-form-item
              :label="t('system.security.appLock.newPassword')"
              prop="newPassword"
            >
              <el-input
                v-model="passwordForm.newPassword"
                type="password"
                show-password
                autocomplete="new-password"
                @keyup.enter="submitPassword"
              />
            </el-form-item>
            <el-form-item
              :label="t('system.security.appLock.confirmPassword')"
              prop="confirmPassword"
            >
              <el-input
                v-model="passwordForm.confirmPassword"
                type="password"
                show-password
                autocomplete="new-password"
                @keyup.enter="submitPassword"
              />
            </el-form-item>
            <p class="app-lock-dialog-hint">
              {{ t("system.security.appLock.passwordHint") }}
            </p>
            <el-text
              v-if="passwordError"
              class="block mt-2"
              type="danger"
              size="small"
              role="alert"
            >
              {{ passwordError }}
            </el-text>
          </el-form>
          <template #footer>
            <el-button
              :disabled="passwordSaving"
              @click="passwordDialogVisible = false"
            >
              {{ t("common.cancel") }}
            </el-button>
            <el-button
              type="primary"
              :loading="passwordSaving"
              @click="submitPassword"
            >
              {{ t("common.confirm") }}
            </el-button>
          </template>
        </el-dialog>

        <el-dialog
          v-model="removeDialogVisible"
          width="420px"
          :close-on-click-modal="!removeSaving"
          :close-on-press-escape="!removeSaving"
          :show-close="!removeSaving"
        >
          <template #header="{ titleId, titleClass }">
            <div class="flex gap-3 items-center pr-6">
              <span class="app-lock-dialog-icon is-danger" aria-hidden="true">
                <IconifyIconOffline icon="lock-outline" />
              </span>
              <h2 :id="titleId" :class="titleClass" class="font-semibold">
                {{ t("system.security.appLock.removeTitle") }}
              </h2>
            </div>
          </template>
          <div class="flex flex-col gap-4">
            <p class="remove-dialog-description">
              {{ t("system.security.appLock.removeHint") }}
            </p>
            <el-form label-position="top" @submit.prevent>
              <el-form-item
                :label="t('system.security.appLock.currentPassword')"
                class="!mb-0"
              >
                <el-input
                  v-model="removePassword"
                  type="password"
                  show-password
                  autocomplete="current-password"
                  :disabled="removeSaving"
                  @keyup.enter="submitRemove"
                />
              </el-form-item>
            </el-form>
            <el-text v-if="removeError" type="danger" size="small" role="alert">
              {{ removeError }}
            </el-text>
          </div>
          <template #footer>
            <el-button
              :disabled="removeSaving"
              @click="removeDialogVisible = false"
            >
              {{ t("common.cancel") }}
            </el-button>
            <el-button
              type="danger"
              :loading="removeSaving"
              @click="submitRemove"
            >
              {{ t("system.security.appLock.remove") }}
            </el-button>
          </template>
        </el-dialog>

        <DiagnosticsExportDrawer v-model="diagnosticsVisible" />
      </div>
    </div>
  </div>
</template>

<style scoped lang="scss">
.app-lock-dialog-icon {
  display: flex;
  flex: none;
  align-items: center;
  justify-content: center;
  width: 40px;
  height: 40px;
  border-radius: var(--app-radius);
  color: var(--app-primary-text);
  background: var(--app-primary-soft);
  font-size: 24px;

  &.is-danger {
    color: var(--el-color-danger);
    background: var(--el-color-danger-light-9);
  }
}

.app-lock-dialog-hint {
  margin: 0;
  color: var(--app-text-secondary);
  font-size: 12px;
  line-height: 1.6;
}

.remove-dialog-description {
  color: var(--el-text-color-regular);
  line-height: 1.6;
}

.diagnostics-entry {
  display: flex;
  gap: 16px;
  align-items: center;
  justify-content: space-between;
  width: 100%;
  padding: 12px 14px;
  border: 1px solid var(--app-border);
  border-radius: var(--app-radius);
}
</style>
