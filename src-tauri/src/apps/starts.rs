//! How Windows could start each installed app at sign-in, for the switches of PC > Apps. It reads, and starts nothing.

use super::find::steam_id;
use super::installed::{self, Entry};
use crate::pc::startup::{program, Store, LONGEST};

pub struct App {
    pub id: String,
    /// Its row in the list of apps.
    pub row: String,
    pub name: String,
    pub maker: String,
    /// Its own folder, or "".
    pub dir: String,
    /// the user hid it from the list of apps.
    pub hidden: bool,
    pub how: How,
}

#[derive(Debug, PartialEq)]
pub enum How {
    /// A command line for the Run key.
    Line(String),
    /// Its shortcut in the Start menu, to copy.
    Copy(String),
    /// A Store app: the id that starts it.
    Store(String),
    /// A game its launcher starts by an address.
    Address(String),
    /// A command line tool or a part: there is no window to open.
    Nothing,
}

pub fn installed() -> Vec<Entry> { installed::entries() }

pub fn apps(s: &dyn Store, all: Vec<Entry>) -> Vec<App> {
    all.into_iter().map(|e| App {
        how: how(s, &e), dir: if installed::own_folder(&e.dir) { e.dir } else { String::new() }, hidden: e.hidden, row: e.id.clone(), id: e.id, name: e.name, maker: e.publisher,
    }).collect()
}

pub fn letters(s: &str) -> String { s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect() }

/// "Microsoft OneDrive" by Microsoft calls itself "OneDrive" too.
fn short<'a>(name: &'a str, maker: &str) -> &'a str {
    let first = maker.split([' ', ',']).next().unwrap_or("");
    name.split_once(' ').filter(|(a, _)| !first.is_empty() && a.eq_ignore_ascii_case(first)).map_or(name, |(_, rest)| rest)
}

/// The names an entry of this app may have, as letters.
pub fn names(a: &App) -> [String; 2] { [letters(&a.name), letters(short(&a.name, &a.maker))] }

/// The finder knows what opens each app. Here that becomes something Windows can start at sign-in.
fn how(s: &dyn Store, e: &Entry) -> How {
    if let Some(game) = steam_id(&e.command) {
        let steam = program(&e.command);
        return if s.exists(&steam) { How::Line(format!("\"{steam}\" steam://rungameid/{game}")) } else { How::Address(format!("steam://rungameid/{game}")) };
    }
    if !e.store.is_empty() { return How::Store(e.store.clone()); }
    let Some(o) = e.open.as_ref().filter(|_| !e.tool) else { return How::Nothing };
    if o.file.contains("://") { return How::Address(o.file.clone()); }
    let line = |exe: &str, args: &str| Some(format!("\"{exe}\" {args}").trim_end().to_string()).filter(|l| l.encode_utf16().count() <= LONGEST);
    if !o.file.to_lowercase().ends_with(".lnk") { return if is_app(&o.file) && s.exists(&o.file) { line(&o.file, &o.args).map_or(How::Nothing, How::Line) } else { How::Nothing }; }
    match s.link(&o.file) {
        // A start line in the registry has no "Start in" folder, a shortcut keeps it. A script needs its shortcut too.
        Some((exe, _, dir)) if s.exists(&exe) && (is_app(&exe) && elsewhere(&dir, &exe) || is_script(&exe)) => How::Copy(o.file.clone()),
        Some((exe, args, _)) if is_app(&exe) && s.exists(&exe) => line(&exe, &args).map_or_else(|| How::Copy(o.file.clone()), How::Line),
        // An installer can write a shortcut that names no program. Windows still opens it, so a copy does too.
        Some((exe, ..)) if exe.is_empty() || exe.to_lowercase().contains(r"\windows\installer\") => How::Copy(o.file.clone()),
        _ => How::Nothing,
    }
}

/// A program with a full path.
fn is_app(exe: &str) -> bool { let low = exe.to_lowercase(); low.ends_with(".exe") && low.as_bytes().get(1) == Some(&b':') && !low.contains(r"\windows\installer\") }

fn is_script(file: &str) -> bool { let low = file.to_lowercase(); [".bat", ".cmd", ".jar"].iter().any(|x| low.ends_with(x)) }

/// A folder to start in that is not the program's own.
fn elsewhere(dir: &str, exe: &str) -> bool { !dir.is_empty() && exe.rsplit_once('\\').is_none_or(|(home, _)| !dir.trim_end_matches('\\').eq_ignore_ascii_case(home)) }

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::installed::Open;
    use crate::pc::startup::Value;

    struct Made(Vec<&'static str>, Vec<(&'static str, &'static str, &'static str, &'static str)>);
    impl Store for Made {
        fn about(&self, _: &str) -> Option<(String, String)> { None }
        fn keys(&self, _: &str) -> Vec<String> { vec![] }
        fn names(&self, _: &str) -> Vec<String> { vec![] }
        fn get(&self, _: &str, _: &str) -> Option<Value> { None }
        fn put(&self, _: &str, _: &str, _: Option<&Value>) -> bool { panic!("this list writes nothing") }
        fn exists(&self, path: &str) -> bool { self.0.contains(&path) }
        fn link(&self, path: &str) -> Option<(String, String, String)> { self.1.iter().find(|l| l.0 == path).map(|l| (l.1.into(), l.2.into(), l.3.into())) }
        fn app_link(&self, _: &str) -> Option<Vec<u8>> { None }
        fn shown(&self, _: &str) -> Option<String> { None }
        fn tasks(&self) -> Vec<(String, String)> { vec![] }
        fn service(&self, _: &str, _: u32, _: bool) -> bool { false }
        fn task(&self, _: &str, _: bool) -> bool { false }
        fn task_out(&self, _: &str) -> bool { false }
        fn task_back(&self, _: &str, _: &str) -> bool { false }
    }

    #[test]
    fn each_kind_of_app_starts_its_own_way() {
        let long = "x".repeat(300);
        let s = Made(vec![r"C:\Board\start.bat", r"C:\Chat\Update.exe", r"C:\Paint\Paint.exe", r"C:\Drive\drive.exe", r"C:\Steam\steam.exe", r"C:\Long\long.exe"], vec![
            ("chat.lnk", r"C:\Chat\Update.exe", "--start chat.exe", r"C:\Chat\"), ("drive.lnk", r"C:\Drive\drive.exe", "", ""), ("advertised.lnk", "", "", ""), ("long.lnk", r"C:\Long\long.exe", Box::leak(long.into_boxed_str()), ""), ("manual.lnk", r"C:\Manual\manual.pdf", "", ""),
            ("away.lnk", r"C:\Drive\drive.exe", "", r"D:\Files"), ("script.lnk", r"C:\Board\start.bat", "", r"C:\Board"),
        ]);
        let open = |file: &str, args: &str| Entry { name: "X".into(), open: Some(Open { file: file.into(), args: args.into(), dir: String::new() }), ..Default::default() };
        let how = |e: Entry| how(&s, &e);
        assert_eq!(how(open("chat.lnk", "")), How::Line(r#""C:\Chat\Update.exe" --start chat.exe"#.into()));
        assert_eq!(how(open("drive.lnk", "")), How::Line(r#""C:\Drive\drive.exe""#.into()));
        for link in ["advertised.lnk", "long.lnk", "away.lnk", "script.lnk"] { assert_eq!(how(open(link, "")), How::Copy(link.into())); }
        assert_eq!(how(open(r"C:\Paint\Paint.exe", "")), How::Line(r#""C:\Paint\Paint.exe""#.into()));
        assert_eq!(how(open(r"C:\Paint\Paint.exe", "--game=one")), How::Line(r#""C:\Paint\Paint.exe" --game=one"#.into())); // a launcher that starts one game
        for (file, args) in [("manual.lnk", ""), ("none.lnk", ""), (r"C:\Away\away.exe", ""), ("paint.exe", ""), (r"C:\Paint\Paint.exe", &"x".repeat(300))] { assert_eq!(how(open(file, args)), How::Nothing, "{file}"); }
        assert_eq!(how(Entry::default()), How::Nothing);
        assert_eq!(how(Entry { tool: true, ..open(r"C:\Paint\Paint.exe", "") }), How::Nothing); // it opens in a terminal, never at sign-in
        let steam = |exe: &str| Entry { command: format!("\"{exe}\" steam://uninstall/42"), ..open("steam://rungameid/42", "") };
        assert_eq!(how(steam(r"C:\Steam\steam.exe")), How::Line(r#""C:\Steam\steam.exe" steam://rungameid/42"#.into()));
        assert_eq!(how(steam(r"D:\Steam\steam.exe")), How::Address("steam://rungameid/42".into()));
        let epic = "com.epicgames.launcher://apps/n%3Ai%3ASugar?action=launch&silent=true";
        assert_eq!(how(Entry { epic: "n:i:Sugar".into(), ..open(epic, "") }), How::Address(epic.into()));
        assert_eq!(how(Entry { store: "A.B_x!App".into(), ..Default::default() }), How::Store("A.B_x!App".into()));
    }

    #[test]
    fn an_app_answers_to_its_name_without_its_maker() {
        assert_eq!((short("Microsoft OneDrive", "Microsoft Corporation"), short("Steam", "Valve"), short("Notes", "")), ("OneDrive", "Steam", "Notes"));
    }
}
