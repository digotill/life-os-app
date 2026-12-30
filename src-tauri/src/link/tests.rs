//! Each refusal, asked over a real connection to the server, with a made-up app behind it.

use super::*;
use crate::link::http::Server;
use std::io::Read;
use std::net::TcpStream;
use std::sync::Mutex;

struct Rig { server: Server, store: Arc<Store>, token: String, home: PathBuf, ran: Arc<Mutex<Vec<String>>>, changes: Arc<AtomicU64>, heard: Arc<Heard> }

fn rig() -> Rig {
    let store = Arc::new(crate::link::store::scratch("http"));
    let token = store.pair(&store.pair_start().unwrap(), "test phone").unwrap();
    let home = store.dir.join("OneDrive");
    for f in ["02_Files/Pictures/Photos/2026/2026-07/a.jpg", "02_Files/Pictures/Photos/_private/secret.jpg", "02_Files/Pictures/Photos/_private/clips/Halo/secret.mp4", "02_Files/Media/b.mp4", "02_Files/page.html", "03_Gaming/unlisted.jpg"] {
        let p = home.join(f.replace('/', "\\"));
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, "0123456789").unwrap();
    }
    let ran: Arc<Mutex<Vec<String>>> = Default::default();
    let changes = Arc::new(AtomicU64::new(0));
    let heard: Arc<Heard> = Default::default();
    let listed = home.join("02_Files");
    let log = ran.clone();
    let ways = Ways {
        asset: Box::new(|p| match p {
            "/index.html" | "/todo" => Some((b"<html><script>boot()</script><script type=\"module\" src=\"/_app/a.js\"></script></html>".to_vec(), "text/html".into())),
            "/phone/pair.html" => Some((b"<html><script>pair()</script></html>".to_vec(), "text/html".into())),
            "/_app/a.js" => Some((b"1".to_vec(), "text/javascript".into())),
            "/manifest.webmanifest" => Some((b"{}".to_vec(), "text/html".into())),
            _ => Some((b"<html></html>".to_vec(), "text/html".into())),
        }),
        assets: Box::new(|| vec!["/index.html".into(), "/_app/a.js".into(), "/sw.js".into()]),
        scope: Box::new(move |p| std::fs::canonicalize(&listed).is_ok_and(|l| p.starts_with(l))),
        call: Box::new(move |cmd, args| {
            log.lock().unwrap().push(cmd.to_string());
            Some(match cmd {
                "bin_list" => Ok(json!([
                    { "kept": "d/a.jpg", "from": "02_Files/Pictures/Photos/2026", "why": "deleted in Life OS photos" },
                    { "kept": "d/groceries.lines.json", "from": "01_Personal/Life OS", "why": "put away in Life OS groceries" },
                    { "kept": "d/run.ps1", "from": "00_Code/Tools", "why": "old script" },
                    { "kept": "d/task.ps1", "from": ".claude/machine-tasks", "why": "deleted in Life OS notes" },
                    { "kept": "d/b.ps1", "from": "01_Personal/Life OS/../../.claude", "why": "cleared in Life OS meals" },
                    { "kept": "d/s.jpg", "from": "02_Files/Pictures/Photos/_private", "why": "deleted in Life OS photos" },
                    { "kept": "d/n.lines.json", "from": "01_Personal/Life OS/_body", "name": "body.md", "why": "deleted in Life OS notes" },
                    { "kept": "d/o.lines.json", "from": "01_Personal/Life OS", "name": "_own.md", "why": "deleted in Life OS notes" },
                    { "kept": "d/r.jpg", "from": "02_Files/Pictures/Photos/_review", "name": "r.jpg", "why": "deleted in Life OS photos" },
                    { "kept": "review-bin/d/w.jpg", "from": "Life OS Desktop review/2024/2024-08", "name": "w.jpg", "why": "deleted in Life OS Desktop review" },
                ])),
                "dict_words" => Ok(json!({ "path": "C:/x/words.md", "last": "what he said", "fixes": [] })),
                "read_day" => Ok(json!({ "top": [], "date": args["date"] })), "settings_info" => Ok(json!({ "version": "1", "tasks": { "waiting": [{ "text": "a script" }] } })), "plan_item_add" => Ok(Value::Null), "gym_sessions" => Ok(json!([{ "date": "2026-07-13", "exercises": [] }, { "date": "2026-07-14", "n": 0, "exercises": [{ "sets": [{ "kg": 60.0, "reps": 5, "pr": true }] }] }])), "money_remove" => Err(json!("No.")), _ => Ok(json!(cmd)) })
        }),
    };
    let store2 = store.clone();
    let phones = |port| Phones { store: store2.clone(), uploads: Uploads::new(store2.dir.join("upload")), port, host: "laptop.tail12.ts.net".into(), home: home.clone(), changes: changes.clone(), heard: heard.clone(), ways, streams: Default::default(), large: Default::default() };
    // The port is only known once bound, so the server is asked for a free one first.
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let server = Server::start(port, Arc::new(phones(port))).unwrap();
    Rig { server, store, token, home, ran, changes, heard }
}

/// Sends the bytes and reads until the server closes.
fn raw(port: u16, request: &str) -> (u16, String) {
    let mut c = TcpStream::connect(("127.0.0.1", port)).unwrap();
    c.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
    let _ = std::io::Write::write_all(&mut c, request.as_bytes());
    let mut out = vec![];
    let _ = c.read_to_end(&mut out);
    let out = String::from_utf8_lossy(&out).into_owned();
    (out.split_whitespace().nth(1).and_then(|s| s.parse().ok()).unwrap_or(0), out)
}

impl Rig {
    fn host(&self) -> String { format!("127.0.0.1:{}", self.server.port) }
    fn get(&self, path: &str, more: &str) -> (u16, String) {
        raw(self.server.port, &format!("GET {path} HTTP/1.1\r\nHost: {}\r\nCookie: __Host-lifeos={}\r\n{more}Connection: close\r\n\r\n", self.host(), self.token))
    }
    fn post(&self, path: &str, body: &str, more: &str) -> (u16, String) {
        let h = self.host();
        raw(self.server.port, &format!("POST {path} HTTP/1.1\r\nHost: {h}\r\nOrigin: http://{h}\r\nX-LifeOS: 1\r\nCookie: __Host-lifeos={}\r\nContent-Length: {}\r\n{more}Connection: close\r\n\r\n{body}", self.token, body.len()))
    }
    fn ran(&self) -> usize { self.ran.lock().unwrap().len() }
}

#[test]
fn it_listens_on_this_computer_only_and_off_means_closed() {
    let r = rig();
    let port = r.server.port;
    assert_eq!(r.get("/", "").0, 200);
    drop(r.server);
    assert!(TcpStream::connect_timeout(&std::net::SocketAddr::from(([127, 0, 0, 1], port)), Duration::from_secs(1)).is_err(), "still listening");
    assert!(include_str!("http.rs").contains("Ipv4Addr::LOCALHOST"));
    for f in [include_str!("http.rs"), include_str!("mod.rs"), include_str!("routes.rs")] { assert!(!f.contains("UNSPECIFIED") && !f.contains("\"0.0.0.0:")); }
}

#[test]
fn without_a_token_only_the_pairing_page_and_the_icons_answer() {
    let r = rig();
    let h = r.host();
    let ask = |path: &str| raw(r.server.port, &format!("GET {path} HTTP/1.1\r\nHost: {h}\r\nConnection: close\r\n\r\n"));
    let (s, page) = ask("/");
    assert!(s == 200 && page.contains("pair()") && !page.contains("boot()") && !page.contains("X-LifeOS-App"));
    assert!(ask("/money").1.contains("pair()"), "every page is the pairing page");
    let m = ask("/manifest.webmanifest").1;
    assert!(m.contains("{}") && m.contains("application/manifest+json"), "the packed app calls it HTML");
    assert_eq!(raw(r.server.port, &format!("POST /gone HTTP/1.1\r\nHost: {h}\r\nOrigin: http://{h}\r\nX-LifeOS: 1\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")).0, 401);
    for p in ["/_app/a.js", "/assets.json", "/events", "/sw.js", "/file/C%3A%5Cx.jpg"] { assert_eq!(ask(p).0, 401, "{p}"); }
    let body = "{\"args\":{}}";
    let (s, _) = raw(r.server.port, &format!("POST /api/money_all HTTP/1.1\r\nHost: {h}\r\nOrigin: http://{h}\r\nX-LifeOS: 1\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()));
    assert_eq!(s, 401);
    assert_eq!(r.ran(), 0);
}

#[test]
fn another_name_for_this_computer_is_refused() {
    let r = rig();
    for host in ["evil.example", "laptop.tail12.ts.net.evil.example", "127.0.0.1", "localhost:1", "other.tail12.ts.net"] {
        let (s, _) = raw(r.server.port, &format!("GET / HTTP/1.1\r\nHost: {host}\r\nCookie: __Host-lifeos={}\r\nConnection: close\r\n\r\n", r.token));
        assert_eq!(s, 421, "{host}");
    }
    let (s, _) = raw(r.server.port, "GET / HTTP/1.1\r\nConnection: close\r\n\r\n");
    assert_eq!(s, 400, "no Host at all");
    assert_eq!(raw(r.server.port, &format!("GET / HTTP/1.1\r\nHost: {}\r\nHost: evil\r\n\r\n", r.host())).0, 400, "two Hosts");
}

#[test]
fn the_open_internet_is_refused() {
    let r = rig();
    assert_eq!(r.get("/", "Tailscale-Funnel-Request: ?1\r\n").0, 403);
}

#[test]
fn a_change_from_another_site_is_refused() {
    let r = rig();
    let h = r.host();
    let body = "{\"args\":{}}";
    let send = |headers: &str| raw(r.server.port, &format!("POST /api/money_all HTTP/1.1\r\nHost: {h}\r\nCookie: __Host-lifeos={}\r\n{headers}Content-Length: {}\r\nConnection: close\r\n\r\n{body}", r.token, body.len())).0;
    assert_eq!(send("X-LifeOS: 1\r\n"), 403, "no Origin");
    assert_eq!(send("Origin: https://evil.example\r\nX-LifeOS: 1\r\n"), 403);
    assert_eq!(send("Origin: null\r\nX-LifeOS: 1\r\n"), 403);
    assert_eq!(send(&format!("Origin: http://{h}\r\n")), 403, "a plain form cannot add the header");
    assert_eq!(send(&format!("Origin: http://{h}\r\nX-LifeOS: 1\r\nSec-Fetch-Site: cross-site\r\n")), 403);
    assert_eq!(r.ran(), 0);
    assert_eq!(send(&format!("Origin: http://{h}\r\nX-LifeOS: 1\r\n")), 200);
    let (_, all) = r.get("/", "");
    assert!(!all.to_ascii_lowercase().contains("access-control-"), "no CORS header");
}

#[test]
fn a_command_off_the_list_never_runs() {
    let r = rig();
    for cmd in ["term_apps", "term_open", "term_write", "term_size", "term_end", "make_open", "private_unlock", "task_admin_approve", "settings_open", "code_run", "games_launch", "link_pair", "link_set", "backup_now", "home_folder", "home_folder_set", "home_folder_pick", "nothing_at_all", "../read_day", ""] {
        assert_eq!(r.post(&format!("/api/{cmd}"), "{\"args\":{}}", "").0, 403, "{cmd}");
    }
    for key in ["updates_auto", "playtime", "capture", "pill_says", "jarvis_model", "jarvis_voice", "jarvis_mic", "backup_dir", "home_dir", "dictation_commands", "dictation_claude", "jarvis_claude", "foryou_claude", "updates_claude", "position", "jarvis_calendar", "jarvis_picture", "jarvis_memory", "jarvis_now", "jarvis_plan", "shopping_claude", "dictation_live", "pill", "autocorrect", ""] {
        assert_eq!(r.post("/api/settings_set", &json!({ "args": { "key": key, "value": true } }).to_string(), "").0, 403, "{key}");
    }
    assert_eq!(r.ran(), 0);
    assert_eq!(r.post("/api/settings_set", &json!({ "args": { "key": "weather_town", "value": "Leeds" } }).to_string(), "").0, 200);
}

#[test]
fn a_path_to_a_private_or_outside_file_never_reaches_a_command() {
    let r = rig();
    let photos = r.home.join(r"02_Files\Pictures\Photos");
    let send = |args: Value| r.post("/api/media_rename", &json!({ "args": args }).to_string(), "").0;
    let text = |p: PathBuf| p.to_string_lossy().into_owned();
    for bad in [
        text(photos.join(r"_private\secret.jpg")), text(photos.join(r"_PRIVATE\secret.jpg")), text(photos.join(r"_private.\secret.jpg")), text(photos.join(r"_private\clips\Halo\secret.mp4")),
        text(photos.join(r"2026\..\_private\secret.jpg")), text(r.store.dir.join("link.json")), r"C:\Windows\win.ini".into(), r"\\evil\share\a.jpg".into(),
        text(photos.join(r"2026\2026-07\a.jpg")) + ":stream", "a.jpg".into(),
    ] {
        assert_eq!(send(json!({ "path": bad })), 403, "{bad}");
        assert_eq!(send(json!({ "paths": [text(photos.join(r"2026\2026-07\a.jpg")), bad] })), 403, "{bad}");
    }
    for bad in ["_private/secret.jpg", "_private/clips/Halo/secret.mp4"] { assert_eq!(send(json!({ "rels": [bad] })), 403); }
    assert_eq!(send(json!({ "path": 5 })), 403);
    assert_eq!(r.ran(), 0);
    assert_eq!(send(json!({ "path": text(photos.join(r"2026\2026-07\a.jpg")) })), 200);
}

#[test]
fn files_come_only_from_what_the_window_may_load() {
    let r = rig();
    let url = |f: &str| format!("/file/{}", r.home.join(f.replace('/', "\\")).to_string_lossy().replace(':', "%3A").replace('\\', "%5C").replace(' ', "%20"));
    let (s, all) = r.get(&url("02_Files/Media/b.mp4"), "Range: bytes=2-5\r\n");
    assert!(s == 206 && all.ends_with("2345") && all.contains("Content-Range: bytes 2-5/10") && all.contains("video/mp4"), "{all}");
    let (s, all) = r.get(&url("02_Files/Pictures/Photos/2026/2026-07/a.jpg"), "");
    assert!(s == 200 && all.ends_with("0123456789") && all.contains("image/jpeg"));
    let (_, all) = r.get(&url("02_Files/page.html"), "");
    assert!(all.contains("Content-Disposition: attachment") && all.contains("sandbox") && !all.contains("text/html"), "a page in the files is never a page here");
    assert_eq!(r.get(&url("02_Files/Media/b.mp4"), "Range: bytes=20-\r\n").0, 416);
    for bad in ["02_Files/Pictures/Photos/_private/secret.jpg", "02_Files/Pictures/Photos/_private/clips/Halo/secret.mp4", "02_Files/Pictures/Photos/_private./secret.jpg", "03_Gaming/unlisted.jpg", "02_Files/Media/../../03_Gaming/unlisted.jpg", "02_Files/none.jpg"] {
        assert_eq!(r.get(&url(bad), "").0, 404, "{bad}");
    }
    assert_eq!(r.get("/file/..%5C..%5Clink.json", "").0, 404);
}

#[test]
fn a_photo_that_waits_for_a_look_is_no_public_file() {
    let d = std::env::temp_dir().join(format!("life-os-waits-{}", std::process::id()));
    let put = |f: &str| { let p = d.join(f); std::fs::create_dir_all(p.parent().unwrap()).unwrap(); std::fs::write(&p, "x").unwrap(); crate::link::routes::public_file(&p.to_string_lossy()) };
    assert!(put("life os/_Documents/0123456789abcdef.file").is_none() && put("Life OS/_DOCUMENTS/_gone/a.card").is_none());
    assert!(put("Photos/2024/a.jpg").is_some() && put("Life OS Desktop review/2024/2024-08/a.jpg").is_none() && put("life os desktop REVIEW/_trash/2026-12-25/a.jpg").is_none());
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn a_removed_phone_is_refused_and_told_to_forget() {
    let r = rig();
    assert_eq!(r.get("/", "").0, 200);
    r.store.remove(&r.store.phones()[0].id).unwrap();
    let (s, all) = r.get("/", "");
    assert!(s == 200 && all.contains("pair()") && !all.contains("boot()") && all.contains("Clear-Site-Data"));
    let (s, all) = r.post("/api/money_all", "{\"args\":{}}", "");
    assert!(s == 401 && all.contains("\"removed\":true"));
    assert!(r.get("/events", "").1.contains("\"removed\":true"));
    assert_eq!(r.get("/assets.json", "").0, 401);
    assert_eq!(r.ran(), 0);
}

#[test]
fn an_open_stream_hears_a_change_and_ends_when_the_phone_is_removed() {
    let r = rig();
    let mut c = TcpStream::connect(("127.0.0.1", r.server.port)).unwrap();
    c.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
    std::io::Write::write_all(&mut c, format!("GET /events HTTP/1.1\r\nHost: {}\r\nCookie: __Host-lifeos={}\r\n\r\n", r.host(), r.token).as_bytes()).unwrap();
    let mut got = String::new();
    let mut read_until = |mark: &str, c: &mut TcpStream| {
        let mut buf = [0u8; 512];
        while !got.contains(mark) {
            let n = c.read(&mut buf).expect("stream went quiet");
            assert!(n > 0, "closed before {mark}: {got}");
            got.push_str(&String::from_utf8_lossy(&buf[..n]));
        }
    };
    read_until("hello", &mut c);
    r.changes.fetch_add(1, Ordering::SeqCst);
    read_until("change", &mut c);
    r.store.remove(&r.store.phones()[0].id).unwrap();
    read_until("removed", &mut c);
}

#[test]
fn too_much_is_turned_away() {
    let r = rig();
    let h = r.host();
    let head = |path: &str, len: usize| format!("POST {path} HTTP/1.1\r\nHost: {h}\r\nOrigin: http://{h}\r\nX-LifeOS: 1\r\nCookie: __Host-lifeos={}\r\nContent-Length: {len}\r\nConnection: close\r\n\r\n", r.token);
    assert_eq!(raw(r.server.port, &head("/api/money_all", 2 << 20)).0, 413);
    assert_eq!(raw(r.server.port, &head("/api/shopping_photo_add", 13 << 20)).0, 413);
    assert_eq!(raw(r.server.port, &head("/api/code_run", 1 << 20)).0, 403, "off the list, so its body is not read");
    let long = format!("X-Once: {}\r\n", "k".repeat(65));
    assert_eq!(r.post("/api/plan_item_add", "{\"args\":{}}", &long).0, 400);
    assert_eq!(raw(r.server.port, &head("/pair", 5000)).0, 413);
    assert_eq!(raw(r.server.port, &format!("GET / HTTP/1.1\r\nHost: {h}\r\nX: {}\r\n\r\n", "a".repeat(20_000))).0, 0, "an endless head is dropped");
    assert_eq!(raw(r.server.port, &format!("POST /api/money_all HTTP/1.1\r\nHost: {h}\r\nContent-Length: 3\r\nTransfer-Encoding: chunked\r\n\r\nabc")).0, 400);
    assert_eq!(raw(r.server.port, &format!("PUT / HTTP/1.1\r\nHost: {h}\r\nConnection: close\r\n\r\n")).0, 405);
    assert_eq!(r.ran(), 0);
    // A chunked body is read too.
    let body = "{\"args\":{}}";
    let chunked = format!("{}{:x}\r\n{body}\r\n0\r\n\r\n", head("/api/money_all", 0).replace("Content-Length: 0", "Transfer-Encoding: chunked"), body.len());
    assert_eq!(raw(r.server.port, &chunked).0, 200);
}

#[test]
fn a_change_checked_against_old_data_is_not_made() {
    let r = rig();
    let send = |seen: Value, once: &str| r.post("/api/write_day", &json!({ "args": { "date": "2026-07-14" }, "expect": { "cmd": "read_day", "args": { "date": "2026-07-14" }, "value": seen } }).to_string(), once).1;
    assert!(send(json!({ "top": ["old"] }), "").contains("\"changed\":true"));
    assert!(send(json!({ "top": [], "date": "2026-07-14" }), "X-Once: k1\r\n").contains("\"ok\""));
    let before = r.ran();
    assert!(send(json!({ "top": [], "date": "2026-07-14" }), "X-Once: k1\r\n").contains("\"ok\""));
    assert_eq!(r.ran(), before, "sent twice, done once");
    // Only the two reads made for it may be asked through `expect`.
    let bad = r.post("/api/write_day", &json!({ "args": {}, "expect": { "cmd": "money_all", "args": {}, "value": "money_all" } }).to_string(), "").1;
    assert!(bad.contains("\"changed\":true"));
}

#[test]
fn pairing_over_the_wire_sets_a_locked_cookie() {
    let r = rig();
    let h = r.host();
    let code = r.store.pair_start().unwrap();
    let send = |code: &str| {
        let body = json!({ "code": code, "name": "iPhone" }).to_string();
        raw(r.server.port, &format!("POST /pair HTTP/1.1\r\nHost: {h}\r\nOrigin: http://{h}\r\nX-LifeOS: 1\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len())).1
    };
    let wrong = if code == "000000" { "000001" } else { "000000" };
    assert!(send(wrong).contains("Wrong code") && !send(wrong).contains("Set-Cookie"));
    let all = send(&code);
    for part in ["Set-Cookie: __Host-lifeos=", "HttpOnly", "Secure", "SameSite=Strict", "Path=/"] { assert!(all.contains(part), "{part}: {all}"); }
    assert!(send(&code).contains("No code is waiting"));
    assert_eq!(r.store.phones().len(), 2);
}

#[test]
fn pages_run_only_their_own_scripts() {
    let r = rig();
    let (_, all) = r.get("/", "");
    let csp = all.lines().find(|l| l.starts_with("Content-Security-Policy")).unwrap();
    assert!(csp.contains("default-src 'none'") && csp.contains("frame-ancestors 'none'") && csp.contains("'sha256-"), "{csp}");
    assert!(!csp.split(';').any(|p| p.trim().starts_with("script-src") && (p.contains("unsafe") || p.contains('*'))));
    assert!(all.contains("X-LifeOS-App: 1") && all.contains("X-Content-Type-Options: nosniff"));
    let (_, list) = r.get("/assets.json", "");
    assert!(list.contains("/_app/a.js") && !list.contains("/sw.js"));
}

#[test]
fn a_value_that_would_stop_the_app_is_refused() {
    let r = rig();
    for (cmd, args) in [
        ("home_job_done", json!({ "line": 1, "raw": "x", "today": "+262142-12-31" })),
        ("overview_summary", json!({ "date": "-262143-01-01" })),
        ("home_job_add", json!({ "room": "a", "name": "b", "n": 4_000_000_000u64, "unit": "day" })),
        ("proj_create", json!({ "folder": "projects", "title": "a", "fields": [["Due", "+262142-12-31"]] })),
        ("gym_save_session", json!({ "session": { "date": "+262142-12-31" } })),
        ("plan_year", json!({ "year": 300000 })),
        ("calendar_delete", json!({ "calendarId": "a", "id": "\t.." })),
    ] {
        assert_eq!(r.post(&format!("/api/{cmd}"), &json!({ "args": args }).to_string(), "").0, 403, "{cmd}");
    }
    assert_eq!(r.ran(), 0);
    let ok = json!({ "args": { "section": "Plan", "line": "- Rent \u{b7} -\u{a3}1,650 \u{b7} day 1 and +44 7700-900123" } });
    assert_eq!(r.post("/api/money_plan_add", &ok.to_string(), "").0, 200, "money and phone numbers still pass");
    for spaced in ["-262143- 1- 1", "+262142- 12-31", "+262142-\u{a0}12-\t31"] { assert!(wild_year(spaced), "{spaced}"); }
    for name in ["- 12345-1-2 is a part number", "IMG-20260714-12-30.jpg", "shot-34192-1a.png", "VID_-12345.mp4"] {
        assert!(!wild_year(name), "{name}");
    }
    assert!(wild("text", &json!("seen +262142\u{b7}12\u{b7}31")), "saved with dashes");
    assert!(wild_year("call mum (+262142-12-31)") && wild_year("-262143-1-1"));
}

#[test]
fn machine_tasks_never_leave_the_laptop() {
    let r = rig();
    let (_, all) = r.post("/api/settings_info", "{\"args\":{}}", "");
    assert!(all.contains("\"version\"") && !all.contains("a script"), "{all}");
}

#[test]
fn a_gym_save_is_checked_against_that_day_alone() {
    let r = rig();
    let send = |kg: u32| {
        let seen = json!([{ "date": "2026-07-14", "exercises": [{ "sets": [{ "kg": kg, "reps": 5 }] }] }]);
        r.post("/api/gym_save_session", &json!({ "args": { "session": {} }, "expect": { "cmd": "gym_sessions", "args": { "date": "2026-07-14" }, "value": seen } }).to_string(), "").1
    };
    assert!(send(60).contains(r#""ok""#), "60 and 60.0 are the same weight, and the record mark is not compared");
    assert!(send(65).contains(r#""changed":true"#));
    assert_eq!(r.ran.lock().unwrap().iter().filter(|c| *c == "gym_save_session").count(), 1);
}

#[test]
fn a_share_without_the_apps_helper_stores_nothing() {
    let r = rig();
    let h = r.host();
    let (s, out) = raw(r.server.port, &format!("POST /share HTTP/1.1\r\nHost: {h}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"));
    assert_eq!(s, 401, "{out}");
    let (s, out) = raw(r.server.port, &format!("POST /share HTTP/1.1\r\nHost: {h}\r\nCookie: __Host-lifeos={}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n", r.token));
    assert!(s == 303 && out.contains("Location: /?shared=lost"), "{out}");
    assert_eq!(r.ran(), 0);
}

#[test]
fn a_file_on_its_way_stops_when_the_phone_is_removed() {
    let r = rig();
    let big = r.home.join("02_Files\\Media\\big.mp4");
    std::fs::File::create(&big).unwrap().set_len(1 << 30).unwrap();
    let url = format!("/file/{}", big.to_string_lossy().replace('\\', "%5C").replace(':', "%3A"));
    let mut c = TcpStream::connect(("127.0.0.1", r.server.port)).unwrap();
    c.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
    std::io::Write::write_all(&mut c, format!("GET {url} HTTP/1.1\r\nHost: {}\r\nCookie: __Host-lifeos={}\r\n\r\n", r.host(), r.token).as_bytes()).unwrap();
    let mut buf = vec![0u8; 1 << 20];
    assert!(c.read(&mut buf).unwrap() > 0);
    r.store.remove(&r.store.phones()[0].id).unwrap();
    std::thread::sleep(Duration::from_millis(1100));
    let mut got = 0u64;
    while let Ok(n) = c.read(&mut buf) { if n == 0 { break; } got += n as u64; }
    assert!(got < 1 << 29, "the rest of the film still came: {got}");
}

#[test]
fn a_kept_picture_that_is_now_private_is_named_as_gone() {
    let r = rig();
    let url = |f: &str| format!("/file/{}", r.home.join(f).to_string_lossy().replace('\\', "%5C").replace(':', "%3A"));
    let (open, hidden) = (url("02_Files\\Pictures\\Photos\\2026\\2026-07\\a.jpg"), url("02_Files\\Pictures\\Photos\\_private\\secret.jpg"));
    // A clip that was hidden is not in its folder any more: the phone lets go of the copy it kept under the old name.
    let clip = url("03_Gaming\\Clips\\Halo\\secret.mp4");
    let out = r.post("/gone", &json!([open, hidden, clip, "/api/x"]).to_string(), "").1;
    let list: Vec<String> = serde_json::from_str(out.rsplit("\r\n\r\n").next().unwrap()).unwrap();
    assert_eq!(list, [hidden, clip, "/api/x".to_string()]);
}

#[test]
fn the_bin_shows_and_gives_back_only_what_life_os_put_there() {
    let r = rig();
    let all = r.post("/api/bin_list", "{\"args\":{}}", "").1;
    assert!(all.contains("d/a.jpg") && all.contains("d/r.jpg") && !all.contains(".ps1") && !all.contains("s.jpg") && all.contains("d/groceries.lines.json") && !all.contains("d/n.lines") && !all.contains("d/o.lines") && !all.contains("w.jpg"), "{all}");
    let back = |kept: Value| r.post("/api/bin_restore", &json!({ "args": { "kept": kept } }).to_string(), "").1;
    for bad in [json!("d/run.ps1"), json!("d/task.ps1"), json!("d/b.ps1"), json!("d/s.jpg"), json!("d/n.lines.json"), json!("d/o.lines.json"), json!("review-bin/d/w.jpg"), json!("d/none"), Value::Null] { assert!(back(bad.clone()).contains("Only on the laptop."), "{bad}"); }
    assert!(!r.ran.lock().unwrap().iter().any(|c| c == "bin_restore"));
    for good in ["d/a.jpg", "d/groceries.lines.json"] {
        r.ran.lock().unwrap().clear();
        back(json!(good));
        assert!(r.ran.lock().unwrap().iter().any(|c| c == "bin_restore"), "{good}");
    }
}

#[test]
fn an_album_comes_back_with_its_own_lines_only() {
    let r = rig();
    let back = |key: &str, food: &str| { r.ran.lock().unwrap().clear(); r.post("/api/shopping_album_back", &json!({ "args": { "away": { "name": "Tech", "to": "", "moved": [], "key": key, "groceries": food } } }).to_string(), ""); r.ran.lock().unwrap().iter().any(|c| c == "shopping_album_back") };
    assert!(!back("d/run.ps1", "") && !back("d/s.jpg", "") && !back("d/groceries.lines.json", "d/task.ps1"));
    assert!(back("d/groceries.lines.json", "") && back("d/groceries.lines.json", "d/a.jpg"));
}

#[test]
fn the_last_dictated_words_stay_on_the_laptop() {
    let all = rig().post("/api/dict_words", "{\"args\":{}}", "").1;
    assert!(all.contains("fixes") && !all.contains("what he said") && !all.contains("words.md"), "{all}");
}

#[test]
fn a_page_that_leaves_gives_its_stream_place_back() {
    let r = rig();
    let head = |method: &str| format!("{method} /events HTTP/1.1\r\nHost: {}\r\nCookie: __Host-lifeos={}\r\n\r\n", r.host(), r.token);
    // Asked with HEAD, no stream ever starts.
    for _ in 0..STREAMS * 2 { assert_eq!(raw(r.server.port, &head("HEAD")).0, 200); }
    let open = || {
        let mut c = TcpStream::connect(("127.0.0.1", r.server.port)).unwrap();
        std::io::Write::write_all(&mut c, head("GET").as_bytes()).unwrap();
        let mut buf = [0u8; 12];
        c.read_exact(&mut buf).unwrap();
        (String::from_utf8_lossy(&buf[9..]).into_owned(), c)
    };
    let all: Vec<_> = (0..STREAMS).map(|_| open()).collect();
    assert!(all.iter().all(|(s, _)| s == "200"));
    assert_eq!(open().0, "503");
    drop(all);
    std::thread::sleep(Duration::from_millis(2500));
    assert_eq!(open().0, "200", "the places are free again within a moment");
}

#[test]
fn a_device_that_is_not_paired_cannot_take_every_place() {
    let r = rig();
    let port = r.server.port;
    // A paired phone, on a connection it keeps open.
    let mut mine = TcpStream::connect(("127.0.0.1", port)).unwrap();
    mine.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    let ask = format!("GET /who HTTP/1.1\r\nHost: {}\r\nCookie: __Host-lifeos={}\r\n\r\n", r.host(), r.token);
    let mut buf = [0u8; 4096];
    std::io::Write::write_all(&mut mine, ask.as_bytes()).unwrap();
    assert!(mine.read(&mut buf).unwrap() > 0);
    // More than the server takes in all, and none of them says a word.
    let idle: Vec<_> = (0..150).map(|_| TcpStream::connect(("127.0.0.1", port)).unwrap()).collect();
    assert_eq!(r.get("/", "").0, 200, "a new connection still gets in");
    std::io::Write::write_all(&mut mine, ask.as_bytes()).unwrap();
    assert!(mine.read(&mut buf).unwrap() > 0, "the paired phone was not put out");
    drop(idle);
}

#[test]
fn only_a_few_big_bodies_are_on_their_way_at_once() {
    let r = rig();
    let h = r.host();
    let head = format!("POST /api/shopping_photo_add HTTP/1.1\r\nHost: {h}\r\nOrigin: http://{h}\r\nX-LifeOS: 1\r\nCookie: __Host-lifeos={}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", r.token, 8 << 20);
    let slow: Vec<_> = (0..BIG).map(|_| { let mut c = TcpStream::connect(("127.0.0.1", r.server.port)).unwrap(); std::io::Write::write_all(&mut c, head.as_bytes()).unwrap(); c }).collect();
    std::thread::sleep(Duration::from_millis(400));
    assert_eq!(raw(r.server.port, &head).0, 503);
    assert_eq!(r.post("/api/money_all", "{\"args\":{}}", "").0, 200, "the small ones go on");
    drop(slow);
    std::thread::sleep(Duration::from_millis(400));
    let body = json!({ "args": { "data": "A".repeat(2 << 20) } }).to_string();
    assert_eq!(r.post("/api/shopping_photo_add", &body, "").0, 200);
}

#[test]
fn a_change_that_waited_is_not_made_for_a_removed_phone() {
    let r = rig();
    let id = r.store.phones()[0].id.clone();
    let port = r.server.port;
    let h = r.host();
    let ask = format!("POST /api/plan_item_add HTTP/1.1\r\nHost: {h}\r\nOrigin: http://{h}\r\nX-LifeOS: 1\r\nX-Once: w1\r\nCookie: __Host-lifeos={}\r\nContent-Length: 11\r\nConnection: close\r\n\r\n{{\"args\":{{}}}}", r.token);
    let mut waited = None;
    // Holds the line of changes, as a slow one before it would.
    r.store.once(&id, "slow", || {
        waited = Some(std::thread::spawn(move || raw(port, &ask).1));
        std::thread::sleep(Duration::from_millis(500));
        r.store.remove(&id).unwrap();
        json!({ "ok": null })
    });
    let out = waited.unwrap().join().unwrap();
    assert!(out.contains("removed") && r.ran() == 0, "{out}");
}

#[test]
fn an_answer_being_written_reaches_the_phone_at_once_and_in_order() {
    let r = rig();
    r.heard.tell("jarvis", "{\"n\":0}");
    let mut c = TcpStream::connect(("127.0.0.1", r.server.port)).unwrap();
    c.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    std::io::Write::write_all(&mut c, format!("GET /events HTTP/1.1\r\nHost: {}\r\nCookie: __Host-lifeos={}\r\n\r\n", r.host(), r.token).as_bytes()).unwrap();
    let mut got = String::new();
    let mut buf = [0u8; 4096];
    let mut until = |mark: &str| while !got.contains(mark) { let n = c.read(&mut buf).unwrap(); assert!(n > 0); got.push_str(&String::from_utf8_lossy(&buf[..n])); };
    until("\"n\":0"); // the newest one, for a page that was away
    let start = Instant::now();
    for n in 1..=30 { r.heard.tell("jarvis", &format!("{{\"n\":{n}}}")); }
    until("\"n\":30}");
    assert!(start.elapsed() < Duration::from_millis(500), "{:?}", start.elapsed());
    let order: Vec<u32> = got.split("\"n\":").skip(1).map(|s| s.split('}').next().unwrap().parse().unwrap()).collect();
    assert_eq!(order, (0..=30).collect::<Vec<_>>());
    // Pages that closed do not pile up while Jarvis is quiet.
    let closed = Heard::default();
    for _ in 0..100 { closed.join(); }
    assert_eq!(closed.0.lock().unwrap().0.len(), 1);
    // Without the token nobody hears a word.
    let (s, out) = raw(r.server.port, &format!("GET /events HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\r\n", r.host()));
    assert!(s == 401 && !out.contains("jarvis"));
}
