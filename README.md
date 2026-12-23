# discratcher-win-burner-plugin

<p align="center">
  English | <a href="README.zh-CN.md">简体中文</a> | <a href="README.zh-TW.md">正體中文</a>
</p>

[![License: GPL-3.0-or-later](https://img.shields.io/badge/License-GPLv3-9045f9.svg)](./LICENSE)

Standalone [Schema v1](https://github.com/whoiswei114514/Discratcher/blob/main/docs/PLUGIN_SPEC.md) `burnBackend` plugin for **[Discratcher](https://github.com/whoiswei114514/Discratcher)** ([Upstream](https://github.com/POPCORNBOOM/Discratcher)), providing Windows (`x86_64`) Native SCSI SPTI DVD-R Disc-At-Once (DAO) burning with ImgBurn-parity timing, volume locking, `0x5C` buffer gating, and automatic IMAPI2 fallback for CD-R / DVD+R / RW media.

## Install in Discratcher

Open **Settings → Plugins** in Discratcher on Windows and install from GitHub:

```text
whoiswei114514/discratcher-win-burner-plugin
```

(Or install via the [`discratcher-mcp-plugin`](https://github.com/whoiswei114514/discratcher-mcp-plugin) tool `discratcher_install_plugin`.)

## Features

- **Direct SCSI `MMC-5` DVD-R Disc-At-Once (DAO)**: Burns directly via Windows SPTI (`IOCTL_SCSI_PASS_THROUGH_DIRECT`).
- **ImgBurn-Parity Write Pipeline**:
  - Exclusive volume locking on the burn handle (`FSCTL_LOCK_VOLUME` / dismount).
  - `SET STREAMING` / `SET CD SPEED` speed matching, `WRITE PARAMETERS` mode page `0x05` (`Test Write = 0`), and `SEND CUE SHEET` / `RESERVE TRACK`.
  - `READ BUFFER CAPACITY` (`0x5C`) pacing, `2,295,104` sector cap enforcement, and 64 KiB (32-sector) unbuffered aligned transfers.
- **Seamless IMAPI2 Fallback**: Automatically handles CD-R, DVD+R, DVD-RW, and DVD+RW media via Windows IMAPI2, including quick-erase for written RW discs.
- **Drive Probe & Cooperative Cancellation**: Provides the `List Optical Drives (Fresh)` custom action and supports clean cancellation via `stdin` `"cancel"`.

## MCP Self-Declaration

This plugin self-declares its burn-backend description extension, `burnBackend` parameters, and `win_burner_list_drives` tool inside `discratcher-plugin.json` per [Discratcher PLUGIN_SPEC](https://github.com/whoiswei114514/Discratcher/blob/main/docs/PLUGIN_SPEC.md#d-mcp-declarative-mcp-support--zero-merge-extension-contract).

## License

`GPL-3.0-or-later` (same as Discratcher) — see [LICENSE](./LICENSE).
