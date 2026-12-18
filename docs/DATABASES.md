# SQLite 数据库设计

## 1. 文档目的

本文档描述 Frpc-Desktop 从 NeDB 迁移到 SQLite 后的数据库设计。设计以当前代码中的 `OpenSourceFrpcDesktopServer`、`FrpcProxy` 和 `FrpcVersion` 三类持久化对象为基准，目标是在不改变现有业务行为和 IPC 数据结构的前提下：

- 将 3 个独立 NeDB 文件合并为 1 个 SQLite 数据库；
- 将桌面应用设置从 server 配置中拆分到独立的应用配置表；
- 保留现有 `_id`、字段含义和默认值，兼容已有用户数据；
- 为布尔值、状态、唯一标识等字段增加明确约束；
- 支持事务、数据库版本管理以及失败后安全回滚；
- 为未来多服务端配置预留扩展空间，但本次迁移仍保持单服务端行为（迁移 004 已启用多隧道实例，见第 11 节）。

当前实现位于 Tauri Rust 后端：`src-tauri/src/db/`（rusqlite，bundled SQLite）与 `src-tauri/migrations/`。Electron 1.2.7 已使用同一份 SQLite 结构（迁移 001），2.0.0 起由 Tauri 继续读写，兼容规则见第 10 节。

## 2. 旧版 NeDB 持久化结构（Electron <= 1.2.6）

旧版数据库目录为 Electron `app.getPath("userData")/db`，包含以下文件：

| NeDB 文件 | 持久化对象 | 主键与访问特征 |
| --- | --- | --- |
| `server-v2.db` | `OpenSourceFrpcDesktopServer` | 固定 `_id = "1"`，实际为单例配置 |
| `proxy-v2.db` | `FrpcProxy` | UUID 主键，支持新增、全量查询、整体更新、状态更新和删除 |
| `version-v2.db` | `FrpcVersion` | UUID 主键，通过 `githubReleaseId` 查询和判断是否存在 |

NeDB 中的嵌套对象和数组直接以 JSON 保存。当前没有数据库级外键、唯一索引、字段非空约束或显式 schema 版本。

### 2.1 当前实体关系

```text
server（固定 id = "1"）
  ├── frpcVersion ──逻辑引用──> version.githubReleaseId
  └── 隐式拥有 ───────────────> proxy（全部代理）
```

`frpcVersion` 仅是逻辑引用。当前业务允许删除某个已下载版本，因此目标数据库不为该字段添加外键，避免改变既有删除行为。

## 3. SQLite 总体约定

### 3.1 数据库文件

- 文件名：`frpc-desktop.sqlite3`
- 路径：`<系统配置目录>/Frpc-Desktop/db/frpc-desktop.sqlite3`，与 Electron `app.getPath("userData")` 保持一致：
  - macOS：`~/Library/Application Support/Frpc-Desktop`
  - Windows：`%APPDATA%\Frpc-Desktop`
  - Linux：`$XDG_CONFIG_HOME/Frpc-Desktop`（默认 `~/.config/Frpc-Desktop`）
- 一个应用实例只使用一个数据库连接管理组件；Repository 不应各自创建独立数据库文件。
- 不手工修改数据库文件、`-wal` 文件或 `-shm` 文件。

### 3.2 连接参数

每个连接建立后执行：

```sql
PRAGMA foreign_keys = ON;
PRAGMA journal_mode = WAL;
PRAGMA synchronous = NORMAL;
PRAGMA busy_timeout = 5000;
```

说明：

- `foreign_keys` 必须按连接开启；
- WAL 提升异常退出后的恢复能力，并减少读写互相阻塞；
- Tauri Rust 后端是唯一数据库写入方，不允许前端直接访问数据库；
- 数据库关闭或备份时，需要同时正确处理 WAL checkpoint。

### 3.3 命名和类型

- 表名和列名使用 `snake_case`；
- TypeScript `_id` 映射到数据库 `id TEXT PRIMARY KEY`，Repository 返回对象时再映射回 `_id`；
- JavaScript `boolean` 映射为 `INTEGER NOT NULL CHECK (value IN (0, 1))`；
- 端口映射字段使用 `INTEGER`，但代理的 `local_port`、`remote_port` 保持 `TEXT`，因为现有功能支持单端口、逗号列表和端口范围；
- TypeScript 中本身包含多个子属性的配置对象、数组和动态对象使用 JSON 文本，并通过 `CHECK (json_valid(...))` 与 `json_type(...)` 校验；
- 当前对象没有创建时间和更新时间字段，本次不凭空补写时间，避免生成无法还原的迁移数据。

## 4. 表结构

所有业务表和数据库管理表统一使用 `t_frpcd_` 前缀，避免与同一数据库中未来可能增加的其他模块表冲突。

### 4.1 数据关系图

```mermaid
flowchart LR
  migrations["t_frpcd_schema_migrations<br/>数据库迁移记录"]
  appConfig["t_frpcd_app_config<br/>桌面应用配置"]
  tunnels["t_frpcd_tunnels<br/>隧道实例"]
  servers["t_frpcd_servers<br/>frpc 服务端配置"]
  proxies["t_frpcd_proxies<br/>代理与 Visitor 配置"]
  versions["t_frpcd_versions<br/>本地 frpc 版本"]

  servers -->|"FK: id → id<br/>ON DELETE CASCADE"| tunnels
  proxies -->|"FK: server_id → id<br/>ON DELETE CASCADE"| servers
  servers -.->|"逻辑引用: frpc_version → github_release_id<br/>不建立外键"| versions
```

- 实线表示数据库外键，删除 tunnel 时级联删除其 server，删除 server 时级联删除其 proxy；
- 虚线表示业务层逻辑引用，不由 SQLite 强制约束；
- `t_frpcd_app_config` 的作用域是多态设计，当前没有 user、project 实体表，因此 `scope_id` 不建立外键；
- `t_frpcd_schema_migrations` 是独立的数据库管理表，不与业务表关联。

### 4.2 `t_frpcd_schema_migrations`

记录已执行的数据库迁移。应用启动时必须先执行未应用的迁移，再初始化 Repository 和业务服务。

| 字段 | 类型 | 约束 | 说明 |
| --- | --- | --- | --- |
| `version` | INTEGER | PRIMARY KEY | 单调递增的迁移版本 |
| `name` | TEXT | NOT NULL | 迁移名称 |
| `applied_at` | TEXT | NOT NULL | UTC ISO 8601 时间 |

### 4.3 `t_frpcd_app_config`

使用 Key-Value 模型保存 Frpc-Desktop 自身的桌面设置，与 frpc 服务端连接配置分离。一个配置项占一行，新增配置项时不需要修改表结构。

| 字段 | 类型 | 可空 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `id` | TEXT | 否 | — | 主键，UUID，由应用层生成 |
| `scope_type` | TEXT | 否 | `'global'` | 配置作用域：global-全局 |
| `scope_id` | TEXT | 是 | NULL | 作用域对象 ID；全局配置为空，用户或项目配置填写对应对象 ID |
| `namespace` | TEXT | 否 | — | 配置命名空间，用于区分功能模块 |
| `config_key` | TEXT | 否 | — | 配置键；与作用域、命名空间组成有效配置唯一约束 |
| `value_type` | TEXT | 否 | `'string'` | 值类型：string、integer、boolean、json |
| `config_value` | TEXT | 否 | — | 配置值；统一以文本存储，由应用层按 `value_type` 解析 |
| `is_secret` | INTEGER | 否 | 0 | 是否为敏感配置：1-是、0-否 |
| `encryption_type` | TEXT | 是 | NULL | 加密方式；非敏感配置必须为空，敏感配置可使用 aes-256-gcm |
| `version` | INTEGER | 否 | 1 | 配置版本号，用于乐观锁和配置变更控制 |
| `created_at` | TEXT | 否 | 当前 UTC 时间 | 创建时间，UTC ISO 8601 格式 |
| `updated_at` | TEXT | 否 | 当前 UTC 时间 | 最后更新时间，UTC ISO 8601 格式 |
| `deleted_at` | TEXT | 是 | NULL | 软删除时间，UTC ISO 8601 格式 |

作用域约束：

- `scope_type` 只允许 `global`、`user`、`project`；
- `global` 配置的 `scope_id` 必须为 NULL；
- `user`、`project` 配置的 `scope_id` 必须非空；
- 未软删除的配置在 `scope_type + COALESCE(scope_id, '') + namespace + config_key` 维度唯一；
- 查询配置时默认附加 `deleted_at IS NULL`，更新时使用 `version` 进行乐观锁校验。

当前桌面设置初始化为以下全局配置：

| namespace | config_key | value_type | config_value | 对应属性 |
| --- | --- | --- | --- | --- |
| `desktop` | `launch_at_startup` | `boolean` | `false` | `system.launchAtStartup` |
| `desktop` | `silent_startup` | `boolean` | `false` | `system.silentStartup` |
| `desktop` | `auto_connect_on_startup` | `boolean` | `false` | `system.autoConnectOnStartup` |
| `desktop` | `language` | `string` | `en-US` | `system.language` |
| `desktop` | `app_log_level` | `string` | `info` | `system.appLogLevel` |
| `desktop` | `lock_on_startup` | `boolean` | `true` | `system.lockOnStartup` |
| `desktop` | `auto_lock_minutes` | `integer` | `0` | `system.autoLockMinutes`（无操作自动锁定的分钟数，0 表示关闭） |
| `desktop` | `app_lock_hash` | `string` | Argon2id PHC 字符串 | 应用锁密码哈希（不返回 renderer） |
| `desktop` | `app_locked` | `boolean` | `false` | 上次退出时的锁定状态；启动时与 `lock_on_startup` 任一为真即锁定 |

`app_lock_hash` 只保存 Argon2id 生成的 PHC 字符串（已包含随机盐和参数），不保存明文密码；`system/getAppLockStatus` 只返回是否已设置，`system/verifyAppLockPassword` 在后端完成校验。密码无法通过界面找回；由于“重置全部配置”会删除 `desktop` 命名空间，执行后应用锁也会被移除。

`app_locked` 由 `system/setAppLockState` 和托盘“锁定”写入，解锁后立即置为 `false`。启动时只要 `lock_on_startup` 或 `app_locked` 为真且已设置密码，就进入锁定状态，避免通过强杀进程绕过锁屏。锁定期间托盘“退出”置灰，`RunEvent::ExitRequested`（如 macOS 的 ⌘Q）也会被拦截并唤回锁屏窗口。

`app_log_level` 可选值为 `error`、`warn`、`info`、`debug`，只控制应用自身写入 `log/main.log` 的日志级别；各实例的 frpc / cloudflared 日志级别仍保存在实例配置中，二者互不影响。开发构建未保存该配置时默认使用 `debug`，发布构建默认使用 `info`。

这些默认记录的 `id` 由应用层生成 UUID。当前 `OpenSourceFrpcDesktopServer.system` 仍保留为 service 和 IPC 层的兼容结构。读取 server 配置时，由 service 查询 `desktop` 命名空间并组装成现有 `system` 对象；保存配置时，在同一事务内分别更新 server 和对应配置项。renderer 不需要感知这一拆分。

`config_value` 的解析规则：

- `string`：直接返回文本；
- `integer`：应用层按十进制整数严格校验后转换，非法值不得写入；
- `boolean`：只允许小写文本 `true` 或 `false`；
- `json`：写入前执行序列化校验，读取后执行 JSON 解析；
- `is_secret = 1`：`config_value` 保存密文，应用层根据 `encryption_type` 解密后再按 `value_type` 解析。

### 4.4 `t_frpcd_servers`

保存 frpc 公共配置和服务端连接配置，是 `provider = 'frpc'` 的隧道实例的明细表（迁移 004 起）。桌面应用设置统一存放在 `t_frpcd_app_config`。`id` 与 `t_frpcd_tunnels.id` 一一对应；迁移 004 之前只允许一条 `id = "1"` 的记录。

| 字段 | 类型 | 约束/默认值 | 对应属性 |
| --- | --- | --- | --- |
| `id` | TEXT | PRIMARY KEY；外键引用 `t_frpcd_tunnels.id`（默认实例为 `"1"`） | `_id` |
| `frpc_version` | INTEGER | NULL | `frpcVersion` |
| `multiuser` | INTEGER | NOT NULL DEFAULT 0；布尔检查 | `multiuser` |
| `user` | TEXT | NOT NULL DEFAULT `''` | `user` |
| `server_addr` | TEXT | NOT NULL DEFAULT `''` | `serverAddr` |
| `server_port` | INTEGER | NOT NULL DEFAULT 7000；1–65535 | `serverPort` |
| `login_fail_exit` | INTEGER | NOT NULL DEFAULT 0；布尔检查 | `loginFailExit` |
| `udp_packet_size` | INTEGER | NOT NULL DEFAULT 1500；大于 0 | `udpPacketSize` |
| `auth_json` | TEXT | NOT NULL；合法 JSON 对象 | `auth` 完整对象 |
| `log_json` | TEXT | NOT NULL；合法 JSON 对象 | `log` 完整对象 |
| `web_server_json` | TEXT | NOT NULL；合法 JSON 对象 | `webServer` 完整对象 |
| `transport_json` | TEXT | NOT NULL；合法 JSON 对象 | `transport` 完整对象，包含 `tls` 子对象和 frpc 默认值（`tcpMux = true`、`tcpMuxKeepaliveInterval = 30`、`protocol = 'tcp'`，见第 13 节） |
| `custom_frpc_path` | TEXT | NOT NULL DEFAULT `''` | `customFrpcPath`，自定义/自动检测的二进制路径 |

`auth_json`、`web_server_json` 和 `transport_json` 中可能包含 token、密码、证书路径或代理地址，不得将完整 JSON 输出到普通日志或错误上报中。

### 4.5 `t_frpcd_proxies`

保存代理和 visitor 配置。为兼容当前模型，普通代理与 visitor 仍共用一张表，通过 `visitors_model` 区分。

| 字段 | 类型 | 约束/默认值 | 对应属性 |
| --- | --- | --- | --- |
| `id` | TEXT | PRIMARY KEY | `_id` |
| `server_id` | TEXT | NOT NULL DEFAULT `'1'`；外键 | 当前隐式所属 server |
| `name` | TEXT | NOT NULL DEFAULT `''` | `name` |
| `type` | TEXT | NOT NULL；限定 http/https/tcp/udp/stcp/xtcp/sudp | `type` |
| `local_ip` | TEXT | NOT NULL DEFAULT `''` | `localIP` |
| `local_port` | TEXT | NOT NULL DEFAULT `'8080'` | `localPort` |
| `remote_port` | TEXT | NOT NULL DEFAULT `'8080'` | `remotePort` |
| `custom_domains_json` | TEXT | NOT NULL DEFAULT `'[""]'`；合法 JSON 数组 | `customDomains` |
| `locations_json` | TEXT | NOT NULL DEFAULT `'[""]'`；合法 JSON 数组 | `locations` |
| `host_header_rewrite` | TEXT | NOT NULL DEFAULT `''` | `hostHeaderRewrite` |
| `visitors_model` | TEXT | NOT NULL DEFAULT `'visitors'` | `visitorsModel` |
| `server_user` | TEXT | NOT NULL DEFAULT `''` | `serverUser` |
| `server_name` | TEXT | NOT NULL DEFAULT `''` | `serverName` |
| `secret_key` | TEXT | NOT NULL DEFAULT `''` | `secretKey` |
| `bind_addr` | TEXT | NOT NULL DEFAULT `''` | `bindAddr` |
| `bind_port` | INTEGER | NULL；为空或 1–65535 | `bindPort` |
| `subdomain` | TEXT | NOT NULL DEFAULT `''` | `subdomain` |
| `basic_auth` | INTEGER | NOT NULL DEFAULT 0；布尔检查 | `basicAuth` |
| `http_user` | TEXT | NOT NULL DEFAULT `''` | `httpUser` |
| `http_password` | TEXT | NOT NULL DEFAULT `''` | `httpPassword` |
| `fallback_to` | TEXT | NOT NULL DEFAULT `''` | `fallbackTo` |
| `fallback_timeout_ms` | INTEGER | NOT NULL DEFAULT 500；大于等于 0 | `fallbackTimeoutMs` |
| `https2http` | INTEGER | NOT NULL DEFAULT 0；布尔检查 | `https2http` |
| `https2http_ca_file` | TEXT | NOT NULL DEFAULT `''` | `https2httpCaFile` |
| `https2http_key_file` | TEXT | NOT NULL DEFAULT `''` | `https2httpKeyFile` |
| `keep_tunnel_open` | INTEGER | NOT NULL DEFAULT 0；布尔检查 | `keepTunnelOpen` |
| `status` | INTEGER | NOT NULL DEFAULT 1；限定 0/1 | `status` |
| `transport_json` | TEXT | NOT NULL；合法 JSON 对象 | `transport` 完整对象 |

该表的外键和索引统一见“4.7 外键与索引设计”。暂不对代理名称增加唯一约束，因为现有 NeDB 数据可能存在重名，迁移不能因此失败。

### 4.6 `t_frpcd_versions`

只保存已经下载并解压到本地的 frpc / cloudflared 版本。远程版本列表来自 GitHub 或内置 JSON（cloudflared 无内置列表），不应全部写入数据库。

| 字段 | 类型 | 约束/默认值 | 对应属性 |
| --- | --- | --- | --- |
| `id` | TEXT | PRIMARY KEY | `_id` |
| `github_release_id` | INTEGER | NOT NULL UNIQUE | `githubReleaseId` |
| `github_asset_id` | INTEGER | NOT NULL | `githubAssetId` |
| `github_created_at` | TEXT | NOT NULL | `githubCreatedAt` |
| `name` | TEXT | NOT NULL | `name` |
| `asset_name` | TEXT | NOT NULL | `assetName` |
| `version_download_count` | INTEGER | NOT NULL DEFAULT 0；大于等于 0 | `versionDownloadCount` |
| `asset_download_count` | INTEGER | NOT NULL DEFAULT 0；大于等于 0 | `assetDownloadCount` |
| `browser_download_url` | TEXT | NOT NULL | `browserDownloadUrl` |
| `downloaded` | INTEGER | NOT NULL DEFAULT 1；布尔检查 | `downloaded` |
| `local_path` | TEXT | NULL | `localPath` |
| `size` | TEXT | NOT NULL DEFAULT `''` | `size` |
| `provider` | TEXT | NOT NULL DEFAULT `'frpc'`；CHECK `frpc`/`cloudflared`（迁移 005） | `provider` |

`size` 保持 `TEXT` 是为了兼容当前 `FileUtils.formatBytes` 生成的展示字符串。若未来需要按字节排序，应新增 `size_bytes INTEGER`，而不是改变现有字段语义。

### 4.7 外键与索引设计

#### 4.7.1 外键

| 外键名称 | 子表与字段 | 父表与字段 | 更新策略 | 删除策略 | 说明 |
| --- | --- | --- | --- | --- | --- |
| `fk_t_frpcd_servers_tunnel` | `t_frpcd_servers.id` | `t_frpcd_tunnels.id` | CASCADE | CASCADE | frpc 配置属于一个隧道实例；删除实例时同步删除其配置（并经 proxy 外键继续级联） |
| `fk_t_frpcd_proxies_server` | `t_frpcd_proxies.server_id` | `t_frpcd_servers.id` | CASCADE | CASCADE | proxy 必须属于一个 server；server ID 更新或 server 删除时同步处理所属 proxy |

以下字段仅为逻辑引用，不建立数据库外键：

| 表与字段 | 逻辑目标 | 不建立外键的原因 |
| --- | --- | --- |
| `t_frpcd_servers.frpc_version` | `t_frpcd_versions.github_release_id` | 当前业务允许删除已经下载的版本；建立外键会改变现有删除行为 |
| `t_frpcd_app_config.scope_id` | user 或 project 实体 ID | 当前尚无对应实体表，且该字段是由 `scope_type` 决定目标的多态引用 |

所有 SQLite 连接必须开启 `PRAGMA foreign_keys = ON`，否则外键声明不会生效。

#### 4.7.2 索引

| 索引/约束名称 | 表 | 类型 | 字段或表达式 | 用途 |
| --- | --- | --- | --- | --- |
| `pk_t_frpcd_schema_migrations` | `t_frpcd_schema_migrations` | PRIMARY KEY | `version` | 保证迁移版本唯一，并按版本定位迁移记录 |
| `pk_t_frpcd_app_config` | `t_frpcd_app_config` | PRIMARY KEY | `id` | 按 UUID 定位配置记录 |
| `uq_t_frpcd_app_config_active` | `t_frpcd_app_config` | UNIQUE PARTIAL | `scope_type, COALESCE(scope_id, ''), namespace, config_key`；条件：`deleted_at IS NULL` | 保证同一作用域和命名空间中只存在一条有效同名配置，同时允许软删除后重新创建 |
| `idx_t_frpcd_app_config_lookup` | `t_frpcd_app_config` | INDEX | `scope_type, scope_id, namespace, deleted_at` | 加速按作用域和命名空间批量读取有效配置 |
| `pk_t_frpcd_tunnels` | `t_frpcd_tunnels` | PRIMARY KEY | `id` | 按实例 ID 定位隧道 |
| `idx_t_frpcd_tunnels_sort` | `t_frpcd_tunnels` | INDEX | `sort_order, created_at` | 按显示顺序列出实例 |
| `pk_t_frpcd_servers` | `t_frpcd_servers` | PRIMARY KEY | `id` | 按 server ID 定位服务端配置 |
| `pk_t_frpcd_proxies` | `t_frpcd_proxies` | PRIMARY KEY | `id` | 按 UUID 定位 proxy |
| `idx_t_frpcd_proxies_server_status` | `t_frpcd_proxies` | INDEX | `server_id, status` | 加速 server 下全部 proxy、启用 proxy 查询以及外键级联定位；其最左列可支持仅按 `server_id` 查询，无需重复单列索引 |
| `pk_t_frpcd_versions` | `t_frpcd_versions` | PRIMARY KEY | `id` | 按 UUID 定位本地版本记录 |
| `uq_t_frpcd_versions_github_release_id` | `t_frpcd_versions` | UNIQUE | `github_release_id` | 支持 `findByGithubReleaseId` 和 `exists`，并防止同一 GitHub Release 重复入库 |

索引设计保持与当前查询路径一致。暂不为 `name`、`type`、`downloaded` 等低选择性或当前仅在 renderer 内过滤的字段增加索引，避免无收益的写放大。

## 5. Repository 映射与事务边界

现有 renderer、IPC、controller 和 service 继续使用 camelCase 对象，不直接感知 SQL 列名。Repository 负责：

- `_id` 与 `id` 的双向转换；
- camelCase 与 snake_case 的双向转换；
- `0/1` 与 boolean 的双向转换；
- JSON 字段的序列化与解析；
- server 的 `auth`、`log`、`webServer`、`transport` 及 proxy 的 `transport` 按完整对象读写，不在 Repository 中拆成多个标量列；
- app config 的 `config_value` 类型校验、序列化、加解密和默认值回退；
- 将 SQLite “未找到记录”映射为当前调用方可处理的空值；
- 捕获数据库异常并交由 controller 使用现有 `ResponseUtils` 返回。

应用配置由独立的 `AppConfigRepository` 负责。`ServerService.getServerConfig()` 读取 `t_frpcd_servers` 后补入应用配置形成 `system` 对象；`saveServerConfig()` 则在一个事务内拆分并保存 server 与应用配置。`saveLanguage()`、`isSilentStart()` 和 `isAutoConnectOnStartup()` 等桌面设置相关方法应直接读取 `t_frpcd_app_config`，不再依赖 server 记录是否存在。

建议保留当前 Repository 方法语义：

| Repository | 方法 | SQL 行为 |
| --- | --- | --- |
| Base | `insert` | `INSERT`，调用方未提供有效 ID 时生成 UUID |
| Base | `insertMany` | 单事务批量 `INSERT`，任一失败则全部回滚 |
| Base | `updateById` | `INSERT ... ON CONFLICT(id) DO UPDATE`，保持当前 upsert 语义 |
| Base | `deleteById` | 按主键 `DELETE` |
| Base | `findById` | 按主键查询单条 |
| Base | `findAll` | 查询全部；若 UI 需要稳定顺序，应显式增加 `ORDER BY` |
| Base | `truncate` | 事务内 `DELETE FROM`，不删除 schema |
| AppConfig | `findEffective` | 按作用域、命名空间和 key 查询 `deleted_at IS NULL` 的配置 |
| AppConfig | `findByNamespace` | 查询指定作用域和命名空间下的全部有效配置 |
| AppConfig | `upsert` | 事务内新增或更新配置；更新时匹配 `id + version` 并令 `version = version + 1` |
| AppConfig | `softDelete` | 设置 `deleted_at`、更新 `updated_at` 并递增 `version` |
| Proxy | `updateProxyStatus` | 只更新 `status`，并检查受影响行数 |
| Version | `findByGithubReleaseId` | 使用唯一索引查询 |
| Version | `exists` | `SELECT EXISTS(...)` |

以下复合业务操作必须放在事务中：

- 保存完整配置时同时更新 app config 与 server；
- TOML 导入时保存 server 并批量新增 proxies/visitors；
- 全量重置数据库数据；
- 未来涉及多表联动的 server 删除。

文件下载、解压、启动 frpc 等操作不应长时间占用数据库事务。数据库与文件系统无法组成真正的原子事务，相关流程应先完成文件操作，再短事务写库；失败时执行补偿清理。

## 6. NeDB 到 SQLite 的迁移

实现位于 `src-tauri/src/db/nedb_import.rs`，在 schema migration 之后、创建默认配置之前执行。已有 `migration/nedb_v2_imported` 标记（Electron 1.2.7 导入过）时直接跳过。

### 6.1 触发条件

应用启动且满足以下条件时执行一次迁移：

1. SQLite 数据库不存在或尚无 NeDB 导入标记；
2. 至少一个旧文件 `server-v2.db`、`proxy-v2.db`、`version-v2.db` 存在；
3. 数据库 schema migration 已执行完成。

迁移过程必须在创建主窗口和启动 frpc 进程之前完成。

### 6.2 迁移步骤

1. 获取应用级迁移锁，禁止同时启动第二个迁移任务；
2. 使用 NeDB 自身加载旧文件并调用现有查询接口取得最终有效文档，不按行直接解析数据文件；
3. 对缺失字段补齐当前默认值，但保留已有 `_id` 和用户值；
4. 对旧数据进行预校验，并记录不含敏感值的错误位置；
5. 开启一个 SQLite 事务；
6. 将旧 server 文档中的 `system` 对象转换为 `desktop` 命名空间下的 4 条全局配置记录，其余字段写入 `t_frpcd_servers`；若 server 或某个 system 字段不存在，则为对应配置键写入默认值；
7. 按 `t_frpcd_servers -> t_frpcd_proxies -> t_frpcd_versions` 顺序写入其余数据，代理统一补 `server_id = "1"`；
8. 校验各表记录数、主键集合和关键业务字段；
9. 写入 NeDB 导入标记并提交事务；
10. 成功后将旧文件保留为带时间戳的只读备份，至少跨一个稳定版本后再考虑清理。

任一步骤失败都必须回滚 SQLite 事务并继续保留原 NeDB 文件。不得出现“部分表已迁移，但应用按迁移完成启动”的状态。

### 6.3 数据清洗规则

- `_id` 缺失或为空：生成 UUID，并记录告警；server 始终归一为 `"1"`；
- 缺失的嵌套对象：按当前界面默认配置补齐；
- server 的 `auth`、`log`、`webServer`、`transport` 和 proxy 的 `transport` 直接序列化到对应 JSON 字段，并保留对象内当前及未来可识别的属性；
- app config 的 4 条初始记录分别生成 UUID，迁移后的 `version` 均从 1 开始；
- `localPort`、`remotePort`：统一转为字符串，保留范围和逗号格式；
- boolean：只接受 `true`、`false`、`0`、`1`，其他值视为无效数据；
- 数组字段：必须为字符串数组；缺失时分别使用 `[""]`；
- `githubReleaseId` 重复：迁移前报告冲突，不静默覆盖；
- 代理类型超出当前支持集合：迁移前报告冲突，不静默丢弃；
- server 不存在但 proxy 存在：创建默认 `id = "1"` server 后导入 proxy；
- 本地版本记录存在但二进制缺失：保持当前 `VersionService` 行为，由版本列表刷新流程清理陈旧记录。

### 6.4 验证与回滚

迁移完成后至少验证：

- server 配置逐字段往返一致；
- app config 的启动、静默启动、自动连接和语言设置与迁移前一致；
- app config 的有效配置唯一索引、软删除后重建同名配置和乐观锁冲突行为正确；
- proxy 和 version 记录数、ID 集合一致；
- 所有 JSON 字段可解析且类型正确；
- `PRAGMA foreign_key_check` 无结果；
- `PRAGMA integrity_check` 返回 `ok`；
- 保存配置、代理增删改、代理启停、版本查询和版本删除行为与迁移前一致；
- 应用重启后不会重复导入 NeDB 数据。

若新版本启动失败，回滚版本应仍能读取保留的 NeDB 文件。迁移成功前不得重命名、截断或删除原文件。

## 7. 安全、备份与维护

- 数据库仅由 Tauri Rust 后端访问，前端必须通过现有 IPC 路由调用；
- Rust 后端必须继续校验前端传入的 ID、路径、端口、状态和下载参数；
- 数据库目录与备份文件沿用用户级数据目录权限，不得扩大访问权限；
- 日志只记录操作类型、记录 ID 和错误码，不记录 token、密码、secret key、代理 URL 或证书内容；
- “重置全部配置”需要删除 SQLite 主文件及其 `-wal`、`-shm` 文件，或优先通过数据库连接执行事务性清空；
- 在线备份优先使用 SQLite backup API；直接复制前必须 checkpoint 并关闭连接；
- 定期维护可在合适时机执行 `PRAGMA optimize`，不要在每次启动时执行昂贵的 `VACUUM`。

## 8. 暂不纳入本次迁移的事项

- 不修改 renderer、IPC 请求或响应的数据结构；
- 不将日志文件、frpc 二进制、下载压缩包或 TOML 文件存入 SQLite；
- 不对 token、密码做不可逆哈希，因为运行 frpc 时仍需要读取原值；如后续加密，应使用操作系统凭据存储并设计独立迁移；
- 不立即启用多 server UI；`server_id` 只是为数据归属和未来扩展预留（已由迁移 004 启用，见第 11 节）；
- 不增加代理名称唯一约束，不自动合并当前可能存在的重复记录；
- 不在本次迁移中改变 `FrpcVersion.size` 的展示字符串格式。

## 9. 实施顺序建议

1. 选定支持事务和参数绑定的 SQLite 驱动（当前为 rusqlite bundled）；
2. 新增单例数据库连接和版本化 migration runner；
3. 实现应用配置 Repository，以及行记录与现有 TypeScript 类型之间的 mapper；
4. 将现有 3 个 Repository 切换到 SQLite，并保持公共方法签名不变；
5. 调整 `ServerService`，在 service 层组装和拆分 `system` 应用配置；
6. 实现幂等 NeDB 导入器、备份与完整性校验；
7. 调整“重置全部配置”以及应用退出时的连接关闭逻辑；
8. 执行 lint、build，并分别验证全新安装、正常迁移、损坏数据、迁移中断和回滚场景。

## 10. Electron 1.x 升级到 Tauri 2.x 的兼容规则

2.0.0 起应用由 Tauri 实现，必须保证 1.x 用户原地升级后数据不丢失：

- **数据目录**：沿用 Electron `userData` 路径（见 3.1），不得改为 `dirs::data_dir()` 等其他目录；
- **应用标识**：bundle identifier 保持 `priv.liujiawei.frpc.desktop`，安装包覆盖升级旧版；
- **migration 历史**：`t_frpcd_schema_migrations` 的版本号沿用 Electron，新迁移只能追加编号。Electron 1.2.7 只发布了 001，记录名为 `initial_schema`（不带编号前缀），002、003 由 Tauri 补齐；Rust 迁移器只按版本号判断，不校验名称；
- **JSON 字段名**：JSON 列沿用 Electron/前端字段名，非标准 camelCase 的字段需在 Rust 中显式 `serde(rename)`，例如 `proxyURL`、`connectServerLocalIP`、`disableCustomTLSFirstByte`；
- **JSON 容错**：JSON 列通过 `from_json_lenient` 解码，`null` 回退为字段默认值，单个不兼容字段只丢弃该字段，不得整体重置对象；
- **transport 默认值**：`TransportConfig` 不得 `#[derive(Default)]`，因为 `#[serde(default = ...)]` 只在反序列化时生效，derive 出的 `Default` 会把 `tcpMux` 写成 `false`（详见第 13 节）；
- **frpc 二进制**：Electron 下载的版本以 `md5("frpc")`（Windows 加 `.exe`）命名，`VersionManager::resolve_frpc_binary` 必须同时识别新旧文件名，避免误删版本记录；
- **新手引导**：完成状态保存在 `t_frpcd_app_config` 的 `onboarding/guide_completed`（不受“重置全部配置”影响）。旧版保存在 webview localStorage，升级后无法读取，因此已有安装（迁移 001 已存在或刚导入 NeDB）启动时自动标记为已完成；
- **NeDB**：<= 1.2.6 用户的 NeDB 文件按第 6 节导入，成功后改名为 `*.migrated-<时间>.bak` 保留。

修改上述任一规则前，必须补充迁移或回退方案，并更新 `src-tauri/src/db/mod.rs` 中的兼容性测试。

## 11. 迁移 004：多隧道实例

迁移 004（`004_multi_tunnel.sql`）引入与具体工具无关的“隧道实例”，frpc 是第一种 provider，其他工具以新 provider + 独立明细表的方式接入（cloudflared 见第 12 节）：

```text
t_frpcd_tunnels（通用：名称、provider、自动启动、排序）
 ├── provider = frpc        → t_frpcd_servers（id 相同）→ t_frpcd_proxies（server_id）
 └── provider = cloudflared → t_frpcd_cloudflared_tunnels（id 相同，迁移 005）
```

### 11.1 `t_frpcd_tunnels`

| 字段 | 类型 | 约束/默认值 | 对应属性 |
| --- | --- | --- | --- |
| `id` | TEXT | PRIMARY KEY；默认实例为 `"1"`，其余为小写连字符 UUID | `id` |
| `name` | TEXT | NOT NULL；应用层限制 1–64 字符 | `name` |
| `provider` | TEXT | NOT NULL DEFAULT `'frpc'`；CHECK 限定已支持的 provider | `provider` |
| `auto_start` | INTEGER | NOT NULL DEFAULT 0；布尔检查 | `autoStart` |
| `sort_order` | INTEGER | NOT NULL DEFAULT 0 | `sortOrder` |
| `created_at` / `updated_at` | TEXT | NOT NULL；UTC ISO 8601 | `createdAt` / `updatedAt` |

新增 provider 时需要新迁移重建该表的 `provider` CHECK（同 11.2 的重建流程），并新增对应明细表。

### 11.2 迁移步骤与执行方式

1. 创建 `t_frpcd_tunnels`，以 `INSERT OR IGNORE` 写入默认实例 `"1"`：名称按当前语言为“默认”/“Default”，`auto_start = 1`，使全局“启动时自动连接”的行为与迁移前一致；
2. 按 SQLite 官方 12 步流程重建 `t_frpcd_servers`：去掉 `CHECK (id = '1')`，增加 `fk_t_frpcd_servers_tunnel`，复制数据后删除旧表并改名；`t_frpcd_proxies` 按表名引用，改名后自动指向新表；
3. 由于 SQLite 在事务内忽略 `PRAGMA foreign_keys`，迁移器（`DbManager::run_table_rebuild_migration`）先关闭外键，在单个事务内执行 SQL，执行 `foreign_key_check` 无违规后再写入迁移记录并提交，最后重新开启外键；任一步失败整体回滚。

### 11.3 运行规则

- 全局开关 `desktop/auto_connect_on_startup` 仍是总开关，开启时只启动 `auto_start = 1` 的实例；
- `desktop` 命名空间的桌面设置与实例无关，通过 `system/getSystemConfig` / `system/saveSystemConfig` 单独读写；`server/saveConfig` 更新 `t_frpcd_servers` 及随请求提交的实例名称、自动连接设置，不写全局桌面设置，第 5 节中“保存配置时同一事务更新 server 与 app config”的做法自迁移 004 起不再使用；
- 默认实例 `"1"` 可以删除，配置与代理按外键级联清理。迁移 004 负责首次安装和旧版单服务端数据升级时的初始化，正常启动、列表查询、读取/保存配置和启动实例均不补建已删除的实例；数据库迁移编号无需变化。允许列表为空；“重置全部配置”会重新创建默认实例并删除其他实例。全局桌面设置的读取与应用启动不依赖默认实例；
- 实例 ID 会参与文件路径拼接，Rust 侧只接受 `"1"` 或规范 UUID；默认实例沿用 `config/frpc.toml`、`log/frpc.log`，删除时仅清理这两个文件，保留共享目录及应用日志；其他实例使用 `config/tunnels/<id>/frpc.toml`、`log/tunnels/<id>/frpc.log`，删除时清理对应实例的两个目录；生成配置时 `[log].to` 始终写为当前实例的日志路径，不采用 `log_json.to` 中残留或导入的其他路径，否则日志查看器读不到输出；
- 新建 frpc 实例时自动分配未被其他实例占用的 `webServer.port`（从 57400 起递增）；
- 修改代理不会改变其 `server_id`，代理不能在实例之间移动。
- 实例配置抽屉的底部“保存”会把实例名称、启动时自动连接与 frpc 设置放在同一事务中提交（`server/saveConfig` 对应实现为 `ServerRepository::save_frpc_config`）；校验或写入失败时全部回滚，避免名称已改而 frpc 设置未保存。Cloudflare Tunnel 的 `cloudflared/saveConfig` 同样在单个事务中保存实例字段与 cloudflared 配置。
- “新建实例”对话框统一提供 frpc 手动填写、TOML 导入、链接导入和 Cloudflare Tunnel 创建。TOML 导入在同一事务中创建 tunnel/server 并写入文件中的配置、代理和 Visitor（新 UUID、`server_id` 固定为新实例）。导入文件中的 `[log].to` 只做类型校验后丢弃，实例日志始终写入该实例自己的 `log/tunnels/<id>/frpc.log`。监控端口与已有实例冲突时使用新建流程分配的空闲端口。取消文件选择不创建实例；解析或任一写入失败均整体回滚，不留下空实例。
- 链接导入由 renderer 解码 `frp://` 中的 base64 JSON，再把 JSON 字符串交给 `tunnel/importLinkConfig`；后端 `import_link_config` 在同一事务中创建 tunnel，并把链接中的 `serverAddr`、`serverPort`、`user`、`multiuser`、`auth`、`transport`、`metadatas` 合并到该实例的默认 server 配置后写入。未知字段忽略，类型或端口非法时整体回滚；错误信息不回显链接内容。导出链接只包含服务器设置并清空本机 TLS 文件路径，可在实例卡片直接复制。已有实例和全局桌面设置不变，不新增迁移，无需重启应用；导入后选择本机 frpc 程序即可启动。

### 11.4 回退兼容

- 迁移后降级到 1.2.7 / 2.0.0：旧版本按 `id = '1'` 读写 server；保留默认实例时可继续使用，已删除时旧版本可能重建空的默认配置。旧版本的代理查询不按 `server_id` 过滤，会把其他实例的代理一起显示并写入同一份 frpc 配置。降级前应备份数据并删除额外实例。

## 12. 迁移 005：Cloudflare Tunnel（cloudflared）

迁移 005（`005_cloudflared_tunnel.sql`）增加第二种 provider `cloudflared`，与 004 一样由 `DbManager::run_table_rebuild_migration` 在关闭外键的单个事务中执行：

1. 按 12 步流程重建 `t_frpcd_tunnels`，把 `provider` CHECK 放宽为 `('frpc', 'cloudflared')`，复制全部行后改名并重建 `idx_t_frpcd_tunnels_sort`；`t_frpcd_servers` 按表名引用，改名后自动指向新表；
2. 新建明细表 `t_frpcd_cloudflared_tunnels`；
3. `t_frpcd_versions` 通过 `ALTER TABLE ADD COLUMN` 增加 `provider`，已有行默认为 `frpc`。

### 12.1 `t_frpcd_cloudflared_tunnels`

只支持远程管理（令牌）模式：公共主机名、ingress 等路由在 Cloudflare 控制台配置，本地只保存连接器令牌和传输参数。

| 字段 | 类型 | 约束/默认值 | 对应属性 |
| --- | --- | --- | --- |
| `id` | TEXT | PRIMARY KEY；外键 `t_frpcd_tunnels.id`，`ON DELETE CASCADE` | `tunnelId` |
| `cloudflared_version` | INTEGER | NULL；`t_frpcd_versions.github_release_id`（`provider = 'cloudflared'`） | `cloudflaredVersion` |
| `custom_cloudflared_path` | TEXT | NOT NULL DEFAULT `''`；非空时优先于 `cloudflared_version` | `customCloudflaredPath` |
| `token` | TEXT | NOT NULL DEFAULT `''`；应用层只接受 32–4096 位 base64/base64url 字符 | `token` |
| `protocol` | TEXT | NOT NULL DEFAULT `'auto'`；CHECK `auto`/`quic`/`http2` | `protocol` |
| `edge_ip_version` | TEXT | NOT NULL DEFAULT `'auto'`；CHECK `auto`/`4`/`6` | `edgeIpVersion` |
| `log_level` | TEXT | NOT NULL DEFAULT `'info'`；CHECK `debug`/`info`/`warn`/`error` | `logLevel` |

### 12.2 运行规则

- `TunnelRepository::create` 为 cloudflared 实例同时创建默认明细行；`ServerRepository::get_server_config` 不会为非 frpc 实例补建 `t_frpcd_servers` 行；
- `token` 与 frpc 的 `auth.token` 一样以明文保存（运行时需要原值），不得写入日志；启动时通过环境变量 `TUNNEL_TOKEN` 传给进程，不出现在命令行参数中；
- 二进制解析顺序：`custom_cloudflared_path` → `cloudflared_version` 对应的下载目录 → PATH 与常见安装目录自动检测；
- 下载的 cloudflared 保存在 `versions/cloudflared/<md5(版本名)>/cloudflared[.exe]`，与 frpc 版本目录分开；
- 实例文件：`config/tunnels/<id>/cloudflared.yml`（每次启动重写的隔离配置，仅设置 `no-autoupdate: true`，通过 `--config` 显式指定以避免读取用户已有的 cloudflared 配置）和 `log/tunnels/<id>/cloudflared.log`，删除实例时一并删除；
- “重置全部配置”删除所有非默认实例，cloudflared 明细行随之级联删除。

### 12.3 回退兼容

- 迁移后降级到不认识 005 的版本：旧版本不读取 cloudflared 明细表和 `t_frpcd_versions.provider`，frpc 数据不受影响；但实例列表会出现 provider 为 `cloudflared` 的行，旧版本按 frpc 处理会为其补建 `t_frpcd_servers` 行。降级前应删除 Cloudflare Tunnel 实例。

## 13. 迁移 006：transport 默认值修复

迁移 006（`006_transport_defaults.sql`）是纯数据迁移，由 `DbManager::init` 直接 `execute_batch`，不重建表。

### 13.1 背景

`TransportConfig` 曾 `#[derive(Default)]`。`#[serde(default = "default_true")]` 只在反序列化时生效，derive 出的 `Default` 给出的是 `bool::default()`（`false`）、`0` 和 `""`。因此 `ServerRepository::create_default_server()` 为新建实例写入的 `transport_json` 是：

```json
{"dialServerTimeout":0,"dialServerKeepalive":0,"poolCount":0,"tcpMux":false,
 "tcpMuxKeepaliveInterval":0,"protocol":"","wireProtocol":"", ...}
```

frpc 随后按此生成 `tcpMux = false`，而 frps 的 `transport.tcpMux` 默认是 `true`：服务端把每条入站连接按 yamux 帧解析，客户端发的却是原始 frp 协议，连接被立刻关闭，frpc 日志表现是 `try to connect to server` 之后约 70ms 就 EOF，很容易误判为网络或 token 问题。单实例时代迁移过来的实例走的是导入路径（缺省 `tcpMux = true`），所以只有“多实例之后新建”的实例会失败。

### 13.2 修复内容

1. `TransportConfig` 改为手写 `impl Default`，取值与 frpc 一致：`dialServerTimeout = 10`、`dialServerKeepalive = 7200`、`poolCount = 0`、`tcpMux = true`、`tcpMuxKeepaliveInterval = 30`、`protocol = 'tcp'`、`wireProtocol = ''`（frpc 默认 `v1`，不写入生成的 TOML）；
2. `config_gen` 在 `protocol` 为空时不再输出 `protocol = ""`；
3. 迁移 006 只重写“坏指纹”行，条件为：`tcpMux = false` **且** `tcpMuxKeepaliveInterval` 缺失/为 `0` **且** `protocol` 为空。命中时写入 `tcpMux = true`、`tcpMuxKeepaliveInterval = 30`、`protocol = 'tcp'`，并在 `dialServerTimeout`/`dialServerKeepalive` 为 `0`/缺失时补 `10`/`7200`；已有非零值保留。

用户主动关闭 TCP 多路复用的实例不符合上述指纹（关闭开关不会清空被隐藏的保活间隔，`protocol` 仍为 `tcp`），因此不会被改写。迁移不改变其他列，也不触碰 `t_frpcd_tunnels`。

### 13.3 回归测试

- `db::tests::new_tunnel_stores_frpc_transport_defaults`：`tunnel/create` 后的 `transport_json` 与生成 TOML 都必须是 `tcpMux = true`；
- `db::tests::migration_006_repairs_only_broken_transport_defaults`：坏行被修复、主动关闭行保持不变、手改过 `dialServerTimeout` 的行只补缺失字段；
- `config_gen::tests::empty_transport_protocol_is_omitted`：空 `protocol` 不落盘；
- `db::tests::opens_electron_v1_2_7_database_without_data_loss` 断言迁移记录数随版本递增（当前为 6）。

### 13.4 回退兼容

迁移只改 `transport_json` 中的上述字段，旧版本读取后行为一致；降级到不理解 006 的版本不会再次破坏配置（默认值本身合法）。若需回退，客户端把某个实例的“TCP 复用”重新关闭即可。
