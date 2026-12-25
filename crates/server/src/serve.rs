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
        Some("mp4") => "video/mp4",
        Some("webmanifest") => "application/manifest+json",
        Some("woff2") => "font/woff2",
        Some("xml") => "application/xml",
        Some("txt") => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

/// ช่วงไบต์จากหัวข้อ Range (เริ่ม, หลังตัวสุดท้าย) คืน None ถ้าอ่านไม่ออกหรืออยู่นอกไฟล์ ซึ่งแปลว่าส่งทั้งไฟล์
pub fn range(want: &str, len: usize) -> Option<(usize, usize)> {
    let (a, b) = want.strip_prefix("bytes=")?.split_once('-')?;
    let (from, to) = if a.is_empty() {
        (len.saturating_sub(b.parse().ok()?), len)
    } else {
        let last = if b.is_empty() { len } else { b.parse::<usize>().ok()?.saturating_add(1) };
        (a.parse().ok()?, last.min(len))
    };
    (from < to).then_some((from, to))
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
    let mut want = None;
    loop {
        let mut l = String::new();
        if lines.read_line(&mut l)? == 0 || l.trim().is_empty() {
            break;
        }
        if let Some((k, v)) = l.split_once(':')
            && k.eq_ignore_ascii_case("range")
        {
            want = Some(v.trim().to_string());
        }
    }
    let mut parts = first.split_whitespace();
    let (method, url) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""));
    if method != "GET" && method != "HEAD" {
        return stream.write_all(b"HTTP/1.1 405 Method Not Allowed\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
    }
    let found = resolve(root, base, url).filter(|p| p.is_file());
    let (mut status, file) = match found {
        Some(p) => ("200 OK", p),
        None => ("404 Not Found", root.join("404.html")),
    };
    let body = std::fs::read(&file).unwrap_or_default();
    // วิดีโอขอทีละช่วงเพื่อเลื่อนไปมาหรือเล่นซ้ำ
    let part = want.filter(|_| status == "200 OK").and_then(|w| range(&w, body.len()));
    let (from, to) = part.unwrap_or((0, body.len()));
    let mut extra = String::new();
    if part.is_some() {
        status = "206 Partial Content";
        extra = format!("Content-Range: bytes {from}-{}/{}\r\n", to - 1, body.len());
    }
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {}\r\nContent-Length: {}\r\nAccept-Ranges: bytes\r\n{extra}Cache-Control: no-cache\r\nConnection: close\r\n\r\n",
        mime(&file),
        to - from
    )?;
    if method == "GET" { stream.write_all(&body[from..to]) } else { Ok(()) }
}
