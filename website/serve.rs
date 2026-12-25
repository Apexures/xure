//! Zero-dependency pure Rust static server for the Xure Notch showcase website.
//! Compile & run in under 1 second (no external crates required):
//!   rustc -C opt-level=z -C lto=yes -C strip=symbols -C panic=abort serve.rs -o xure-web.exe
//!   .\xure-web.exe 4173
//! Then open http://127.0.0.1:4173

use std::env;
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};
use std::thread;

fn content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" => "application/javascript; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "ico" => "image/x-icon",
        "md" => "text/markdown; charset=utf-8",
        "exe" => "application/octet-stream",
        _ => "application/octet-stream",
    }
}

fn is_single_normal(rel: &str) -> bool {
    let mut comps = Path::new(rel).components();
    matches!(comps.next(), Some(Component::Normal(_))) && comps.next().is_none()
}

fn sanitize_path(root: &Path, req_path: &str) -> Option<(PathBuf, bool)> {
    let clean = req_path.split('?').next().unwrap_or("/");
    if clean == "/Xure.exe" || clean == "/../Xure.exe" {
        return root.parent().map(|p| (p.join("Xure.exe"), false));
    }
    if clean == "/README.md" || clean == "/../README.md" {
        return root.parent().map(|p| (p.join("README.md"), false));
    }
    if let Some(name) = clean.strip_prefix("/screenshots/") {
        if is_single_normal(name) && name.ends_with(".png") {
            return root
                .parent()
                .map(|p| (p.join("assets").join("screenshots").join(name), true));
        }
        return None;
    }

    let rel = if clean == "/" {
        "index.html"
    } else {
        clean.trim_start_matches('/')
    };
    let mut resolved = root.to_path_buf();
    for comp in Path::new(rel).components() {
        match comp {
            Component::Normal(part) => resolved.push(part),
            _ => return None,
        }
    }
    Some((resolved, false))
}

fn handle_client(mut stream: TcpStream, root: PathBuf) {
    let mut buf = [0u8; 4096];
    let Ok(n) = stream.read(&mut buf) else { return };
    if n == 0 {
        return;
    }
    let req = String::from_utf8_lossy(&buf[..n]);
    let mut parts = req.lines().next().unwrap_or("").split_whitespace();
    let method = parts.next().unwrap_or("");
    let target = parts.next().unwrap_or("/");

    if method != "GET" && method != "HEAD" {
        let _ = stream.write_all(
            b"HTTP/1.1 405 Method Not Allowed\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
        );
        return;
    }

    if let Some((file_path, is_cached_img)) = sanitize_path(&root, target) {
        if let Ok(bytes) = fs::read(&file_path) {
            let cache = if is_cached_img {
                "public, max-age=3600"
            } else {
                "no-cache"
            };
            let header = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: {}\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n",
                content_type(&file_path),
                bytes.len(),
                cache
            );
            let _ = stream.write_all(header.as_bytes());
            if method == "GET" {
                let _ = stream.write_all(&bytes);
            }
            return;
        }
    }

    let body = b"404 Not Found";
    let header = format!(
        "HTTP/1.1 404 Not Found\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(header.as_bytes());
    let _ = stream.write_all(body);
}

fn main() {
    let port = env::args().nth(1).unwrap_or_else(|| "4173".to_string());
    let addr = format!("127.0.0.1:{port}");
    let root = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let listener = TcpListener::bind(&addr).expect("failed to bind TCP port");
    println!("Xure Notch website running at http://{addr}");
    println!("Serving directory: {}", root.display());

    for stream in listener.incoming().flatten() {
        let root_clone = root.clone();
        thread::spawn(move || handle_client(stream, root_clone));
    }
}
