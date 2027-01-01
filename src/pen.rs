//! Everything the agent draws over the desktop, as fire. Callers send facts, the drawing thread makes them alive.
//! Look and motion: docs/DESIGN.md, "On the desktop". The drawing itself is in `fire/`.

use crate::action::ShowKind;
use crate::body::{Glass, Pane, Rect, Screen, ScreenId};
#[path = "fire/mod.rs"]
mod fire;

use fire::chips::Lang as FireLang;
use fire::gpu::Gpu;
use fire::hearth::Mood;
use fire::marks::MarkKind;
use fire::math::{V2, v2};
use fire::sim::{Pace, Sim};
use fire::{Frame, View};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Lang {
    Ru,
    Uk,
    En,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    /// Microphone off, nothing to do. Nothing is drawn.
    Off,
    Listening,
    Thinking,
    Working,
    /// Waits for something on the screen or for time.
    Waiting,
    /// Blue: the user has to do something. The sentence is shown.
    Needs(String),
}

enum Msg {
    Pointer(f64, f64, Instant),
    Doing(String),
    Lean(f64, f64),
    Press(bool),
    Scroll(i32, i32),
    Typed(usize),
    Home,
    Status(Status),
    Level(f32),
    /// The last one: the spark comes out for it.
    Heard(String, String, bool, bool),
    Say(String, bool),
    /// The answer was read.
    Said,
    /// The spark goes on to another monitor.
    Leave,
    Fuse(String, f32, f32),
    FuseEnd(bool),
    Show(String, ShowKind, Vec<(f64, f64)>, String),
    Erase(String),
    Snuff,
    Calm(bool),
    Lang(Lang),
    End,
}

/// The glass over one monitor and the thread that draws on it.
struct Sheet {
    screen: Screen,
    pane: Arc<dyn Pane>,
    tx: Sender<Msg>,
    thread: JoinHandle<()>,
}

struct Desk {
    sheets: Vec<Sheet>,
    /// Where the user is: the hearth, the words, the answers and the fuse are there.
    user: ScreenId,
    /// Where the spark is, and whether it is out of the hearth.
    spark: ScreenId,
    out: bool,
    /// What a monitor has to know when the hearth or the spark comes to it.
    status: Status,
    doing: String,
    lang: Lang,
    calm: bool,
    /// How many answers there were.
    said: u64,
    blind: Arc<dyn Fn() + Send + Sync>,
    /// One for all monitors, which are set up one after the other: the NVIDIA driver crashes when one of two is destroyed,
    /// and when two threads make or let go of its devices at the same time.
    gpu: Arc<Mutex<Option<wgpu::Instance>>>,
}

impl Desk {
    fn to(&self, id: ScreenId, m: Msg) {
        if let Some(s) = self.sheets.iter().find(|s| s.screen.id == id) { let _ = s.tx.send(m); }
    }
    fn all(&self, m: impl Fn() -> Msg) {
        for s in &self.sheets { let _ = s.tx.send(m()); }
    }
    /// The monitor with this point.
    fn at(&self, x: f64, y: f64) -> ScreenId {
        self.sheets.iter().find(|s| s.screen.area.holds(x, y)).map_or(self.user, |s| s.screen.id)
    }
    /// The spark is on one monitor only and takes its words along.
    fn spark_to(&mut self, id: ScreenId) {
        if self.spark != id {
            self.to(self.spark, Msg::Leave);
            self.spark = id;
            self.to(id, Msg::Doing(self.doing.clone()));
        }
        self.out = true;
    }
}

/// All methods only send a message and return at once. Positions are desktop coordinates.
#[derive(Clone)]
pub struct Pen(Rc<RefCell<Desk>>);

impl Pen {
    /// `blind` is called when this computer cannot draw over the desktop.
    pub fn new(lang: Lang, calm: bool, blind: impl Fn() + Send + Sync + 'static) -> Self {
        Self(Rc::new(RefCell::new(Desk { sheets: vec![], user: 0, spark: 0, out: false, status: Status::Off, doing: String::new(),
            lang, calm, said: 0, blind: Arc::new(blind), gpu: Arc::default() })))
    }
    /// These are the monitors now. Moves the hearth to the one with the user, and gives those that still need a glass.
    pub fn screens(&self, now: &[Screen]) -> Vec<Screen> {
        let mut d = self.0.borrow_mut();
        let same = |a: &Screen, b: &Screen| (a.id, a.area, a.scale) == (b.id, b.area, b.scale);
        d.sheets.retain(|s| {
            let stays = !s.pane.closed() && now.iter().any(|n| same(n, &s.screen));
            if !stays { let _ = s.tx.send(Msg::End); }
            stays
        });
        if let Some(user) = now.iter().find(|s| s.user).map(|s| s.id).filter(|id| *id != d.user) {
            d.to(d.user, Msg::Status(Status::Off));
            d.to(d.user, Msg::Heard(String::new(), String::new(), false, false));
            d.to(user, Msg::Status(d.status.clone()));
            d.user = user;
        }
        now.iter().filter(|n| !d.sheets.iter().any(|s| s.screen.id == n.id)).copied().collect()
    }
    pub fn add(&self, screen: Screen, glass: Glass) {
        let mut d = self.0.borrow_mut();
        let (tx, rx) = channel();
        let (pane, lang, calm, blind) = (glass.pane.clone(), d.lang, d.calm, d.blind.clone());
        let gpu = d.gpu.clone();
        let thread = std::thread::Builder::new().name("pen".into()).spawn(move || run(&gpu, glass, lang, calm, rx, &*blind)).expect("pen thread");
        d.sheets.push(Sheet { screen, pane, tx, thread });
        if screen.id == d.user { d.to(d.user, Msg::Status(d.status.clone())) }
    }
    /// Stops drawing and waits until the graphics driver is let go.
    pub fn end(&self) {
        self.0.borrow().all(|| Msg::End);
        for s in std::mem::take(&mut self.0.borrow_mut().sheets) { let _ = s.thread.join(); }
    }
    fn spark(&self, m: Msg) {
        let d = self.0.borrow();
        d.to(d.spark, m);
    }
    fn hearth(&self, m: Msg) {
        let d = self.0.borrow();
        d.to(d.user, m);
    }
    /// The real position of the agent's pointer. Called for every small move.
    pub fn pointer(&self, x: f64, y: f64) {
        let mut d = self.0.borrow_mut();
        let id = d.at(x, y);
        d.spark_to(id);
        d.to(id, Msg::Pointer(x, y, Instant::now()));
    }
    /// The words next to the spark. Empty hides them.
    pub fn doing(&self, text: &str) {
        self.0.borrow_mut().doing = text.into();
        self.spark(Msg::Doing(text.into()));
    }
    /// The agent will work around here soon: the spark leaves the hearth or leans that way. Never a click.
    pub fn lean(&self, x: f64, y: f64) {
        let mut d = self.0.borrow_mut();
        let id = d.at(x, y);
        d.spark_to(id);
        d.to(id, Msg::Lean(x, y));
    }
    /// The first words of the user: the spark comes out and waits above the hearth.
    pub fn wake(&self) {
        let d = self.0.borrow();
        let Some(area) = d.sheets.iter().find(|s| s.screen.id == d.user).map(|s| s.screen.area) else { return };
        drop(d);
        self.lean(area.x + area.w / 2., area.y + area.h - 120.);
    }
    /// A mouse button of the agent really went down or up.
    pub fn press(&self, down: bool) {
        self.spark(Msg::Press(down));
    }
    pub fn scroll(&self, dx: i32, dy: i32) {
        self.spark(Msg::Scroll(dx, dy));
    }
    /// So many characters were really typed.
    pub fn typed(&self, chars: usize) {
        self.spark(Msg::Typed(chars));
    }
    /// The spark flies back into the hearth.
    pub fn home(&self) {
        let mut d = self.0.borrow_mut();
        (d.out, d.doing) = (false, String::new());
        d.to(d.spark, Msg::Home);
    }
    pub fn status(&self, status: Status) {
        self.0.borrow_mut().status = status.clone();
        self.hearth(Msg::Status(status));
    }
    /// Loudness of the voice, 0 to 1.
    pub fn level(&self, value: f32) {
        self.hearth(Msg::Level(value));
    }
    /// What the user is saying. `done` means the phrase is over and goes into the fire soon. All empty: gone now.
    pub fn heard(&self, firm: &str, loose: &str, done: bool) {
        let mut d = self.0.borrow_mut();
        let here = !d.out || d.spark == d.user;
        if here { d.spark = d.user }
        d.to(d.user, Msg::Heard(firm.to_string(), loose.to_string(), done, here));
    }
    /// The act, seconds left and seconds in all. The fuse burns on by itself between calls.
    pub fn fuse(&self, doing: &str, left: f32, total: f32) {
        self.hearth(Msg::Fuse(doing.to_string(), left, total));
    }
    /// The fuse is over: burnt down and done, or snuffed by the user.
    pub fn fuse_end(&self, done: bool) {
        self.0.borrow().all(|| Msg::FuseEnd(done));
    }
    /// A mark, or a note in the corner when it has no points.
    pub fn show(&self, id: &str, kind: ShowKind, points: &[(f64, f64)], text: &str) {
        let d = self.0.borrow();
        let on = points.first().map_or(d.user, |p| d.at(p.0, p.1));
        // The same id may stand on another monitor.
        for s in d.sheets.iter().filter(|s| s.screen.id != on) { let _ = s.tx.send(Msg::Erase(id.into())); }
        d.to(on, Msg::Show(id.to_string(), kind, points.to_vec(), text.to_string()));
    }
    /// Words of the agent to the user, as they are being written. Whole, they go away by themselves after the time it takes to read.
    pub fn say(&self, text: &str, done: bool) {
        let mut d = self.0.borrow_mut();
        d.said += 1;
        d.to(d.user, Msg::Say(text.into(), done));
        if !done { return }
        let (pen, said, ms) = (self.clone(), d.said, 4000 + 60 * text.chars().count() as u64);
        compio::runtime::spawn(async move {
            compio::time::sleep(Duration::from_millis(ms)).await;
            let d = pen.0.borrow();
            if d.said == said { d.all(|| Msg::Said) }
        }).detach();
    }
    pub fn erase(&self, id: &str) {
        self.0.borrow().all(|| Msg::Erase(id.to_string()));
    }
    /// Everything goes out at once: the user pressed stop.
    pub fn snuff(&self) {
        let mut d = self.0.borrow_mut();
        (d.out, d.doing) = (false, String::new());
        d.all(|| Msg::Snuff);
    }
    pub fn calm(&self, on: bool) {
        let mut d = self.0.borrow_mut();
        d.calm = on;
        d.all(|| Msg::Calm(on));
    }
    pub fn lang(&self, lang: Lang) {
        let mut d = self.0.borrow_mut();
        d.lang = lang;
        d.all(|| Msg::Lang(lang));
    }
}

fn fire_lang(l: Lang) -> FireLang {
    match l {
        Lang::Ru => FireLang::Ru,
        Lang::Uk => FireLang::Uk,
        Lang::En => FireLang::En,
    }
}

/// The drawing thread: sleeps on its channel when nothing moves, draws one frame per refresh when something does.
struct Drawer {
    sim: Sim,
    area: Rect,
    /// Points of the picture per unit of the desktop: Windows counts the desktop in physical pixels.
    unit: f64,
    start: Instant,
    /// Wall time the simulation has not lived through because nothing moved.
    skew: f32,
    last: f32,
}

impl Drawer {
    fn secs(&self, at: Instant) -> f32 {
        at.saturating_duration_since(self.start).as_secs_f32() - self.skew
    }

    fn apply(&mut self, m: Msg) {
        let (area, unit) = (self.area, self.unit);
        let local = |x: f64, y: f64| v2(((x - area.x) * unit) as f32, ((y - area.y) * unit) as f32);
        match m {
            Msg::Pointer(x, y, at) => {
                let t = self.secs(at).max(self.sim.t - 0.05);
                self.sim.pointer(local(x, y), t.min(self.sim.t + 0.5));
            }
            Msg::Doing(s) => self.sim.doing(&s),
            Msg::Lean(x, y) => self.sim.lean(local(x, y)),
            Msg::Press(d) => self.sim.press(d),
            Msg::Scroll(x, y) => self.sim.scroll(x, y),
            Msg::Typed(n) => self.sim.typed(n),
            Msg::Home => self.sim.home(),
            Msg::Status(s) => match s {
                Status::Off => self.sim.mood(Mood::Off),
                Status::Listening => self.sim.mood(Mood::Listening),
                Status::Thinking => self.sim.mood(Mood::Thinking),
                Status::Working => self.sim.mood(Mood::Working),
                Status::Waiting => self.sim.mood(Mood::Waiting),
                Status::Needs(t) => self.sim.needs(&t),
            },
            Msg::Level(v) => self.sim.level(v),
            Msg::Heard(a, b, d, out) => self.sim.heard(&a, &b, d, out),
            Msg::Say(text, done) => self.sim.say(&text, done),
            Msg::Said => self.sim.said(),
            Msg::Leave => self.sim.leave(),
            Msg::Fuse(s, l, t) => self.sim.fuse(&s, l, t),
            Msg::FuseEnd(d) => self.sim.fuse_end(d),
            Msg::Show(id, kind, pts, text) => {
                let pts: Vec<V2> = pts.iter().map(|p| local(p.0, p.1)).collect();
                match kind {
                    ShowKind::Box => self.sim.show(&id, Some(MarkKind::Box), &pts, &text),
                    ShowKind::Circle => self.sim.show(&id, Some(MarkKind::Circle), &pts, &text),
                    ShowKind::Arrow => self.sim.show(&id, Some(MarkKind::Arrow), &pts, &text),
                    ShowKind::Line => self.sim.show(&id, Some(MarkKind::Line), &pts, &text),
                    ShowKind::Text if !pts.is_empty() => self.sim.show(&id, Some(MarkKind::Note), &pts, &text),
                    ShowKind::Text => self.sim.show(&id, None, &[], &text),
                    ShowKind::Erase => self.sim.erase(&id),
                }
            }
            Msg::Erase(id) => self.sim.erase(&id),
            Msg::Snuff => self.sim.snuff(),
            Msg::Calm(on) => self.sim.set_calm(on),
            Msg::Lang(l) => self.sim.set_lang(fire_lang(l)),
            // The loop returns on it.
            Msg::End => {}
        }
    }

    /// Moves the simulation to now, in steps no longer than 25 ms so a late frame does not slow time down.
    /// A long sleep is not lived through: the simulation continues where it stopped.
    fn advance(&mut self) -> f32 {
        let wall = self.start.elapsed().as_secs_f32();
        let mut dt = wall - self.skew - self.sim.t;
        if dt > 0.5 {
            self.skew += dt - 0.016;
            dt = 0.016;
        }
        let dt = dt.max(0.0);
        let n = (dt / 0.025).ceil();
        for _ in 0..n as usize {
            self.sim.step(dt / n);
        }
        dt
    }
}

fn instance() -> wgpu::Instance {
    // OpenGL is left out: its driver objects outlive the display when the program ends.
    // On Windows a surface made from the window itself is always opaque, one made from a visual can be transparent.
    let mut options = wgpu::BackendOptions::default();
    options.dx12.presentation_system = wgpu::Dx12SwapchainKind::DxgiFromVisual;
    options.vulkan.swapchain_kind = wgpu::VulkanSwapchainKind::DxgiFromVisual;
    wgpu::Instance::new(wgpu::InstanceDescriptor { backends: wgpu::Backends::PRIMARY, backend_options: options, ..wgpu::InstanceDescriptor::new_without_display_handle() })
}

fn run(shared: &Mutex<Option<wgpu::Instance>>, glass: Glass, lang: Lang, calm: bool, rx: Receiver<Msg>, blind: &dyn Fn()) {
    let mut lock = shared.lock().unwrap();
    let instance = lock.get_or_insert_with(instance);
    let surface = instance.create_surface(glass.pane.clone()).expect("surface");
    let ready = Gpu::new(instance, Some(&surface), None)
        .and_then(|gpu| gpu.surface_config(&surface, glass.w, glass.h).map(|config| (gpu, config)));
    drop(lock);
    let Some((mut gpu, config)) = ready else {
        eprintln!("The overlay cannot be transparent on this computer, so it is not drawn.");
        blind();
        while !matches!(rx.recv(), Ok(Msg::End) | Err(_)) {}
        return;
    };
    draw(&glass, &surface, &mut gpu, &config, lang, calm, &rx);
    let _one_at_a_time = shared.lock().unwrap();
    drop(gpu);
    drop(surface);
}

fn draw(glass: &Glass, surface: &wgpu::Surface, gpu: &mut Gpu, config: &wgpu::SurfaceConfiguration, lang: Lang, calm: bool, rx: &Receiver<Msg>) {
    let scale = glass.scale as f32;
    let size = v2(glass.w as f32 / scale, glass.h as f32 / scale);
    surface.configure(&gpu.device, config);
    let mut sim = Sim::new(size, scale, calm);
    sim.set_lang(fire_lang(lang));
    let mut d = Drawer { sim, area: glass.area, unit: size.x as f64 / glass.area.w, start: Instant::now(), skew: 0.0, last: 0.0 };
    let mut frame = Frame::default();
    let mut shown = false;
    let mut hidden_since = Instant::now();
    let mut last_draw = Instant::now();
    let mut dirty = false;
    loop {
        if glass.pane.closed() {
            while !matches!(rx.recv(), Ok(Msg::End) | Err(_)) {}
            return;
        }
        // wait for something to do: a message, or the next frame when slow things move
        let pace = d.sim.pace();
        let visible = d.sim.visible();
        let asleep = pace == Pace::Idle && !dirty;
        let msg = match (pace, visible || dirty) {
            (Pace::Fast, _) => rx.try_recv().ok(),
            (Pace::Slow, _) => match rx.recv_timeout(Duration::from_millis(33).saturating_sub(last_draw.elapsed())) {
                Ok(m) => Some(m),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => return,
            },
            (Pace::Idle, true) if !dirty => match rx.recv() {
                Ok(m) => Some(m),
                Err(_) => return,
            },
            (Pace::Idle, true) => rx.try_recv().ok(),
            (Pace::Idle, false) => {
                // nothing is shown: after 300 ms the surface goes away and the thread sleeps for good
                let wait = Duration::from_millis(300).saturating_sub(hidden_since.elapsed());
                if shown && wait.is_zero() {
                    glass.pane.show(false);
                    shown = false;
                }
                let r = if shown { rx.recv_timeout(wait) } else { rx.recv().map_err(|_| RecvTimeoutError::Disconnected) };
                match r {
                    Ok(m) => Some(m),
                    Err(RecvTimeoutError::Timeout) => None,
                    Err(RecvTimeoutError::Disconnected) => return,
                }
            }
        };
        if let Some(m) = msg {
            if matches!(m, Msg::End) { return }
            if asleep {
                // woken after a sleep: time starts again from now, so the message stamps are in step with it
                d.skew = d.start.elapsed().as_secs_f32() - d.sim.t;
            }
            d.apply(m);
            while let Ok(m) = rx.try_recv() {
                if matches!(m, Msg::End) { return }
                d.apply(m);
            }
            dirty = true;
        }
        if !dirty && pace == Pace::Idle {
            continue;
        }
        if d.sim.pace() == Pace::Idle && !dirty {
            continue;
        }
        let dt = d.advance();
        d.last = d.sim.t;
        if !d.sim.visible() {
            if d.sim.pace() == Pace::Idle {
                dirty = false;
            }
        } else {
            hidden_since = Instant::now();
            if !shown {
                glass.pane.show(true);
                shown = true;
            }
        }
        if !shown {
            // No frame paces the loop while nothing can be seen.
            std::thread::sleep(Duration::from_millis(8));
            dirty = false;
            continue;
        }
        d.sim.frame(dt, &mut frame);
        for u in d.sim.take_uploads() {
            gpu.upload(u.x, u.y, u.w, u.h, &u.rgba);
        }
        let (tex, stale) = match surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(t) => (t, false),
            wgpu::CurrentSurfaceTexture::Suboptimal(t) => (t, true),
            _ => {
                surface.configure(&gpu.device, &config);
                continue;
            }
        };
        let view = tex.texture.create_view(&Default::default());
        gpu.draw(&view, View { w: size.x, h: size.y, scale, time: d.sim.t }, &frame);
        gpu.queue.present(tex);
        // Only now: this destroys the texture that was drawn on.
        if stale { surface.configure(&gpu.device, &config) }
        last_draw = Instant::now();
        if d.sim.pace() == Pace::Idle {
            dirty = false;
        }
    }
}

#[test]
fn the_spark_and_the_hearth_go_to_their_monitors() {
    struct Blank;
    impl raw_window_handle::HasWindowHandle for Blank {
        fn window_handle(&self) -> Result<raw_window_handle::WindowHandle<'_>, raw_window_handle::HandleError> { Err(raw_window_handle::HandleError::Unavailable) }
    }
    impl raw_window_handle::HasDisplayHandle for Blank {
        fn display_handle(&self) -> Result<raw_window_handle::DisplayHandle<'_>, raw_window_handle::HandleError> { Err(raw_window_handle::HandleError::Unavailable) }
    }
    impl Pane for Blank { fn show(&self, _: bool) {} }
    let screen = |id, x, user| Screen { id, area: Rect { x, y: 0., w: 1000., h: 800. }, scale: 1., user };
    let pen = Pen::new(Lang::En, false, || {});
    assert_eq!(pen.screens(&[screen(1, 0., true), screen(2, 1000., false)]).len(), 2);
    let mut seen = Vec::new();
    for s in [screen(1, 0., true), screen(2, 1000., false)] {
        let (tx, rx) = channel();
        pen.0.borrow_mut().sheets.push(Sheet { screen: s, pane: Arc::new(Blank), tx, thread: std::thread::spawn(|| {}) });
        seen.push(rx);
    }
    pen.doing("Opens the mail");
    pen.pointer(900., 10.);
    pen.pointer(1100., 10.);
    assert!(seen[0].try_iter().any(|m| matches!(m, Msg::Leave)));
    let there: Vec<_> = seen[1].try_iter().collect();
    assert!(matches!(&there[..], [Msg::Doing(d), Msg::Pointer(..)] if d == "Opens the mail"));
    // The user goes to the second monitor, and the first one is unplugged.
    pen.status(Status::Thinking);
    assert!(pen.screens(&[screen(2, 1000., true)]).is_empty());
    assert!(seen[0].try_iter().any(|m| matches!(m, Msg::End)));
    pen.say("Done.", false);
    let there: Vec<_> = seen[1].try_iter().collect();
    assert!(matches!(&there[..], [Msg::Status(Status::Thinking), Msg::Say(..)]), "{}", there.len());
}
