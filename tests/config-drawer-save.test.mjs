import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { test } from "node:test";
import vm from "node:vm";
import { compileScript, parse } from "@vue/compiler-sfc";
import ts from "typescript";
import * as vue from "vue";

const require = createRequire(import.meta.url);

const { descriptor } = parse(
  readFileSync(
    new URL("../src/views/config/ConfigDrawer.vue", import.meta.url),
    "utf8"
  )
);
const { outputText } = ts.transpileModule(
  compileScript(descriptor, { id: "config-drawer-test" }).content,
  {
    compilerOptions: {
      module: ts.ModuleKind.CommonJS,
      target: ts.ScriptTarget.ES2022,
      esModuleInterop: true
    }
  }
);

const serverConfig = () => ({
  _id: "tunnel-1",
  frpcVersion: null,
  customFrpcPath: "",
  multiuser: false,
  user: "",
  serverAddr: "frps.example.test",
  serverPort: 7000,
  loginFailExit: false,
  udpPacketSize: 1500,
  auth: {
    method: "oidc",
    token: "",
    oidc: {
      clientID: "client",
      clientSecret: "secret",
      tokenEndpointURL: "https://idp.example.test/token",
      audience: "",
      scope: "",
      additionalEndpointParams: {}
    }
  },
  log: { to: "", level: "info", maxDays: 3, disablePrintColor: false },
  webServer: {
    enable: true,
    addr: "127.0.0.1",
    port: 57400,
    user: "",
    password: "",
    pprofEnable: false
  },
  transport: {
    dialServerTimeout: 10,
    dialServerKeepalive: 7200,
    poolCount: 0,
    tcpMux: true,
    tcpMuxKeepaliveInterval: 30,
    protocol: "tcp",
    connectServerLocalIP: "",
    proxyURL: "",
    tls: {
      enable: true,
      certFile: "",
      keyFile: "",
      trustedCaFile: "",
      serverName: "",
      disableCustomTLSFirstByte: true
    },
    heartbeatInterval: 30,
    heartbeatTimeout: 90
  },
  metadatas: {},
  system: {
    launchAtStartup: false,
    silentStartup: false,
    autoConnectOnStartup: false,
    language: "en-US",
    appLogLevel: "info"
  }
});

function mountDrawer() {
  const drawerVisible = vue.ref(false);
  const pending = [];
  const handlers = new Map();
  const messages = [];
  const confirms = [];

  const message = type => payload => messages.push({ type, payload });
  message.warning = message("warning");
  message.error = message("error");
  message.success = message("success");

  const dependencies = {
    vue: {
      ...vue,
      useModel: () => drawerVisible,
      onMounted: callback => callback(),
      onUnmounted: () => {}
    },
    "vue-i18n": { useI18n: () => ({ t: key => key }) },
    "element-plus": {
      ElMessage: message,
      ElMessageBox: {
        confirm: (...args) => {
          confirms.push(args);
          return Promise.reject(new Error("cancelled"));
        }
      }
    },
    "@vueuse/core": { useDebounceFn: fn => fn },
    "@/core/IpcRouter": {
      ipcRouters: {
        SERVER: {
          getServerConfig: { path: "server/getServerConfig" },
          saveConfig: { path: "server/saveConfig" }
        },
        SYSTEM: { selectLocalFile: { path: "system/selectLocalFile" } },
        VERSION: {
          detectFrpcPath: { path: "version/detectFrpcPath" },
          validateFrpcPath: { path: "version/validateFrpcPath" }
        }
      }
    },
    "@/utils/ipcUtils": {
      on: (route, listener) => {
        handlers.set(route.path, listener);
        return () => handlers.delete(route.path);
      },
      send: (route, args) => pending.push({ route, args })
    },
    "@/store/frpcDesktop": {
      useFrpcDesktopStore: () => ({
        downloadedVersions: [],
        refreshDownloadedVersion() {}
      })
    },
    "@/store/tunnel": {
      useTunnelStore: () => ({ tunnels: [], refreshTunnels() {} })
    },
    "@/router": { default: { push() {} } },
    "@/components/IconifyIcon/src/iconifyIconOffline": {},
    "./TunnelSettings.vue": {},
    "./LogConfig.vue": {},
    "./WebServerConfig.vue": {}
  };

  const module = { exports: {} };
  vm.runInNewContext(outputText, {
    module,
    exports: module.exports,
    require: name => {
      if (name in dependencies) return dependencies[name];
      return require(name);
    },
    window: { addEventListener() {}, removeEventListener() {} },
    console
  });

  const scope = vue.effectScope();
  const page = scope.run(() =>
    module.exports.default.setup(
      { tunnel: { id: "tunnel-1", name: "Test", autoStart: false } },
      { expose() {}, emit() {} }
    )
  );
  page.formRef.value = {
    validate: callback => callback(true),
    clearValidate() {},
    fields: []
  };

  return {
    page,
    pending,
    handlers,
    messages,
    confirms,
    close: () => scope.stop()
  };
}

const settle = async () => {
  for (let i = 0; i < 5; i++) await vue.nextTick();
};

async function openDrawer(harness) {
  harness.page.drawerVisible.value = true;
  await settle();
  const load = harness.handlers.get("server/getServerConfig");
  assert.ok(load, "drawer should request the saved config");
  load(serverConfig());
  await settle();
}

async function save(harness) {
  harness.page.handleSubmit();
  await settle();
  const request = harness.pending.find(p => p.route.path === "server/saveConfig");
  assert.ok(request, "save should be sent");
  const handler = harness.handlers.get("server/saveConfig");
  assert.ok(handler, "save listener should be registered");
  handler();
  await settle();
  return request;
}

const closeWithCheck = harness => {
  let closed = false;
  harness.page.handleBeforeClose(() => {
    closed = true;
  });
  return closed;
};

test("saving commits a typed OIDC param row and clears the unsaved state", async () => {
  const h = mountDrawer();
  try {
    await openDrawer(h);
    h.page.newOidcParam.key = "extra";
    h.page.newOidcParam.value = "value";

    const request = await save(h);

    assert.deepEqual(
      JSON.parse(JSON.stringify(request.args.auth.oidc.additionalEndpointParams)),
      { extra: "value" }
    );
    assert.equal(h.page.newOidcParam.key, "");
    assert.equal(h.page.newOidcParam.value, "");
    assert.equal(h.page.formDirty.value, false);
    assert.equal(closeWithCheck(h), true);
    assert.equal(h.confirms.length, 0);
  } finally {
    h.close();
  }
});

test("saving commits a typed metadata row", async () => {
  const h = mountDrawer();
  try {
    await openDrawer(h);
    h.page.newMetadata.key = "region";
    h.page.newMetadata.value = "cn";

    const request = await save(h);

    assert.deepEqual(JSON.parse(JSON.stringify(request.args.metadatas)), {
      region: "cn"
    });
    assert.equal(h.page.formDirty.value, false);
    assert.equal(closeWithCheck(h), true);
    assert.equal(h.confirms.length, 0);
  } finally {
    h.close();
  }
});

test("an incomplete draft warns instead of saving", async () => {
  const h = mountDrawer();
  try {
    await openDrawer(h);
    h.page.newOidcParam.value = "value";
    h.page.handleSubmit();
    await settle();

    assert.equal(
      h.pending.some(p => p.route.path === "server/saveConfig"),
      false
    );
    assert.equal(h.messages.at(-1).type, "warning");
  } finally {
    h.close();
  }
});

test("closing right after saving does not warn while the save is in flight", async () => {
  const h = mountDrawer();
  try {
    await openDrawer(h);
    h.page.formData.value.serverAddr = "changed.example.test";
    h.page.handleSubmit();
    await settle();

    assert.equal(h.page.formDirty.value, false);
    assert.equal(closeWithCheck(h), true);
    assert.equal(h.confirms.length, 0);

    h.handlers.get("server/saveConfig")();
    await settle();
    assert.equal(h.page.formDirty.value, false);
  } finally {
    h.close();
  }
});

test("edits made after saving still count as unsaved, and reverting clears them", async () => {
  const h = mountDrawer();
  try {
    await openDrawer(h);
    await save(h);

    h.page.formData.value.serverAddr = "edited.example.test";
    await settle();
    assert.equal(h.page.formDirty.value, true);
    assert.equal(closeWithCheck(h), false);
    assert.equal(h.confirms.length, 1);

    h.page.formData.value.serverAddr = "frps.example.test";
    await settle();
    assert.equal(h.page.formDirty.value, false);
    assert.equal(closeWithCheck(h), true);
    assert.equal(h.confirms.length, 1);
  } finally {
    h.close();
  }
});

test("edits made while a save is in flight stay dirty after the response", async () => {
  const h = mountDrawer();
  try {
    await openDrawer(h);
    h.page.formData.value.serverAddr = "first.example.test";
    h.page.handleSubmit();
    await settle();

    h.page.formData.value.serverAddr = "second.example.test";
    await settle();

    h.handlers.get("server/saveConfig")();
    await settle();

    assert.equal(h.page.formDirty.value, true);
    assert.equal(closeWithCheck(h), false);
    assert.equal(h.confirms.length, 1);
  } finally {
    h.close();
  }
});
