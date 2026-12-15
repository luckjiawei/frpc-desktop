export const ipcRouters: IpcRouters = {
  SERVER: {
    saveConfig: {
      path: "server/saveConfig",
      controller: "configController.saveConfig"
    },
    getServerConfig: {
      path: "server/getServerConfig",
      controller: "configController.getServerConfig"
    },
    resetAllConfig: {
      path: "server/resetAllConfig",
      controller: "configController.resetAllConfig"
    },
    exportConfig: {
      path: "server/exportConfig",
      controller: "configController.exportConfig"
    },
    getLanguage: {
      path: "server/getLanguage",
      controller: "configController.getLanguage"
    },
    saveLanguage: {
      path: "server/saveLanguage",
      controller: "configController.saveLanguage"
    },
    getTheme: {
      path: "server/getTheme",
      controller: "configController.getTheme"
    },
    saveTheme: {
      path: "server/saveTheme",
      controller: "configController.saveTheme"
    }
  },
  LOG: {
    getFrpLogContent: {
      path: "log/getFrpLogContent",
      controller: "logController.getFrpLogContent"
    },
    getAppLogContent: {
      path: "log/getAppLogContent",
      controller: "logController.getAppLogContent"
    },
    watchFrpLog: {
      path: "log/watchFrpLog",
      controller: "logController.watchFrpLog"
    },
    unwatchFrpLog: {
      path: "log/unwatchFrpLog",
      controller: "logController.unwatchFrpLog"
    },
    watchAppLog: {
      path: "log/watchAppLog",
      controller: "logController.watchAppLog"
    },
    unwatchAppLog: {
      path: "log/unwatchAppLog",
      controller: "logController.unwatchAppLog"
    },
    openFrpcLogFile: {
      path: "log/openFrpcLogFile",
      controller: "logController.openFrpcLogFile"
    },
    openAppLogFile: {
      path: "log/openAppLogFile",
      controller: "logController.openAppLogFile"
    }
  },
  VERSION: {
    getVersions: {
      path: "version/getVersions",
      controller: "versionController.getVersions"
    },
    downloadVersion: {
      path: "version/downloadVersion",
      controller: "versionController.downloadFrpVersion"
    },
    getDownloadedVersions: {
      path: "version/getDownloadedVersions",
      controller: "versionController.getDownloadedVersions"
    },
    deleteDownloadedVersion: {
      path: "version/deleteDownloadedVersion",
      controller: "versionController.deleteDownloadedVersion"
    },
    importLocalFrpcVersion: {
      path: "version/importLocalFrpcVersion",
      controller: "versionController.importLocalFrpcVersion"
    },
    detectFrpcPath: {
      path: "version/detectFrpcPath",
      controller: "versionController.detectFrpcPath"
    },
    validateFrpcPath: {
      path: "version/validateFrpcPath",
      controller: "versionController.validateFrpcPath"
    }
  },
  LAUNCH: {
    launch: {
      path: "launch/launch",
      controller: "launchController.launch"
    },
    terminate: {
      path: "launch/terminate",
      controller: "launchController.terminate"
    },
    getStatus: {
      path: "launch/getStatus",
      controller: "launchController.getStatus"
    },
    getStatuses: {
      path: "launch/getStatuses",
      controller: "launchController.getStatuses"
    },
    launchAll: {
      path: "launch/launchAll",
      controller: "launchController.launchAll"
    },
    terminateAll: {
      path: "launch/terminateAll",
      controller: "launchController.terminateAll"
    }
  },
  TUNNEL: {
    list: {
      path: "tunnel/list",
      controller: "tunnelController.list"
    },
    create: {
      path: "tunnel/create",
      controller: "tunnelController.create"
    },
    importTomlConfig: {
      path: "tunnel/importTomlConfig",
      controller: "tunnelController.importTomlConfig"
    },
    importLinkConfig: {
      path: "tunnel/importLinkConfig",
      controller: "tunnelController.importLinkConfig"
    },
    update: {
      path: "tunnel/update",
      controller: "tunnelController.update"
    },
    delete: {
      path: "tunnel/delete",
      controller: "tunnelController.delete"
    }
  },
  CLOUDFLARED: {
    getConfig: {
      path: "cloudflared/getConfig",
      controller: "cloudflaredController.getConfig"
    },
    saveConfig: {
      path: "cloudflared/saveConfig",
      controller: "cloudflaredController.saveConfig"
    },
    detectPath: {
      path: "cloudflared/detectPath",
      controller: "cloudflaredController.detectPath"
    },
    validatePath: {
      path: "cloudflared/validatePath",
      controller: "cloudflaredController.validatePath"
    }
  },
  PROXY: {
    createProxy: {
      path: "proxy/createProxy",
      controller: "proxyController.createProxy"
    },
    modifyProxy: {
      path: "proxy/modifyProxy",
      controller: "proxyController.modifyProxy"
    },
    deleteProxy: {
      path: "proxy/deleteProxy",
      controller: "proxyController.deleteProxy"
    },
    getAllProxies: {
      path: "proxy/getAllProxies",
      controller: "proxyController.getAllProxies"
    },
    modifyProxyStatus: {
      path: "proxy/modifyProxyStatus",
      controller: "proxyController.modifyProxyStatus"
    }
  },
  DISCOVERY: {
    getScopes: {
      path: "discovery/getScopes",
      controller: "discoveryController.getScopes"
    },
    start: {
      path: "discovery/start",
      controller: "discoveryController.start"
    },
    startDeep: {
      path: "discovery/startDeep",
      controller: "discoveryController.startDeep"
    },
    activate: {
      path: "discovery/activate",
      controller: "discoveryController.activate"
    },
    getSnapshot: {
      path: "discovery/getSnapshot",
      controller: "discoveryController.getSnapshot"
    },
    stop: {
      path: "discovery/stop",
      controller: "discoveryController.stop"
    }
  },
  DIAGNOSTICS: {
    exportReport: {
      path: "diagnostics/export",
      controller: "diagnosticsController.exportReport"
    }
  },
  SYSTEM: {
    getSystemConfig: {
      path: "system/getSystemConfig",
      controller: "systemController.getSystemConfig"
    },
    saveSystemConfig: {
      path: "system/saveSystemConfig",
      controller: "systemController.saveSystemConfig"
    },
    openUrl: {
      path: "system/openUrl",
      controller: "systemController.openUrl"
    },
    relaunchApp: {
      path: "system/relaunchApp",
      controller: "systemController.relaunchApp"
    },
    getGuideStatus: {
      path: "system/getGuideStatus",
      controller: "systemController.getGuideStatus"
    },
    completeGuide: {
      path: "system/completeGuide",
      controller: "systemController.completeGuide"
    },
    getAppLockStatus: {
      path: "system/getAppLockStatus",
      controller: "systemController.getAppLockStatus"
    },
    setAppLockState: {
      path: "system/setAppLockState",
      controller: "systemController.setAppLockState"
    },
    setAppLockPassword: {
      path: "system/setAppLockPassword",
      controller: "systemController.setAppLockPassword"
    },
    removeAppLockPassword: {
      path: "system/removeAppLockPassword",
      controller: "systemController.removeAppLockPassword"
    },
    verifyAppLockPassword: {
      path: "system/verifyAppLockPassword",
      controller: "systemController.verifyAppLockPassword"
    },
    openAppData: {
      path: "system/openAppData",
      controller: "systemController.openAppData"
    },
    selectLocalFile: {
      path: "system/selectLocalFile",
      controller: "systemController.selectLocalFile"
    },
    getFrpcDesktopGithubLastRelease: {
      path: "system/getFrpcDesktopGithubLastRelease",
      controller: "systemController.getFrpcDesktopGithubLastRelease"
    },
    checkUpdate: {
      path: "system/updater/check",
      controller: "updaterController.check"
    },
    installUpdate: {
      path: "system/updater/install",
      controller: "updaterController.install"
    }
  }
};

export const listeners: Listeners = {
  discoveryUpdated: {
    listenerMethod: "discovery.updated",
    channel: "discovery:updated"
  },
  tunnelLog: {
    listenerMethod: "logStream.tunnelLog",
    channel: "tunnel:log"
  },
  appLog: {
    listenerMethod: "logStream.appLog",
    channel: "app:log"
  },
  watchTunnelStatus: {
    listenerMethod: "runtimeManager.watchTunnelStatus",
    channel: "tunnel:status"
  },
  watchSystemUsage: {
    listenerMethod: "systemService.getSystemUsage",
    channel: "system:watchSystemUsage"
  },
  appLock: {
    listenerMethod: "appLock.lock",
    channel: "app:lock"
  },
  updateProgress: {
    listenerMethod: "updater.progress",
    channel: "updater:progress"
  },
  diagnosticsProgress: {
    listenerMethod: "diagnosticsController.progress",
    channel: "diagnosticsProgress"
  }
};
