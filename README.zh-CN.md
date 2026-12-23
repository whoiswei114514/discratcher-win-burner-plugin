# discratcher-win-burner-plugin

<p align="center">
  <a href="README.md">English</a> | 简体中文 | <a href="README.zh-TW.md">正體中文</a>
</p>

[![License: GPL-3.0-or-later](https://img.shields.io/badge/License-GPLv3-9045f9.svg)](./LICENSE)

面向 **[Discratcher](https://github.com/whoiswei114514/Discratcher)**（[上游仓库](https://github.com/POPCORNBOOM/Discratcher)）的独立 [Schema v1](https://github.com/whoiswei114514/Discratcher/blob/main/docs/PLUGIN_SPEC.zh-CN.md) `burnBackend` 刻录后端插件，在 Windows（`x86_64`）上提供对齐 ImgBurn 时序与缓冲逻辑的原生 SCSI SPTI DVD-R DAO 刻录能力，并在使用 CD-R / DVD+R / RW 盘片时自动无缝回退至 IMAPI2。

## 在 Discratcher 中安装

在 Windows 上打开 Discratcher 的 **设置 → 插件（Settings → Plugins）**，输入 GitHub 仓库安装：

```text
whoiswei114514/discratcher-win-burner-plugin
```

（也可通过 [`discratcher-mcp-plugin`](https://github.com/whoiswei114514/discratcher-mcp-plugin) 的 `discratcher_install_plugin` 工具一键安装。）

## 核心特性

- **直接 SCSI `MMC-5` DVD-R Disc-At-Once (DAO)**：通过 Windows SPTI（`IOCTL_SCSI_PASS_THROUGH_DIRECT`）直接向光驱下发刻录指令。
- **对齐 ImgBurn 的刻录流水线**：
  - 刻录句柄独占锁卷（`FSCTL_LOCK_VOLUME` / 卸载卷挂载）。
  - `SET STREAMING` / `SET CD SPEED` 写速设置、`WRITE PARAMETERS` `0x05` 页（清零 `Test Write` 标志）、`SEND CUE SHEET` / `RESERVE TRACK`。
  - 基于 `READ BUFFER CAPACITY`（`0x5C`）的缓冲门控、`2,295,104` 扇区上限校验，以及 64 KiB（32 扇区）无缓冲内存对齐传输。
- **IMAPI2 无缝回退**：对 CD-R、DVD+R、DVD-RW 与 DVD+RW 自动使用 Windows IMAPI2 刻录，已写入的 RW 盘片会在刻录前先执行快速擦除。
- **光驱刷新探测与协作取消**：提供 `刷新探测光驱（List Optical Drives (Fresh)）` 自定义动作，并支持通过标准输入 `"cancel"` 安全中止刻录。

## MCP 自声明

本插件遵循 [Discratcher PLUGIN_SPEC](https://github.com/whoiswei114514/Discratcher/blob/main/docs/PLUGIN_SPEC.zh-CN.md)，在 `discratcher-plugin.json` 中自声明刻录后端说明、`burnBackend` 参数与 `win_burner_list_drives` 工具，供 `discratcher-mcp-plugin` 零合并自动发现。

## 开源许可

采用 `GPL-3.0-or-later` 许可（与 Discratcher 主程序一致），详见 [LICENSE](./LICENSE)。
