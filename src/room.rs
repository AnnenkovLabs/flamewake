//! The window, and the first process thread: system event loop, web view, one running copy of the program.
//! Messages: docs/ROOM.md.

use futures_channel::mpsc::UnboundedReceiver;
use serde::{Deserialize, Serialize};
use std::{
    io::{Read, Seek, Write},
    net::{Ipv4Addr, TcpListener, TcpStream},
    thread,
    time::Duration,
};
use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy},
    window::WindowBuilder,
};

/// Core to page.
#[derive(Clone, Debug, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Tell {
    Hello { system: &'static str, version: &'static str, settings: serde_json::Value, mics: Vec<String>, needs: Vec<&'static str> },
    State { state: &'static str, text: String },
    Level { value: f32 },
    Heard { firm: String, loose: String, done: bool },
    /// Recognition cannot keep up, the microphone was closed.
    Behind,
    Said { id: u64, text: String, kind: &'static str, at: u64 },
    Act { said: u64, id: String, text: String, state: &'static str, why: String },
    Answer { said: u64, text: String },
    Fuse { text: String, left: f32, total: f32 },
    Notes { items: Vec<String> },
    Spent { hour: f64, limit: f64 },
    Check { what: String, ok: bool, text: String, progress: f32 },
    Study { text: String },
}

/// Page to core.
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Ask {
    Ready,
    Say { text: String },
    Talk { on: bool },
    Stop,
    Clear,
    Note { old: String, new: String },
    Set { name: String, value: serde_json::Value },
    Check { what: String },
    Fix { what: String },
    CancelDownload,
    Study,
    Open { what: String },
    Quit,
    /// From the window itself, not from the page: it was hidden.
    #[serde(skip)]
    Hidden,
}

impl Ask {
    fn valid(&self) -> bool {
        let need = |what: &str| matches!(what, "key" | "ears" | "plugin" | "accessibility" | "screen" | "microphone");
        match self {
            Self::Say { text } => (1..=8000).contains(&text.encode_utf16().count()),
            Self::Set { name, .. } => matches!(name.as_str(), "key" | "lang" | "usd_per_hour" | "private" | "terms" | "talk_key" | "mic" | "calm" | "autostart" | "met"),
            Self::Check { what } => what == "all" || need(what),
            Self::Fix { what } => need(what),
            _ => true,
        }
    }
}

enum Message {
    Tell(Tell),
    Show(bool),
    Ready,
    Drag,
    Minimize,
    End,
}

/// Sends to the page from any thread. Level and Heard are dropped while the window is hidden.
#[derive(Clone)]
pub struct Room(EventLoopProxy<Message>);

impl Room {
    pub fn tell(&self, what: Tell) {
        let _ = self.0.send_event(Message::Tell(what));
    }
    pub fn show(&self, on: bool) {
        let _ = self.0.send_event(Message::Show(on));
    }
    /// Ends the event loop and the process.
    pub fn end(&self) {
        let _ = self.0.send_event(Message::End);
    }
}

fn instance() -> (TcpListener, String) {
    let mut options = std::fs::File::options();
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.read(true).write(true).create(true)
        .open(crate::settings::data().join("running")).unwrap();
    file.lock().unwrap();
    #[cfg(unix)]
    file.set_permissions(std::os::unix::fs::PermissionsExt::from_mode(0o600)).unwrap();
    let mut old = String::new();
    file.read_to_string(&mut old).unwrap();
    if let Some((port, token)) = old.trim().split_once(' ')
        && let Ok(port) = port.parse::<u16>()
        && let Ok(mut stream) = TcpStream::connect((Ipv4Addr::LOCALHOST, port))
    {
        let _ = stream.set_read_timeout(Some(Duration::from_secs(1)));
        let mut reply = [0; 2];
        if writeln!(stream, "{token} show").is_ok()
            && stream.read_exact(&mut reply).is_ok() && reply == *b"ok"
        {
            std::process::exit(0);
        }
    }
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let token = format!("{:032x}", rand::random::<u128>());
    file.rewind().unwrap();
    file.set_len(0).unwrap();
    writeln!(file, "{} {token}", listener.local_addr().unwrap().port()).unwrap();
    (listener, token)
}

/// Runs the window on the calling thread, which must be the first one, and `soul` on another. Never returns.
/// When another copy is already running, tells it to show its window and exits.
/// `open`: show the window at once.
pub fn run(mut open: bool, soul: impl FnOnce(Room, UnboundedReceiver<Ask>) + Send + 'static) -> ! {
    let (listener, token) = instance();
    #[cfg(target_os = "linux")]
    glib::set_prgname(Some("flamewake"));
    let events = EventLoopBuilder::<Message>::with_user_event().build();
    let room = Room(events.create_proxy());
    thread::spawn(move || {
        let show = format!("{token} show\n");
        let mut buf = vec![0; show.len()];
        for mut stream in listener.incoming().flatten() {
            let _ = stream.set_read_timeout(Some(Duration::from_secs(1)));
            if stream.read_exact(&mut buf).is_ok() && buf == show.as_bytes() {
                room.show(true);
                let _ = stream.write_all(b"ok");
            }
        }
    });

    let background = (0x0B, 0x07, 0x06, 255);
    let window = WindowBuilder::new()
        .with_title("Flamewake")
        .with_inner_size(LogicalSize::new(980, 680))
        .with_min_inner_size(LogicalSize::new(480, 320))
        .with_decorations(false)
        .with_background_color(background)
        .with_visible(false)
        .build(&events).unwrap();

    let proxy = events.create_proxy();
    let (asks, receiver) = futures_channel::mpsc::unbounded();
    let hidden = asks.clone();
    const URL: &str = "flamewake://localhost/";
    let builder = wry::WebViewBuilder::new()
        .with_background_color(background)
        .with_devtools(cfg!(debug_assertions))
        .with_navigation_handler(|url| {
            url == if cfg!(windows) { "http://flamewake.localhost/" } else { URL }
        })
        .with_new_window_req_handler(|_, _| wry::NewWindowResponse::Deny)
        .with_custom_protocol("flamewake".into(), |_, request| {
            let response = wry::http::Response::builder();
            let (mime, bytes): (_, &[u8]) = match request.uri().path() {
                "/" => ("text/html", include_bytes!("../ui/dist/index.html")),
                "/assets/app.js" => ("text/javascript", include_bytes!("../ui/dist/assets/app.js")),
                "/assets/app.css" => ("text/css", include_bytes!("../ui/dist/assets/app.css")),
                _ => return response.status(404).body(Vec::new().into()).unwrap(),
            };
            response.header("content-type", mime).body(bytes.into()).unwrap()
        })
        .with_ipc_handler(move |request| {
            let Ok(data) = serde_json::from_str::<serde_json::Value>(request.body()) else { return };
            if data["type"] == "window" {
                let _ = proxy.send_event(match data["do"].as_str() {
                    Some("drag") => Message::Drag,
                    Some("hide") => Message::Show(false),
                    Some("minimize") => Message::Minimize,
                    _ => return,
                });
            } else if let Ok(ask) = serde_json::from_value::<Ask>(data) && ask.valid() {
                if matches!(ask, Ask::Ready) {
                    let _ = proxy.send_event(Message::Ready);
                }
                let _ = asks.unbounded_send(ask);
            }
        })
        .with_url(URL);
    #[cfg(target_os = "linux")]
    let view = {
        use tao::platform::unix::WindowExtUnix;
        use wry::WebViewBuilderExtUnix;
        builder.build_gtk(window.default_vbox().unwrap()).unwrap()
    };
    #[cfg(not(target_os = "linux"))]
    let view = builder.build(&window).unwrap();

    let room = Room(events.create_proxy());
    thread::spawn(move || {
        // Without the soul the window would be a dead shell.
        let end = room.clone();
        if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| soul(room, receiver))).is_err() {
            std::process::exit(1);
        }
        end.end();
    });
    let mut ready = false;
    let mut script = String::new();
    events.run(move |event, _, control| {
        *control = ControlFlow::Wait;
        let message = match event {
            Event::UserEvent(message) => message,
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => Message::Show(false),
            // A click in the Dock.
            Event::Reopen { .. } => Message::Show(true),
            Event::MainEventsCleared if ready && !script.is_empty() => {
                let _ = view.evaluate_script(&script);
                script.clear();
                return;
            }
            _ => return,
        };
        match message {
            Message::Ready => ready = true,
            Message::Show(on) => open = on,
            Message::Tell(what) => {
                if matches!(what, Tell::Level { .. } | Tell::Heard { .. })
                    && (!ready || !open || window.is_minimized())
                {
                    return;
                }
                let json = serde_json::to_string(&what).unwrap()
                    .replace('\u{2028}', "\\u2028").replace('\u{2029}', "\\u2029");
                script.push_str("window.flamewake(");
                script.push_str(&json);
                script.push_str(");");
                return;
            }
            Message::Drag => {
                let _ = window.drag_window();
                return;
            }
            Message::Minimize => return window.set_minimized(true),
            Message::End => {
                *control = ControlFlow::Exit;
                return;
            }
        }
        if ready {
            if !open && window.is_visible() { let _ = hidden.unbounded_send(Ask::Hidden); }
            window.set_visible(open);
            if open {
                window.set_minimized(false);
                window.set_focus();
            }
        }
    });
}
