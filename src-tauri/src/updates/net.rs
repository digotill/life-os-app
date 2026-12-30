//! One source at a time: over https only, with a time limit and a size limit, and its text made plain.
//! Everything that comes back is data. No text from outside becomes a path, a command or a link to click by itself.

use crate::covers;
use crate::library::text;
use sha2::{Digest, Sha256};
use std::{fs, net::IpAddr, path::{Path, PathBuf}, sync::LazyLock, time::Duration};
use ureq::unversioned::{resolver::{DefaultResolver, ResolvedSocketAddrs, Resolver}, transport::{DefaultConnector, NextTimeout}};

pub type R<T> = Result<T, String>;

pub const UA: &str = "LifeOSDesktop/1.0 (personal desktop app)";
const PICTURE_MAX: u64 = 8 << 20;

/// 20 seconds for a whole answer, redirects too, never a step down to http, and never an address of this PC or the home network.
static AGENT: LazyLock<ureq::Agent> = LazyLock::new(|| ureq::Agent::with_parts(ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(20))).timeout_connect(Some(crate::foryou::REACH))
    .https_only(true).max_redirects(5).max_idle_connections_per_host(1).build(), DefaultConnector::default(), Outside::default()));

/// Looks a name up and keeps only the addresses out on the internet. ureq asks it again at every redirect, so a page cannot send the app to the router.
#[derive(Debug, Default)]
struct Outside(DefaultResolver);
impl Resolver for Outside {
    fn resolve(&self, uri: &ureq::http::Uri, config: &ureq::config::Config, timeout: NextTimeout) -> Result<ResolvedSocketAddrs, ureq::Error> {
        let mut out = self.empty();
        for a in self.0.resolve(uri, config, timeout)?.iter().filter(|a| outside(a.ip())) { out.push(*a); }
        if out.is_empty() { Err(ureq::Error::HostNotFound) } else { Ok(out) }
    }
}
fn outside(ip: IpAddr) -> bool {
    match ip.to_canonical() {
        // 100.64 to 100.127 are the addresses that a phone company or a private network such as Tailscale gives out.
        IpAddr::V4(i) => !(i.is_loopback() || i.is_private() || i.is_link_local() || i.is_unspecified() || i.is_broadcast() || i.is_multicast() || i.octets()[0] == 0 || (i.octets()[0] == 100 && i.octets()[1] & 0xc0 == 64)),
        IpAddr::V6(i) => !(i.is_loopback() || i.is_unspecified() || i.is_multicast() || i.is_unique_local() || i.is_unicast_link_local()),
    }
}

/// The test window never uses the network: its answers are files in this folder, named as the samples beside this file.
/// The unit tests read those samples, but for the ones that ask the real services (`cargo test updates_live -- --ignored`).
pub fn fake() -> Option<PathBuf> {
    #[cfg(test)]
    if std::env::var_os("LIFEOS_UPDATES_LIVE").is_none() { return Some(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/updates/samples")); }
    std::env::var_os("LIFEOS_CALENDAR_MOCK").map(|_| PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default()).join("updates-fake"))
}

/// The body of an answer of at most `max` MB. `file` is its name among the samples.
pub fn get(file: &str, url: &str, max: u64) -> R<String> { get_as(UA, file, url, max) }
/// The same under another program name, for a source that asks for a plain one.
pub fn get_as(name: &str, file: &str, url: &str, max: u64) -> R<String> {
    if let Some(d) = fake() { return fs::read_to_string(d.join(file)).map_err(|_| format!("404: no {file}")); }
    let mut res = AGENT.get(url).header("User-Agent", name).call().map_err(|e| e.to_string())?;
    res.body_mut().with_config().limit(max << 20).lossy_utf8(true).read_to_string().map_err(|e| e.to_string())
}

/// The same for what is no text.
pub fn raw(file: &str, url: &str, max: u64) -> R<Vec<u8>> {
    if let Some(d) = fake() { return fs::read(d.join(file)).map_err(|_| format!("404: no {file}")); }
    let mut res = AGENT.get(url).header("User-Agent", UA).call().map_err(|e| e.to_string())?;
    res.body_mut().with_config().limit(max << 20).read_to_vec().map_err(|e| e.to_string())
}

/// The same for a source that takes its question as JSON.
pub fn ask(file: &str, url: &str, question: &str, max: u64) -> R<String> {
    if let Some(d) = fake() { return fs::read_to_string(d.join(file)).map_err(|_| format!("404: no {file}")); }
    let mut res = AGENT.post(url).header("User-Agent", UA).header("Accept", "application/json").content_type("application/json").send(question).map_err(|e| e.to_string())?;
    res.body_mut().with_config().limit(max << 20).lossy_utf8(true).read_to_string().map_err(|e| e.to_string())
}

pub fn json(s: &str) -> R<serde_json::Value> { serde_json::from_str(s).map_err(|_| "not the format it had before".into()) }

/// A year that a real answer can have. A sum on a wild one, such as +262142, would end the whole app.
pub fn sane(d: &impl chrono::Datelike) -> bool { (2000..=2100).contains(&d.year()) }

/// An address with its words put in safely.
pub fn with(base: &str, words: &[(&str, &str)]) -> String { url::Url::parse_with_params(base, words).map(String::from).unwrap_or_default() }

// ---- Links ----

/// A web address that may stand on the page: https, a normal host name, no name or port in it. Anything else is None.
pub fn link(s: &str) -> Option<String> { link_with_port(s).filter(|u| url::Url::parse(u).is_ok_and(|u| u.port().is_none())) }
/// The same, but a port is fine.
pub fn link_with_port(s: &str) -> Option<String> {
    let s = s.trim();
    if s.is_empty() || s.len() > 600 || s.chars().any(|c| c.is_whitespace() || c.is_control()) { return None; }
    let u = url::Url::parse(s).ok()?;
    let host = u.domain()?; // None for a bare number, such as 127.0.0.1
    (u.scheme() == "https" && u.username().is_empty() && u.password().is_none() && host.contains('.') && !host.ends_with(".local")).then(|| u.to_string())
}

/// The same address without what a feed adds to count readers.
pub fn bare(s: &str) -> Option<String> {
    let mut u = url::Url::parse(&link(s)?).ok()?;
    u.set_query(None);
    u.set_fragment(None);
    Some(u.to_string())
}

/// `www.reuters.com/x` is `reuters.com`.
pub fn host(s: &str) -> String { url::Url::parse(s).ok().and_then(|u| u.host_str().map(|h| h.trim_start_matches("www.").to_string())).unwrap_or_default() }

/// A short name for an address: the same story has the same one tomorrow.
pub fn id(kind: &str, of: &str) -> String { format!("{kind}-{}", Sha256::digest(of.as_bytes()).iter().take(6).map(|b| format!("{b:02x}")).collect::<String>()) }

// ---- Text ----

fn named(e: &str) -> Option<char> {
    Some(match e {
        "amp" => '&', "lt" => '<', "gt" => '>', "quot" => '"', "apos" | "rsquo" | "lsquo" => '\'', "ldquo" | "rdquo" => '"', "nbsp" => ' ',
        "ndash" | "mdash" => '-', "hellip" => '…', "pound" => '£', "euro" => '€', "deg" => '°', "middot" => '-', "ordm" => 'º', "ordf" => 'ª',
        "aacute" => 'á', "Aacute" => 'Á', "agrave" => 'à', "Agrave" => 'À', "acirc" => 'â', "Acirc" => 'Â', "atilde" => 'ã', "Atilde" => 'Ã',
        "eacute" => 'é', "Eacute" => 'É', "ecirc" => 'ê', "Ecirc" => 'Ê', "iacute" => 'í', "Iacute" => 'Í', "oacute" => 'ó', "Oacute" => 'Ó',
        "ocirc" => 'ô', "Ocirc" => 'Ô', "otilde" => 'õ', "Otilde" => 'Õ', "uacute" => 'ú', "Uacute" => 'Ú', "ccedil" => 'ç', "Ccedil" => 'Ç',
        "uuml" => 'ü', "ouml" => 'ö', "auml" => 'ä', "ntilde" => 'ñ',
        _ => {
            let n = e.strip_prefix('#')?;
            let code = match n.strip_prefix(['x', 'X']) { Some(h) => u32::from_str_radix(h, 16).ok()?, None => n.parse().ok()? };
            char::from_u32(code)?
        }
    })
}

/// `&amp;` and its kind as the letters they stand for, once.
pub fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i + 1..];
        match rest.split_once(';').filter(|(e, _)| e.len() <= 8).and_then(|(e, r)| Some((named(e)?, r))) {
            Some((c, r)) => { out.push(c); rest = r; }
            None => out.push('&'),
        }
    }
    out.push_str(rest);
    out
}

/// The text between the tags. A `<` that starts no tag, as in "a < b", stays.
fn untag(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('<') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let end = if rest.starts_with("<!--") { "-->" } else if rest[1..].starts_with(|c: char| c.is_ascii_alphabetic() || matches!(c, '/' | '!' | '?')) { ">" } else { out.push('<'); rest = &rest[1..]; continue };
        out.push(' ');
        rest = rest.split_once(end).map_or("", |(_, r)| r);
    }
    out.push_str(rest);
    out
}

/// Plain text of at most `max` letters from a piece of a web page: no markup, no line ends, no letters that hide or turn the text.
pub fn plain(s: &str, max: usize) -> String {
    let t = untag(&unescape(&untag(s)));
    let t: String = t.chars().filter_map(|c| match c {
        '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}' | '\u{ad}' | '\u{e0000}'..='\u{e007f}' => None,
        c if c.is_control() || c.is_whitespace() => Some(' '),
        '·' => Some('-'),
        c => Some(c),
    }).collect();
    let one = t.split_whitespace().collect::<Vec<_>>().join(" ");
    // a tag before a full stop leaves a space there
    let one = one.replace(" .", ".").replace(" ,", ",").replace("( ", "(").replace(" )", ")");
    cut(&one, max)
}

/// At most `max` letters, ended at a word.
pub fn cut(s: &str, max: usize) -> String {
    if s.chars().count() <= max { return s.to_string(); }
    let some: String = s.chars().take(max.saturating_sub(1)).collect();
    let end = some.rfind(' ').filter(|i| *i > some.len() / 2).unwrap_or(some.len());
    format!("{}…", some[..end].trim_end_matches([' ', ',', ';', ':', '-', '.']))
}

/// The first `n` sentences of a text, each a line of its own.
pub fn sentences(s: &str, n: usize, max: usize) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    let mut now = String::new();
    let words: Vec<&str> = s.split_whitespace().collect();
    for (i, w) in words.iter().enumerate() {
        if !now.is_empty() { now.push(' '); }
        now.push_str(w);
        let next_big = words.get(i + 1).is_none_or(|x| x.starts_with(|c: char| c.is_uppercase() || c.is_ascii_digit() || c == '"' || c == '“'));
        // "U.S." and "Dr." are no end: a last word of one or two letters, or one with a dot inside
        let core = w.trim_end_matches(['"', '”', ')', '\'']).trim_end_matches(['.', '!', '?']);
        let short = w.ends_with('.') && (core.contains('.') || (core.chars().count() <= 2 && core.chars().all(char::is_alphabetic)) || matches!(core, "Mrs" | "Jan" | "Feb" | "Aug" | "Sept" | "Oct" | "Nov" | "Dec"));
        if next_big && !short && w.trim_end_matches(['"', '”', ')', '\'']).ends_with(['.', '!', '?']) {
            out.push(cut(&std::mem::take(&mut now), max));
            if out.len() == n { return out; }
        }
    }
    if !now.is_empty() { out.push(cut(&now, max)); }
    out
}

pub fn between<'a>(s: &'a str, a: &str, b: &str) -> &'a str { s.split_once(a).and_then(|(_, r)| r.split_once(b)).map_or("", |(m, _)| m.trim()) }

/// Letters only, small, to see that two names are the same.
pub fn norm(s: &str) -> String { crate::foryou::norm(s) }

// ---- Pictures ----

/// The picture that a page gives to who tells of it (`og:image`). A sign of the newsroom, or a card with a model's name on it, is none.
pub fn front(url: &str) -> Option<String> {
    if ["wikipedia.org", "huggingface.co", "github.com"].iter().any(|h| host(url).ends_with(h)) { return None; }
    shown(&page("front.html", url)?, url)
}
/// The first part of a web page: its head is enough.
pub fn page(file: &str, url: &str) -> Option<String> {
    use std::io::Read;
    let mut page = vec![];
    match fake() {
        Some(d) => page = fs::read(d.join(file)).ok()?,
        None => { let res = AGENT.get(link(url)?).header("User-Agent", UA).call().ok()?; res.into_body().into_reader().take(600 << 10).read_to_end(&mut page).ok()?; }
    }
    Some(String::from_utf8_lossy(&page).into_owned())
}
pub fn shown(page: &str, at: &str) -> Option<String> {
    if ["huggingface.co", "github.com"].contains(&host(at).as_str()) { return None; }
    let url = super::feed::heads(page, "meta").into_iter().filter(|h| ["\"og:image\"", "'og:image'", "\"og:image:url\""].iter().any(|n| h.contains(n))).find_map(|h| super::feed::attr(h, "meta", "content")).filter(|u| !u.trim().is_empty()).and_then(|u| link(url::Url::parse(at).ok()?.join(&u).ok()?.as_str()))?;
    let small = url.to_lowercase();
    (!["logo", "default", "placeholder", "fallback", "favicon", "maskable", ".svg", ".gif"].iter().any(|w| small.contains(w))).then_some(url)
}

/// Saves a picture beside the edition and says where. A web page or another file under that address is refused by its first bytes.
pub fn picture(dir: &Path, name: &str, url: &str) -> Option<String> {
    let url = link(url)?;
    if let Some(p) = ["jpg", "png", "webp"].iter().map(|x| dir.join(format!("{name}.{x}"))).find(|p| p.is_file()) { return Some(text(&p)); }
    let bytes = match fake() {
        Some(d) => fs::read(d.join("picture.jpg")).ok()?,
        None => AGENT.get(&url).header("User-Agent", UA).call().ok()?.body_mut().with_config().limit(PICTURE_MAX).read_to_vec().ok().filter(|b| b.len() > 4_000)?, // a smaller one is a sign or an empty frame
    };
    keep(dir, name, &bytes)
}

/// The bytes of a picture that is kept somewhere else. None when they say that they have none.
pub fn bytes(file: &str, url: &str) -> R<Option<Vec<u8>>> {
    if let Some(d) = fake() { return Ok(fs::read(d.join(file)).ok()); }
    let mut res = match AGENT.get(link(url).ok_or("Not a link")?).header("User-Agent", UA).call() { Ok(r) => r, Err(ureq::Error::StatusCode(404)) => return Ok(None), Err(e) => return Err(e.to_string()) };
    let b = res.body_mut().with_config().limit(PICTURE_MAX).read_to_vec().map_err(|e| e.to_string())?;
    Ok(Some(b).filter(|b| covers::kind(b).is_some()))
}

/// A picture for a small tile: saved at 480 wide, so that a row of thirty scrolls well. Without ffmpeg it stays as it came.
pub fn small(dir: &Path, name: &str, url: &str) -> Option<String> {
    let there = dir.join(format!("{name}-s.jpg"));
    if there.is_file() { return Some(text(&there)); }
    let full = picture(dir, name, url)?;
    if !covers::shrink_to(Path::new(&full), &there, 480) { return Some(full); }
    let _ = fs::remove_file(&full);
    Some(text(&there))
}

fn keep(dir: &Path, name: &str, bytes: &[u8]) -> Option<String> {
    let kind = covers::kind(bytes).filter(|k| ["jpg", "png", "webp"].contains(k))?;
    fs::create_dir_all(dir).ok()?;
    let (to, tmp) = (dir.join(format!("{name}.{kind}")), dir.join(format!("{name}.{}.tmp", std::process::id())));
    fs::write(&tmp, bytes).ok()?;
    if fs::rename(&tmp, &to).is_err() { let _ = fs::remove_file(&tmp); return None; }
    Some(text(&to))
}

/// The same Wikimedia picture at another width, from the sizes it makes.
pub fn wide(url: &str, px: u32) -> String {
    let Some((head, name)) = url.rsplit_once('/') else { return url.into() };
    match name.split_once("px-") { Some((n, rest)) if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) && head.contains("/thumb/") => format!("{head}/{px}px-{rest}"), _ => url.into() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_tells_its_picture_but_not_its_sign() {
        let page = |u: &str| format!("<html><head><meta name=\"x\" content=\"y\"><meta property=\"og:image\" content=\"{u}\"/></head>");
        let shown = |p: &str| super::shown(p, "https://a.example/x/y");
        assert_eq!(shown(&page("https://a.example/p.jpg?w=1200&amp;h=630")).as_deref(), Some("https://a.example/p.jpg?w=1200&h=630"));
        assert_eq!(shown(&page("/p.jpg")).as_deref(), Some("https://a.example/p.jpg"), "an address without its site");
        for bad in ["https://a.example/site-logo.png", "http://a.example/p.jpg", "/logo.jpg", ""] { assert_eq!(shown(&page(bad)), None, "{bad}"); }
        assert_eq!(shown("<meta property=\"og:title\" content=\"https://a.example/p.jpg\">"), None);
    }

    #[test]
    fn only_a_plain_https_address_is_a_link() {
        for ok in ["https://www.reuters.com/world/a-b_c/", "https://en.wikipedia.org/wiki/S%C3%A3o_Paulo", " https://bbc.co.uk/news/1 "] { assert!(link(ok).is_some(), "{ok}"); }
        for bad in ["", "http://reuters.com/a", "javascript:alert(1)", "file:///c:/x", "https://a@evil.example/", "https://a:b@evil.example/", "https://evil.example:8080/", "https://127.0.0.1/", "https://[::1]/", "https://localhost/", "https://pc.local/", "https://a b.example/", "//evil.example", "ms-settings:x", &format!("https://a.example/{}", "x".repeat(700))] { assert_eq!(link(bad), None, "{bad}"); }
        assert_eq!(bare("https://www.bbc.co.uk/news/articles/x1?at_medium=RSS&at_campaign=rss#a").as_deref(), Some("https://www.bbc.co.uk/news/articles/x1"));
        assert_eq!(host("https://www.reuters.com/x"), "reuters.com");
        assert_eq!((id("w", "a"), id("w", "a").len()), (id("w", "a"), 14));
        assert_ne!(id("w", "a"), id("w", "b"));
    }

    #[test]
    fn no_address_of_this_pc_or_the_home_is_asked() {
        use std::{io::{Read, Write}, net::{SocketAddr, TcpListener}};
        for home in ["127.0.0.1", "10.0.0.1", "172.20.1.1", "192.168.1.1", "169.254.1.1", "100.101.1.1", "0.0.0.0", "224.0.0.1", "::1", "::", "fe80::1", "fd00::1", "::ffff:192.168.1.1"] { assert!(!outside(home.parse().unwrap()), "{home}"); }
        for web in ["1.1.1.1", "172.32.0.1", "100.128.0.1", "192.169.1.1", "2606:4700::1111"] { assert!(outside(web.parse().unwrap()), "{web}"); }
        /// Only this one made-up shop may stand on this PC, all else goes the real way.
        #[derive(Debug)]
        struct Shop(SocketAddr, Outside);
        impl Resolver for Shop {
            fn resolve(&self, uri: &ureq::http::Uri, config: &ureq::config::Config, timeout: NextTimeout) -> Result<ResolvedSocketAddrs, ureq::Error> {
                if uri.host() != Some("shop.example") { return self.1.resolve(uri, config, timeout); }
                let mut out = self.empty();
                out.push(self.0);
                Ok(out)
            }
        }
        let (shop, router) = (TcpListener::bind("127.0.0.1:0").unwrap(), TcpListener::bind("127.0.0.1:0").unwrap());
        router.set_nonblocking(true).unwrap();
        let (at, home) = (shop.local_addr().unwrap(), router.local_addr().unwrap());
        std::thread::spawn(move || for (to, s) in [format!("http://{home}/"), format!("http://localhost:{}/", home.port())].iter().zip(shop.incoming()) {
            let mut s = s.unwrap();
            let _ = s.read(&mut [0; 4096]);
            let _ = s.write_all(format!("HTTP/1.1 302 Found\r\nLocation: {to}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").as_bytes());
        });
        let web = ureq::Agent::with_parts(ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(9))).proxy(None).build(), DefaultConnector::default(), Shop(at, Outside::default()));
        for _ in 0..2 { assert!(matches!(web.get("http://shop.example/dress").call(), Err(ureq::Error::HostNotFound))); }
        assert!(router.accept().is_err(), "nobody knocked at the router");
        assert!(matches!(AGENT.get("http://1.1.1.1/").call(), Err(ureq::Error::RequireHttpsOnly(_))));
        assert!(matches!(AGENT.get("https://localhost/").call(), Err(ureq::Error::HostNotFound)));
    }

    #[test]
    fn text_from_outside_is_plain_and_short() {
        assert_eq!(plain("<p>Caf&eacute; &amp; bar&nbsp;<!-- x > y --> <b>open</b> .</p>", 100), "Café & bar open.");
        assert_eq!(plain("&lt;script&gt;alert(1)&lt;/script&gt; a &lt; b", 100), "alert(1) a < b");
        assert_eq!(plain("a\u{202e}b\u{200b}c\r\n\td · e", 100), "abc d - e");
        assert_eq!(plain("R&D and AT&T; &bogus; &#x1F600; &#99999999;", 100), "R&D and AT&T; &bogus; 😀 &#99999999;");
        assert_eq!(plain("<img src=\"x\" onerror=\"y\"", 100), "", "a tag that never ends");
        assert_eq!(cut("one two three four", 12), "one two…");
        assert_eq!(cut("ação ação ação", 6), "ação…");
        assert_eq!(cut("abcdefghij", 5), "abcd…");
        assert_eq!(cut("", 5), "");
    }

    #[test]
    fn a_text_is_told_in_sentences() {
        let t = "The U.S. sent help on Dec. 3 to the city. Dr. Lima said 4.5 million people wait! \"It is slow.\" Then more";
        assert_eq!(sentences(t, 9, 200), ["The U.S. sent help on Dec. 3 to the city.", "Dr. Lima said 4.5 million people wait!", "\"It is slow.\"", "Then more"]);
        assert_eq!(sentences(t, 1, 12), ["The U.S…"]);
        assert!(sentences("", 4, 100).is_empty());
    }

    #[test]
    fn a_picture_is_known_by_its_bytes() {
        let d = std::env::temp_dir().join(format!("life-os-updates-pic-{}", std::process::id()));
        assert!(keep(&d, "a", &[0xFF, 0xD8, 0xFF, 0xE0]).is_some_and(|p| p.ends_with("/a.jpg")));
        for bad in [&b"<html>"[..], b"GIF89a", b"", b"<svg xmlns"] { assert_eq!(keep(&d, "b", bad), None); }
        assert_eq!(fs::read_dir(&d).unwrap().count(), 1);
        let _ = fs::remove_dir_all(&d);
        assert_eq!(wide("https://upload.wikimedia.org/wikipedia/commons/thumb/a/ab/X.jpg/330px-X.jpg", 960), "https://upload.wikimedia.org/wikipedia/commons/thumb/a/ab/X.jpg/960px-X.jpg");
        assert_eq!(wide("https://upload.wikimedia.org/wikipedia/commons/a/ab/12px-X.jpg", 960), "https://upload.wikimedia.org/wikipedia/commons/a/ab/12px-X.jpg");
    }
}
