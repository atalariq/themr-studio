//! The HTTP/1.1 subset the bridge speaks: strict request framing, bounded reads
//! and small JSON responses. Nothing here knows about rooms or palettes.

use std::collections::BTreeMap;
use std::time::Duration;

use serde::Serialize;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

const MAX_HEADER_BYTES: usize = 16 * 1024;
const MAX_BODY_BYTES: usize = 2 * 1024 * 1024;
const READ_TIMEOUT: Duration = Duration::from_secs(10);
const SSE_WRITE_TIMEOUT: Duration = Duration::from_secs(15);

pub(super) struct ParsedHead {
    pub(super) method: String,
    pub(super) path: String,
    pub(super) query: BTreeMap<String, String>,
    pub(super) headers: BTreeMap<String, String>,
    pub(super) content_length: usize,
    pub(super) leftover: Vec<u8>,
}

pub(super) enum HeadError {
    BadRequest(String),
    PayloadTooLarge(String),
    NotImplemented(String),
    Timeout,
}

fn parse_query(raw: &str) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    for pair in raw.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        map.insert(percent_decode(k), percent_decode(v));
    }
    map
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("");
            if let Ok(val) = u8::from_str_radix(hex, 16) {
                out.push(val);
                i += 3;
                continue;
            }
        }
        if bytes[i] == b'+' {
            out.push(b' ');
        } else {
            out.push(bytes[i]);
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

pub(super) async fn read_http_head(
    stream: &mut TcpStream,
) -> Result<Option<ParsedHead>, HeadError> {
    let mut buf = Vec::with_capacity(2048);
    let mut chunk = [0u8; 1024];

    let header_end = tokio::time::timeout(READ_TIMEOUT, async {
        loop {
            if let Some(pos) = find_double_crlf(&buf) {
                return Ok(Some(pos));
            }
            if buf.len() >= MAX_HEADER_BYTES {
                return Err(HeadError::BadRequest("headers too large".into()));
            }
            let n = stream
                .read(&mut chunk)
                .await
                .map_err(|e| HeadError::BadRequest(format!("read error: {e}")))?;
            if n == 0 {
                if buf.is_empty() {
                    return Ok(None);
                }
                return Err(HeadError::BadRequest(
                    "unexpected EOF while reading headers".into(),
                ));
            }
            buf.extend_from_slice(&chunk[..n]);
        }
    })
    .await
    .map_err(|_| HeadError::Timeout)??;

    let Some(header_end) = header_end else {
        return Ok(None);
    };

    let head_str = std::str::from_utf8(&buf[..header_end])
        .map_err(|_| HeadError::BadRequest("non-utf8 request headers".into()))?;
    let mut lines = head_str.split("\r\n");
    let request_line = lines
        .next()
        .ok_or_else(|| HeadError::BadRequest("missing request line".into()))?;
    let mut parts = request_line.split_whitespace();
    let method = parts
        .next()
        .ok_or_else(|| HeadError::BadRequest("missing method".into()))?
        .to_string();
    let target = parts
        .next()
        .ok_or_else(|| HeadError::BadRequest("missing target".into()))?;
    let (path, query) = match target.split_once('?') {
        Some((p, q)) => (p.to_string(), parse_query(q)),
        None => (target.to_string(), BTreeMap::new()),
    };

    let mut headers = BTreeMap::new();
    let mut seen_content_length: Option<usize> = None;

    for line in lines {
        if line.is_empty() {
            continue;
        }
        let Some((name, val)) = line.split_once(':') else {
            return Err(HeadError::BadRequest("malformed header line".into()));
        };
        let key = name.trim().to_ascii_lowercase();
        let value = val.trim().to_string();

        if key == "transfer-encoding" {
            return Err(HeadError::NotImplemented(
                "Transfer-Encoding is not supported".into(),
            ));
        }

        if key == "content-length" {
            if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
                return Err(HeadError::BadRequest(
                    "invalid Content-Length header".into(),
                ));
            }
            let parsed_len: usize = value
                .parse()
                .map_err(|_| HeadError::BadRequest("invalid Content-Length header".into()))?;
            if seen_content_length.is_some() {
                return Err(HeadError::BadRequest(
                    "duplicate Content-Length header".into(),
                ));
            }
            if parsed_len > MAX_BODY_BYTES {
                return Err(HeadError::PayloadTooLarge("request body too large".into()));
            }
            seen_content_length = Some(parsed_len);
        }

        headers.insert(key, value);
    }

    let content_length = seen_content_length.unwrap_or(0);
    let leftover = buf[header_end + 4..].to_vec();

    Ok(Some(ParsedHead {
        method,
        path,
        query,
        headers,
        content_length,
        leftover,
    }))
}

pub(super) async fn read_http_body(
    stream: &mut TcpStream,
    mut body: Vec<u8>,
    content_length: usize,
) -> Result<Vec<u8>, HeadError> {
    let mut chunk = [0u8; 2048];
    tokio::time::timeout(READ_TIMEOUT, async {
        while body.len() < content_length {
            let to_read = (content_length - body.len()).min(chunk.len());
            let n = stream
                .read(&mut chunk[..to_read])
                .await
                .map_err(|e| HeadError::BadRequest(format!("body read error: {e}")))?;
            if n == 0 {
                return Err(HeadError::BadRequest(
                    "unexpected EOF while reading body".into(),
                ));
            }
            body.extend_from_slice(&chunk[..n]);
        }
        body.truncate(content_length);
        Ok(body)
    })
    .await
    .map_err(|_| HeadError::Timeout)?
}

pub(super) fn find_double_crlf(buf: &[u8]) -> Option<usize> {
    buf.windows(4).position(|w| w == b"\r\n\r\n")
}

pub(super) async fn send_json(
    stream: &mut TcpStream,
    status: &str,
    cors: &str,
    body: &impl Serialize,
) -> std::io::Result<()> {
    let payload = serde_json::to_string(body).unwrap_or_else(|_| "{}".to_string());
    let head = format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n{cors}Connection: close\r\n\r\n",
        payload.len()
    );
    stream.write_all(head.as_bytes()).await?;
    stream.write_all(payload.as_bytes()).await?;
    stream.flush().await
}

pub(super) async fn send_empty(
    stream: &mut TcpStream,
    status: &str,
    cors: &str,
) -> std::io::Result<()> {
    let head = format!("HTTP/1.1 {status}\r\nContent-Length: 0\r\n{cors}Connection: close\r\n\r\n");
    stream.write_all(head.as_bytes()).await?;
    stream.flush().await
}

pub(super) async fn send_head_error(
    stream: &mut TcpStream,
    cors: &str,
    err: HeadError,
) -> std::io::Result<()> {
    match err {
        HeadError::BadRequest(msg) => {
            send_json(
                stream,
                "400 Bad Request",
                cors,
                &serde_json::json!({ "error": msg }),
            )
            .await
        }
        HeadError::PayloadTooLarge(msg) => {
            send_json(
                stream,
                "413 Payload Too Large",
                cors,
                &serde_json::json!({ "error": msg }),
            )
            .await
        }
        HeadError::NotImplemented(msg) => {
            send_json(
                stream,
                "501 Not Implemented",
                cors,
                &serde_json::json!({ "error": msg }),
            )
            .await
        }
        HeadError::Timeout => {
            send_json(
                stream,
                "408 Request Timeout",
                cors,
                &serde_json::json!({ "error": "request read timed out" }),
            )
            .await
        }
    }
}

pub(super) async fn sse_write(stream: &mut TcpStream, bytes: &[u8]) -> bool {
    tokio::time::timeout(SSE_WRITE_TIMEOUT, async {
        stream.write_all(bytes).await?;
        stream.flush().await
    })
    .await
    .map(|r| r.is_ok())
    .unwrap_or(false)
}
