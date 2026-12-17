//! Multi-threaded HTTP/1.1 server for Data Environment Prototype #0.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, RwLock};
use std::thread;

use csp_core::{
    parse_json, read_os_metadata_for_path, Artifact, FileMetadata, FormatRegistry, JsonValue,
    SourceKind,
};
use csp_formats_basic::{evaluate_artifact, register_basic_formats, RootViewSpec};

const INDEX_HTML: &str = include_str!("../web/index.html");
const STYLES_CSS: &str = include_str!("../web/styles.css");
const APP_JS: &str = include_str!("../web/app.js");

const MAX_HEADER_BYTES: usize = 64 * 1024;
const MAX_UPLOAD_BYTES: usize = 64 * 1024 * 1024;

/// Shared server state holding the currently inspected artifact (if any) and registered formats.
pub struct AppState {
    pub artifact: Option<Artifact>,
    pub registry: FormatRegistry,
}

impl AppState {
    /// Creates an empty state with no loaded artifact.
    pub fn empty() -> Self {
        let mut registry = FormatRegistry::new();
        register_basic_formats(&mut registry);
        Self {
            artifact: None,
            registry,
        }
    }

    /// Creates a new state initialized with `artifact` and basic format modules.
    pub fn new(artifact: Artifact) -> Self {
        let mut registry = FormatRegistry::new();
        register_basic_formats(&mut registry);
        Self {
            artifact: Some(artifact),
            registry,
        }
    }
}

/// Parsed HTTP/1.1 request.
pub struct HttpRequest {
    pub method: String,
    pub path: String,
    pub query: String,
    pub filename_header: Option<String>,
    pub file_last_modified_header: Option<u64>,
    pub body: Vec<u8>,
}

/// HTTP response payload.
pub struct HttpResponse {
    pub status: u16,
    pub status_text: &'static str,
    pub content_type: &'static str,
    pub body: Vec<u8>,
}

impl HttpResponse {
    fn ok_static(content_type: &'static str, body: &'static str) -> Self {
        Self {
            status: 200,
            status_text: "OK",
            content_type,
            body: body.as_bytes().to_vec(),
        }
    }

    fn json(status: u16, status_text: &'static str, value: &JsonValue) -> Self {
        Self {
            status,
            status_text,
            content_type: "application/json; charset=utf-8",
            body: value.to_json_string().into_bytes(),
        }
    }

    fn error(status: u16, status_text: &'static str, message: impl Into<String>) -> Self {
        let val = JsonValue::Object(vec![("error".into(), JsonValue::Str(message.into()))]);
        Self::json(status, status_text, &val)
    }
}

/// Starts the blocking HTTP/1.1 server on `bind_addr`.
pub fn serve(bind_addr: &str, state: Arc<RwLock<AppState>>) -> std::io::Result<()> {
    let listener = TcpListener::bind(bind_addr)?;
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let state_ref = Arc::clone(&state);
                thread::spawn(move || {
                    let _ = handle_connection(stream, &state_ref);
                });
            }
            Err(err) => eprintln!("[csp-web] accept error: {err}"),
        }
    }
    Ok(())
}

fn handle_connection(mut stream: TcpStream, state: &Arc<RwLock<AppState>>) -> std::io::Result<()> {
    let req = match read_http_request(&mut stream) {
        Ok(Some(req)) => req,
        Ok(None) => return Ok(()),
        Err(msg) => {
            let resp = HttpResponse::error(400, "Bad Request", msg);
            return write_http_response(&mut stream, &resp);
        }
    };

    let resp = route_request(&req, state);
    write_http_response(&mut stream, &resp)
}

fn read_http_request(stream: &mut TcpStream) -> Result<Option<HttpRequest>, String> {
    let mut reader = BufReader::new(stream);
    let mut request_line = String::new();
    let n = reader
        .read_line(&mut request_line)
        .map_err(|e| format!("Failed reading request line: {e}"))?;
    if n == 0 {
        return Ok(None);
    }

    let parts: Vec<&str> = request_line
        .trim_end_matches(&['\r', '\n'][..])
        .split_whitespace()
        .collect();
    if parts.len() < 2 {
        return Err("Malformed HTTP request line".into());
    }
    let method = parts[0].to_ascii_uppercase();
    let raw_target = parts[1];
    let (path, query) = match raw_target.split_once('?') {
        Some((p, q)) => (p.to_string(), q.to_string()),
        None => (raw_target.to_string(), String::new()),
    };

    let mut header_bytes = request_line.len();
    let mut content_length = 0usize;
    let mut filename_header = None;
    let mut file_last_modified_header = None;

    loop {
        let mut line = String::new();
        let read = reader
            .read_line(&mut line)
            .map_err(|e| format!("Failed reading header: {e}"))?;
        if read == 0 {
            break;
        }
        header_bytes += read;
        if header_bytes > MAX_HEADER_BYTES {
            return Err("HTTP headers exceed maximum size".into());
        }
        let trimmed = line.trim_end_matches(&['\r', '\n'][..]);
        if trimmed.is_empty() {
            break;
        }
        if let Some((name, val)) = trimmed.split_once(':') {
            let name_lower = name.trim().to_ascii_lowercase();
            let val_trimmed = val.trim();
            if name_lower == "content-length" {
                content_length = val_trimmed
                    .parse::<usize>()
                    .map_err(|_| "Invalid Content-Length header".to_string())?;
            } else if name_lower == "x-filename" {
                let decoded = url_decode(val_trimmed).unwrap_or_else(|_| val_trimmed.to_string());
                filename_header = Some(decoded);
            } else if name_lower == "x-file-last-modified" {
                if let Ok(ms) = val_trimmed.parse::<u64>() {
                    file_last_modified_header = Some(ms);
                }
            }
        }
    }

    if content_length > MAX_UPLOAD_BYTES {
        return Err("Request body exceeds 64 MiB limit".into());
    }

    let mut body = vec![0u8; content_length];
    if content_length > 0 {
        reader
            .read_exact(&mut body)
            .map_err(|e| format!("Failed reading request body: {e}"))?;
    }

    Ok(Some(HttpRequest {
        method,
        path,
        query,
        filename_header,
        file_last_modified_header,
        body,
    }))
}

fn write_http_response(stream: &mut TcpStream, resp: &HttpResponse) -> std::io::Result<()> {
    let head = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\n\r\n",
        resp.status,
        resp.status_text,
        resp.content_type,
        resp.body.len()
    );
    stream.write_all(head.as_bytes())?;
    stream.write_all(&resp.body)?;
    stream.flush()
}

/// Dispatches an [`HttpRequest`] against `state`.
pub fn route_request(req: &HttpRequest, state: &Arc<RwLock<AppState>>) -> HttpResponse {
    match (req.method.as_str(), req.path.as_str()) {
        ("GET", "/") | ("GET", "/index.html") => {
            HttpResponse::ok_static("text/html; charset=utf-8", INDEX_HTML)
        }
        ("GET", "/styles.css") => HttpResponse::ok_static("text/css; charset=utf-8", STYLES_CSS),
        ("GET", "/app.js") => {
            HttpResponse::ok_static("application/javascript; charset=utf-8", APP_JS)
        }
        ("GET", "/api/modules") => {
            let guard = state.read().expect("state lock poisoned");
            let list = guard
                .registry
                .modules_with_functions()
                .into_iter()
                .map(|(d, fns)| {
                    let fn_json = fns
                        .iter()
                        .map(|f| {
                            JsonValue::Object(vec![
                                ("id".into(), JsonValue::Str(f.id.into())),
                                ("module_id".into(), JsonValue::Str(f.module_id.into())),
                                ("name".into(), JsonValue::Str(f.name.into())),
                                (
                                    "input_type".into(),
                                    JsonValue::Str(f.input_type.as_str().into()),
                                ),
                                (
                                    "output_type".into(),
                                    JsonValue::Str(f.output_type.as_str().into()),
                                ),
                                ("summary".into(), JsonValue::Str(f.summary.into())),
                            ])
                        })
                        .collect();
                    JsonValue::Object(vec![
                        ("id".into(), JsonValue::Str(d.id.into())),
                        ("name".into(), JsonValue::Str(d.name.into())),
                        ("summary".into(), JsonValue::Str(d.summary.into())),
                        ("category".into(), JsonValue::Str(d.category.into())),
                        ("functions".into(), JsonValue::Array(fn_json)),
                    ])
                })
                .collect();
            HttpResponse::json(200, "OK", &JsonValue::Array(list))
        }
        ("GET", "/api/source") => {
            let guard = state.read().expect("state lock poisoned");
            HttpResponse::json(200, "OK", &source_status_json(guard.artifact.as_ref()))
        }
        ("POST", "/api/source/open-dialog") => handle_open_dialog(state),
        ("POST", "/api/source/upload") => {
            let name = req
                .filename_header
                .clone()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| "uploaded.bin".into());
            let metadata = FileMetadata {
                last_write_time_unix_ms: req.file_last_modified_header,
                ..Default::default()
            };
            let artifact = Artifact::with_metadata(
                name.clone(),
                SourceKind::Uploaded(name),
                req.body.clone(),
                metadata,
            );
            let mut guard = state.write().expect("state lock poisoned");
            let json = source_status_json(Some(&artifact));
            guard.artifact = Some(artifact);
            HttpResponse::json(200, "OK", &json)
        }
        ("POST", "/api/inspect") => handle_inspect(&req.body, state),
        _ => HttpResponse::error(
            404,
            "Not Found",
            format!("Unknown route: {} {}", req.method, req.path),
        ),
    }
}

fn handle_open_dialog(state: &Arc<RwLock<AppState>>) -> HttpResponse {
    match crate::dialog::open_file_dialog() {
        Ok(None) => HttpResponse::json(
            200,
            "OK",
            &JsonValue::Object(vec![("cancelled".into(), JsonValue::Bool(true))]),
        ),
        Ok(Some(path)) => {
            let bytes = match std::fs::read(&path) {
                Ok(b) => b,
                Err(err) => {
                    return HttpResponse::error(
                        500,
                        "Internal Server Error",
                        format!("Failed reading `{}`: {err}", path.display()),
                    );
                }
            };
            let metadata = read_os_metadata_for_path(&path).unwrap_or_default();
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("file")
                .to_string();
            let detail = path.display().to_string();
            let artifact =
                Artifact::with_metadata(name.clone(), SourceKind::LocalFile(detail), bytes, metadata);
            let mut guard = state.write().expect("state lock poisoned");
            guard.artifact = Some(artifact);
            HttpResponse::json(
                200,
                "OK",
                &JsonValue::Object(vec![
                    ("cancelled".into(), JsonValue::Bool(false)),
                    ("loaded".into(), JsonValue::Bool(true)),
                    ("name".into(), JsonValue::Str(name)),
                ]),
            )
        }
        Err(msg) if msg == "unsupported" => HttpResponse::json(
            501,
            "Not Implemented",
            &JsonValue::Object(vec![
                ("unsupported".into(), JsonValue::Bool(true)),
                (
                    "error".into(),
                    JsonValue::Str("Native file dialog is not supported on this platform.".into()),
                ),
            ]),
        ),
        Err(err) => HttpResponse::error(500, "Internal Server Error", err),
    }
}

fn handle_inspect(body: &[u8], state: &Arc<RwLock<AppState>>) -> HttpResponse {
    let body_str = match std::str::from_utf8(body) {
        Ok(s) => s,
        Err(_) => return HttpResponse::error(400, "Bad Request", "Body must be valid UTF-8 JSON"),
    };
    let root = match parse_json(body_str) {
        Ok(v) => v,
        Err(err) => return HttpResponse::error(400, "Bad Request", err),
    };
    let spec_val = root.get("spec").unwrap_or(&root);
    let spec = match RootViewSpec::from_json(spec_val) {
        Ok(s) => s,
        Err(err) => return HttpResponse::error(400, "Bad Request", err.0),
    };

    let guard = state.read().expect("state lock poisoned");
    let Some(artifact) = guard.artifact.as_ref() else {
        return HttpResponse::error(400, "Bad Request", "No file loaded. Open a file first.");
    };

    match evaluate_artifact(artifact, &spec) {
        Ok(view) => HttpResponse::json(200, "OK", &view.to_json()),
        Err(err) => HttpResponse::error(400, "Bad Request", err.0),
    }
}

fn source_status_json(artifact: Option<&Artifact>) -> JsonValue {
    match artifact {
        None => JsonValue::Object(vec![("loaded".into(), JsonValue::Bool(false))]),
        Some(a) => JsonValue::Object(vec![
            ("loaded".into(), JsonValue::Bool(true)),
            ("name".into(), JsonValue::Str(a.name.clone())),
        ]),
    }
}

/// Decodes `%XX` percent-encoded UTF-8 sequences while preserving literal `+`.
pub fn url_decode(input: &str) -> Result<String, String> {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if i + 2 >= bytes.len() {
                return Err("Incomplete percent-encoding".into());
            }
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3])
                .map_err(|_| "Invalid percent-encoding".to_string())?;
            let val = u8::from_str_radix(hex, 16)
                .map_err(|_| format!("Invalid hex escape: %{hex}"))?;
            out.push(val);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).map_err(|_| "Decoded URL string is not valid UTF-8".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn post_inspect(state: &Arc<RwLock<AppState>>, json_body: &str) -> HttpResponse {
        route_request(
            &HttpRequest {
                method: "POST".into(),
                path: "/api/inspect".into(),
                query: String::new(),
                filename_header: None,
                file_last_modified_header: None,
                body: json_body.as_bytes().to_vec(),
            },
            state,
        )
    }

    #[test]
    fn url_decode_handles_percent_escapes_and_preserves_plus() {
        assert_eq!(url_decode("%2C").unwrap(), ",");
        assert_eq!(url_decode("%0D%0A").unwrap(), "\r\n");
        assert_eq!(url_decode("%09").unwrap(), "\t");
        assert_eq!(url_decode("%C3%A9").unwrap(), "é");
        assert_eq!(url_decode("+").unwrap(), "+");
    }

    #[test]
    fn starts_empty_and_inspects_content_and_fundamental_metadata() {
        let state = Arc::new(RwLock::new(AppState::empty()));

        let src_empty = route_request(
            &HttpRequest {
                method: "GET".into(),
                path: "/api/source".into(),
                query: String::new(),
                filename_header: None,
                file_last_modified_header: None,
                body: Vec::new(),
            },
            &state,
        );
        assert_eq!(src_empty.status, 200);
        assert!(String::from_utf8(src_empty.body).unwrap().contains("\"loaded\":false"));

        let no_file = post_inspect(&state, r#"{"spec":{"fn":"metadata"}}"#);
        assert_eq!(no_file.status, 400);

        let sample_bytes = b"Name,Category\nEmptyCell,\nShortRow\n".to_vec();
        let upload = route_request(
            &HttpRequest {
                method: "POST".into(),
                path: "/api/source/upload".into(),
                query: String::new(),
                filename_header: Some("sample.csv".into()),
                file_last_modified_header: Some(1_700_000_000_000),
                body: sample_bytes,
            },
            &state,
        );
        assert_eq!(upload.status, 200);
        let upload_str = String::from_utf8(upload.body).unwrap();
        assert_eq!(upload_str, r#"{"loaded":true,"name":"sample.csv"}"#);

        let mods = route_request(
            &HttpRequest {
                method: "GET".into(),
                path: "/api/modules".into(),
                query: String::new(),
                filename_header: None,
                file_last_modified_header: None,
                body: Vec::new(),
            },
            &state,
        );
        assert_eq!(mods.status, 200);
        let mods_str = String::from_utf8(mods.body).unwrap();
        for expected in ["\"file\"", "\"content\"", "\"metadata\"", "\"numeral\"", "\"bytes\"", "\"ascii\"", "\"unicode\"", "\"csv\""] {
            assert!(mods_str.contains(expected), "missing {expected} in {mods_str}");
        }

        let meta_res = post_inspect(&state, r#"{"spec":{"fn":"metadata"}}"#);
        assert_eq!(meta_res.status, 200);
        let meta_str = String::from_utf8(meta_res.body).unwrap();
        assert!(meta_str.contains("\"fn\":\"metadata\""));
        assert!(meta_str.contains("sample.csv"));
        assert!(!meta_str.contains("MIME Type"));
        assert!(!meta_str.contains("Extension"));

        let csv_res = post_inspect(
            &state,
            r#"{"spec":{"fn":"content","view":{"fn":"csv","column":",","row":"\n","cells":{"fn":"bytes","columns":null,"item":{"fn":"radix","symbols":"0123456789ABCDEF","truncate":false}}}}}"#,
        );
        assert_eq!(csv_res.status, 200);
        let csv_str = String::from_utf8(csv_res.body).unwrap();
        assert!(csv_str.contains("\"missing\":false"));
        assert!(csv_str.contains("\"missing\":true"));
    }
}
