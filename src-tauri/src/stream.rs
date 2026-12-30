//! `stream://` serves video and audio files in large range replies. Tauri's asset protocol caps each reply
//! at 1 MB, so a 1080p60 video needed new data every 1.7 s and paused to load. Same scope as the asset protocol. What is hidden
//! behind the PIN comes only this way, its pictures too.

use std::{io::{Read, Seek, SeekFrom}, path::PathBuf};
use tauri::http::{header, Request, Response, StatusCode};
use tauri::{Manager, Runtime, UriSchemeContext, UriSchemeResponder};

const CHUNK: u64 = 16 * 1024 * 1024;

pub fn handle<R: Runtime>(ctx: UriSchemeContext<'_, R>, req: Request<Vec<u8>>, res: UriSchemeResponder) {
    let app = ctx.app_handle().clone();
    std::thread::spawn(move || res.respond(reply(&app, &req).unwrap_or_else(|s| status(s))));
}

fn status(s: StatusCode) -> Response<Vec<u8>> { Response::builder().status(s).body(vec![]).unwrap() }

fn reply<R: Runtime>(app: &tauri::AppHandle<R>, req: &Request<Vec<u8>>) -> Result<Response<Vec<u8>>, StatusCode> {
    let path = PathBuf::from(decode(req.uri().path().trim_start_matches('/')));
    // A hidden photo or film: the lock decides, at each read, and no copy of it stays with the page.
    let hidden = crate::private::may_show(&path);
    if !hidden.unwrap_or_else(|| app.asset_protocol_scope().is_allowed(&path)) { return Err(StatusCode::FORBIDDEN); }
    let mut r = file(&path, req)?;
    if hidden.is_some() { r.headers_mut().insert(header::CACHE_CONTROL, header::HeaderValue::from_static("no-store")); }
    Ok(r)
}

/// The part of a file that is asked for, also of a locked one (vault.rs): then it is opened in memory only. The caller has looked whether it may be seen (also pc/bin).
pub(crate) fn file(path: &std::path::Path, req: &Request<Vec<u8>>) -> Result<Response<Vec<u8>>, StatusCode> {
    let (mut f, len) = crate::vault::open(path).map_err(|_| StatusCode::NOT_FOUND)?;
    if len == 0 { return Ok(status(StatusCode::OK)); } // an empty file has no last byte
    let asked = req.headers().get(header::RANGE).and_then(|v| v.to_str().ok()).map(|r| range(r, len));
    let (start, end) = match asked {
        Some(Some(r)) => r,
        Some(None) => return Ok(Response::builder().status(StatusCode::RANGE_NOT_SATISFIABLE).header(header::CONTENT_RANGE, format!("bytes */{len}")).body(vec![]).unwrap()),
        None if kind(path) == PLAIN => (0, len - 1), // a picture is asked for once, as a whole
        None => (0, (len - 1).min(CHUNK - 1)),
    };
    let mut buf = vec![0; (end + 1 - start) as usize];
    f.seek(SeekFrom::Start(start)).and_then(|_| f.read_exact(&mut buf)).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let whole = asked.is_none() && end + 1 == len;
    Ok(Response::builder()
        .status(if whole { StatusCode::OK } else { StatusCode::PARTIAL_CONTENT })
        .header(header::CONTENT_TYPE, kind(path))
        .header(header::ACCEPT_RANGES, "bytes")
        .header(header::CONTENT_LENGTH, buf.len())
        .header(header::CONTENT_RANGE, format!("bytes {start}-{end}/{len}"))
        .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
        .body(buf)
        .unwrap())
}

/// `bytes=a-b`, `bytes=a-` or `bytes=-n` as inclusive (start, end), at most CHUNK long. None when it lies outside the file.
fn range(h: &str, len: u64) -> Option<(u64, u64)> {
    let (a, b) = h.strip_prefix("bytes=")?.split(',').next()?.trim().split_once('-')?;
    let (start, end) = match (a.parse::<u64>().ok(), b.parse::<u64>().ok()) {
        (Some(s), Some(e)) => (s, e.min(len.checked_sub(1)?)),
        (Some(s), None) => (s, len.checked_sub(1)?),
        (None, Some(n)) => (len.saturating_sub(n), len.checked_sub(1)?),
        (None, None) => return None,
    };
    (start <= end).then_some((start, end.min(start + CHUNK - 1)))
}

const PLAIN: &str = "application/octet-stream";
pub(crate) fn kind(p: &std::path::Path) -> &'static str {
    match p.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase).as_deref() {
        Some("mp4" | "m4v") => "video/mp4",
        Some("m4a") => "audio/mp4",
        Some("webm") => "video/webm",
        Some("mov") => "video/quicktime",
        Some("mkv") => "video/x-matroska",
        Some("mp3") => "audio/mpeg",
        Some("flac") => "audio/flac",
        Some("ogg") => "audio/ogg",
        Some("wav") => "audio/wav",
        _ => PLAIN,
    }
}

/// Undoes the page's encodeURIComponent of the file path.
pub(crate) fn decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let hex = |c: u8| (c as char).to_digit(16);
        match (b[i], b.get(i + 1).and_then(|&c| hex(c)), b.get(i + 2).and_then(|&c| hex(c))) {
            (b'%', Some(h), Some(l)) => { out.push((h * 16 + l) as u8); i += 3; }
            (c, _, _) => { out.push(c); i += 1; }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranges_are_read_and_capped() {
        assert_eq!(range("bytes=0-", 100), Some((0, 99)));
        assert_eq!(range("bytes=10-19", 100), Some((10, 19)));
        assert_eq!(range("bytes=-10", 100), Some((90, 99)));
        assert_eq!(range("bytes=90-500", 100), Some((90, 99)));
        assert_eq!(range("bytes=200-", 100), None);
        assert_eq!(range("bytes=0-", 0), None);
        assert_eq!(range("bytes=0-", 100 * CHUNK), Some((0, CHUNK - 1)));
    }

    #[test]
    fn paths_are_decoded() {
        assert_eq!(decode("C%3A%5CUsers%5Cwhat%20now.mp4"), r"C:\Users\what now.mp4");
        assert_eq!(decode("a%2"), "a%2");
    }
}
