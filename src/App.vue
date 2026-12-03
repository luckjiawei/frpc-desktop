<script lang="ts">
import { ElConfigProvider } from "element-plus";
import en from "element-plus/dist/locale/en.mjs";
import zhCn from "element-plus/dist/locale/zh-cn.mjs";
import zhTw from "element-plus/dist/locale/zh-tw.mjs";
import { defineComponent } from "vue";
import AppLockScreen from "./components/AppLockScreen.vue";
import { useAppLockStore } from "./store/appLock";
import { useFrpcDesktopStore } from "./store/frpcDesktop";

export default defineComponent({
  name: "App",
  components: {
    [ElConfigProvider.name]: ElConfigProvider,
    AppLockScreen
  },
  computed: {
    currentLocale() {
      const language = useFrpcDesktopStore().frpcDesktopLanguage;
      if (language === "zh-CN") return zhCn;
      if (language === "zh-TW") return zhTw;
      return en;
    },
    appLockReady() {
      return useAppLockStore().ready;
    },
    appLockLocked() {
      return useAppLockStore().locked;
    }
  }
});
</script>

<template>
  <el-config-provider :locale="currentLocale">
    <div
      v-show="appLockReady && !appLockLocked"
      class="w-full h-full"
      :inert="!appLockReady || appLockLocked"
    >
      <router-view />
    </div>
    <app-lock-screen v-if="appLockReady && appLockLocked" />
  </el-config-provider>
</template>
