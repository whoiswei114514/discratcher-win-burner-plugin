# discratcher-win-burner-plugin

<p align="center">
  <a href="README.md">English</a> | <a href="README.zh-CN.md">简体中文</a> | 正體中文
</p>

[![License: GPL-3.0-or-later](https://img.shields.io/badge/License-GPLv3-9045f9.svg)](./LICENSE)

面向 **[Discratcher](https://github.com/whoiswei114514/Discratcher)**（[上游專案](https://github.com/POPCORNBOOM/Discratcher)）的獨立 [Schema v1](https://github.com/whoiswei114514/Discratcher/blob/main/docs/PLUGIN_SPEC.zh-CN.md) `burnBackend` 燒錄／刻錄後端外掛，於 Windows（`x86_64`）提供對齊 ImgBurn 時序與緩衝邏輯的原生 SCSI SPTI DVD-R DAO 刻錄能力，並在使用 CD-R / DVD+R / RW 光碟片時自動無縫回退至 IMAPI2。

## 在 Discratcher 中安裝

於 Windows 開啟 Discratcher 的 **設定 → 外掛（Settings → Plugins）**，填入 GitHub 倉庫位址安裝：

```text
whoiswei114514/discratcher-win-burner-plugin
```

（亦可透過 [`discratcher-mcp-plugin`](https://github.com/whoiswei114514/discratcher-mcp-plugin) 的 `discratcher_install_plugin` 工具一鍵安裝。）

## 核心功能

- **直接 SCSI `MMC-5` DVD-R Disc-At-Once (DAO)**：透過 Windows SPTI（`IOCTL_SCSI_PASS_THROUGH_DIRECT`）直接向光碟機下發刻錄指令。
- **對齊 ImgBurn 的刻錄流程**：
  - 刻錄控制代碼獨占鎖定磁碟區（`FSCTL_LOCK_VOLUME` / 卸載掛載點）。
  - `SET STREAMING` / `SET CD SPEED` 寫入倍速設定、`WRITE PARAMETERS` `0x05` 模式頁（清除 `Test Write` 位元）、`SEND CUE SHEET` / `RESERVE TRACK`。
  - 採用 `READ BUFFER CAPACITY`（`0x5C`）緩衝門控、`2,295,104` 磁區上限保護，以及 64 KiB（32 磁區）無緩衝記憶體對齊傳輸。
- **IMAPI2 無縫回退**：針對 CD-R、DVD+R、DVD-RW 與 DVD+RW 自動使用 Windows IMAPI2 刻錄，已寫入的 RW 光碟會在刻錄前先執行快速抹除。
- **光碟機即時探測與協作取消**：提供 `重新整理探測光碟機（List Optical Drives (Fresh)）` 自訂動作，並支援透過標準輸入 `"cancel"` 安全終止刻錄。

## MCP 自聲明

本外掛遵循 [Discratcher PLUGIN_SPEC](https://github.com/whoiswei114514/Discratcher/blob/main/docs/PLUGIN_SPEC.zh-CN.md)，於 `discratcher-plugin.json` 中自聲明刻錄後端說明、`burnBackend` 參數與 `win_burner_list_drives` 工具，供 `discratcher-mcp-plugin` 零合併自動發現。

## 開源授權

採用 `GPL-3.0-or-later` 授權條款（與 Discratcher 主程式一致），詳見 [LICENSE](./LICENSE)。
