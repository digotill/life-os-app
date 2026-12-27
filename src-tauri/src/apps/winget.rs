//! winget, Windows' own install tool: what it prints, and its command lines. Arguments are fixed, but for one checked id.

use std::io::Read;
use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

pub const MISSING: &str = "no winget";

/// Only winget's own source: the Store updates its apps itself, and asks for its terms first.
pub const LIST: &[&str] = &["upgrade", "--source", "winget", "--disable-interactivity"];
/// Every app winget knows, also those with nothing new.
pub const KNOWN: &[&str] = &["list", "--source", "winget", "--disable-interactivity"];
pub const PINS: &[&str] = &["pin", "list", "--disable-interactivity"];

#[derive(Debug, PartialEq, Clone)]
pub struct Row {
    pub name: String,
    pub id: String,
    pub version: String,
    pub available: String,
}

/// An id winget takes on a command line. Not one of the `ARP\...` or `MSIX\...` ids of apps it only found, never an option.
pub fn is_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 128 && !id.starts_with('-') && id.chars().all(|c| c.is_ascii_alphanumeric() || "._+~-".contains(c))
}

/// One app alone, never `--all`. `alone`: nobody is there to answer Windows, so only an installer for this user.
pub fn update_args(id: &str, alone: bool) -> Result<Vec<&str>, String> {
    if !is_id(id) { return Err("Windows' install tool does not know this app.".into()); }
    let mut a = vec!["upgrade", "--id", id, "--exact", "--source", "winget", "--silent", "--disable-interactivity"];
    if alone { a.extend(["--scope", "user"]); }
    Ok(a)
}

pub fn pin_args(id: &str, hold: bool) -> Result<Vec<&str>, String> {
    if !is_id(id) { return Err("Windows' install tool does not know this app.".into()); }
    Ok(vec!["pin", if hold { "add" } else { "remove" }, "--id", id, "--exact", "--source", "winget", "--disable-interactivity"])
}

/// winget counts a wide letter as two columns. A filler after each one makes the index the column.
fn columns(line: &str) -> Vec<char> {
    let mut out = Vec::with_capacity(line.len());
    for c in line.chars() {
        out.push(c);
        if matches!(c as u32, 0x1100..=0x115F | 0x2E80..=0xA4CF | 0xAC00..=0xD7A3 | 0xF900..=0xFAFF | 0xFE30..=0xFE6F | 0xFF00..=0xFF60 | 0xFFE0..=0xFFE6 | 0x1F300..=0x1FAFF) { out.push('\0'); }
    }
    out
}

/// The rows of the first table, cut where the header's words start, whatever their language; None without a table.
/// Only the first: `upgrade` prints a second one of apps that have to be named. A row that does not fit is left out alone.
fn table(output: &str) -> Option<Vec<Vec<String>>> {
    // A spinner writes over its line with carriage returns: what comes after the last one is what shows.
    let lines: Vec<Vec<char>> = output.split('\n').map(|l| l.trim_end_matches('\r')).map(|l| columns(l.rsplit('\r').next().unwrap_or(l))).collect();
    let line_of_dashes = |l: &Vec<char>| l.len() > 10 && l.iter().all(|c| *c == '-');
    let rule = lines.iter().position(line_of_dashes).filter(|r| *r > 0)?;
    // The line above the next one is the second table's header.
    let end = lines[rule + 1..].iter().position(line_of_dashes).map_or(lines.len(), |n| rule + n);
    let head = &lines[rule - 1];
    let at: Vec<usize> = (0..head.len()).filter(|&i| head[i] != ' ' && (i == 0 || head[i - 1] == ' ')).collect();
    if at.len() < 3 { return None; }
    let mut rows = Vec::new();
    for line in &lines[rule + 1..end.max(rule + 1)] {
        // A row reaches the third column, the count line after the last one does not.
        if line.len() <= at[2] { break; }
        if line[at[1] - 1] != ' ' || line[at[2] - 1] != ' ' { continue; }
        let cells: Vec<String> = at.iter().enumerate().map(|(n, &from)| {
            let to = at.get(n + 1).copied().unwrap_or(line.len()).min(line.len());
            line.get(from..to).unwrap_or(&[]).iter().filter(|c| **c != '\0').collect::<String>().trim().to_string()
        }).collect();
        if !cells[1].is_empty() && !cells[2].is_empty() { rows.push(cells); }
    }
    Some(rows)
}

/// The apps with an update. None when winget failed: no table and no exit code for "nothing found", or not one row to read.
pub fn upgrades(code: u32, output: &str) -> Option<Vec<Row>> {
    let Some(rows) = table(output) else { return [0, 0x8A15_0014, 0x8A15_002B].contains(&code).then(Vec::new) };
    if rows.is_empty() { return None; }
    Some(rows.into_iter().filter(|r| r.len() >= 4).map(|r| Row { name: r[0].clone(), id: r[1].clone(), version: r[2].clone(), available: r[3].clone() }).collect())
}

/// The apps on hold, or all that winget knows: Name, Id, Version, then more that is not read.
pub fn pins(output: &str) -> Vec<Row> {
    table(output).unwrap_or_default().into_iter().map(|r| Row { name: r[0].clone(), id: r[1].clone(), version: r[2].clone(), available: String::new() }).collect()
}

/// What an update did, in words. The codes are in winget's own list, `returnCodes.md`.
pub fn outcome(code: u32, output: &str, to: &str) -> (bool, String) {
    let text = match code {
        0 => return (true, format!("Updated to {to}")),
        0x8A15_0109 | 0x8A15_010B => return (true, format!("Updated to {to}. Restart Windows to finish.")),
        0x8A15_0008 => "The download stopped. Check the internet and try again.",
        0x8A15_0011 => "The download was not the file its maker promised, so nothing was installed. Try again tomorrow.",
        0x8A15_0006 => "Its installer stopped before it was done. Try again, or update it in the app itself.",
        0x8A15_0101 | 0x8A15_0103 | 0x8A15_0111 => "It is running. Close it and try again.",
        0x8A15_0102 => "Another install is running. Try again later.",
        0x8A15_0105 => "The disk is full.",
        0x8A15_0107 => "There is no internet.",
        0x8A15_010A => "Windows has to restart first.",
        0x8A15_010C => "Windows did not get a yes, so nothing changed.",
        0x8A15_0010 => "There is no installer that fits this PC. Update it in the app itself.",
        0x8A15_002B | 0x8A15_004F => "There is nothing newer now.",
        _ => return (false, format!("{} (0x{code:08X})", last_line(output))),
    };
    (false, text.into())
}

fn last_line(output: &str) -> String {
    let line = output.split(['\n', '\r']).map(str::trim).rfind(|l| l.chars().any(char::is_alphabetic)).unwrap_or("Windows' install tool said nothing");
    line.chars().take(200).collect()
}

/// winget's own place. Never another program of that name from PATH.
pub fn exe() -> std::path::PathBuf { std::path::PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default()).join(r"Microsoft\WindowsApps\winget.exe") }

/// Runs winget with no window and no input, and waits. Past `limit` a question is stopped; an install is left to finish.
pub fn run(args: &[&str], limit: Duration) -> Result<(u32, String), String> {
    if super::test().is_some() {
        super::win::launch("winget", &args.join(" "), "")?;
        if args.contains(&"--id") { return Ok((0, String::new())); }
        return std::fs::read_to_string(super::home().join("winget").join(format!("{}.txt", args[0]))).map(|t| (0, t)).map_err(|_| MISSING.into());
    }
    let mut command = Command::new(exe());
    // Nobody is there to answer, so an installer that only asks in its own file runs as this user. winget itself still asks
    // for one whose manifest says elevationRequired: that prompt waits for the user.
    if args.contains(&"--scope") { command.env("__COMPAT_LAYER", "RunAsInvoker"); }
    let mut child = command.args(args).creation_flags(0x0800_0000).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn()
        .map_err(|e| if e.kind() == std::io::ErrorKind::NotFound { MISSING.to_string() } else { format!("Windows' install tool did not start: {e}") })?;
    let mut pipe = child.stdout.take().ok_or("Windows' install tool did not start")?;
    let reader = std::thread::spawn(move || { let mut b = Vec::new(); let _ = pipe.read_to_end(&mut b); String::from_utf8_lossy(&b).into_owned() });
    let since = Instant::now();
    loop {
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            return Ok((status.code().unwrap_or(1) as u32, reader.join().unwrap_or_default()));
        }
        if since.elapsed() > limit {
            if args.contains(&"--silent") { return Err("It takes very long. Check again later.".into()); }
            let _ = child.kill();
            return Err("Windows' install tool did not answer. Check the internet and try again.".into());
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // winget's real layout, with made-up apps.
    const UPGRADE: &str = "\
Name        Id                   Version Available Source
---------------------------------------------------------
Paint Notes Example.PaintNotes_1 2.1.334 2.1.341   winget
uv          astral-sh.uv         0.13.13 0.13.15   winget
2 upgrades available.
";
    const PINNED: &str = "\
Name    Id              Version  Source Pin type
------------------------------------------------
Chatter Example.Chatter 1.0.9273 winget Pinning
";

    #[test]
    fn upgrades_read_with_carriage_returns_a_spinner_and_a_second_table() {
        let crlf = UPGRADE.replace('\n', "\r\n");
        let second = format!("{UPGRADE}\nThese need their name:\nName  Id          Version Available Source\n------------------------------------------\nThing Some.Thing  1.0     2.0       winget\n");
        for output in [UPGRADE.to_string(), crlf.clone(), format!("   - \r   \\ \r{crlf}"), second] {
            let rows = upgrades(0, &output).unwrap();
            assert_eq!(rows.len(), 2, "{output}");
            assert_eq!(rows[0], Row { name: "Paint Notes".into(), id: "Example.PaintNotes_1".into(), version: "2.1.334".into(), available: "2.1.341".into() });
            assert_eq!((rows[1].id.as_str(), rows[1].available.as_str()), ("astral-sh.uv", "0.13.15"));
        }
    }

    #[test]
    fn other_languages_wide_letters_and_no_source_column() {
        let pt = "Nome                 ID              Versão  Disponível\n--------------------------------------------------------\nPacote de Experiência Example.Pacote 1.0     2.0\n";
        assert_eq!(upgrades(0, pt), None); // a name over its column is not cut wrong, and not one row to read is not "up to date"
        let pt = "Nome                  ID              Versão  Disponível\n---------------------------------------------------------\nPacote de Experiência Example.Pacote  1.0     2.0\n微信                  Tencent.Example < 2.0   3.0\n";
        let rows = upgrades(0, pt).unwrap();
        assert_eq!((rows[0].name.as_str(), rows[0].available.as_str()), ("Pacote de Experiência", "2.0"));
        assert_eq!((rows[1].name.as_str(), rows[1].id.as_str(), rows[1].version.as_str()), ("微信", "Tencent.Example", "< 2.0"));
    }

    #[test]
    fn one_odd_row_costs_only_itself() {
        let odd = UPGRADE.replace("Paint Notes Example.PaintNotes_1 2.1.334 2.1.341 ", "Kernel      Example.Kernel       6.2 (5) 6.2 (6) \nPaint Notes Pro Example.PaintNotes 1.0  2.0    ");
        let rows = upgrades(0, &odd).unwrap();
        assert_eq!(rows.iter().map(|r| (r.id.as_str(), r.version.as_str(), r.available.as_str())).collect::<Vec<_>>(), [("Example.Kernel", "6.2 (5)", "6.2 (6)"), ("astral-sh.uv", "0.13.13", "0.13.15")]);
        // Short names: the count line reaches the third column, and the second table must still stay out.
        let small = "Name Id   Version Available\n---------------------------\nuv   a.uv 1.0     1.1\n1 upgrades available.\nThese need their name: a sentence\nName Id   Version Available\n---------------------------\nxy   a.xy 1.0     2.0\n";
        assert_eq!(upgrades(0, small).unwrap().iter().filter(|r| is_id(&r.id)).map(|r| r.id.as_str()).collect::<Vec<_>>(), ["a.uv"]);
    }

    #[test]
    fn nothing_new_is_not_a_failure() {
        for code in [0, 0x8A15_0014, 0x8A15_002B] { assert_eq!(upgrades(code, "No installed package found matching input criteria.\r\n"), Some(vec![])); }
        assert_eq!(upgrades(0x8A15_000F, "Failed when searching source: winget\r\n0x8a15000f\r\n"), None);
        assert_eq!(upgrades(1, ""), None);
    }

    #[test]
    fn the_hold_list_reads() {
        assert_eq!(pins(PINNED), vec![Row { name: "Chatter".into(), id: "Example.Chatter".into(), version: "1.0.9273".into(), available: String::new() }]);
        assert!(pins("There are no pins configured.\r\n").is_empty());
    }

    #[test]
    fn the_list_of_known_apps_reads_with_and_without_a_new_version() {
        let list = "Name        Id             Version  Available Source\n------------------------------------------------------\nPaint Notes Example.Paint  2.1.334  2.1.341   winget\nChatter     Example.Chat   1.0.9273           winget\nLong Name … Example.Long   < 3.0              winget\n";
        assert_eq!(pins(list).iter().map(|r| (r.name.as_str(), r.id.as_str())).collect::<Vec<_>>(), [("Paint Notes", "Example.Paint"), ("Chatter", "Example.Chat"), ("Long Name …", "Example.Long")]);
        assert!(pins("No installed package found matching input criteria.\r\n").is_empty());
    }

    #[test]
    fn a_command_names_one_app_and_never_all() {
        assert_eq!(update_args("astral-sh.uv", false).unwrap().join(" "), "upgrade --id astral-sh.uv --exact --source winget --silent --disable-interactivity");
        assert!(update_args("astral-sh.uv", true).unwrap().ends_with(&["--scope", "user"]));
        assert_eq!(pin_args("A.B", true).unwrap().join(" "), "pin add --id A.B --exact --source winget --disable-interactivity");
        assert_eq!(pin_args("A.B", false).unwrap()[1], "remove");
        for bad in ["", "--all", "-h", "x\" --all \"", "a b", r"ARP\Machine\X64\Steam App 1", "a…", "a&b"] {
            assert!(update_args(bad, false).is_err() && pin_args(bad, true).is_err(), "{bad}");
        }
        for args in [LIST, PINS, KNOWN] { assert!(!args.iter().any(|a| a.contains("all") && *a != "--all-versions" || a.contains("accept"))); }
    }

    #[test]
    fn an_exit_code_becomes_words() {
        assert_eq!(outcome(0, "", "2.0"), (true, "Updated to 2.0".into()));
        assert!(outcome(0x8A15_0109, "", "2.0").0);
        assert_eq!(outcome(0x8A15_010C, "", "2.0"), (false, "Windows did not get a yes, so nothing changed.".into()));
        assert_eq!(outcome(0x8A15_0108, "Starting\r\n  ██  \r\nInstaller failed with exit code: 5\r\n", "2.0"), (false, "Installer failed with exit code: 5 (0x8A150108)".into()));
    }
}
