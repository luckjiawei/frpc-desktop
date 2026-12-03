<script lang="ts" setup>
import IconifyIconOffline from "@/components/IconifyIcon/src/iconifyIconOffline";
import { useAppLockStore } from "@/store/appLock";
import { nextTick, onMounted, ref } from "vue";
import { useI18n } from "vue-i18n";

const { t } = useI18n();
const appLockStore = useAppLockStore();

const password = ref("");
const error = ref("");
const submitting = ref(false);
const inputRef = ref<{ focus: () => void } | null>(null);

const focusInput = () => nextTick(() => inputRef.value?.focus());

const handleUnlock = async () => {
  if (submitting.value) {
    return;
  }
  if (!password.value) {
    error.value = t("appLock.empty");
    focusInput();
    return;
  }
  submitting.value = true;
  error.value = "";
  const success = await appLockStore.unlock(password.value);
  submitting.value = false;
  if (!success) {
    error.value = t("appLock.incorrect");
    password.value = "";
    focusInput();
  }
};

onMounted(focusInput);
</script>

<template>
  <div class="app-lock">
    <div
      class="app-lock-card app-panel"
      role="dialog"
      aria-modal="true"
      :aria-label="t('appLock.title')"
    >
      <div class="app-lock-logo">
        <img src="/logo/only/128x128.png" alt="" />
        <span class="app-lock-badge" aria-hidden="true">
          <IconifyIconOffline icon="lock-outline" />
        </span>
      </div>
      <h1 class="app-lock-title">{{ t("appLock.title") }}</h1>
      <p class="app-lock-desc">{{ t("appLock.description") }}</p>
      <el-input
        ref="inputRef"
        v-model="password"
        class="app-lock-input"
        type="password"
        size="large"
        show-password
        :placeholder="t('appLock.passwordPlaceholder')"
        :disabled="submitting"
        @keyup.enter="handleUnlock"
      />
      <p class="app-lock-error" role="alert">{{ error }}</p>
      <el-button
        class="app-lock-submit"
        type="primary"
        size="large"
        :loading="submitting"
        @click="handleUnlock"
      >
        {{ t("appLock.unlock") }}
      </el-button>
    </div>
  </div>
</template>

<style lang="scss" scoped>
.app-lock {
  position: fixed;
  inset: 0;
  z-index: 5000;
  width: 100%;
  height: 100%;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 24px;
  background: var(--app-page-bg);
}

.app-lock-card {
  width: min(380px, 100%);
  padding: 32px 28px 26px;
  display: flex;
  flex-direction: column;
  align-items: center;
  text-align: center;
}

.app-lock-logo {
  position: relative;
  width: 56px;
  height: 56px;
  margin-bottom: 16px;

  img {
    width: 100%;
    height: 100%;
  }
}

.app-lock-badge {
  position: absolute;
  right: -8px;
  bottom: -6px;
  width: 26px;
  height: 26px;
  display: flex;
  align-items: center;
  justify-content: center;
  border-radius: 50%;
  font-size: 15px;
  color: var(--app-primary-text);
  background: var(--app-primary-soft);
  border: 2px solid var(--app-surface);
}

.app-lock-title {
  margin: 0;
  font-size: 18px;
  font-weight: 600;
  color: var(--el-text-color-primary);
}

.app-lock-desc {
  margin: 8px 0 0;
  font-size: 13px;
  color: var(--app-text-secondary);
}

.app-lock-input {
  width: 100%;
  margin-top: 20px;
}

.app-lock-error {
  width: 100%;
  min-height: 18px;
  margin: 6px 0 10px;
  font-size: 12px;
  color: var(--el-color-danger);
}

.app-lock-submit {
  width: 100%;
}
</style>
