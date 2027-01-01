<div align="center">

[English](../../README.md) · [Русский](README.ru.md) · [Українська](README.uk.md) · [Español](README.es.md) · [Português (Brasil)](README.pt-BR.md) · [日本語](README.ja.md) · **简体中文**

</div>

<p><a href="#words"><img src="../assets/readme/zh-Hans/say.webp" alt="Flamewake. 说一声，它就去做。 在你自己的桌面上干活的语音助手。它有自己的光标，不占用你的。" width="100%" align="top"></a><a href="#words"><img src="../assets/readme/shared/desk.webp" alt="" width="100%" align="top"></a><a href="#words"><img src="../assets/readme/zh-Hans/cursors.webp" alt="两个光标，一张桌面。 你写你的笔记，它在旁边的窗口回复安娜。" width="100%" align="top"></a><a href="#words"><img src="../assets/readme/shared/cursors-desk.webp" alt="" width="100%" align="top"></a><a href="#words"><img src="../assets/readme/zh-Hans/half-second.webp" alt="半秒。 你还在说话，它已经在看屏幕了。半秒后，回答的第一个字就来了。" width="100%" align="top"></a><a href="#words"><img src="../assets/readme/zh-Hans/fuse.webp" alt="五秒钟，还能反悔。 做无法撤销的事之前，会有一根引线在燃烧。按两次 Escape，一切停下。" width="100%" align="top"></a><a href="#words"><img src="../assets/readme/shared/fuse-desk.webp" alt="" width="100%" align="top"></a><a href="#words"><img src="../assets/readme/zh-Hans/point.webp" alt="问它在哪，它指给你看。 它用火在屏幕上画，就画在你问的那个地方。" width="100%" align="top"></a><a href="#words"><img src="../assets/readme/shared/point-desk.webp" alt="" width="100%" align="top"></a><a href="#words"><img src="../assets/readme/zh-Hans/memory.webp" alt="它知道安娜是谁。 人、程序和习惯，都写成普通的句子。你可以读、可以改，也可以烧掉。" width="100%" align="top"></a><a href="#words"><img src="../assets/readme/shared/memory-page.webp" alt="" width="100%" align="top"></a><a href="#words"><img src="../assets/readme/zh-Hans/voice.webp" alt="你的声音不出家门。 语音在你自己的电脑上变成文字。密码管理器的窗口会被涂黑。" width="100%" align="top"></a><a href="#words"><img src="../assets/readme/shared/hearth.webp" alt="" width="100%" align="top"></a></p>

## 安装

下载并打开，剩下的它会带你完成：输入 [Fireworks](https://app.fireworks.ai/settings/users/api-keys) 密钥，再下载语音模型（约 750 MB）。

| | | |
| :--- | :--- | :--- |
| **macOS 14** | [Apple 芯片](https://github.com/AnnenkovLabs/flamewake/releases/latest/download/flamewake-macos-arm64.dmg) · [Intel](https://github.com/AnnenkovLabs/flamewake/releases/latest/download/flamewake-macos-x64.dmg) | 把它拖进“应用程序”。第一次启动时，打开“系统设置”>“隐私与安全性”，点击**仍要打开**。 |
| **Windows 11** | [x64](https://github.com/AnnenkovLabs/flamewake/releases/latest/download/flamewake-windows-x64.exe) | 如果 Windows 询问，点击**更多信息**，再点击**仍要运行**。 |
| **Linux** | [x64](https://github.com/AnnenkovLabs/flamewake/releases/latest/download/flamewake-linux-x64.tar.gz) | 需要 [Hyprland](https://hypr.land) 0.57 或更新版本。 |

在 Arch 上：

```bash
sudo pacman -S --needed base-devel webkit2gtk-4.1 pipewire vulkan-icd-loader
```

```bash
mkdir -p ~/.local && curl -fL https://github.com/AnnenkovLabs/flamewake/releases/latest/download/flamewake-linux-x64.tar.gz | tar -xzC ~/.local
```

<details>
<summary><b>自己构建</b></summary>

<br>

在 Arch 上：

```bash
sudo pacman -S --needed base-devel rust cmake clang npm shaderc vulkan-headers spirv-headers webkit2gtk-4.1 pipewire
```

```bash
git clone https://github.com/AnnenkovLabs/flamewake.git
cd flamewake
./install.sh
```

在 macOS 和 Windows 上，需要 [Rust](https://rustup.rs)、[CMake](https://cmake.org) 和 [Node.js](https://nodejs.org)：

```bash
git clone https://github.com/AnnenkovLabs/flamewake.git
cd flamewake
npm --prefix ui ci
npm --prefix ui run build
cargo install --path . --locked
```

</details>

<a name="words"></a>

## 用文字再说一遍

| | |
| :--- | :--- |
| **自己的光标** | 你在自己的窗口里工作，它在另一个窗口里点击和打字。你的焦点、键盘布局和剪贴板都保持原样。 |
| **按住说话** | 按住右 Ctrl，说完松开。没有模式之分：同一个助手会打开和点击、记录口述、在终端里干活，或者玩游戏。 |
| **快** | 你还在说话，它已经在读屏幕。大约半秒后第一个字就到，其余的回答还在路上，它已经开始动手。 |
| **看两遍** | 按下之前，它会凑近再确认一次位置。在 136 个 10 到 40 像素的按钮上，命中率从 60% 提高到 94%。 |
| **引线** | 发送、付款和删除会在你眼前等五秒。随时按两次 Escape，一切停下。 |
| **指给你看** | 用火在屏幕上画圈、箭头和线条。 |
| **认识你** | 第一个晚上，它可以看看你常用哪些程序和网站，这样邮件就会在你平时用的地方打开。只有你点了才会开始。 |
| **记忆** | 普通文件里的普通句子。你一提到那件事，相关的笔记就会自己出现。 |
| **听电脑的声音** | 问它视频里说了什么，它就去听正在播放的内容。 |
| **花费上限** | 模型用了多少，你付给 Fireworks 多少。每小时到 3 美元就停下，这个上限可以调整。 |

## 哪些内容会离开你的电脑

声音不会。工作时，Fireworks 上的模型会收到你说的话、屏幕画面、窗口标题、桌面快捷键和它的笔记。1Password、KeePassXC 和 Bitwarden 的窗口会先被涂黑，你也可以加入更多程序。它休息时，什么都不会发送。

Flamewake 能听懂英语、俄语和乌克兰语，窗口支持七种语言。

[它是怎么做的](../SPEC.md) · [它的样子](../DESIGN.md) · [窗口](../ROOM.md) · [Hyprland 插件](../PLUGIN.md) · [MPL-2.0](../../LICENSE)
