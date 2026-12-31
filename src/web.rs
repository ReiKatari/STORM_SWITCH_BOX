//! Local axum HTTP + SSE server serving embedded UI assets with per-session token, Host check, and CSP.
use std::convert::Infallible;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::body::Body;
use axum::extract::{DefaultBodyLimit, Path as AxumPath, Query, Request, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, COOKIE, HOST, SET_COOKIE};
use axum::http::{HeaderMap, StatusCode};
use axum::middleware::{self, Next};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use futures_util::StreamExt;
use rand::Rng;
use serde::Deserialize;
use serde_json::json;
use tokio::sync::broadcast;

use crate::ipc::{handle_ipc, AppController, IpcMessage};

const ICON_PNG: &[u8] = include_bytes!("../Assets/icon.png");
const SCR_01: &[u8] = include_bytes!("../Assets/Screenshots/01_Queue_Converter.png");
const SCR_02: &[u8] = include_bytes!("../Assets/Screenshots/02_Inspector_RomFS.png");
const SCR_03: &[u8] = include_bytes!("../Assets/Screenshots/03_RuTracker_Forwarder.png");
const SCR_04: &[u8] = include_bytes!("../Assets/Screenshots/04_TitleDB_Catalog.png");
const SCR_05: &[u8] = include_bytes!("../Assets/Screenshots/05_Settings_Keys.png");

const UI_INDEX_HTML: &str = include_str!("../ui/index.html");
const UI_STYLES_CSS: &str = include_str!("../ui/styles.css");
const UI_STORM_PRISM_CSS: &str = include_str!("../ui/storm_prism.css");
const UI_STORM_PRISM_RUNTIME_JS: &str = include_str!("../ui/storm_prism_runtime.js");
const UI_UNIFORM_GRID_JS: &str = include_str!("../ui/storm_uniform_icon_grid.js");
const UI_ICONS_JS: &str = include_str!("../ui/icons.js");
const UI_I18N_JS: &str = include_str!("../ui/i18n.js");
const UI_GUIDE_JS: &str = include_str!("../ui/guide.js");
const UI_APP_JS: &str = include_str!("../ui/app.js");
const UI_MODALS_JS: &str = include_str!("../ui/modals.js");

const INDEX_CSP: &str = "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob: https:; font-src 'self' data:; connect-src 'self' blob:; object-src 'none'; base-uri 'none'; frame-ancestors 'none';";

#[derive(Clone)]
pub struct WebState {
    pub ctrl: Arc<Mutex<Option<AppController>>>,
    pub events_tx: broadcast::Sender<String>,
    pub session_token: String,
    pub expected_host: String,
}

#[derive(Deserialize)]
struct OpenArgBody {
    #[serde(default)]
    path: String,
    #[serde(default)]
    paths: Vec<String>,
    #[serde(default)]
    action: String,
    #[serde(default)]
    format: String,
}

#[derive(Deserialize)]
struct CoverQuery {
    #[serde(default)]
    sys: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    tid: String,
    #[serde(default)]
    url: String,
}

pub fn generate_session_token() -> String {
    let mut bytes = [0u8; 32];
    rand::rng().fill(&mut bytes);
    crate::hac::hex_encode(&bytes)
}

fn ct_eq(a: &str, b: &str) -> bool {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    if ab.len() != bb.len() { return false; }
    let mut diff = 0u8;
    for (x, y) in ab.iter().zip(bb.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn has_valid_token(headers: &HeaderMap, expected: &str) -> bool {
    if let Some(hv) = headers.get("x-storm-token").and_then(|v| v.to_str().ok()) {
        if ct_eq(hv.trim(), expected) { return true; }
    }
    if let Some(ck) = headers.get(COOKIE).and_then(|v| v.to_str().ok()) {
        for part in ck.split(';') {
            if let Some((k, v)) = part.trim().split_once('=') {
                if k.trim() == "storm_sid" && ct_eq(v.trim(), expected) {
                    return true;
                }
            }
        }
    }
    false
}

fn has_valid_query_token(raw_query: Option<&str>, expected: &str) -> bool {
    let Some(q) = raw_query else { return false; };
    for pair in q.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            if k == "token" && ct_eq(v.trim(), expected) { return true; }
        }
    }
    false
}

fn resp_bytes(status: StatusCode, ctype: &str, bytes: &'static [u8]) -> Response {
    Response::builder()
        .status(status)
        .header(CONTENT_TYPE, ctype)
        .header(CACHE_CONTROL, "public, max-age=3600")
        .header("x-content-type-options", "nosniff")
        .body(Body::from(bytes))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

async fn security_middleware(
    State(st): State<Arc<WebState>>,
    req: Request,
    next: Next,
) -> Response {
    let host = req.headers().get(HOST).and_then(|v| v.to_str().ok()).unwrap_or("");
    if host.is_empty() || !host.eq_ignore_ascii_case(&st.expected_host) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let path = req.uri().path();
    let is_root = path == "/" || path == "/index.html";
    if is_root {
        let q_ok = has_valid_query_token(req.uri().query(), &st.session_token);
        let h_ok = has_valid_token(req.headers(), &st.session_token);
        if !q_ok && !h_ok {
            return StatusCode::UNAUTHORIZED.into_response();
        }
        let mut r = next.run(req).await;
        r.headers_mut().insert("referrer-policy", axum::http::HeaderValue::from_static("no-referrer"));
        if let Ok(ck) = format!("storm_sid={}; Path=/; HttpOnly; SameSite=Strict", st.session_token).parse() {
            r.headers_mut().insert(SET_COOKIE, ck);
        }
        return r;
    }
    let is_public_asset = matches!(path, "/styles.css" | "/storm_uniform_icon_grid.js" | "/icons.js" | "/i18n.js" | "/guide.js" | "/app.js" | "/modals.js" | "/assets/icon.png" | "/favicon.ico")
        || path.starts_with("/assets/guide/");
    let allow_query_token = path == "/api/events";
    let auth_ok = has_valid_token(req.headers(), &st.session_token)
        || (allow_query_token && has_valid_query_token(req.uri().query(), &st.session_token));
    if !is_public_asset && !auth_ok {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    let mut resp = next.run(req).await;
    resp.headers_mut().insert("referrer-policy", axum::http::HeaderValue::from_static("no-referrer"));
    resp
}

async fn serve_index() -> Response {
    Response::builder()
        .status(StatusCode::OK)
        .header(CONTENT_TYPE, "text/html; charset=utf-8")
        .header("content-security-policy", INDEX_CSP)
        .header("referrer-policy", "no-referrer")
        .header("x-content-type-options", "nosniff")
        .header(CACHE_CONTROL, "no-store")
        .body(Body::from(UI_INDEX_HTML))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

async fn api_ipc(State(st): State<Arc<WebState>>, Json(msg): Json<IpcMessage>) -> Response {
    let ctrl_opt = st.ctrl.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let Some(ctrl) = ctrl_opt else {
        return Json(json!({ "ok": false, "error": "Controller not ready" })).into_response();
    };
    let res = handle_ipc(ctrl, msg).await;
    Json(res).into_response()
}

async fn api_open_arg(State(st): State<Arc<WebState>>, Json(body): Json<OpenArgBody>) -> Response {
    let Some(ctrl) = st.ctrl.lock().unwrap_or_else(|e| e.into_inner()).clone() else {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "ok": false, "error": "initializing" })),
        )
            .into_response();
    };
    ctrl.host.window_cmd("focus".into());
    ctrl.toast("info", "already_running");
    let mut paths: Vec<String> = body.paths.into_iter().filter(|p| !p.trim().is_empty()).collect();
    if paths.is_empty() && !body.path.trim().is_empty() {
        paths.push(body.path);
    }
    let action = if body.action.trim().is_empty() {
        "convert".to_string()
    } else {
        body.action.trim().to_ascii_lowercase()
    };
    let format = body.format.trim().to_ascii_lowercase();
    if !paths.is_empty() {
        ctrl.add_paths_as_tasks(paths, &action, &format, None);
    }
    Json(json!({ "ok": true })).into_response()
}

async fn serve_cached_icon(State(st): State<Arc<WebState>>, AxumPath(name): AxumPath<String>) -> Response {
    if name.contains("..") || name.contains('/') || name.contains('\\') || name.is_empty() {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let dirs = {
        let g = st.ctrl.lock().unwrap_or_else(|e| e.into_inner());
        g.as_ref().map(|c| {
            let ig = c.inner.lock().unwrap_or_else(|e| e.into_inner());
            (ig.paths.icons_dir.clone(), ig.paths.covers_dir.clone())
        })
    };
    if let Some((ic, cv)) = dirs {
        for d in [ic, cv] {
            let p = d.join(&name);
            if let Ok(bytes) = tokio::fs::read(&p).await {
                let mime = if name.ends_with(".png") { "image/png" } else if name.ends_with(".webp") { "image/webp" } else { "image/jpeg" };
                return Response::builder()
                    .status(StatusCode::OK)
                    .header(CONTENT_TYPE, mime)
                    .header("x-content-type-options", "nosniff")
                    .header(CACHE_CONTROL, "public, max-age=86400")
                    .body(Body::from(bytes))
                    .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response());
            }
        }
    }
    StatusCode::NOT_FOUND.into_response()
}

async fn serve_library_cover(State(st): State<Arc<WebState>>, Query(q): Query<CoverQuery>) -> Response {
    if !q.url.trim().is_empty() && crate::services::catalog::validate_safe_https_url(&q.url).is_err() {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let info = {
        let g = st.ctrl.lock().unwrap_or_else(|e| e.into_inner());
        g.as_ref().map(|c| {
            let ig = c.inner.lock().unwrap_or_else(|e| e.into_inner());
            (ig.paths.covers_dir.clone(), ig.settings.auto_download_covers)
        })
    };
    let Some((covers_dir, auto_dl)) = info else {
        return StatusCode::NO_CONTENT.into_response();
    };
    if !auto_dl {
        return StatusCode::NO_CONTENT.into_response();
    }
    match crate::services::catalog::fetch_and_cache_library_cover(&q.sys, &q.name, &q.tid, &covers_dir).await {
        Some((bytes, mime)) => Response::builder()
            .status(StatusCode::OK)
            .header(CONTENT_TYPE, mime)
            .header(CACHE_CONTROL, "public, max-age=86400")
            .header("x-content-type-options", "nosniff")
            .body(Body::from(bytes))
            .unwrap_or_else(|_| StatusCode::NO_CONTENT.into_response()),
        None => StatusCode::NO_CONTENT.into_response(),
    }
}

async fn api_events(State(st): State<Arc<WebState>>) -> Sse<impl futures_util::Stream<Item = Result<Event, Infallible>>> {
    let rx = st.events_tx.subscribe();
    let stream = futures_util::stream::unfold(rx, |mut rx| async move {
        loop {
            match rx.recv().await {
                Ok(msg) => return Some((Ok(Event::default().data(msg)), rx)),
                Err(broadcast::error::RecvError::Lagged(_)) => continue,
                Err(broadcast::error::RecvError::Closed) => return None,
            }
        }
    })
    .boxed();
    Sse::new(stream).keep_alive(KeepAlive::new().interval(Duration::from_secs(15)).text("ping"))
}

fn get_embedded_font(name: &str) -> Option<&'static [u8]> {
    match name {
        "geist_0.woff2" => Some(include_bytes!("../ui/fonts/geist_0.woff2")),
        "geist_1.woff2" => Some(include_bytes!("../ui/fonts/geist_1.woff2")),
        "geist_2.woff2" => Some(include_bytes!("../ui/fonts/geist_2.woff2")),
        "geist_3.woff2" => Some(include_bytes!("../ui/fonts/geist_3.woff2")),
        "inter_0.woff2" => Some(include_bytes!("../ui/fonts/inter_0.woff2")),
        "inter_1.woff2" => Some(include_bytes!("../ui/fonts/inter_1.woff2")),
        "inter_2.woff2" => Some(include_bytes!("../ui/fonts/inter_2.woff2")),
        "inter_3.woff2" => Some(include_bytes!("../ui/fonts/inter_3.woff2")),
        "jakarta_0.woff2" => Some(include_bytes!("../ui/fonts/jakarta_0.woff2")),
        "jakarta_1.woff2" => Some(include_bytes!("../ui/fonts/jakarta_1.woff2")),
        "jakarta_2.woff2" => Some(include_bytes!("../ui/fonts/jakarta_2.woff2")),
        "jetbrains_0.woff2" => Some(include_bytes!("../ui/fonts/jetbrains_0.woff2")),
        "jetbrains_1.woff2" => Some(include_bytes!("../ui/fonts/jetbrains_1.woff2")),
        "jetbrains_2.woff2" => Some(include_bytes!("../ui/fonts/jetbrains_2.woff2")),
        "jetbrains_3.woff2" => Some(include_bytes!("../ui/fonts/jetbrains_3.woff2")),
        "manrope_0.woff2" => Some(include_bytes!("../ui/fonts/manrope_0.woff2")),
        "manrope_1.woff2" => Some(include_bytes!("../ui/fonts/manrope_1.woff2")),
        "manrope_2.woff2" => Some(include_bytes!("../ui/fonts/manrope_2.woff2")),
        "manrope_3.woff2" => Some(include_bytes!("../ui/fonts/manrope_3.woff2")),
        "montserrat_0.woff2" => Some(include_bytes!("../ui/fonts/montserrat_0.woff2")),
        "montserrat_1.woff2" => Some(include_bytes!("../ui/fonts/montserrat_1.woff2")),
        "montserrat_2.woff2" => Some(include_bytes!("../ui/fonts/montserrat_2.woff2")),
        "montserrat_3.woff2" => Some(include_bytes!("../ui/fonts/montserrat_3.woff2")),
        "outfit_0.woff2" => Some(include_bytes!("../ui/fonts/outfit_0.woff2")),
        "outfit_1.woff2" => Some(include_bytes!("../ui/fonts/outfit_1.woff2")),
        "rajdhani_0.woff2" => Some(include_bytes!("../ui/fonts/rajdhani_0.woff2")),
        "rajdhani_1.woff2" => Some(include_bytes!("../ui/fonts/rajdhani_1.woff2")),
        "rajdhani_2.woff2" => Some(include_bytes!("../ui/fonts/rajdhani_2.woff2")),
        "rajdhani_3.woff2" => Some(include_bytes!("../ui/fonts/rajdhani_3.woff2")),
        "rajdhani_4.woff2" => Some(include_bytes!("../ui/fonts/rajdhani_4.woff2")),
        "rajdhani_5.woff2" => Some(include_bytes!("../ui/fonts/rajdhani_5.woff2")),
        "rubik_0.woff2" => Some(include_bytes!("../ui/fonts/rubik_0.woff2")),
        "rubik_1.woff2" => Some(include_bytes!("../ui/fonts/rubik_1.woff2")),
        "rubik_2.woff2" => Some(include_bytes!("../ui/fonts/rubik_2.woff2")),
        _ => None,
    }
}

async fn serve_font(AxumPath(name): AxumPath<String>) -> Response {
    if name.contains("..") || name.contains('/') || name.contains('\\') {
        return StatusCode::BAD_REQUEST.into_response();
    }
    match get_embedded_font(&name) {
        Some(bytes) => Response::builder()
            .status(StatusCode::OK)
            .header(CONTENT_TYPE, "font/woff2")
            .header(CACHE_CONTROL, "public, max-age=31536000, immutable")
            .body(Body::from(bytes))
            .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response()),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn serve_guide_img(AxumPath(name): AxumPath<String>) -> Response {
    match name.as_str() {
        "01_Queue_Converter.png" => resp_bytes(StatusCode::OK, "image/png", SCR_01),
        "02_Inspector_RomFS.png" => resp_bytes(StatusCode::OK, "image/png", SCR_02),
        "03_RuTracker_Forwarder.png" => resp_bytes(StatusCode::OK, "image/png", SCR_03),
        "04_TitleDB_Catalog.png" => resp_bytes(StatusCode::OK, "image/png", SCR_04),
        "05_Settings_Keys.png" => resp_bytes(StatusCode::OK, "image/png", SCR_05),
        _ => StatusCode::NOT_FOUND.into_response(),
    }
}

pub fn start_server(
    rt: Arc<tokio::runtime::Runtime>,
    events_tx: broadcast::Sender<String>,
) -> (u16, String, Arc<WebState>) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind 127.0.0.1:0");
    listener.set_nonblocking(true).expect("set_nonblocking");
    let addr: SocketAddr = listener.local_addr().expect("local_addr");
    let port = addr.port();
    let token = generate_session_token();
    let state = Arc::new(WebState {
        ctrl: Arc::new(Mutex::new(None)),
        events_tx,
        session_token: token.clone(),
        expected_host: format!("127.0.0.1:{port}"),
    });

    let app_state = state.clone();
    rt.spawn(async move {
        let Ok(async_listener) = tokio::net::TcpListener::from_std(listener) else { return; };
        let app = Router::new()
            .route("/", get(serve_index))
            .route("/index.html", get(serve_index))
            .route("/styles.css", get(|| async { resp_bytes(StatusCode::OK, "text/css; charset=utf-8", UI_STYLES_CSS.as_bytes()) }))
            .route("/storm_prism.css", get(|| async { resp_bytes(StatusCode::OK, "text/css; charset=utf-8", UI_STORM_PRISM_CSS.as_bytes()) }))
            .route("/storm_prism_runtime.js", get(|| async { resp_bytes(StatusCode::OK, "application/javascript; charset=utf-8", UI_STORM_PRISM_RUNTIME_JS.as_bytes()) }))
            .route("/storm_uniform_icon_grid.js", get(|| async { resp_bytes(StatusCode::OK, "application/javascript; charset=utf-8", UI_UNIFORM_GRID_JS.as_bytes()) }))
            .route("/icons.js", get(|| async { resp_bytes(StatusCode::OK, "application/javascript; charset=utf-8", UI_ICONS_JS.as_bytes()) }))
            .route("/i18n.js", get(|| async { resp_bytes(StatusCode::OK, "application/javascript; charset=utf-8", UI_I18N_JS.as_bytes()) }))
            .route("/guide.js", get(|| async { resp_bytes(StatusCode::OK, "application/javascript; charset=utf-8", UI_GUIDE_JS.as_bytes()) }))
            .route("/app.js", get(|| async { resp_bytes(StatusCode::OK, "application/javascript; charset=utf-8", UI_APP_JS.as_bytes()) }))
            .route("/modals.js", get(|| async { resp_bytes(StatusCode::OK, "application/javascript; charset=utf-8", UI_MODALS_JS.as_bytes()) }))
            .route("/assets/icon.png", get(|| async { resp_bytes(StatusCode::OK, "image/png", ICON_PNG) }))
            .route("/favicon.ico", get(|| async { resp_bytes(StatusCode::OK, "image/png", ICON_PNG) }))
            .route("/assets/guide/{name}", get(serve_guide_img))
            .route("/fonts/{name}", get(serve_font))
            .route("/api/icon/{name}", get(serve_cached_icon))
            .route("/api/cover", get(serve_library_cover))
            .route("/api/ipc", post(api_ipc))
            .route("/api/events", get(api_events))
            .route("/api/open-arg", post(api_open_arg))
            .layer(DefaultBodyLimit::max(64 * 1024 * 1024))
            .layer(middleware::from_fn_with_state(app_state.clone(), security_middleware))
            .with_state(app_state);
        let _ = axum::serve(async_listener, app).await;
    });

    (port, token, state)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::header::{COOKIE, HOST};

    fn test_router(token: &str, expected_host: &str) -> Router {
        let (tx, _) = broadcast::channel(8);
        let st = Arc::new(WebState {
            ctrl: Arc::new(Mutex::new(None)),
            events_tx: tx,
            session_token: token.to_string(),
            expected_host: expected_host.to_string(),
        });
        Router::new()
            .route("/", get(serve_index))
            .route("/api/cover", get(|| async { StatusCode::OK }))
            .route("/api/open-arg", post(api_open_arg))
            .layer(middleware::from_fn_with_state(st.clone(), security_middleware))
            .with_state(st)
    }

    #[tokio::test]
    async fn api_open_arg_returns_503_when_ctrl_uninitialized() {
        let app = test_router("secret123", "127.0.0.1:4444");
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let srv = tokio::spawn(async move { let _ = axum::serve(listener, app).await; });
        let client = reqwest::Client::new();

        let r = client
            .post(format!("http://{addr}/api/open-arg"))
            .header(HOST, "127.0.0.1:4444")
            .header(COOKIE, "storm_sid=secret123")
            .json(&json!({ "path": "test.nsp" }))
            .send()
            .await
            .unwrap();
        assert_eq!(r.status(), reqwest::StatusCode::SERVICE_UNAVAILABLE);
        let body: serde_json::Value = r.json().await.unwrap();
        assert_eq!(body["ok"], false);
        assert_eq!(body["error"], "initializing");

        srv.abort();
    }

    #[tokio::test]
    async fn api_cover_requires_auth_and_rejects_spoofed_host() {
        let app = test_router("secret123", "127.0.0.1:4444");
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let srv = tokio::spawn(async move { let _ = axum::serve(listener, app).await; });
        let client = reqwest::Client::new();

        // Unauthenticated /api/cover -> 401
        let r1 = client
            .get(format!("http://{addr}/api/cover?sys=Switch&name=Test"))
            .header(HOST, "127.0.0.1:4444")
            .send()
            .await
            .unwrap();
        assert_eq!(r1.status(), reqwest::StatusCode::UNAUTHORIZED);

        // Authenticated via cookie -> 200
        let r2 = client
            .get(format!("http://{addr}/api/cover?sys=Switch&name=Test"))
            .header(HOST, "127.0.0.1:4444")
            .header(COOKIE, "storm_sid=secret123")
            .send()
            .await
            .unwrap();
        assert_eq!(r2.status(), reqwest::StatusCode::OK);

        // Spoofed Host header -> 403
        let r3 = client
            .get(format!("http://{addr}/api/cover"))
            .header(HOST, "evil.example:4444")
            .header(COOKIE, "storm_sid=secret123")
            .send()
            .await
            .unwrap();
        assert_eq!(r3.status(), reqwest::StatusCode::FORBIDDEN);

        // Index with query token sets strict CSP, Referrer-Policy, and HttpOnly cookie
        let r4 = client
            .get(format!("http://{addr}/?token=secret123"))
            .header(HOST, "127.0.0.1:4444")
            .send()
            .await
            .unwrap();
        assert_eq!(r4.status(), reqwest::StatusCode::OK);
        let csp = r4.headers().get("content-security-policy").and_then(|v| v.to_str().ok()).unwrap_or("");
        assert!(INDEX_CSP.contains("script-src 'self';"));
        assert!(!INDEX_CSP.contains("script-src 'self' 'unsafe-inline'"));
        assert!(csp.contains("script-src 'self'"), "unexpected CSP: {csp:?}");
        assert!(!csp.contains("script-src 'self' 'unsafe-inline'"), "unexpected unsafe-inline in CSP: {csp:?}");
        assert_eq!(r4.headers().get("referrer-policy").and_then(|v| v.to_str().ok()), Some("no-referrer"));
        let sc = r4.headers().get("set-cookie").and_then(|v| v.to_str().ok()).unwrap_or("");
        assert!(sc.contains("storm_sid=secret123") && sc.contains("HttpOnly"));

        // Empty Host header -> 403
        let r5 = client
            .get(format!("http://{addr}/api/cover"))
            .header(HOST, "")
            .header(COOKIE, "storm_sid=secret123")
            .send()
            .await
            .unwrap();
        assert_eq!(r5.status(), reqwest::StatusCode::FORBIDDEN);

        // Unauthenticated /api/icon/ -> 401 (no longer public asset)
        let r6 = client
            .get(format!("http://{addr}/api/icon/sample.png"))
            .header(HOST, "127.0.0.1:4444")
            .send()
            .await
            .unwrap();
        assert_eq!(r6.status(), reqwest::StatusCode::UNAUTHORIZED);

        // Query token on /api/ipc without cookie or header -> 401 (restricted to / and /api/events)
        let r7 = client
            .post(format!("http://{addr}/api/ipc?token=secret123"))
            .header(HOST, "127.0.0.1:4444")
            .json(&serde_json::json!({ "cmd": "get_state", "args": {} }))
            .send()
            .await
            .unwrap();
        assert_eq!(r7.status(), reqwest::StatusCode::UNAUTHORIZED);

        srv.abort();
    }
}
