<div align="center">

**English** · [Русский](docs/i18n/README.ru.md) · [Українська](docs/i18n/README.uk.md) · [Español](docs/i18n/README.es.md) · [Português (Brasil)](docs/i18n/README.pt-BR.md) · [日本語](docs/i18n/README.ja.md) · [简体中文](docs/i18n/README.zh-Hans.md)

</div>

<p><a href="#words"><img src="docs/assets/readme/en/say.webp" alt="Flamewake. Say it. It does it. A voice agent for your own desktop. It has its own cursor, so yours stays free." width="100%" align="top"></a><a href="#words"><img src="docs/assets/readme/shared/desk.webp" alt="" width="100%" align="top"></a><a href="#words"><img src="docs/assets/readme/en/cursors.webp" alt="Two cursors, one desk. You write your notes. It answers Anna in the next window." width="100%" align="top"></a><a href="#words"><img src="docs/assets/readme/shared/cursors-desk.webp" alt="" width="100%" align="top"></a><a href="#words"><img src="docs/assets/readme/en/half-second.webp" alt="half a second. It looks at the screen while you are still talking. That is how long the first word of its answer takes." width="100%" align="top"></a><a href="#words"><img src="docs/assets/readme/en/fuse.webp" alt="Five seconds to change your mind. A fuse burns before anything it cannot take back. Escape twice stops everything." width="100%" align="top"></a><a href="#words"><img src="docs/assets/readme/shared/fuse-desk.webp" alt="" width="100%" align="top"></a><a href="#words"><img src="docs/assets/readme/en/point.webp" alt="Ask where. It points. It draws on your screen with fire, right on the thing you asked about." width="100%" align="top"></a><a href="#words"><img src="docs/assets/readme/shared/point-desk.webp" alt="" width="100%" align="top"></a><a href="#words"><img src="docs/assets/readme/en/memory.webp" alt="It knows who Anna is. People, programs and habits, in plain sentences. Read them, change them, burn them." width="100%" align="top"></a><a href="#words"><img src="docs/assets/readme/shared/memory-page.webp" alt="" width="100%" align="top"></a><a href="#words"><img src="docs/assets/readme/en/voice.webp" alt="Your voice stays home. Speech becomes text on your own computer. Windows of password managers are blacked out." width="100%" align="top"></a><a href="#words"><img src="docs/assets/readme/shared/hearth.webp" alt="" width="100%" align="top"></a></p>

## Install

Download it, open it, and it shows you the rest: it asks for a [Fireworks](https://app.fireworks.ai/settings/users/api-keys) key and downloads the speech models (about 750 MB).

| | | |
| :--- | :--- | :--- |
| **macOS 14** | [Apple silicon](https://github.com/AnnenkovLabs/flamewake/releases/latest/download/flamewake-macos-arm64.dmg) · [Intel](https://github.com/AnnenkovLabs/flamewake/releases/latest/download/flamewake-macos-x64.dmg) | Drag it to Applications. At the first start open System Settings > Privacy & Security and press **Open Anyway**. |
| **Windows 11** | [x64](https://github.com/AnnenkovLabs/flamewake/releases/latest/download/flamewake-windows-x64.exe) | If Windows asks, press **More info**, then **Run anyway**. |
| **Linux** | [x64](https://github.com/AnnenkovLabs/flamewake/releases/latest/download/flamewake-linux-x64.tar.gz) | Needs [Hyprland](https://hypr.land) 0.57 or newer. |

On Arch:

```bash
sudo pacman -S --needed base-devel webkit2gtk-4.1 pipewire vulkan-icd-loader
```

```bash
mkdir -p ~/.local && curl -fL https://github.com/AnnenkovLabs/flamewake/releases/latest/download/flamewake-linux-x64.tar.gz | tar -xzC ~/.local
```

<details>
<summary><b>Build it yourself</b></summary>

<br>

On Arch:

```bash
sudo pacman -S --needed base-devel rust cmake clang npm shaderc vulkan-headers spirv-headers webkit2gtk-4.1 pipewire
```

```bash
git clone https://github.com/AnnenkovLabs/flamewake.git
cd flamewake
./install.sh
```

On macOS and Windows, with [Rust](https://rustup.rs), [CMake](https://cmake.org) and [Node.js](https://nodejs.org):

```bash
git clone https://github.com/AnnenkovLabs/flamewake.git
cd flamewake
npm --prefix ui ci
npm --prefix ui run build
cargo install --path . --locked
```

</details>

<a name="words"></a>

## The same in words

| | |
| :--- | :--- |
| **Its own cursor** | It clicks and types in its own window while you go on in yours. Your focus, your layout and your clipboard stay as they were. |
| **Hold and speak** | Hold the right Ctrl, say it, let go. There are no modes: the same agent opens and clicks things, writes down your dictation, works in the terminal or plays a game. |
| **Fast** | It reads the screen while you are still talking. Then the first word comes in about half a second, and each step runs while the rest of the answer is still arriving. |
| **It looks twice** | Before a press it checks the spot once more from close up. On 136 buttons of 10 to 40 pixels that raised the hits from 60 to 94 percent. |
| **The fuse** | Sending, paying and deleting wait five seconds in plain sight. Escape twice stops everything at any moment. |
| **It points** | Circles, arrows and lines of fire, right on your screen. |
| **It gets to know you** | On the first evening it can look at which programs and sites you use, so mail opens where your mail is. It starts only with your click. |
| **Memory** | Plain sentences in plain files. A note comes back by itself when you mention the thing. |
| **It hears the computer** | Ask what they said in the video, and it listens to what is playing. |
| **A limit on spending** | You pay Fireworks for what the model uses. At 3 dollars an hour it stops, and you can move that line. |

## What leaves your computer

Your voice does not. While Flamewake works, the model at Fireworks gets your words, pictures of the screen, window titles, your desktop shortcuts and its notes. Windows of 1Password, KeePassXC and Bitwarden are blacked out first, and you can add more programs. While it rests, nothing is sent.

Flamewake understands English, Russian and Ukrainian. Its window speaks seven languages.

[How it is built](docs/SPEC.md) · [How it looks](docs/DESIGN.md) · [The window](docs/ROOM.md) · [The Hyprland plugin](docs/PLUGIN.md) · [MPL-2.0](LICENSE)
