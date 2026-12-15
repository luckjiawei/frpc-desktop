---
name: Bug report
about: Create a report to help us improve
title: ''
labels: ''
assignees: ''

---

**🖥️ 操作系统**
<!-- 例如：Windows 11 23H2 / macOS 15.2 (Apple Silicon) / Ubuntu 24.04 -->

**🔖 Frpc-Desktop 版本号**
<!-- 可在「设置 → 关于」中查看 -->

**🤔 问题描述**
<!-- 发生了什么、期望的结果是什么、如何复现 -->

**🩺 诊断报告（推荐）**

> 复现问题后，打开 **设置 → 诊断与日志 → 导出诊断报告**：
>
> 1. 选择出问题的实例；不确定时选择「全部实例」。
> 2. 日志范围默认最近 24 小时，问题出现较早时可选最近 7 天。
> 3. 默认开启「严格隐私模式」，IP 地址和域名会被哈希处理；如果问题与连接、超时有关，可关闭该模式以保留服务地址和端口。
> 4. 导出完成后，把下载目录中的 `frpc-desktop-diagnostics-*.zip` 直接拖到此处上传。
>
> 报告只保存在本机，不会自动上传。上传前请打开 ZIP 确认内容可以公开。
> 若应用无法启动、或版本低于 v2.2.0，请改为在「日志」一节手动附上日志文件。

**🖼️ 错误截图**
<!-- 截图或录屏可直接粘贴到这里 -->

**🔊 日志（无法导出诊断报告时填写）**

日志目录（包含 `main.log`、`frpc.log` 及各实例的 `tunnels/<id>/` 子目录）：

- Windows: `%APPDATA%\Frpc-Desktop\log\`
- MacOS: `~/Library/Application Support/Frpc-Desktop/log/`
- Linux: `~/.config/Frpc-Desktop/log/`（或 `$XDG_CONFIG_HOME/Frpc-Desktop/log/`）
