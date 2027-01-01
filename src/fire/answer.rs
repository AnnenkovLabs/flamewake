//! What the agent writes to the user: lines that run in from the right on black, as fast as they are written, and then stand still.

use super::Frame;
use super::chips::{Burn, ChipSpec, Put, draw_line};
use super::math::*;
use super::text::{Block, Face, SAY, Text, UI};

/// Where and how large it is written.
#[derive(Clone, Copy)]
pub struct Kind {
    face: Face,
    wide: f32,
    pad: V2,
    radius: f32,
    /// Which part of its width stands left of its place: half for the middle, all for the right corner.
    left: f32,
}

/// An answer, in the middle above the hearth.
pub const SAID: Kind = Kind { face: SAY, wide: 680.0, pad: v2(22.0, 14.0), radius: 16.0, left: 0.5 };
/// A note of the agent, in the lower right corner.
pub const NOTE: Kind = Kind { face: UI, wide: 392.0, pad: v2(16.0, 12.0), radius: 12.0, left: 1.0 };

/// A value on a spring.
#[derive(Clone, Copy, Default)]
struct Glide {
    x: f32,
    v: f32,
}

impl Glide {
    fn step(&mut self, target: f32, omega: f32, dt: f32) -> bool {
        (self.x, self.v) = spring(self.x, self.v, target, omega, dt);
        let rests = (self.x - target).abs() < 0.2 && self.v.abs() < 4.0;
        if rests { *self = Self { x: target, v: 0.0 } }
        !rests
    }
}

pub struct Answer {
    pub id: String,
    kind: Kind,
    text: String,
    done: bool,
    pub block: Block,
    /// How far each line has come in from the right edge.
    rows: Vec<Glide>,
    pub size: V2,
    w: Glide,
    h: Glide,
    /// The lower edge, and the point it is hung on.
    bottom: Option<Glide>,
    x: f32,
    pub burn: Burn,
    moving: bool,
}

impl Answer {
    pub fn new(text: &mut Text, id: &str, s: &str, done: bool, kind: Kind) -> Self {
        let block = text.block("", kind.face, kind.wide);
        let mut a = Self { id: id.into(), kind, text: String::new(), done: false, block, rows: vec![], size: V2::ZERO, w: Glide::default(),
            h: Glide::default(), bottom: None, x: 0.0, burn: Burn::new(), moving: true };
        a.set(text, s, done);
        a
    }

    /// Whether this is the same answer, only longer.
    pub fn goes_on(&self, s: &str) -> bool {
        !self.done && !self.burn.leaving && s.starts_with(&self.text)
    }

    pub fn set(&mut self, text: &mut Text, s: &str, done: bool) {
        // The word that is still being written could move to the next line when it grows.
        let s = if done { s.trim_end() } else { &s[..s.rfind(char::is_whitespace).unwrap_or(0)] };
        self.done = done;
        self.moving = true;
        if s == self.text { return }
        text.free(&self.block);
        self.block = text.block(s, self.kind.face, self.kind.wide);
        self.text = s.into();
        self.rows.resize(self.block.lines.len(), Glide::default());
    }

    /// `place` is where its lower edge goes, and its middle or its right end.
    pub fn step(&mut self, place: V2, dt: f32, calm: bool) {
        self.burn.step(dt);
        // In calm mode everything is at its place at once.
        let fast = |omega: f32| if calm { 1e6 } else { omega };
        let wide = if self.text.is_empty() { 0.0 } else { self.block.lines.iter().map(|l| l.x1).fold(0.0, f32::max).ceil() };
        let mut moving = self.w.step(wide, fast(30.0), dt);
        let last = self.rows.len().saturating_sub(1);
        let (mut started, mut before) = (0, f32::MAX);
        for (n, row) in self.rows.iter_mut().enumerate() {
            // A line begins while the one above it is still running in.
            if !calm && before < wide * 0.35 { moving = true; break }
            // A line that may still grow stays at the right edge, a whole one runs on to the left.
            let target = if n < last || self.done { wide } else { self.block.lines[n].x1 };
            moving |= row.step(target, fast(18.0), dt);
            before = row.x;
            started = n + 1;
        }
        moving |= self.h.step(started as f32 * self.kind.face.line, fast(34.0), dt);
        let bottom = self.bottom.get_or_insert(Glide { x: place.y, v: 0.0 });
        moving |= bottom.step(place.y, fast(18.0), dt);
        self.x = place.x;
        self.size = v2(self.w.x, self.h.x) + self.kind.pad * 2.0;
        self.moving = moving;
    }

    pub fn moving(&self) -> bool {
        self.moving || self.burn.moving()
    }

    pub fn draw(&self, f: &mut Frame, flame: V2) {
        let Some(bottom) = self.bottom.filter(|_| !self.text.is_empty()) else { return };
        let pos = v2(self.x - self.size.x * self.kind.left, bottom.x - self.size.y);
        let mut spec = ChipSpec::new(pos + self.size * 0.5, self.size);
        spec.radius = self.kind.radius;
        spec.burn = self.burn.v;
        spec.light = flame;
        spec.black = true;
        spec.alpha = 1.0;
        spec.draw(f);
        let right = pos.x + self.size.x - self.kind.pad.x;
        for (n, row) in self.rows.iter().enumerate().filter(|(_, r)| r.x > 0.0) {
            let mut put = Put::at(v2(right - row.x.min(self.w.x), pos.y + self.kind.pad.y + n as f32 * self.kind.face.line));
            put.burn = self.burn.v;
            put.edge = Some((right + self.kind.pad.x * 0.5, (row.v / 1200.0).clamp(0.0, 1.0)));
            draw_line(f, &self.block, n, &put);
        }
    }
}

#[test]
fn an_answer_runs_in_as_it_is_written_and_then_rests() {
    let mut text = Text::new(1.0);
    let mut a = Answer::new(&mut text, "", "The meeting is on Thu", false, SAID);
    assert_eq!(a.text, "The meeting is on", "the last word may still grow");
    let run = |a: &mut Answer| (0..240).for_each(|_| a.step(v2(500.0, 700.0), 1.0 / 60.0, false));
    run(&mut a);
    assert!(a.goes_on("The meeting is on Thursday, and") && !a.goes_on("Something else"));
    a.set(&mut text, "The meeting is on Thursday, and the other one that you asked me about was moved to the next week.", true);
    a.step(v2(500.0, 700.0), 1.0 / 60.0, false);
    assert!(a.moving() && a.rows.len() > 1);
    run(&mut a);
    assert!(!a.moving() && a.rows.iter().all(|r| r.x == a.w.x), "every line has reached the left");
}
