//! Direct Console Sender: HTTP Range streaming server (DBI/Tinfoil/Awoo), FBI QR SVG generator, LAN FTP upload, DBI USB MTP (MicroSD/NAND), SD/USB copy.
use std::io::{Read, SeekFrom, Write};
use std::net::{IpAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use anyhow::{anyhow, Result};
use qrcode::render::svg;
use qrcode::QrCode;
use serde::Serialize;
use tokio::io::{AsyncReadExt, AsyncSeekExt};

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
    start_http_sender_with_ip(state, file_paths, preferred_port, None)
}

fn validate_lan_ipv4_override(raw: Option<&str>) -> Option<String> {
    let s = raw?.trim();
    if s.is_empty() {
        return None;
    }
    let ip: std::net::Ipv4Addr = s.parse().ok()?;
    if ip.is_loopback() || ip.is_unspecified() {
        return None;
    }
    Some(ip.to_string())
}

pub fn start_http_sender_with_ip(
    state: Arc<Mutex<ConsoleSenderState>>,
    file_paths: Vec<PathBuf>,
    preferred_port: u16,
    local_ip_override: Option<&str>,
) -> Result<(u16, String, Vec<ConsoleFile>)> {
    let detected = local_lan_ip();
    let ip = if detected == "127.0.0.1" {
        validate_lan_ipv4_override(local_ip_override).unwrap_or(detected)
    } else {
        validate_lan_ipv4_override(local_ip_override).unwrap_or(detected)
    };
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
    let state_bg = state.clone();
    tokio::spawn(async move {
        let Ok(async_listener) = tokio::net::TcpListener::from_std(listener) else {
            state_bg.lock().unwrap_or_else(|e| e.into_inner()).running = false;
            return;
        };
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
                    serve_range_file(Path::new(&cf.path), &cf.name, &headers).await
                }
            }));

        let _ = axum::serve(async_listener, app)
            .with_graceful_shutdown(async move { let _ = stop_rx.await; })
            .await;
        if let Ok(mut g) = state_bg.lock() {
            if g.port == port {
                g.running = false;
            }
        }
    });

    Ok((port, ip, files))
}

async fn serve_range_file(
    path: &Path,
    name: &str,
    headers: &axum::http::HeaderMap,
) -> axum::response::Response {
    use axum::http::{header, StatusCode};
    use axum::response::IntoResponse;
    let Ok(mut f) = tokio::fs::File::open(path).await else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let total = f.metadata().await.map(|m| m.len()).unwrap_or(0);
    let range_hdr = headers.get(header::RANGE).and_then(|v| v.to_str().ok()).unwrap_or("");

    let (start, end, is_partial) = if let Some(spec) = range_hdr.trim().strip_prefix("bytes=") {
        if total == 0 {
            return axum::response::Response::builder()
                .status(StatusCode::RANGE_NOT_SATISFIABLE)
                .header(header::CONTENT_RANGE, "bytes */0")
                .body(axum::body::Body::empty())
                .unwrap_or_else(|_| StatusCode::RANGE_NOT_SATISFIABLE.into_response());
        }
        let Some((s_part, e_part)) = spec.split_once('-') else {
            return axum::response::Response::builder()
                .status(StatusCode::RANGE_NOT_SATISFIABLE)
                .header(header::CONTENT_RANGE, format!("bytes */{total}"))
                .body(axum::body::Body::empty())
                .unwrap_or_else(|_| StatusCode::RANGE_NOT_SATISFIABLE.into_response());
        };
        let s_str = s_part.trim();
        let e_str = e_part.trim();
        let parsed = if s_str.is_empty() {
            // RFC 9110 suffix-byte-range-spec: bytes=-N
            match e_str.parse::<u64>() {
                Ok(n) if n > 0 => {
                    let start = total.saturating_sub(n);
                    Some((start, total - 1))
                }
                _ => None,
            }
        } else if e_str.is_empty() {
            // Open-ended byte-range-spec: bytes=M-
            match s_str.parse::<u64>() {
                Ok(s) if s < total => Some((s, total - 1)),
                _ => None,
            }
        } else {
            // Closed byte-range-spec: bytes=M-N
            match (s_str.parse::<u64>(), e_str.parse::<u64>()) {
                (Ok(s), Ok(e)) if s < total && s <= e => Some((s, e.min(total - 1))),
                _ => None,
            }
        };
        let Some((s, e)) = parsed else {
            return axum::response::Response::builder()
                .status(StatusCode::RANGE_NOT_SATISFIABLE)
                .header(header::CONTENT_RANGE, format!("bytes */{total}"))
                .body(axum::body::Body::empty())
                .unwrap_or_else(|_| StatusCode::RANGE_NOT_SATISFIABLE.into_response());
        };
        (s, e, true)
    } else {
        (0, total.saturating_sub(1), false)
    };

    let content_len = if total == 0 { 0 } else { end.saturating_sub(start) + 1 };
    if start > 0 && f.seek(SeekFrom::Start(start)).await.is_err() {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    }

    // True streaming 512 KiB chunks for BOTH Range and full non-Range GETs (no 8 MiB truncation, low RAM)
    let stream = futures_util::stream::try_unfold((f, content_len), |(mut file, remaining)| async move {
        if remaining == 0 {
            return Ok::<_, std::io::Error>(None);
        }
        let to_read = remaining.min(512 * 1024) as usize;
        let mut buf = vec![0u8; to_read];
        let n = file.read(&mut buf).await?;
        if n == 0 {
            return Ok(None);
        }
        buf.truncate(n);
        Ok(Some((bytes::Bytes::from(buf), (file, remaining - n as u64))))
    });

    let safe_name: String = name.chars().filter(|c| !matches!(c, '"' | '\r' | '\n' | '\\')).collect();
    let mut b = axum::response::Response::builder()
        .status(if is_partial { StatusCode::PARTIAL_CONTENT } else { StatusCode::OK })
        .header(header::ACCEPT_RANGES, "bytes")
        .header(header::CONTENT_TYPE, "application/octet-stream")
        .header(header::CONTENT_LENGTH, content_len.to_string())
        .header(header::CONTENT_DISPOSITION, format!("attachment; filename=\"{safe_name}\""));
    if is_partial {
        b = b.header(header::CONTENT_RANGE, format!("bytes {start}-{end}/{total}"));
    }
    b.body(axum::body::Body::from_stream(stream)).unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

/// Copies files to an SD card or USB drive directory using a 4 MiB buffered stream.
pub fn copy_to_sd_usb(paths: &[PathBuf], dest_dir: &Path, on_progress: &dyn Fn(usize, usize, u64, u64)) -> Result<Vec<String>> {
    use std::io::Write;
    std::fs::create_dir_all(dest_dir)?;
    let total_files = paths.len();
    let total_bytes: u64 = paths.iter().filter_map(|p| std::fs::metadata(p).ok().map(|m| m.len())).sum();
    let mut copied_bytes = 0u64;
    let mut outputs = Vec::new();
    let mut buf = vec![0u8; 4 * 1024 * 1024];

    for (idx, src) in paths.iter().enumerate() {
        if !src.is_file() { continue; }
        let fname = src.file_name().ok_or_else(|| anyhow!("Invalid source path: {}", src.display()))?;
        let dst = dest_dir.join(fname);
        let mut r = std::fs::File::open(src)?;
        let mut w = std::fs::File::create(&dst)?;
        loop {
            let n = r.read(&mut buf)?;
            if n == 0 { break; }
            w.write_all(&buf[..n])?;
            copied_bytes += n as u64;
            on_progress(idx + 1, total_files, copied_bytes, total_bytes);
        }
        w.flush()?;
        outputs.push(dst.to_string_lossy().to_string());
    }
    Ok(outputs)
}

fn connect_tcp_with_timeouts(host: &str, port: u16) -> Result<TcpStream> {
    use std::net::ToSocketAddrs;
    use std::time::Duration;
    let connect_timeout = Duration::from_secs(15);
    let io_timeout = Duration::from_secs(60);
    let addrs: Vec<_> = (host, port).to_socket_addrs()?.collect();
    let mut last_err = None;
    for addr in addrs {
        match TcpStream::connect_timeout(&addr, connect_timeout) {
            Ok(stream) => {
                let _ = stream.set_read_timeout(Some(io_timeout));
                let _ = stream.set_write_timeout(Some(io_timeout));
                return Ok(stream);
            }
            Err(e) => last_err = Some(e),
        }
    }
    Err(last_err.map(anyhow::Error::from).unwrap_or_else(|| anyhow!("Failed to resolve FTP host {host}:{port}")))
}

pub fn ftp_upload_file(host: &str, port: u16, remote_path: &str, local_path: &Path) -> Result<()> {
    if remote_path.contains(['\r', '\n']) {
        return Err(anyhow!("Invalid FTP remote path (CRLF rejected)"));
    }
    let read_reply = |s: &mut TcpStream| -> Result<(u16, String)> {
        let mut out = String::new();
        let mut b = [0u8; 1024];
        loop {
            let n = s.read(&mut b)?;
            if n == 0 {
                break;
            }
            out.push_str(&String::from_utf8_lossy(&b[..n]));
            // Complete when last non-empty line matches "DDD "
            if let Some(last) = out.lines().rev().find(|l| !l.trim().is_empty()) {
                let lb = last.as_bytes();
                if lb.len() >= 4 && lb[0].is_ascii_digit() && lb[1].is_ascii_digit() && lb[2].is_ascii_digit() && lb[3] == b' ' {
                    let code = last[..3].parse::<u16>().unwrap_or(0);
                    return Ok((code, out));
                }
            }
            if out.len() > 8192 {
                break;
            }
        }
        let code = out.get(..3).and_then(|s| s.parse::<u16>().ok()).unwrap_or(0);
        Ok((code, out))
    };
    let send_cmd = |s: &mut TcpStream, cmd: &str| -> Result<(u16, String)> {
        s.write_all(format!("{cmd}\r\n").as_bytes())?;
        read_reply(s)
    };
    let mut ctrl = connect_tcp_with_timeouts(host, port)?;
    let (bc, bmsg) = read_reply(&mut ctrl)?;
    if bc >= 400 || bc == 0 {
        return Err(anyhow!("FTP greeting rejected ({bc}): {}", bmsg.trim()));
    }
    let (uc, umsg) = send_cmd(&mut ctrl, "USER anonymous")?;
    if uc >= 400 {
        return Err(anyhow!("FTP USER failed ({uc}): {}", umsg.trim()));
    }
    if uc == 331 {
        let (pc, pmsg) = send_cmd(&mut ctrl, "PASS storm@switch")?;
        if pc >= 400 {
            return Err(anyhow!("FTP PASS failed ({pc}): {}", pmsg.trim()));
        }
    }
    let (tc, tmsg) = send_cmd(&mut ctrl, "TYPE I")?;
    if tc >= 400 {
        return Err(anyhow!("FTP TYPE I failed ({tc}): {}", tmsg.trim()));
    }
    let (pvc, pasv) = send_cmd(&mut ctrl, "PASV")?;
    if pvc != 227 {
        return Err(anyhow!("FTP PASV failed ({pvc}): {}", pasv.trim()));
    }
    let nums_str = pasv.split('(').nth(1).and_then(|s| s.split(')').next()).ok_or_else(|| anyhow!("Invalid PASV reply"))?;
    let nums: Vec<u8> = nums_str.split(',').filter_map(|x| x.trim().parse::<u8>().ok()).collect();
    if nums.len() != 6 { return Err(anyhow!("Invalid PASV tuple")); }
    let data_port = (nums[4] as u16) * 256 + (nums[5] as u16);
    let mut data_conn = connect_tcp_with_timeouts(host, data_port)?;
    let (sc, smsg) = send_cmd(&mut ctrl, &format!("STOR {remote_path}"))?;
    if sc != 150 && sc != 125 && !(200..300).contains(&sc) {
        return Err(anyhow!("FTP STOR rejected ({sc}): {}", smsg.trim()));
    }
    let mut f = std::fs::File::open(local_path)?;
    let mut buf = vec![0u8; 256 * 1024];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 { break; }
        data_conn.write_all(&buf[..n])?;
    }
    drop(data_conn);
    let (fc, fmsg) = read_reply(&mut ctrl)?;
    if fc != 226 && fc != 250 {
        return Err(anyhow!("FTP transfer did not complete cleanly ({fc}): {}", fmsg.trim()));
    }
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
    let threads = std::thread::available_parallelism()
        .map(|n| n.get().saturating_sub(1).clamp(1, 4))
        .unwrap_or(2);
    let work = || {
        candidates
            .into_par_iter()
            .filter_map(|(host, port, label)| {
                let addr: SocketAddr = (host.as_str(), port).to_socket_addrs().ok()?.next()?;
                TcpStream::connect_timeout(&addr, Duration::from_millis(180)).ok()?;
                Some(serde_json::json!({ "host": host, "port": port, "label": label }))
            })
            .collect::<Vec<_>>()
    };
    match rayon::ThreadPoolBuilder::new().num_threads(threads).build() {
        Ok(tp) => tp.install(work),
        Err(_) => work(),
    }
}

/// Copies one or more NSP/NSZ/XCI/XCZ files to a connected Nintendo Switch running DBI MTP Responder
/// (`5: MicroSD install` or `6: NAND install`) in a single Shell.Application batch session.
/// Passes file paths via a UTF-8 manifest file + environment variables to a static PowerShell script
/// (zero command-line interpolation / injection surface).
pub fn dbi_usb_install_batch(local_paths: &[PathBuf], target: &str) -> Result<String> {
    dbi_usb_install_batch_with_control(local_paths, target, None)
}

pub fn dbi_usb_install_batch_with_control(
    local_paths: &[PathBuf],
    target: &str,
    ctl: Option<&crate::services::tasks::TaskControl>,
) -> Result<String> {
    let valid: Vec<&PathBuf> = local_paths.iter().filter(|p| p.is_file()).collect();
    if valid.is_empty() {
        return Err(anyhow!("No valid files selected for DBI USB install"));
    }
    #[cfg(target_os = "windows")]
    {
        struct ManifestGuard(PathBuf);
        impl Drop for ManifestGuard {
            fn drop(&mut self) {
                let _ = std::fs::remove_file(&self.0);
            }
        }
        let manifest_path = std::env::temp_dir().join(format!(
            "STORM_TMP_DBI_MANIFEST_{}.txt",
            rand::random::<u32>()
        ));
        let manifest_body: String = valid
            .iter()
            .map(|p| p.to_string_lossy().replace(['\r', '\n'], ""))
            .collect::<Vec<_>>()
            .join("\n");
        std::fs::write(&manifest_path, manifest_body.as_bytes())?;
        let _guard = ManifestGuard(manifest_path.clone());

        let is_nand = target.eq_ignore_ascii_case("nand") || target == "6";
        let target_env = if is_nand { "nand" } else { "sd" };

        const STATIC_DBI_PS: &str = r#"$ErrorActionPreference = 'Stop'
$manifest = $env:STORM_DBI_MANIFEST
if (-not $manifest -or -not (Test-Path -LiteralPath $manifest)) { throw 'DBI manifest file missing.' }
$files = @(Get-Content -LiteralPath $manifest -Encoding UTF8 | Where-Object { $_.Trim().Length -gt 0 })
if ($files.Count -eq 0) { throw 'No files in DBI manifest.' }
$isNand = ($env:STORM_DBI_TARGET -eq 'nand')
$matchExpr = if ($isNand) { 'NAND install|6:' } else { 'MicroSD install|5:' }
$label = if ($isNand) { '6: NAND install' } else { '5: MicroSD install' }
$shell = New-Object -ComObject Shell.Application
$pc = $shell.Namespace(17)
if (-not $pc) { throw 'Windows Shell Computer namespace unavailable.' }
$sw = $pc.Items() | Where-Object { $_.Name -match 'Switch|DBI' } | Select-Object -First 1
if (-not $sw) { throw 'Switch DBI MTP device not found. Enable DBI -> Run MTP responder on console.' }
$folder = $sw.GetFolder.Items() | Where-Object { $_.Name -match $matchExpr } | Select-Object -First 1
if (-not $folder) { throw ('DBI ' + $label + ' folder not found.') }
$dest = $folder.GetFolder
if (-not $dest) { throw ('DBI ' + $label + ' target folder is not accessible.') }
foreach ($f in $files) {
    if (-not (Test-Path -LiteralPath $f)) { throw ('Source file missing: ' + $f) }
    $Error.Clear()
    $dest.CopyHere($f, 20)
    if ($Error.Count -gt 0) { throw ('CopyHere failed: ' + $Error[0].Exception.Message) }
}
$verifyItems = $dest.Items()
if ($null -eq $verifyItems) { throw 'DBI target folder became unreachable during transfer.' }
Write-Output ('OK:' + $sw.Name + ' -> ' + $label + ' (' + $files.Count + ' file(s))')"#;

        use std::os::windows::process::CommandExt;
        let mut child = std::process::Command::new("powershell")
            .creation_flags(0x0800_0000)
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .env("STORM_DBI_MANIFEST", &manifest_path)
            .env("STORM_DBI_TARGET", target_env)
            .args(["-NoProfile", "-NonInteractive", "-Command", STATIC_DBI_PS])
            .spawn()?;
        let out_pipe = child.stdout.take();
        let err_pipe = child.stderr.take();
        let out_reader = std::thread::spawn(move || {
            let mut v = Vec::new();
            if let Some(mut s) = out_pipe { let _ = s.read_to_end(&mut v); }
            v
        });
        let err_reader = std::thread::spawn(move || {
            let mut v = Vec::new();
            if let Some(mut s) = err_pipe { let _ = s.read_to_end(&mut v); }
            v
        });
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(600);
        let status = loop {
            if let Some(c) = ctl {
                if let Err(e) = c.check() {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(e);
                }
            }
            match child.try_wait()? {
                Some(st) => break st,
                None if std::time::Instant::now() >= deadline => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(anyhow!("DBI USB MTP transfer timed out after 600s"));
                }
                None => std::thread::sleep(std::time::Duration::from_millis(200)),
            }
        };
        let stdout_b = out_reader.join().unwrap_or_default();
        let stderr_b = err_reader.join().unwrap_or_default();
        let stdout = String::from_utf8_lossy(&stdout_b).trim().to_string();
        let stderr = String::from_utf8_lossy(&stderr_b).trim().to_string();
        if !status.success() || !stdout.contains("OK:") {
            return Err(anyhow!("DBI USB error: {} {}", stdout, stderr));
        }
        return Ok(stdout);
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (valid, target, ctl);
        Err(anyhow!(
            "DBI USB MTP install (5: MicroSD / 6: NAND) is Windows-only. On Android, use DBI Wi-Fi HTTP/Tinfoil streaming or USB-OTG SD copy (copy_to_drive / copy_to_sd_usb)."
        ))
    }
}

/// Copies a single NSP/NSZ/XCI/XCZ file to a connected Nintendo Switch running DBI MTP Responder.
pub fn dbi_usb_install(local_path: &Path, target: &str) -> Result<String> {
    if !local_path.is_file() {
        return Err(anyhow!("File not found: {}", local_path.display()));
    }
    dbi_usb_install_batch(&[local_path.to_path_buf()], target)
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

    #[tokio::test]
    async fn serve_range_file_streams_full_over_8mib_and_handles_partial() {
        let tmp = std::env::temp_dir().join(format!("storm_rng_{}.bin", rand::random::<u32>()));
        // 10 MiB file verifies non-Range GET is never truncated at 8 MiB
        let big = vec![0x5Au8; 10 * 1024 * 1024];
        std::fs::write(&tmp, &big).unwrap();
        let r_full = serve_range_file(&tmp, "big.bin", &axum::http::HeaderMap::new()).await;
        assert_eq!(r_full.status(), axum::http::StatusCode::OK);
        assert_eq!(r_full.headers().get(axum::http::header::CONTENT_LENGTH).unwrap(), &(10 * 1024 * 1024).to_string());
        let collected = axum::body::to_bytes(r_full.into_body(), 12 * 1024 * 1024).await.unwrap();
        assert_eq!(collected.len(), 10 * 1024 * 1024);

        let mut h = axum::http::HeaderMap::new();
        h.insert(axum::http::header::RANGE, "bytes=2-5".parse().unwrap());
        let r = serve_range_file(&tmp, "big.bin", &h).await;
        assert_eq!(r.status(), axum::http::StatusCode::PARTIAL_CONTENT);
        assert_eq!(r.headers().get(axum::http::header::CONTENT_RANGE).unwrap(), &format!("bytes 2-5/{}", big.len()));

        let mut h_bad = axum::http::HeaderMap::new();
        h_bad.insert(axum::http::header::RANGE, format!("bytes={}-{}", big.len() + 10, big.len() + 20).parse().unwrap());
        let r_bad = serve_range_file(&tmp, "big.bin", &h_bad).await;
        assert_eq!(r_bad.status(), axum::http::StatusCode::RANGE_NOT_SATISFIABLE);

        // RFC 9110 suffix-byte-range-spec: bytes=-500 serves last 500 bytes
        let mut h_suf = axum::http::HeaderMap::new();
        h_suf.insert(axum::http::header::RANGE, "bytes=-500".parse().unwrap());
        let r_suf = serve_range_file(&tmp, "big.bin", &h_suf).await;
        assert_eq!(r_suf.status(), axum::http::StatusCode::PARTIAL_CONTENT);
        assert_eq!(
            r_suf.headers().get(axum::http::header::CONTENT_RANGE).unwrap(),
            &format!("bytes {}-{}/{}", big.len() - 500, big.len() - 1, big.len())
        );
        assert_eq!(r_suf.headers().get(axum::http::header::CONTENT_LENGTH).unwrap(), "500");

        let mut h_zero = axum::http::HeaderMap::new();
        h_zero.insert(axum::http::header::RANGE, "bytes=-0".parse().unwrap());
        let r_zero = serve_range_file(&tmp, "big.bin", &h_zero).await;
        assert_eq!(r_zero.status(), axum::http::StatusCode::RANGE_NOT_SATISFIABLE);

        let _ = std::fs::remove_file(&tmp);
    }
}
