//! Direct Console Sender: HTTP Range server (DBI/Tinfoil/Awoo), FBI QR SVG generator, LAN FTP upload.
use std::io::{Read, Seek, SeekFrom, Write};
use std::net::{IpAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use anyhow::{anyhow, Result};
use qrcode::render::svg;
use qrcode::QrCode;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct ConsoleFile {
    pub index: usize,
    pub name: String,
    pub path: String,
    pub size: u64,
    pub url: String,
}

#[derive(Default)]
pub struct ConsoleSenderState {
    pub running: bool,
    pub port: u16,
    pub local_ip: String,
    pub files: Vec<ConsoleFile>,
    pub stop_tx: Option<tokio::sync::oneshot::Sender<()>>,
}

pub fn local_lan_ip() -> String {
    local_ip_address::local_ip()
        .map(|ip: IpAddr| ip.to_string())
        .unwrap_or_else(|_| "127.0.0.1".to_string())
}

pub fn generate_qr_svg(content: &str) -> Result<String> {
    let code = QrCode::new(content.as_bytes()).map_err(|e| anyhow!("QR error: {e:?}"))?;
    Ok(code
        .render::<svg::Color>()
        .min_dimensions(220, 220)
        .dark_color(svg::Color("#000000"))
        .light_color(svg::Color("#ffffff"))
        .build())
}

pub fn start_http_sender(
    state: Arc<Mutex<ConsoleSenderState>>,
    file_paths: Vec<PathBuf>,
    preferred_port: u16,
) -> Result<(u16, String, Vec<ConsoleFile>)> {
    let ip = local_lan_ip();
    let listener = std::net::TcpListener::bind(("0.0.0.0", preferred_port))
        .or_else(|_| std::net::TcpListener::bind(("0.0.0.0", 0)))?;
    listener.set_nonblocking(true)?;
    let port = listener.local_addr()?.port();

    let files: Vec<ConsoleFile> = file_paths
        .into_iter()
        .enumerate()
        .filter_map(|(i, p)| {
            let sz = std::fs::metadata(&p).ok()?.len();
            let name = p.file_name()?.to_string_lossy().to_string();
            let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("nsp");
            Some(ConsoleFile {
                index: i,
                name,
                path: p.to_string_lossy().to_string(),
                size: sz,
                url: format!("http://{ip}:{port}/dl/{i}.{ext}"),
            })
        })
        .collect();

    let (stop_tx, stop_rx) = tokio::sync::oneshot::channel();
    {
        let mut guard = state.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(old_tx) = guard.stop_tx.take() {
            let _ = old_tx.send(());
        }
        guard.running = true;
        guard.port = port;
        guard.local_ip = ip.clone();
        guard.files = files.clone();
        guard.stop_tx = Some(stop_tx);
    }

    let served = files.clone();
    tokio::spawn(async move {
        let Ok(async_listener) = tokio::net::TcpListener::from_std(listener) else { return; };
        let app = axum::Router::new()
            .route("/", axum::routing::get({
                let list = served.clone();
                move || async move {
                    let entries: Vec<_> = list.iter().map(|f| serde_json::json!({"url": f.url, "size": f.size})).collect();
                    axum::Json(serde_json::json!({"files": entries, "success": "STORM SWITCH BOX"}))
                }
            }))
            .route("/index.tfl", axum::routing::get({
                let list = served.clone();
                move || async move {
                    let entries: Vec<_> = list.iter().map(|f| serde_json::json!({"url": f.url, "size": f.size})).collect();
                    axum::Json(serde_json::json!({"files": entries}))
                }
            }))
            .route("/dl/{file}", axum::routing::get({
                let list = served.clone();
                move |axum::extract::Path(file): axum::extract::Path<String>, headers: axum::http::HeaderMap| async move {
                    let idx_str = file.split('.').next().unwrap_or("0");
                    let idx = idx_str.parse::<usize>().unwrap_or(usize::MAX);
                    let Some(cf) = list.get(idx).cloned() else {
                        return axum::response::Response::builder()
                            .status(axum::http::StatusCode::NOT_FOUND)
                            .body(axum::body::Body::empty())
                            .unwrap_or_else(|_| axum::response::IntoResponse::into_response(axum::http::StatusCode::INTERNAL_SERVER_ERROR));
                    };
                    tokio::task::spawn_blocking(move || {
                        serve_range_file(Path::new(&cf.path), &cf.name, &headers)
                    })
                    .await
                    .unwrap_or_else(|_| axum::response::IntoResponse::into_response(axum::http::StatusCode::INTERNAL_SERVER_ERROR))
                }
            }));

        let _ = axum::serve(async_listener, app)
            .with_graceful_shutdown(async move { let _ = stop_rx.await; })
            .await;
    });

    Ok((port, ip, files))
}

fn serve_range_file(
    path: &Path,
    name: &str,
    headers: &axum::http::HeaderMap,
) -> axum::response::Response {
    use axum::http::{header, StatusCode};
    use axum::response::IntoResponse;
    let Ok(mut f) = std::fs::File::open(path) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let total = f.metadata().map(|m| m.len()).unwrap_or(0);
    let range_hdr = headers.get(header::RANGE).and_then(|v| v.to_str().ok()).unwrap_or("");

    let (start, end, is_partial) = if let Some(spec) = range_hdr.strip_prefix("bytes=") {
        let mut parts = spec.split('-');
        let s = parts.next().and_then(|x| x.parse::<u64>().ok()).unwrap_or(0);
        let e = parts.next().and_then(|x| if x.is_empty() { None } else { x.parse::<u64>().ok() }).unwrap_or(total.saturating_sub(1)).min(total.saturating_sub(1));
        if s >= total || s > e {
            return axum::response::Response::builder()
                .status(StatusCode::RANGE_NOT_SATISFIABLE)
                .header(header::CONTENT_RANGE, format!("bytes */{total}"))
                .body(axum::body::Body::empty())
                .unwrap_or_else(|_| StatusCode::RANGE_NOT_SATISFIABLE.into_response());
        }
        (s, e, true)
    } else {
        (0, total.saturating_sub(1), false)
    };

    let len = (end - start + 1).min(8 * 1024 * 1024); // cap chunk response at 8 MiB per request for smooth memory
    let mut buf = vec![0u8; len as usize];
    let _ = f.seek(SeekFrom::Start(start));
    let n = f.read(&mut buf).unwrap_or(0);
    buf.truncate(n);
    let actual_end = start + n.saturating_sub(1) as u64;

    let safe_name: String = name.chars().filter(|c| !matches!(c, '"' | '\r' | '\n' | '\\')).collect();
    let mut b = axum::response::Response::builder()
        .status(if is_partial { StatusCode::PARTIAL_CONTENT } else { StatusCode::OK })
        .header(header::ACCEPT_RANGES, "bytes")
        .header(header::CONTENT_TYPE, "application/octet-stream")
        .header(header::CONTENT_LENGTH, n.to_string())
        .header(header::CONTENT_DISPOSITION, format!("attachment; filename=\"{safe_name}\""));
    if is_partial {
        b = b.header(header::CONTENT_RANGE, format!("bytes {start}-{actual_end}/{total}"));
    }
    b.body(axum::body::Body::from(buf)).unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

pub fn ftp_upload_file(host: &str, port: u16, remote_path: &str, local_path: &Path) -> Result<()> {
    if remote_path.contains(['\r', '\n']) {
        return Err(anyhow!("Invalid FTP remote path (CRLF rejected)"));
    }
    let mut ctrl = TcpStream::connect((host, port))?;
    let mut rbuf = [0u8; 1024];
    let _ = ctrl.read(&mut rbuf)?;
    let send_cmd = |s: &mut TcpStream, cmd: &str| -> Result<String> {
        s.write_all(format!("{cmd}\r\n").as_bytes())?;
        let mut b = [0u8; 1024];
        let n = s.read(&mut b)?;
        Ok(String::from_utf8_lossy(&b[..n]).to_string())
    };
    let _ = send_cmd(&mut ctrl, "USER anonymous")?;
    let _ = send_cmd(&mut ctrl, "PASS storm@switch")?;
    let _ = send_cmd(&mut ctrl, "TYPE I")?;
    let pasv = send_cmd(&mut ctrl, "PASV")?;
    let nums_str = pasv.split('(').nth(1).and_then(|s| s.split(')').next()).ok_or_else(|| anyhow!("Invalid PASV reply"))?;
    let nums: Vec<u16> = nums_str.split(',').filter_map(|x| x.trim().parse().ok()).collect();
    if nums.len() != 6 { return Err(anyhow!("Invalid PASV tuple")); }
    let data_port = nums[4] * 256 + nums[5];
    let mut data_conn = TcpStream::connect((host, data_port))?;
    let _ = send_cmd(&mut ctrl, &format!("STOR {remote_path}"))?;
    let mut f = std::fs::File::open(local_path)?;
    std::io::copy(&mut f, &mut data_conn)?;
    drop(data_conn);
    let _ = send_cmd(&mut ctrl, "QUIT");
    Ok(())
}

pub fn scan_lan_consoles() -> Vec<serde_json::Value> {
    use rayon::prelude::*;
    use std::net::{SocketAddr, ToSocketAddrs};
    use std::time::Duration;
    let ip = local_lan_ip();
    let octets: Vec<&str> = ip.split('.').collect();
    if octets.len() != 4 {
        return Vec::new();
    }
    let prefix = format!("{}.{}.{}", octets[0], octets[1], octets[2]);
    let candidates: Vec<(String, u16, &'static str)> = (1u8..=254)
        .flat_map(|i| {
            let host = format!("{prefix}.{i}");
            vec![(host.clone(), 5000u16, "Switch FTP"), (host, 21u16, "3DS/Switch FTP")]
        })
        .collect();
    candidates
        .into_par_iter()
        .filter_map(|(host, port, label)| {
            let addr: SocketAddr = (host.as_str(), port).to_socket_addrs().ok()?.next()?;
            TcpStream::connect_timeout(&addr, Duration::from_millis(180)).ok()?;
            Some(serde_json::json!({ "host": host, "port": port, "label": label }))
        })
        .collect()
}

/// Copies an NSP/NSZ/XCI/XCZ file to a connected Nintendo Switch running DBI MTP Responder (`5: MicroSD install`).
pub fn dbi_usb_install(local_path: &Path) -> Result<String> {
    if !local_path.is_file() {
        return Err(anyhow!("File not found: {}", local_path.display()));
    }
    #[cfg(target_os = "windows")]
    {
        let escaped = local_path.to_string_lossy().replace('\'', "''");
        let ps = format!(
            "$shell = New-Object -ComObject Shell.Application; \
             $pc = $shell.Namespace(17); \
             $sw = $pc.Items() | Where-Object {{ $_.Name -match 'Switch|DBI' }} | Select-Object -First 1; \
             if (-not $sw) {{ throw 'Switch DBI MTP device not found. Enable DBI -> Run MTP responder on console.' }}; \
             $folder = $sw.GetFolder.Items() | Where-Object {{ $_.Name -match 'MicroSD install|5:' }} | Select-Object -First 1; \
             if (-not $folder) {{ throw 'DBI MicroSD install folder not found.' }}; \
             $folder.GetFolder.CopyHere('{escaped}', 16); \
             Write-Output ('OK:' + $sw.Name)"
        );
        let out = std::process::Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", &ps])
            .output()?;
        let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        if !out.status.success() || !stdout.contains("OK:") {
            return Err(anyhow!("DBI USB error: {} {}", stdout, stderr));
        }
        return Ok(stdout);
    }
    #[cfg(not(target_os = "windows"))]
    {
        Err(anyhow!("DBI USB MTP install is Windows-only; use HTTP/QR or FTP."))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn qr_svg_generates_valid_svg() {
        let s = generate_qr_svg("http://192.168.1.10:8765/dl/0.cia").unwrap();
        assert!(s.contains("<svg") && s.contains("</svg>"));
    }

    #[test]
    fn ftp_rejects_crlf_injection() {
        let err = ftp_upload_file("127.0.0.1", 21, "/a.nsp\r\nDELE /b.nsp", Path::new("missing.nsp"));
        assert!(err.is_err());
        assert!(err.unwrap_err().to_string().contains("CRLF"));
    }

    #[test]
    fn serve_range_file_handles_partial_and_unsatisfiable() {
        let tmp = std::env::temp_dir().join(format!("storm_rng_{}.bin", rand::random::<u32>()));
        std::fs::write(&tmp, b"0123456789ABCDEF").unwrap();
        let mut h = axum::http::HeaderMap::new();
        h.insert(axum::http::header::RANGE, "bytes=2-5".parse().unwrap());
        let r = serve_range_file(&tmp, "test.bin", &h);
        assert_eq!(r.status(), axum::http::StatusCode::PARTIAL_CONTENT);
        assert_eq!(r.headers().get(axum::http::header::CONTENT_RANGE).unwrap(), "bytes 2-5/16");

        let mut h_bad = axum::http::HeaderMap::new();
        h_bad.insert(axum::http::header::RANGE, "bytes=99-120".parse().unwrap());
        let r_bad = serve_range_file(&tmp, "test.bin", &h_bad);
        assert_eq!(r_bad.status(), axum::http::StatusCode::RANGE_NOT_SATISFIABLE);
        let _ = std::fs::remove_file(&tmp);
    }
}
