//! A small HTTP/1.1 server on 127.0.0.1 and nothing else: one thread per connection, with a cap,
//! time limits and size limits. It knows nothing about Life OS; routes.rs decides every answer.

use std::{
    collections::BTreeMap,
    fs::File,
    io::{self, Read, Seek, SeekFrom, Write},
    net::{Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream},
    path::PathBuf,
    sync::{atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering}, Arc, Mutex},
    time::{Duration, Instant},
};

const HEAD_MAX: usize = 16 * 1024;
const CONNS: usize = 96;
/// Of those, connections whose last request did not come from a paired phone. One more closes the oldest,
/// so a device that is not paired cannot take every place.
const STRANGERS: usize = 24;
const HEAD_TIME: Duration = Duration::from_secs(20);

#[derive(Debug, Default)]
pub struct Head { pub method: String, pub path: String, pub headers: Vec<(String, String)> }

impl Head {
    /// The first header of that name; names ignore case.
    pub fn header(&self, name: &str) -> Option<&str> { self.headers.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str()) }
    fn count(&self, name: &str) -> usize { self.headers.iter().filter(|(n, _)| n.eq_ignore_ascii_case(name)).count() }
}

pub enum Body {
    Bytes(Vec<u8>),
    /// `len` bytes of the file from `start`, read as they are sent.
    File { path: PathBuf, start: u64, len: u64 },
    /// Writes until it returns; the connection closes after it.
    Stream(Box<dyn FnOnce(&mut dyn Write, &dyn Fn() -> bool) + Send>),
}

pub struct Response { pub status: u16, pub headers: Vec<(&'static str, String)>, pub body: Body }

impl Response {
    pub fn new(status: u16, kind: &str, body: Vec<u8>) -> Self { Self { status, headers: vec![("Content-Type", kind.to_string())], body: Body::Bytes(body) } }
    pub fn text(status: u16, t: &str) -> Self { Self::new(status, "text/plain; charset=utf-8", t.into()) }
    pub fn with(mut self, name: &'static str, value: impl Into<String>) -> Self { self.headers.push((name, value.into())); self }
}

/// One of a few places, given back when it is dropped.
pub struct Slot(Arc<AtomicUsize>);
impl Slot {
    pub fn take(n: &Arc<AtomicUsize>, max: usize) -> Option<Slot> {
        let slot = Slot(n.clone());
        (n.fetch_add(1, Ordering::SeqCst) < max).then_some(slot)
    }
}
impl Drop for Slot { fn drop(&mut self) { self.0.fetch_sub(1, Ordering::SeqCst); } }

/// What routes.rs says after seeing the head: answer now, or read a body of at most this many bytes.
pub enum Step { Answer(Response), Read(usize) }

pub trait Site: Send + Sync + 'static {
    fn head(&self, head: &Head) -> Step;
    fn answer(&self, head: &Head, body: Vec<u8>) -> Response;
    /// Is this from a paired phone? Asked at each request, and each second while a file is on its way.
    fn still(&self, _head: &Head) -> bool { true }
    /// A body over this many bytes is big, and this many big ones are taken at once.
    fn big(&self) -> (usize, usize) { (usize::MAX, 0) }
    /// On every answer.
    fn always(&self) -> Vec<(&'static str, String)>;
}

fn reason(status: u16) -> &'static str {
    match status { 200 => "OK", 204 => "No Content", 206 => "Partial Content", 303 => "See Other", 400 => "Bad Request", 401 => "Unauthorized", 403 => "Forbidden", 404 => "Not Found", 405 => "Method Not Allowed", 413 => "Content Too Large", 416 => "Range Not Satisfiable", 421 => "Misdirected Request", 503 => "Service Unavailable", _ => "Error" }
}

/// Every open connection, oldest first, and whether a paired phone is on it.
type Live = Arc<Mutex<BTreeMap<u64, (TcpStream, bool)>>>;

/// A running server. Dropping it closes the port and every open connection.
pub struct Server { pub port: u16, stop: Arc<AtomicBool>, live: Live, thread: Option<std::thread::JoinHandle<()>> }

impl Server {
    /// Always 127.0.0.1: no other address can be asked for.
    pub fn start(port: u16, site: Arc<dyn Site>) -> io::Result<Server> {
        let listener = TcpListener::bind(SocketAddr::from((Ipv4Addr::LOCALHOST, port)))?;
        let port = listener.local_addr()?.port();
        let stop = Arc::new(AtomicBool::new(false));
        let live: Live = Default::default();
        let (s, l) = (stop.clone(), live.clone());
        let thread = std::thread::Builder::new().name("link".into()).spawn(move || {
            let n = AtomicU64::new(0);
            let big = Arc::new(AtomicUsize::new(0));
            for conn in listener.incoming() {
                if s.load(Ordering::SeqCst) { break; }
                let Ok(conn) = conn else { std::thread::sleep(Duration::from_millis(100)); continue };
                let id = n.fetch_add(1, Ordering::SeqCst);
                {
                    let mut open = l.lock().unwrap_or_else(|e| e.into_inner());
                    let strangers: Vec<u64> = open.iter().filter(|(_, (_, known))| !known).map(|(id, _)| *id).collect();
                    if strangers.len() >= STRANGERS && let Some((c, _)) = open.remove(&strangers[0]) { let _ = c.shutdown(Shutdown::Both); }
                    if open.len() >= CONNS { continue; } // dropped, so closed
                    let Ok(c) = conn.try_clone() else { continue };
                    open.insert(id, (c, false));
                }
                let (site, s2, l2, big) = (site.clone(), s.clone(), l.clone(), big.clone());
                let started = std::thread::Builder::new().stack_size(1 << 20).spawn(move || {
                    let known = |yes: bool| if let Some(c) = l2.lock().unwrap_or_else(|e| e.into_inner()).get_mut(&id) { c.1 = yes };
                    let _ = serve(conn, &*site, &s2, &known, &big);
                    l2.lock().unwrap_or_else(|e| e.into_inner()).remove(&id);
                });
                if started.is_err() { l.lock().unwrap_or_else(|e| e.into_inner()).remove(&id); }
            }
        })?;
        Ok(Server { port, stop, live, thread: Some(thread) })
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect_timeout(&SocketAddr::from((Ipv4Addr::LOCALHOST, self.port)), Duration::from_secs(1)); // wakes the accept
        if let Some(t) = self.thread.take() { let _ = t.join(); }
        for c in self.live.lock().unwrap_or_else(|e| e.into_inner()).values() { let _ = c.0.shutdown(Shutdown::Both); }
    }
}

/// Reads one request head. `rest` keeps what came after it. None: the other side is done.
fn read_head(c: &mut TcpStream, rest: &mut Vec<u8>) -> io::Result<Option<(Head, u8)>> {
    let since = Instant::now();
    loop {
        let mut headers = [httparse::EMPTY_HEADER; 64];
        let mut r = httparse::Request::new(&mut headers);
        match r.parse(rest) {
            Ok(httparse::Status::Complete(used)) => {
                let head = Head {
                    method: r.method.unwrap_or("").to_string(),
                    path: r.path.unwrap_or("").to_string(),
                    headers: r.headers.iter().map(|h| (h.name.to_string(), String::from_utf8_lossy(h.value).into_owned())).collect(),
                };
                let version = r.version.unwrap_or(0);
                rest.drain(..used);
                return Ok(Some((head, version)));
            }
            Ok(httparse::Status::Partial) if rest.len() < HEAD_MAX && since.elapsed() < HEAD_TIME => {
                let mut buf = [0u8; 4096];
                let n = c.read(&mut buf)?;
                if n == 0 { return Ok(None); }
                rest.extend_from_slice(&buf[..n]);
            }
            _ => return Err(io::ErrorKind::InvalidData.into()),
        }
    }
}

/// Exactly `n` bytes: first what is already read, then from the connection.
fn take(c: &mut TcpStream, rest: &mut Vec<u8>, n: usize, since: Instant) -> io::Result<Vec<u8>> {
    while rest.len() < n {
        if since.elapsed() > Duration::from_secs(120) { return Err(io::ErrorKind::TimedOut.into()); }
        let mut buf = [0u8; 64 * 1024];
        let got = c.read(&mut buf)?;
        if got == 0 { return Err(io::ErrorKind::UnexpectedEof.into()); }
        rest.extend_from_slice(&buf[..got]);
    }
    let tail = rest.split_off(n);
    Ok(std::mem::replace(rest, tail))
}

fn line(c: &mut TcpStream, rest: &mut Vec<u8>, since: Instant) -> io::Result<String> {
    loop {
        if let Some(i) = rest.windows(2).position(|w| w == b"\r\n") {
            let tail = rest.split_off(i + 2);
            let l = String::from_utf8_lossy(&std::mem::replace(rest, tail)[..i]).into_owned();
            return Ok(l);
        }
        if rest.len() > 256 || since.elapsed() > Duration::from_secs(120) { return Err(io::ErrorKind::InvalidData.into()); }
        let mut buf = [0u8; 4096];
        let got = c.read(&mut buf)?;
        if got == 0 { return Err(io::ErrorKind::UnexpectedEof.into()); }
        rest.extend_from_slice(&buf[..got]);
    }
}

/// The body by Content-Length or chunks. Ok(None): over `max`.
fn read_body(c: &mut TcpStream, rest: &mut Vec<u8>, length: Option<usize>, chunked: bool, max: usize) -> io::Result<Option<Vec<u8>>> {
    let since = Instant::now();
    if !chunked {
        let n = length.unwrap_or(0);
        return if n > max { Ok(None) } else { take(c, rest, n, since).map(Some) };
    }
    let mut body = vec![];
    loop {
        let l = line(c, rest, since)?;
        let size = l.split(';').next().unwrap_or("").trim();
        if !size.bytes().all(|b| b.is_ascii_hexdigit()) { return Err(io::ErrorKind::InvalidData.into()); }
        let n = usize::from_str_radix(size, 16).map_err(|_| io::Error::from(io::ErrorKind::InvalidData))?;
        if n == 0 {
            while !line(c, rest, since)?.is_empty() {} // trailers
            return Ok(Some(body));
        }
        if n > max || body.len() + n > max { return Ok(None); }
        body.extend(take(c, rest, n, since)?);
        if !line(c, rest, since)?.is_empty() { return Err(io::ErrorKind::InvalidData.into()); }
    }
}

/// Closing while bytes wait unread would throw the answer away on the other side, so they are read and dropped, for a moment.
fn turn_away(c: &mut TcpStream, site: &dyn Site, head: &Head, res: Response, stop: &AtomicBool) -> io::Result<()> {
    send(c, site, head, res, true, stop)?;
    c.shutdown(Shutdown::Write)?;
    c.set_read_timeout(Some(Duration::from_millis(500)))?;
    let (since, mut buf) = (Instant::now(), [0u8; 16 * 1024]);
    while since.elapsed() < Duration::from_secs(2) && c.read(&mut buf)? > 0 {}
    Ok(())
}

fn serve(mut c: TcpStream, site: &dyn Site, stop: &AtomicBool, known: &dyn Fn(bool), big: &Arc<AtomicUsize>) -> io::Result<()> {
    c.set_read_timeout(Some(Duration::from_secs(30)))?;
    c.set_write_timeout(Some(Duration::from_secs(60)))?;
    let _ = c.set_nodelay(true);
    let mut rest = vec![];
    while !stop.load(Ordering::SeqCst) {
        let Some((head, version)) = read_head(&mut c, &mut rest)? else { break };
        // One Host, one way to say how long the body is: anything else is turned away.
        let chunked = head.header("transfer-encoding").map(|t| t.eq_ignore_ascii_case("chunked"));
        let length = head.header("content-length").map(|v| if v.bytes().all(|b| b.is_ascii_digit()) { v.parse::<usize>().map_err(drop) } else { Err(()) });
        let bad = version != 1 || head.count("host") != 1 || head.count("content-length") > 1 || head.count("transfer-encoding") > 1
            || chunked == Some(false) || (chunked.is_some() && length.is_some()) || matches!(length, Some(Err(_)));
        if bad { return turn_away(&mut c, site, &head, Response::text(400, "Bad request"), stop); }
        known(site.still(&head));
        let length = length.and_then(Result::ok);
        let has_body = chunked.is_some() || length.is_some_and(|n| n > 0);
        let close = head.header("connection").is_some_and(|v| v.eq_ignore_ascii_case("close"));
        let res = match site.head(&head) {
            Step::Answer(r) if has_body => return turn_away(&mut c, site, &head, r, stop),
            Step::Answer(r) => r,
            Step::Read(max) => {
                let (size, places) = site.big();
                // In chunks nobody says how long it is, so it counts as the most it may be.
                let _slot = match length.unwrap_or(if chunked.is_some() { max } else { 0 }).min(max) > size {
                    true => match Slot::take(big, places) { Some(s) => Some(s), None => return turn_away(&mut c, site, &head, Response::text(503, "Busy"), stop) },
                    false => None,
                };
                if head.header("expect").is_some_and(|v| v.eq_ignore_ascii_case("100-continue")) && length.is_none_or(|n| n <= max) {
                    c.write_all(b"HTTP/1.1 100 Continue\r\n\r\n")?;
                }
                match read_body(&mut c, &mut rest, length, chunked.is_some(), max)? {
                    Some(body) => site.answer(&head, body),
                    None => return turn_away(&mut c, site, &head, Response::text(413, "Too large"), stop),
                }
            }
        };
        let close = close || matches!(res.body, Body::Stream(_));
        send(&mut c, site, &head, res, close, stop)?;
        if close { break; }
    }
    Ok(())
}

fn send(c: &mut TcpStream, site: &dyn Site, head: &Head, res: Response, close: bool, stop: &AtomicBool) -> io::Result<()> {
    let mut out = format!("HTTP/1.1 {} {}\r\n", res.status, reason(res.status));
    let length = match &res.body { Body::Bytes(b) => Some(b.len() as u64), Body::File { len, .. } => Some(*len), Body::Stream(_) => None };
    if let Some(n) = length { out += &format!("Content-Length: {n}\r\n"); }
    if close { out += "Connection: close\r\n"; }
    for (name, value) in res.headers.iter().cloned().chain(site.always()) {
        if value.contains(['\r', '\n']) { continue; } // never a header of someone else's making
        out += &format!("{name}: {value}\r\n");
    }
    out += "\r\n";
    c.write_all(out.as_bytes())?;
    if head.method == "HEAD" { return Ok(()); }
    match res.body {
        Body::Bytes(b) => c.write_all(&b)?,
        Body::File { path, start, len } => {
            let mut f = File::open(path)?;
            f.seek(SeekFrom::Start(start))?;
            let (mut f, mut left, mut asked) = (f.take(len), len, Instant::now());
            let mut buf = vec![0u8; (256 * 1024).min(len as usize)];
            while left > 0 {
                let n = f.read(&mut buf)?;
                // A short file would leave the other side waiting for the rest, so it is an error.
                if n == 0 { return Err(io::ErrorKind::UnexpectedEof.into()); }
                c.write_all(&buf[..n])?;
                left -= n as u64;
                if asked.elapsed() >= Duration::from_secs(1) {
                    if !site.still(head) { return Err(io::ErrorKind::PermissionDenied.into()); }
                    asked = Instant::now();
                }
            }
        }
        Body::Stream(f) => {
            // A page that is gone ends its stream within a second, not at the next line to it.
            let other = c.try_clone()?;
            other.set_read_timeout(Some(Duration::from_millis(1)))?;
            let here = || match other.peek(&mut [0]) { Ok(n) => n > 0, Err(e) => matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut) };
            f(c, &|| !stop.load(Ordering::SeqCst) && here())
        }
    }
    c.flush()
}
