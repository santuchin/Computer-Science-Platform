//! Entry point for the Data Environment Prototype #0 local server.

use std::path::PathBuf;
use std::sync::{Arc, RwLock};

use csp_core::{read_os_metadata_for_path, Artifact, SourceKind};
use csp_web::server::{serve, AppState};

fn main() {
    let mut host = String::from("127.0.0.1");
    let mut port: u16 = 7878;
    let mut file_path: Option<PathBuf> = None;

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--port" | "-p" => {
                let val = args.next().unwrap_or_else(|| {
                    eprintln!("Error: --port requires a numeric argument");
                    std::process::exit(2);
                });
                port = val.parse::<u16>().unwrap_or_else(|_| {
                    eprintln!("Error: invalid port `{val}`");
                    std::process::exit(2);
                });
            }
            "--host" => {
                host = args.next().unwrap_or_else(|| {
                    eprintln!("Error: --host requires an address");
                    std::process::exit(2);
                });
            }
            "--help" | "-h" => {
                println!("Data Environment — Prototype #0");
                println!("Usage: csp-web [--host 127.0.0.1] [--port 7878] [file_path]");
                return;
            }
            other => {
                file_path = Some(PathBuf::from(other));
            }
        }
    }

    let state = match file_path {
        Some(path) => {
            let bytes = std::fs::read(&path).unwrap_or_else(|err| {
                eprintln!("Error reading `{}`: {err}", path.display());
                std::process::exit(1);
            });
            let metadata = read_os_metadata_for_path(&path).unwrap_or_default();
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("file")
                .to_string();
            let detail = path.display().to_string();
            AppState::new(Artifact::with_metadata(
                name,
                SourceKind::LocalFile(detail),
                bytes,
                metadata,
            ))
        }
        None => AppState::empty(),
    };

    let addr = format!("{host}:{port}");
    println!("Data Environment — Prototype #0");
    println!("Open in your browser: http://{addr}");
    println!("Press Ctrl+C to stop.");

    if let Err(err) = serve(&addr, Arc::new(RwLock::new(state))) {
        eprintln!("Server error on {addr}: {err}");
        std::process::exit(1);
    }
}
