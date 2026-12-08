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
    🎉 Cross-platform desktop client for FRP, visual configuration, easily achieve intranet penetration!
    <br />
    All frp versions / Multiple instances / Cloudflare Tunnel / Light &amp; dark theme / Free and open source
  </p>

  <p>🎊 <strong>10,000+ Downloads Milestone!</strong> Thank you for your support!</p>

  <p><a href="https://jwinks.com/p/frp/">📖 Docs</a> &nbsp; <a href="README.zh_CN.md">中文</a></p>

<a href="https://trendshift.io/repositories/12489" target="_blank"><img src="https://trendshift.io/api/badge/repositories/12489" alt="luckjiawei%2Ffrpc-desktop | Trendshift" style="width: 250px; height: 55px;" width="250" height="55"/></a>
<a href="https://hellogithub.com/repository/b0dc116e9f2e4b8188da5a6d3e1bd8a4" target="_blank"><img src="https://abroad.hellogithub.com/v1/widgets/recommend.svg?rid=b0dc116e9f2e4b8188da5a6d3e1bd8a4&claim_uid=8ZMOhz30mGJAHpa" alt="Featured｜HelloGitHub" style="width: 250px; height: 54px;" width="250" height="54" /></a>
</div>

> 💡 If you prefer a **web UI**, try [Podux](https://github.com/luckjiawei/podux) —
> the browser-based frpc manager from the same author.

## Download

Get the latest packages from [Releases](https://github.com/luckjiawei/frpc-desktop/releases/latest):

| Platform | Packages |
| --- | --- |
| Windows | `.msi` and `.exe` installers; portable `.zip` (standalone EXE, x64) |
| macOS | `.dmg` (Apple Silicon and Intel) |
| Linux | `.AppImage`, `.deb`, `.rpm` |

Extract the Windows portable zip and run `Frpc-Desktop.exe`. It requires the [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/en-us/microsoft-edge/webview2/#download), which is normally already present on current Windows 10/11 systems.

> 2.0 is a full rebuild on Tauri 2 — installers are much smaller than the 1.x Electron builds.

### Install with WinGet (Windows)

If [WinGet](https://learn.microsoft.com/en-us/windows/package-manager/winget/) is available, run the following command in PowerShell or Command Prompt:

```powershell
winget install --id luckjiawei.frp-desktop --exact --source winget
```

To update an existing installation:

```powershell
winget upgrade --id luckjiawei.frp-desktop --exact --source winget
```

## What's New in 2.1

- **App lock** — set a password in System Settings, then lock the app from the sidebar or the tray menu. Enable "Lock on startup" to require the password the next time Frpc-Desktop starts, or set an inactivity timeout to lock automatically. Only a salted Argon2 hash is stored on disk, and removing the lock requires the current password.
- **In-app updates** — Frpc-Desktop checks GitHub Releases on startup and from the About page, then downloads, verifies and installs signed updates without leaving the app. On Linux this requires the AppImage build.
- **LAN device and service discovery** — open Discovery to find devices and services on the selected network interface and turn a service into a proxy draft. See [Discovery](#discovery).
- **OIDC authentication** — switch an instance's auth method to OIDC in the Server tab and fill in the Client ID, Client Secret and Token Endpoint URL, with optional Audience, Scope and additional endpoint parameters. Requires frpc 0.52.0 or newer.
- **Traditional Chinese** — the interface is now also available in zh-TW.

## What's New in 2.0

- **Rebuilt on Tauri 2** — smaller downloads and lower memory usage than the Electron version.
- **Multiple instances** — run several frpc tunnels to different frps servers at the same time.
- **Cloudflare Tunnel** — manage cloudflared instances next to your frpc instances.
- **New dashboard** — a read-only overview of running instances, proxies, connection errors, and bulk start/stop.
- **Refreshed UI** — light, dark, and system themes, collapsible sidebar with animated menu selection, and copyable addresses. Menu animations follow the system's reduced motion preference. Alerts, confirmations (including reset and delete), and input dialogs share a theme-aware style. Prompt descriptions are vertically centered with their status icons.
- **Tabbed drawer configuration** — edit each instance's config and view its logs in a side drawer without leaving the page. The frpc settings drawer is split into Instance, Server, Transport, Web Server, and Log tabs, loads the latest saved configuration on opening, and its header contains only the instance title and close button. Instance name and auto connect on startup live in the Instance tab and are saved together with the frpc settings by the drawer's single Save action. If validation fails, the drawer switches to the first invalid field's tab and scrolls to and focuses that field. Card actions are aligned to the left, with Delete and Export config following the other actions. Export config saves the frpc instance's TOML with a comment header containing the Frpc-Desktop version, copyright, and project attribution. The Server tab also lists custom `[metadatas]` entries for viewing, editing, and removal; imported entries are written back when the frpc config is generated. The delete dialog identifies the instance and explains what will be removed before confirmation.
- **Independent app log level** — choose how verbose the application log is in System Settings. Instance frpc and cloudflared log levels remain separate per instance.
- **Unified instance creation** — New Instance opens one dialog where you pick the instance type. For frpc, create it blank, import a `frpc.toml`, or paste a `frp://` config link shared by Frpc-Desktop; TOML and link imports create the instance, server settings, proxies and Visitors atomically and then open its settings to select an frpc executable. Conflicting monitoring ports are reassigned automatically, relative certificate paths in an imported TOML are resolved against that file's directory, canceling or a failed import leaves no empty instance, and existing instances are untouched. A Copy link action on each frpc card shares that instance's server settings without local TLS paths. No app restart is needed.
- **SQLite storage** — automatic, backup-safe import of existing 1.x data.

## TODO

- [x] Auto-start on boot
- [x] Support multiple users with user & meta_token
- [x] Portable version
- [x] Add UDP proxy type
- [x] Support quick sharing of frps
- [x] LAN device and service discovery with proxy drafts
- [x] Support STCP proxy type
- [x] Download frp through mirror sites
- [x] Support import/export of all configurations
- [x] One-click clear all configurations
- [x] Support importing and recognizing frpc.toml
- [x] TCP and UDP protocols support batch ports
- [x] Support multiple languages
- [x] Fast proxy search with card/list pagination
- [x] Light, dark, and system appearance
- [x] Run multiple frpc instances (different frps servers) at the same time
- [x] Cloudflare Tunnel (cloudflared) instances alongside frpc
- [x] In-app automatic updates

## Development

Requirements: Node.js 22.12+, npm, and a stable Rust toolchain ([Tauri prerequisites](https://v2.tauri.app/start/prerequisites/)).

```sh
npm ci
npm run tauri:dev    # run the desktop app in development mode
npm run tauri:build  # build installers for the current platform
```

Release builds also create signed updater artifacts. Set `TAURI_SIGNING_PRIVATE_KEY` (and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` if the key has one) before `tauri:build`; development mode does not need it.

## Discovery

Open **Discovery** to automatically run one bounded discovery round on the selected network interface, even before creating an frpc instance. Devices and services are collected from mDNS/DNS-SD, SSDP announcements and the system neighbor cache. TCP checks only connect and close: announced ports are checked first, followed by common ports on discovered candidates. The app does not visit device URLs, traverse every subnet address, scan all ports, or scan public networks. Results stay in memory and scanning stops when you leave the page.

You can stop, rediscover, switch interfaces, search and filter the device list. Announcement and neighbor-cache evidence are shown separately from TCP connection results. Firewalls, sleep, client isolation and multicast filtering can hide devices; an empty result does not mean the network has no services. Each round is limited to 15 seconds, 64 candidate addresses and 512 TCP attempts, with at most 16 concurrent connections and 32 attempts per second. Virtual interfaces require explicit selection. IPv6 results are displayed, but creating a proxy from them is disabled pending end-to-end validation.

Under **More options** you can enter extra private IPv4 ranges (up to four, prefix /16 or narrower) for networks the selected interface can route to. They are probed through that interface on the same common ports. With extra ranges configured a round runs for up to 45 seconds and checks at most 256 extra addresses; public ranges and IPv6 ranges are rejected.

Choose **Create proxy** on a service and select an frpc instance. Its actual LAN address and port open in a new proxy draft; confirm the remote port or domain and save explicitly. Discovery never saves or starts a proxy automatically. The former local-port picker has been removed; manual target address and port entry remains available in Proxy Management.

## Resource usage

The sidebar reports the combined CPU and resident memory of Frpc-Desktop and its descendant processes, including frpc and cloudflared instances started by the app. Values refresh every three seconds. CPU usage is normalized to total machine capacity (0–100%); memory is the sum of process resident memory, so shared pages may be counted more than once. On macOS, WebKit helper processes hosted by system services are outside this process tree and are not included.

## Common Issues

### Upgrading from 1.x

Version 2.0 is rebuilt on Tauri and upgrades the 1.x Electron app in place. Your server settings, proxies, desktop settings, and downloaded frpc versions are kept automatically; data still stored in the older NeDB format (1.2.6 and earlier) is imported on first launch and the original files are kept as `*.bak`.

Multi-instance support migrates your existing single server into a default instance (`id = "1"`) that cannot be deleted. All existing proxies belong to it, so nothing changes unless you create additional instances.

### Using Cloudflare Tunnel

1. In the Cloudflare dashboard, go to Zero Trust → Networks → Tunnels, create a tunnel with the "cloudflared" connector, and add its public hostnames there.
2. In Frpc-Desktop, open Instances → New Instance → Cloudflare Tunnel, then paste the token (or the whole install command shown in the dashboard) into the instance config.
3. Download cloudflared on the Download page (switch to "Cloudflare Tunnel"), or pick a locally installed binary. If no version is selected, a cloudflared found in `PATH` is used.

The app runs cloudflared with its own minimal config, so your `~/.cloudflared/config.yml` is never used by these instances.

### Mac shows app is damaged

Run command: `sudo xattr -cr Frpc-Desktop.app`

## Milestones

- 2026-12-08: Released v2.1.0 In-app auto-updates, LAN device and service discovery, app lock, OIDC login, Traditional Chinese and Windows build fixes
- 2026-11-17: Released v2.0.3 Custom metadata editor with `[metadatas]` import and export round-trip, exported config attribution, heartbeat import validation and more accurate unsaved-change warnings
- 2026-11-16: Released v2.0.2 Unified instance creation with TOML and link import, tabbed configuration drawers, an independent app log level and a Windows portable build
- 2026-11-13: Released v2.0.1 Redesigned log viewer with level filtering, search and copy, refreshed toast styling and process resource fixes
- 2026-11-11: Released v2.0.0 Rebuilt on Tauri 2, multiple instances, Cloudflare Tunnel, dashboard and dark mode
- 2026-09-04: Released v1.2.7 SQLite storage, pagination and performance improvements
- 2026-05-21: Released v1.2.6 Added download proxy selection
- 2026-03-26: Released v1.2.5 Fixed known bugs
- 2025-09-10: Released v1.2.3 Fixed known bugs, Supports proxy protocol, Optimize performance
- 2025-04-22: Released v1.2.2 Fixed known bugs, Supports HTTP Locations
- 2025-03-25: Released v1.2.1 Fixed known bugs, Supports english
- 2025-03-06: Released v1.2.0 Underlying reconstruction, improved stability
- 2025-01-09: Released v1.1.6
- 2024-12-04: Released v1.1.5 Optimized experience, support modifying webport, solved GitHub rate limit issues, log optimization
- 2024-11-08: Released v1.1.4 Fixed known bugs
- 2024-10-14: Released v1.1.3 Support XTCP protocol, optimized experience
- 2024-09-25: Released v1.1.2 Support HTTP basic auth, subdomains
- 2024-09-07: Released v1.1.0 Support batch ports, single proxy switch control
- 2024-08-24: Released v1.0.9 Support mirror downloads, config import/export
- 2024-08-17: Released v1.0.8 Support STCP proxy
- 2024-08-11: Released v1.0.7
- 2024-08-09: Released v1.0.6
- 2024-08-06: Released v1.0.5
- 2024-08-06: Released v1.0.4 Adapted to support multi-user plugin
- 2024-07-17: Released v1.0.3 Fixed known bugs, added auto-start, added frp version deletion
- 2024-01-29: Released v1.0.2 Added Linux client and proxy mode
- 2023-12-01: Released v1.0.1
- 2023-11-28: Released v1.0

## Community

No advertisements allowed!!!

### Telegram

[https://t.me/+4kziSBL3LxVmYzVl](https://t.me/+4kziSBL3LxVmYzVl)

### WeChat Group

**~~Scan WeChat QR code to join open source project discussion group~~ WeChat group exceeds 200 people, cannot scan code to join. Follow official account to join group**

<img src="screenshots/wechat-qr.png" alt="QR Code" width="200"><img src="screenshots/mp_qr.jpg" alt="Official Account QR Code" width="200">

## Screenshot

![launch](https://github.com/luckjiawei/frpc-desktop/blob/main/screenshots/en/launch.png?raw=true)

![proxys manager](https://github.com/luckjiawei/frpc-desktop/blob/main/screenshots/en/proxy.png?raw=true)

![frp download](https://github.com/luckjiawei/frpc-desktop/blob/main/screenshots/en/download.png?raw=true)

![config](https://github.com/luckjiawei/frpc-desktop/blob/main/screenshots/en/config.png?raw=true)

![logger](https://github.com/luckjiawei/frpc-desktop/blob/main/screenshots/en/logger.png?raw=true)

![about](https://github.com/luckjiawei/frpc-desktop/blob/main/screenshots/en/about.png?raw=true)

## Donate

👉👉👉[Click to donate](https://jwinks.com/donate/)👈👈👈



## Contributors

<a href="https://github.com/luckjiawei/frpc-desktop/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=luckjiawei/frpc-desktop" />
</a>

## License

[MIT](LICENSE)

## Star History

[![Star History Chart](https://api.star-history.com/svg?repos=luckjiawei/frpc-desktop&type=Date)](https://www.star-history.com/#luckjiawei/frpc-desktop&Date)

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
