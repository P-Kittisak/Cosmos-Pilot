use std::path::PathBuf;
use std::process::ExitCode;

/// ใช้: tg-server <โฟลเดอร์เกม> [พอร์ต]
fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let root = PathBuf::from(args.first().map_or("dist", String::as_str));
    let port = args.get(1).and_then(|p| p.parse().ok()).unwrap_or(4187);
    if !root.join("index.html").is_file() {
        eprintln!("ไม่พบตัวเกมใน {}", root.display());
        return ExitCode::FAILURE;
    }
    match tg_server::serve::run(root, "/".into(), port) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
