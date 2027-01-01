<div align="center">

[English](../../README.md) · [Русский](README.ru.md) · [Українська](README.uk.md) · [Español](README.es.md) · **Português (Brasil)** · [日本語](README.ja.md) · [简体中文](README.zh-Hans.md)

</div>

<p><a href="#words"><img src="../assets/readme/pt-BR/say.webp" alt="Flamewake. Você fala. Ele faz. Um agente de voz para o seu computador. Ele tem cursor próprio, então o seu fica livre." width="100%" align="top"></a><a href="#words"><img src="../assets/readme/shared/desk.webp" alt="" width="100%" align="top"></a><a href="#words"><img src="../assets/readme/pt-BR/cursors.webp" alt="Dois cursores, uma tela. Você escreve suas notas. Ele responde à Anna na janela ao lado." width="100%" align="top"></a><a href="#words"><img src="../assets/readme/shared/cursors-desk.webp" alt="" width="100%" align="top"></a><a href="#words"><img src="../assets/readme/pt-BR/half-second.webp" alt="meio segundo. Ele olha a tela enquanto você ainda fala. É o tempo até a primeira palavra da resposta." width="100%" align="top"></a><a href="#words"><img src="../assets/readme/pt-BR/fuse.webp" alt="Cinco segundos para desistir. Antes do que não dá para desfazer, um pavio queima. Escape duas vezes para tudo." width="100%" align="top"></a><a href="#words"><img src="../assets/readme/shared/fuse-desk.webp" alt="" width="100%" align="top"></a><a href="#words"><img src="../assets/readme/pt-BR/point.webp" alt="Pergunte onde. Ele aponta. Ele desenha com fogo na sua tela, bem em cima do que você perguntou." width="100%" align="top"></a><a href="#words"><img src="../assets/readme/shared/point-desk.webp" alt="" width="100%" align="top"></a><a href="#words"><img src="../assets/readme/pt-BR/memory.webp" alt="Ele sabe quem é a Anna. Pessoas, programas e hábitos em frases comuns. Leia, mude ou queime." width="100%" align="top"></a><a href="#words"><img src="../assets/readme/shared/memory-page.webp" alt="" width="100%" align="top"></a><a href="#words"><img src="../assets/readme/pt-BR/voice.webp" alt="Sua voz fica em casa. A fala vira texto no seu próprio computador. Janelas de gerenciadores de senhas ficam pretas." width="100%" align="top"></a><a href="#words"><img src="../assets/readme/shared/hearth.webp" alt="" width="100%" align="top"></a></p>

## Instalação

Baixe, abra, e ele mostra o resto: pede uma chave do [Fireworks](https://app.fireworks.ai/settings/users/api-keys) e baixa os modelos de fala (uns 750 MB).

| | | |
| :--- | :--- | :--- |
| **macOS 14** | [Apple silicon](https://github.com/AnnenkovLabs/flamewake/releases/latest/download/flamewake-macos-arm64.dmg) · [Intel](https://github.com/AnnenkovLabs/flamewake/releases/latest/download/flamewake-macos-x64.dmg) | Arraste para Aplicativos. Na primeira vez, abra Ajustes do Sistema > Privacidade e Segurança e clique em **Abrir Mesmo Assim**. |
| **Windows 11** | [x64](https://github.com/AnnenkovLabs/flamewake/releases/latest/download/flamewake-windows-x64.exe) | Se o Windows perguntar, clique em **Mais informações** e depois em **Executar assim mesmo**. |
| **Linux** | [x64](https://github.com/AnnenkovLabs/flamewake/releases/latest/download/flamewake-linux-x64.tar.gz) | Precisa do [Hyprland](https://hypr.land) 0.57 ou mais novo. |

No Arch:

```bash
sudo pacman -S --needed base-devel webkit2gtk-4.1 pipewire vulkan-icd-loader
```

```bash
mkdir -p ~/.local && curl -fL https://github.com/AnnenkovLabs/flamewake/releases/latest/download/flamewake-linux-x64.tar.gz | tar -xzC ~/.local
```

<details>
<summary><b>Compilar você mesmo</b></summary>

<br>

No Arch:

```bash
sudo pacman -S --needed base-devel rust cmake clang npm shaderc vulkan-headers spirv-headers webkit2gtk-4.1 pipewire
```

```bash
git clone https://github.com/AnnenkovLabs/flamewake.git
cd flamewake
./install.sh
```

No macOS e no Windows, com [Rust](https://rustup.rs), [CMake](https://cmake.org) e [Node.js](https://nodejs.org):

```bash
git clone https://github.com/AnnenkovLabs/flamewake.git
cd flamewake
npm --prefix ui ci
npm --prefix ui run build
cargo install --path . --locked
```

</details>

<a name="words"></a>

## O mesmo em palavras

| | |
| :--- | :--- |
| **Cursor próprio** | Ele clica e digita na janela dele enquanto você segue na sua. Seu foco, seu teclado e sua área de transferência ficam como estavam. |
| **Segure e fale** | Segure o Ctrl direito, fale e solte. Não há modos: o mesmo agente abre e clica, escreve o que você dita, trabalha no terminal ou joga. |
| **Rápido** | Ele lê a tela enquanto você ainda fala. A primeira palavra vem em meio segundo, e cada passo roda enquanto o resto ainda está chegando. |
| **Olha duas vezes** | Antes de clicar, ele confere o lugar de perto. Em 136 botões de 10 a 40 pixels, os acertos foram de 60 para 94 por cento. |
| **O pavio** | Enviar, pagar e apagar esperam cinco segundos à vista. Escape duas vezes para tudo a qualquer momento. |
| **Ele aponta** | Círculos, setas e linhas de fogo na sua tela. |
| **Ele conhece você** | Na primeira noite ele pode olhar que programas e sites você usa, para abrir o e-mail onde ele está. Só começa com o seu clique. |
| **Memória** | Frases comuns em arquivos comuns. Uma nota volta sozinha quando você toca no assunto. |
| **Ouve o computador** | Pergunte o que disseram no vídeo, e ele escuta o que está tocando. |
| **Limite de gasto** | Você paga ao Fireworks pelo que o modelo usa. Em 3 dólares por hora ele para, e você pode mudar esse limite. |

## O que sai do seu computador

Sua voz não sai. Enquanto o Flamewake trabalha, o modelo no Fireworks recebe suas palavras, imagens da tela, títulos das janelas, atalhos da área de trabalho e as notas dele. As janelas do 1Password, KeePassXC e Bitwarden são cobertas de preto antes, e você pode incluir outros programas. Enquanto ele descansa, nada é enviado.

O Flamewake entende inglês, russo e ucraniano. A janela dele fala sete idiomas.

[Como ele é feito](../SPEC.md) · [Como ele é por fora](../DESIGN.md) · [A janela](../ROOM.md) · [O plugin do Hyprland](../PLUGIN.md) · [MPL-2.0](../../LICENSE)
