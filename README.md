# discratcher-win-burner-plugin

Official-style external Schema v1 plugin for **Discratcher** providing Windows Native SCSI SPTI DVD-R DAO burning with ImgBurn-parity timing, speed verification, `Test Write` bit clearing, and 64 KiB SPTI transfers (falling back to IMAPI2 for CD-R / DVD+R / RW media).

## Install in Discratcher

Open **Settings → Plugins** in Discratcher and install from GitHub:

```
whoiswei114514/discratcher-win-burner-plugin
```

(Or install via the `discratcher-mcp-plugin` tool `discratcher_install_plugin`.)

## Features

- Direct SCSI `MMC-5` DVD-R Disc-At-Once (DAO) via Windows SPTI (`IOCTL_SCSI_PASS_THROUGH_DIRECT`).
- ImgBurn-parity `SET STREAMING` / `SET CD SPEED`, `WRITE PARAMETERS` page `0x05` (`Test Write = 0`), `SEND CUE SHEET` / `RESERVE TRACK`, and 64 KiB (32 sectors) unbuffered aligned write transfers.
- Seamless fallback to Windows IMAPI2 for CD-R, DVD+R, DVD-RW, and DVD+RW media.
- Quick-erase support before burning written RW discs.
- Cooperative cancellation via `stdin` `"cancel"` message.

## License

GPL-3.0-or-later (same as Discratcher).
