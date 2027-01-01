<div align="center">

[English](../../README.md) · **Русский** · [Українська](README.uk.md) · [Español](README.es.md) · [Português (Brasil)](README.pt-BR.md) · [日本語](README.ja.md) · [简体中文](README.zh-Hans.md)

</div>

<p><a href="#words"><img src="../assets/readme/ru/say.webp" alt="Flamewake. Скажи. Он сделает. Голосовой агент для твоего рабочего стола. У него свой курсор, поэтому твой свободен." width="100%" align="top"></a><a href="#words"><img src="../assets/readme/shared/desk.webp" alt="" width="100%" align="top"></a><a href="#words"><img src="../assets/readme/ru/cursors.webp" alt="Два курсора, один стол. Ты пишешь заметки. Он в соседнем окне отвечает Анне." width="100%" align="top"></a><a href="#words"><img src="../assets/readme/shared/cursors-desk.webp" alt="" width="100%" align="top"></a><a href="#words"><img src="../assets/readme/ru/half-second.webp" alt="полсекунды. Он смотрит на экран, пока ты ещё говоришь. Столько он думает до первого слова ответа." width="100%" align="top"></a><a href="#words"><img src="../assets/readme/ru/fuse.webp" alt="Пять секунд, чтобы передумать. Перед тем, что нельзя отменить, горит фитиль. Дважды Escape, и всё остановится." width="100%" align="top"></a><a href="#words"><img src="../assets/readme/shared/fuse-desk.webp" alt="" width="100%" align="top"></a><a href="#words"><img src="../assets/readme/ru/point.webp" alt="Спроси, где. Он покажет. Он рисует огнём прямо на экране, на том самом месте, о котором ты спросил." width="100%" align="top"></a><a href="#words"><img src="../assets/readme/shared/point-desk.webp" alt="" width="100%" align="top"></a><a href="#words"><img src="../assets/readme/ru/memory.webp" alt="Он знает, кто такая Анна. Люди, программы и привычки обычными фразами. Их можно прочитать, поправить и сжечь." width="100%" align="top"></a><a href="#words"><img src="../assets/readme/shared/memory-page.webp" alt="" width="100%" align="top"></a><a href="#words"><img src="../assets/readme/ru/voice.webp" alt="Голос остаётся дома. Речь становится текстом на твоём компьютере. Окна менеджеров паролей закрашены чёрным." width="100%" align="top"></a><a href="#words"><img src="../assets/readme/shared/hearth.webp" alt="" width="100%" align="top"></a></p>

## Установка

Скачай, открой, и дальше он всё покажет сам: попросит ключ [Fireworks](https://app.fireworks.ai/settings/users/api-keys) и загрузит модели для речи (около 750 МБ).

| | | |
| :--- | :--- | :--- |
| **macOS 14** | [Apple silicon](https://github.com/AnnenkovLabs/flamewake/releases/latest/download/flamewake-macos-arm64.dmg) · [Intel](https://github.com/AnnenkovLabs/flamewake/releases/latest/download/flamewake-macos-x64.dmg) | Перетащи его в «Программы». При первом запуске открой «Системные настройки» > «Конфиденциальность и безопасность» и нажми **Всё равно открыть**. |
| **Windows 11** | [x64](https://github.com/AnnenkovLabs/flamewake/releases/latest/download/flamewake-windows-x64.exe) | Если Windows переспросит, нажми **Подробнее**, а затем **Выполнить в любом случае**. |
| **Linux** | [x64](https://github.com/AnnenkovLabs/flamewake/releases/latest/download/flamewake-linux-x64.tar.gz) | Нужен [Hyprland](https://hypr.land) 0.57 или новее. |

На Arch:

```bash
sudo pacman -S --needed base-devel webkit2gtk-4.1 pipewire vulkan-icd-loader
```

```bash
mkdir -p ~/.local && curl -fL https://github.com/AnnenkovLabs/flamewake/releases/latest/download/flamewake-linux-x64.tar.gz | tar -xzC ~/.local
```

<details>
<summary><b>Собрать самому</b></summary>

<br>

На Arch:

```bash
sudo pacman -S --needed base-devel rust cmake clang npm shaderc vulkan-headers spirv-headers webkit2gtk-4.1 pipewire
```

```bash
git clone https://github.com/AnnenkovLabs/flamewake.git
cd flamewake
./install.sh
```

На macOS и Windows, с [Rust](https://rustup.rs), [CMake](https://cmake.org) и [Node.js](https://nodejs.org):

```bash
git clone https://github.com/AnnenkovLabs/flamewake.git
cd flamewake
npm --prefix ui ci
npm --prefix ui run build
cargo install --path . --locked
```

</details>

<a name="words"></a>

## То же самое словами

| | |
| :--- | :--- |
| **Свой курсор** | Он нажимает и печатает в своём окне, пока ты работаешь в своём. Фокус, раскладка и буфер обмена остаются твоими. |
| **Зажми и говори** | Зажми правый Ctrl, скажи и отпусти. Режимов нет: один и тот же агент открывает и нажимает, записывает под диктовку, работает в терминале или играет в игру. |
| **Быстро** | Он читает экран, пока ты ещё говоришь. Первое слово приходит примерно через полсекунды, а каждый шаг выполняется, пока остальной ответ ещё идёт. |
| **Смотрит дважды** | Перед нажатием он ещё раз проверяет место вблизи. На 136 кнопках размером от 10 до 40 пикселей попаданий стало 94 процента вместо 60. |
| **Фитиль** | Отправка, оплата и удаление пять секунд ждут у тебя на виду. Дважды Escape в любой момент останавливает всё. |
| **Показывает** | Круги, стрелки и линии огнём прямо на экране. |
| **Знакомится с тобой** | В первый вечер он может посмотреть, какими программами и сайтами ты пользуешься, чтобы почта открывалась там, где она у тебя есть. Начинает только по твоему нажатию. |
| **Память** | Обычные фразы в обычных файлах. Заметка вспоминается сама, когда ты об этом заговорил. |
| **Слышит компьютер** | Спроси, что сказали в видео, и он послушает то, что сейчас играет. |
| **Предел расходов** | Ты платишь Fireworks за то, что потратила модель. На 3 долларах в час он остановится, и этот предел можно сдвинуть. |

## Что уходит с компьютера

Голос не уходит. Пока Flamewake работает, модель в Fireworks получает твои слова, снимки экрана, заголовки окон, сочетания клавиш рабочего стола и его заметки. Окна 1Password, KeePassXC и Bitwarden сначала закрашиваются чёрным, и можно добавить другие программы. Пока он отдыхает, ничего не отправляется.

Flamewake понимает английский, русский и украинский. Его окно говорит на семи языках.

[Как он устроен](../SPEC.md) · [Как он выглядит](../DESIGN.md) · [Окно](../ROOM.md) · [Плагин для Hyprland](../PLUGIN.md) · [MPL-2.0](../../LICENSE)
