//! The models that look at photos, read from the disk in place of held in memory: 1,230 MB for the one that sees things
//! became 16. `rten` can lend the numbers of a model from its file, and Windows takes
//! them back whenever something else needs the room. That works only when they lie in a file of their own, four bytes each and in line. So a model is laid out
//! that way once, beside the one that was downloaded: its plan, some hundred KB, and its numbers. They give the same answers to the last digit.
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::Path;

type R<T> = Result<T, String>;
fn words(e: std::io::Error) -> String { e.to_string() }

/// The fields of a message in the file (protobuf): the number, the kind, and where its content lies. Of a plain number the content is itself.
struct Field { n: u64, kind: u8, start: u64, at: u64, len: u64 }

fn number(f: &mut impl Read) -> R<(u64, u64)> {
    let (mut v, mut b) = (0u64, [0u8]);
    for i in 0..10 {
        f.read_exact(&mut b).map_err(words)?;
        v |= u64::from(b[0] & 127) << (7 * i).min(63);
        if b[0] < 128 { return Ok((v, i + 1)); }
    }
    Err("not a model".into())
}
fn fields(f: &mut (impl Read + Seek), from: u64, len: u64) -> R<Vec<Field>> {
    let (mut at, end, mut all) = (from, from + len, vec![]);
    while at < end {
        f.seek(SeekFrom::Start(at)).map_err(words)?;
        let (tag, a) = number(f)?;
        let (start, kind) = (at, (tag & 7) as u8);
        at += a;
        let len = match kind { 0 => number(f)?.1, 1 => 8, 5 => 4, 2 => { let (l, a) = number(f)?; at += a; l } _ => return Err("not a model".into()) };
        if len > end - at { return Err("the model is cut off".into()); }
        all.push(Field { n: tag >> 3, kind, start, at, len });
        at += len;
    }
    Ok(all)
}
fn put(out: &mut Vec<u8>, mut v: u64) { while v > 127 { out.push(v as u8 | 128); v >>= 7; } out.push(v as u8); }
fn field(out: &mut Vec<u8>, n: u64, b: &[u8]) { put(out, n << 3 | 2); put(out, b.len() as u64); out.extend_from_slice(b); }

fn wide(h: u16) -> f32 {
    let (s, e, m) = (u32::from(h >> 15) << 31, u32::from(h >> 10 & 31), u32::from(h & 1023));
    match (e, m) {
        (0, _) => { let v = m as f32 * 2f32.powi(-24); if s == 0 { v } else { -v } }
        (31, _) => f32::from_bits(s | 0x7f80_0000 | m << 13),
        _ => f32::from_bits(s | (e + 112) << 23 | m << 13),
    }
}

/// The model `name` of this folder. The first time it is laid out anew, in a few seconds. Without room on the disk it is held in memory as before.
pub(crate) fn open(dir: &Path, name: &str) -> R<rten::Model> {
    let (from, plan) = (dir.join(name), dir.join("thin").join(name));
    // SAFETY: nobody cuts these files while they are read. They are written under other names, and are only ever put in place whole.
    let read = || unsafe { rten::Model::load_mmap(&plan) }.map_err(|e| e.to_string());
    if plan.is_file() && let Ok(m) = read() { return Ok(m); }
    split(&from, &plan).and_then(|()| read()).or_else(|_| rten::Model::load_file(&from).map_err(|e| e.to_string()))
}

/// `to` is the plan, and its numbers go beside it as `<to>.data`. The plan comes last: where it is, all is there.
fn split(from: &Path, to: &Path) -> R<()> {
    let mut f = BufReader::new(File::open(from).map_err(words)?);
    let size = f.get_ref().metadata().map_err(words)?.len();
    let name = format!("{}.data", to.file_name().and_then(|n| n.to_str()).ok_or("no name")?);
    std::fs::create_dir_all(to.parent().ok_or("no folder")?).map_err(words)?;
    let part = |f: &str| to.with_file_name(format!("{f}.{}.part", std::process::id()));
    let (new_plan, new_nums) = (part("plan"), part(&name));
    let _gone = Gone([new_plan.clone(), new_nums.clone()]);
    let mut nums = BufWriter::new(File::create(&new_nums).map_err(words)?);
    let (mut put_at, mut plan, mut graph) = (0u64, vec![], vec![]);
    let copy = |f: &mut BufReader<File>, out: &mut Vec<u8>, from: u64, len: u64| -> R<()> { f.seek(SeekFrom::Start(from)).map_err(words)?; f.by_ref().take(len).read_to_end(out).map_err(words).map(|_| ()) };
    for x in fields(&mut f, 0, size)? {
        if x.n != 7 { copy(&mut f, &mut plan, x.start, x.at + x.len - x.start)?; continue; }
        for t in fields(&mut f, x.at, x.len)? {
            let of = if t.n == 5 { fields(&mut f, t.at, t.len)? } else { vec![] };
            let Some(raw) = of.iter().find(|o| o.n == 9 && o.kind == 2 && o.len >= 4096) else { copy(&mut f, &mut graph, t.start, t.at + t.len - t.start)?; continue };
            let mut kind = 0;
            if let Some(k) = of.iter().find(|o| o.n == 2) { f.seek(SeekFrom::Start(k.at)).map_err(words)?; kind = number(&mut f)?.0; }
            let mut b = Vec::with_capacity(raw.len as usize);
            copy(&mut f, &mut b, raw.at, raw.len)?;
            // Two bytes a number become four: nothing can count with two.
            if kind == 10 { kind = 1; b = b.chunks_exact(2).flat_map(|h| wide(u16::from_le_bytes([h[0], h[1]])).to_le_bytes()).collect(); }
            let mut tensor = vec![];
            for o in &of { if ![2, 9, 13, 14].contains(&o.n) { copy(&mut f, &mut tensor, o.start, o.at + o.len - o.start)?; } }
            put(&mut tensor, 2 << 3); put(&mut tensor, kind);
            put(&mut tensor, 14 << 3); put(&mut tensor, 1);
            for (k, v) in [("location", name.clone()), ("offset", put_at.to_string()), ("length", b.len().to_string())] {
                let mut e = vec![];
                field(&mut e, 1, k.as_bytes()); field(&mut e, 2, v.as_bytes());
                field(&mut tensor, 13, &e);
            }
            field(&mut graph, 5, &tensor);
            let fill = b.len().next_multiple_of(64) - b.len();
            nums.write_all(&b).and_then(|()| nums.write_all(&[0; 64][..fill])).map_err(words)?;
            put_at += (b.len() + fill) as u64;
        }
        field(&mut plan, 7, &graph);
        graph.clear();
    }
    nums.into_inner().map_err(|e| e.to_string())?.sync_all().map_err(words)?;
    std::fs::write(&new_plan, plan).map_err(words)?;
    std::fs::rename(&new_nums, to.with_file_name(name)).and_then(|()| std::fs::rename(&new_plan, to)).map_err(words)
}
/// What was half written goes, whatever happened.
struct Gone([std::path::PathBuf; 2]);
impl Drop for Gone { fn drop(&mut self) { for f in &self.0 { let _ = std::fs::remove_file(f); } } }

#[cfg(test)]
mod tests {
    use super::*;
    use rten_tensor::prelude::*;
    use rten_tensor::NdTensor;

    /// A model that adds its own 2,048 numbers to what it gets. They have two bytes each.
    fn adds(d: &Path) -> Vec<f32> {
        let half: Vec<u16> = (0..2048u16).map(|i| i.wrapping_mul(29) & 0xBBFF).collect(); // no infinite one
        let msg = |all: &[(u64, Vec<u8>)]| { let mut o = vec![]; for (n, b) in all { field(&mut o, *n, b); } o };
        let plain = |n: u64, v: u64| { let mut o = vec![]; put(&mut o, n << 3); put(&mut o, v); o };
        let raw: Vec<u8> = half.iter().flat_map(|h| h.to_le_bytes()).collect();
        let tensor = [plain(1, 2048), plain(2, 10), msg(&[(8, b"w".to_vec()), (9, raw)])].concat();
        let place = |name: &str, kind: u64| msg(&[(1, name.into()), (2, msg(&[(1, [plain(1, kind), msg(&[(2, msg(&[(1, plain(1, 2048))]))])].concat())]))]);
        let node = msg(&[(1, b"x".to_vec()), (1, b"w".to_vec()), (2, b"y".to_vec()), (4, b"Add".to_vec())]);
        let graph = msg(&[(1, node), (2, b"g".to_vec()), (5, tensor), (11, place("x", 1)), (12, place("y", 1))]);
        std::fs::write(d.join("m.onnx"), [plain(1, 8), msg(&[(7, graph), (8, plain(2, 17))])].concat()).unwrap();
        half.into_iter().map(wide).collect()
    }
    fn ask(m: &rten::Model) -> Vec<f32> {
        let x = NdTensor::from_data([2048], vec![1f32; 2048]);
        m.run(vec![(m.node_id("x").unwrap(), x.into())], &[m.node_id("y").unwrap()], None).unwrap().into_iter().next().unwrap().into_tensor::<f32>().unwrap().to_vec()
    }

    #[test]
    fn a_model_lies_in_two_files_and_answers_the_same() {
        let d = std::env::temp_dir().join(format!("life-os-thin-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let want: Vec<f32> = adds(&d).iter().map(|v| v + 1.0).collect();
        assert_eq!(ask(&rten::Model::load_file(d.join("m.onnx")).unwrap()), want, "as it was downloaded");
        assert_eq!(ask(&open(&d, "m.onnx").unwrap()), want, "laid out anew");
        let mut files: Vec<_> = std::fs::read_dir(d.join("thin")).unwrap().map(|f| f.unwrap().file_name().into_string().unwrap()).collect();
        files.sort();
        assert_eq!(files, ["m.onnx", "m.onnx.data"]);
        // Its numbers were cut off: it is laid out once more.
        std::fs::write(d.join("thin/m.onnx.data"), [0; 100]).unwrap();
        assert_eq!(ask(&open(&d, "m.onnx").unwrap()), want);
        assert_eq!(std::fs::metadata(d.join("thin/m.onnx.data")).unwrap().len(), 8192);
        std::fs::write(d.join("bad.onnx"), "no model").unwrap();
        assert!(open(&d, "bad.onnx").is_err() && !d.join("thin/bad.onnx").exists());
        std::fs::remove_dir_all(&d).unwrap();
    }

    /// The real ones: `LIFEOS_MODELS=<folder with see-2.onnx> cargo test thin_live -- --ignored --nocapture` says how much this program holds.
    #[test]
    #[ignore]
    fn thin_live() {
        use windows_sys::Win32::System::{ProcessStatus::*, Threading::GetCurrentProcess};
        let d = std::path::PathBuf::from(std::env::var_os("LIFEOS_MODELS").expect("LIFEOS_MODELS"));
        let held = || unsafe { let mut c: PROCESS_MEMORY_COUNTERS_EX = std::mem::zeroed(); GetProcessMemoryInfo(GetCurrentProcess(), (&raw mut c).cast(), size_of_val(&c) as u32); c.PrivateUsage >> 20 };
        let before = held();
        let m = open(&d, "see-2.onnx").unwrap();
        let x = NdTensor::from_data([1, 3, 256, 256], vec![0.1f32; 3 * 256 * 256]);
        m.run(vec![(m.node_id("pixel_values").unwrap(), x.into())], &[m.node_id("pooler_output").unwrap()], None).unwrap();
        println!("{} MB more than before", held() - before);
        assert!(held() - before < 200);
    }
}
