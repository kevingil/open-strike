//! Static file server for `web/dist`.
//! The asset symlink is followed by the normal file open. `.wasm` is served as
//! `application/wasm`. Run from the repository root.

use std::{
    env,
    fs::File,
    io::{self, Read, Write},
    net::{TcpListener, TcpStream},
    path::{Component, Path, PathBuf},
    thread,
    time::Duration,
};

fn main() {
    let port: u16 = env::var("PORT")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(8080);
    let root = env::var_os("OPEN_STRIKE_WEB_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("web/dist"));
    let listener = TcpListener::bind(("0.0.0.0", port)).expect("bind web server");
    eprintln!("serving {} on 0.0.0.0:{port}", root.display());
    for incoming in listener.incoming() {
        let mut stream = match incoming {
            Ok(stream) => stream,
            Err(error) => {
                eprintln!("accept failed: {error}");
                continue;
            }
        };
        let root = root.clone();
        thread::spawn(move || {
            if let Err(error) = serve(&mut stream, &root) {
                eprintln!("request failed: {error}");
            }
        });
    }
}

fn serve(stream: &mut TcpStream, root: &Path) -> io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(10)))?;
    let mut buf = [0u8; 8192];
    let mut filled = 0;
    let header_end = loop {
        if filled == buf.len() {
            return write_status(stream, 431, "headers too large");
        }
        let n = stream.read(&mut buf[filled..])?;
        if n == 0 {
            return Ok(());
        }
        filled += n;
        if let Some(end) = find_header_end(&buf[..filled]) {
            break end;
        }
    };
    let header = String::from_utf8_lossy(&buf[..header_end]);
    let Some(request) = header.lines().next() else {
        return write_status(stream, 400, "bad request");
    };
    let mut parts = request.split_whitespace();
    let method = parts.next().unwrap_or("");
    let url = parts.next().unwrap_or("/");
    if method != "GET" {
        return write_status(stream, 405, "method not allowed");
    }
    let Some(path) = local_path(root, url) else {
        return write_status(stream, 400, "bad path");
    };
    let file = match File::open(&path) {
        Ok(file) => file,
        Err(_) => return write_status(stream, 404, "not found"),
    };
    let meta = file.metadata()?;
    if meta.is_dir() {
        return write_status(stream, 404, "not found");
    }
    let len = meta.len();
    let mime = mime_of(&path);
    write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Length: {len}\r\nContent-Type: {mime}\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n"
    )?;
    io::copy(&mut &file, stream)?;
    eprintln!("{len}\t{url}");
    Ok(())
}

fn write_status(stream: &mut impl Write, code: u16, reason: &str) -> io::Result<()> {
    let body = reason.as_bytes();
    write!(
        stream,
        "HTTP/1.1 {code} {reason}\r\nContent-Length: {}\r\nContent-Type: text/plain\r\nConnection: close\r\n\r\n",
        body.len()
    )?;
    stream.write_all(body)
}

fn find_header_end(buf: &[u8]) -> Option<usize> {
    buf.windows(4).position(|window| window == b"\r\n\r\n")
}

/// Map a request path onto `root`. `..` and a decoded `..` are rejected.
/// A directory URL serves `index.html`.
fn local_path(root: &Path, url_path: &str) -> Option<PathBuf> {
    let path = url_path.split(['?', '#']).next().unwrap_or("");
    let decoded = percent_decode(path);
    let relative = decoded.trim_start_matches('/');
    let relative = if relative.is_empty() || relative.ends_with('/') {
        format!("{relative}index.html")
    } else {
        relative.to_string()
    };
    let mut out = root.to_path_buf();
    for part in Path::new(&relative).components() {
        match part {
            Component::Normal(name) => out.push(name),
            Component::CurDir => {}
            _ => return None,
        }
    }
    Some(out)
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            if let Some(value) = hex_byte(bytes[index + 1], bytes[index + 2]) {
                out.push(value);
                index += 3;
                continue;
            }
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_byte(high: u8, low: u8) -> Option<u8> {
    Some(hex_nibble(high)? << 4 | hex_nibble(low)?)
}

fn hex_nibble(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn mime_of(path: &Path) -> &'static str {
    match path.extension().and_then(|ext| ext.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "js" => "application/javascript",
        "wasm" => "application/wasm",
        "glb" => "model/gltf-binary",
        "png" => "image/png",
        "wav" => "audio/wav",
        "ttf" => "font/ttf",
        "ron" => "text/plain; charset=utf-8",
        "wgsl" => "text/plain; charset=utf-8",
        "json" => "application/json",
        "css" => "text/css; charset=utf-8",
        "ico" => "image/x-icon",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_paths_stay_inside_the_dist_root() {
        let root = Path::new("web/dist");
        assert_eq!(
            local_path(root, "/").as_deref(),
            Some(Path::new("web/dist/index.html"))
        );
        assert_eq!(
            local_path(root, "/assets/generated/dust2.glb").as_deref(),
            Some(Path::new("web/dist/assets/generated/dust2.glb"))
        );
        assert_eq!(
            local_path(root, "/open-strike_bg.wasm").as_deref(),
            Some(Path::new("web/dist/open-strike_bg.wasm"))
        );
        assert!(local_path(root, "/../Cargo.toml").is_none());
        assert!(local_path(root, "/%2e%2e/%2e%2e/Cargo.toml").is_none());
        assert!(local_path(root, "/assets/../../Cargo.toml").is_none());
    }

    #[test]
    fn wasm_is_not_a_generic_octet_stream() {
        assert_eq!(
            mime_of(Path::new("open-strike_bg.wasm")),
            "application/wasm"
        );
        assert_eq!(mime_of(Path::new("dust2.glb")), "model/gltf-binary");
    }
}
