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

/// Both of People.
pub const BOTH: &[Model] = &[FIND, TELL];

pub(crate) fn there(d: &Path, all: &[Model]) -> bool { all.iter().all(|m| fs::metadata(d.join(m.name)).is_ok_and(|f| f.len() == m.size)) }

/// Gets what is missing. `go`: false ends it. `far` hears how much of it is here, 0 to 100.
pub(crate) fn get(d: &Path, models: &[Model], go: &dyn Fn() -> bool, far: &dyn Fn(usize)) -> R<()> {
    fs::create_dir_all(d).map_err(|e| e.to_string())?;
    let all: u64 = models.iter().map(|m| m.size).sum();
    let mut before = 0;
    for m in models {
        if !fs::metadata(d.join(m.name)).is_ok_and(|f| f.len() == m.size) { one(d, m, go, &|n| far(((before + n) * 100 / all) as usize))?; }
        before += m.size;
    }
    Ok(())
}

fn one(d: &Path, m: &Model, go: &dyn Fn() -> bool, far: &dyn Fn(u64)) -> R<()> {
    const NET: &str = "The finder could not be downloaded. Look at the internet and press Go on.";
    // A test window never uses the network.
    if crate::updates::net::fake().is_some() { return Err(NET.into()); }
    let mut res = ureq::get(format!("https://huggingface.co/{}", m.from)).config().timeout_global(Some(Duration::from_secs(1800))).build().header("User-Agent", "LifeOSDesktop").call().map_err(|_| NET)?;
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
        if sum != m.sum { return Err("The finder came damaged. Press Go on to get it once more.".to_string()); }
        f.sync_all().map_err(|e| e.to_string())
    })();
    match r { Ok(()) => fs::rename(&part, d.join(m.name)).map_err(|e| e.to_string()), Err(e) => { let _ = fs::remove_file(&part); Err(e) } }
}
