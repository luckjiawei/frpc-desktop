---
name: "Bug report / 问题反馈"
about: "Report a problem to help us improve / 报告问题，帮助我们改进"
title: ''
labels: ''
assignees: ''

---

**🖥️ Operating system / 操作系统**
<!-- e.g. Windows 11 23H2 / macOS 15.2 (Apple Silicon) / Ubuntu 24.04 -->
<!-- 例如：Windows 11 23H2 / macOS 15.2 (Apple Silicon) / Ubuntu 24.04 -->

**🔖 Frpc-Desktop version / 版本号**
<!-- See Settings → About. / 可在「设置 → 关于」中查看。 -->

**🤔 Problem description / 问题描述**
<!-- What happened, what you expected, and how to reproduce it. -->
<!-- 发生了什么、期望的结果是什么、如何复现。 -->

**🩺 Diagnostic report (recommended) / 诊断报告（推荐）**

> After reproducing the issue, open **Settings → Diagnostics & logs → Export report** / 复现问题后，打开 **设置 → 诊断与日志 → 导出诊断报告**：
>
> 1. Select the affected instance, or **All instances** if unsure / 选择出问题的实例；不确定时选择「全部实例」。
> 2. Log range defaults to the last 24 hours; choose the last 7 days for older issues / 日志范围默认最近 24 小时，问题出现较早时可选最近 7 天。
> 3. **Strict privacy mode** is on by default and hashes IP addresses and domain names; turn it off when server addresses and ports are needed for connectivity issues / 默认开启「严格隐私模式」，IP 地址和域名会被哈希处理；如果问题与连接、超时有关，可关闭该模式以保留服务地址和端口。
> 4. Drag `frpc-desktop-diagnostics-*.zip` from your Downloads folder here / 导出完成后，把下载目录中的 `frpc-desktop-diagnostics-*.zip` 直接拖到此处上传。
>
> The report stays on this computer and is never uploaded automatically. Open the ZIP and check that its contents are safe to share before uploading / 报告只保存在本机，不会自动上传。上传前请打开 ZIP 确认内容可以公开。
> If the app cannot start or you are on a version below v2.2.0, attach log files manually under Logs instead / 若应用无法启动、或版本低于 v2.2.0，请改为在「日志」一节手动附上日志文件。

**🖼️ Screenshots / 错误截图**
<!-- Paste screenshots or screen recordings here. / 截图或录屏可直接粘贴到这里。 -->

**🔊 Logs (fill in if diagnostics cannot be exported) / 日志（无法导出诊断报告时填写）**

Log directory (contains `main.log`, `frpc.log` and each instance's `tunnels/<id>/` subdirectory) / 日志目录（包含 `main.log`、`frpc.log` 及各实例的 `tunnels/<id>/` 子目录）：

- Windows: `%APPDATA%\Frpc-Desktop\log\`
- macOS: `~/Library/Application Support/Frpc-Desktop/log/`
- Linux: `~/.config/Frpc-Desktop/log/` (or `$XDG_CONFIG_HOME/Frpc-Desktop/log/`) / （或 `$XDG_CONFIG_HOME/Frpc-Desktop/log/`）
