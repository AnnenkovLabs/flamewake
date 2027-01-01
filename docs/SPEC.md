# Flamewake: the contract

A voice agent on the user's own desktop. It has its own pointer and keyboard, and works at the same time as the user, also while the user speaks. One Rust process per computer, no server. The window is a web page inside that process, and everything on the desktop itself is drawn by the engine. On Hyprland there is also one small C++ plugin. It is a product for people who are not programmers: everything they need is in the window, nothing has to be edited by hand. See [DESIGN.md](DESIGN.md) for how it looks and feels, [ROOM.md](ROOM.md) for the window and [PLUGIN.md](PLUGIN.md) for Hyprland.

This file is law. Where it is silent, take the shortest way that works. Where it is wrong, say so in your report and follow it anyway.

## What we refuse to build

Every item here was considered and rejected by the owner. Adding one is a defect, even if it looks like an improvement.

- No extra tools for the model at work. There are exactly five tools, `hand`, `dictate`, `show`, `wait` and `note`. No open_app, click, browser. Only while it gets to know a new user it has `bash`, read-only and without internet, see `src/study.rs`.
- No module, mode, class or branch per task, program or game.
- No checking agent, safety classifier, injection detector, approval system. The only guard is the countdown of a `commit` step.
- No accessibility tree, OCR, vector database, embeddings, SQL, message broker, plugin system, logging framework, metrics, second window, second settings file.
- No regular expressions, keyword lists or string patterns in the code that decide behaviour. The one exception are the `when` beginnings the model itself writes under a note. Behaviour comes from state, types and the model.
- No traits with one implementation, builders, factories, generic parameters "for later", config options nobody asked for, retry frameworks, re-exports, wrappers around one call.
- No tests beyond the ones a task names. No extra validation, assertions, benchmarks, CI, docs.

Comments: only the why that code cannot show, one line. A shortcut with a known limit gets `// shortcut: <limit>, <when to upgrade>`.

## Files and owners

| File | Job |
|---|---|
| `src/main.rs` | start-up and wiring |
| `src/settings.rs` | the settings file and the data folder |
| `src/room.rs` | the window, its messages, one running copy, the first thread |
| `ui/` | the page inside the window |
| `src/action.rs` | the five tools as types, and the parser that yields steps while the JSON is still arriving |
| `src/head.rs` | one warm HTTP/2 connection to the model, streaming, cancel, money |
| `src/agent.rs` | the loop: when to think, what the model sees, versions, watchers |
| `src/tape.rs` | the append-only journal on disk and the messages built from it |
| `src/hands.rs` | executes actions in order, countdown, interruption |
| `src/settle.rs` | when the agent's window has come to rest after its hands |
| `src/tries.rs` | whether the work still moves, or the head has to think once |
| `src/eyes.rs` | resize, crop, JPEG, blanking private windows, "nothing new" |
| `src/study.rs` | getting to know the user on the first evening: the model with a read-only shell |
| `src/ears.rs` | microphone to words |
| `src/pen.rs`, `src/fire/` | everything drawn over the desktop, as fire on the GPU |
| `src/body/*.rs` | the operating system, the same API in each file |
| `plugin/hyprland/flamewake.cpp` | second pointer and keyboard inside Hyprland |
| `prompts/aim.md`, `prompts/find.md` | the second look before a press, see Aim |
| `prompts/head.md`, `prompts/tools.json` | finished, owned by the architect, do not edit |

`src/body/mod.rs` and the signatures in this file are fixed. Own only the files your task names.

## Threads

The first thread belongs to the system's event loop and the window (`room.rs`). A second one, the soul, runs one compio runtime: agent, head, hands. Microphone, speech model, pen and screen capture each own a plain `std::thread`, because their libraries block. They talk to the soul through `futures_channel::mpsc`. No locks around long work, no `Arc<Mutex<..>>` webs.

## Types shared by several files

All signatures are already in the files under `src/`. They are fixed: fill in the bodies, add private items, keep the public ones as they are.

**A call is a stream.** The head writes a whole chain in one hand call: click, text, `commit` Enter. Each step runs as soon as its own JSON is complete, a long text even in pieces. `commit` names the one key or button whose press cannot be undone. It is the countdown and the press in one step, so nothing can stand between them: the hands show what `irreversible` says for 5 seconds, then press. A call that names something irreversible but has no `commit` is refused as a whole, the program never guesses which press it was.

## One turn of the head

```
words, a finished turn or a watcher
  -> version += 1, running request dropped, hands told the new version
  -> picture taken, request sent
  -> parts stream out -> hands execute them in order -> results
  -> turn written to the tape -> next turn if something was done, else sleep
```

- **Versions.** Each turn has a number. `hands` executes only parts of the current number. When it changes, the action in progress stops at the next step, everything held is released, queued parts are dropped.
- **Turn ends.** If the turn had a hand call, a dictate call while the user's keyboard was in the window of Flamewake, or a `wait` `look`, start the next turn with a new picture as soon as the window with the agent's keyboard has stood still for 60 ms, after 500 ms at the latest. When it never rested, the picture comes with `Your window was still changing when this picture was taken.`, and the turns after it wait 120 ms at most until it rests again: a game or a video must not slow the work down. If it had only show, dictate or note, or no call, sleep until an event.
- **A wait step** lasts as long as it says at most. It ends early once the agent's window has changed and then stood still for a third of that time, because a page can rest between two stages of its loading. Without a change, under 300 ms, or while a key or a button is held, it lasts exactly as long as it says. Measured in the sandbox: 1500 ms for a page that comes after 0.3 s take 0.9 s, 3000 ms for one after 0.6 s take 1.7 s.
- **Words.** Only a finished phrase reaches the head. It interrupts the running turn at once and starts a new one, and an unfinished task goes on after it. That the user is speaking is known to the overlay alone: neither the head nor the hands learn it, so work and a running countdown go on until the phrase is there. The stop key does not wait for that.
- **End of a phrase.** After 400 ms of silence Smart Turn v3.2 hears the last 8 s once and says whether the user has finished. Finished: the phrase is over at once. Not finished, as in "write to Sasha that, um": it stays open until 1.5 s of silence. Without the model file, 700 ms. Smart Turn is wrong in about 6 % of its public test clips: a phrase ended too early goes on as a new one, one held too long waits 1.5 s.
- **Thinking in the pause.** Already after 200 ms of silence Smart Turn is asked, and if the user sounds finished, the exact text goes to the engine as `Likely`. When nothing else runs, the engine takes the picture and sends the request, but holds back everything the head answers. The phrase ends by the rules above. If its text is the same, the held answer is done at once. If the user goes on speaking or stops it, the request is dropped, and nothing of it reaches the hands or the tape. So the head never sees half a phrase as a finished one.
- **What the computer plays** is taken out of the microphone, because a video would talk to the agent and interrupt its work. On Linux the echo canceller of PipeWire stands between the microphone and the engine. If it delivers nothing but zeros for a second, as without a speaker, the microphone is heard directly. macOS and Windows hear it as it is.
- **Hearing the computer.** Only when the head asks with `wait` `sound`. The engine then listens to everything that goes to the default speaker, in pieces of up to 15 s that are cut at the quietest moment of the last 4, and reads each piece with the speech model between two phrases of the user. It ends when it has been quiet for 3 s after some sound, or after `seconds`, 60 if left out. The head gets the words as text, or learns that there was sound without words, or none at all. The sound itself is never kept.
- **Several monitors.** The head sees one at a time: first the one where the user is, then the one it asked for with `wait` `look` and `monitor`, until the task is over. The text of the turn numbers them from left to right, says where the user is and on which one each window stands. With one monitor none of this is mentioned. Every monitor has its own glass and drawing thread. The hearth, the user's words, the answers and the fuse are where the user is, the spark is where the agent works, a mark is where its first point is. When the user speaks or types, the monitors are read again, so one that was plugged in gets a glass and one that is gone loses it. Losing one does not turn Flamewake off.
- **Names.** The recognizer gets the user's terms as vocabulary, so a foreign or made-up name is written right in the exact text. The draft does not know them.
- **Reading ahead.** When the user opens the microphone and nothing runs, the engine takes the picture and sends the start of the next request, up to the picture, with `max_tokens: 1`. The model has then read the past and the screen when the first words come. If the screen changes in between, only the picture is read again.
- **Dictation** is written only when the phrase is final. It goes to the user's text cursor. While the user's keyboard is in the window of Flamewake, it goes where the agent's keyboard is. Otherwise, when it cannot be typed, the reason and the words are shown at the pointer.
- **Aside.** If the streamed text starts with `aside`, in any case and with or without `*`, backticks or a colon, ignore the tool calls of that turn.
- **Watchers.** `still`, `change`, `time`, `thought` and `sound` never block. When one is over, it writes an event and starts a turn. A new `wait` of the same kind for the same window or monitor replaces the old one.
- **Aim.** The head points at a thing by its name and a box, not at coordinates. Right before the pointer goes there, the hands take a fresh picture of a sixth of the view around the box, at least 200 pixels, with a cross at the guess, and ask the model for the box of that name (`prompts/aim.md`). A guess that is inside this box stays where it is, otherwise the pointer goes to the middle of the box. If the thing is not there, they ask once more with the whole view (`prompts/find.md`). If it is nowhere, nothing is pressed and the call is refused. On 136 buttons of 10 to 40 pixels, the last two estimated from 40 of them: a point from the whole picture hits 60 %, a named box 78 %, with the second look 94 %. A crop without the cross helps little, a wider crop hits less. Known limit: when the guess stands on a neighbour that looks the same, the second look corrects it in about a third of the cases. A wording that warns of such neighbours made it invent things that are not there. `move` stays for places without a name: drawing, dragging, games.
- **In sight.** The first time a task moves, types or scrolls in a window that is on a desktop the user does not see, the body brings that window to them and the call is refused with the reason. The next picture has its new place. Looking never moves a window, and a user who leaves for another desktop during the task is not followed.
- **Stuck.** Fast turns can go round in a circle: in one journal the same call was sent 113 times in 97 seconds until the user pressed stop. After every turn with a hand call the engine keeps its steps and how the agent's window looks once it rests, compared coarsely, so that a caret, a clock or the user's own work beside it is no change. Three times the same call, two calls in turn twice, or any four calls that leave the window as it was: instead of the next fast turn the head thinks once with `"high"`, sees the same picture and past, and is asked by `prompts/stuck.md` why it did not work, for another way in 3 to 6 steps and for what the finished task looks like. The answer comes back as an event, so all the fast turns after it read the plan, and effort `low` with its prompt cache stays as it is. When two thoughts about the same window have not helped, the third time stops and asks the user. New words of the user start the count anew. The idea of a slow step that leaves a plan for the fast ones is from SkyCUA (arXiv 2612.48821).
- **Nothing runs when nothing happens.** No polling of the model.

## What the model receives

System message: `prompts/head.md`, then `## Your notes` with the notes that are always there, then `## Desktop shortcuts` from the body, then `## Words the user often says` with the user's terms.

While a task runs, the notes stay as it first saw them, so the start of the request does not change and stays cached; they are taken fresh when none runs. A note saved in that time stands in the past, also one the user changed on the page.

A note with a `when` line is not in the system message. The core puts it next to the user's words as `Your notes about this` as soon as one of its word beginnings is in the current or the last four phrases. No tool call is needed for it.

Then the messages of the tape, only ever appended. Then one last user message that is never stored: the picture, then text in this form:

```
The user said: "напиши Саше что я опоздаю на двадцать"
The picture shows the whole screen.
Windows: 3 foot "~/project", 7 Telegram "Саша", 9 chrome "GitHub" (yours, not on the screen, the user does not see it).
The keyboard of the user is in window 7.
Your keyboard is in window 9. Your pointer is at [512, 300].
Waiting for: window 9 to be still (40 s so far).
Time: 14:03.
```

For typed words the first line is `The user typed to you: "..."`. Without new words that line is absent.

- A request is the system message and one user message: plain lines of what happened so far (`The user typed to you: ...`, `You saw: ...`, `You did: ... Typed: ... Result: all keys were pressed`, or `found and pressed` after an aim, `You looked at window 7.`, `You answered: ...`), in the order of time with the newest last. New words: the past, `The screen right now, after everything above:`, the picture, the lines above. No new words: the past, the lines above, `The screen right now, after everything above. Do the next step of the task:`, the picture. Measured in the middle of a task: with the past behind the picture the head takes the picture for an old one and asks for a new one for ever (0 of 10 act, otherwise 10 of 10); with the old coordinates in the past it clicks them again (22 misses of 80, otherwise 4); with the past as assistant and tool messages it hits 10 of 40.
- Pictures are never kept. Every `hand` and `wait` starts with `seen`, the head's own sentence about the latest picture: what it shows, whether the last call worked, what is missing. It comes back as `You saw: ...`. Without it every turn after a look starts from the same knowledge and decides the same again.
- Calls in the tape are valid JSON and contain only what was executed.
- After a restart the head reads the last journal with a talk in its short form, closed by a line that says it is from before. The page shows the same talk. `Clear` writes `clear` into a new journal, and nothing older comes back.
- When the last request used more than 40000 prompt tokens, older lines become short: only `seen` and `doing` of a call stay, looking and waiting go. The last 20 lines stay as they are.

## Request

`POST https://api.fireworks.ai/inference/v1/chat/completions`, HTTP/2, `stream: true`, `stream_options: {"include_usage": true}`, `temperature: 0`, `max_tokens: 8000`, `reasoning_effort: "low"` in every turn: another effort in the middle of a task loses the prompt cache. The second look of an aim is a request of its own with `"none"` and `max_tokens: 40`. A thought uses `"high"` and `max_tokens: 12000`, no tools and no temperature. Header `x-session-affinity` is one random id per run. Model `accounts/fireworks/routers/deepseek-v4p1-flash-1214-ultrafast`. On status 404, 429 or 5xx the same request goes once to `accounts/fireworks/models/deepseek-v4p1-flash-1214`. When the request of a turn ends in an error, it is sent once more and the text of the broken answer is dropped, unless a tool call of that answer has already started or the key was refused. If that fails too: release the hands, show the reason, sleep 5 s, and wait for the next event.

The Fireworks connection is ours: compio `TcpStream` with `TCP_NODELAY`, rustls with graviola, `cyper_core::HyperStream`, `hyper::client::conn::http2`. A working example is `docs/examples/compio_hyper.rs`. Opened at start, reopened when it dies. Dropping the response future cancels the request and keeps the connection.

Measured on this machine: first token 0.28 s without a picture and 0.52 s with one, then about 770 tokens per second.

Money per million tokens: new input 0.375, cached input 0.0075, output 1.50 USD. A cancelled request has no usage record: count its input as new. When the last 60 minutes reach the limit, stop and tell the user.

## Files on disk

- Settings: `~/.config/flamewake.env`, lines `KEY=value`, on all systems under the home folder: `FIREWORKS_API_KEY`, `FLAMEWAKE_LANG` (`ru`, `uk`, `en`, default from the system locale, else `en`), `FLAMEWAKE_USD_PER_HOUR` (default 3), `FLAMEWAKE_PRIVATE` (comma separated program names whose windows are blanked, default `1password,keepassxc,bitwarden`), `FLAMEWAKE_TERMS` (comma separated), `FLAMEWAKE_TALK_KEY` (default `ControlRight`), `FLAMEWAKE_MIC` (device name, default the system one), `FLAMEWAKE_CALM` (0 or 1), `FLAMEWAKE_MET` (1 after the first evening).
- Data: `~/.local/share/flamewake/`: `models/`, `memory/*.md`, `tape/<start time>.jsonl`. Windows and macOS use the same path under the home folder.

`FLAMEWAKE_HOME` replaces the data directory and puts `flamewake.env` directly inside it. The running record and Hyprland plugin directory follow the data directory. `FIREWORKS_API_KEY` in the environment takes precedence over the one in the file.

Notes are plain files the user may also edit by hand. New ones go to `notes.md`. Each turn with new words checks modification times and lengths, reads changed files and publishes the updated notes. YAML front matter and headings stay in the files and are excluded from notes and model context.

## Looks and words on the screen

`docs/DESIGN.md`. The page speaks English, Russian, Ukrainian, Spanish, Brazilian Portuguese, Japanese and Simplified Chinese; the words on the desktop exist in English, Russian and Ukrainian. Never an em dash anywhere.
