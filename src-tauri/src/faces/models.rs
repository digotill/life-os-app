//! The two small files that find and compare faces, 39 MB together. They come once, from the pages of OpenCV at Hugging Face, when he
//! presses the button, and only when each byte is the one that was looked at. No picture ever goes the other way.

use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::{fs, time::Duration};

type R<T> = Result<T, String>;

/// `from`: the page at Hugging Face and the file there.
pub(crate) struct Model { pub name: &'static str, pub from: &'static str, pub size: u64, pub sum: &'static str }

pub const FIND: Model = Model { name: "yunet.onnx", from: "opencv/face_detection_yunet/resolve/main/face_detection_yunet_2023mar.onnx", size: 232_589, sum: "8f2383e4dd3cfbb4553ea8718107fc0423210dc964f9f4280604804ed2552fa4" };
pub const TELL: Model = Model { name: "sface.onnx", from: "opencv/face_recognition_sface/resolve/main/face_recognition_sface_2021dec.onnx", size: 38_696_353, sum: "0ba9fbfa01b5270c96627c4ef784da859931e02f04419c829e83484087c34e79" };

/// They are not of him, so they stay when he deletes all that was found.
pub fn dir() -> PathBuf { super::dir().with_file_name("face-models") }

/// Those from before. Nothing reads them any more.
pub const OLD: [&str; 0] = [];

/// Both of People.
pub const BOTH: &[Model] = &[FIND, TELL];

/// The name of the model that compares faces. With another one all photos are looked at anew.
pub fn name() -> &'static str { TELL.name }

pub(crate) fn there(d: &Path, all: &[Model]) -> bool { all.iter().all(|m| fs::metadata(d.join(m.name)).is_ok_and(|f| f.len() == m.size)) }

/// So many MB of it are not here yet.
pub(crate) fn missing(d: &Path, all: &[Model]) -> u64 { all.iter().filter(|m| !there(d, std::slice::from_ref(*m))).map(|m| m.size).sum::<u64>().div_ceil(1_000_000) }

/// Gets what is missing. `go`: false ends it. `far` hears how much of it is here, 0 to 100.
pub(crate) fn get(d: &Path, models: &[Model], go: &dyn Fn() -> bool, far: &dyn Fn(usize)) -> R<()> {
    // A test window never uses the network.
    if !there(d, models) && crate::updates::net::fake().is_some() { return Err(NET.into()); }
    fetch(d, models, go, far)
}

/// The download itself. Only `get` calls it, and the two tests that are started by hand.
pub(crate) fn fetch(d: &Path, models: &[Model], go: &dyn Fn() -> bool, far: &dyn Fn(usize)) -> R<()> {
    fs::create_dir_all(d).map_err(|e| e.to_string())?;
    let all: u64 = models.iter().map(|m| m.size).sum();
    let mut before = 0;
    for m in models {
        if !fs::metadata(d.join(m.name)).is_ok_and(|f| f.len() == m.size) { one(d, m, go, &|n| far(((before + n) * 100 / all) as usize))?; }
        before += m.size;
    }
    Ok(())
}

const NET: &str = "The finder could not be downloaded. It tries again by itself when there is internet.";

fn one(d: &Path, m: &Model, go: &dyn Fn() -> bool, far: &dyn Fn(u64)) -> R<()> {
    // 150 minutes a file: enough for the largest one of Photos on a slow line.
    let mut res = ureq::get(format!("https://huggingface.co/{}", m.from)).config().timeout_global(Some(Duration::from_secs(150 * 60))).build().header("User-Agent", "LifeOSDesktop").call().map_err(|_| NET)?;
    let mut body = res.body_mut().with_config().limit(m.size + 1).reader();
    let part = d.join(format!("{}.part", m.name));
    let r = (|| {
        let mut f = fs::File::create(&part).map_err(|e| e.to_string())?;
        let (mut sum, mut n, mut buf) = (Sha256::new(), 0u64, vec![0u8; 256 << 10]);
        loop {
            let got = body.read(&mut buf).map_err(|_| NET)?;
            if got == 0 { break; }
            sum.update(&buf[..got]);
            f.write_all(&buf[..got]).map_err(|e| e.to_string())?;
            n += got as u64;
            far(n);
            if !go() { return Err(String::new()); }
        }
        let sum: String = sum.finalize().iter().map(|b| format!("{b:02x}")).collect();
        if sum != m.sum { return Err("The finder came damaged. It is downloaded again soon.".to_string()); }
        f.sync_all().map_err(|e| e.to_string())
    })();
    match r { Ok(()) => fs::rename(&part, d.join(m.name)).map_err(|e| e.to_string()), Err(e) => { let _ = fs::remove_file(&part); Err(e) } }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The real download of both finders, byte for byte: `cargo test models_live -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn models_live() {
        let d = std::env::temp_dir().join(format!("life-os-models-{}", std::process::id()));
        for all in [BOTH, crate::things::MODELS] {
            fetch(&d, all, &|| true, &|_| ()).unwrap();
            assert!(there(&d, all));
        }
        fs::remove_dir_all(&d).unwrap();
    }
}
