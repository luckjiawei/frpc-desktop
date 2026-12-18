export default {
  app: {
    title: "Frpc Desktop",
    description:
      "Auto start on boot / Visual configuration / Free and open source, for a better experience."
  },
  discovery: {
    lan: {
      refresh: "Refresh",
      searching: "Discovering devices and services…",
      stale: "Showing the previous result while rediscovering…",
      failed:
        "Discovery did not finish. Expand “More options” to check the source status, then retry.",
      restored:
        "Restored {hosts} hosts and {ports} ports, {mapped} already mapped",
      checking: "checking for changes",
      updatedAt: "Updated {time}",
      justNow: "just now",
      minutesAgo: "{count} min ago",
      searchPlaceholder: "Search host, address, port or service",
      onlyUnmapped: "Unmapped only",
      onlyIpv4: "IPv4 only",
      onlyIpv6: "IPv6 only",
      osUnknown: "Unknown system",
      moreProxies: "{count} proxies",
      unnamedHost: "No name reported",
      mappedOf: "{mapped}/{total} mapped",
      portCount: "{count} ports",
      lastSeenAt: "Seen {time}",
      mapped: "Mapped",
      mappedTo: "Proxy “{name}” · {tunnel} · local {target}",
      viewProxy: "View proxy",
      recreateHint: "Create the proxy again with this port",
      mappedNote:
        "“Mapped” means an existing proxy already targets this host and port; creating another one would conflict.",
      osNote:
        "System information comes from the device itself and is informational only.",
      deepScan: "Deep scan all ports",
      deepScanHint:
        "This host only, 65,535 ports, may take tens of seconds; you can stop it at any time.",
      deepScanning: "Deep scanning {address}",
      more: "More options",
      extraNetworks: "Extra networks",
      extraNetworksPlaceholder: "e.g. 192.168.200.0/24 or 192.168.200.*",
      extraNetworksHint:
        "Private IPv4 only, up to 4 ranges. Edited ranges are re-probed through the selected interface automatically. Scans may take longer."
    },
    restart: "Discover again",
    stop: "Stop",
    search: "Search devices, addresses or services",
    interface: "Network interface",
    chooseScope: "Choose a network interface",
    virtual: "Virtual interface",
    sourceFilter: "Discovery source",
    serviceTypeFilter: "Announced service type",
    transportFilter: "Service transport",
    preparing: "Preparing discovery…",
    searching: "Discovering devices and services…",
    elapsed: "{seconds}s",
    deviceCount: "{count} devices",
    scope: "Selected network: {name}",
    coverage:
      "One limited scan of the selected local network. Announcements, neighbor records and common TCP checks may miss sleeping devices, isolated clients or unadvertised services. Results are kept only in memory.",
    probes:
      "TCP checks: {completed} / {planned} · Candidate addresses: {addresses}",
    noScopes: "No active local network interface",
    noResults: "No devices or services found in this scan",
    noMatches: "No results match these filters",
    emptyHint:
      "Check your network connection. Firewall rules, multicast filtering and client isolation can limit discovery.",
    clearFilters: "Clear filters",
    failed:
      "Discovery could not complete. Check the source outcomes and try again.",
    networkChanged: "The network changed. Reloading the available interfaces.",
    partial:
      "Some checks didn't finish, so a few devices may be missing. Everything listed is still usable.",
    truncated:
      "The result limit was reached, so some devices or services aren't listed.",
    viewDetails: "View sources",
    device: "Device / address",
    service: "Service",
    services: "Services",
    address: "Target address",
    port: "Port",
    transport: "Transport",
    verification: "Verification",
    action: "Action",
    lastSeen: "Last discovered",
    unknown: "Unknown",
    unnamedService: "Unnamed service",
    noServices:
      "No matching services. A device record alone cannot create a proxy.",
    neighborHint: "Neighbor record; current reachability unknown",
    announced: "Announced service",
    createProxy: "Create proxy",
    createInstance: "Create an instance",
    instance: "frpc instance",
    proxyType: "Proxy type",
    continue: "Continue to proxy settings",
    draftInvalid:
      "This discovery draft is no longer valid. Check the instance, address and compatible proxy type, then select the service again.",
    draftConflict:
      "A discovery draft is already pending. Open the Proxy page to finish or discard it first.",
    discardEditTitle: "Discard unsaved proxy changes?",
    discardEditMessage:
      "Opening the discovered service will discard your current unsaved proxy changes. Continue?",
    draftReady:
      "Discovery draft loaded. Review the target and remote configuration, then save explicitly. The proxy has not been saved or started.",
    navigationFailed:
      "Could not open proxy settings. Your draft is pending; open the Proxy page to continue.",
    creation: {
      stale:
        "These results are stale or being refreshed. Wait for new results before creating a proxy.",
      ipv6: "IPv6 is shown for discovery only. Creating proxies is disabled until address and interface scope handling is verified through frpc.",
      expired:
        "This announcement has expired or been withdrawn. Discover again before creating a proxy.",
      review:
        "Only a temporary draft is created. Review remote ports or domains in proxy settings, then save and start the proxy yourself.",
      unverified:
        "Announcements and TCP checks do not guarantee application health or successful forwarding. UDP reachability is not checked."
    },
    status: {
      pending: "Waiting to start",
      running: "Discovering",
      completed: "Scan complete",
      stopped: "Stopped",
      timedOut: "Time limit reached",
      failed: "Discovery failed",
      networkChanged: "Network changed"
    },
    phase: {
      pending: "Preparing",
      collecting: "Collecting announcements and neighbor records",
      probing: "Checking TCP connections",
      finished: "Snapshot retained"
    },
    sources: {
      mdns: "mDNS / DNS-SD",
      ssdp: "SSDP",
      active: "Active probe",
      neighbor: "Neighbor table",
      tcpProbe: "TCP check",
      tcp: "TCP check",
      other: "Other source"
    },
    sourceStatus: {
      pending: "Pending",
      running: "Collecting",
      completed: "Complete",
      unavailable: "Unavailable"
    },
    verificationStatus: {
      notChecked: "Reachability not checked",
      tcpReachable: "TCP connection accepted",
      refused: "TCP connection refused",
      timeout: "TCP check timed out",
      unreachable: "Network unreachable"
    },
    reasons: {
      busy: "Another discovery task is still releasing resources. Try again shortly.",
      networkChanged:
        "The network kept changing, so automatic reload stopped. Check your connection and discover again.",
      unavailable:
        "Discovery is unavailable. Check your network and permissions, then try again.",
      invalidArguments:
        "The discovery scope is no longer valid. Reload the available interfaces by discovering again.",
      invalidNetworks:
        "Invalid extra networks: private IPv4 only, up to 4 ranges, prefix /16 or narrower.",
      notFound: "This scan has expired. Discover again to get fresh results.",
      activationExpired: "The scan did not start in time. Discover again.",
      forbidden:
        "This scan cannot be accessed from this window. Discover again.",
      recoveryFailed:
        "Discovery updates could not be recovered. The scan was stopped; try again."
    },
    warnings: {
      deviceLimit: "The device limit was reached; some devices are omitted.",
      serviceLimit: "The service limit was reached; some services are omitted.",
      snapshotLimit:
        "The result size limit was reached; this snapshot is truncated.",
      candidateLimit:
        "Only a limited number of candidate addresses were checked.",
      extraAddressLimit:
        "Too many extra network addresses; only the first 256 were checked.",
      probeLimit:
        "The TCP check budget was reached; remaining ports were not checked.",
      sourceLimit: "A discovery source reached its record limit.",
      sourceUnavailable: "One or more discovery sources are unavailable.",
      addressFamilyUnavailable:
        "This source cannot discover every address family on the selected interface.",
      activationExpired:
        "The scan expired before it could start. Discover again.",
      networkChanged:
        "The network changed during discovery; previous results are stale.",
      probeUnavailable:
        "Some TCP checks could not run on the selected interface.",
      socketUnavailable:
        "The discovery socket could not be opened. Check network permissions and multicast support.",
      sendFailed: "Discovery requests could not be sent on this interface.",
      receiveFailed:
        "Discovery responses could not be received on this interface.",
      commandUnavailable:
        "The system neighbor lookup is unavailable on this platform.",
      commandFailed: "The system neighbor lookup failed.",
      outputLimit: "The system neighbor results exceeded the size limit.",
      commandTimedOut: "The system neighbor lookup timed out.",
      interfaceUnavailable: "The selected network interface is unavailable.",
      stopped: "Discovery was stopped; unchecked items remain unknown.",
      cancelled: "Some discovery sources were cancelled before finishing.",
      sourceLimited:
        "A discovery source or check was limited. Permissions, multicast availability or system support may reduce coverage."
    }
  },
  router: {
    home: {
      title: "Dashboard"
    },
    tunnel: {
      title: "Instances"
    },
    proxy: {
      title: "Proxy"
    },
    discovery: {
      title: "Discovery"
    },
    download: {
      title: "Download"
    },
    system: {
      title: "Settings"
    },
    logger: {
      title: "Logger"
    },
    about: {
      title: "About"
    }
  },
  layout: {
    navigation: "Main navigation",
    memory: "Memory",
    resourceUsageHint:
      "Frpc-Desktop and its child processes. CPU: share of total CPU capacity; memory: combined resident memory.",
    collapseMenu: "Collapse sidebar",
    expandMenu: "Expand sidebar",
    about: "About Frpc Desktop",
    guide: {
      home: "The dashboard summarizes the running state, proxy count and connection errors of every instance.",
      tunnel:
        "Manage frpc instances here: create, start or disconnect, open an instance's config, or view its logs.",
      proxy:
        "Configure and manage proxies here. Adding, editing and deleting proxies can all be done on this page.",
      download: "Download the latest frp versions from here.",
      system:
        "Global options such as launch at startup, silent startup, auto connect and language live here.",
      logger:
        "Application logs live here; each instance's frpc log is on the instance page.",
      version:
        "See the installed Frpc-Desktop version and check for updates here.",
      next: "Next",
      prev: "Previous",
      done: "🎉 Get Started"
    },
    theme: {
      title: "Appearance",
      light: "Light",
      dark: "Dark",
      auto: "System"
    },
    lockNow: "Lock now"
  },
  appLock: {
    title: "Frpc Desktop is locked",
    description: "Enter your app lock password to continue.",
    passwordPlaceholder: "Password",
    unlock: "Unlock",
    empty: "Enter your password",
    incorrect: "Incorrect password"
  },
  home: {
    uptime: {
      days: "{days}d ",
      hours: "{hours}h ",
      minutes: "{minutes}m ",
      seconds: "{seconds}s"
    },
    dashboard: {
      notConfigured: "No server configured yet",
      instances: "Running instances",
      instancesHint: "{total} in total",
      errors: "Connection errors",
      errorsHint: "Check logs on the Instances page",
      noErrors: "All good",
      statusTitle: "Instance status",
      manageInstances: "Manage instances",
      noInstances: "No instances",
      status: "Status",
      instance: "Instance",
      proxies: "Proxies",
      proxiesValue: "{enabled} / {total} enabled",
      server: "Server",
      manage: "Manage versions",
      frpcVersion: "frpc version",
      cloudflareManaged: "Routes managed in Cloudflare",
      tokenMissing: "No tunnel token yet"
    },
    status: {
      running: "Running",
      disconnected: "Disconnected",
      connectionError: "Connection Failed",
      runningTime: "Running Time"
    },
    button: {
      start: "Start",
      stop: "Stop"
    },
    alert: {
      configRequired: {
        title: "Prompt",
        message:
          "Please go to the config page and modify the configuration before starting",
        confirm: "Go to Config"
      },
      versionNotFound: {
        title: "Prompt",
        message:
          "Please go to the config page and select the version before starting",
        confirm: "Go to Config"
      },
      webServerPortInUse: {
        title: "Prompt",
        message:
          "The web server port is already in use, please go to the config page and change the port",
        confirm: "Go to Config"
      },
      visitorPortInUse: {
        title: "Prompt",
        message:
          "A visitor bind port is already in use (possibly by another instance). Change the proxy configuration before starting",
        confirm: "Go to Proxies"
      }
    }
  },
  system: {
    title: {
      security: "Security",
      data: "Data"
    },
    security: {
      appLock: {
        label: "App lock",
        description:
          "Require a password to unlock the app when it starts or when you lock it manually.",
        enabled: "Enabled",
        disabled: "Not set",
        set: "Set password",
        change: "Change password",
        remove: "Remove",
        lockOnStartup: "Lock on startup",
        lockOnStartupHint:
          "Ask for the password the next time the app starts. The app also stays locked if it was locked when it closed.",
        autoLock: "Auto lock",
        autoLockHint:
          "Lock the app after this period without activity. Choose Off to disable.",
        autoLockOff: "Off",
        autoLockMinutes: "{count} minutes",
        setTitle: "Set App Lock Password",
        changeTitle: "Change App Lock Password",
        removeTitle: "Remove App Lock",
        currentPassword: "Current password",
        newPassword: "New password",
        confirmPassword: "Confirm new password",
        passwordHint:
          "At least 6 characters. The password cannot be recovered if you forget it.",
        currentRequired: "Enter your current password",
        newRequired: "Enter a new password",
        newLength: "Use 6 to 128 characters",
        confirmRequired: "Enter the new password again",
        confirmMismatch: "The two passwords do not match",
        incorrect: "Incorrect password",
        setSuccess: "App lock password set",
        changeSuccess: "App lock password changed",
        removeSuccess: "App lock removed",
        removeHint: "Enter the current password to remove the app lock.",
        removeRequired: "Enter your current password"
      }
    },
    diagnostics: {
      label: "Diagnostics & logs",
      title: "Export diagnostic report",
      description:
        "Package app information, instance configs, logs and plugins into a redacted ZIP that stays on this computer.",
      action: "Export report",
      drawerTitle: "Export Diagnostic Report",
      scope: {
        label: "Instance scope",
        current: "Current instance",
        all: "All instances",
        allWithCount: "All instances ({count})",
        currentHint: "Exports the configuration and logs of {name}.",
        allHint: "Exports the configuration and logs of all {count} instances.",
        noCurrent:
          "No current instance is selected, so all instances will be exported.",
        noInstances: "No instances to export yet",
        noInstancesHint:
          "Create an instance and save its configuration, then come back to export a diagnostic report."
      },
      logRange: {
        label: "Log range",
        h1: "Last hour",
        h24: "Last 24 hours",
        d7: "Last 7 days",
        hint: "Logs are cut to the selected time window. Each file is capped at 10 MB and the whole report at 50 MB."
      },
      privacy: {
        label: "Strict privacy mode",
        hint: "IP addresses and domain names are hashed by default. Turn this off to keep server addresses and ports for connectivity troubleshooting."
      },
      contents: {
        label: "What the report contains",
        manifestHint: "Report version, generation time and file list",
        runtimeHint:
          "App version, OS, architecture, frpc version and run state",
        configHint: "Effective configuration after redaction",
        logsHint: "desktop.log, frpc-stdout.log, frpc-stderr.log",
        pluginsHint:
          "Plugin names, versions and enabled state, without plugin keys"
      },
      redaction: {
        label: "Redaction",
        fields:
          "Fields such as token, password, secret and webhook, plus auth sections, become ***REDACTED***. Bearer tokens, JWTs, private keys and URLs with credentials in logs are detected and replaced, then the whole package is scanned once more.",
        local:
          "The local user name, home directory and host name are redacted by default; anything uncertain is removed.",
        upload:
          "The report stays on this computer. Nothing is uploaded and no network request is made."
      },
      progress: {
        label: "Generating report",
        prepare: "Preparing",
        collecting: "Collecting app and instance information",
        logs: "Reading logs",
        redacting: "Redacting",
        packaging: "Packaging ZIP",
        done: "Done"
      },
      result: {
        title: "Export complete",
        size: "File size",
        instances: "Instances",
        logFiles: "Log files",
        redactedFields: "Redacted fields",
        openFolder: "Open containing folder",
        copyPath: "Copy path",
        again: "Export again",
        openFailed:
          "Could not open the containing folder. Open the path manually.",
        copied: "Path copied"
      },
      error: {
        title: "Export failed",
        hint: "The report was not created. Check the file named above and try again; file contents are never shown here.",
        retry: "Retry"
      },
      start: "Start export"
    },
    resetAllHint:
      "Deletes all instances, proxies and system settings. Downloaded frpc versions are kept.",
    alert: {
      resetAll: {
        title: "Reset All Config",
        message:
          "All instances are stopped and deleted together with their proxies, and system settings are restored to defaults. This cannot be undone. Continue?",
        confirm: "Reset",
        cancel: "Cancel"
      }
    }
  },
  tunnel: {
    switcher: "Switch instance",
    autoStart: "Auto connect on startup",
    autoStartHint:
      'Also requires "Auto connect on startup" to be enabled in Settings',
    empty: "No instances yet. Create an instance to get started.",
    noFrpc: "Create an frpc instance before adding proxies.",
    log: {
      title: "{name} · Logs"
    },
    config: {
      title: "{name} · Config"
    },
    provider: {
      frpc: "frpc",
      cloudflared: "Cloudflare Tunnel",
      frpcDescription: "Connect to your own frps server",
      cloudflaredDescription: "Expose services through Cloudflare's network"
    },
    meta: {
      connector: "Connector",
      routes: "Routes",
      tokenConfigured: "Token configured",
      tokenMissing: "No tunnel token yet",
      routesInDashboard: "Managed in Cloudflare dashboard"
    },
    cloudflared: {
      tab: {
        instance: "Instance",
        tunnel: "Tunnel",
        client: "Client",
        advanced: "Advanced"
      },
      intro:
        'Create a tunnel in the Cloudflare dashboard (Zero Trust → Networks → Tunnels), choose "cloudflared" as the connector, and copy its token. Public hostnames are configured in the dashboard.',
      openDashboard: "Open Cloudflare dashboard",
      source: {
        label: "Source",
        downloaded: "Downloaded",
        custom: "Local file"
      },
      version: {
        label: "Version",
        placeholder: "Select a downloaded version",
        empty: "No downloaded versions",
        autoHint:
          "If left empty, a cloudflared found in PATH (e.g. installed with Homebrew) is used"
      },
      customPath: {
        label: "File path",
        placeholder: "Path to the cloudflared executable",
        requireMessage: "Enter the cloudflared path",
        autoDetectSuccess: "Found cloudflared:",
        autoDetectNotFound: "cloudflared was not found on this computer",
        detectedVersion: "Detected version"
      },
      token: {
        label: "Tunnel token",
        placeholder:
          "Paste the token, or the whole install command from the dashboard",
        requireMessage: "Enter the tunnel token",
        invalidMessage:
          "This does not look like a tunnel token. Copy it from the connector install command",
        extracted: "Token extracted from the pasted command"
      },
      protocol: {
        label: "Protocol",
        auto: "Auto (QUIC, falls back to HTTP/2)",
        tips: "Choose HTTP/2 if your network blocks UDP traffic on port 7844"
      },
      edgeIpVersion: {
        label: "Edge IP version",
        auto: "Auto"
      },
      logLevel: {
        label: "Log level"
      }
    },
    create: {
      title: "New Instance",
      name: "Instance name",
      namePlaceholder: "e.g. Office frps",
      provider: "Instance type",
      method: "Creation method",
      manual: "Fill in manually",
      manualDescription:
        "Create the instance, then open its settings to enter the server details",
      toml: "Import TOML",
      tomlDescription:
        "Create the instance, proxies and Visitors from frpc.toml",
      link: "Import link",
      linkDescription: "Paste a frp:// config link shared by Frpc-Desktop",
      linkLabel: "Config link",
      linkPlaceholder: "frp://...",
      linkInvalid: "Invalid link. Paste a complete frp:// link",
      tomlHint:
        "Choose frpc.toml after clicking “Select file and create”. Canceling the file picker creates nothing.",
      submitManual: "Create instance",
      submitToml: "Select file and create",
      submitLink: "Create from link",
      failed: "Failed to create the instance"
    },
    button: {
      create: "New Instance",
      startAll: "Start All",
      stopAll: "Stop All",
      config: "Config",
      proxies: "Proxies",
      logs: "Logs",
      copyLink: "Copy link",
      rename: "Rename",
      delete: "Delete",
      more: "More actions"
    },
    prompt: {
      renameTitle: "Rename Instance",
      nameLabel: "Instance name",
      namePlaceholder: "e.g. Office frps",
      nameInvalid: "Enter a name of 1-64 characters",
      confirm: "OK",
      cancel: "Cancel"
    },
    delete: {
      title: "Delete Instance",
      frpcDescription:
        "This instance's configuration and all of its proxies will be removed. If running, it will be stopped first.",
      cloudflaredDescription:
        "This instance's local configuration will be removed. If running, it will be stopped first. Tunnels and routes in the Cloudflare dashboard are not affected.",
      irreversible:
        "This action cannot be undone. Please confirm before deleting.",
      confirm: "Delete",
      cancel: "Cancel"
    },
    closeDirty: {
      title: "Unsaved Changes",
      message:
        "Settings of this instance have not been saved and will be lost if you close. Continue?",
      confirm: "Discard",
      cancel: "Keep Editing"
    },
    message: {
      createSuccess: "Instance created",
      importSuccess:
        "Configuration imported as a new instance. No app restart is needed. Select an frpc executable before starting.",
      copyLinkSuccess: "Config link copied. Keep it safe",
      copyLinkFailed: "Failed to copy the config link",
      renameSuccess: "Instance renamed",
      deleteSuccess: "Instance deleted",
      launchAllFailed: "{count} instance(s) failed to start: {detail}",
      saveSuccess: "Saved. Restart the instance to apply changes"
    }
  },
  comingSoon: {
    description: "Coming soon"
  },
  download: {
    mirror: {
      placeholder: "Download proxy"
    },
    viewMode: {
      card: "Card",
      list: "List"
    },
    provider: {
      label: "Tool"
    },
    cloudflaredUnsupported:
      "No cloudflared versions available (offline, or no build for this platform). You can install cloudflared yourself and pick the file in the instance config.",
    message: {
      deleteSuccess: "Delete successfully",
      copyDownloadLinkSuccess: "Copy download link successfully"
    },
    alert: {
      deleteConfirm: {
        title: "Prompt",
        message:
          'Are you sure you want to delete <span class="font-bold text-primary">{name}</span> ?',
        cancel: "Cancel",
        confirm: "Delete"
      }
    },
    version: {
      size: "Size",
      downloadCount: "Downloads",
      publishTime: "Published",
      downloaded: "Downloaded",
      notDownloaded: "Not downloaded",
      delete: "Delete",
      download: "Download",
      downloadLink: "Download Link",
      noVersions: "No available versions"
    }
  },
  logger: {
    message: {
      openSuccess: "Open log successfully",
      refreshSuccess: "Refresh successfully",
      copySuccess: "Visible logs copied to clipboard"
    },
    content: {
      empty: "No log",
      noMatch: "No matching logs"
    },
    search: {
      placeholder: "Search logs..."
    },
    level: {
      all: "All",
      error: "Error",
      warn: "Warning",
      info: "Info",
      debug: "Debug"
    },
    filter: {
      label: "Filter by log level",
      clear: "Clear filters"
    },
    toolbar: {
      wrap: "Toggle line wrapping",
      copy: "Copy visible logs"
    },
    status: {
      showing: "Showing {shown} of {total}",
      searching: "Search: {keyword}"
    },
    loading: {
      text: "Loading..."
    },
    refresh: "Refresh logs",
    openFile: "Open log file",
    live: "Live"
  },
  about: {
    button: {
      doc: "Documentation",
      donate: "Donate",
      github: "Github",
      issues: "Feedback"
    },
    features: {
      autoStart: "Auto Start",
      visualConfig: "Visual Configuration",
      freeAndOpen: "Free and Open Source"
    },
    description:
      "FRP cross-platform desktop client, visual configuration, easy to implement intranet penetration!",
    version: {
      latest: "Latest Version"
    },
    tips: {
      latestVersion: "You are on the latest version"
    },
    update: {
      newVersion: "🎉 New version {version}",
      download: "Download",
      install: "Update now",
      later: "Later",
      autoHint:
        "A new version is available. Download and install it now, and Frpc-Desktop will restart automatically.",
      viewRelease: "View full release notes",
      preparing: "Preparing update…",
      downloading: "Downloading update… {percent}%",
      downloadingUnknown: "Downloading update…",
      installing: "Installing update…",
      restarting: "Update installed. Restarting…",
      failedTitle: "Update failed",
      failed: "Update failed: {message}",
      checkFailed: "Unable to check for updates"
    }
  },
  config: {
    form: {
      customFrpcPath: {
        label: "frpc Path",
        placeholder: "Binary path e.g. ~/.local/bin/frpc, or click Auto Detect",
        tips: "Specify an frpc binary installed on this computer (e.g. <span class='font-black text-[#5A3DAA]'>~/.local/bin/frpc</span>, <span class='font-black text-[#5A3DAA]'>/usr/local/bin/frpc</span>), or click Auto Detect.",
        requireMessage: "Please enter the frpc path or click Auto Detect",
        detectedVersion: "Detected Version",
        autoDetectSuccess: "Auto-detected frpc:",
        autoDetectNotFound:
          "No executable frpc binary was detected. Please ensure it is installed, or switch to a downloaded version.",
        invalidPath:
          "The specified path does not exist or lacks execute permission"
      },
      frpcSource: {
        label: "frpc Source",
        downloaded: "Downloaded Version",
        custom: "Custom Path"
      },
      frpcVerson: {
        label: "Downloaded Version",
        placeholder: "Select a downloaded frpc version",
        empty: "No downloaded versions yet",
        requireMessage: "Please select a downloaded frpc version"
      },
      serverAddr: {
        label: "Server Address",
        requireMessage: "Please enter server address",
        patternMessage: "Please enter the correct server address",
        tips: "{frpParameter}:<span class='font-black text-[#5A3DAA]'>serverAddr</span> Frps service address supports <span class='font-black text-[#5A3DAA]'>domain name</span>、<span class='font-black text-[#5A3DAA]'>IP</span>"
      },
      serverPort: {
        label: "Server Port",
        requireMessage: "Please enter server port"
      },
      user: {
        label: "User",
        requireMessage: "Please enter user",
        placeholder: "Please enter user"
      },
      multiuser: {
        label: "Multi-user",
        requireMessage: "Please select whether to enable multi-user"
      },
      metadatas: {
        label: "Custom Metadata",
        description:
          "Key/value pairs passed to frps through the [metadatas] table.",
        keyPlaceholder: "Key",
        valuePlaceholder: "Value",
        valueLabel: "Value for {key}",
        newKeyLabel: "New metadata key",
        newValueLabel: "New metadata value",
        add: "Add",
        remove: "Remove metadata",
        empty: "No custom metadata",
        keyRequired: "Please enter a metadata key",
        keyDuplicate: "This metadata key already exists"
      },
      authMethod: {
        label: "Auth Method",
        requireMessage: "Please select auth method",
        none: "None",
        token: "Token",
        oidc: "OIDC"
      },
      authToken: {
        label: "Token",
        requireMessage: "Please enter token"
      },
      authOidc: {
        versionTooOld:
          "This instance uses frpc {version}, older than 0.52.0. This app's OIDC config format requires frpc 0.52.0 or newer; upgrade frpc first.",
        versionUnknown:
          "The frpc version cannot be confirmed. This app's OIDC config format requires frpc 0.52.0 or newer.",
        clientID: {
          label: "Client ID",
          placeholder: "OIDC client ID, usually the registered user name"
        },
        clientIDRequireMessage: "Please enter the Client ID",
        clientSecret: {
          label: "Client Secret",
          placeholder: "OIDC client secret"
        },
        clientSecretRequireMessage: "Please enter the Client Secret",
        tokenEndpointURL: {
          label: "Token Endpoint URL",
          placeholder: "https://example.com/oidc/token.php"
        },
        tokenEndpointURLRequireMessage: "Please enter the Token Endpoint URL",
        tokenEndpointURLPatternMessage:
          "Please enter an address starting with http:// or https://",
        audience: {
          label: "Audience",
          placeholder: "Optional, for example afrp.net"
        },
        scope: {
          label: "Scope",
          placeholder: "Optional, for example afrp"
        },
        additionalEndpointParams: {
          label: "Additional Endpoint Parameters",
          description:
            "Written to auth.oidc.additionalEndpointParams and sent with the token request.",
          empty: "No additional endpoint parameters"
        }
      },
      logLevel: {
        label: "Log Level",
        requireMessage: "Please select log level"
      },
      logMaxDays: {
        label: "Log Max Days",
        requireMessage: "Please enter log max days"
      },
      tlsEnable: {
        label: "TLS",
        requireMessage: "Please select TLS"
      },
      transportProxyURL: {
        label: "Proxy URL",
        requireMessage: "Please enter proxy URL",
        patternMessage: "Please enter the correct proxy URL"
      },
      systemLaunchAtStartup: {
        label: "Auto Start",
        requireMessage: "Please select whether to auto start",
        tips: "Auto start the software when the system starts"
      },
      systemSilentStartup: {
        label: "Silent Startup",
        requireMessage: "Please select whether to enable silent startup",
        tips: "Silent startup will not show any UI when the system starts"
      },
      systemAutoConnectOnStartup: {
        label: "Auto Connect",
        requireMessage: "Please select whether to enable auto connect",
        tips: "Auto connect to the server when the system starts"
      },
      transportHeartbeatInterval: {
        label: "Heartbeat Interval",
        requireMessage: "Please enter heartbeat interval",
        tips: "{frpParameter}:<span class='font-black text-[#5A3DAA]'>transport.heartbeatInterval</span> How often to send heartbeat packets to server. Unit: <span class='font-black text-[#5A3DAA]'>seconds</span>"
      },
      transportHeartbeatTimeout: {
        label: "Heartbeat Timeout",
        requireMessage: "Please enter heartbeat timeout",
        tips: "{frpParameter}:<span class='font-black text-[#5A3DAA]'>transport.heartbeatTimeout</span> Heartbeat timeout duration. Unit: <span class='font-black text-[#5A3DAA]'>seconds</span>"
      },
      webServerEnable: {
        label: "Web Interface Switch",
        tips: "Whether to enable the built-in Web management console for frpc"
      },
      webServerPort: {
        label: "Web Port",
        requireMessage: "Please enter web port",
        tips: "{frpParameter}:<span class='font-black text-[#5A3DAA]'>transport.webServerPort</span> Ensure the port is not occupied, otherwise it will cause the startup to fail"
      },
      transportProtocol: {
        label: "Transport Protocol",
        requireMessage: "Please enter transport protocol",
        tips: "{frpParameter}:<span class='font-black text-[#5A3DAA]'>transport.protocol</span> The communication protocol between frps. The default is tcp."
      },
      transportWireProtocol: {
        label: "Wire Protocol",
        requireMessage: "Please select wire protocol",
        versionTooOld:
          'This instance uses frpc {version}, older than 0.69.0. transport.wireProtocol = "v2" requires frpc 0.69.0 or newer; upgrade frpc first.',
        versionUnknown:
          'The frpc version cannot be confirmed. transport.wireProtocol = "v2" requires frpc 0.69.0 or newer.',
        tips: "{frpParameter}:<span class='font-black text-[#5A3DAA]'>transport.wireProtocol</span> Internal message protocol between frpc and frps. Supports v1 and v2; the default is v1. v2 requires frpc and frps 0.69.0 or newer, and a v2 client cannot connect to an older frps."
      },
      transportDialServerTimeout: {
        label: "Dial Server Timeout",
        requireMessage: "Please enter dial server timeout",
        tips: "{frpParameter}:<span class='font-black text-[#5A3DAA]'>transport.dialServerTimeout</span> Maximum waiting time to establish connection with server. Default value is 10 seconds. Unit: <span class='font-black text-[#5A3DAA]'>seconds</span>"
      },
      transportDialServerKeepalive: {
        label: "DS Keepalive",
        requireMessage: "Please enter dial server keepalive",
        tips: '{frpParameter}:<span class="font-black text-[#5A3DAA]">transport.dialServerKeepalive</span> When there is no data transmission between client and server for a certain period of time, the system will periodically send heartbeat packets to keep the connection active. If negative, keepalive probing is disabled. Unit: <span class="font-black text-[#5A3DAA]">seconds</span>'
      },
      transportPoolCount: {
        label: "Pool Count",
        requireMessage: "Please enter pool count"
      },
      transportTcpMux: {
        label: "TCP Mux",
        requireMessage: "Please enter TCP mux",
        tips: "{frpParameter}:<span class='font-black text-[#5A3DAA]'>transport.tcpMux</span> Enable TCP multiplexing to improve performance"
      },
      transportTcpMuxKeepaliveInterval: {
        label: "TMux Keep Interval",
        requireMessage: "Please enter TCP mux keepalive interval",
        tips: "{frpParameter}:<span class='font-black text-[#5A3DAA]'>transport.tcpMuxKeepaliveInterval</span> The keepalive interval for multiplexing, default value is 30 seconds. Unit: <span class='font-black text-[#5A3DAA]'>seconds</span>"
      },
      tlsCertFile: {
        label: "TLS Cert File",
        requireMessage: "Please select TLS cert file",
        placeholder: "Click to select TLS cert file"
      },
      tlsKeyFile: {
        label: "TLS Key File",
        requireMessage: "Please select TLS key file",
        placeholder: "Click to select TLS key file"
      },
      caCertFile: {
        label: "CA Cert File",
        requireMessage: "Please select CA cert file",
        placeholder: "Click to select CA cert file"
      },
      tlsServerName: {
        label: "TLS Server Name",
        requireMessage: "Please enter TLS server name",
        placeholder: "Enter TLS server name"
      },
      systemLanguage: {
        label: "System Language",
        requireMessage: "Please select system language",
        options: {
          zhCN: "Chinese (Simplified)",
          zhTW: "Chinese (Traditional)",
          enUS: "English"
        }
      },
      appLogLevel: {
        label: "App Log Level",
        tips: "Controls the detail of application logs. Instance frpc and cloudflared log levels are set separately in their own configuration."
      }
    },
    tab: {
      instance: "Instance",
      server: "Server",
      transport: "Transport",
      web: "Web Server",
      log: "Log"
    },
    title: {
      versionSelection: "Version Selection",
      webInterface: "Web Server",
      transportConfiguration: "Transport Configuration",
      logConfiguration: "Log Configuration",
      systemConfiguration: "System Configuration",
      serverConfiguration: "Server Configuration"
    },
    button: {
      autoDetect: "Auto Detect",
      browse: "Browse...",
      manualRefresh: "Manual Refresh",
      goToDownload: "Click here to download",
      clear: "Clear",
      openData: "Open data folder",
      resetAll: "Reset all settings",
      exportConfig: "Export config",
      saveWithShortcut: "Save (Ctrl+S / ⌘S)"
    },
    alert: {
      resetConfig: {
        title: "Prompt",
        message: "Are you sure you want to reset the configuration?",
        confirm: "Confirm",
        cancel: "Cancel"
      },
      resetConfigSuccess: {
        title: "Prompt",
        message: "Reset successfully, please restart the software",
        confirm: "Restart Now"
      },
      multiuserAlert: {
        title: "Prompt",
        message:
          "The multi-user plugin requires Frp version >= <span class='font-black text-[#5A3DAA]'>v0.31.0</span>. Please select the correct version.",
        confirm: "Got it"
      },
      exportConfigSuccess: {
        title: "Prompt",
        message: "Configuration path: {path}"
      }
    },
    message: {
      openAppDataSuccess: "Open data directory successfully",
      saveSuccess: "Save successfully"
    },
    popover: {
      frpParameter: "Frp Parameter"
    }
  },
  proxy: {
    inner: "Inner",
    mappingAddress: "Mapping Address",
    visitors: "Visitors",
    visitorsProvider: "Visitors Provider",
    copyAddress: "Copy address",
    visitorsName: "Visitors Name",
    noProxy: "No proxy",
    search: "Search by name / type / IP / port / domain",
    viewMode: {
      card: "Card",
      list: "List"
    },
    modifyTitle: "Modify Proxy",
    createTitle: "Create Proxy",
    form: {
      modifyTitle: "Modify Proxy",
      createTitle: "Create Proxy",

      title: {
        basicConfig: "Basic Configuration",
        domainConfig: "Domain Configuration",
        proxyTransportConfig: "Proxy Transport Configuration",
        customConfig: "Custom Configuration",
        pluginConfig: "Plugin Configuration",
        otherConfig: "Other Proxy Configuration",
        modifyDialog: "Modify Proxy"
      },
      pluginType: {
        none: "No plugin"
      },
      button: {
        generateName: "Generate"
      },
      formItem: {
        proxyType: {
          label: "Proxy Type",
          requireMessage: "Please select proxy type"
        },
        visitorsModel: {
          requireMessage: "Please select a mode"
        },
        name: {
          label: "Proxy Name",
          requireMessage: "Please enter proxy name",
          placeholder: "Please enter proxy name"
        },
        localIP: {
          label: "Local IP",
          requireMessage: "Please enter local IP",
          patternMessage: "Please enter a valid local address"
        },
        localPort: {
          label: "Local Port",
          requireMessage: "Please enter local port",
          patternMessage: "Please enter a valid local port"
        },
        remotePort: {
          label: "Remote Port",
          requireMessage: "Please enter remote port",
          patternMessage: "Please enter a valid remote port"
        },
        subdomain: {
          label: "Subdomain",
          requireMessage: "Please enter subdomain"
        },
        customDomains: {
          label: "Custom Domains",
          requireMessage: "Please add at least one subdomain / custom domain",
          patternMessage: "Please enter a valid domain name"
        },
        basicAuth: {
          label: "HTTP Basic Auth",
          requireMessage: "Please select whether to enable HTTP basic auth"
        },
        httpUser: {
          label: "Auth Username",
          requireMessage: "Please enter auth username"
        },
        httpPassword: {
          label: "Auth Password",
          requireMessage: "Please enter auth password"
        },
        https2httpCaFile: {
          label: "Certificate File",
          requireMessage: "Please select certificate file",
          placeholder: "Click to select certificate file"
        },
        bindPort: {
          label: "Bind Port",
          requireMessage: "Please enter bind port",
          patternMessage: "Please enter a valid bind port",
          description: "Bind the service of the visitor to which port"
        },
        transportUseEncryption: {
          label: "Encryption",
          requireMessage: "Please select whether to enable encryption",
          description: "Enable encryption for this proxy"
        },
        transportUseCompression: {
          label: "Compression",
          requireMessage: "Please select whether to enable compression",
          description: "Enable compression for this proxy"
        },
        transportProxyProtocolVersion: {
          label: "Proxy Protocol Version",
          description:
            "if not empty, frpc will use proxy protocol to transfer connection info to your local service",
          empty: "Empty"
        },
        bindAddr: {
          label: "Bind Address",
          requireMessage: "Please enter bind address",
          patternMessage: "Please enter a valid bind address",
          description:
            "To bind the service of the visitor to which <span class='font-black text-[#5A3DAA]'>IP</span> <br /> Only local access: <span class='font-black text-[#5A3DAA]'>127.0.0.1</span> <br /> Support LAN other devices access: <span class='font-black text-[#5A3DAA]'>0.0.0.0</span>"
        },
        secretKey: {
          label: "Secret Key",
          placeholder: "Secret key",
          requireMessage: "Please enter secret key",
          description:
            "Only users with the same secret key as the visitor and provider can access this service"
        },
        https2httpKeyFile: {
          label: "Key File",
          requireMessage: "Please select key file",
          placeholder: "Click to select key file"
        },
        tls2rawCaFile: {
          label: "Certificate File",
          requireMessage: "Please select certificate file",
          placeholder: "Click to select certificate file"
        },
        tls2rawKeyFile: {
          label: "Key File",
          requireMessage: "Please select key file",
          placeholder: "Click to select key file"
        },
        pluginType: {
          label: "Plugin Type"
        },
        serverName: {
          label: "Provider Proxy Name",
          requireMessage: "Please enter provider proxy name",
          placeholder: "stcp provider proxy name"
        },
        serverUser: {
          label: "Server User",
          requireMessage: "Please enter server user",
          placeholder: "Server user",
          description:
            "Fill this when visiting a provider proxy created by another server user. Leave it empty to use the current server user."
        },
        keepTunnelOpen: {
          label: "Keep Tunnel Open",
          requireMessage: "Please select whether to keep tunnel open",
          description: "Keep the tunnel open even if there is no traffic"
        },
        fallbackTo: {
          label: "Fallback stcp Proxy Name",
          requireMessage: "Please enter fallback stcp proxy name",
          description:
            "When xtcp hole punching fails, it will fall back to using stcp-visitor to establish a connection",
          placeholder: "stcp visitor proxy name"
        },
        fallbackTimeoutMs: {
          label: "Fallback Timeout Ms",
          requireMessage: "Please enter fallback timeout ms",
          description:
            "xtcp hole punching time exceeds this time will fall back to using stcp-visitor to establish a connection. Unit: <span class='font-black text-[#5A3DAA]'>ms</span>"
        },
        locations: {
          label: "URL Path",
          requireMessage: "Please enter URL path",
          description: "URL path, supports regular expressions, e.g.: /api/.*"
        }
      }
    },
    message: {
      copySuccess: "Copy successfully",
      copyFailed: "Copy failed",
      portCountMismatch:
        "Make sure the number of local ports matches the number of remote ports",
      createSuccess: "Create successfully",
      modifySuccess: "Modify successfully"
    }
  },
  common: {
    yes: "Y",
    no: "N",
    modify: "Modify",
    delete: "Delete",
    more: "More",
    disable: "Disable",
    enable: "Enable",
    disabled: "Disabled",
    enabled: "Enabled",
    confirm: "Confirm",
    cancel: "Cancel",
    save: "Save",
    close: "Close",
    mode: "Mode",
    status: "Status",
    frpParameter: "Frp Parameter",
    operation: "Operation",
    select: "Select",
    clear: "Clear",
    deleteSuccess: "Delete successfully",
    modifySuccess: "Modify successfully",
    createSuccess: "Create successfully"
  }
};
