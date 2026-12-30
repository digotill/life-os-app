//! Pictures that a page hands over: a safe name, a place in a folder of the data, and back as a data URL.

use crate::plan::file_stem;
use base64::{engine::general_purpose::STANDARD, Engine};
use std::{fs, path::Path};

type R<T> = Result<T, String>;

const MAX: usize = 8 * 1024 * 1024;
const TYPES: [(&str, &str); 5] = [("png", "image/png"), ("jpg", "image/jpeg"), ("jpeg", "image/jpeg"), ("webp", "image/webp"), ("gif", "image/gif")];

fn mime(ext: &str) -> Option<&'static str> { TYPES.iter().find(|(e, _)| *e == ext.to_lowercase()).map(|(_, m)| *m) }

/// A photo file name from a typed one: safe stem, known extension only.
pub fn photo_name(name: &str) -> R<String> {
    let (stem, ext) = name.rsplit_once('.').ok_or("The photo needs a file name ending .png, .jpg, .webp or .gif")?;
    let ext = ext.to_lowercase();
    mime(&ext).ok_or("Only png, jpg, webp and gif photos work")?;
    let stem: String = file_stem(stem).chars().filter(|c| !"[]()".contains(*c)).collect();
    Ok(format!("{}.{ext}", if stem.trim().is_empty() { "photo" } else { stem.trim() }))
}

/// Saves the bytes in `dir\folder` under a free name. Returns the stored name.
pub(crate) fn store_photo(dir: &Path, folder: &str, name: &str, b64: &str) -> R<String> {
    let name = photo_name(name)?;
    if b64.len() > MAX * 4 / 3 + 8 { return Err("That photo is over 8 MB".into()); }
    let bytes = STANDARD.decode(b64.trim()).map_err(|_| "The photo did not come through".to_string())?;
    if bytes.is_empty() || bytes.len() > MAX { return Err("A photo must be between 1 byte and 8 MB".into()); }
    let (stem, ext) = name.rsplit_once('.').unwrap_or((&name, ""));
    let folder = dir.join(folder);
    fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    let (mut got, mut n) = (name.clone(), 1);
    while folder.join(&got).exists() { n += 1; got = format!("{stem} {n}.{ext}"); }
    fs::write(folder.join(&got), bytes).map_err(|e| e.to_string())?;
    Ok(got)
}

/// A photo as a data URL. `file` is its name in the folder, never a path.
pub(crate) fn photo_data_in(dir: &Path, folder: &str, file: &str) -> R<String> {
    if file.is_empty() || file.contains(['/', '\\', ':']) || file.starts_with('.') { return Err(format!("Unknown photo: {file}")); }
    let m = file.rsplit_once('.').and_then(|(_, e)| mime(e)).ok_or("Unknown photo type")?;
    let p = dir.join(folder).join(file);
    if fs::metadata(&p).map_err(|_| format!("Missing photo: {file}"))?.len() > MAX as u64 { return Err("That photo is over 8 MB".into()); }
    Ok(format!("data:{m};base64,{}", STANDARD.encode(fs::read(&p).map_err(|e| e.to_string())?)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn photo_names_are_safe() {
        assert_eq!(photo_name("My Trip.JPG").unwrap(), "My Trip.jpg");
        assert_eq!(photo_name("..\\..\\evil.png").unwrap(), "evil.png");
        assert_eq!(photo_name("a:b[1](x).webp").unwrap(), "ab1x.webp");
        assert_eq!(photo_name(".png").unwrap(), "photo.png");
        assert!(photo_name("run.exe").is_err());
        assert!(photo_name("noext").is_err());
        assert!(photo_name("x.svg").is_err());
    }

    #[test]
    fn a_picture_goes_in_under_a_free_name_and_comes_back() {
        let d = std::env::temp_dir().join(format!("life-os-pictures-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let b64 = STANDARD.encode([1u8, 2, 3]);
        assert_eq!(store_photo(&d, "closet", "a/b.png", &b64).unwrap(), "ab.png");
        assert_eq!(store_photo(&d, "closet", "ab.png", &b64).unwrap(), "ab 2.png");
        assert!(photo_data_in(&d, "closet", "ab.png").unwrap().starts_with("data:image/png;base64,AQID"));
        for bad in ["../vision.md", "..\\x.png", "C:x.png", ".hidden.png", "", "vision.md"] { assert!(photo_data_in(&d, "closet", bad).is_err(), "{bad}"); }
        // The lines of the Closet are typed by hand too: a hidden photo is no picture of a coat.
        for bad in [r"..\..\..\02_Files\Pictures\Photos\_private\2024\2024-03\a.jpg", "_private/a.jpg", r"C:\Photos\_private\a.jpg"] { assert!(photo_data_in(&d, "closet", bad).unwrap_err().starts_with("Unknown photo"), "{bad}"); }
        assert!(store_photo(&d, "closet", "x.png", "!!!").is_err());
        assert!(store_photo(&d, "closet", "x.png", &STANDARD.encode(vec![0u8; MAX + 1])).is_err());
        assert!(!d.join("closet").join("x.png").exists());
        let _ = fs::remove_dir_all(&d);
    }
}
