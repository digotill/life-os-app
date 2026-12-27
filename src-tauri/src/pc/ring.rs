//! The last seconds of the recorder's MPEG-TS stream, kept in memory so nothing is written to the disk until asked.
//! Positions are byte counts from the stream's start; the buffer holds whole 188-byte packets, so none wraps.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

const PACKET: u64 = 188;

pub struct Ring {
    data: Vec<u8>,
    total: u64,
    /// Where the stream stood, about once a second.
    marks: VecDeque<(Instant, u64)>,
}

impl Ring {
    /// None when Windows has not that much memory: `vec!` would end the whole app then.
    pub fn new(bytes: usize) -> Option<Self> {
        let bytes = bytes.max(1024 * 188) / 188 * 188;
        let layout = std::alloc::Layout::array::<u8>(bytes).ok()?;
        // Zeroed by Windows itself, so memory is taken only as the stream fills it.
        let p = unsafe { std::alloc::alloc_zeroed(layout) };
        if p.is_null() { return None; }
        Some(Ring { data: unsafe { Vec::from_raw_parts(p, bytes, bytes) }, total: 0, marks: VecDeque::new() })
    }

    /// Bytes of memory in use.
    pub fn held(&self) -> u64 { self.total.min(self.data.len() as u64) }

    pub fn push(&mut self, chunk: &[u8], now: Instant) {
        let len = self.data.len();
        // A chunk larger than the buffer keeps only its tail.
        let skip = chunk.len().saturating_sub(len);
        let at = ((self.total + skip as u64) % len as u64) as usize;
        let part = &chunk[skip..];
        let first = part.len().min(len - at);
        self.data[at..at + first].copy_from_slice(&part[..first]);
        self.data[..part.len() - first].copy_from_slice(&part[first..]);
        self.total += chunk.len() as u64;
        if self.marks.back().is_none_or(|(t, _)| now - *t >= Duration::from_secs(1)) {
            self.marks.push_back((now, self.total));
            let oldest = self.oldest();
            while self.marks.front().is_some_and(|(_, p)| *p < oldest) { self.marks.pop_front(); }
        }
    }

    fn oldest(&self) -> u64 {
        self.total.saturating_sub(self.data.len() as u64).div_ceil(PACKET) * PACKET
    }

    /// The start of a packet whose end has not come yet.
    pub fn half(&self) -> &[u8] {
        let part = (self.total % PACKET) as usize;
        let i = ((self.total - part as u64) % self.data.len() as u64) as usize;
        &self.data[i..i + part]
    }

    fn at(&self, pos: u64) -> &[u8] {
        let i = (pos % self.data.len() as u64) as usize;
        &self.data[i..i + PACKET as usize]
    }

    fn pid(&self, pos: u64) -> Option<u16> {
        let p = self.at(pos);
        (p[0] == 0x47).then(|| u16::from(p[1] & 0x1f) << 8 | u16::from(p[2]))
    }

    /// A packet that starts a video keyframe: PID 0x100 (ffmpeg's first stream, the video), payload start, random access.
    fn key(&self, pos: u64) -> bool {
        let p = self.at(pos);
        p[0] == 0x47 && p[1] & 0xdf == 0x41 && p[2] == 0 && p[3] & 0x20 != 0 && p[4] > 0 && p[5] & 0x40 != 0
    }

    /// The bytes of the last `seconds` (all of them when less is held), from the keyframe at or before that point,
    /// with the tables ffmpeg writes just before it. None while there is no keyframe, or no memory for a copy.
    pub fn last(&self, seconds: u32, now: Instant) -> Option<Vec<u8>> {
        let oldest = self.oldest();
        let end = self.total / PACKET * PACKET;
        if end <= oldest { return None; }
        let want = now.checked_sub(Duration::from_secs(seconds.into()));
        let back = want.and_then(|w| self.marks.iter().rev().find(|(t, _)| *t <= w)).map_or(oldest, |(_, p)| *p);
        let start = (back.div_ceil(PACKET) * PACKET).clamp(oldest, end - PACKET);
        let found = (oldest..=start).rev().step_by(PACKET as usize).find(|&p| self.key(p))
            .or_else(|| (start..end).step_by(PACKET as usize).find(|&p| self.key(p)));
        let mut at = found?;
        while at >= oldest + PACKET && matches!(self.pid(at - PACKET), Some(0 | 0x1000 | 0x11)) { at -= PACKET; }
        let mut out = vec![];
        out.try_reserve_exact((end - at) as usize).ok()?;
        let len = self.data.len() as u64;
        while at < end {
            let i = (at % len) as usize;
            let n = ((end - at) as usize).min(self.data.len() - i);
            out.extend_from_slice(&self.data[i..i + n]);
            at += n as u64;
        }
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One packet: `key` starts a video keyframe, `table` is the PAT, else a plain video packet. `n` names it.
    fn packet(kind: &str, n: u8) -> Vec<u8> {
        let mut p = vec![0xffu8; 188];
        p[0] = 0x47;
        match kind {
            "key" => p[1..6].copy_from_slice(&[0x41, 0x00, 0x30, 7, 0x40]),
            "table" => p[1..4].copy_from_slice(&[0x40, 0x00, 0x10]),
            _ => p[1..4].copy_from_slice(&[0x01, 0x00, 0x10]),
        }
        p[100] = n;
        p
    }

    fn names(v: &[u8]) -> Vec<u8> { v.chunks(188).map(|p| p[100]).collect() }

    #[test]
    fn a_clip_starts_at_the_keyframe_with_its_tables_and_survives_the_wrap() {
        let mut r = Ring::new(0).unwrap(); // the smallest: 1024 packets
        let t = Instant::now();
        assert_eq!(r.last(30, t), None);
        // One second per 100 packets: a table and a keyframe, then 98 plain ones.
        for sec in 0..30u8 {
            let mut chunk = packet("table", sec);
            chunk.extend(packet("key", sec));
            for _ in 0..98 { chunk.extend(packet("plain", sec)); }
            r.push(&chunk, t + Duration::from_secs(sec.into()));
        }
        let now = t + Duration::from_secs(30);
        let clip = r.last(3, now).unwrap();
        assert_eq!(&clip[..4], &[0x47, 0x40, 0x00, 0x10], "starts with the tables");
        assert_eq!(clip[188 + 5], 0x40, "then the keyframe");
        assert_eq!(names(&clip).first(), Some(&27), "the data after second 27, from the keyframe before it");
        assert_eq!(names(&clip).last(), Some(&29));
        // Half a packet at the end is not in the clip, and a recording gets it with the rest.
        assert!(r.half().is_empty());
        r.push(&packet("plain", 30)[..70], now);
        assert_eq!((r.last(3, now).unwrap().len() % 188, r.half()), (0, &packet("plain", 30)[..70]));
        r.push(&packet("plain", 30)[70..], now);
        // More than it holds: what is left, from its first keyframe, never older than the buffer.
        let all = r.last(120, now).unwrap();
        assert!(all.len() <= 1024 * 188 && names(&all).first() == Some(&20), "{:?}", names(&all).first());
    }
}
