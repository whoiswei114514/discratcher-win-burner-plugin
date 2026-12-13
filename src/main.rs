use discratcher_win_burner::drive;
use serde::Serialize;
use std::env;
use std::io::{self, BufRead, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

#[derive(Debug, PartialEq, Eq)]
enum Command {
    Status,
    Drives,
    Erase {
        drive: String,
    },
    Burn {
        drive: String,
        iso: String,
        speed: u8,
        verify: bool,
    },
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct StatusOutput {
    ok: bool,
    ready: bool,
    addon_installed: bool,
    detail: String,
    detail_zh: String,
    summary: String,
    version: &'static str,
    platform: &'static str,
    features: &'static [&'static str],
}

#[derive(Serialize)]
struct ProgressEvent<'a> {
    #[serde(rename = "type")]
    kind: &'static str,
    fraction: f64,
    message: &'a str,
}

fn emit_progress(fraction: f64, message: &str) {
    let ev = ProgressEvent {
        kind: "progress",
        fraction,
        message,
    };
    if let Ok(line) = serde_json::to_string(&ev) {
        let mut out = io::stdout().lock();
        let _ = writeln!(out, "{line}");
        let _ = out.flush();
    }
}

fn parse_args(args: &[String]) -> Result<Command, String> {
    let sub = args.get(1).map(|s| s.as_str()).unwrap_or("status");
    match sub {
        "status" => Ok(Command::Status),
        "drives" => Ok(Command::Drives),
        "erase" => {
            let mut drive_id = None;
            let mut i = 2;
            while i < args.len() {
                if args[i] == "--drive" {
                    i += 1;
                    drive_id = args.get(i).cloned();
                } else {
                    return Err(format!("unknown argument for erase: {}", args[i]));
                }
                i += 1;
            }
            let drive = drive_id.filter(|s| !s.is_empty()).ok_or("missing --drive")?;
            Ok(Command::Erase { drive })
        }
        "burn" => {
            let mut drive_id = None;
            let mut iso_path = None;
            let mut speed: u8 = 0;
            let mut verify = false;
            let mut i = 2;
            while i < args.len() {
                match args[i].as_str() {
                    "--drive" => {
                        i += 1;
                        drive_id = args.get(i).cloned();
                    }
                    "--iso" => {
                        i += 1;
                        iso_path = args.get(i).cloned();
                    }
                    "--speed" => {
                        i += 1;
                        let val = args.get(i).ok_or("missing value for --speed")?;
                        speed = val
                            .parse::<u8>()
                            .map_err(|_| format!("invalid --speed: {val}"))?;
                    }
                    "--verify" => {
                        verify = true;
                    }
                    other => return Err(format!("unknown argument for burn: {other}")),
                }
                i += 1;
            }
            let drive = drive_id.filter(|s| !s.is_empty()).ok_or("missing --drive")?;
            let iso = iso_path.filter(|s| !s.is_empty()).ok_or("missing --iso")?;
            Ok(Command::Burn {
                drive,
                iso,
                speed,
                verify,
            })
        }
        other => Err(format!("unknown subcommand: {other}")),
    }
}

fn spawn_cancel_listener(cancel: Arc<AtomicBool>) {
    std::thread::spawn(move || {
        let stdin = io::stdin();
        for line in stdin.lock().lines().map_while(Result::ok) {
            let trimmed = line.trim();
            if trimmed.eq_ignore_ascii_case("cancel") || trimmed.contains("\"cancel\"") {
                cancel.store(true, Ordering::Relaxed);
                break;
            }
        }
    });
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let cmd = match parse_args(&args) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2);
        }
    };

    match cmd {
        Command::Status => {
            let ready = cfg!(target_os = "windows");
            let msg = if ready {
                "Windows Native SCSI SPTI Burner (ImgBurn-parity DVD-R DAO + IMAPI2 fallback)"
            } else {
                "discratcher-win-burner only runs on Windows"
            };
            let out = StatusOutput {
                ok: ready,
                ready,
                addon_installed: ready,
                detail: msg.into(),
                detail_zh: if ready {
                    "Windows 原生 SCSI SPTI 刻录后端就绪（DVD-R DAO + IMAPI2 回退）".into()
                } else {
                    "仅支持在 Windows 上运行".into()
                },
                summary: msg.into(),
                version: env!("CARGO_PKG_VERSION"),
                platform: std::env::consts::OS,
                features: &[
                    "scsi-spti-dvdr-dao",
                    "write-speed-verification",
                    "test-write-clear",
                    "64kb-spti-transfer",
                    "imapi2-fallback",
                ],
            };
            println!("{}", serde_json::to_string(&out).unwrap());
        }
        Command::Drives => {
            let drives = drive::list_drives_fresh();
            println!("{}", serde_json::to_string(&serde_json::json!({ "drives": drives })).unwrap());
        }
        Command::Erase { drive: drive_id } => {
            let cancel = Arc::new(AtomicBool::new(false));
            spawn_cancel_listener(cancel.clone());
            let res = drive::erase(&drive_id, &cancel, &mut |p| {
                emit_progress((p.percent.unwrap_or(0.0) / 100.0).clamp(0.0, 1.0), &p.message);
            });
            if let Err(e) = res {
                eprintln!("{e}");
                std::process::exit(1);
            }
            println!("{{\"type\":\"done\",\"ok\":true}}");
        }
        Command::Burn {
            drive: drive_id,
            iso,
            speed,
            verify,
        } => {
            #[cfg(target_os = "windows")]
            {
                let cancel = Arc::new(AtomicBool::new(false));
                spawn_cancel_listener(cancel.clone());

                // Quick-erase written RW media before burning if needed.
                let drives = drive::list_drives_fresh();
                if let Some(info) = drives.iter().find(|d| d.id == drive_id) {
                    if info.disc == drive::DiscUse::Erasable {
                        emit_progress(0.0, "正在快速擦除可重写光盘…");
                        if let Err(e) = drive::windows::erase(&drive_id) {
                            eprintln!("{e}");
                            std::process::exit(1);
                        }
                    }
                }

                let res = drive::windows::burn(&drive_id, &iso, speed, verify, cancel, |pct, msg| {
                    emit_progress((pct / 100.0).clamp(0.0, 1.0), msg);
                });
                if let Err(e) = res {
                    eprintln!("{e}");
                    std::process::exit(1);
                }
                println!("{{\"type\":\"done\",\"ok\":true}}");
            }
            #[cfg(not(target_os = "windows"))]
            {
                let _ = (drive_id, iso, speed, verify);
                eprintln!("discratcher-win-burner only runs on Windows");
                std::process::exit(1);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(items: &[&str]) -> Vec<String> {
        items.iter().map(|x| (*x).to_string()).collect()
    }

    #[test]
    fn parses_status_default_and_explicit() {
        assert_eq!(parse_args(&s(&["bin"])).unwrap(), Command::Status);
        assert_eq!(parse_args(&s(&["bin", "status"])).unwrap(), Command::Status);
    }

    #[test]
    fn parses_burn_command_with_flags() {
        let cmd = parse_args(&s(&[
            "bin",
            "burn",
            "--drive",
            r"\\.\CdRom0",
            "--iso",
            "C:\\temp\\out.iso",
            "--speed",
            "4",
            "--verify",
        ]))
        .unwrap();
        assert_eq!(
            cmd,
            Command::Burn {
                drive: r"\\.\CdRom0".into(),
                iso: "C:\\temp\\out.iso".into(),
                speed: 4,
                verify: true,
            }
        );
    }

    #[test]
    fn rejects_missing_burn_args() {
        assert!(parse_args(&s(&["bin", "burn", "--drive", "D:"])).is_err());
        assert!(parse_args(&s(&["bin", "burn", "--iso", "a.iso"])).is_err());
        assert!(parse_args(&s(&["bin", "burn", "--drive", "D:", "--iso", "a.iso", "--speed", "abc"])).is_err());
    }

    #[test]
    fn parses_erase_command() {
        assert_eq!(
            parse_args(&s(&["bin", "erase", "--drive", "D:"])).unwrap(),
            Command::Erase { drive: "D:".into() }
        );
    }
}
