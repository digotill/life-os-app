//! Tests never touch the real files. Before the first test runs, OneDrive and LOCALAPPDATA of this process become folders in Temp.
//! They stay as they are when someone already gave the tests other ones, and for the trials behind `--ignored`: some of those look at
//! what is really on this computer.

use std::path::PathBuf;

fn real(profile: &str, local: &str) -> bool { local.to_lowercase() == format!(r"{profile}\AppData\Local").to_lowercase() }

extern "C" fn begin() {
    let var = |k: &str| std::env::var(k).unwrap_or_default();
    if !real(&var("USERPROFILE"), &var("LOCALAPPDATA")) || std::env::args().any(|a| a == "--ignored" || a == "--include-ignored") { return; }
    let d: PathBuf = std::env::temp_dir().join("life-os-tests");
    for (k, name) in [("OneDrive", "OneDrive"), ("LOCALAPPDATA", r"AppData\Local")] {
        let to = d.join(name);
        let _ = std::fs::create_dir_all(&to);
        // SAFETY: nothing else runs yet, so nobody reads them at the same time.
        unsafe { std::env::set_var(k, to) }
    }
}
/// Windows calls what stands in this section before `main`: the tests of Rust have no other place that comes first.
#[used]
#[unsafe(link_section = ".CRT$XCU")]
static BEGIN: extern "C" fn() = begin;

#[test]
fn no_test_sees_the_real_folders() {
    assert!(real(r"C:\Users\x", r"C:\users\x\appdata\local") && !real(r"C:\Users\x", r"D:\copy\local"));
    if std::env::args().any(|a| a == "--ignored" || a == "--include-ignored") { return; }
    let profile = std::env::var("USERPROFILE").unwrap();
    assert!(!real(&profile, &std::env::var("LOCALAPPDATA").unwrap()));
    assert_ne!(crate::library::onedrive(), PathBuf::from(profile).join("OneDrive"));
}
