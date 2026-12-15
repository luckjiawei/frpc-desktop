export default {
  app: {
    title: "Frpc Desktop",
    description: "开机自启 / 可视化配置 / 免费开源，提供便捷的使用体验。"
  },
  discovery: {
    lan: {
      refresh: "更新结果",
      searching: "正在发现设备与服务…",
      stale: "显示上次结果，正在重新发现…",
      failed: "发现未能完成，请展开“更多选项”查看来源状态后重试。",
      restored: "已恢复 {hosts} 台主机、{ports} 个端口，其中 {mapped} 个已映射",
      checking: "正在检查变化",
      updatedAt: "上次更新：{time}",
      justNow: "刚刚",
      minutesAgo: "{count} 分钟前",
      searchPlaceholder: "搜索主机、地址、端口或服务",
      onlyUnmapped: "只看未映射",
      onlyIpv4: "只看 IPv4",
      onlyIpv6: "只看 IPv6",
      osUnknown: "系统未知",
      moreProxies: "共 {count} 个代理",
      unnamedHost: "设备未提供名称",
      mappedOf: "已映射 {mapped}/{total}",
      portCount: "{count} 个端口",
      lastSeenAt: "上次发现：{time}",
      mapped: "已映射",
      mappedTo: "代理「{name}」· {tunnel} · 本地 {target}",
      viewProxy: "查看代理",
      recreateHint: "用当前端口重新创建代理",
      mappedNote:
        "“已映射”表示这台主机的这个端口已经有一条代理配置指向它，重复创建会产生冲突。",
      osNote: "系统信息来自设备自身应答，仅供参考。",
      deepScan: "深度扫描全部端口",
      deepScanHint: "只扫这一台，65,535 个端口，可能持续数十秒；随时可以停止。",
      deepScanning: "正在深度扫描 {address}",
      more: "更多选项",
      extraNetworks: "额外网段",
      extraNetworksPlaceholder: "例如 192.168.200.0/24 或 192.168.200.*",
      extraNetworksHint:
        "仅支持私有 IPv4 网段，最多 4 个。修改后会通过当前网卡自动重新探测；扫描时间可能更长。"
    },
    restart: "重新发现",
    stop: "停止",
    search: "搜索设备、地址或服务",
    interface: "网络接口",
    chooseScope: "请选择网络接口",
    virtual: "虚拟网卡",
    sourceFilter: "发现来源",
    serviceTypeFilter: "公告服务类型",
    transportFilter: "服务传输协议",
    preparing: "正在准备发现…",
    searching: "正在发现设备与服务…",
    elapsed: "{seconds}秒",
    deviceCount: "{count} 台设备",
    scope: "当前网络：{name}",
    coverage:
      "仅对选定局域网进行一轮有限发现，通过公告、邻居记录与常用 TCP 端口检查获取线索。休眠设备、被隔离的客户端或未公告的服务可能无法发现，结果仅保存在内存中。",
    probes: "TCP 检查：{completed} / {planned} · 候选地址：{addresses}",
    noScopes: "未找到活动的局域网网卡",
    noResults: "本轮未发现设备或服务",
    noMatches: "没有匹配当前筛选条件的结果",
    emptyHint:
      "请检查网络连接。防火墙、多播过滤和无线客户端隔离可能限制发现范围。",
    clearFilters: "清除筛选",
    failed: "发现未能完成，请检查各来源状态后重试。",
    networkChanged: "网络已变化，正在重新加载可用网卡。",
    partial: "部分检查未完成，可能少发现了几台设备；已列出的结果可正常使用。",
    truncated: "结果数量已达上限，部分设备或服务未列出。",
    viewDetails: "查看来源",
    device: "设备 / 地址",
    service: "服务",
    services: "服务数",
    address: "目标地址",
    port: "端口",
    transport: "传输协议",
    verification: "验证状态",
    action: "操作",
    lastSeen: "最近发现",
    unknown: "未知",
    unnamedService: "未命名服务",
    noServices: "没有匹配的服务，仅有设备记录时无法创建代理。",
    neighborHint: "邻居记录，当前可达性未知",
    announced: "已公告服务",
    createProxy: "创建代理",
    createInstance: "创建实例",
    instance: "frpc 实例",
    proxyType: "代理类型",
    continue: "继续配置代理",
    draftInvalid:
      "发现草稿已失效，请检查实例、地址和兼容的代理类型后重新选择服务。",
    draftConflict: "已有待处理的发现草稿，请先前往代理页面完成或放弃该草稿。",
    discardEditTitle: "放弃未保存的代理修改？",
    discardEditMessage: "打开发现的服务会放弃当前未保存的代理修改，是否继续？",
    draftReady:
      "已载入发现草稿，请检查目标地址及远端配置后主动保存。代理尚未保存或启动。",
    navigationFailed: "无法打开代理配置，草稿仍待处理，请前往代理页面继续。",
    creation: {
      stale: "当前结果已失效或正在刷新，请等待新结果后再创建代理。",
      ipv6: "IPv6 仅用于展示发现结果。地址与网卡作用域在 frpc 全链路验证完成前，暂不支持创建代理。",
      expired: "该公告已过期或被撤销，请重新发现后再创建代理。",
      review:
        "这里只创建临时草稿，请在代理配置中确认远端端口或域名，再自行保存和启动代理。",
      unverified:
        "服务公告和 TCP 检查不保证应用健康或转发可用，UDP 可达性未检查。"
    },
    status: {
      pending: "等待启动",
      running: "发现中",
      completed: "本轮完成",
      stopped: "已停止",
      timedOut: "已达时限",
      failed: "发现失败",
      networkChanged: "网络已变化"
    },
    phase: {
      pending: "准备中",
      collecting: "收集公告与邻居记录",
      probing: "检查 TCP 连接",
      finished: "已保留本轮快照"
    },
    sources: {
      mdns: "mDNS / DNS-SD",
      ssdp: "SSDP",
      active: "主动探测",
      neighbor: "邻居表",
      tcpProbe: "TCP 检查",
      tcp: "TCP 检查",
      other: "其他来源"
    },
    sourceStatus: {
      pending: "等待中",
      running: "收集中",
      completed: "已完成",
      unavailable: "不可用"
    },
    verificationStatus: {
      notChecked: "可达性未检查",
      tcpReachable: "TCP 可连接",
      refused: "TCP 连接被拒绝",
      timeout: "TCP 检查超时",
      unreachable: "网络不可达"
    },
    reasons: {
      busy: "另一个发现任务正在释放资源，请稍后重试。",
      networkChanged:
        "网络连续变化，自动重载已停止。请检查网络连接后重新发现。",
      unavailable: "发现暂不可用，请检查网络及权限后重试。",
      invalidArguments: "发现范围已失效，请重新发现以加载可用网卡。",
      invalidNetworks:
        "额外网段无效：仅支持私有 IPv4，最多 4 个，前缀不小于 /16。",
      notFound: "本轮发现已过期，请重新发现以获取最新结果。",
      activationExpired: "本轮发现未及时启动，请重新发现。",
      forbidden: "当前窗口无法访问此发现任务，请重新发现。",
      recoveryFailed: "无法恢复发现进度，已停止本轮发现，请重试。"
    },
    warnings: {
      deviceLimit: "已达到设备数量上限，部分设备未展示。",
      serviceLimit: "已达到服务数量上限，部分服务未展示。",
      snapshotLimit: "已达到结果体积上限，本轮快照已截断。",
      candidateLimit: "仅检查了有限数量的候选地址。",
      extraAddressLimit: "额外网段地址过多，仅检查了前 256 个地址。",
      probeLimit: "已达到 TCP 检查预算，其余端口未检查。",
      sourceLimit: "部分发现来源已达到记录数量上限。",
      sourceUnavailable: "一个或多个发现来源不可用。",
      addressFamilyUnavailable: "该来源无法在选定网卡上发现所有地址族。",
      activationExpired: "任务在启动前已过期，请重新发现。",
      networkChanged: "发现期间网络发生变化，旧结果已失效。",
      probeUnavailable: "部分 TCP 检查无法在选定网卡上执行。",
      socketUnavailable: "无法打开发现套接字，请检查网络权限与多播支持。",
      sendFailed: "无法在该网卡上发送发现请求。",
      receiveFailed: "无法在该网卡上接收发现响应。",
      commandUnavailable: "当前平台的系统邻居查询不可用。",
      commandFailed: "系统邻居查询失败。",
      outputLimit: "系统邻居查询结果超过大小限制。",
      commandTimedOut: "系统邻居查询超时。",
      interfaceUnavailable: "选定网卡当前不可用。",
      stopped: "发现已停止，未检查的项目保持未知。",
      cancelled: "部分发现来源在完成前被取消。",
      sourceLimited:
        "部分发现来源或检查受限，权限、多播可用性或系统支持可能影响覆盖范围。"
    }
  },
  router: {
    home: {
      title: "仪表盘"
    },
    tunnel: {
      title: "实例"
    },
    proxy: {
      title: "代理"
    },
    discovery: {
      title: "发现"
    },
    download: {
      title: "下载"
    },
    system: {
      title: "设置"
    },
    logger: {
      title: "日志"
    },
    about: {
      title: "关于"
    }
  },
  layout: {
    navigation: "主导航",
    memory: "内存",
    resourceUsageHint:
      "Frpc-Desktop 及其子进程的资源占用。CPU 为占整机总算力的比例，内存为驻留内存之和。",
    collapseMenu: "收起侧栏",
    expandMenu: "展开侧栏",
    about: "关于 Frpc Desktop",
    guide: {
      home: "仪表盘汇总了所有实例的运行状态、代理数量和连接异常。",
      tunnel:
        "在这里管理 frpc 实例：新建、启动或断开连接，进入实例的配置，或查看实例日志。",
      proxy:
        "在这里，您可以方便地配置和管理代理设置。无论是添加、修改还是删除代理，您都可以轻松完成。",
      download: "通过此功能，您可以快速下载最新版本的frp。",
      system: "在这里设置开机自启、静默启动、启动时自动连接和语言等全局选项。",
      logger: "在这里查看应用日志；各实例的 frpc 日志可在实例页面中查看。",
      version:
        "通过此功能，您可以查看当前安装的Frpc-Desktop版本，并检查是否有可用更新。",
      next: "下一个",
      prev: "上一个",
      done: "🎉 立即体验"
    },
    theme: {
      title: "外观",
      light: "浅色",
      dark: "深色",
      auto: "跟随系统"
    },
    lockNow: "立即锁定"
  },
  appLock: {
    title: "Frpc Desktop 已锁定",
    description: "请输入应用锁密码以继续。",
    passwordPlaceholder: "密码",
    unlock: "解锁",
    empty: "请输入密码",
    incorrect: "密码错误"
  },
  home: {
    uptime: {
      days: "{days}天",
      hours: "{hours}小时",
      minutes: "{minutes}分钟",
      seconds: "{seconds}秒"
    },
    dashboard: {
      notConfigured: "尚未配置服务端",
      instances: "运行中实例",
      instancesHint: "共 {total} 个实例",
      errors: "连接异常",
      errorsHint: "请在实例页面查看日志",
      noErrors: "全部正常",
      statusTitle: "实例状态",
      manageInstances: "管理实例",
      noInstances: "暂无实例",
      status: "状态",
      instance: "实例",
      proxies: "代理",
      proxiesValue: "{enabled} / {total} 已启用",
      server: "服务端",
      manage: "管理版本",
      frpcVersion: "frpc 版本",
      cloudflareManaged: "路由在 Cloudflare 中管理",
      tokenMissing: "尚未配置隧道令牌"
    },
    status: {
      running: "已启动",
      disconnected: "已断开",
      connectionError: "连接失败",
      runningTime: "已运行"
    },
    button: {
      start: "启动",
      stop: "断开"
    },
    alert: {
      configRequired: {
        title: "提示",
        message: "请先前往配置页面，修改配置后再启动",
        confirm: "去配置"
      },
      versionNotFound: {
        title: "提示",
        message: "请先前往配置页面，选择版本后再启动",
        confirm: "去配置"
      },
      webServerPortInUse: {
        title: "提示",
        message: "Web界面端口已被占用，请前往配置页面更换 Web界面端口后再启动",
        confirm: "去配置"
      },
      visitorPortInUse: {
        title: "提示",
        message:
          "Visitor 的本地绑定端口已被占用（可能被其他实例使用），请修改代理配置后再启动",
        confirm: "去代理"
      }
    }
  },
  system: {
    title: {
      security: "安全",
      data: "数据"
    },
    security: {
      appLock: {
        label: "应用锁",
        description: "启动应用或手动锁定后，需要输入密码才能继续使用。",
        enabled: "已启用",
        disabled: "未设置",
        set: "设置密码",
        change: "修改密码",
        remove: "移除",
        lockOnStartup: "启动时锁定",
        lockOnStartupHint: "下次启动应用时需要输入密码。",
        autoLock: "自动锁定",
        autoLockHint:
          "无操作达到该时长后自动锁定应用，选择“关闭”则不自动锁定。",
        autoLockOff: "关闭",
        autoLockMinutes: "{count} 分钟",
        setTitle: "设置应用锁密码",
        changeTitle: "修改应用锁密码",
        removeTitle: "移除应用锁",
        currentPassword: "当前密码",
        newPassword: "新密码",
        confirmPassword: "确认新密码",
        passwordHint: "至少 6 个字符。密码无法找回，请妥善保管。",
        currentRequired: "请输入当前密码",
        newRequired: "请输入新密码",
        newLength: "密码长度为 6 到 128 个字符",
        confirmRequired: "请再次输入新密码",
        confirmMismatch: "两次输入的密码不一致",
        incorrect: "密码错误",
        setSuccess: "应用锁密码已设置",
        changeSuccess: "应用锁密码已修改",
        removeSuccess: "应用锁已移除",
        removeHint: "请输入当前密码以移除应用锁。",
        removeRequired: "请输入当前密码"
      }
    },
    diagnostics: {
      label: "诊断与日志",
      title: "导出诊断报告",
      description:
        "把应用信息、实例配置、日志和插件清单打包成脱敏 ZIP，只保存在本机。",
      action: "导出诊断报告",
      drawerTitle: "导出诊断报告",
      scope: {
        label: "实例范围",
        current: "当前实例",
        all: "全部实例",
        allWithCount: "全部实例（{count} 个）",
        currentHint: "将导出「{name}」的配置和日志。",
        allHint: "将导出全部 {count} 个实例的配置和日志。",
        noCurrent: "当前没有选中的实例，将改为导出全部实例。",
        noInstances: "还没有可导出的实例",
        noInstancesHint: "先创建实例并保存配置，再回来导出诊断报告。"
      },
      logRange: {
        label: "日志范围",
        h1: "最近 1 小时",
        h24: "最近 24 小时",
        d7: "最近 7 天",
        hint: "按时间窗截断日志；单个文件最多 10 MB，整包最多 50 MB。"
      },
      privacy: {
        label: "严格隐私模式",
        hint: "默认会对 IP 地址和域名做哈希处理；关闭后才保留服务地址和端口，便于排查连接问题。"
      },
      contents: {
        label: "将包含的内容",
        manifestHint: "报告版本、生成时间和文件清单",
        runtimeHint: "应用版本、系统、架构、frpc 版本与运行状态",
        configHint: "脱敏后的生效配置",
        logsHint: "desktop.log、frpc-stdout.log、frpc-stderr.log",
        pluginsHint: "插件名称、版本和启用状态，不含插件密钥"
      },
      redaction: {
        label: "脱敏说明",
        fields:
          "token、密码、密钥、Webhook 等字段和认证段统一替换为 ***REDACTED***；日志中的 Bearer、JWT、私钥和带密码 URL 会被识别替换，打包前再做一次关键词扫描。",
        local: "本机用户名、家目录和主机名默认脱敏；无法确定的内容直接删除。",
        upload: "报告只保存在本机，不会上传，也不会发起网络请求。"
      },
      progress: {
        label: "正在生成报告",
        prepare: "准备中",
        collecting: "采集应用与实例信息",
        logs: "读取日志",
        redacting: "脱敏处理",
        packaging: "打包 ZIP",
        done: "完成"
      },
      result: {
        title: "导出成功",
        size: "文件大小",
        instances: "实例数",
        logFiles: "日志文件",
        redactedFields: "脱敏字段",
        openFolder: "打开所在目录",
        copyPath: "复制路径",
        again: "再次导出",
        openFailed: "无法打开所在目录，请手动前往该路径",
        copied: "路径已复制"
      },
      error: {
        title: "导出失败",
        hint: "报告没有生成。请按提示检查对应文件后重试，界面不会展示文件内容。",
        retry: "重试"
      },
      start: "开始导出"
    },
    resetAllHint: "删除所有实例、代理和系统设置，已下载的 frpc 版本会保留。",
    alert: {
      resetAll: {
        title: "重置全部配置",
        message:
          "将停止并删除所有实例及其代理，并恢复默认的系统设置，且无法恢复。确定继续？",
        confirm: "重置",
        cancel: "取消"
      }
    }
  },
  tunnel: {
    switcher: "切换实例",
    autoStart: "启动时自动连接",
    autoStartHint: "需同时在设置中开启“启动时自动连接”",
    log: {
      title: "{name} · 日志"
    },
    config: {
      title: "{name} · 配置"
    },
    empty: "暂无实例，请先新建一个实例。",
    noFrpc: "请先新建 frpc 实例，再添加代理。",
    provider: {
      frpc: "frpc",
      cloudflared: "Cloudflare Tunnel",
      frpcDescription: "连接到你自己的 frps 服务端",
      cloudflaredDescription: "通过 Cloudflare 网络暴露服务"
    },
    meta: {
      connector: "连接器",
      routes: "路由",
      tokenConfigured: "已配置令牌",
      tokenMissing: "尚未配置隧道令牌",
      routesInDashboard: "在 Cloudflare 控制台中管理"
    },
    cloudflared: {
      tab: {
        instance: "实例",
        tunnel: "隧道",
        client: "客户端",
        advanced: "高级"
      },
      intro:
        "请先在 Cloudflare 控制台（Zero Trust → 网络 → 隧道）创建隧道，连接器选择 cloudflared，并复制其令牌。公共主机名等路由在控制台中配置。",
      openDashboard: "打开 Cloudflare 控制台",
      source: {
        label: "来源",
        downloaded: "已下载版本",
        custom: "本地文件"
      },
      version: {
        label: "版本",
        placeholder: "请选择已下载的版本",
        empty: "暂无已下载的版本",
        autoHint: "留空时使用 PATH 中的 cloudflared（如通过 Homebrew 安装）"
      },
      customPath: {
        label: "文件路径",
        placeholder: "cloudflared 可执行文件路径",
        requireMessage: "请输入 cloudflared 路径",
        autoDetectSuccess: "已找到 cloudflared：",
        autoDetectNotFound: "未在本机找到 cloudflared",
        detectedVersion: "检测到的版本"
      },
      token: {
        label: "隧道令牌",
        placeholder: "粘贴令牌，或直接粘贴控制台中的完整安装命令",
        requireMessage: "请输入隧道令牌",
        invalidMessage: "这不像是隧道令牌，请从连接器安装命令中复制",
        extracted: "已从粘贴的命令中提取令牌"
      },
      protocol: {
        label: "协议",
        auto: "自动（QUIC，失败时回退到 HTTP/2）",
        tips: "如果网络屏蔽了 7844 端口的 UDP 流量，请选择 HTTP/2"
      },
      edgeIpVersion: {
        label: "边缘 IP 版本",
        auto: "自动"
      },
      logLevel: {
        label: "日志级别"
      }
    },
    create: {
      title: "新建实例",
      name: "实例名称",
      namePlaceholder: "例如：公司 frps",
      provider: "实例类型",
      method: "创建方式",
      manual: "手动填写",
      manualDescription: "创建后打开配置，手动填写服务器信息",
      toml: "导入 TOML",
      tomlDescription: "从 frpc.toml 创建实例、代理和 Visitor",
      link: "导入链接",
      linkDescription: "粘贴 Frpc-Desktop 分享的 frp:// 配置链接",
      linkLabel: "配置链接",
      linkPlaceholder: "frp://...",
      linkInvalid: "链接无效，请粘贴完整的 frp:// 链接",
      tomlHint:
        "点击“选择文件并创建”后选择 frpc.toml；取消文件选择不会创建实例。",
      submitManual: "创建实例",
      submitToml: "选择文件并创建",
      submitLink: "从链接创建",
      failed: "创建实例失败"
    },
    button: {
      create: "新建实例",
      startAll: "全部启动",
      stopAll: "全部停止",
      config: "配置",
      proxies: "代理",
      logs: "日志",
      copyLink: "复制链接",
      rename: "重命名",
      delete: "删除",
      more: "更多操作"
    },
    prompt: {
      renameTitle: "重命名实例",
      nameLabel: "实例名称",
      namePlaceholder: "例如：公司 frps",
      nameInvalid: "请输入 1-64 个字符的名称",
      confirm: "确定",
      cancel: "取消"
    },
    delete: {
      title: "删除实例",
      frpcDescription:
        "删除后，该实例的配置及其下的所有代理配置将一并移除。若实例正在运行，会先停止连接。",
      cloudflaredDescription:
        "删除后，该实例的本地配置将被移除。若实例正在运行，会先停止连接。Cloudflare 控制台中的隧道及路由不受影响。",
      irreversible: "此操作无法撤销，请确认后再删除。",
      confirm: "删除",
      cancel: "取消"
    },
    closeDirty: {
      title: "未保存的修改",
      message: "该实例的设置尚未保存，关闭后修改将丢失。是否继续？",
      confirm: "放弃修改",
      cancel: "继续编辑"
    },
    message: {
      createSuccess: "实例已创建",
      importSuccess:
        "配置已导入为新实例，无需重启软件。请确认 frpc 程序后启动。",
      copyLinkSuccess: "配置链接已复制，请妥善保管",
      copyLinkFailed: "复制配置链接失败",
      renameSuccess: "实例已重命名",
      deleteSuccess: "实例已删除",
      launchAllFailed: "{count} 个实例启动失败：{detail}",
      saveSuccess: "已保存，重新启动实例后生效"
    }
  },
  comingSoon: {
    description: "敬请期待"
  },
  download: {
    mirror: {
      placeholder: "下载代理"
    },
    viewMode: {
      card: "卡片",
      list: "列表"
    },
    provider: {
      label: "工具"
    },
    cloudflaredUnsupported:
      "暂无可用的 cloudflared 版本（网络不可用或当前平台无官方构建），可自行安装后在实例配置中选择文件。",
    message: {
      deleteSuccess: "删除成功",
      copyDownloadLinkSuccess: "复制下载链接成功"
    },
    alert: {
      deleteConfirm: {
        title: "提示",
        message:
          '确认要删除 <span class="font-bold text-primary">{name}</span> 吗？',
        cancel: "取消",
        confirm: "删除"
      }
    },
    version: {
      size: "大小",
      downloadCount: "下载数",
      publishTime: "发布时间",
      downloaded: "已下载",
      notDownloaded: "未下载",
      download: "下载",
      downloadLink: "下载链接",
      noVersions: "暂无可用版本"
    }
  },
  logger: {
    message: {
      openSuccess: "打开日志成功",
      refreshSuccess: "刷新成功",
      copySuccess: "已复制当前显示的日志"
    },
    content: {
      empty: "暂无日志",
      noMatch: "没有匹配的日志"
    },
    search: {
      placeholder: "搜索日志内容..."
    },
    level: {
      all: "全部",
      error: "错误",
      warn: "警告",
      info: "信息",
      debug: "调试"
    },
    filter: {
      label: "按日志级别筛选",
      clear: "清除筛选"
    },
    toolbar: {
      wrap: "切换自动换行",
      copy: "复制当前显示的日志"
    },
    status: {
      showing: "显示 {shown} / {total} 条",
      searching: "搜索：{keyword}"
    },
    loading: {
      text: "加载中..."
    },
    refresh: "刷新日志",
    openFile: "打开日志文件",
    autoRefresh: "自动刷新",
    autoRefreshTime: "{time}秒 后自动刷新"
  },
  about: {
    button: {
      doc: "使用教程",
      donate: "捐赠名单",
      github: "GitHub",
      issues: "反馈问题"
    },
    features: {
      autoStart: "开机自启",
      visualConfig: "可视化配置",
      freeAndOpen: "免费开源"
    },
    description: "FRP跨平台桌面客户端，可视化配置，轻松实现内网穿透！",
    version: {
      latest: "最新版本"
    },
    tips: {
      latestVersion: "当前已是最新版本"
    },
    update: {
      newVersion: "🎉 发现新版本 {version}",
      download: "去下载",
      install: "立即更新",
      later: "稍后",
      autoHint:
        "发现新版本，可立即下载并安装，完成后 Frpc-Desktop 会自动重启。",
      viewRelease: "查看完整更新内容",
      preparing: "正在准备更新…",
      downloading: "正在下载更新… {percent}%",
      downloadingUnknown: "正在下载更新…",
      installing: "正在安装更新…",
      restarting: "更新完成，正在重启…",
      failedTitle: "更新失败",
      failed: "更新失败：{message}",
      checkFailed: "检查更新失败，请稍后重试"
    }
  },
  config: {
    form: {
      customFrpcPath: {
        label: "frpc 路径",
        placeholder:
          "支持输入二进制文件路径，如 ~/.local/bin/frpc，或点击自动检测",
        tips: "使用本机已安装的 frpc 二进制文件，可手动输入路径（如 <span class='font-black text-[#5A3DAA]'>~/.local/bin/frpc</span>、<span class='font-black text-[#5A3DAA]'>/usr/local/bin/frpc</span>）或点击自动检测。",
        requireMessage: "请输入 frpc 路径或点击自动检测",
        detectedVersion: "当前识别版本",
        autoDetectSuccess: "已自动检测到 frpc：",
        autoDetectNotFound:
          "未检测到可用的 frpc 二进制文件，请确认已安装，或改用已下载版本",
        invalidPath: "指定路径不存在或没有执行权限"
      },
      frpcSource: {
        label: "frpc 来源",
        downloaded: "已下载版本",
        custom: "自定义路径"
      },
      frpcVerson: {
        label: "下载版本",
        placeholder: "请选择已下载的 frpc 版本",
        empty: "暂无已下载的版本",
        requireMessage: "请选择已下载的 frpc 版本"
      },
      serverAddr: {
        label: "服务端地址",
        requireMessage: "请输入服务端地址",
        patternMessage: "请输入正确的服务端地址",
        tips: "{frpParameter}:<span class='font-black text-[#5A3DAA]'>serverAddr</span> Frps服务端地址 支持 <span class='font-black text-[#5A3DAA]'>域名</span>、<span class='font-black text-[#5A3DAA]'>IP</span>"
      },
      serverPort: {
        label: "服务器端口",
        requireMessage: "请输入服务器端口"
      },
      user: {
        label: "用户",
        requireMessage: "请输入用户",
        placeholder: "请输入用户"
      },
      multiuser: {
        label: "多用户",
        requireMessage: "请选择是否开启多用户"
      },
      metadatas: {
        label: "自定义元数据",
        description: "通过 [metadatas] 表原样传递给 frps 的键值对。",
        keyPlaceholder: "键",
        valuePlaceholder: "值",
        valueLabel: "{key} 的值",
        newKeyLabel: "新元数据键",
        newValueLabel: "新元数据值",
        add: "添加",
        remove: "删除元数据",
        empty: "暂无自定义元数据",
        keyRequired: "请输入元数据键",
        keyDuplicate: "该元数据键已存在"
      },
      authMethod: {
        label: "验证方式",
        requireMessage: "请选择验证方式",
        none: "无",
        token: "令牌",
        oidc: "OIDC 登录"
      },
      authToken: {
        label: "令牌",
        requireMessage: "请输入令牌"
      },
      authOidc: {
        versionTooOld:
          "当前实例使用的 frpc {version} 低于 0.52.0，本应用的 OIDC 配置格式从 0.52.0 起才可用，请先升级 frpc。",
        versionUnknown:
          "无法确认当前 frpc 版本；本应用的 OIDC 配置格式需要 frpc 0.52.0 及以上。",
        clientID: {
          label: "Client ID",
          placeholder: "OIDC 客户端 ID，通常为注册用户名"
        },
        clientIDRequireMessage: "请输入 Client ID",
        clientSecret: {
          label: "Client Secret",
          placeholder: "OIDC 客户端密钥"
        },
        clientSecretRequireMessage: "请输入 Client Secret",
        tokenEndpointURL: {
          label: "Token Endpoint URL",
          placeholder: "https://example.com/oidc/token.php"
        },
        tokenEndpointURLRequireMessage: "请输入 Token Endpoint URL",
        tokenEndpointURLPatternMessage:
          "请输入以 http:// 或 https:// 开头的地址",
        audience: {
          label: "Audience",
          placeholder: "选填，例如 afrp.net"
        },
        scope: {
          label: "Scope",
          placeholder: "选填，例如 afrp"
        },
        additionalEndpointParams: {
          label: "额外端点参数",
          description:
            "写入 auth.oidc.additionalEndpointParams，随令牌请求一起提交。",
          empty: "暂无额外端点参数"
        }
      },
      logLevel: {
        label: "日志级别",
        requireMessage: "请选择日志级别"
      },
      logMaxDays: {
        label: "日志保留天数",
        requireMessage: "请输入日志保留天数"
      },
      tlsEnable: {
        label: "TLS",
        requireMessage: "请选择TLS"
      },
      transportProxyURL: {
        label: "代理地址",
        requireMessage: "请输入代理地址",
        patternMessage: "请输入正确的代理地址"
      },
      systemLaunchAtStartup: {
        label: "开机自启",
        requireMessage: "请选择是否开机自启",
        tips: " 开启后开机时自动启动 Frpc-Desktop"
      },
      systemSilentStartup: {
        label: "静默启动",
        requireMessage: "请选择是否开启静默启动",
        tips: " 开启后启动时<span class='font-black text-[#5A3DAA]'>不打开界面</span>"
      },
      systemAutoConnectOnStartup: {
        label: "自动连接",
        requireMessage: "请选择是否开启自动连接",
        tips: " 开启后启动时<span class='font-black text-[#5A3DAA]'>自动连接</span>"
      },
      transportHeartbeatInterval: {
        label: "心跳间隔时间",
        requireMessage: "心跳间隔时间不能为空",
        tips: "{frpParameter}:<span class='font-black text-[#5A3DAA]'>transport.heartbeatInterval</span> 多长向服务端发发送一次心跳包 单位：<span class='font-black text-[#5A3DAA]'>秒</span>"
      },
      transportHeartbeatTimeout: {
        label: "心跳超时时间",
        requireMessage: "心跳超时时间不能为空",
        tips: "{frpParameter}:<span class='font-black text-[#5A3DAA]'>transport.heartbeatTimeout</span> 心跳超时时间 单位：<span class='font-black text-[#5A3DAA]'>秒</span>"
      },
      webServerEnable: {
        label: "Web 界面开关",
        tips: "是否开启 frpc 内置的 Web 管理控制台"
      },
      webServerPort: {
        label: "Web端口",
        requireMessage: "web界面端口不能为空",
        tips: "{frpParameter}:<span class='font-black text-[#5A3DAA]'>transport.webServerPort</span> 自行保证端口没有被占用，否则会导致启动失败"
      },
      transportProtocol: {
        label: "传输协议",
        requireMessage: "传输协议不能为空",
        tips: "{frpParameter}:<span class='font-black text-[#5A3DAA]'>transport.protocol</span> 与 frps 之间的通信协议。默认为 tcp。"
      },
      transportWireProtocol: {
        label: "线路协议",
        requireMessage: "线路协议不能为空",
        versionTooOld:
          '当前实例使用的 frpc {version} 低于 0.69.0，不支持 transport.wireProtocol = "v2"，请先升级 frpc。',
        versionUnknown:
          '无法确认当前 frpc 版本；transport.wireProtocol = "v2" 需要 frpc 0.69.0 及以上。',
        tips: "{frpParameter}:<span class='font-black text-[#5A3DAA]'>transport.wireProtocol</span> frpc 与 frps 之间的内部消息协议，支持 v1 和 v2，默认 v1。v2 需要 frpc 和 frps 均为 0.69.0 及以上；v2 客户端无法连接旧版 frps。"
      },
      transportDialServerTimeout: {
        label: "连接超时",
        requireMessage: "连接超时不能为空",
        tips: "{frpParameter}:<span class='font-black text-[#5A3DAA]'>transport.dialServerTimeout</span> 与服务器建立连接的最长等待时间。默认值为10秒。单位：<span class='font-black text-[#5A3DAA]'>秒</span>"
      },
      transportDialServerKeepalive: {
        label: "保活探测间隔",
        requireMessage: "保活探测间隔不能为空",
        tips: '{frpParameter}:<span class="font-black text-[#5A3DAA]">transport.dialServerKeepalive</span> 客户端与服务端之间的连接在一定时间内没有任何数据传输，系统会定期发送一些心跳数据包来保持连接的活跃状态。如果为负，则禁用保活探测。单位：<span class="font-black text-[#5A3DAA]">秒</span>'
      },
      transportPoolCount: {
        label: "连接池数量",
        requireMessage: "连接池数量不能为空"
      },
      transportTcpMux: {
        label: "TCP复用",
        requireMessage: "TCP复用不能为空",
        tips: "{frpParameter}:<span class='font-black text-[#5A3DAA]'>transport.tcpMux</span> TCP 多路复用，默认启用。"
      },
      transportTcpMuxKeepaliveInterval: {
        label: "多复心跳间隔",
        requireMessage: "多复心跳间隔不能为空",
        tips: "{frpParameter}:<span class='font-black text-[#5A3DAA]'>transport.tcpMuxKeepaliveInterval</span> 多路复用的保活间隔，默认值为 30 秒。单位：<span class='font-black text-[#5A3DAA]'>秒</span>"
      },
      tlsCertFile: {
        label: "TLS证书文件",
        requireMessage: "请选择TLS证书文件",
        placeholder: "点击选择 TLS 证书文件"
      },
      tlsKeyFile: {
        label: "TLS密钥文件",
        requireMessage: "请选择TLS密钥文件",
        placeholder: "点击选择 TLS 密钥文件"
      },
      caCertFile: {
        label: "CA证书文件",
        requireMessage: "请选择CA证书文件",
        placeholder: "点击选择 CA 证书文件"
      },
      tlsServerName: {
        label: "TLS Server 名称",
        requireMessage: "请输入TLS Server 名称",
        placeholder: "请输入TLS Server 名称"
      },
      systemLanguage: {
        label: "系统语言",
        requireMessage: "请选择系统语言",
        options: {
          zhCN: "简体中文",
          zhTW: "繁体中文",
          enUS: "英文"
        }
      },
      appLogLevel: {
        label: "应用日志级别",
        tips: "控制应用自身日志的详细程度；实例的 frpc / cloudflared 日志级别在各自配置中单独设置。"
      }
    },
    tab: {
      instance: "实例",
      server: "服务器",
      transport: "传输",
      web: "Web 界面",
      log: "日志"
    },
    title: {
      versionSelection: "版本选择",
      webInterface: "Web 界面",
      transportConfiguration: "传输配置",
      logConfiguration: "日志配置",
      systemConfiguration: "系统配置",
      serverConfiguration: "服务器配置"
    },
    button: {
      autoDetect: "自动检测",
      browse: "浏览...",
      manualRefresh: "手动刷新",
      goToDownload: "点击这里去下载",
      clear: "清除",
      openData: "打开数据目录",
      resetAll: "重置全部配置",
      exportConfig: "导出配置",
      saveWithShortcut: "保存 (Ctrl+S / ⌘S)"
    },
    alert: {
      resetConfig: {
        title: "提示",
        message: "确定要重置配置吗？",
        confirm: "确定",
        cancel: "取消"
      },
      resetConfigSuccess: {
        title: "提示",
        message: "重置成功 请重启软件",
        confirm: "立即重启"
      },
      multiuserAlert: {
        title: "提示",
        message:
          "多用户插件需要 Frp版本 >= <span class='font-black text-[#5A3DAA]'>v0.31.0</span> 请自行选择正确版本",
        confirm: "知道了"
      },
      exportConfigSuccess: {
        title: "🎉 导出成功",
        message: "配置路径：{path}"
      }
    },
    message: {
      openAppDataSuccess: "打开数据目录成功",
      saveSuccess: "保存成功"
    },
    popover: {
      frpParameter: "Frp参数"
    }
  },
  common: {
    yes: "是",
    no: "否",
    modify: "修改",
    delete: "删除",
    more: "更多",
    disable: "禁用",
    enable: "启用",
    disabled: "已禁用",
    enabled: "已启用",
    confirm: "确定",
    cancel: "取消",
    close: "关闭",
    save: "保存",
    mode: "模式",
    status: "状态",
    selectMode: "请选择{mode}模式",
    operation: "操作",
    select: "选择",
    clear: "清除",
    frpParameter: "frp参数",
    deleteSuccess: "删除成功",
    modifySuccess: "修改成功",
    createSuccess: "创建成功"
  },
  proxy: {
    inner: "内网",
    mappingAddress: "映射地址",
    visitors: "访问者",
    visitorsProvider: "提供者",
    copyAddress: "复制地址",
    visitorsName: "访问者名称",
    noProxy: "暂无代理",
    search: "搜索名称/类型/IP/端口/域名",
    viewMode: {
      card: "卡片",
      list: "列表"
    },
    modifyTitle: "编辑代理",
    createTitle: "添加代理",
    message: {
      copySuccess: "复制成功",
      copyFailed: "复制失败",
      portCountMismatch: "请确保内网端口和外网端口数量一致"
    },

    form: {
      title: {
        basicConfig: "基础配置",
        domainConfig: "域名配置",
        proxyTransportConfig: "代理传输配置",
        customConfig: "自定义配置",
        pluginConfig: "插件配置",
        otherConfig: "其他代理配置"
      },
      pluginType: {
        none: "无插件"
      },
      button: {
        generateName: "生成"
      },
      formItem: {
        proxyType: {
          label: "代理类型",
          requireMessage: "请选择代理类型"
        },
        visitorsModel: {
          requireMessage: "请选择模式"
        },
        name: {
          label: "代理名称",
          requireMessage: "请输入代理名称",
          placeholder: "请输入代理名称"
        },
        localIP: {
          label: "内网地址",
          requireMessage: "请输入内网地址",
          patternMessage: "请输入正确的内网地址"
        },
        localPort: {
          label: "内网端口",
          requireMessage: "请输入内网端口",
          patternMessage: "请输入正确的内网端口"
        },
        remotePort: {
          label: "外网端口",
          requireMessage: "请输入外网端口",
          patternMessage: "请输入正确的外网端口"
        },
        subdomain: {
          label: "子域名",
          requireMessage: "请输入子域名"
        },
        customDomains: {
          label: "自定义域名",
          requireMessage: "请至少添加一个 子域名 / 自定义域名",
          patternMessage: "请输入正确的域名"
        },
        basicAuth: {
          label: "HTTP基本认证",
          requireMessage: "请选择是否开启HTTP基本认证"
        },
        httpUser: {
          label: "认证用户名",
          requireMessage: "请输入认证用户名"
        },
        httpPassword: {
          label: "认证密码",
          requireMessage: "请输入认证密码"
        },
        https2httpCaFile: {
          label: "证书文件",
          requireMessage: "请选择证书文件",
          placeholder: "点击选择证书文件"
        },
        bindPort: {
          label: "绑定端口",
          requireMessage: "请输入绑定端口",
          patternMessage: "请输入正确的绑定端口",
          description:
            "要将被访问者的服务绑定到本地哪个<span class='font-black text-[#5A3DAA]'>端口</span><br />请自行确保端口未被占用"
        },
        transportUseEncryption: {
          label: "加密传输",
          requireMessage: "请选择是否开启加密传输",
          description: "开启后，此代理的流量将被加密"
        },
        transportUseCompression: {
          label: "压缩传输",
          requireMessage: "请选择是否开启压缩传输",
          description: "开启后，此代理的流量将被压缩"
        },
        transportProxyProtocolVersion: {
          label: "代理协议版本",
          description: "如果非空，frpc将使用代理协议传输连接信息到本地服务",
          empty: "空"
        },
        bindAddr: {
          label: "绑定地址",
          requireMessage: "请输入绑定地址",
          patternMessage: "请输入正确的绑定地址",
          description:
            "要将被访问者的服务绑定到本地哪个<span class='font-black text-[#5A3DAA]'>IP</span> <br /> 仅本机访问：<span class='font-black text-[#5A3DAA]'>127.0.0.1</span> <br /> 支持局域网其他设备访问：<span class='font-black text-[#5A3DAA]'>0.0.0.0</span>"
        },
        secretKey: {
          label: "共享密钥",
          placeholder: "共享密钥",
          requireMessage: "请输入共享密钥",
          description: "只有访问者与被访问者共享密钥一致的用户才能访问该服务"
        },
        https2httpKeyFile: {
          label: "密钥文件",
          requireMessage: "请选择密钥文件",
          placeholder: "点击选择密钥文件"
        },
        tls2rawCaFile: {
          label: "证书文件",
          requireMessage: "请选择证书文件",
          placeholder: "点击选择证书文件"
        },
        tls2rawKeyFile: {
          label: "密钥文件",
          requireMessage: "请选择密钥文件",
          placeholder: "点击选择密钥文件"
        },
        pluginType: {
          label: "插件类型"
        },
        serverName: {
          label: "提供者代理名称",
          requireMessage: "请输入提供者代理名称",
          placeholder: "提供者代理名称"
        },
        serverUser: {
          label: "服务端用户",
          requireMessage: "请输入服务端用户",
          placeholder: "服务端用户",
          description:
            "访问其他用户创建的提供者代理时填写；留空则默认访问当前服务端用户的代理。"
        },
        keepTunnelOpen: {
          label: "保持隧道开启",
          requireMessage: "请选择是否保持隧道开启",
          description: "开启后，即使没有流量通过会保持隧道(即连接)打开。"
        },
        fallbackTo: {
          label: "回退stcp代理名称",
          requireMessage: "请输入回退stcp代理名称",
          description: "当 xtcp 打洞失败时，会回退到使用 stcp-visitor 建立连接",
          placeholder: "stcp 访问者代理名称"
        },
        fallbackTimeoutMs: {
          label: "回退超时毫秒",
          requireMessage: "请输入回退超时毫秒",
          description:
            "xtcp 打洞时间超过该时间会回退到使用 stcp-visitor 建立连接 单位：<span class='font-black text-[#5A3DAA]'>毫秒</span>"
        },
        locations: {
          label: "URL 路径",
          requireMessage: "请输入 URL 路径",
          description: "URL 路径,支持正则表达式,如: /api/.*"
        }
      }
    }
  }
};
