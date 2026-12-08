<a name="readme-top"></a>

<!-- PROJECT SHIELDS -->
[![Downloads][downloads-shield]][downloads-url]
[![Release][release-shield]][releases-url]
[![Forks][forks-shield]][forks-url]
[![Stargazers][stars-shield]][stars-url]
[![Issues][issues-shield]][issues-url]
[![MIT License][license-shield]][license-url]

<!-- PROJECT LOGO -->
<br />
<div align="center">
  <a href="https://github.com/luckjiawei/frpc-desktop">
    <img src="public/logo/pack/1024x1024.png" alt="Logo" width="140">
  </a>

<h3 align="center">Frpc-Desktop</h3>

  <p align="center">
    🎉 FRP跨平台桌面客户端，可视化配置，轻松实现内网穿透！
    <br />
    支持所有frp版本 / 多实例并发 / Cloudflare Tunnel / 浅色与深色主题 / 免费开源
  </p>

  <p>🎊 <strong>下载量突破 10,000！感谢大家的支持！</strong></p>

  <p><a href="https://jwinks.com/p/frp/">📖 文档</a> &nbsp; <a href="https://jwinks.com/p/frpc-desktop-faq/">常见问题</a> &nbsp; <a href="README.md">English</a></p>

<a href="https://trendshift.io/repositories/12489" target="_blank"><img src="https://trendshift.io/api/badge/repositories/12489" alt="luckjiawei%2Ffrpc-desktop | Trendshift" style="width: 250px; height: 55px;" width="250" height="55"/></a>
<a href="https://hellogithub.com/repository/b0dc116e9f2e4b8188da5a6d3e1bd8a4" target="_blank"><img src="https://abroad.hellogithub.com/v1/widgets/recommend.svg?rid=b0dc116e9f2e4b8188da5a6d3e1bd8a4&claim_uid=8ZMOhz30mGJAHpa" alt="Featured｜HelloGitHub" style="width: 250px; height: 54px;" width="250" height="54" /></a>
</div>

> 💡 如果你更喜欢 **Web 界面**，试试 [Podux](https://github.com/luckjiawei/podux) —
> 基于浏览器的 frpc 可视化管理工具。

## 下载

前往 [Releases](https://github.com/luckjiawei/frpc-desktop/releases/latest) 下载最新软件包：

| 平台 | 软件包 |
| --- | --- |
| Windows | `.msi` 与 `.exe` 安装包；便携版 `.zip`（独立 EXE，x64） |
| macOS | `.dmg`（支持 Apple Silicon 与 Intel） |
| Linux | `.AppImage`、`.deb`、`.rpm` |

解压 Windows 便携版 zip 后运行 `Frpc-Desktop.exe`。便携版需要 [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/en-us/microsoft-edge/webview2/#download)，当前的 Windows 10/11 系统通常已预装。

> 2.0 基于 Tauri 2 全面重构，安装包体积比 1.x 的 Electron 版本小很多。

### 通过 WinGet 安装（Windows）

如果系统已安装 [WinGet](https://learn.microsoft.com/zh-cn/windows/package-manager/winget/)，可在 PowerShell 或命令提示符中运行：

```powershell
winget install --id luckjiawei.frp-desktop --exact --source winget
```

更新已安装的版本：

```powershell
winget upgrade --id luckjiawei.frp-desktop --exact --source winget
```

## 2.1 新特性

- **应用锁**：在系统设置中设置密码后，可通过侧边栏或托盘菜单立即锁定应用；开启“启动时锁定”后，下次启动 Frpc-Desktop 需要输入密码才能进入，也可以设置无操作后自动锁定的时间。磁盘上只保存带盐的 Argon2 哈希，移除应用锁需要验证当前密码。
- **应用内自动更新**：Frpc-Desktop 会在启动时和“关于”页面检查 GitHub Releases，发现新版本后可在应用内下载、校验并安装带签名的更新；Linux 需要 AppImage 版本。
- **局域网设备与服务发现**：打开“发现”页即可在所选网卡上查找设备与服务，并可将服务转换为代理草稿，详见[发现](#发现)。
- **OIDC 登录**：在实例的“服务器”Tab 中将认证方式切换为 OIDC，填写客户端 ID、客户端密钥和令牌端点地址，可选填写 Audience、Scope 和附加端点参数；需要 frpc 0.52.0 及以上版本。
- **繁体中文**：界面新增繁体中文（zh-TW）。

## 2.0 新特性

- **基于 Tauri 2 重构**：安装包更小，内存占用更低。
- **多实例**：可同时运行多个 frpc 实例，连接不同的 frps 服务端。
- **Cloudflare Tunnel**：与 frpc 实例一起管理 cloudflared 实例。
- **全新仪表盘**：只读展示运行中实例、代理数量、连接异常，并支持一键全部启动/停止。
- **界面焕新**：浅色、深色和跟随系统主题，侧边栏可收起，菜单选中背景平滑滑动，地址可一键复制。菜单动画遵循系统的“减少动态效果”设置。提示、重置与删除等确认弹窗及输入弹窗统一样式，并适配浅色和深色主题；提示正文与状态图标垂直居中对齐。
- **Tab 式配置抽屉**：在实例页以右侧抽屉编辑配置、查看日志，无需跳转页面。frpc 配置抽屉分为“实例 / 服务器 / 传输 / Web 界面 / 日志”五个 Tab，打开时自动加载最新保存的配置，右上角仅保留关闭按钮。实例名称和启动时自动连接放在“实例”Tab，与 frpc 配置一起通过底部“保存”按钮一次提交。校验失败时会自动切换到首个错误字段所在的 Tab，并滚动、聚焦到该字段。卡片操作靠左排列，删除和导出配置直接跟在其他操作后面；导出配置可保存该 frpc 实例的 TOML，文件开头附带 Frpc-Desktop 版本号、版权及项目来源注释；“服务器”Tab 还会列出 `[metadatas]` 自定义元数据，可查看、修改和删除，导入的条目会在生成 frpc 配置时原样写回；删除前会在确认弹窗中展示实例信息和删除影响。
- **应用日志级别独立可调**：在系统设置中调整应用自身日志的详细程度，实例的 frpc / cloudflared 日志级别按实例单独设置，两者互不影响。
- **统一的新建实例入口**：点击“新建实例”后在弹窗中选择实例类型。frpc 可以手动填写、导入 frpc.toml，或粘贴 Frpc-Desktop 分享的 frp:// 配置链接；TOML 和链接导入会在同一事务中创建实例、服务端设置、代理和 Visitor，并自动打开配置抽屉供选择 frpc 程序。监控端口冲突时自动分配空闲端口；导入的 TOML 中的相对证书路径会按该文件所在目录转换为绝对路径；取消或导入失败不会留下空实例，已有实例不受影响。每个 frpc 实例卡片提供“复制链接”，分享服务器设置但不包含本机 TLS 文件路径。无需重启软件。
- **SQLite 存储**：自动安全导入 1.x 的现有数据。

## TODO

- [x] 开机自启动
- [x] 适配多用户 user & meta_token
- [x] 便携版
- [x] 增加udp代理类型
- [x] 支持快速分享frps
- [x] 局域网设备与服务发现，支持创建代理草稿
- [x] 支持stcp代理类型
- [x] 通过镜像站下载frp
- [x] 支持所有配置的导入导出
- [x] 一键清空所有配置
- [x] 支持导入识别frpc.toml
- [x] tcp、udp协议支持批量端口
- [x] support multiple languages
- [x] 支持代理快速搜索及卡片/列表分页
- [x] 支持浅色、深色和跟随系统外观
- [x] 支持同时运行多个 frpc 实例（连接不同的 frps）
- [x] 支持 Cloudflare Tunnel（cloudflared）实例，可与 frpc 同时运行
- [x] 应用内自动更新


## 开发

环境要求：Node.js 22.12+、npm 和稳定版 Rust 工具链（参见 [Tauri 环境准备](https://v2.tauri.app/zh-cn/start/prerequisites/)）。

```sh
npm ci
npm run tauri:dev    # 以开发模式运行桌面应用
npm run tauri:build  # 为当前平台构建安装包
```

正式构建还会生成带签名的更新包。执行 `tauri:build` 前需设置 `TAURI_SIGNING_PRIVATE_KEY`（私钥有密码时还需设置 `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`）；开发模式不需要。

## 发现

打开“发现”后，应用会在所选网卡上自动执行一轮有限发现，无需先创建 frpc 实例。设备与服务线索来自 mDNS/DNS-SD、SSDP 公告和系统邻居缓存。TCP 检查仅建立连接后关闭，优先验证公告端口，再检查已发现候选设备的常用端口；不会访问设备公告中的 URL、遍历子网全部地址、扫描全部端口或公网。结果只保存在内存中，离开页面即停止发现。

支持停止、重新发现、切换网卡、搜索和筛选。界面会分别展示公告、邻居缓存依据与 TCP 连接结果。设备休眠、防火墙、客户端隔离和多播过滤可能导致漏检，空结果不代表网络没有服务。单轮最多 15 秒、64 个候选地址和 512 次 TCP 检查，并发最多 16 个，每秒最多发起 32 次连接。虚拟网卡需要手动选择。IPv6 结果可以展示，但在完成全链路验证前禁用创建代理。

在「更多选项」中可以填写额外私有 IPv4 网段（最多 4 个，前缀不小于 /16），用于当前网卡可以路由到的其他网段。这些网段会通过所选网卡按相同常见端口探测；配置额外网段后单轮最多运行 45 秒、额外检查最多 256 个地址。公网网段和 IPv6 网段会被拒绝。

在服务行点击“创建代理”并选择 frpc 实例后，设备的实际局域网地址和端口会填入新代理草稿；请确认远程端口或域名后主动保存。发现页不会自动保存或启动代理。原“本机端口”选择入口已移除，代理管理中仍可手动输入目标地址和端口。

## 资源占用

侧栏显示 Frpc-Desktop 及其后代进程的 CPU 和驻留内存合计，包括由应用启动的 frpc、cloudflared 实例，每 3 秒刷新一次。CPU 按整机总算力归一化（0–100%）；内存为各进程驻留内存之和，共享内存页可能重复计入。macOS 中由系统服务托管的 WebKit 辅助进程不属于此进程树，暂不计入。

## 常见问题

### 从 1.x 升级

2.0 版本基于 Tauri 重构，可直接覆盖升级 1.x 的 Electron 版本。服务器配置、代理、系统设置和已下载的 frpc 版本会自动保留；仍为旧 NeDB 格式的数据（1.2.6 及更早版本）会在首次启动时导入，原文件以 `*.bak` 保留。

启用多实例后，原有的单个服务端会迁移为默认实例（`id = "1"`），且不可删除。现有代理都归属于该实例，不新建实例时使用方式与之前完全一致。

### 使用 Cloudflare Tunnel

1. 在 Cloudflare 控制台进入 Zero Trust → 网络 → 隧道，创建连接器为 cloudflared 的隧道，并在控制台中添加公共主机名。
2. 在 Frpc-Desktop 中打开“实例 → 新建实例 → Cloudflare Tunnel”，在实例配置中粘贴令牌（也可以直接粘贴控制台给出的完整安装命令）。
3. 在“下载”页切换到 Cloudflare Tunnel 下载 cloudflared，或选择本机已安装的文件；未选择版本时会使用 `PATH` 中的 cloudflared。

应用会为 cloudflared 生成独立的最小配置，这些实例不会读取你的 `~/.cloudflared/config.yml`。

## 里程碑

- 2026-12-08: 发布v2.1.0版本 支持应用内自动更新、内网设备与服务发现、应用锁、OIDC 登录、繁体中文，并修复 Windows 构建问题
- 2026-11-17: 发布v2.0.3版本 「服务器」Tab 新增自定义元数据编辑，`[metadatas]` 导入导出完整保留，导出配置附带版本与版权注释，修复心跳参数导入校验和抽屉未保存提示
- 2026-11-16: 发布v2.0.2版本 统一新建实例入口，支持 TOML 与链接导入，配置抽屉改为 Tab 布局，应用日志级别独立可调，新增 Windows 便携版
- 2026-11-13: 发布v2.0.1版本 日志查看器支持级别筛选、搜索和复制，优化消息提示样式，修复进程资源统计
- 2026-11-11: 发布v2.0.0版本 基于 Tauri 2 重构，支持多实例、Cloudflare Tunnel、仪表盘和深色主题
- 2026-09-04: 发布v1.2.7版本 迁移至 SQLite 存储，增加分页，优化性能
- 2026-05-21: 发布v1.2.6版本 增加下载代理选择
- 2026-03-26: 发布v1.2.5版本 修复已知BUG
- 2025-09-10: 发布v1.2.3版本 修复已知BUG，支持代理协议，优化性能
- 2025-04-22: 发布v1.2.2版本 修复已知BUG，支持HTTP路径设置
- 2025-03-25: 发布v1.2.1版本 修复已知BUG，支持英文
- 2025-03-06: 发布v1.2.0版本 底层重构，提高稳定性
- 2025-01-09: 发布v1.1.6版本
- 2024-12-04: 发布v1.1.5版本 优化体验、支持修改webport、解决github限流问题、日志优化
- 2024-11-08: 发布v1.1.4版本 修复已知BUG
- 2024-10-14: 发布v1.1.3版本 支持xtcp协议、优化体验
- 2024-09-25: 发布v1.1.2版本 支持 http basic、子域名
- 2024-09-07: 发布v1.1.0版本 支持批量端口、支持单条代理开关控制
- 2024-08-24: 发布v1.0.9版本 支持镜像下载、导出导入配置
- 2024-08-17: 发布v1.0.8版本 支持stcp代理
- 2024-08-11: 发布v1.0.7版本
- 2024-08-09: 发布v1.0.6版本
- 2024-08-06: 发布v1.0.5版本
- 2024-08-06: 发布v1.0.4版本 适配支持多用户插件
- 2024-07-17: 发布v1.0.3版本 修复已知bug 增加开机自启 增加删除frp版本
- 2024-01-29: 发布v1.0.2版本 增加Linux客户端和代理模式
- 2023-12-01: 发布v1.0.1版本
- 2023-11-28: 发布v1.0版本

## 社区

广告勿进！！！

### TG

[https://t.me/+4kziSBL3LxVmYzVl](https://t.me/+4kziSBL3LxVmYzVl)

### 微信群

**~~微信扫描加入开源项目交流群~~ 微信群超过200人无法扫码进群 关注公众号进群**



 <img src="screenshots/wechat-qr.png" alt="二维码" width="200"><img src="screenshots/mp_qr.jpg" alt="公众号二维码" width="200">

## 演示

![launch](https://github.com/luckjiawei/frpc-desktop/blob/main/screenshots/zh/launch.png?raw=true)

![proxys manager](https://github.com/luckjiawei/frpc-desktop/blob/main/screenshots/zh/proxy.png?raw=true)

![frp download](https://github.com/luckjiawei/frpc-desktop/blob/main/screenshots/zh/download.png?raw=true)

![config](https://github.com/luckjiawei/frpc-desktop/blob/main/screenshots/zh/config.png?raw=true)

![logger](https://github.com/luckjiawei/frpc-desktop/blob/main/screenshots/zh/logger.png?raw=true)

![about](https://github.com/luckjiawei/frpc-desktop/blob/main/screenshots/zh/about.png?raw=true)

## 捐赠

👉👉👉[点击去捐赠](https://jwinks.com/donate/)👈👈👈

## 贡献者

<a href="https://github.com/luckjiawei/frpc-desktop/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=luckjiawei/frpc-desktop" />
</a>

## License

[MIT](LICENSE)

## Star History

[![Star History Chart](https://api.star-history.com/svg?repos=luckjiawei/frpc-desktop&type=Date)](https://star-history.com/#luckjiawei/frpc-desktop&Date)
<!-- MARKDOWN LINKS & IMAGES -->

[downloads-shield]: https://img.shields.io/github/downloads/luckjiawei/frpc-desktop/total.svg?style=for-the-badge

[downloads-url]: https://github.com/luckjiawei/frpc-desktop/releases

[release-shield]: https://img.shields.io/github/v/release/luckjiawei/frpc-desktop.svg?style=for-the-badge

[releases-url]: https://github.com/luckjiawei/frpc-desktop/releases

[forks-shield]: https://img.shields.io/github/forks/luckjiawei/frpc-desktop.svg?style=for-the-badge

[forks-url]: https://github.com/luckjiawei/frpc-desktop/network/members

[stars-shield]: https://img.shields.io/github/stars/luckjiawei/frpc-desktop.svg?style=for-the-badge

[stars-url]: https://github.com/luckjiawei/frpc-desktop/stargazers

[issues-shield]: https://img.shields.io/github/issues/luckjiawei/frpc-desktop.svg?style=for-the-badge

[issues-url]: https://github.com/luckjiawei/frpc-desktop/issues

[license-shield]: https://img.shields.io/github/license/luckjiawei/frpc-desktop.svg?style=for-the-badge

[license-url]: https://github.com/luckjiawei/frpc-desktop/blob/master/LICENSE
