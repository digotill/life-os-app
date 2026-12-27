//! `bin://` gives the page the pictures and videos of the bin: `small/<key>`, `large/<key>`, `film/<key>` and `page/<n>/<key>` of a
//! PDF. The key is one of the list that is in the bin right now. A path does not get in, and a private thing only while the PIN is
//! open. Nothing of it stays in the web view's own store.

use super::{find, look, pics, One};
use std::sync::Arc;
use tauri::http::{header, HeaderValue, Request, Response, StatusCode};
use tauri::{Runtime, UriSchemeContext, UriSchemeResponder};

/// A larger picture is made small by Windows, and not read whole.
const WHOLE: u64 = 80 << 20;

/// What an address asks for. The page of a PDF counts from 0.
#[derive(Debug, PartialEq)]
enum Ask<'a> { Small(&'a str), Large(&'a str), Film(&'a str), Page(u32, &'a str) }
fn read(path: &str) -> Option<Ask<'_>> {
    let (what, key) = path.trim_start_matches('/').split_once('/')?;
    if what == "page" { let (n, key) = key.split_once('/')?; return super::is_key(key).then_some(Ask::Page(n.parse().ok().filter(|n| *n < 5000)?, key)); }
    if !super::is_key(key) { return None; }
    match what { "small" => Some(Ask::Small(key)), "large" => Some(Ask::Large(key)), "film" => Some(Ask::Film(key)), _ => None }
}

fn status(s: StatusCode) -> Response<Vec<u8>> { Response::builder().status(s).body(vec![]).unwrap_or_default() }
fn bytes(b: Vec<u8>, kind: &'static str) -> Response<Vec<u8>> { let mut r = Response::new(b); r.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static(kind)); r }
/// No script and no other address in a drawing, no guess at what it is, and no copy.
fn shut(mut r: Response<Vec<u8>>) -> Response<Vec<u8>> {
    let h = r.headers_mut();
    h.remove(header::ACCESS_CONTROL_ALLOW_ORIGIN);
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    h.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    h.insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static("default-src 'none'; style-src 'unsafe-inline'; sandbox"));
    r
}

pub fn handle<R: Runtime>(_: UriSchemeContext<'_, R>, req: Request<Vec<u8>>, res: UriSchemeResponder) {
    std::thread::spawn(move || answer(&req, Box::new(move |r| res.respond(shut(r)))));
}

fn answer(req: &Request<Vec<u8>>, res: Box<dyn FnOnce(Response<Vec<u8>>) + Send>) {
    let path = crate::stream::decode(req.uri().path());
    let gone = || status(StatusCode::NOT_FOUND);
    // It is in the bin, and has no picture that can be shown. The page then keeps the icon, and the web view notes no error.
    let none = || status(StatusCode::NO_CONTENT);
    let Some(ask) = read(&path) else { return res(gone()) };
    let (Ask::Small(key) | Ask::Large(key) | Ask::Film(key) | Ask::Page(_, key)) = ask;
    let Some(one) = find(key) else { return res(gone()) };
    let Some(real) = open(&one) else { return res(none()) };
    let end = look::end(&one.thing.name);
    match ask {
        Ask::Small(_) => {
            if !pics::pictured(&end) { return res(none()); }
            let kept = (!one.shut).then(|| pics::store().join(one.picture()));
            if let Some(b) = kept.as_ref().and_then(|k| std::fs::read(k).ok()) { return res(bytes(b, "image/jpeg")); }
            pics::ask(pics::Wish { real, kept, done: Box::new(move |b| res(b.map_or_else(|| status(StatusCode::NO_CONTENT), |b| bytes(b, "image/jpeg")))) });
        }
        Ask::Large(_) => res(match pics::own(&end) {
            Some(kind) if one.thing.size <= WHOLE => std::fs::read(&real).map_or_else(|_| none(), |b| bytes(b, kind)),
            _ if pics::pictured(&end) => pics::large(&real).map_or_else(none, |b| bytes(b, "image/jpeg")),
            _ => none(),
        }),
        Ask::Film(_) => res(if pics::film(&end) { crate::stream::file(std::path::Path::new(&real), req).unwrap_or_else(status) } else { none() }),
        Ask::Page(n, _) => res(if end != "pdf" || one.thing.size > look::PDF { none() } else {
            std::fs::read(&real).ok().and_then(|b| crate::documents::pdf::page(&b, n, 1400).ok()).map_or_else(none, |b| bytes(b, "image/png"))
        }),
    }
}

/// Where the thing lies, when it can be opened: a file that is here and no link, and not only in the cloud.
fn open(one: &Arc<One>) -> Option<String> {
    let real = one.real();
    crate::pc::storage::places::line(&real).filter(|l| !l.folder() && !l.link() && !l.away()).map(|_| real)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_holds_a_key_and_never_a_path() {
        assert_eq!(read("/small/C-ABC123.png"), Some(Ask::Small("C-ABC123.png")));
        assert_eq!((read("/large/L-0123456789abcdef"), read("film/D-A1B2C3.mp4"), read("/page/3/C-ABC123.pdf")), (Some(Ask::Large("L-0123456789abcdef")), Some(Ask::Film("D-A1B2C3.mp4")), Some(Ask::Page(3, "C-ABC123.pdf"))));
        for bad in ["", "/", "/small", "/small/", r"/small/C:\Windows\win.ini", "/small/C-../../a.png", "/small/C-a/b.png", r"/small/C-a\b.png", "/small/C-a%2Fb.png", "/page/C-ABC123.pdf", "/page/-1/C-ABC123.pdf", "/page/9999999/C-ABC123.pdf", "/other/C-ABC123.png", "/small/2026-12-20/02_Files/a.png"] {
            assert_eq!(read(bad), None, "{bad}");
        }
    }

    #[test]
    fn what_is_not_in_the_list_is_not_found() {
        let said = Arc::new(std::sync::Mutex::new(None));
        let to = said.clone();
        answer(&Request::builder().uri("bin://localhost/large/Z-ABC123.png").body(vec![]).unwrap(), Box::new(move |r| *to.lock().unwrap() = Some(shut(r))));
        let r = said.lock().unwrap().take().unwrap();
        assert_eq!((r.status(), r.headers()[header::CACHE_CONTROL].to_str().unwrap()), (StatusCode::NOT_FOUND, "no-store"));
    }
}
