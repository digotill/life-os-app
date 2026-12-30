//! How the pet goes after the mouse: where it stands, when it walks, runs, sits, plays and sleeps, and what a click, a scroll or a shake does.
//! Only numbers go in and come out, so all of it can be tried without a window.

use super::body::view;
use super::draw::{mix, smooth, v};
use super::life::{Act, Life, PACES};
use super::props::TIMER;

/// What the mouse did since the last picture. Places in pixels.
#[derive(Clone, Copy, Default, Debug)]
pub struct Mouse {
    pub x: f32, pub y: f32,
    /// Buttons that are down now, and those pressed since the last picture.
    pub left: bool, pub right: bool, pub left_hit: bool, pub right_hit: bool,
    /// Notches of the wheel, up is more.
    pub wheel: f32,
    /// Windows shows that it is busy.
    pub busy: bool,
    /// A key went down. Which one, nobody here knows.
    pub key: bool,
    /// Music plays, and how loud it is now.
    pub music: Option<f32>,
}

/// Something it stands on in place of going after the mouse: the pill, while he talks to it. In pixels.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Perch { /// The middle, and how far to each side it may walk.
    pub mid: f32, pub half: f32, /// Where its feet stand.
    pub y: f32, /// How loud he is, 0 to 1.
    pub voice: f32, pub mood: Mood }
/// On the pill: he talks, the words are being made, or they are there. On the ground at the bottom of the screen: a focus session runs, with this
/// much of it left, or it has just ended.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mood { Talks, Waits, Done, Focus(f32), Ended }
impl Mood { fn below(self) -> bool { matches!(self, Mood::Focus(_) | Mood::Ended) } }
/// What it does up there, one after the other: where (-1 to 1 of the way), what, and for how long.
const TURNS: [(f32, Act, f32); 7] = [(0.75, Act::TapLeft, 1.9), (-0.7, Act::Sit, 2.4), (0.0, Act::Play, 6.0), (0.9, Act::Purr, 2.6), (-0.9, Act::TapRight, 1.9), (-0.2, Act::Stretch, 1.7), (0.5, Act::Play, 6.0)];
/// Which of TURNS it is at, and since when it stands there. `up`: it has arrived, and only walks from now on.
#[derive(Clone, Copy, Default)]
struct Stage { turn: usize, t: f32, up: bool, flip: bool, done: bool, act: Option<Act>, /// Claps since the session ended.
    claps: u32, /// It is at the bottom of the screen, not on the pill.
    below: bool, /// How high its hills are: they begin when it is down.
    climb: f32, /// What it does now in a focus session: where (-1 to 1 of the way), what, and for how long.
    now: Option<(f32, Act, f32)> }
/// The ground it strolls on, in units.
fn hill(x: f32) -> f32 { 11.0 * (1.0 - (x / 95.0).cos()) }

pub struct Follow {
    pub life: Life,
    /// Where it plays now, when that is not the mouse.
    pub perch: Option<Perch>, stage: Stage,
    /// The point between its feet, in pixels.
    pub x: f32, pub y: f32,
    speed: (f32, f32),
    last: (f32, f32),
    /// Seconds since the mouse did anything.
    pub still: f32,
    /// It rests with its head to the left.
    left: bool,
    /// Time since the wheel last moved, since the last tap, and how long the button is down.
    wheel: f32, tapped: f32, held: f32, /// How far the mouse went while the button is down.
    pulled: f32,
    /// It went a few steps back to play, so that the pointer lies beside the toy and not on it.
    pub aside: bool,
    /// From where to where its screen goes, in pixels.
    pub screen: (f32, f32),
    /// Seconds since he typed. Until the mouse moves again it goes by the keys.
    typed: f32, keys: bool,
    /// Seconds that music plays.
    music: f32,
    way: f32, swing: f32, wiggles: Vec<(f32, f32)>, clock: f32, calm: f32,
}

/// Its front paws, before the point between its feet.
const PAW: f32 = 21.0;
/// How far it steps back from the pointer to play.
const ASIDE: f32 = 38.0;
const LEFT: f32 = -2.3;
const RIGHT: f32 = -0.84;

/// What comes next in a focus session, never the same round twice: it naps for minutes, stretches, strolls a little and looks around. Now and then it plays.
fn calmly(life: &mut Life, at: f32, was: Act) -> (f32, Act, f32) {
    match was {
        Act::Sleep => (at, Act::Yawn, 3.4),
        Act::Yawn | Act::Play => (life.chance(0.15, 0.85), Act::Sit, life.chance(9.0, 22.0)),
        _ if life.chance(0.0, 1.0) < 0.3 => (at.max(0.15), Act::Play, life.chance(9.0, 14.0)),
        _ => (life.chance(0.55, 0.85), Act::Sleep, life.chance(140.0, 280.0)),
    }
}

impl Follow {
    pub fn new(x: f32, y: f32) -> Follow {
        Follow { life: Life::new(), perch: None, stage: Stage::default(), x, y, speed: (0.0, 0.0), last: (x, y), still: 0.0, left: true, wheel: 9.0, tapped: 9.0, held: 0.0, pulled: 0.0, aside: false, screen: (f32::MIN, f32::MAX), typed: 99.0, keys: false, music: 0.0, way: 0.0, swing: 0.0, wiggles: vec![], clock: 0.0, calm: 0.0 }
    }

    /// Straight to the mouse, for the moment that it comes.
    pub fn come(&mut self, x: f32, y: f32, scale: f32) {
        (self.last, self.speed, self.still) = ((x, y), (0.0, 0.0), 0.0);
        self.life.heading = if self.left { LEFT } else { RIGHT };
        (self.x, self.y) = self.goal(x, y, scale);
        self.life.play(Act::Idle);
    }

    /// Where it stands so that the pointer lies before its paws.
    fn goal(&self, x: f32, y: f32, scale: f32) -> (f32, f32) {
        let paw = view(if self.left { LEFT } else { RIGHT }).out(v(PAW, 0.0, 0.0));
        (x - paw.x * scale, y + paw.y * scale)
    }

    /// At the edge of the screen it goes to the other side of the pointer, where there is room to play.
    fn inside(&mut self, mouse: f32, scale: f32) {
        let far = (PAW + ASIDE + 24.0) * scale;
        let fits = |left: bool| if left { mouse + far < self.screen.1 } else { mouse - far > self.screen.0 };
        if !fits(self.left) && fits(!self.left) { self.left = !self.left; }
    }

    /// How many pictures in a second this moment needs. None: nothing moves until the mouse does.
    pub fn pictures(&self) -> Option<f32> {
        match self.life.act {
            Act::Sleep if self.still > 300.0 => None,
            Act::Sit | Act::Idle if self.still > 302.0 && !self.life.likes.does(Act::Sleep) && self.life.pose.eyes > 0.9 => None,
            Act::Sleep if self.life.t > 2.0 => Some(12.0),
            Act::Sit | Act::Think if self.life.t > 1.5 => Some(30.0),
            Act::Knead if self.typed > 0.4 => Some(30.0),
            Act::Idle if self.still > 1.5 => Some(30.0),
            Act::Play => Some(40.0), // a third of 120, so each picture stands equally long
            Act::Knead | Act::Dance => Some(40.0),
            _ => Some(60.0),
        }
    }

    pub fn step(&mut self, dt: f32, m: &Mouse, scale: f32) {
        let dt = dt.clamp(0.001, 0.05);
        // On the pill it hears no click and no wheel: the mouse is his then.
        let m = &if self.perch.is_some() { Mouse { x: m.x, y: m.y, busy: false, ..Mouse::default() } } else { *m };
        if self.perch.is_some_and(|p| p.mood.below() != self.stage.below) { self.stage = Stage { below: !self.stage.below, ..Stage::default() }; }
        let spot = self.perch.map(|p| self.stage(p, dt, scale));
        if spot.is_none() { (self.stage, self.life.voice, self.life.gaze) = (Stage::default(), 0.0, 0.0); self.life.timer.show = 0.0; }
        self.clock += dt;
        self.calm = (self.calm - dt).max(0.0);
        let (mx, my) = ((m.x - self.last.0) / scale, (m.y - self.last.1) / scale);
        self.last = (m.x, m.y);
        let moved = mx.hypot(my) > 0.2 || spot.is_some();
        let asleep = self.life.act == Act::Sleep && self.life.t > 0.8;
        if moved || m.left_hit || m.right_hit || m.wheel != 0.0 || m.left || m.right { self.still = 0.0; } else { self.still += dt; }
        self.typed += dt;
        if m.key && self.life.likes.does(Act::Knead) && spot.is_none() { (self.typed, self.keys) = (0.0, true); self.life.key(); }
        if moved || m.left_hit || m.right_hit || m.wheel != 0.0 { self.keys = false; }
        if self.keys && self.typed < 30.0 { self.still = self.still.min(3.0); }
        self.music = if m.music.is_some() && self.life.likes.does(Act::Dance) { self.music + dt } else { 0.0 };
        if self.life.act == Act::Dance { self.life.beat.step(dt, m.music.unwrap_or(0.0)); }
        self.wheel = if m.wheel != 0.0 { 0.0 } else { self.wheel + dt };
        self.tapped += dt;
        let likes = self.life.likes;
        self.held = if m.left || m.right { self.held + dt } else { 0.0 };
        self.pulled = if m.left || m.right { self.pulled + mx.hypot(my) } else { 0.0 };

        // The pointer is always the topmost thing on a screen, so the toy goes where the pointer is not. Back with the first move of the mouse.
        if self.still == 0.0 || spot.is_some() { self.aside = false; } else if !self.aside && self.life.act != Act::Sleep && self.rest() == Act::Play { self.aside = true; self.inside(m.x, scale); }

        // After the mouse, softly: quick when it is far, and never past it.
        let from = if let Some(p) = self.perch { if self.stage.up { self.x - p.mid } else { 0.0 } } else { self.x - m.x };
        if self.aside {} else if from > 8.0 * scale { self.left = true; } else if from < -8.0 * scale { self.left = false; }
        let to = spot.unwrap_or_else(|| { let (x, y) = self.goal(m.x, m.y, scale); (if self.aside { x + if self.left { ASIDE } else { -ASIDE } * scale } else { x }, y) });
        let (dx, dy) = ((to.0 - self.x) / scale, (to.1 - self.y) / scale);
        let far = dx.hypot(dy);
        // Down to the ground of a focus session it strolls: he has just begun to work.
        let most = if self.stage.up { 46.0 } else if self.stage.below { 105.0 } else if self.life.tired && spot.is_none() { 90.0 + far * 1.4 } else { 800.0 + far * 8.0 };
        let want = (far * 11.0).min(most) / far.max(1e-3);
        let k = 1.0 - (-40.0 * dt).exp();
        self.speed.0 += (dx * want - self.speed.0) * k;
        self.speed.1 += (dy * want - self.speed.1) * k;
        let waits = self.life.act == Act::Wake && self.life.t < 0.6;
        if waits { self.speed = (0.0, 0.0); }
        if far < 0.4 && self.still > 0.2 { (self.speed, self.x, self.y) = ((0.0, 0.0), to.0, to.1); }
        self.x += self.speed.0 * dt * scale;
        self.y += self.speed.1 * dt * scale;
        let pace = self.speed.0.hypot(self.speed.1);

        // A shake: the mouse goes to and fro, again and again.
        if spot.is_none() { self.shake(mx, dt); } else { self.wiggles.clear(); }
        let done = self.life.done();
        let busy = matches!(self.life.act, Act::Purr | Act::Dizzy | Act::Wake | Act::Stretch | Act::Yawn | Act::Joy | Act::Post) && !done;
        // Two quick clicks, or both buttons: both paws.
        // One press can be told twice, by the mouse and by the state of its button. Nobody clicks twice in 60 ms.
        let tap = ((m.left_hit || m.right_hit) && (self.tapped > 0.06 || m.left_hit && m.right_hit)).then(|| {
            let both = self.tapped < 0.32 || m.left_hit && m.right_hit;
            self.tapped = 0.0;
            if both && likes.does(Act::TapBoth) { Act::TapBoth } else if m.left_hit { Act::TapLeft } else { Act::TapRight }
        }).filter(|a| likes.does(*a));
        // A toy that was just taken away: it looks for another one.
        if self.life.act == Act::Play && self.life.toy.is_some_and(|t| !likes.has(t.kind)) { self.life.play(Act::Idle); }
        if self.wiggles.len() >= 6 && self.calm == 0.0 && !m.left && !m.right {
            let mean = self.wiggles.iter().map(|w| w.1).sum::<f32>() / self.wiggles.len() as f32;
            self.wiggles.clear();
            self.calm = 5.0;
            let act = if mean > 2600.0 { Act::Dizzy } else { Act::Purr };
            if likes.does(act) { self.life.play(act); }
        } else if matches!(self.life.act, Act::Purr | Act::Dizzy | Act::Joy) && !done {
        } else if let Some(act) = tap {
            if self.life.act == act { self.life.t = 0.0; } else { self.life.play(act); }
        } else if self.wheel < 0.35 && likes.does(Act::Roll) {
            if self.life.act != Act::Roll { self.life.play(Act::Roll); }
            let push = if m.wheel != 0.0 { -m.wheel.signum() * 11.0 } else { self.life.spin * (1.0 - 1.5 * dt) };
            self.life.spin = push;
        } else if self.held > 0.22 && likes.does(Act::Drag) && (self.life.act == Act::Drag || self.pulled > 14.0 && pace > 24.0) {
            // It pulls until he lets go. A finger that rests on the touchpad is never quite still: then it only holds on, and never
            // goes to and fro between two moves.
            let gait = if pace < 14.0 { 0.0 } else { (pace / 24.0).clamp(0.8, 3.4) };
            self.life.gait += (gait - self.life.gait) * (1.0 - (-14.0 * dt).exp());
            self.life.play(Act::Drag);
        } else if self.held > 0.0 && matches!(self.life.act, Act::TapLeft | Act::TapRight | Act::TapBoth) && self.pulled < 14.0 {
            // One paw down as long as he holds.
        } else if matches!(self.life.act, Act::TapLeft | Act::TapRight | Act::TapBoth) && !done && pace < 260.0 {
            // The tap is seen to its end.
        } else if asleep && spot.is_none() && (moved || self.still == 0.0 || self.keys && self.typed < 0.1) {
            self.life.play(Act::Wake);
        } else if busy && self.life.act == Act::Wake {
        } else {
            let runs = pace > if self.life.act == Act::Run { 150.0 } else { 200.0 } && !self.life.tired;
            let walks = pace > if matches!(self.life.act, Act::Walk | Act::Run) { 9.0 } else { 16.0 };
            if runs { self.life.gait = (pace / 95.0).clamp(1.9, 4.2); self.life.play(Act::Run); }
            else if walks { self.life.gait = (pace / 24.0).clamp(0.7, 4.0); self.life.play(Act::Walk); }
            else if m.busy && likes.does(Act::Think) { self.life.play(Act::Think); }
            else { let act = if spot.is_some() { self.stage.act.unwrap_or(Act::Idle) } else { self.rest() }; if !busy && act != self.life.act { self.life.play(act); } } // a stretch is seen to its end
        }
        self.life.held = m.left || m.right;

        // It looks where it goes. At rest it turns to whoever sits there.
        let heading = if pace > 26.0 { (-self.speed.1 / 0.62).atan2(self.speed.0) } else if self.left { LEFT } else { RIGHT };
        if !matches!(self.life.act, Act::Purr | Act::Dizzy | Act::Roll | Act::Joy) || pace > 26.0 { self.life.face(heading, dt, mix(9.0, 20.0, smooth(200.0, 900.0, pace))); }
        self.life.step(dt);
    }

    /// Its play on the pill: it walks to a place, does something there, and walks on. Returns where it should stand now.
    fn stage(&mut self, p: Perch, dt: f32, scale: f32) -> (f32, f32) {
        let s = &mut self.stage;
        let likes = self.life.likes;
        self.life.voice += (p.voice - self.life.voice) * (1.0 - (-12.0 * dt).exp());
        // It comes up on the side where it was.
        if !s.up && s.t == 0.0 { s.flip = self.x < p.mid; s.t = 1e-3; }
        let side = if s.flip { -1.0 } else { 1.0 };
        if let Mood::Focus(left) = p.mood { return self.below(p, left, dt, scale); }
        if p.mood == Mood::Ended {
            // The time is up: awake, and three claps.
            self.life.timer.show = (self.life.timer.show - dt * 2.0).max(0.0);
            s.t += dt;
            if s.t > 0.95 && s.claps < 3 { (s.t, s.claps) = (0.0, s.claps + 1); self.life.play(if likes.does(Act::TapBoth) { Act::TapBoth } else { Act::Idle }); }
            s.act = Some(Act::Idle);
            return (self.x, p.y - TIMER * self.life.timer.show * scale);
        }
        let (at, act, long) = TURNS[s.turn];
        let mut to = (p.mid + at * side * p.half, p.y);
        if (self.x - to.0).hypot(self.y - to.1) > 3.0 * scale && p.mood == Mood::Talks { s.act = None; return to; }
        if p.mood != Mood::Talks { to.0 = self.x.clamp(p.mid - p.half, p.mid + p.half); if (self.y - to.1).abs() > 3.0 * scale { return to; } }
        s.up = true;
        let ok = |a: Act| if likes.does(a) { a } else if likes.does(Act::Sit) { Act::Sit } else { Act::Idle };
        match p.mood {
            Mood::Focus(_) | Mood::Ended => {}
            Mood::Waits => s.act = Some(ok(Act::Think)),
            // The words are there: both paws up, once.
            Mood::Done => { if !s.done { s.done = true; self.life.play(ok(Act::TapBoth)); } s.act = Some(Act::Idle); }
            Mood::Talks => {
                s.t += dt;
                s.act = Some(match act {
                    // It kneads: one paw and then the other.
                    Act::TapLeft | Act::TapRight => ok(if ((s.t / 0.42) as u32).is_multiple_of(2) { Act::TapLeft } else { Act::TapRight }),
                    a => ok(a),
                });
                if s.t > long { (s.t, s.turn, s.act) = (1e-3, (s.turn + 1) % TURNS.len(), None); }
            }
        }
        to
    }

    /// Its time along the bottom of the screen. It begins where it is, so it never crosses his work, and then it stays in the right half:
    /// the menu is on the left, and the pill in the middle.
    fn below(&mut self, p: Perch, left: f32, dt: f32, scale: f32) -> (f32, f32) {
        let s = &mut self.stage;
        if s.up { s.climb = (s.climb + dt * 0.4).min(1.0); }
        let likes = self.life.likes;
        let (walks, naps) = (likes.on("study"), likes.on("timer"));
        let (at, act, long) = if !walks { (0.8, Act::Sleep, f32::MAX) } else { *s.now.get_or_insert_with(|| ((self.x - p.mid) / p.half, Act::Sit, self.life.chance(7.0, 11.0))) };
        let act = if act == Act::Sleep { if naps { Act::Sleep } else { Act::Sit } } else if likes.does(act) || act == Act::Yawn { act } else { Act::Sit };
        let there = if s.up || !walks { p.mid + at * p.half } else { self.x.clamp(p.mid - p.half, p.mid + p.half) };
        // The timer grows out of the ground under it, and it is lifted with it.
        let lies = act == Act::Sleep && naps && s.up && s.act.is_some();
        let t = &mut self.life.timer;
        t.left = left;
        t.show = (t.show + dt * if lies { 1.2 } else { -1.6 }).clamp(0.0, 1.0);
        // The ground has small hills, so its way goes up and down. Where it sits it looks up to him, and down again.
        self.life.gaze = if s.act == Some(Act::Sit) { let q = s.t * 1.1; if q.sin() > 0.5 { -0.34 } else if q.sin() < -0.3 { 0.26 } else { 0.0 } } else if s.act.is_none() { (self.x / scale / 61.0).sin() * 0.16 } else { 0.0 };
        let to = (there, p.y - (hill(self.x / scale) * s.climb + TIMER * smooth(0.0, 1.0, t.show)) * scale);
        if (self.x - to.0).abs() > 3.0 * scale || !s.up && (self.y - to.1).abs() > 3.0 * scale { s.act = None; return to; }
        if !s.up { s.up = true; return to; }
        s.t += dt;
        // Off the timer before it walks on.
        s.act = Some(if s.t > long - 0.6 && act == Act::Sleep { Act::Wake } else { act });
        if s.t > long { (s.t, s.now, s.act) = (1e-3, Some(calmly(&mut self.life, at, act)), None); }
        to
    }

    /// What it does while nothing happens: it stands, sits, plays with a toy, sits, stretches, and falls asleep.
    /// How soon is his to say, and what he switched off it leaves out.
    fn rest(&self) -> Act {
        let likes = self.life.likes;
        let mut t = self.still / PACES[likes.pace].2;
        let awake = if likes.does(Act::Sit) { Act::Sit } else { Act::Idle };
        // While he types it pads along, sits when he thinks, and curls up when he stops.
        if self.keys { match self.typed { t if t < 1.3 => return Act::Knead, t if t < 14.0 => return awake, _ => if likes.does(Act::Sleep) { return Act::Sleep; } } }
        // Nearly out of power it only wants to lie down.
        if self.life.tired && likes.does(Act::Sleep) { return if self.still < 1.5 { Act::Idle } else if self.still < 5.0 { awake } else { Act::Sleep }; }
        // A song: it dances, and sits a little between two dances. After some minutes alone it sleeps like always.
        if self.music > 0.8 && self.still > 1.2 && self.still < 240.0 { return if (self.still % 34.0) < 26.0 { Act::Dance } else { awake }; }
        // One that never sleeps begins again, until it has nobody to do it for.
        if !likes.does(Act::Sleep) && t >= 47.0 { if self.still > 300.0 { return awake; } t = 3.5 + (t - 3.5) % 43.5; }
        let act = match t {
            t if t < 3.5 => Act::Idle,
            t if t < 7.0 => Act::Sit,
            t if t < 20.0 => Act::Play,
            t if t < 27.0 => Act::Sit,
            t if t < 28.7 => Act::Stretch,
            t if t < 40.0 => Act::Play,
            t if t < 47.0 => Act::Sit,
            _ => Act::Sleep,
        };
        if likes.does(act) { act } else { awake }
    }

    fn shake(&mut self, mx: f32, dt: f32) {
        let now = self.clock;
        self.wiggles.retain(|w| now - w.0 < 1.1);
        if mx.abs() < 0.3 { return; }
        let way = mx.signum();
        if way != self.way {
            if self.swing > 22.0 { self.wiggles.push((now, 0.0)); }
            (self.way, self.swing) = (way, 0.0);
        }
        self.swing += mx.abs();
        if let Some(w) = self.wiggles.last_mut() { w.1 = w.1.max(mx.abs() / dt); }
    }

    /// Another part of Life OS wants it to do something. Not while he uses it, and not what he switched off.
    pub fn ask(&mut self, act: Act) { if self.life.likes.does(act) && self.life.act.lasts().is_none() && self.life.act != Act::Roll && self.life.act != Act::Drag { self.still = self.still.min(3.0); self.life.play(act); } }

}

#[cfg(test)]
mod tests {
    use super::*;
    const DT: f32 = 1.0 / 60.0;

    fn go(f: &mut Follow, secs: f32, mut m: impl FnMut(f32) -> Mouse) -> Vec<Act> {
        let mut seen = vec![];
        for i in 0..(secs / DT) as usize { f.step(DT, &m(i as f32 * DT), 1.5); if seen.last() != Some(&f.life.act) { seen.push(f.life.act); } }
        seen
    }
    fn at(x: f32, y: f32) -> Mouse { Mouse { x, y, ..Mouse::default() } }

    #[test]
    fn it_runs_to_the_mouse_and_stops_beside_it() {
        let mut f = Follow::new(100.0, 500.0);
        f.come(100.0, 500.0, 1.5);
        let seen = go(&mut f, 3.0, |_| at(900.0, 400.0));
        assert!(seen.contains(&Act::Run) && seen.contains(&Act::Walk) && seen.last() == Some(&Act::Idle), "{seen:?}");
        let goal = f.goal(900.0, 400.0, 1.5);
        assert!((f.x - goal.0).abs() < 2.0 && (f.y - goal.1).abs() < 2.0);
        assert!((f.life.heading - RIGHT).sin().abs() < 0.05 && (f.life.heading - RIGHT).cos() > 0.0); // it came from the left, so it stays there
    }

    /// Thrown about, dragged and clicked, far and near, to all sides: the tail stays as long as it is.
    #[test]
    fn however_far_it_is_pulled_the_tail_keeps_its_length() {
        use super::super::{body::{build, coat}, draw::Is};
        let cat = coat("coal");
        let tail = |f: &Follow| {
            let parts = build(&f.life.pose, cat, f.life.seen(), None).parts;
            let t: Vec<_> = parts.iter().filter(|p| p.is == Is::Tail).collect();
            (t.iter().map(|p| (p.b - p.a).len()).sum::<f32>(), (t[t.len() - 1].b - t[0].a).len())
        };
        let mut most = (0.0f32, 0.0f32);
        for held in [false, true] { for far in [150.0, 700.0, 2500.0] { for every in [0.25, 0.6, 1.4] { for steep in [0.0, 0.5, 2.0] {
            let mut f = Follow::new(0.0, 0.0);
            f.come(1500.0, 900.0, 1.5);
            for i in 0..360 {
                let t = i as f32 * DT;
                let there = (t / every * std::f32::consts::PI).sin();
                f.step(DT, &Mouse { x: 1500.0 + there * far, y: 900.0 + there * far * steep, left: held, ..Mouse::default() }, 1.5);
                let now = tail(&f);
                most = (most.0.max(now.0), most.1.max(now.1));
            }
        } } } }
        assert!(most.0 < 55.0 && most.1 < 53.0, "{most:?}");
    }

    /// The pointer lies on top of all windows, so whatever it plays with must be where the pointer is not.
    #[test]
    fn the_pointer_never_lies_on_the_toy() {
        for (mouse, screen) in [(960.0, (0.0, 1920.0)), (1900.0, (0.0, 1920.0)), (15.0, (0.0, 1920.0))] {
            let mut f = Follow::new(0.0, 0.0);
            f.screen = screen;
            f.come(mouse, 600.0, 1.5);
            let (mut played, mut near) = (0, f32::MAX);
            for _ in 0..(45.0 / DT) as usize {
                f.step(DT, &at(mouse, 600.0), 1.5);
                let Some(toy) = f.life.toy.filter(|t| f.life.act == Act::Play && t.show > 0.5) else { continue };
                played += 1;
                let mut parts = vec![];
                toy.parts(&view(f.life.seen()), &mut parts);
                for p in parts { for q in [p.a, p.b] { near = near.min((f.x / 1.5 + q.x - mouse / 1.5).hypot(f.y / 1.5 - q.y - 400.0) - p.ra.max(p.rb)); } }
                assert!(f.x > screen.0 && f.x < screen.1, "off the screen at {}", f.x);
            }
            assert!(played > 600 && near > 11.0, "{played} pictures, {near} units at {mouse}");
            f.step(DT, &at(mouse - 30.0, 600.0), 1.5);
            assert!(!f.aside, "it comes back with the mouse");
        }
    }

    #[test]
    fn while_he_works_it_kneads_dances_and_tires() {
        let mut f = Follow::new(0.0, 0.0);
        f.come(300.0, 300.0, 1.5);
        let keys = go(&mut f, 6.0, |t| Mouse { key: (t * 8.0).fract() < DT * 8.0, ..at(300.0, 300.0) });
        assert_eq!(keys.last(), Some(&Act::Knead));
        assert_eq!(go(&mut f, 26.0, |_| at(300.0, 300.0)), [Act::Knead, Act::Sit, Act::Sleep]);
        assert_eq!(go(&mut f, 1.6, |_| Mouse { key: true, ..at(300.0, 300.0) }), [Act::Wake, Act::Knead]);
        // The beat of a song, 120 in a minute.
        go(&mut f, 0.3, |t| at(300.0 + t * 100.0, 300.0));
        let song = |t: f32| Mouse { music: Some(if (t * 2.0).fract() < 0.12 { 0.5 } else { 0.1 }), ..at(300.0, 300.0) };
        assert_eq!(go(&mut f, 12.0, song).last(), Some(&Act::Dance));
        assert!((f.life.beat.long() - 0.5).abs() < 0.03, "{}", f.life.beat.long());
        // Under 20%: slow, never at a run, and soon it lies.
        f.life.tired = true;
        let seen = go(&mut f, 12.0, |_| at(900.0, 300.0));
        assert!(!seen.contains(&Act::Run) && seen.last() == Some(&Act::Sleep), "{seen:?}");
        f.life.tired = false;
        f.ask(Act::Joy);
        assert_eq!(f.life.act, Act::Joy);
    }

    #[test]
    fn during_a_focus_session_it_stays_at_the_bottom_and_claps_at_the_end() {
        use super::super::life::{Likes, MOVES};
        let mut f = Follow::new(0.0, 0.0);
        f.come(900.0, 300.0, 1.5);
        let ground = |left: f32| Perch { mid: 960.0, half: 800.0, y: 1040.0, voice: 0.0, mood: Mood::Focus(left) };
        let (mut seen, mut most, mut hills) = (vec![], 0.0f32, (f32::MAX, 0.0f32));
        let mut naps = (0.0f32, 0.0f32);
        for i in 0..(1500.0 / DT) as usize {
            f.perch = Some(ground(1.0 - i as f32 / 400_000.0));
            f.step(DT, &Mouse { left_hit: i % 50 == 0, key: true, ..at(900.0, 300.0) }, 1.5);
            // It strolls down, never runs, and then its way has small hills.
            if i == (2.0 / DT) as usize { assert!(f.y > 400.0 && f.y < 760.0, "after two seconds it is at {}", f.y); }
            if i > (10.0 / DT) as usize {
                assert!(f.y > 1040.0 - 60.0 && f.y < 1042.0, "it is up at {}", f.y);
                most = most.max((f.x - 960.0).abs());
                if f.life.act == Act::Walk { hills = (hills.0.min(f.y), hills.1.max(f.y)); }
            }
            naps = if f.life.act == Act::Sleep { (naps.0 + DT, naps.1.max(naps.0)) } else { (0.0, naps.1) };
            if i > (60.0 / DT) as usize { assert!(f.x > 960.0, "in the way at {}", f.x); }
            if seen.last() != Some(&f.life.act) { seen.push(f.life.act); }
        }
        // It does not wake up and fall asleep again every two seconds.
        assert!(naps.1 > 100.0 && seen.iter().filter(|a| **a == Act::Sleep).count() < 14, "{naps:?} {seen:?}");
        assert!(hills.1 - hills.0 > 15.0, "a straight line: {hills:?}");
        for a in [Act::Walk, Act::Sit, Act::Play, Act::Sleep, Act::Yawn] { assert!(seen.contains(&a), "{a:?} in {seen:?}"); }
        assert!(!seen.contains(&Act::Knead) && !seen.contains(&Act::TapLeft) && most > 400.0 && most < 800.0, "{most} {seen:?}");
        f.perch = Some(Perch { mood: Mood::Ended, ..ground(0.0) });
        assert_eq!(go(&mut f, 3.6, |_| at(900.0, 300.0)).iter().filter(|a| **a == Act::TapBoth).count(), 3);
        // No walk: it lies on its timer in the corner, all the time.
        let off = 1 << MOVES.iter().position(|m| m.0 == "study").unwrap();
        let mut f = Follow::new(0.0, 0.0);
        f.life.likes = Likes { off, ..Likes::default() };
        f.come(900.0, 300.0, 1.5);
        f.perch = Some(ground(0.5));
        go(&mut f, 20.0, |_| at(900.0, 300.0));
        assert!(f.life.act == Act::Sleep && f.life.timer.show == 1.0 && f.x > 1500.0);
        assert!(go(&mut f, 60.0, |_| at(900.0, 300.0)).iter().all(|a| *a == Act::Sleep), "it lies still");
    }

    /// A finger that rests on the touchpad with the button down trembles. One paw stays down, or it pulls: never to and fro between the two.
    #[test]
    fn a_held_press_is_calm() {
        let tells = |f: &mut Follow, secs: f32, mouse: &dyn Fn(usize) -> Mouse| { let mut all = vec![]; for i in 0..(secs / DT) as usize { f.step(DT, &mouse(i), 1.5); if all.last() != Some(&f.life.act) { all.push(f.life.act); } } all };
        for (left, right, paw) in [(true, false, Act::TapLeft), (false, true, Act::TapRight)] {
            for wide in [0.0, 1.0, 3.0] {
                let shake = |i: usize| (i as f32 * 1.9).sin() * wide + if i % 7 < 2 { wide } else { 0.0 };
                let mut f = Follow::new(0.0, 0.0);
                f.come(900.0, 500.0, 1.5);
                go(&mut f, 1.0, |_| at(900.0, 500.0));
                // The press is told twice: by the mouse, and a picture later by the state of its button.
                let held = tells(&mut f, 6.0, &|i| Mouse { left, right, left_hit: left && i < 2, right_hit: right && i < 2, ..at(900.0 + shake(i), 500.0) });
                assert!(held[0] == paw && held.len() <= 2 && held[1..].iter().all(|a| *a == Act::Drag), "{wide}: {held:?}");
                // Pulled away and held still again, then let go.
                let pulled = tells(&mut f, 1.0, &|i| Mouse { left, right, ..at(900.0 + i as f32 * 6.0, 500.0) });
                assert!(pulled.last() == Some(&Act::Drag) && pulled.len() <= 2, "{pulled:?}");
                let x = 900.0 + (1.0 / DT) * 6.0;
                assert_eq!(tells(&mut f, 3.0, &|i| Mouse { left, right, ..at(x + shake(i), 500.0) }), [Act::Drag]);
                assert!(f.life.gait < 0.4, "it paddles on the spot: {}", f.life.gait);
                go(&mut f, 1.5, |_| at(x, 500.0));
                assert_eq!(f.life.act, Act::Idle);
            }
        }
    }

    #[test]
    fn left_alone_it_sits_plays_and_sleeps_and_then_costs_nothing() {
        let mut f = Follow::new(0.0, 0.0);
        f.come(300.0, 300.0, 1.5);
        let seen = go(&mut f, 60.0, |_| at(300.0, 300.0));
        for a in [Act::Sit, Act::Play, Act::Stretch, Act::Sleep] { assert!(seen.contains(&a), "{a:?} in {seen:?}"); }
        assert_eq!(f.pictures(), Some(12.0));
        go(&mut f, 260.0, |_| at(300.0, 300.0));
        assert_eq!(f.pictures(), None);
        assert_eq!(go(&mut f, 0.1, |_| at(330.0, 300.0)).last(), Some(&Act::Wake));
    }

    #[test]
    fn clicks_tap_the_wheel_rolls_and_a_shake_makes_it_dizzy() {
        let mut f = Follow::new(0.0, 0.0);
        f.come(300.0, 300.0, 1.5);
        let hit = |t: f32, when: f32| (t - when).abs() < DT / 2.0;
        assert!(go(&mut f, 0.6, |t| Mouse { left_hit: hit(t, 0.1 - 0.1 % DT), ..at(300.0, 300.0) }).contains(&Act::TapLeft));
        assert!(go(&mut f, 0.6, |t| Mouse { right_hit: hit(t, 0.1 - 0.1 % DT), ..at(300.0, 300.0) }).contains(&Act::TapRight));
        assert!(go(&mut f, 0.6, |t| Mouse { wheel: if t < 0.1 { -1.0 } else { 0.0 }, ..at(300.0, 300.0) }).contains(&Act::Roll));
        let shake = |hz: f32| move |t: f32| at(300.0 + 160.0 * (t * hz * 6.283).sin(), 300.0);
        assert!(go(&mut f, 2.5, shake(3.4)).contains(&Act::Purr));
        go(&mut f, 8.0, |_| at(300.0, 300.0));
        assert!(go(&mut f, 2.0, shake(7.0)).contains(&Act::Dizzy));
    }

    /// Thrown from side to side as fast as a hand can, it is there soon.
    #[test]
    fn it_keeps_up_with_a_fast_hand() {
        let mut f = Follow::new(0.0, 0.0);
        f.come(300.0, 500.0, 1.5);
        let mut long = 0.0;
        for i in 0..120 { f.step(DT, &at(1700.0, 500.0), 1.5); let g = f.goal(1700.0, 500.0, 1.5); if long == 0.0 && (f.x - g.0).abs() < 40.0 { long = i as f32 * DT; } assert!(f.x < g.0 + 3.0, "past it"); }
        assert!((0.1..0.45).contains(&long), "{long}");
    }

    #[test]
    fn while_he_talks_it_plays_on_the_pill_and_then_comes_back() {
        let mut f = Follow::new(0.0, 0.0);
        f.come(300.0, 300.0, 1.5);
        let pill = Perch { mid: 1400.0, half: 150.0, y: 1500.0, voice: 0.6, mood: Mood::Talks };
        f.perch = Some(pill);
        go(&mut f, 1.2, |_| at(300.0, 300.0));
        assert!((f.y - 1500.0).abs() < 6.0, "it is up in a second: {}", f.y);
        let mut seen = vec![];
        for i in 0..1800 {
            // The mouse goes on, and clicks: that is not for the cat now.
            f.step(DT, &Mouse { left_hit: i % 40 == 0, ..at(300.0 + i as f32, 300.0) }, 1.5);
            assert!((f.x - 1400.0).abs() < 156.0 && (f.y - 1500.0).abs() < 6.0, "it fell off: {} {}", f.x, f.y);
            if seen.last() != Some(&f.life.act) { seen.push(f.life.act); }
        }
        for a in [Act::Walk, Act::TapLeft, Act::TapRight, Act::Sit, Act::Play, Act::Purr] { assert!(seen.contains(&a), "{a:?} in {seen:?}"); }
        assert!(!seen.contains(&Act::Run));
        f.perch = Some(Perch { mood: Mood::Waits, ..pill });
        assert_eq!(go(&mut f, 1.5, |_| at(300.0, 300.0)).last(), Some(&Act::Think));
        f.perch = Some(Perch { mood: Mood::Done, ..pill });
        assert_eq!(go(&mut f, 1.5, |_| at(300.0, 300.0)).iter().filter(|a| **a == Act::TapBoth).count(), 1);
        f.perch = None;
        go(&mut f, 1.2, |_| at(300.0, 300.0));
        assert!((f.x - 300.0).abs() < 80.0 && (f.y - 300.0).abs() < 40.0 && f.life.voice == 0.0);
    }

    #[test]
    fn no_number_ever_runs_away() {
        let mut f = Follow::new(0.0, 0.0);
        let mut seed = 5u32;
        let mut any = move || { seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223); (seed >> 8) as f32 / (1 << 24) as f32 };
        for _ in 0..20_000 {
            let m = Mouse { x: any() * 3000.0, y: any() * 1800.0, left: any() > 0.9, right: any() > 0.95, left_hit: any() > 0.97, right_hit: any() > 0.98, wheel: if any() > 0.97 { any() * 6.0 - 3.0 } else { 0.0 }, busy: any() > 0.99, key: any() > 0.9, music: None };
            f.step(any() * 0.2, &m, 1.0 + any());
            assert!(f.x.is_finite() && f.y.is_finite() && f.life.pose.hip_z.abs() < 100.0 && f.life.pose.head_z.abs() < 100.0, "{:?}", f.life.pose);
        }
    }

    #[test]
    fn what_is_switched_off_never_comes_and_the_rest_still_does() {
        use super::super::life::{Likes, MOVES};
        let bit = |id: &str| 1u32 << MOVES.iter().position(|m| m.0 == id).unwrap();
        let alone = |likes: Likes, secs: f32| { let mut f = Follow::new(0.0, 0.0); f.life.likes = likes; f.come(300.0, 300.0, 1.5); let seen = go(&mut f, secs, |_| at(300.0, 300.0)); (f, seen) };
        // No sleep: it begins again, and after five minutes it sits and costs nothing.
        let (mut f, seen) = alone(Likes { off: bit("sleep"), ..Likes::default() }, 100.0);
        assert!(!seen.contains(&Act::Sleep) && seen.iter().filter(|a| **a == Act::Stretch).count() == 2, "{seen:?}");
        go(&mut f, 205.0, |_| at(300.0, 300.0));
        assert!((0..60).any(|_| { f.step(DT, &at(300.0, 300.0), 1.5); f.pictures().is_none() }) && f.life.act == Act::Sit);
        // No toy at all is no play. One toy is always that one.
        assert!(!alone(Likes { toys: 31, ..Likes::default() }, 45.0).1.contains(&Act::Play));
        let (f, _) = alone(Likes { toys: 0b10111, ..Likes::default() }, 32.0);
        assert_eq!(f.life.toy.map(|t| t.kind), Some(super::super::toys::Kind::Feather));
        // Lively sleeps in half the time, calm still plays then.
        assert!(alone(Likes { pace: 2, ..Likes::default() }, 25.0).1.contains(&Act::Sleep));
        assert!(!alone(Likes { pace: 0, ..Likes::default() }, 60.0).1.contains(&Act::Sleep));
        // Clicks and the wheel.
        let click = |off: u32| { let (mut f, _) = alone(Likes { off, ..Likes::default() }, 0.5); go(&mut f, 1.0, |t| Mouse { left_hit: t < DT / 2.0 || (t - 0.2).abs() < DT / 2.0, wheel: if t > 0.8 { 1.0 } else { 0.0 }, ..at(300.0, 300.0) }) };
        assert_eq!(click(bit("tap") | bit("clap") | bit("roll")), [Act::Idle]);
        assert!(!click(bit("clap")).contains(&Act::TapBoth) && click(bit("clap")).contains(&Act::TapLeft) && click(bit("tap")).contains(&Act::TapBoth) && click(0).contains(&Act::Roll));
        let (mut f, _) = alone(Likes { off: bit("purr"), ..Likes::default() }, 0.5);
        f.ask(Act::Purr);
        assert_eq!(f.life.act, Act::Idle);
    }

    #[test]
    fn a_stretch_runs_once_and_to_its_end() {
        let mut f = Follow::new(0.0, 0.0);
        f.life.likes.pace = 2;
        f.come(300.0, 300.0, 1.5);
        let mut most = 0.0f32;
        for _ in 0..(17.0 / DT) as usize { f.step(DT, &at(300.0, 300.0), 1.5); if f.life.act == Act::Stretch { most = most.max(f.life.t); } }
        assert!((1.6..1.8).contains(&most), "{most}");
    }
}
