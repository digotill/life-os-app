// Plays yt-dlp in a test, so no test ever asks YouTube. Its answers are files beside it:
//   <id>.json    for `--flat-playlist -J`, a channel (`<name after @>.json`) or a playlist
//   <id>.facts   for the facts of one video, else 10 minutes and 5 kB
//   <id>.error   what goes wrong with this video, as yt-dlp prints it
//   slow         milliseconds for each step of a download
//   video.mp4    what a download gives, else 5 kB of nothing
// `calls.txt` gets one line for each start. Build it with: rustc -o <folder>/yt-dlp.exe scripts/dev/fake-yt-dlp.rs
use std::{env, fs, io::Write, path::PathBuf, process::exit, thread::sleep, time::Duration};

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let here = env::current_exe().unwrap().parent().unwrap().to_path_buf();
    let mut log = fs::OpenOptions::new().create(true).append(true).open(here.join("calls.txt")).unwrap();
    let _ = writeln!(log, "{}", args.join("\t"));
    let link = args.last().cloned().unwrap_or_default();
    if args.len() < 2 || args[args.len() - 2] != "--" { eprintln!("ERROR: the link has no -- before it"); exit(2) }
    let read = |name: String| fs::read_to_string(here.join(name)).ok();
    let id = link.trim_end_matches("/videos").rsplit(['=', '/', '@']).next().unwrap_or("").to_string();
    if args.iter().any(|a| a == "--flat-playlist") {
        match read(format!("{id}.json")) { Some(t) => println!("{t}"), None => { eprintln!("ERROR: [youtube:tab] {id}: Unable to download webpage: getaddrinfo failed"); exit(1) } }
        return;
    }
    if let Some(e) = read(format!("{id}.error")) { eprintln!("{e}"); exit(1) }
    if args.iter().any(|a| a.starts_with("%(.{")) {
        println!("{}", read(format!("{id}.facts")).unwrap_or(format!(r#"{{"id": "{id}", "duration": 600, "live_status": "not_live", "filesize": 5000}}"#)).trim());
        return;
    }
    let after = |k: &str, n: usize| args.iter().enumerate().filter(|(_, a)| *a == k).nth(n).and_then(|(i, _)| args.get(i + 1)).cloned().unwrap_or_default();
    let name = after("-o", 0).replace("%(title)s", &format!("Made up {id}")).replace("%(ext)s", "mp4");
    let temp = PathBuf::from(after("-P", 1).trim_start_matches("temp:"));
    let file = PathBuf::from(after("-P", 0)).join(&name);
    let slow = read("slow".into()).and_then(|s| s.trim().parse().ok()).unwrap_or(0);
    fs::create_dir_all(&temp).unwrap();
    println!("[info] {id}: Downloading 1 format(s): 299+140");
    for part in ["f299.mp4", "f140.m4a"] {
        println!("[download] Destination: {}", temp.join(name.replace("mp4", part)).display());
        fs::write(temp.join("part"), "half").unwrap();
        for p in 0..=10 {
            println!("[download]  {}.0% of 5.00KiB at 2.50MiB/s ETA 00:{:02}", p * 10, 10 - p);
            let _ = std::io::stdout().flush();
            sleep(Duration::from_millis(slow));
        }
    }
    fs::write(&file, fs::read(here.join("video.mp4")).unwrap_or(vec![0; 5000])).unwrap();
    if args.iter().any(|a| a == "--write-thumbnail") { fs::write(file.with_extension("jpg"), [0xff, 0xd8, 0xff]).unwrap(); }
    println!("{}", file.display());
}
