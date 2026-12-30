//! `cat-films <folder> <side>`: every move, toy and hello as a moving PNG.
#![allow(dead_code)]
mod pet;
use pet::{body::COATS, film::film, life::MOVES, toys::NAMES};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let side = args[2].parse().expect("how wide");
    let all: Vec<(String, &str, usize)> = MOVES.iter().map(|m| m.0).chain(NAMES.iter().map(|n| n.0)).map(|of| (of.into(), of, 0))
        .chain(COATS.iter().enumerate().map(|(i, c)| (format!("hello-{}", c.id), "hello", i))).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| for _ in 0..std::thread::available_parallelism().map_or(2, |n| n.get()) {
        s.spawn(|| while let Some((name, of, who)) = all.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
            let wide = if *of == "hello" { side * 3 / 2 } else { side };
            std::fs::write(format!("{}/{name}.png", args[1]), film(of, &COATS[*who], wide).expect("a film")).expect("room on the disk");
        });
    });
}
