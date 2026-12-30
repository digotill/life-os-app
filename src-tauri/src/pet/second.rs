//! The second cat: it comes to the end of the pill when that has something for it. It pulls the string of the volume, it raises the sun with
//! the brightness, and it carries a message in and out again. A small window of its own, on the thread of the first one. Away it costs
//! nothing, not even memory.

use super::{body::{COATS, Coat, Looks}, draw::{Canvas, LEFT, UP}, picture::scene, life::{Act, Life, Likes}, perch::{self, Pill, Shows, Volume}, props::{Prop, Sun}, rope::PULLS, window::Pane};
use windows::Win32::Foundation::POINT;

/// Its size against the first one.
const SMALL: f32 = 0.74;
/// How far from the end of the pill it stands, in units, and from how far it comes with a message.
const AWAY: f32 = 40.0;
const FAR: f32 = 96.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Job { Pull, Sun, Post }
impl Job {
    /// What there is to do for it now, when he likes that.
    fn of(shows: Shows, likes: &Likes) -> Option<Job> {
        let (job, id) = match shows { Shows::Volume => (Job::Pull, "volume"), Shows::Light => (Job::Sun, "sun"), Shows::Note => (Job::Post, "letter"), _ => return None };
        likes.on(id).then_some(job)
    }
    /// The level it goes by.
    fn level(self) -> Volume { if self == Job::Sun { perch::brightness() } else { perch::volume() } }
    /// Seconds to come and to go.
    fn takes(self) -> (f32, f32) { if self == Job::Post { (0.62, 0.55) } else { (0.13, 0.20) } }
}

pub struct Second { pane: Pane, canvas: Canvas, life: Life, job: Job, /// The last step it saw, and how much of it is there: 0 is behind the pill.
    steps: u32, there: f32, last: Pill, scale: f32 }

impl Second {
    pub fn new() -> Option<Second> { Some(Second { pane: Pane::new(true)?, canvas: Canvas::new(), life: Life::new(), job: Job::Pull, steps: 0, there: 0.0, last: Pill::default(), scale: 1.0 }) }

    /// Another animal than the one he has.
    fn coat(looks: Looks) -> Coat { Looks { who: (looks.who + 1) % COATS.len(), ..Looks::default() }.coat() }

    /// It begins with this, in its pose before anyone sees it.
    fn begin(&mut self, job: Job) {
        let now = job.level();
        (self.job, self.there, self.steps, self.life) = (job, 0.0, now.steps, Life::new());
        self.life.heading = PULLS;
        match job {
            Job::Pull => { self.life.rope.free = now.muted; self.life.play(Act::Pull); }
            Job::Sun => { self.life.prop = Prop::Sun(Sun::new(now.percent as f32 / 100.0)); self.life.play(Act::Sun); }
            Job::Post => { self.life.prop = Prop::Letter; self.life.gait = 2.6; self.life.play(Act::Walk); }
        }
        for _ in 0..30 { self.life.step(1.0 / 60.0); }
        // And the step that called it.
        if now.steps > 0 { self.hears(now); }
    }

    fn hears(&mut self, now: Volume) {
        match &mut self.life.prop {
            Prop::Sun(sun) => sun.goes(now.percent as f32 / 100.0, now.up),
            _ if now.muted => self.life.rope.free = true,
            _ => self.life.rope.tug(now.up),
        }
    }

    /// True while it is there. `scale`: pixels in a unit of the first one at the pill.
    pub fn step(&mut self, dt: f32, pill: Pill, looks: Looks, likes: &Likes, scale: f32) -> bool {
        let job = Job::of(pill.shows, likes);
        if job.is_none() && self.there <= 0.0 { return false; }
        if let Some(job) = job {
            if self.there <= 0.0 || job != self.job { self.begin(job); }
            (self.last, self.scale) = (pill, scale);
            let now = job.level();
            if now.steps != self.steps { self.hears(now); }
            self.steps = now.steps;
        }
        let (come, go) = self.job.takes();
        self.there = (self.there + dt / if job.is_some() { come } else { -go }).min(1.0);
        if self.there <= 0.0 { self.hide(); return false; }
        if self.job == Job::Post {
            // It walks in, sits down beside the message, and walks off with it.
            let stands = job.is_some() && self.there >= 0.94;
            self.life.play(if stands { Act::Sit } else { Act::Walk });
            self.life.face(if stands { -2.3 } else if job.is_some() { -2.75 } else { -0.40 }, dt, 16.0);
        }
        let (x, y, scale) = self.place(self.scale * SMALL);
        self.life.step(dt);
        let coat = Second::coat(looks);
        self.life.kind = coat.kind;
        self.canvas.draw(&scene(&self.life, &coat), scale, &coat, &self.life.pose, self.life.look);
        let at = POINT { x: (x - LEFT * scale).round() as i32, y: (y - UP * scale).round() as i32 };
        self.pane.show(&self.canvas, at, (if self.job == Job::Post { self.there * 3.0 } else { self.there }.min(1.0) * 255.0) as u8);
        true
    }

    /// Where it stands. The string stays tied to the pill, wherever it steps.
    fn place(&mut self, scale: f32) -> (f32, f32, f32) {
        let (p, out) = (self.last, 1.0 - (1.0 - self.there).powi(3));
        let end = (p.mid + p.half) as f32;
        let far = if self.job == Job::Post { AWAY - 6.0 + (FAR - AWAY) * (1.0 - self.there).powi(2) } else { AWAY * (0.25 + 0.75 * out) + self.life.rope.haul * 4.0 };
        self.life.rope.end = (-far - 1.0, (p.bottom - p.top) as f32 / 2.0 / scale);
        (end + far * scale, p.bottom as f32, scale)
    }

    pub fn hide(&mut self) { self.there = 0.0; self.pane.hide(); self.canvas = Canvas::new(); }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_comes_with_the_volume_pulls_and_goes() {
        let mut s = Second::new().expect("a window");
        let pill = Pill { shows: Shows::Volume, voice: 0.0, mid: 600, top: 400, bottom: 436, half: 98 };
        let all = Likes::default();
        assert!(!s.step(0.016, Pill { shows: Shows::Talks, ..pill }, Looks::default(), &all, 1.0), "it has nothing to do with dictation");
        for i in 0..40 { if i % 6 == 0 { s.life.rope.tug(true); } assert!(s.step(0.016, pill, Looks::default(), &all, 1.0)); }
        assert!(s.there == 1.0 && s.life.rope.haul > 0.8 && s.life.rope.hands > 0.8);
        assert_eq!((s.last.mid + s.last.half) as f32, { let (x, _, k) = s.place(1.0); (x + (s.life.rope.end.0 + 1.0) * k).round() }, "the string is tied to the pill");
        let mut n = 0;
        while s.step(0.016, Pill::default(), Looks::default(), &all, 1.0) { n += 1; assert!(n < 20); }
        assert_eq!(s.canvas.px.len(), 0);
        // The brightness brings the sun, a message its post. What he switched off does not come.
        assert!(s.step(0.016, Pill { shows: Shows::Light, ..pill }, Looks::default(), &all, 1.0) && matches!(s.life.prop, Prop::Sun(_)) && s.life.act == Act::Sun);
        for _ in 0..60 { assert!(s.step(0.016, Pill { shows: Shows::Note, ..pill }, Looks::default(), &all, 1.0)); }
        assert!(s.life.prop == Prop::Letter && s.life.act == Act::Sit && s.there == 1.0);
        s.step(0.016, Pill::default(), Looks::default(), &all, 1.0);
        assert_eq!(s.life.act, Act::Walk);
        s.hide();
        assert!(!s.step(0.016, Pill { shows: Shows::Note, ..pill }, Looks::default(), &Likes { off: u32::MAX, ..all }, 1.0));
        assert!((0..COATS.len()).all(|w| Second::coat(Looks { who: w, ..Looks::default() }).id != COATS[w].id));
    }
}
