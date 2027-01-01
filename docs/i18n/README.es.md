<div align="center">

[English](../../README.md) · [Русский](README.ru.md) · [Українська](README.uk.md) · **Español** · [Português (Brasil)](README.pt-BR.md) · [日本語](README.ja.md) · [简体中文](README.zh-Hans.md)

</div>

<p><a href="#words"><img src="../assets/readme/es/say.webp" alt="Flamewake. Dilo. Lo hace. Un agente de voz para tu propio escritorio. Tiene su cursor, así que el tuyo queda libre." width="100%" align="top"></a><a href="#words"><img src="../assets/readme/shared/desk.webp" alt="" width="100%" align="top"></a><a href="#words"><img src="../assets/readme/es/cursors.webp" alt="Dos cursores, un escritorio. Tú escribes tus notas. Él contesta a Anna en la ventana de al lado." width="100%" align="top"></a><a href="#words"><img src="../assets/readme/shared/cursors-desk.webp" alt="" width="100%" align="top"></a><a href="#words"><img src="../assets/readme/es/half-second.webp" alt="medio segundo. Mira la pantalla mientras todavía hablas. Eso tarda la primera palabra de su respuesta." width="100%" align="top"></a><a href="#words"><img src="../assets/readme/es/fuse.webp" alt="Cinco segundos para arrepentirte. Antes de algo que no se puede deshacer arde una mecha. Escape dos veces lo para todo." width="100%" align="top"></a><a href="#words"><img src="../assets/readme/shared/fuse-desk.webp" alt="" width="100%" align="top"></a><a href="#words"><img src="../assets/readme/es/point.webp" alt="Pregunta dónde. Te lo señala. Dibuja con fuego en tu pantalla, justo sobre lo que has preguntado." width="100%" align="top"></a><a href="#words"><img src="../assets/readme/shared/point-desk.webp" alt="" width="100%" align="top"></a><a href="#words"><img src="../assets/readme/es/memory.webp" alt="Sabe quién es Anna. Personas, programas y costumbres en frases normales. Léelas, cámbialas o quémalas." width="100%" align="top"></a><a href="#words"><img src="../assets/readme/shared/memory-page.webp" alt="" width="100%" align="top"></a><a href="#words"><img src="../assets/readme/es/voice.webp" alt="Tu voz se queda en casa. La voz se vuelve texto en tu propio ordenador. Los gestores de contraseñas se tapan en negro." width="100%" align="top"></a><a href="#words"><img src="../assets/readme/shared/hearth.webp" alt="" width="100%" align="top"></a></p>

## Instalación

Descárgalo, ábrelo y él te enseña el resto: te pide una clave de [Fireworks](https://app.fireworks.ai/settings/users/api-keys) y descarga los modelos de voz (unos 750 MB).

| | | |
| :--- | :--- | :--- |
| **macOS 14** | [Apple silicon](https://github.com/AnnenkovLabs/flamewake/releases/latest/download/flamewake-macos-arm64.dmg) · [Intel](https://github.com/AnnenkovLabs/flamewake/releases/latest/download/flamewake-macos-x64.dmg) | Arrástralo a Aplicaciones. La primera vez, abre Ajustes del Sistema > Privacidad y seguridad y pulsa **Abrir igualmente**. |
| **Windows 11** | [x64](https://github.com/AnnenkovLabs/flamewake/releases/latest/download/flamewake-windows-x64.exe) | Si Windows pregunta, pulsa **Más información** y luego **Ejecutar de todas formas**. |
| **Linux** | [x64](https://github.com/AnnenkovLabs/flamewake/releases/latest/download/flamewake-linux-x64.tar.gz) | Necesita [Hyprland](https://hypr.land) 0.57 o posterior. |

En Arch:

```bash
sudo pacman -S --needed base-devel webkit2gtk-4.1 pipewire vulkan-icd-loader
```

```bash
mkdir -p ~/.local && curl -fL https://github.com/AnnenkovLabs/flamewake/releases/latest/download/flamewake-linux-x64.tar.gz | tar -xzC ~/.local
```

<details>
<summary><b>Compilarlo tú mismo</b></summary>

<br>

En Arch:

```bash
sudo pacman -S --needed base-devel rust cmake clang npm shaderc vulkan-headers spirv-headers webkit2gtk-4.1 pipewire
```

```bash
git clone https://github.com/AnnenkovLabs/flamewake.git
cd flamewake
./install.sh
```

En macOS y Windows, con [Rust](https://rustup.rs), [CMake](https://cmake.org) y [Node.js](https://nodejs.org):

```bash
git clone https://github.com/AnnenkovLabs/flamewake.git
cd flamewake
npm --prefix ui ci
npm --prefix ui run build
cargo install --path . --locked
```

</details>

<a name="words"></a>

## Lo mismo en palabras

| | |
| :--- | :--- |
| **Su propio cursor** | Pulsa y escribe en su ventana mientras tú sigues en la tuya. Tu foco, tu teclado y tu portapapeles quedan como estaban. |
| **Mantén y habla** | Mantén Ctrl derecho, dilo y suelta. No hay modos: el mismo agente abre y pulsa cosas, escribe lo que dictas, trabaja en la terminal o juega. |
| **Rápido** | Lee la pantalla mientras todavía hablas. La primera palabra llega en medio segundo, y cada paso se ejecuta mientras sigue llegando el resto. |
| **Mira dos veces** | Antes de pulsar comprueba el sitio de cerca. Con 136 botones de 10 a 40 píxeles pasó del 60 al 94 por ciento de aciertos. |
| **La mecha** | Enviar, pagar y borrar esperan cinco segundos a la vista. Escape dos veces lo para todo en cualquier momento. |
| **Señala** | Círculos, flechas y líneas de fuego sobre tu pantalla. |
| **Te conoce** | La primera noche puede mirar qué programas y sitios usas, para abrir el correo donde lo tienes. Solo empieza si tú lo pulsas. |
| **Memoria** | Frases normales en archivos normales. Una nota vuelve sola cuando mencionas el tema. |
| **Oye el ordenador** | Pregunta qué han dicho en el vídeo y escucha lo que está sonando. |
| **Un límite de gasto** | Pagas a Fireworks lo que usa el modelo. A los 3 dólares por hora se detiene, y puedes mover ese límite. |

## Qué sale de tu ordenador

Tu voz no. Mientras Flamewake trabaja, el modelo en Fireworks recibe tus palabras, imágenes de la pantalla, títulos de ventanas, los atajos del escritorio y sus notas. Las ventanas de 1Password, KeePassXC y Bitwarden se tapan antes en negro, y puedes añadir más programas. Mientras descansa no se envía nada.

Flamewake entiende inglés, ruso y ucraniano. Su ventana habla siete idiomas.

[Cómo está hecho](../SPEC.md) · [Cómo se ve](../DESIGN.md) · [La ventana](../ROOM.md) · [El plugin de Hyprland](../PLUGIN.md) · [MPL-2.0](../../LICENSE)
