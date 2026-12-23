//! เซิร์ฟเวอร์ไฟล์สำหรับเปิดดูในเครื่องเท่านั้น ทำงานเหมือน GitHub Pages: ไม่พบไฟล์จะส่ง 404.html

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

/// แปลง path ใน URL เป็นไฟล์ใต้ `root` คืน None ถ้าอยู่นอก `base` หรือพยายามออกนอกโฟลเดอร์
pub fn resolve(root: &Path, base: &str, url: &str) -> Option<PathBuf> {
    let path = decode(url.split(['?', '#']).next()?)?;
    let rest = path.strip_prefix(base)?;
    let rel = Path::new(rest);
    if rest.contains(['\\', ':', '\0']) || !rel.components().all(|c| matches!(c, Component::Normal(_))) {
        return None;
    }
    let file = root.join(rel);
    if rest.is_empty() || rest.ends_with('/') { Some(file.join("index.html")) } else { Some(file) }
}

fn decode(s: &str) -> Option<String> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' {
            out.push(u8::from_str_radix(s.get(i + 1..i + 3)?, 16).ok()?);
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

pub fn mime(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("wasm") => "application/wasm",
        Some("webp") => "image/webp",
        Some("jpg") => "image/jpeg",
        Some("png") => "image/png",
        Some("webmanifest") => "application/manifest+json",
        Some("woff2") => "font/woff2",
        Some("xml") => "application/xml",
        Some("txt") => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

pub fn run(root: PathBuf, base: String, port: u16) -> Result<(), String> {
    let listener = TcpListener::bind(("127.0.0.1", port)).map_err(|e| format!("เปิดพอร์ต {port} ไม่ได้: {e}"))?;
    println!("เปิดเบราว์เซอร์ไปที่ http://127.0.0.1:{port}{base}");
    println!("กด Ctrl+C เพื่อหยุด");
    let shared = Arc::new((root, base));
    for stream in listener.incoming().flatten() {
        let shared = shared.clone();
        std::thread::spawn(move || {
            let _ = handle(stream, &shared.0, &shared.1);
        });
    }
    Ok(())
}

fn handle(mut stream: TcpStream, root: &Path, base: &str) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(10)))?;
    let mut lines = BufReader::new(stream.try_clone()?.take(16 * 1024));
    let mut first = String::new();
    lines.read_line(&mut first)?;
    loop {
        let mut l = String::new();
        if lines.read_line(&mut l)? == 0 || l.trim().is_empty() {
            break;
        }
    }
    let mut parts = first.split_whitespace();
    let (method, url) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""));
    if method != "GET" && method != "HEAD" {
        return stream.write_all(b"HTTP/1.1 405 Method Not Allowed\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
    }
    let found = resolve(root, base, url).filter(|p| p.is_file());
    let (status, file) = match found {
        Some(p) => ("200 OK", p),
        None => ("404 Not Found", root.join("404.html")),
    };
    let body = std::fs::read(&file).unwrap_or_default();
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n",
        mime(&file),
        body.len()
    )?;
    if method == "GET" { stream.write_all(&body) } else { Ok(()) }
}
