# The window and the core

The page (`ui/`, React, built into one folder and compiled into the program) and the core exchange JSON objects. Page to core: `window.ipc.postMessage(JSON.stringify(ask))`. Core to page: the core calls `window.flamewake(tell)` with an object. The page must define it before it sends `ready`. The page never touches the network, files or the model. Only the window's own three jobs are handled in `room.rs` and not passed on: `{"type":"window","do":"drag"|"hide"|"minimize"}`.

## Core to page

| type | fields | when |
|---|---|---|
| `hello` | `system` linux, macos, windows; `version`; `settings`; `mics`; `needs` | answer to `ready`, and after every change of settings |
| `state` | `state`: off, listening, thinking, working, waiting, needs; `text` for needs | changes |
| `level` | `value` 0..1 | 30 per second while the microphone is open |
| `heard` | `firm`, `loose`, `done` | while the user speaks. All empty: nothing is heard any more |
| `behind` | | recognition cannot keep up, the microphone was closed |
| `said` | `id`, `text`, `kind`: task, dictation, typed; `at` unix ms | the user's finished words. Older talk is sent the same way after `ready`, oldest first |
| `act` | `said`, `id`, `text` what it does, `state`: now, done, failed, cancelled; `why` | each action, again when its state changes |
| `answer` | `said`, `text` | Flamewake answers in words |
| `fuse` | `text`, `left`, `total` seconds | the countdown; `left` 0 means it is over |
| `notes` | `items` | after `ready` and every change |
| `spent` | `hour`, `limit` in US dollars | changes |
| `check` | `what`, `ok`, `text` a sentence for the user, empty when there is nothing to add to a plain `check`, `progress` 0..1 | answer to `check` and `fix`, several times while something is loading |
| `study` | `text`: what it is looking at right now, one sentence in the user's language | while it gets to know the user. `notes` grows meanwhile, `check` with `what` = `study` ends it |

`settings`: `{"key": true|false, "lang": "ru"|"uk"|"en", "usd_per_hour": 3, "private": ["bitwarden"], "terms": ["Geologica"], "talk_key": "ControlRight", "mic": null|"name", "calm": false, "autostart": false, "met": false}`. The key itself is never sent to the page.

`needs` lists `key`, `ears`, then what the system has to allow, in setup order. Linux adds `plugin`. macOS adds `accessibility`, `screen` and `microphone`. Windows adds none.

## Page to core

| type | fields |
|---|---|
| `ready` | |
| `say` | `text` typed by the user |
| `talk` | `on`: the round button is held |
| `stop` | same as Escape twice |
| `clear` | forget the current talk and start a new one |
| `note` | `old`, `new`: edit. Empty `new` forgets, empty `old` adds |
| `set` | `name`, `value` as in `settings`. `key` takes the text of the key and is answered by `check` |
| `check` | `what`: `key`, `ears`, or an id of `needs` (`plugin`, `accessibility`, `screen`, `microphone`); `all` answers every one that matters on this system |
| `fix` | `what`, the same ids. `ears` downloads the speech models |
| `cancel_download` | stops the download of the speech models; a later `fix` goes on from the same place |
| `study` | get to know the user: which programs and sites they use. `stop` ends it |
| `open` | `what`: `key_page` (Fireworks), `data` (the folder with memory and journal) |
| `quit` | |
