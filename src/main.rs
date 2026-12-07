//! SigmaOS-compositor — compositor component CLI.
//!
//!   config show|save [--file PATH] [--debug] [--log-level L]
//!   init | start | stop | status

use compositor::{Compositor, Config};
use std::path::PathBuf;
use std::process::ExitCode;

fn default_config() -> PathBuf {
    std::env::var("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".config")
        })
        .join("sigmaos/compositor.json")
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut cfg_path = default_config();
    let mut rest = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--config" | "--file" if i + 1 < args.len() => {
                cfg_path = PathBuf::from(&args[i + 1]);
                i += 2;
            }
            a => {
                rest.push(a.to_string());
                i += 1;
            }
        }
    }
    if rest.is_empty() {
        eprintln!("usage: compositor config|init|start|stop|status ...");
        return ExitCode::from(2);
    }
    let fail = |e: String| {
        eprintln!("error: {e}");
        ExitCode::FAILURE
    };
    match rest[0].as_str() {
        "config" => {
            let mut cfg = std::fs::read_to_string(&cfg_path)
                .ok()
                .and_then(|d| serde_json::from_str::<Config>(&d).ok())
                .unwrap_or_default();
            match rest.get(1).map(String::as_str) {
                Some("save") => {
                    for f in &rest[2..] {
                        match f.as_str() {
                            "--debug" => cfg.debug = true,
                            "--no-debug" => cfg.debug = false,
                            _ => {}
                        }
                    }
                    if let Some(v) = rest
                        .iter()
                        .position(|a| a == "--log-level")
                        .and_then(|p| rest.get(p + 1))
                    {
                        cfg.log_level = v.clone();
                    }
                    if let Some(p) = cfg_path.parent() {
                        let _ = std::fs::create_dir_all(p);
                    }
                    match serde_json::to_string_pretty(&cfg) {
                        Ok(d) => match std::fs::write(&cfg_path, d) {
                            Ok(()) => {
                                println!("saved {}", cfg_path.display());
                                ExitCode::SUCCESS
                            }
                            Err(e) => fail(e.to_string()),
                        },
                        Err(e) => fail(e.to_string()),
                    }
                }
                _ => {
                    println!(
                        "enabled={} debug={} log_level={}",
                        cfg.enabled, cfg.debug, cfg.log_level
                    );
                    println!("config: {}", cfg_path.display());
                    ExitCode::SUCCESS
                }
            }
        }
        "init" | "start" | "stop" | "status" => {
            let cfg = std::fs::read_to_string(&cfg_path)
                .ok()
                .and_then(|d| serde_json::from_str::<Config>(&d).ok())
                .unwrap_or_default();
            let mut c = Compositor::new(cfg);
            let r = match rest[0].as_str() {
                "init" => c.initialize(),
                "start" => c.start(),
                "stop" => c.stop(),
                _ => Ok(()),
            };
            match r {
                Ok(()) => {
                    println!("{} v{} -> {:?}", c.name(), c.version(), c.status());
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e.to_string()),
            }
        }
        _ => {
            eprintln!("unknown command: {}", rest[0]);
            ExitCode::from(2)
        }
    }
}
