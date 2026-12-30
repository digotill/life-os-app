//! Coding problems in the study guides: answer files, a Lua runner (LuaJIT inside the app), a C++ runner (MSVC Build Tools), a Python runner (the user's Python) and Ask Claude.
//! Answers live in `OneDrive\04_Learning\Code\<lang>\<id>.<ext>`. The id is a problem id, never a typed path.

use crate::notes::{check_since, mtime, read, read_since, write_atomic};
use mlua::{HookTriggers, Lua, MultiValue, VmState};
use std::{
    fs,
    io::Read,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

type R<T> = Result<T, String>;
const NO_WINDOW: u32 = 0x0800_0000;
const RUN_LIMIT: Duration = Duration::from_secs(if cfg!(test) { 15 } else { 5 }); // on a busy PC Python alone needs some seconds to start
const OUT_MAX: usize = 64 * 1024;

fn code_dir() -> PathBuf { crate::notes::root().ancestors().nth(2).unwrap_or(Path::new("")).join(r"04_Learning\Code") }

fn ext(lang: &str) -> R<&'static str> {
    match lang { "cpp" => Ok("cpp"), "lua" => Ok("lua"), "python" => Ok("py"), _ => Err(format!("Unknown language: {lang}")) }
}

/// `^[a-z0-9-]+$`: the id names a file, so nothing else gets through.
fn valid_id(id: &str) -> bool { !id.is_empty() && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-') }

fn answer_path(dir: &Path, lang: &str, id: &str) -> R<PathBuf> {
    if !valid_id(id) { return Err(format!("Bad problem id: {id}")); }
    Ok(dir.join(lang).join(format!("{id}.{}", ext(lang)?)))
}

/// An answer file, None when there is none yet, and the `since` that its save sends back.
#[derive(serde::Serialize)]
pub struct Answer { text: Option<String>, since: u64 }

#[tauri::command(async)]
pub fn code_load(lang: String, id: String) -> R<Answer> {
    let p = answer_path(&code_dir(), &lang, &id)?;
    let (text, since) = read_since(&p)?;
    Ok(Answer { text: p.is_file().then_some(text), since })
}

/// Gives the new `since`. A file that another editor or the other computer changed is not written over.
#[tauri::command(async)]
pub fn code_save(lang: String, id: String, text: String, since: u64) -> R<u64> { save_in(&answer_path(&code_dir(), &lang, &id)?, &text, since) }
fn save_in(p: &Path, text: &str, since: u64) -> R<u64> {
    let _saving = crate::notes::saving();
    check_since(p, Some(since))?;
    write_atomic(p, text)?;
    Ok(mtime(p))
}

/// Problems whose solution was shown: one id per line in `Code\skipped.txt`.
fn skipped_path() -> PathBuf { code_dir().join("skipped.txt") }

#[tauri::command(async)]
pub fn code_skipped() -> R<Vec<String>> {
    let p = skipped_path();
    Ok(if p.is_file() { read(&p)?.lines().map(str::trim).filter(|l| valid_id(l)).map(String::from).collect() } else { Vec::new() })
}

#[tauri::command(async)]
pub fn code_skip(id: String) -> R<()> {
    if !valid_id(&id) { return Err(format!("Bad problem id: {id}")); }
    let _saving = crate::notes::saving();
    let mut ids = code_skipped()?;
    if ids.contains(&id) { return Ok(()); }
    ids.push(id);
    write_atomic(&skipped_path(), &(ids.join("\n") + "\n"))
}

// ---- Lua ----

const HARNESS: &str = r#"local __res = {}
local function __show(v)
  if type(v) ~= "table" then return type(v) == "string" and string.format("%q", v) or tostring(v) end
  local p = {}
  for k, x in pairs(v) do p[#p + 1] = tostring(k) .. "=" .. __show(x) end
  table.sort(p)
  return "{" .. table.concat(p, ", ") .. "}"
end
local function __same(a, b)
  if type(a) ~= "table" or type(b) ~= "table" then return a == b end
  for k, x in pairs(a) do if not __same(x, b[k]) then return false end end
  for k in pairs(b) do if a[k] == nil then return false end end
  return true
end
function eq(got, want) if not __same(got, want) then error("expected " .. __show(want) .. ", got " .. __show(got), 2) end end
function ok(cond, msg) if not cond then error(msg or "expected true", 2) end end
function test(name, fn)
  local good, err = pcall(fn)
  __res[#__res + 1] = good and ("PASS " .. name) or ("FAIL " .. name .. ": " .. tostring(err))
end
function __report() for _, l in ipairs(__res) do print(l) end end
"#;

fn lua_run_in(lua: &Lua, out: &Arc<Mutex<Vec<String>>>, answer: &str, tests: &str) -> mlua::Result<()> {
    let o = out.clone();
    let print = lua.create_function(move |lua, args: MultiValue| {
        let ts = lua.globals().get::<mlua::Function>("tostring")?;
        let parts: Vec<String> = args.into_iter().map(|v| ts.call::<String>(v)).collect::<Result<_, _>>()?;
        o.lock().unwrap().push(parts.join("\t"));
        Ok(())
    })?;
    lua.globals().set("print", print)?;
    // Answers are the learner's own code, but a typo should not reach the disk or the shell.
    lua.load("jit.off(); io = nil; package = nil; require = nil; dofile = nil; loadfile = nil; os.execute = nil; os.remove = nil; os.rename = nil; os.exit = nil; os.getenv = nil; os.tmpname = nil").exec()?;
    lua.load(HARNESS).set_name("=harness").exec()?;
    lua.load(answer).set_name("=answer").exec()?;
    lua.load(tests).set_name("=tests").exec()?;
    lua.load("__report()").set_name("=report").exec()
}

/// Runs the harness, the answer, then the tests in a fresh state. Returns the panel text.
fn run_lua(answer: &str, tests: &str) -> String {
    let lua = Lua::new();
    let _ = lua.set_memory_limit(256 << 20);
    let out = Arc::new(Mutex::new(Vec::<String>::new()));
    let end = Instant::now() + RUN_LIMIT;
    let hook = lua.set_hook(HookTriggers::new().every_nth_instruction(10_000), move |_, _| {
        if Instant::now() > end { Err(mlua::Error::runtime("time limit: 5 s")) } else { Ok(VmState::Continue) }
    });
    if let Err(e) = hook { return format!("ERROR could not set the time limit: {e}"); }
    let res = lua_run_in(&lua, &out, answer, tests);
    let mut lines = out.lock().unwrap().clone();
    if let Err(e) = res {
        let msg = match &e { mlua::Error::RuntimeError(m) => m.clone(), mlua::Error::SyntaxError { message, .. } => message.clone(), e => e.to_string() };
        let first = msg.lines().next().unwrap_or("").to_string(); // the rest is a stack trace
        lines.push(format!("ERROR {first}"));
    }
    clip(lines.join("\n"))
}

fn clip(mut s: String) -> String {
    if s.len() > OUT_MAX { let mut n = OUT_MAX; while !s.is_char_boundary(n) { n -= 1; } s.truncate(n); s.push_str("\n... output cut"); }
    s
}

// ---- Processes ----

/// Waits up to `limit`, then kills the child. Output is read on threads so a full pipe cannot stall it.
pub(crate) fn run_child(mut child: Child, limit: Duration) -> R<(String, bool, Option<i32>)> {
    let mut readers = Vec::new();
    if let Some(mut o) = child.stdout.take() { readers.push(std::thread::spawn(move || { let mut b = Vec::new(); let _ = o.read_to_end(&mut b); b })); }
    if let Some(mut e) = child.stderr.take() { readers.push(std::thread::spawn(move || { let mut b = Vec::new(); let _ = e.read_to_end(&mut b); b })); }
    let start = Instant::now();
    let mut timed_out = false;
    let mut code = None;
    loop {
        if let Some(st) = child.try_wait().map_err(|e| e.to_string())? { code = st.code(); break; }
        if start.elapsed() > limit {
            // vcvars runs under cmd, so kill the whole tree: a child left alive holds the pipes open.
            let _ = Command::new("taskkill").args(["/T", "/F", "/PID", &child.id().to_string()]).creation_flags(NO_WINDOW).output();
            let _ = child.kill(); let _ = child.wait(); timed_out = true; break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    let mut text = String::new();
    for r in readers { text.push_str(&String::from_utf8_lossy(&r.join().unwrap_or_default())); }
    Ok((text, timed_out, code))
}

fn temp_dir(tag: &str) -> R<PathBuf> {
    use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
    static N: AtomicU32 = AtomicU32::new(0);
    let d = std::env::temp_dir().join(format!("life-os-{tag}-{}-{}", std::process::id(), N.fetch_add(1, Relaxed)));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    Ok(d)
}

// ---- C++ ----

fn vcvars() -> Option<PathBuf> {
    let pf = std::env::var_os("ProgramFiles(x86)").map(PathBuf::from).unwrap_or(r"C:\Program Files (x86)".into());
    let vw = pf.join(r"Microsoft Visual Studio\Installer\vswhere.exe");
    let o = Command::new(vw).args(["-latest", "-products", "*", "-property", "installationPath"]).creation_flags(NO_WINDOW).output().ok()?;
    let p = PathBuf::from(String::from_utf8_lossy(&o.stdout).trim()).join(r"VC\Auxiliary\Build\vcvars64.bat");
    p.is_file().then_some(p)
}

#[cfg(test)]
fn cpp_available() -> bool { vcvars().is_some() }

const CHECK_HPP: &str = r#"#pragma once
#include <functional>
#include <iostream>
#include <sstream>
#include <string>
#include <vector>
struct Check { std::string name; std::function<void()> fn; };
inline std::vector<Check>& checks() { static std::vector<Check> v; return v; }
struct Reg { Reg(const char* n, std::function<void()> f) { checks().push_back({n, f}); } };
struct Fail { std::string msg; };
#define TEST(n) static void test_##n(); static Reg reg_##n(#n, test_##n); static void test_##n()
#define EQ(got, want) do { auto g_ = (got); auto w_ = (want); if (!(g_ == w_)) { std::ostringstream s_; s_ << "expected " << w_ << ", got " << g_; throw Fail{s_.str()}; } } while (0)
#define OK(cond) do { if (!(cond)) throw Fail{"expected " #cond}; } while (0)
int main() {
  for (auto& c : checks()) {
    try { c.fn(); std::cout << "PASS " << c.name << "\n"; }
    catch (const Fail& f) { std::cout << "FAIL " << c.name << ": " << f.msg << "\n"; }
    catch (const std::exception& e) { std::cout << "FAIL " << c.name << ": threw " << e.what() << "\n"; }
  }
}
"#;

fn run_cpp(answer: &str, tests: &str) -> R<String> {
    let vc = vcvars().ok_or("The C++ Build Tools were not found. Install Visual Studio Build Tools with the C++ workload.")?;
    let d = temp_dir("cpp")?;
    let res = (|| {
        fs::write(d.join("check.hpp"), CHECK_HPP).map_err(|e| e.to_string())?;
        fs::write(d.join("answer.cpp"), answer).map_err(|e| e.to_string())?;
        fs::write(d.join("main.cpp"), format!("#include \"check.hpp\"\n#include \"answer.cpp\"\n{tests}\n")).map_err(|e| e.to_string())?;
        fs::write(d.join("build.bat"), format!("@echo off\r\ncall \"{}\" >nul\r\nif errorlevel 1 exit /b 1\r\ncl /nologo /std:c++20 /EHsc /W3 /Fe:run.exe main.cpp\r\n", vc.display())).map_err(|e| e.to_string())?;
        let child = Command::new("cmd").arg("/c").arg(d.join("build.bat")).current_dir(&d).creation_flags(NO_WINDOW).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| e.to_string())?;
        let (log, late, _) = run_child(child, Duration::from_secs(90))?;
        if late { return Ok("ERROR the compiler took longer than 90 s".to_string()); }
        if !d.join("run.exe").is_file() {
            // answer.cpp(2), not the temp path. The compiler writes that path in full, where TEMP may hold a short name (RUNNER~1).
            let full = d.canonicalize().map(|p| p.display().to_string().trim_start_matches(r"\\?\").to_string()).unwrap_or_else(|_| d.display().to_string());
            let log = log.replace(&format!("{}\\", d.display()), "").replace(&format!("{full}\\"), "");
            let l: Vec<&str> = log.lines().filter(|l| l.trim() != "main.cpp" && !l.contains("vswhere.exe")).collect(); // vcvars64 complains it cannot find vswhere; the learner needs only the compiler lines
            return Ok(format!("COMPILE ERROR\n{}", l.join("\n").trim()));
        }
        let child = Command::new(d.join("run.exe")).current_dir(&d).creation_flags(NO_WINDOW).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| e.to_string())?;
        let (out, late, code) = run_child(child, RUN_LIMIT)?;
        Ok(if late { format!("{}\nERROR time limit: 5 s", out.trim_end()) }
        else if code != Some(0) { format!("{}\nERROR the program crashed (exit code {}). Does every function return a value?", out.trim_end(), code.map_or("?".into(), |c| format!("{c:#x}"))) }
        else { out })
    })();
    let _ = fs::remove_dir_all(&d);
    res.map(|s| clip(s.replace("\r\n", "\n")))
}

// ---- Python ----

/// A real Python 3: `python`, else `py -3`. The Store stub named `python` fails `--version`, so it is skipped.
fn find_python() -> Option<(&'static str, &'static [&'static str])> {
    [("python", &[][..]), ("py", &["-3"][..])].into_iter().find(|(exe, pre)| {
        Command::new(exe).args(*pre).arg("--version").creation_flags(NO_WINDOW).stdin(Stdio::null()).output()
            .is_ok_and(|o| o.status.success() && String::from_utf8_lossy(&o.stdout).starts_with("Python 3"))
    })
}

/// Imports answer.py, runs the tests (with the answer's names in scope, or `from answer import x`), prints PASS/FAIL lines.
const PY_RUNNER: &str = r#"import linecache, os, sys, traceback
D = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, D)
sys.stdout.reconfigure(encoding="utf-8", errors="replace")
def first(e):
    return (str(e).strip().splitlines() or [""])[0]
def where(e, name):
    f = [x for x in traceback.extract_tb(e.__traceback__) if x.filename == name]
    return f[-1] if f else None
try:
    import answer
except BaseException as e:
    w = where(e, os.path.join(D, "answer.py"))
    n = w.lineno if w else getattr(e, "lineno", 0)
    print("ERROR " + type(e).__name__ + ": " + (e.msg if isinstance(e, SyntaxError) else first(e)) + (" (line %d)" % n if n else ""))
    sys.exit(0)
src = open(os.path.join(D, "tests.py"), encoding="utf-8").read()
linecache.cache["tests"] = (len(src), None, src.splitlines(True), "tests")
g = dict(vars(answer)); base = set(g)
try:
    exec(compile(src, "tests", "exec"), g)
except BaseException as e:
    print("ERROR tests: " + type(e).__name__ + ": " + first(e)); sys.exit(0)
names = [k for k, v in g.items() if k.startswith("test_") and callable(v) and k not in base]
if not names: print("ERROR no test_ functions in the tests")
for k in names:
    try:
        g[k](); print("PASS " + k, flush=True)
    except AssertionError as e:
        w = where(e, "tests")
        print("FAIL " + k + ": " + (first(e) or "assert failed" + (": " + w.line.strip() if w and w.line else "")), flush=True)
    except BaseException as e:
        print("FAIL " + k + ": raised " + type(e).__name__ + (": " + first(e) if first(e) else ""), flush=True)
"#;

fn run_python(answer: &str, tests: &str) -> R<String> {
    let (exe, pre) = find_python().ok_or("Python is not installed")?;
    let d = temp_dir("py")?;
    let res = (|| {
        for (n, t) in [("answer.py", answer), ("tests.py", tests), ("runner.py", PY_RUNNER)] { fs::write(d.join(n), t).map_err(|e| e.to_string())?; }
        // -I: no user site, no PYTHON* variables, no current folder on the path; the runner adds its own folder.
        let child = Command::new(exe).args(pre).args(["-I", "-u"]).arg(d.join("runner.py")).current_dir(&d).creation_flags(NO_WINDOW)
            .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| format!("Could not start Python: {e}"))?;
        let (out, late, code) = run_child(child, RUN_LIMIT)?;
        let out = out.replace("\r\n", "\n").replace(&format!("{}\\", d.display()), "");
        Ok(if late { format!("{}\nERROR time limit: 5 s", out.trim_end()) }
        else if code != Some(0) { format!("{}\nERROR Python stopped (exit code {})", out.trim_end(), code.map_or("?".into(), |c| c.to_string())) }
        else { out })
    })();
    let _ = fs::remove_dir_all(&d);
    res.map(clip)
}

#[tauri::command(async)]
pub fn code_run(lang: String, answer: String, tests: String) -> R<String> {
    match lang.as_str() {
        "lua" => {
            // A thread of its own: the hook ends a runaway loop, but a panic must not take the app down.
            std::thread::spawn(move || run_lua(&answer, &tests)).join().map_err(|_| "The Lua run crashed.".to_string())
        }
        "cpp" => run_cpp(&answer, &tests),
        "python" => run_python(&answer, &tests),
        _ => Err(format!("Unknown language: {lang}")),
    }
}

// ---- Ask Claude ----

/// The one place the review prompt lives.
fn ask_prompt(lesson: &str, q: &str, answer: &str, output: &str) -> String {
    format!("You review a beginner's answer to a coding exercise. The learner wants to learn, not to copy.\n\nLesson: {lesson}\n\nQuestion:\n{q}\n\nTheir code:\n```\n{answer}\n```\n\nLast run output:\n```\n{output}\n```\n\n{REVIEW_RULES}")
}

const REVIEW_RULES: &str = "Rules:\n\
- Never give the full correct answer. Never write a complete fixed version of their code.\n\
- A tiny snippet of at most 2 lines is fine to show an idiom, never the solution.\n\
- Do not use tools. Write simple English in short sentences, for a beginner. Use at most 250 words.\n\n\
Review the code after every attempt, whether it passes or fails. Use these markdown headings:\n\
## Correctness\nWhat is wrong or might be wrong, and why. Point at the line. Give a hint, not the fix.\n\
## Efficiency\nA slower approach than needed, extra copies, needless work.\n\
## Readability and style\nNames, structure, repetition, and idioms for the language (Lua 5.1, C++ or Python).\n\
## Next steps\n1 to 3 concrete ways to make the code better.\n\
## What is good\nOne line.";

/// Where a question to Claude goes: the proxy when one is set, else the API.
fn ask_target(proxy: Option<&str>) -> String {
    let Some(p) = proxy.map(str::trim).filter(|p| !p.is_empty()) else { return "api.anthropic.com:443".into() };
    let host = p.split("://").last().unwrap_or(p).split('/').next().unwrap_or(p);
    let host = host.rsplit('@').next().unwrap_or(host);
    if host.contains(':') { host.into() } else { format!("{host}:80") }
}

/// Whether there is internet, for what runs once a day and must not use up its day offline: a 4 s connect to where Claude is.
pub(crate) fn online() -> bool {
    let proxy = ["HTTPS_PROXY", "https_proxy", "HTTP_PROXY", "http_proxy"].iter().find_map(|k| std::env::var(k).ok());
    let target = ask_target(proxy.as_deref());
    let (tx, rx) = std::sync::mpsc::channel();
    // The name lookup has no time limit of its own, so it runs on a thread.
    std::thread::spawn(move || {
        use std::net::{TcpStream, ToSocketAddrs};
        let _ = tx.send(target.to_socket_addrs().ok().is_some_and(|mut a| a.any(|a| TcpStream::connect_timeout(&a, Duration::from_secs(3)).is_ok())));
    });
    rx.recv_timeout(Duration::from_secs(4)).unwrap_or(false)
}

#[tauri::command(async)]
pub fn code_ask(lesson: String, q: String, answer: String, output: String) -> R<String> {
    crate::claude::words(crate::claude::Ask::new(crate::claude::Kind::Lesson, "", &ask_prompt(&lesson, &q, &answer, &output), 90)).map_err(|e| match e {
        crate::claude::Fault::Offline => "You are offline, so Claude cannot review this. Use Hint or Show solution, and ask again when you have internet.".into(),
        e => e.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_never_make_paths() {
        let d = Path::new(r"C:\x");
        assert!(answer_path(d, "lua", "lua-1-2-a").is_ok());
        for bad in ["", "..", "a/b", r"a\b", "A", "a.lua", "a b", "../x"] { assert!(answer_path(d, "lua", bad).is_err(), "{bad}"); }
        assert!(answer_path(d, "rust", "a").is_err());
    }

    #[test]
    fn an_answer_that_changed_elsewhere_is_not_written_over() {
        let d = std::env::temp_dir().join(format!("life-os-answer-{}", std::process::id()));
        let p = answer_path(&d, "lua", "lua-1-2-a").unwrap();
        let since = save_in(&p, "return 1", 0).unwrap();
        let since = save_in(&p, "return 1 + 1", since).unwrap();
        fs::write(&p, "return 3 -- typed in another editor").unwrap();
        fs::File::options().write(true).open(&p).unwrap().set_modified(std::time::UNIX_EPOCH + Duration::from_millis(since + 9000)).unwrap();
        assert!(save_in(&p, "return 1 + 1 + 1", since).unwrap_err().starts_with("Changed on disk"));
        assert!(save_in(&p, "the starter", 0).is_err(), "there was none when the lesson was opened");
        assert_eq!(fs::read_to_string(&p).unwrap(), "return 3 -- typed in another editor");
    }

    #[test]
    fn ask_prompt_keeps_the_rules() {
        let p = ask_prompt("Lesson T", "Question Q", "code A", "PASS x");
        for need in ["Never give the full correct answer", "at most 2 lines", "## Correctness", "## Efficiency", "## Readability and style", "## Next steps", "## What is good", "Lesson T", "Question Q", "code A", "PASS x"] { assert!(p.contains(need), "{need}"); }
    }

    #[test]
    fn ask_target_follows_the_proxy() {
        assert_eq!(ask_target(None), "api.anthropic.com:443");
        assert_eq!(ask_target(Some("")), "api.anthropic.com:443");
        assert_eq!(ask_target(Some("http://127.0.0.1:9")), "127.0.0.1:9");
        assert_eq!(ask_target(Some("http://user:pw@proxy.corp:8080/")), "proxy.corp:8080");
        assert_eq!(ask_target(Some("proxy.corp")), "proxy.corp:80");
    }

    #[test]
    fn lua_pass_fail_and_error() {
        let tests = "test('adds', function() eq(add(1, 2), 3) end)\ntest('wrong', function() eq(add(1, 1), 3) end)\ntest('table', function() eq({a = 1, b = {2}}, {a = 1, b = {2}}) end)\nprint('hi', 1)";
        let out = run_lua("function add(a, b) return a + b end", tests);
        assert_eq!(out, "hi\t1\nPASS adds\nFAIL wrong: tests:2: expected 3, got 2\nPASS table");
        // an error in the answer: no tests run
        let out = run_lua("function add(a, b) return a + end", tests);
        assert!(out.starts_with("ERROR ") && !out.contains("PASS"), "{out}");
        let out = run_lua("error('boom')", tests);
        assert!(out.starts_with("ERROR ") && out.contains("boom"), "{out}");
        // the state is fresh each run
        assert!(run_lua("", "print(add)").contains("nil"));
    }

    #[test]
    fn lua_runaway_loop_stops() {
        let t = Instant::now();
        let out = run_lua("while true do end", "");
        assert!(out.contains("time limit"), "{out}");
        assert!(t.elapsed() < Duration::from_secs(60));
    }

    const PY_ANSWER: &str = "def add(a, b):\n    return a + b\n";
    const PY_TESTS: &str = "def test_small():\n    assert add(1, 2) == 3\n\ndef test_negative():\n    assert add(-1, 1) == 0, 'zero please'\n\ndef test_wrong():\n    assert add(1, 1) == 3, 'one plus one'\n\ndef test_bare():\n    assert add(2, 2) == 5\n";

    #[test]
    fn python_pass_and_fail() {
        if find_python().is_none() { eprintln!("Python missing: skipped"); return; }
        let out = run_python(PY_ANSWER, PY_TESTS).unwrap();
        assert_eq!(out.trim(), "PASS test_small\nPASS test_negative\nFAIL test_wrong: one plus one\nFAIL test_bare: assert failed: assert add(2, 2) == 5", "{out}");
        // all right
        let ok = run_python(PY_ANSWER, "from answer import add\ndef test_a():\n    assert add(1, 2) == 3\n").unwrap();
        assert_eq!(ok.trim(), "PASS test_a");
        // wrong answer, a raise, and a syntax error in the answer
        let bad = run_python("def add(a, b):\n    return a - b\n", PY_TESTS).unwrap();
        assert!(bad.contains("FAIL test_small") && !bad.contains("PASS"), "{bad}");
        let raised = run_python("def add(a, b):\n    return a / 0\n", "def test_a():\n    add(1, 1)\n").unwrap();
        assert_eq!(raised.trim(), "FAIL test_a: raised ZeroDivisionError: division by zero");
        let syn = run_python("def add(a, b)\n    return a\n", PY_TESTS).unwrap();
        assert!(syn.starts_with("ERROR SyntaxError") && syn.contains("line 1") && !syn.contains("Temp"), "{syn}");
        // the answer's own print shows; the temp path does not
        assert!(run_python("print('hi')\n", "def test_a():\n    pass\n").unwrap().starts_with("hi\nPASS test_a"));
    }

    #[test]
    fn python_runaway_loop_stops() {
        if find_python().is_none() { eprintln!("Python missing: skipped"); return; }
        let t = Instant::now();
        let out = run_python("def f():\n    while True:\n        pass\n", "def test_a():\n    f()\n").unwrap();
        assert!(out.contains("time limit"), "{out}");
        assert!(t.elapsed() < Duration::from_secs(60));
        let out = run_python("while True:\n    pass\n", "def test_a():\n    pass\n").unwrap();
        assert!(out.contains("time limit"), "{out}");
    }

    #[test]
    fn python_is_a_known_language() {
        assert_eq!(ext("python"), Ok("py"));
        assert!(answer_path(Path::new(r"C:\x"), "python", "demo-py-1").unwrap().ends_with(r"python\demo-py-1.py"));
    }

    #[test]
    fn cpp_run() {
        if !cpp_available() { eprintln!("MSVC Build Tools missing: skipped"); return; }
        let tests = "TEST(three) { EQ(sum({1, 2, 3}), 6); }\nTEST(bad) { EQ(sum({}), 1); }\n";
        let out = run_cpp("#include <vector>\nint sum(const std::vector<int>& v) { int s = 0; for (int x : v) s += x; return s; }\n", tests).unwrap();
        assert_eq!(out.trim(), "PASS three\nFAIL bad: expected 1, got 0");
        let out = run_cpp("#include <vector>\nint sum(const std::vector<int>& v) { return nope; }\n", tests).unwrap();
        assert!(out.starts_with("COMPILE ERROR") && out.contains("answer.cpp(2)"), "{out}");
        assert!(!out.contains("Temp") && !out.contains("vswhere"), "{out}");
        let out = run_cpp("#include <vector>\nint sum(const std::vector<int>& v) { int* p = nullptr; return *p; }\n", "TEST(a) { EQ(sum({}), 0); }\n").unwrap();
        assert!(out.contains("ERROR the program crashed"), "{out}");
    }

    #[test]
    fn cpp_runaway_loop_stops() {
        if !cpp_available() { eprintln!("MSVC Build Tools missing: skipped"); return; }
        let t = Instant::now();
        let out = run_cpp("int f() { volatile int i = 0; for (;;) i++; return i; }\n", "TEST(a) { EQ(f(), 0); }\n");
        assert!(out.as_ref().is_ok_and(|o| o.contains("time limit")) && t.elapsed() < Duration::from_secs(240), "took {:?}: {out:?}", t.elapsed()); // most of it is the compiler, which is slow beside a build
    }
}
