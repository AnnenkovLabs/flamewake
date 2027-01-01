//! When the agent's window has caught up with its hands: what comes too early works on something that is not there yet.

use crate::body::{Body, Frame, Look, Rect, WindowId};
use compio::time::sleep;
use std::time::{Duration, Instant};

const W: usize = 96;
const H: usize = 54;
/// As many cells as a blinking caret or the seconds of a clock can change.
const BLINK: usize = 4;

/// Only the window with the agent's keyboard: what the user does beside it says nothing about the agent's work.
pub struct Seen {
    window: Option<(WindowId, Rect)>,
    /// The mean brightness of each part of the window.
    cells: Vec<u8>,
}

impl Seen {
    async fn now(body: &Body) -> Self {
        let window = body.windows().await.ok().and_then(|all| all.into_iter().find(|w| w.agent)).map(|w| (w.id, w.rect));
        let cells = match window {
            Some((id, _)) => body.look(Look::Window(id)).await.map(|f| cells(&f)).unwrap_or_default(),
            None => vec![],
        };
        Self { window, cells }
    }
    pub fn moved(&self, before: &Self) -> bool {
        self.window != before.window || self.cells.len() != before.cells.len()
            || self.cells.iter().zip(&before.cells).filter(|(a, b)| a.abs_diff(**b) >= 8).count() > BLINK
    }
}

fn cells(frame: &Frame) -> Vec<u8> {
    let (w, h) = (frame.w as usize, frame.h as usize);
    let mut sums = vec![(0u32, 0u32); W * H];
    for y in (0..h).step_by(3) {
        for x in (0..w).step_by(3) {
            let p = (y * w + x) * 4;
            let [r, g, b] = [0, 1, 2].map(|i| frame.rgba[p + i] as u32);
            let cell = &mut sums[y * H / h * W + x * W / w];
            *cell = (cell.0 + (77 * r + 150 * g + 29 * b) / 256, cell.1 + 1);
        }
    }
    sums.into_iter().map(|(sum, n)| (sum / n.max(1)) as u8).collect()
}

/// Waits until the window has stood `still` for that long, at most `limit`. Says whether it did, and how the window looks now.
/// With `opens` it has to change first. A window that never rests, such as a video, takes the whole `limit`.
pub async fn settled(body: &Body, still: Duration, limit: Duration, opens: bool, go_on: impl Fn() -> bool) -> (bool, Seen) {
    let start = Instant::now();
    let mut last = Seen::now(body).await;
    let (mut since, mut changed) = (Instant::now(), !opens);
    while go_on() && start.elapsed() < limit {
        sleep(Duration::from_millis(40).min(limit.saturating_sub(start.elapsed()))).await;
        let now = Seen::now(body).await;
        if now.moved(&last) { (last, since, changed) = (now, Instant::now(), true) }
        else if changed && since.elapsed() >= still { return (true, last) }
    }
    (false, last)
}

#[cfg(test)]
impl Seen {
    /// A window of one colour.
    pub fn plain(brightness: u8) -> Self { Self { window: None, cells: vec![brightness; W * H] } }
}

#[test]
fn a_caret_is_no_change_and_a_menu_is() {
    let mut frame = Frame { look: Look::Screen(None), area: Rect { x: 0., y: 0., w: 1920., h: 1080. }, w: 1920, h: 1080, rgba: vec![255; 1920 * 1080 * 4] };
    let seen = |f: &Frame| Seen { window: None, cells: cells(f) };
    let mut fill = |w: usize, h: usize| {
        for y in 500..500 + h { frame.rgba[(y * 1920 + 700) * 4..(y * 1920 + 700 + w) * 4].fill(0) }
        seen(&frame)
    };
    let (empty, caret, menu) = (fill(0, 0), fill(2, 24), fill(180, 90));
    assert!(!caret.moved(&empty));
    assert!(menu.moved(&caret));
}
