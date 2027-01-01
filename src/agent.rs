//! The loop: when to think, what the model sees, versions, watchers.

use crate::{action::{Part, ShowKind, Wait, WaitFor}, body::{self, Body, BodyEvent, Look, Rect, Refused, Screen, Window},
    ears::{Ears, Heard}, eyes::{Novelty, Pic}, hands::{Done, Hands}, head::{self, Head, Out}, listen, pen::{Pen, Status},
    room::{Ask, Room, Tell}, settle::settled, settings::{Settings, data}, setup, study::{self, News}, tape::{Call, Tape}, tries::{Tries, Try}, words::{Word, say}};
use compio::{runtime::{spawn, JoinHandle}, time::sleep};
use futures_channel::mpsc::{unbounded, UnboundedSender, UnboundedReceiver};
use futures_util::{StreamExt, future::{select, Either}};
use serde_json::json;
use std::{cell::OnceCell, collections::{HashMap, VecDeque}, rc::Rc, time::{Duration, Instant}};
use time::OffsetDateTime;

type Tx = UnboundedSender<Event>;
type Task = JoinHandle<()>;
type Watch = (Wait, Instant, Task, Look);
type View = (Look, Option<[i32; 4]>);

pub enum Event {
    Erase(String, Instant), Ask(Ask), Body(BodyEvent), Heard(Heard), Done(Done),
    Picture(u64, Option<(Pic, Vec<Window>, View)>), Ahead(Pic), Piece(u64, Out), End(u64, Result<(), head::Error>),
    Watched(Instant, Result<String, head::Error>),
    /// What was checked, the result, whether it was a fix, and for the key the session of the head that was asked.
    Checked(String, Result<(), String>, bool, Option<String>),
    /// The next turn of the task, whether the agent's window has come to rest after the last one, and what the hands did in it.
    Next(u64, bool, Option<Try>), Home(u64),
    Blind, Study(News), Studied(Result<(), Result<Word, String>>),
}

struct Desk { body: Rc<Body>, pen: Pen, hands: Hands, shortcuts: String }

/// The overlay covers the monitors as they are now, and its hearth is where the user is.
async fn cover(body: &Body, pen: &Pen) -> Result<Vec<Screen>, String> {
    let now = body.screens().await.map_err(|_| "The desktop reports no monitors.")?;
    for screen in pen.screens(&now) {
        match body.glass(&screen) {
            Ok(glass) => pen.add(screen, glass),
            // A second monitor that cannot be drawn on is no reason not to start.
            Err(e) if screen.user => return Err(e),
            Err(_) => {}
        }
    }
    Ok(now)
}

struct Agent {
    room: Room, tx: Tx, settings: Settings, tape: Tape, done: UnboundedSender<Done>,
    /// The user's keyboard is in the window of Flamewake, seen in the last picture.
    home: bool,
    /// Notes as the running task first saw them: a change there makes the whole past be read again uncached.
    about: OnceCell<String>,
    desk: Option<Desk>, ears: Option<Ears>, head: Option<Rc<Head>>, needs: String,
    /// The key before the one that is being checked.
    old_key: Option<String>,
}

impl Agent {
    fn say(&self, word: Word) -> String { say(self.settings.lang, word).into() }

    async fn complete(&mut self) {
        let s = &self.settings;
        if self.head.is_none() && !s.key.is_empty() {
            let head = Rc::new(Head::new(s.key.clone()));
            self.head = Some(head.clone());
            spawn(async move { head.warm().await }).detach();
        }
        // Without a key there is nothing to do on the desktop, and only the page can ask for one.
        // A settings file that cannot be read may name programs to hide: no pictures until it can.
        if self.desk.is_none() && self.head.is_some() && s.unread.is_none() && body::needs().iter().all(|(_, ok)| *ok) {
            let (send, mut recv) = unbounded();
            let tx = self.tx.clone();
            let pen = Pen::new(s.lang, s.calm, move || { let _ = tx.unbounded_send(Event::Blind); });
            let started = match Body::start(send).await { Ok(b) => cover(&b, &pen).await.map(|now| (Rc::new(b), now)), Err(e) => Err(e) };
            match started {
                Ok((body, now)) => {
                    let tx = self.tx.clone();
                    spawn(async move { while let Some(b) = recv.next().await { let _ = tx.unbounded_send(Event::Body(b)); } }).detach();
                    let at = now.iter().find(|s| s.user).or(now.first()).map_or((0., 0.), |s| s.area.middle());
                    let hands = Hands::start(body.clone(), pen.clone(), self.room.clone(), at, self.done.clone());
                    self.desk = Some(Desk { shortcuts: body.shortcuts().await, body, pen, hands });
                }
                Err(e) => self.needs = e,
            }
        }
        if let Some(d) = &self.desk { d.hands.sees(self.head.clone(), s.private.clone(), s.lang) }
        if self.desk.is_none() && self.head.is_some() && self.needs.is_empty() { self.needs = self.say(Word::NoHands) }
        if let Some(d) = &self.desk { d.body.talk_key(&s.talk_key); d.pen.calm(s.calm); d.pen.lang(s.lang) }
        let lang = json!(s.lang);
        if self.ears.is_none() && setup::can_listen() {
            let (send, mut recv) = unbounded();
            match Ears::start(&data().join("models"), lang.as_str().unwrap(), send) {
                Ok(ears) => {
                    let tx = self.tx.clone();
                    spawn(async move { while let Some(h) = recv.next().await { let _ = tx.unbounded_send(Event::Heard(h)); } }).detach();
                    self.ears = Some(ears);
                }
                Err(e) => self.needs = e,
            }
        }
        if let Some(e) = &self.ears { e.set_mic(s.mic.clone()); e.set_lang(lang.as_str().unwrap()); e.set_terms(s.terms.clone()) }
    }

    /// In the order of time, the newest last: what happened, the screen, the words just said at this screen (`heard`).
    /// Without new words the screen is the newest. `picture` is a data URL.
    fn messages(&self, picture: Option<&str>, now: &str, heard: bool) -> String {
        let about = self.about.get_or_init(|| format!("## Your notes\n{}", self.tape.memory()));
        let prompt = format!("{}\n{about}\n## Desktop shortcuts\n{}\n## Words the user often says\n{}",
            include_str!("../prompts/head.md"), self.desk.as_ref().unwrap().shortcuts, self.settings.terms.join(", "));
        let (past, words) = (self.tape.so_far(), |t: String| json!({"type":"text","text":t}));
        let content = match picture.map(|url| json!({"type":"image_url","image_url":{"url":url}})) {
            None => vec![words(format!("{past}{now}"))],
            Some(p) if heard => vec![words(format!("{past}The screen right now, after everything above:")), p, words(now.into())],
            Some(p) => vec![words(format!("{past}{now}\nThe screen right now, after everything above. Do the next step of the task:")), p],
        };
        format!("{},{}", json!({"role":"system","content":prompt}), json!({"role":"user","content":content}))
    }

    /// A slow thought sees everything the fast ones do, the picture too.
    fn thought(&self, pic: &Pic, question: &str) -> impl Future<Output = Result<String, head::Error>> + 'static {
        let (head, messages) = (self.head.clone().unwrap(), self.messages(Some(&pic.url()), question, true));
        async move { head.ponder(&messages).await }
    }
}

struct Turn {
    version: u64, said: u64, words: Option<(&'static str, String, u64)>, pic: Option<Rc<Pic>>, focus: Option<Rect>,
    text: String, calls: Vec<Call>, task: Option<Task>, again: bool, hand: bool,
    /// The phrase is not over yet: what the head answers to it waits here and nothing is done about it.
    held: Option<Vec<Event>>,
}

/// The line that sorts the user's words (aside, dictation, task, answer, done, or nothing) and what follows it.
pub fn sorted(text: &str) -> (&str, &str) {
    let edge = |c: char| matches!(c, '`' | '*' | ':') || c.is_whitespace();
    let text = text.trim_start_matches(edge).trim_end();
    for sort in ["aside", "dictation", "task", "answer", "done"] {
        if text.get(..sort.len()).is_some_and(|word| word.eq_ignore_ascii_case(sort)) {
            let rest = &text[sort.len()..];
            // `done` says that there is nothing to say: with words after it, it is a reply to the user.
            let silent = sort != "done" || rest.trim_matches(|c| c == '.' || edge(c)).is_empty();
            if silent && (rest.is_empty() || rest.starts_with([':', '`', '*', '.'])) {
                return (sort, rest.trim_start_matches(edge))
            }
        }
    }
    ("", text)
}

impl Turn {
    fn words(&mut self, a: &mut Agent) {
        if let Some((mut kind, text, at)) = self.words.take() {
            if kind == "task" && sorted(&self.text).0 == "dictation" { kind = "dictation" }
            a.tape.words(self.said, at, kind, &text, &a.room);
        }
    }
    fn done(&mut self, d: Done) {
        if let Some(c) = self.calls.iter_mut().find(|c| c.call == d.call) {
            c.args = d.args;
            if c.result.is_empty() { (c.result, c.state) = (d.result, d.state) }
        }
    }
    fn save(mut self, a: &mut Agent) {
        self.calls.retain(|c| !c.args.is_empty());
        self.words(a);
        if !self.text.is_empty() || !self.calls.is_empty() {
            a.tape.turn(self.version, self.said, &self.text, &self.calls);
        }
    }
    fn describe(&self, pic: &Pic, windows: &[Window], view: View, d: &Desk, watchers: &[Watch], a: &Agent) -> String {
        let mut text = String::new();
        if let Some((kind, words, _)) = &self.words {
            text.push_str(&crate::tape::said_line(kind, words));
            text.push('\n');
        }
        let known = a.tape.recall(self.words.as_ref().map_or("", |w| &w.1));
        if !known.is_empty() { text.push_str(&format!("Your notes about this:\n{}\n", known.join("\n"))) }
        let here = pic.number(&pic.frame);
        let mut target = match (pic.window, here) { (Some(id), _) => format!("window {id}"), (_, Some(n)) => format!("the whole monitor {n}"), _ => "the whole screen".into() };
        if let Some(area) = view.1 { target = format!("area {area:?} of {target}") }
        if windows.iter().any(|w| pic.window == Some(w.id) && !w.visible) { target.push_str(", which the user does not see") }
        let mut user = "no window".to_string();
        let mut agent = user.clone();
        let list = windows.iter().map(|w| {
            if w.user { user = format!("window {}", w.id) }
            if w.agent { agent = format!("window {}", w.id) }
            let mut flags = vec![];
            if w.mine { flags.push("yours".into()) }
            if !w.visible { flags.push("not on the screen, the user does not see it".into()) }
            else if let Some(n) = pic.number(&w.rect) { flags.push(format!("on monitor {n}")) }
            let flags = if flags.is_empty() { String::new() } else { format!(" ({})", flags.join(", ")) };
            format!("{} {} {}{flags}", w.id, w.app, json!(w.title))
        }).collect::<Vec<_>>().join(", ");
        let (x,y) = d.hands.pointer();
        // Clamped into this picture it would seem to stand at its edge.
        let away = pic.screens.iter().position(|s| s.area.holds(x, y)).filter(|_| pic.window.is_none() && !pic.frame.holds(x, y));
        let (x,y) = pic.to_picture(x,y);
        let pointer = away.map_or(format!("at [{x}, {y}]"), |i| format!("on monitor {}", i + 1));
        if a.home { user = "your own window, where they talk to you".into() }
        text.push_str(&format!("The picture shows {target}.\n"));
        if here.is_some() {
            let list = pic.screens.iter().enumerate().map(|(i, s)| format!("{}{}", i + 1, if s.user { " (the user is there)" } else { "" })).collect::<Vec<_>>().join(", ");
            text.push_str(&format!("Monitors from left to right: {list}.\n"));
        }
        text.push_str(&format!("Windows: {list}.\nThe keyboard of the user is in {user}.\nYour keyboard is in {agent}. Your pointer is {pointer}.\n"));
        for (w, start, ..) in watchers {
            let target = target_of(w);
            let what = match w.what { WaitFor::Still => format!("{target} to be still"), WaitFor::Change => format!("{target} to change"),
                WaitFor::Thought => w.question.clone(), WaitFor::Sound => "what the computer plays".into(), _ => format!("{} s", w.seconds.unwrap_or(600)) };
            text.push_str(&format!("Waiting for: {what} ({} s so far).\n", start.elapsed().as_secs()));
        }
        let now = OffsetDateTime::now_local().unwrap_or_else(|_| OffsetDateTime::now_utc());
        format!("{text}Time: {:02}:{:02}.", now.hour(), now.minute())
    }
}

/// What a wait looks at, for the head.
fn target_of(w: &Wait) -> String {
    match (w.window, w.monitor) { (Some(id), _) => format!("window {id}"), (_, Some(n)) => format!("monitor {n}"), _ => "screen".into() }
}

/// Windows lists nameless windows only so that they can be hidden.
pub fn listed(w: &Window) -> bool { !cfg!(windows) || !w.title.is_empty() }

pub async fn picture(body: Rc<Body>, mut view: View, private: Vec<String>, cross: Option<(f64, f64)>) -> Option<(Pic, Vec<Window>, View)> {
    let mut frame = body.look(view.0).await;
    if matches!(frame, Err(Refused::Gone)) && view.0 != Look::Screen(None) {
        view = (Look::Screen(None), None);
        frame = body.look(view.0).await;
    }
    let frame = frame.ok()?;
    // The next picture of this task shows the same monitor, wherever the user goes.
    view.0 = frame.look;
    let mut screens = body.screens().await.unwrap_or_default();
    screens.sort_by(|a, b| (a.area.x, a.area.y).partial_cmp(&(b.area.x, b.area.y)).unwrap());
    // Without the list nothing could be hidden: then there is no picture at all.
    let mut windows = body.windows().await.ok()?;
    let seen: Vec<_> = windows.iter().filter(|w| listed(w)).cloned().collect();
    let private: Vec<_> = private.iter().map(|p| p.trim().to_lowercase()).filter(|p| !p.is_empty()).collect();
    // A window whose program is not known may be a hidden one.
    let hidden = |w: &Window| private.contains(&w.app.to_lowercase()) || w.app.is_empty() && !w.title.is_empty() && !private.is_empty();
    let masks: Vec<_> = windows.iter_mut().filter(|w| hidden(w))
        .map(|w| { w.title = "private".into(); if view.0 == Look::Window(w.id) { frame.area } else { w.rect } }).collect();
    windows.retain(listed);
    let mut pic = Pic::new(&frame, view.1, &masks, cross);
    (pic.windows, pic.screens) = (seen, screens);
    Some((pic, windows, view))
}

async fn watch(w: &Wait, look: Look, start: Instant, body: Rc<Body>) -> String {
    let limit = Duration::from_secs(w.seconds.unwrap_or(600) as u64);
    if w.what == WaitFor::Time {
        sleep(limit).await;
        return format!("{} s have passed.", start.elapsed().as_secs())
    }
    let mut target = target_of(w);
    target[..1].make_ascii_uppercase();
    let (mut seen, mut changed) = (Novelty::new(), None);
    let reason = loop {
        if start.elapsed() >= limit { break if w.what == WaitFor::Still { "still timed out" } else { "change timed out" } }
        let before = Instant::now();
        let Ok(frame) = body.look(look).await else { break "is gone" };
        if seen.feed(&frame, w.area) {
            if w.what == WaitFor::Change && changed.is_some() { break "changed" }
            changed = Some(Instant::now());
        } else if w.what == WaitFor::Still && changed.unwrap().elapsed().as_secs() >= 3 { break "has been still for 3 s" }
        sleep(Duration::from_millis(500).saturating_sub(before.elapsed()).min(limit.saturating_sub(start.elapsed()))).await;
    };
    format!("{target} {reason}, after {} s.", start.elapsed().as_secs())
}

pub async fn run(settings: Settings, room: Room, tx: Tx, mut rx: UnboundedReceiver<Event>) {
    let (done, mut results) = unbounded();
    let mut a = Agent { room: room.clone(), tx: tx.clone(), settings, done, tape: Tape::open(true),
        home: false, about: OnceCell::new(), desk: None, ears: None, head: None, needs: String::new(), old_key: None };
    a.complete().await;
    let (mut version, mut said) = (0u64, 0u64);
    let mut turn: Option<Turn> = None;
    let mut watchers: Vec<Watch> = vec![];
    let mut timers: HashMap<String, (Instant, Task)> = HashMap::new();
    let mut view = (Look::Screen(None), None); let (mut tries, mut failures) = (Tries::default(), 0);
    let (mut listening, mut locked) = (false, false);
    let (mut status, mut spent, mut awake) = (None, -1., false);
    let mut cooldown = Instant::now();
    // When the phrase that is being heard began. Only the overlay cares: the work never waits for the user to finish.
    let mut phrase = None::<u64>;
    let mut studying = None::<Task>;
    // A task that was interrupted by something that is not one.
    let mut unfinished = false;
    // The next turn of the same task starts in a moment.
    let mut going = false;
    // The agent's window did not come to rest, as in a game or a video: the next turns do not wait for that.
    let (mut restless, mut caught) = (false, false);
    // What a held turn has already answered, once its phrase is over.
    let mut held = VecDeque::new();
    loop {
        let event = if let Some(event) = held.pop_front() { event }
            else if let Ok(event) = rx.try_recv() { event }
            else { receive(&mut rx, &mut results).await };
        if let Event::Piece(v, _) | Event::End(v, _) = event && let Some(Turn { held: Some(waiting), .. }) = &mut turn {
            if v == version { waiting.push(event) }
            continue
        }
        let user_stop = matches!(event, Event::Ask(Ask::Stop | Ask::Clear) | Event::Body(BodyEvent::Stop | BodyEvent::Locked(true)));
        let (mut start, mut words, mut stop, mut failure) = (false, None, None, None);
        let mut likely = false;
        let ready = matches!(event, Event::Ask(Ask::Ready));
        let quit = matches!(event, Event::Ask(Ask::Quit) | Event::Body(BodyEvent::Lost));
        let clear = matches!(event, Event::Ask(Ask::Clear));
        let next = matches!(event, Event::Next(..));
        let desk = a.desk.as_ref();
        let h = a.head.clone();
        let now = OffsetDateTime::now_utc().unix_timestamp_nanos() as u64 / 1_000_000;
        match event {
            Event::Ask(Ask::CancelDownload) => setup::cancel_download(),
            Event::Ask(Ask::Hidden) => if let Some(d) = desk && !listening {
                // Without a word it would look like a crash.
                d.pen.say(&a.say(Word::Hidden), true);
            },
            Event::Ask(Ask::Open { what }) => setup::open(&what),
            Event::Erase(id, at) => if timers.get(&id).is_some_and(|t| t.0 == at) {
                timers.remove(&id);
                if let Some(d) = desk { d.pen.erase(&id) }
            },
            Event::Ask(Ask::Ready) => {
                crate::hello(&room, &a.settings);
                a.tape.notes(&room);
                a.tape.replay(&room);
            }
            Event::Ask(Ask::Check { what }) => crate::check(what, false, a.settings.lang, h, room.clone(), tx.clone()),
            Event::Ask(Ask::Fix { what }) => crate::check(what, true, a.settings.lang, h, room.clone(), tx.clone()),
            // A late answer about a key that was replaced says nothing about the one in use.
            Event::Checked(what, result, fix, asked) if what != "key" || asked.as_deref() == a.head.as_ref().map(|h| h.session()) => {
                if what == "key" {
                    a.needs = result.clone().err().unwrap_or_default();
                    // A key that does not work must not take away the one that did.
                    if let Some(old) = a.old_key.take() && result.is_err() {
                        let _ = a.settings.set("key", &json!(old));
                        let failed = a.head.take();
                        a.complete().await;
                        if let (Some(failed), Some(head)) = (failed, &a.head) { head.keep_spent(&failed) }
                    }
                }
                if fix && result.is_ok() { a.needs.clear(); a.complete().await; status = None }
                room.tell(Tell::Check { what, ok: result.is_ok(), text: result.err().unwrap_or_else(|| "Ready.".into()), progress: 1. });
            }
            Event::Ask(Ask::Study) => if let Some(head) = h {
                let known = a.tape.known();
                let (tx, lang) = (tx.clone(), json!(a.settings.lang).as_str().unwrap().to_owned());
                studying = Some(spawn(async move {
                    let out = tx.clone();
                    let r = study::run(head, &lang, &known, move |n| { let _ = out.unbounded_send(Event::Study(n)); }).await;
                    let _ = tx.unbounded_send(Event::Studied(r));
                }));
            } else { room.tell(Tell::Check { what: "study".into(), ok: false, text: a.say(Word::NoKey), progress: 1. }) },
            Event::Study(News::Doing(text)) => room.tell(Tell::Study { text }),
            Event::Study(News::Note(n)) => a.tape.note(n.replaces.as_deref().unwrap_or(""), &n.text, &n.when, &room),
            Event::Studied(result) => {
                studying = None;
                let text = match &result { Ok(()) => String::new(), Err(Ok(word)) => a.say(*word), Err(Err(e)) => format!("{} ({e})", a.say(Word::Offline)) };
                room.tell(Tell::Check { what: "study".into(), ok: result.is_ok(), text, progress: 1. });
            }
            Event::Ask(Ask::Note { old, new }) => {
                a.tape.note(&old, &new, &[], &room);
                // The running task still has the notes from before the change, so its past has to tell it.
                if a.about.get().is_some() {
                    a.tape.event(&match (&*old, &*new) {
                        ("", _) => format!("The user added a note for you: {}", json!(new)),
                        (_, "") => format!("The user removed your note: {}", json!(old)),
                        _ => format!("The user changed your note {} to {}", json!(old), json!(new)),
                    });
                }
            }
            Event::Ask(Ask::Set { name, value }) => {
                let key = a.settings.key.clone();
                let result = if name == "autostart" { body::autostart(value.as_bool()); Ok(()) } else { a.settings.set(&name, &value) };
                if name == "key" && result.is_ok() && !a.settings.key.is_empty() && a.settings.key != key {
                    // Two changes in a row go back to the last one that was not refused.
                    a.old_key = a.old_key.take().or((!key.is_empty()).then_some(key));
                }
                if let Err(e) = result { a.needs = e } else {
                    if name == "usd_per_hour" { spent = -1. }
                    let old = if name == "key" { a.head.take() } else { None };
                    if name == "key" { stop = Some("The key changed.") }
                    a.needs.clear();
                    a.complete().await; status = None;
                    if let (Some(old), Some(head)) = (old, &a.head) { head.keep_spent(&old) }
                    if name == "key" { crate::check("key".into(), false, a.settings.lang, a.head.clone(), room.clone(), tx.clone()) }
                }
                // Also after a refusal: the page already shows the new value.
                crate::hello(&room, &a.settings);
            }
            Event::Blind => a.needs = a.say(Word::Blind),
            Event::Body(BodyEvent::Locked(on)) => {
                locked = on;
                if on {
                    stop = Some("The screen is locked.");
                    listening = false;
                    if let Some(e) = &a.ears { let _ = e.listen(false); }
                }
            }
            Event::Body(BodyEvent::Lost) => {
                room.tell(Tell::State { state:"needs", text: a.say(Word::Lost) });
                room.show(true);
                stop = Some("The desktop was lost.");
            }
            Event::Ask(Ask::Quit) => stop = Some("Flamewake was turned off."),
            Event::Ask(Ask::Clear | Ask::Stop) | Event::Body(BodyEvent::Stop) => stop = Some("The user stopped it."),
            Event::Ask(Ask::Talk { on }) | Event::Body(BodyEvent::Talk(on)) => {
                // Nothing is heard behind a locked screen.
                let on = on && !locked;
                match a.ears.as_ref().ok_or_else(|| a.say(Word::NoEars)).and_then(|e| e.listen(on)) {
                    Ok(()) => {
                        listening = on;
                        if let Some(d) = desk {
                            if on { let _ = cover(&d.body, &d.pen).await; }
                            if on && turn.is_none() && !going && spent < a.settings.usd_per_hour {
                                let (tx, body, private) = (tx.clone(), d.body.clone(), a.settings.private.clone());
                                spawn(async move {
                                    if let Some((pic, ..)) = picture(body, (Look::Screen(None), None), private, None).await { let _ = tx.unbounded_send(Event::Ahead(pic)); }
                                }).detach();
                            }
                        }
                    }
                    Err(e) => a.needs = e,
                }
            }
            Event::Heard(Heard::Failed(e)) => { a.needs = format!("{} ({e})", a.say(Word::NoMic)); listening = false; a.ears = None; stop = Some("The microphone failed.") }
            // The microphone is gone, the models stay: the next press of the talk key opens one again.
            Event::Heard(Heard::Lost(e)) => {
                if let Some(ears) = &a.ears { let _ = ears.listen(false); }
                listening = false;
                let text = format!("{} ({e})", a.say(Word::NoMic));
                if let Some(d) = desk { d.pen.say(&text, true) }
                room.tell(Tell::Answer { said, text });
            }
            // The microphone closes, and what was said until now is still recognized.
            Event::Heard(Heard::Behind) => {
                if let Some(ears) = &a.ears { let _ = ears.listen(false); }
                listening = false;
                if let Some(d) = desk { d.pen.say(&a.say(Word::Behind), true) }
                room.tell(Tell::Behind);
            }
            Event::Heard(Heard::Silent) => {
                let text = a.say(Word::MicSilent);
                if let Some(d) = desk { d.pen.say(&text, true) }
                room.tell(Tell::Answer { said, text });
            }
            Event::Heard(Heard::Level(value)) => {
                if let Some(d) = desk { d.pen.level(value) }
                room.tell(Tell::Level { value });
            }
            // The head begins to think about it. Only when it has nothing else to do: running work goes on until the phrase is over.
            Event::Heard(Heard::Likely(text, stamp)) => {
                // A stop from now on also forgets the rest of this phrase, even when no draft of it was shown.
                let at = *phrase.get_or_insert(now);
                let idle = !going && turn.as_ref().is_none_or(|t| t.held.is_some());
                likely = idle && !a.ears.as_ref().is_some_and(|e| e.forgotten(stamp))
                    && !turn.as_ref().is_some_and(|t| t.words.as_ref().is_some_and(|w| w.1 == text));
                if likely { words = Some(("task", text, at)) }
            }
            Event::Heard(heard) => {
                let done = matches!(heard, Heard::Final(..));
                let (firm, loose, stamp) = match heard {
                    Heard::Final(text, stamp) => (text, String::new(), stamp), Heard::Partial { firm, loose, stamp } => (firm, loose, stamp), _ => unreachable!(),
                };
                // Said before a stop: shown as it was heard, but no work comes of it.
                let discard = a.ears.as_ref().is_some_and(|e| e.forgotten(stamp));
                let text = format!("{firm}{loose}");
                if let Some(d) = desk {
                    d.pen.heard(&firm, &loose, done);
                    if phrase.is_none() && !done && !discard { d.pen.wake() }
                }
                room.tell(Tell::Heard { firm, loose, done });
                // Over with the words the head already thinks about: what it has answered is done now. Any other words, and it was too early.
                let mut known = false;
                if let Some(mut t) = turn.take_if(|t| t.held.is_some()) {
                    known = done && !discard && t.words.as_ref().is_some_and(|w| w.1 == text);
                    if known { held.extend(t.held.take().unwrap()); turn = Some(t) } else { version += 1 }
                }
                if done {
                    if !discard && !text.is_empty() && !known { words = Some(("task", text, phrase.unwrap_or(now))) }
                    phrase = None;
                } else if text.is_empty() { phrase = None } else if !discard { phrase.get_or_insert(now); }
            }
            Event::Ask(Ask::Say { text }) => words = Some(("typed", text, now)),
            Event::Watched(id, result) => if let Some(i) = watchers.iter().position(|w| w.1 == id) {
                let (w, _, _, look) = watchers.remove(i);
                if matches!(w.what, WaitFor::Still | WaitFor::Change) && (w.window.is_some() || w.monitor.is_some()) { view = (look, None) }
                match result { Ok(text) => { a.tape.event(&text); start = true } Err(e) => failure = Some(e) }
            },
            Event::Home(v) if v == version && turn.is_none() => if let Some(d) = desk { d.pen.home() },
            Event::Next(v, calm, done) if v == version => {
                if let Some(done) = done { tries.add(done) }
                caught = !calm && !restless;
                restless = !calm;
                start = true;
            }
            Event::Done(d) if d.version == version => if let Some(t) = &mut turn { t.done(d) },
            // The first words will come at this screen: the model reads everything in front of them now.
            Event::Ahead(pic) => if let Some(head) = h && desk.is_some() && turn.is_none() && !going && !locked {
                let url = pic.url();
                let messages = a.messages(Some(&url), "The user", true);
                spawn(async move { head.read_ahead(&messages).await }).detach();
            },
            Event::Picture(v, None) if v == version => { a.needs = a.say(Word::Dark); stop = Some("The picture was unavailable.") },
            Event::Picture(v, Some((pic, windows, actual))) if v == version => {
                let (d,t,head) = (desk.unwrap(), turn.as_mut().unwrap(), h.unwrap());
                view = actual;
                let stuck = tries.stuck();
                if stuck && !tries.think() {
                    let text = a.say(Word::Stuck);
                    d.pen.say(&text, true);
                    room.tell(Tell::Answer { said, text });
                    stop = Some("The screen did not change.");
                } else if stuck {
                    // Fast turns got nowhere: one slow thought leaves a plan, then the fast ones go on with it.
                    let question = format!("{}\n\n{}", t.describe(&pic, &windows, view, d, &watchers, &a), include_str!("../prompts/stuck.md"));
                    let thought = a.thought(&pic, &question);
                    let (id, tx) = (Instant::now(), tx.clone());
                    let wait = Wait { call: 0, what: WaitFor::Thought, window: None, monitor: None, area: None, seconds: None,
                        question: "your own thought about another way, because your last calls did not bring the task further".into(), seen: String::new() };
                    watchers.push((wait, id, spawn(async move {
                        let r = thought.await.map(|plan| format!("Your last calls did not bring the task further, so you stopped and thought: {plan}"));
                        let _ = tx.unbounded_send(Event::Watched(id, r));
                    }), view.0));
                    turn = None;
                } else {
                    a.home = windows.iter().any(|w| w.user && w.own());
                    d.hands.home(a.home);
                    let mut text = t.describe(&pic, &windows, view, d, &watchers, &a);
                    if std::mem::take(&mut caught) { text.push_str("\nYour window was still changing when this picture was taken.") }
                    let url = pic.url();
                    let messages = a.messages(Some(&url), &text, t.words.is_some());
                    t.focus = windows.iter().find(|w| w.agent).map(|w| w.rect);
                    t.pic = Some(Rc::new(pic));
                    let tx = tx.clone();
                    t.task = Some(spawn(async move {
                        let r = head.think(&messages, &mut |p| { let _ = tx.unbounded_send(Event::Piece(v,p)); }).await;
                        let _ = tx.unbounded_send(Event::End(v,r));
                    }));
                }
            }
            Event::Piece(v, Out::Text(text)) if v == version => {
                let t = turn.as_mut().unwrap();
                t.text.push_str(&text);
                // It is read while it is still being written.
                if !a.home && let ("answer", reply) = sorted(&t.text) && !reply.is_empty() && let Some(d) = desk { d.pen.say(reply, false) }
            }
            Event::Piece(v, Out::Again) if v == version => turn.as_mut().unwrap().text.clear(),
            Event::Piece(v, Out::Part(part)) if v == version && sorted(&turn.as_ref().unwrap().text).0 != "aside" => {
                let t = turn.as_mut().unwrap();
                t.words(&mut a);
                let (pic,d) = (t.pic.as_ref().unwrap(), a.desk.as_ref().unwrap());
                let (call, name, args, result) = match part {
                    Part::Open { call, dictate, .. } => {
                        if !t.hand {
                            let r = t.focus.unwrap_or(pic.area);
                            d.pen.lean(r.x + r.w / 2., r.y + r.h / 2.);
                        }
                        // The user sees what they dictate at their own cursor. Written anywhere else, the head has to look.
                        t.hand = true; t.again |= !dictate || a.home;
                        d.hands.push(v, part, pic.clone());
                        (call, if dictate { "dictate" } else { "hand" }, String::new(), String::new())
                    }
                    Part::Step(_) | Part::Close { .. } => {
                        d.hands.push(v, part, pic.clone());
                        continue
                    }
                    Part::Bash { call, .. } => (call, "bad", "{}".into(), "error: unknown tool".into()),
                    Part::Bad { call, why } => {
                        t.again = true;
                        if let Some(c) = t.calls.iter_mut().find(|c| c.call == call) {
                            (c.result, c.state) = (format!("error: {why}"), "failed");
                            d.hands.push(v, Part::Bad { call, why }, pic.clone());
                            continue
                        }
                        d.hands.push(v, Part::Bad { call, why: why.clone() }, pic.clone());
                        (call, "bad", "{}".into(), format!("error: {why}"))
                    }
                    Part::Show(s) => {
                        let points: Vec<_> = s.points.iter().map(|&(x,y)| pic.to_desktop(x,y)).collect();
                        timers.remove(&s.id);
                        if s.kind == ShowKind::Erase { d.pen.erase(&s.id) } else {
                            if !(a.home && s.kind == ShowKind::Text && points.is_empty()) { d.pen.show(&s.id, s.kind, &points, &s.text) }
                            if s.kind == ShowKind::Text && !s.text.is_empty() {
                                a.tape.answer(said, &s.text, &room);
                            }
                            if s.seconds > 0 {
                                let (tx,id,at) = (tx.clone(), s.id.clone(), Instant::now());
                                timers.insert(s.id.clone(), (at, spawn(async move {
                                    sleep(Duration::from_secs(s.seconds as u64)).await;
                                    let _ = tx.unbounded_send(Event::Erase(id, at));
                                })));
                            }
                        }
                        (s.call, "show", json!({"id":s.id,"kind":format!("{:?}",s.kind).to_lowercase(),"points":s.points,"text":s.text,"seconds":s.seconds}).to_string(), "shown".into())
                    }
                    Part::Note(n) => {
                        a.tape.note(n.replaces.as_deref().unwrap_or(""), &n.text, &n.when, &room);
                        (n.call, "note", json!({"text":n.text,"replaces":n.replaces,"when":n.when}).to_string(), "saved".into())
                    }
                    Part::Wait(w) => {
                        let args = json!({"for":format!("{:?}",w.what).to_lowercase(),"window":w.window,"monitor":w.monitor,"area":w.area,"seconds":w.seconds,"question":w.question,"seen":w.seen}).to_string();
                        let call = w.call;
                        let screen = w.monitor.map_or(pic.screen(), |n| pic.screens.get(n.wrapping_sub(1))).map(|s| s.id);
                        let look = w.window.map_or(Look::Screen(screen), Look::Window);
                        let result = if w.monitor.is_some() && screen.is_none() {
                            t.again = true;
                            "error: there is no monitor with this number"
                        } else if w.what == WaitFor::Look {
                            view = (look, w.area);
                            t.again = true;
                            "the next picture shows it"
                        } else {
                            watchers.retain(|(old,..)| (old.what,old.window,old.monitor) != (w.what,w.window,w.monitor));
                            let (id,tx,body,wait) = (Instant::now(),tx.clone(),d.body.clone(),w.clone());
                            let thought = (w.what == WaitFor::Thought).then(|| a.thought(pic, &w.question));
                            let reader = (w.what == WaitFor::Sound).then(|| a.ears.as_ref().map(|e| e.reader()));
                            watchers.push((w,id,spawn(async move {
                                let r = if let Some(reader) = reader {
                                    let heard = match reader {
                                        Some(reader) => listen::hear(reader, Duration::from_secs(wait.seconds.unwrap_or(60) as u64)).await,
                                        None => Err("speech recognition is not set up".into()),
                                    };
                                    Ok(heard.unwrap_or_else(|e| format!("You could not listen to the computer: {e}.")))
                                } else if let Some(thought) = thought {
                                    thought.await.map(|answer| format!("Your thought about \"{}\": {answer}", wait.question))
                                } else { Ok(watch(&wait,look,id,body).await) };
                                let _ = tx.unbounded_send(Event::Watched(id,r));
                            }),look));
                            "waiting, you will get a picture when it is over"
                        };
                        (call, "wait", args, result.into())
                    }
                };
                t.calls.push(Call { call, name, args, result, state: "" });
            }
            Event::End(v, r) if v == version => {
                turn.as_mut().unwrap().task = None;
                if let Err(e) = r { failure = Some(e) } else { failures = 0 }
            }
            _ => {}
        }
        let hour = a.head.as_ref().map_or(0., |h| h.spent());
        let limit = a.settings.usd_per_hour;
        if ready || hour != spent { room.tell(Tell::Spent { hour, limit }); spent = hour }
        if stop.is_none() && hour >= limit && (turn.is_some() || going || !watchers.is_empty()) { stop = Some("The spending limit was reached.") }
        if let Some(e) = failure {
            failures += 1;
            let refused = e.refused;
            let e = if let Some(word) = refused { a.say(word) } else { format!("{} ({e})", a.say(Word::Offline)) };
            if failures >= 2 || refused.is_some() { a.needs = e.clone() }
            if let Some(d) = &a.desk { d.pen.say(&e, true) }
            room.tell(Tell::Answer { said, text:e });
            cooldown = Instant::now() + Duration::from_secs(5);
            stop = Some("The request failed.");
        }
        let desk = a.desk.as_ref();
        start = (start || words.is_some()) && !locked && stop.is_none() && hour < limit && desk.is_some() && a.head.is_some();
        if !start && !likely && let Some((kind, text, at)) = &words {
            a.tape.words(*at, *at, kind, text, &room);
        }
        if start || stop.is_some() {
            version += 1;
            going = false;
            if let Some(t) = &mut turn { t.task = None }
            if let Some(d) = desk {
                if next && start { d.hands.next(version) } else {
                    d.hands.version(version, stop.unwrap_or(if words.is_some() { "the user spoke" } else { "a wait ended" }));
                    d.hands.flush().await;
                    while let Ok(done) = results.try_recv() { if let Some(t) = &mut turn { t.done(done) } }
                }
            }
            if let Some(t) = turn.take() && t.held.is_none() {
                // Words that nothing was done about yet are work too.
                let (sort, reply) = sorted(&t.text);
                unfinished |= t.again || t.words.is_some() && sort != "aside";
                // What was written of an answer can still be read, and then goes away.
                if sort == "answer" && !reply.is_empty() && !a.home && let Some(d) = &a.desk { d.pen.say(reply, true) }
                t.save(&mut a)
            }
            if stop.is_some() { unfinished = false }
            if quit {
                a.tape.end();
                setup::cancel_download();
                // The drawing thread uses the graphics driver, which the end of the process unloads.
                if let Some(d) = &a.desk { d.pen.end() }
                return
            }
            if stop.is_some() {
                watchers.clear();
                if user_stop {
                    // The key is up: what is still being recognized was said before the stop.
                    if (!listening || phrase.is_some()) && let Some(e) = &a.ears { e.forget() }
                    phrase = None; timers.clear();
                    if let Some(d) = &a.desk { d.pen.snuff() }
                    if studying.take().is_some() { let _ = tx.unbounded_send(Event::Studied(Ok(()))); }
                    if clear { a.tape.end(); a.tape = Tape::open(false); view = (Look::Screen(None),None) }
                    else if !locked { a.tape.event("The user pressed stop. Do not continue until asked.") }
                }
            } else {
                let d = a.desk.as_ref().unwrap();
                if let Some((_,_,at)) = &words && said != *at {
                    said = *at;
                    view = (Look::Screen(None), None);
                    let _ = cover(&d.body, &d.pen).await;
                }
                if words.is_some() { tries = Tries::default(); if a.tape.refresh() { a.tape.notes(&room) } }
                d.hands.said(said);
                if failures > 0 { a.needs.clear() }
                let (tx,body,private) = (tx.clone(),d.body.clone(),a.settings.private.clone());
                let task = spawn(async move {
                    if cooldown > Instant::now() { sleep(cooldown - Instant::now()).await }
                    let _ = tx.unbounded_send(Event::Picture(version, picture(body,view,private,None).await));
                });
                turn = Some(Turn { version, said, words, pic:None, focus:None, text:String::new(), calls:vec![],
                    task:Some(task), again:false, hand:false, held:likely.then(Vec::new) });
            }
        } else if turn.as_ref().is_some_and(|t| t.task.is_none() && t.calls.iter().all(|c| !c.args.is_empty())) {
            let mut t = turn.take().unwrap();
            let (sort, reply) = sorted(&t.text);
            let aside = sort == "aside" || sort == "dictation";
            if !aside { unfinished = t.again }
            // An answer in plain words instead of a call must reach the user too.
            let spoken = sort == "answer" || sort.is_empty() && !t.again;
            let shown = t.calls.iter().any(|c| c.name == "show");
            let reply = reply.to_string();
            if !a.home && !reply.is_empty() && (spoken && !shown || sort == "answer") && let Some(d) = &a.desk { d.pen.say(&reply, true) }
            if spoken && !shown && !reply.is_empty() {
                t.words(&mut a);
                a.tape.answer(said, &reply, &room);
            }
            let again = t.again || unfinished;
            going = again;
            let steps = Try::steps(&t.calls);
            t.save(&mut a);
            if a.head.as_ref().unwrap().prompt_tokens() > 40000 { a.tape.shrink() }
            let (tx, body) = (tx.clone(), a.desk.as_ref().unwrap().body.clone());
            let limit = Duration::from_millis(if restless { 120 } else { 500 });
            spawn(async move {
                let next = if again {
                    let (calm, after) = settled(&body, Duration::from_millis(60), limit, false, || true).await;
                    Event::Next(version, calm, steps.map(|steps| Try { steps, after }))
                }
                    else { sleep(Duration::from_secs(2)).await; Event::Home(version) };
                let _ = tx.unbounded_send(next);
            }).detach();
        }
        let busy = turn.is_some() || going || !watchers.is_empty();
        if !busy { a.about.take(); }
        if busy != awake { if let Some(d) = &a.desk { d.body.awake(busy) } awake = busy }
        let current = if let Some(why) = &a.settings.unread { Status::Needs(format!("{} ({why})", a.say(Word::NoSettings))) }
            else if a.head.is_none() { Status::Needs(a.say(Word::NoKey)) }
            else if hour >= limit { Status::Needs(a.say(Word::Limit)) }
            else if !a.needs.is_empty() { Status::Needs(a.needs.clone()) }
            else if turn.as_ref().is_some_and(|t| t.calls.iter().any(|c| c.args.is_empty())) { Status::Working }
            else if turn.is_some() || going || watchers.iter().any(|w| w.0.what == WaitFor::Thought) { Status::Thinking } else if listening || phrase.is_some() { Status::Listening }
            else if busy { Status::Waiting } else { Status::Off };
        if ready || status.as_ref() != Some(&current) {
            if let Some(d) = &a.desk { d.pen.status(if a.head.is_some() { current.clone() } else { Status::Off }) }
            crate::tell_state(&room, &current);
            status = Some(current);
        }
    }
}

async fn receive(rx: &mut UnboundedReceiver<Event>, results: &mut UnboundedReceiver<Done>) -> Event {
    match select(rx.next(), results.next()).await {
        Either::Left((e,_)) => e.unwrap(), Either::Right((d,_)) => Event::Done(d.unwrap()),
    }
}

#[test]
fn the_first_word_sorts() {
    for (text, sort, rest) in [
        ("aside:", "aside", ""), ("Aside:", "aside", ""), ("**aside:**", "aside", ""), ("**Aside**:\n", "aside", ""), ("`DICTATION:`", "dictation", ""),
        ("task: Открываю", "task", "Открываю"), ("**Answer:** It is **ready**", "answer", "It is **ready**"), ("done.", "done", "."), ("**Done.**", "done", ".**"),
        ("Done. The file is saved.", "", ""),
        // A word that is still arriving, or only begins like a sort.
        ("**asi", "", ""), ("Tas", "", ""), ("answers are here", "", ""), ("Ответ", "", ""),
    ] {
        let (got, after) = sorted(text);
        assert_eq!(got, sort, "{text}");
        if !sort.is_empty() { assert_eq!(after, rest, "{text}") }
    }
}
