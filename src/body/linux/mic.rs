//! The microphone and what the computer plays, through PipeWire: 16 kHz mono f32 on a thread of its own.

use pipewire as pw;
use pw::{properties::properties, spa};
use pw::metadata::Metadata;
use pw::types::ObjectType;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::{Arc, Mutex, mpsc};
use std::thread::JoinHandle;

const RATE: u32 = 16_000;
/// 20 ms.
const QUANTUM: u32 = RATE / 50;
/// The microphone without what the computer itself plays: a video would talk to the agent and interrupt its work.
const QUIET: &str = "flamewake-quiet-mic";

pub struct Mic {
    stop: pw::channel::Sender<()>,
    thread: Option<JoinHandle<()>>,
}

/// An audio source of PipeWire: the node's name is what a stream connects to.
struct Source {
    node: String,
    description: String,
}

#[derive(serde::Deserialize)]
struct DefaultName {
    name: String,
}

/// Real microphones and other sources, no monitors of outputs (those are ports of sinks). The default is first.
fn sources() -> Result<Vec<Source>, String> {
    let e = |e: pw::Error| e.to_string();
    pw::init();
    let mainloop = pw::main_loop::MainLoopRc::new(None).map_err(e)?;
    let context = pw::context::ContextRc::new(&mainloop, None).map_err(e)?;
    let core = context.connect_rc(None).map_err(e)?;
    let registry = core.get_registry_rc().map_err(e)?;
    let found = Rc::new(RefCell::new(Vec::<Source>::new()));
    let default = Rc::new(RefCell::new(None::<String>));
    let metadata = Rc::new(RefCell::new(Vec::new()));
    let (found_in, default_in, metadata_in, registry_in) = (found.clone(), default.clone(), metadata.clone(), registry.downgrade());
    let _global = registry
        .add_listener_local()
        .global(move |object| {
            let Some(props) = object.props else { return };
            match object.type_ {
                ObjectType::Node if props.get("media.class") == Some("Audio/Source") && props.get("node.name") != Some(QUIET) => {
                    let node = props.get("node.name").unwrap_or_default().to_string();
                    let description = props.get("node.description").or(props.get("node.nick")).unwrap_or(&node).to_string();
                    found_in.borrow_mut().push(Source { node, description });
                }
                ObjectType::Metadata if props.get("metadata.name") == Some("default") => {
                    let Some(registry) = registry_in.upgrade() else { return };
                    let Ok(meta) = registry.bind::<Metadata, _>(object) else { return };
                    let default = default_in.clone();
                    let listener = meta
                        .add_listener_local()
                        .property(move |_, key, _, value| {
                            if key == Some("default.audio.source") {
                                *default.borrow_mut() = value.and_then(|v| sonic_rs::from_str::<DefaultName>(v).ok()).map(|d| d.name);
                            }
                            0
                        })
                        .register();
                    metadata_in.borrow_mut().push((meta, listener));
                }
                _ => {}
            }
        })
        .register();
    // The first answer brings the objects, the second one the properties of the metadata that was bound meanwhile.
    let rounds = Rc::new(Cell::new(0));
    let pending = Rc::new(Cell::new(core.sync(0).map_err(e)?));
    let (rounds_in, pending_in, looper, core_in) = (rounds.clone(), pending.clone(), mainloop.clone(), core.clone());
    let _done = core
        .add_listener_local()
        .done(move |id, seq| {
            if id != pw::core::PW_ID_CORE || seq != pending_in.get() {
                return;
            }
            rounds_in.set(rounds_in.get() + 1);
            match (rounds_in.get(), core_in.sync(0)) {
                (1, Ok(next)) => pending_in.set(next),
                _ => looper.quit(),
            }
        })
        .register();
    mainloop.run();
    let mut found = found.take();
    if let Some(name) = default.take() {
        found.sort_by_key(|s| s.node != name);
    }
    Ok(found)
}

/// Puts the canceller of PipeWire between the microphone and our stream. It ends with the context.
/// False when this PipeWire comes without it: then the microphone is heard as it is.
fn quiet(context: &pw::context::ContextRc, device: Option<&str>) -> bool {
    let target = device.map(|d| format!("target.object = {}", serde_json::json!(d))).unwrap_or_default();
    // Its gain would turn the faint rest of a video into words again.
    let args = format!(r#"{{ monitor.mode = true audio.channels = 1 audio.position = [ MONO ] aec.args = {{ webrtc.gain_control = false }}
        capture.props = {{ node.name = "flamewake-mic-in" {target} }} sink.props = {{ node.name = "flamewake-played" }}
        source.props = {{ node.name = "{QUIET}" node.description = "Flamewake" }} }}"#);
    let Ok(args) = std::ffi::CString::new(args) else { return false };
    // SAFETY: the context is alive and both strings end with a zero. The module belongs to the context.
    unsafe { !pw::sys::pw_context_load_module(context.as_raw_ptr(), c"libpipewire-module-echo-cancel".as_ptr(), args.as_ptr(), std::ptr::null_mut()).is_null() }
}

/// What a stream listens to.
#[derive(Clone, Copy, PartialEq)]
enum Input<'a> {
    /// The microphone behind the canceller of what the computer plays.
    Quiet(Option<&'a str>),
    Mic(Option<&'a str>),
    /// All that goes to the default speaker.
    Speaker,
}

/// What the computer plays, until it is dropped.
pub struct Sound(#[allow(dead_code)] Mic);

impl Sound {
    pub fn open(on_audio: impl FnMut(&[f32]) + Send + 'static) -> Result<Self, String> {
        let on_audio = Arc::new(Mutex::new(on_audio));
        Mic::start(move |quit, ready| run(Input::Speaker, on_audio, quit, ready).map(drop)).map(Sound).map_err(|e| format!("Cannot hear the computer: {e}"))
    }
}

impl Mic {
    /// Runs a stream on a thread of its own and waits until it stands.
    fn start(stream: impl FnOnce(pw::channel::Receiver<()>, &mpsc::Sender<Result<(), String>>) -> Result<(), String> + Send + 'static) -> Result<Self, String> {
        let (stop, quit) = pw::channel::channel::<()>();
        let (ready_tx, ready_rx) = mpsc::channel();
        let thread = std::thread::spawn(move || if let Err(e) = stream(quit, &ready_tx) { let _ = ready_tx.send(Err(e)); });
        ready_rx.recv().map_err(|_| "the audio thread died.")??;
        Ok(Mic { stop, thread: Some(thread) })
    }

    /// Names of all microphones, the system default first.
    pub fn list() -> Vec<String> {
        sources().map(|s| s.into_iter().map(|s| s.description).collect()).unwrap_or_default()
    }

    /// `name` is one of `list`, None is the system default.
    /// PipeWire moves the stream to another source when its own is unplugged, so nothing is ever lost here.
    pub fn open(name: Option<&str>, on_audio: impl FnMut(&[f32]) + Send + 'static, _: impl FnOnce(String) + Send + 'static) -> Result<Self, String> {
        let sources = sources().map_err(|e| format!("Cannot reach the audio system: {e}"))?;
        let source = match name {
            Some(wanted) => Some(sources.iter().find(|s| s.description == wanted).ok_or_else(|| format!("There is no microphone called {wanted}."))?),
            None => sources.first(),
        };
        let device = name.and_then(|_| source).map(|s| s.node.clone());
        let on_audio = Arc::new(Mutex::new(on_audio));
        Self::start(move |quit, ready| match run(Input::Quiet(device.as_deref()), on_audio.clone(), quit, ready)? {
            Some(quit) => run(Input::Mic(device.as_deref()), on_audio, quit, ready).map(drop),
            None => Ok(()),
        }).map_err(|e| format!("Cannot open the microphone: {e}"))
    }
}

impl Drop for Mic {
    fn drop(&mut self) {
        let _ = self.stop.send(());
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

/// Gives `quit` back when the canceller was deaf: without a working speaker to compare with it delivers nothing but zeros.
fn run(
    from: Input,
    on_audio: Arc<Mutex<impl FnMut(&[f32]) + Send + 'static>>,
    quit: pw::channel::Receiver<()>,
    ready: &mpsc::Sender<Result<(), String>>,
) -> Result<Option<pw::channel::Receiver<()>>, String> {
    let e = |e: pw::Error| e.to_string();
    pw::init();
    let mainloop = pw::main_loop::MainLoopRc::new(None).map_err(e)?;
    let context = pw::context::ContextRc::new(&mainloop, None).map_err(e)?;
    let core = context.connect_rc(None).map_err(e)?;
    let mut props = properties! {
        *pw::keys::MEDIA_TYPE => "Audio",
        *pw::keys::MEDIA_CATEGORY => "Capture",
        *pw::keys::NODE_LATENCY => format!("{QUANTUM}/{RATE}"),
    };
    let cancel = matches!(from, Input::Quiet(device) if quiet(&context, device));
    if from == Input::Speaker {
        props.insert(*pw::keys::STREAM_CAPTURE_SINK, "true");
    } else {
        props.insert(*pw::keys::MEDIA_ROLE, "Communication");
    }
    // The key of PW_KEY_TARGET_OBJECT, which the crate names only behind a version feature.
    match from {
        Input::Quiet(_) if cancel => props.insert("target.object", QUIET),
        Input::Quiet(Some(device)) | Input::Mic(Some(device)) => props.insert("target.object", device),
        _ => {}
    }
    let name = if from == Input::Speaker { "flamewake-sound" } else { "flamewake-mic" };
    let stream = pw::stream::StreamBox::new(&core, name, props).map_err(e)?;
    let mut samples: Vec<f32> = Vec::with_capacity(4 * QUANTUM as usize);
    let (deaf_tx, deaf_rx) = pw::channel::channel::<()>();
    // Samples of pure zeros since the start, None once there was a sound.
    let mut zeros = cancel.then_some(0);
    let _listener = stream
        .add_local_listener_with_user_data(())
        .process(move |stream, _| {
            let Some(mut buffer) = stream.dequeue_buffer() else { return };
            let Some(data) = buffer.datas_mut().first_mut() else { return };
            let (offset, size) = (data.chunk().offset() as usize, data.chunk().size() as usize);
            let Some(bytes) = data.data() else { return };
            let Some(bytes) = bytes.get(offset..offset + size) else { return };
            samples.clear();
            samples.extend(bytes.chunks_exact(4).map(|b| f32::from_le_bytes(b.try_into().expect("four bytes"))));
            if samples.iter().any(|&x| x != 0.0) { zeros = None }
            if let Some(n) = &mut zeros {
                *n += samples.len();
                if *n >= RATE as usize { let _ = deaf_tx.send(()); }
            }
            on_audio.lock().expect("one user at a time")(&samples);
        })
        .register()
        .map_err(e)?;
    let mut info = spa::param::audio::AudioInfoRaw::new();
    info.set_format(spa::param::audio::AudioFormat::F32LE);
    info.set_rate(RATE);
    info.set_channels(1);
    let object = spa::pod::Object {
        type_: spa::utils::SpaTypes::ObjectParamFormat.as_raw(),
        id: spa::param::ParamType::EnumFormat.as_raw(),
        properties: info.into(),
    };
    let bytes = spa::pod::serialize::PodSerializer::serialize(std::io::Cursor::new(Vec::new()), &spa::pod::Value::Object(object))
        .map_err(|e| format!("{e:?}"))?
        .0
        .into_inner();
    let mut params = [spa::pod::Pod::from_bytes(&bytes).ok_or("bad audio format")?];
    stream
        .connect(
            spa::utils::Direction::Input,
            None,
            pw::stream::StreamFlags::AUTOCONNECT | pw::stream::StreamFlags::MAP_BUFFERS | pw::stream::StreamFlags::RT_PROCESS,
            &mut params,
        )
        .map_err(e)?;
    let deaf = Rc::new(Cell::new(false));
    let (looper, set) = (mainloop.clone(), deaf.clone());
    let _deaf = deaf_rx.attach(mainloop.loop_(), move |()| { set.set(true); looper.quit() });
    let (looper, unset) = (mainloop.clone(), deaf.clone());
    let quit = quit.attach(mainloop.loop_(), move |()| { unset.set(false); looper.quit() });
    let _ = ready.send(Ok(()));
    mainloop.run();
    Ok(deaf.get().then(|| quit.deattach()))
}
