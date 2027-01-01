<div align="center">

[English](../../README.md) · [Русский](README.ru.md) · [Українська](README.uk.md) · [Español](README.es.md) · [Português (Brasil)](README.pt-BR.md) · **日本語** · [简体中文](README.zh-Hans.md)

</div>

<p><a href="#words"><img src="../assets/readme/ja/say.webp" alt="Flamewake. 話すだけで、動き出す。 あなたのデスクトップで働く音声エージェント。専用のカーソルがあるので、あなたの手は止まりません。" width="100%" align="top"></a><a href="#words"><img src="../assets/readme/shared/desk.webp" alt="" width="100%" align="top"></a><a href="#words"><img src="../assets/readme/ja/cursors.webp" alt="カーソルは二つ、机は一つ。 あなたはメモを書き、隣のウィンドウではアンナへ返信中。" width="100%" align="top"></a><a href="#words"><img src="../assets/readme/shared/cursors-desk.webp" alt="" width="100%" align="top"></a><a href="#words"><img src="../assets/readme/ja/half-second.webp" alt="0.5秒。 あなたが話している間に、もう画面を見ています。答えの最初の言葉が出るまでの時間です。" width="100%" align="top"></a><a href="#words"><img src="../assets/readme/ja/fuse.webp" alt="5秒あれば、考え直せる。 取り消せないことの前には、導火線が燃えます。Escapeを二回押せば、すべて止まります。" width="100%" align="top"></a><a href="#words"><img src="../assets/readme/shared/fuse-desk.webp" alt="" width="100%" align="top"></a><a href="#words"><img src="../assets/readme/ja/point.webp" alt="どこか聞けば、指してくれる。 聞いたものの真上に、火で印を描きます。" width="100%" align="top"></a><a href="#words"><img src="../assets/readme/shared/point-desk.webp" alt="" width="100%" align="top"></a><a href="#words"><img src="../assets/readme/ja/memory.webp" alt="アンナが誰か、知っている。 人、アプリ、習慣を普通の文で覚えます。読んで、直して、燃やせます。" width="100%" align="top"></a><a href="#words"><img src="../assets/readme/shared/memory-page.webp" alt="" width="100%" align="top"></a><a href="#words"><img src="../assets/readme/ja/voice.webp" alt="声は家から出ない。 音声はあなたのコンピューターで文字になります。パスワード管理アプリの画面は黒く塗られます。" width="100%" align="top"></a><a href="#words"><img src="../assets/readme/shared/hearth.webp" alt="" width="100%" align="top"></a></p>

## インストール

ダウンロードして開けば、あとは案内してくれます。[Fireworks](https://app.fireworks.ai/settings/users/api-keys)のキーを入れると、音声モデル（約750 MB）をダウンロードします。

| | | |
| :--- | :--- | :--- |
| **macOS 14** | [Appleシリコン](https://github.com/AnnenkovLabs/flamewake/releases/latest/download/flamewake-macos-arm64.dmg) · [Intel](https://github.com/AnnenkovLabs/flamewake/releases/latest/download/flamewake-macos-x64.dmg) | 「アプリケーション」にドラッグします。初回は「システム設定」>「プライバシーとセキュリティ」を開き、**このまま開く**を押します。 |
| **Windows 11** | [x64](https://github.com/AnnenkovLabs/flamewake/releases/latest/download/flamewake-windows-x64.exe) | Windowsに確認されたら、**詳細情報**、**実行**の順に押します。 |
| **Linux** | [x64](https://github.com/AnnenkovLabs/flamewake/releases/latest/download/flamewake-linux-x64.tar.gz) | [Hyprland](https://hypr.land) 0.57以降が必要です。 |

Archの場合:

```bash
sudo pacman -S --needed base-devel webkit2gtk-4.1 pipewire vulkan-icd-loader
```

```bash
mkdir -p ~/.local && curl -fL https://github.com/AnnenkovLabs/flamewake/releases/latest/download/flamewake-linux-x64.tar.gz | tar -xzC ~/.local
```

<details>
<summary><b>自分でビルドする</b></summary>

<br>

Archの場合:

```bash
sudo pacman -S --needed base-devel rust cmake clang npm shaderc vulkan-headers spirv-headers webkit2gtk-4.1 pipewire
```

```bash
git clone https://github.com/AnnenkovLabs/flamewake.git
cd flamewake
./install.sh
```

macOSとWindowsでは、[Rust](https://rustup.rs)、[CMake](https://cmake.org)、[Node.js](https://nodejs.org)を使います:

```bash
git clone https://github.com/AnnenkovLabs/flamewake.git
cd flamewake
npm --prefix ui ci
npm --prefix ui run build
cargo install --path . --locked
```

</details>

<a name="words"></a>

## 言葉で説明すると

| | |
| :--- | :--- |
| **専用のカーソル** | あなたが自分のウィンドウで作業する間、別のウィンドウでクリックや入力をします。フォーカス、キー配列、クリップボードはそのままです。 |
| **押しながら話す** | 右Ctrlを押して話し、離すだけ。モードはありません。同じエージェントが、開く、クリックする、口述を書き取る、ターミナルで作業する、ゲームをする、まで行います。 |
| **速い** | 話している間に画面を読みます。最初の言葉は約0.5秒で届き、残りの答えが届く途中から手が動きます。 |
| **二度見る** | 押す前に、その場所を近くからもう一度確かめます。10から40ピクセルの136個のボタンで、命中率は60%から94%に上がりました。 |
| **導火線** | 送信、支払い、削除は、見えるところで5秒待ちます。Escapeを二回押せば、いつでもすべて止まります。 |
| **指し示す** | 円、矢印、線を、画面の上に火で描きます。 |
| **あなたを知る** | 最初の夜に、よく使うアプリやサイトを調べて、メールをいつもの場所で開けるようになります。あなたが押したときだけ始まります。 |
| **記憶** | 普通のファイルに書かれた普通の文です。その話題が出ると、メモは自然に思い出されます。 |
| **コンピューターの音を聞く** | 動画で何と言ったか尋ねると、再生中の音を聞き取ります。 |
| **使いすぎない** | モデルの利用料はFireworksに支払います。1時間3ドルで止まり、この上限は変えられます。 |

## コンピューターの外に出るもの

声は出ません。動いている間、Fireworksのモデルは、あなたの言葉、画面の画像、ウィンドウのタイトル、デスクトップのショートカット、メモを受け取ります。1Password、KeePassXC、Bitwardenのウィンドウは先に黒く塗られ、ほかのアプリも追加できます。休んでいる間は何も送りません。

Flamewakeは英語、ロシア語、ウクライナ語を聞き取ります。ウィンドウは7つの言語に対応しています。

[しくみ](../SPEC.md) · [見た目](../DESIGN.md) · [ウィンドウ](../ROOM.md) · [Hyprlandプラグイン](../PLUGIN.md) · [MPL-2.0](../../LICENSE)
