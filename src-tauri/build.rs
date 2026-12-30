fn main() {
    over();
    tauri_build::build()
}

/// The small helper that may lie above Start (over/main.rs) is a program of its own. It is built here, and life-os.exe carries it inside.
fn over() {
    let env = |k: &str| std::env::var(k).unwrap_or_default();
    let to = std::path::PathBuf::from(env("OUT_DIR")).join("life-os-over.exe");
    println!("cargo:rerun-if-changed=over");
    if env("CARGO_CFG_TARGET_OS") != "windows" { std::fs::write(&to, "").expect("the helper"); return; }
    let mut c = std::process::Command::new(env("RUSTC"));
    // `crt-static`: it needs no other file beside it.
    c.args(["over/main.rs", "--edition", "2024", "-C", "opt-level=s", "-C", "panic=abort", "-C", "strip=symbols", "-C", "target-feature=+crt-static", "--target", &env("TARGET"), "-o"]).arg(&to);
    let linker = env("RUSTC_LINKER");
    if !linker.is_empty() { c.arg(format!("-Clinker={linker}")); }
    assert!(c.status().expect("rustc").success(), "the helper above Start did not build");
}
