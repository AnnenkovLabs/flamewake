<div align="center">

[English](../../README.md) · [Русский](README.ru.md) · **Українська** · [Español](README.es.md) · [Português (Brasil)](README.pt-BR.md) · [日本語](README.ja.md) · [简体中文](README.zh-Hans.md)

</div>

<p><a href="#words"><img src="../assets/readme/uk/say.webp" alt="Flamewake. Скажи. Він зробить. Голосовий агент для твого робочого столу. Він має свій курсор, тож твій вільний." width="100%" align="top"></a><a href="#words"><img src="../assets/readme/shared/desk.webp" alt="" width="100%" align="top"></a><a href="#words"><img src="../assets/readme/uk/cursors.webp" alt="Два курсори, один стіл. Ти пишеш нотатки. Він у сусідньому вікні відповідає Анні." width="100%" align="top"></a><a href="#words"><img src="../assets/readme/shared/cursors-desk.webp" alt="" width="100%" align="top"></a><a href="#words"><img src="../assets/readme/uk/half-second.webp" alt="пів секунди. Він дивиться на екран, поки ти ще говориш. Стільки він думає до першого слова відповіді." width="100%" align="top"></a><a href="#words"><img src="../assets/readme/uk/fuse.webp" alt="П'ять секунд, щоб передумати. Перед тим, чого не скасувати, горить ґніт. Двічі Escape, і все зупиниться." width="100%" align="top"></a><a href="#words"><img src="../assets/readme/shared/fuse-desk.webp" alt="" width="100%" align="top"></a><a href="#words"><img src="../assets/readme/uk/point.webp" alt="Спитай, де. Він покаже. Він малює вогнем просто на екрані, на тому місці, про яке ти спитав." width="100%" align="top"></a><a href="#words"><img src="../assets/readme/shared/point-desk.webp" alt="" width="100%" align="top"></a><a href="#words"><img src="../assets/readme/uk/memory.webp" alt="Він знає, хто така Анна. Люди, програми та звички звичайними фразами. Їх можна прочитати, виправити і спалити." width="100%" align="top"></a><a href="#words"><img src="../assets/readme/shared/memory-page.webp" alt="" width="100%" align="top"></a><a href="#words"><img src="../assets/readme/uk/voice.webp" alt="Голос лишається вдома. Мова стає текстом на твоєму комп'ютері. Вікна менеджерів паролів зафарбовані чорним." width="100%" align="top"></a><a href="#words"><img src="../assets/readme/shared/hearth.webp" alt="" width="100%" align="top"></a></p>

## Встановлення

На Linux з [Hyprland](https://hypr.land) 0.57 або новішим:

```bash
git clone https://github.com/AnnenkovLabs/flamewake.git
cd flamewake
./install.sh
```

Потім відкрий **Flamewake** у меню програм. Він попросить ключ [Fireworks](https://app.fireworks.ai/settings/users/api-keys), завантажить моделі для мови (близько 750 МБ) і покаже решту.

<details>
<summary><b>Що потрібно для збірки на Arch</b></summary>

<br>

```bash
sudo pacman -S --needed base-devel rust cmake clang npm shaderc vulkan-headers spirv-headers webkit2gtk-4.1 pipewire
```

</details>

<details>
<summary><b>macOS 14 і Windows 11</b></summary>

<br>

Ці версії ще ранні, їх збирають вручну за допомогою [Rust](https://rustup.rs) і [Node.js](https://nodejs.org):

```bash
git clone https://github.com/AnnenkovLabs/flamewake.git
cd flamewake
npm --prefix ui ci
npm --prefix ui run build
cargo install --path . --locked
```

</details>

<a name="words"></a>

## Те саме словами

| | |
| :--- | :--- |
| **Свій курсор** | Він натискає і друкує у своєму вікні, поки ти працюєш у своєму. Фокус, розкладка і буфер обміну лишаються твоїми. |
| **Затисни й говори** | Затисни правий Ctrl, скажи і відпусти. Режимів немає: той самий агент відкриває і натискає, записує під диктовку, працює в терміналі або грає у гру. |
| **Швидко** | Він читає екран, поки ти ще говориш. Перше слово приходить приблизно за пів секунди, а кожен крок виконується, поки решта відповіді ще надходить. |
| **Дивиться двічі** | Перед натисканням він ще раз перевіряє місце зблизька. На 136 кнопках розміром від 10 до 40 пікселів влучань стало 94 відсотки замість 60. |
| **Ґніт** | Надсилання, оплата і видалення п'ять секунд чекають у тебе на очах. Двічі Escape будь-якої миті зупиняє все. |
| **Показує** | Кола, стрілки та лінії вогнем просто на екрані. |
| **Знайомиться з тобою** | Першого вечора він може подивитися, якими програмами і сайтами ти користуєшся, щоб пошта відкривалася там, де вона в тебе є. Починає лише з твого натискання. |
| **Пам'ять** | Звичайні фрази у звичайних файлах. Нотатка згадується сама, коли ти про це заговорив. |
| **Чує комп'ютер** | Спитай, що сказали у відео, і він послухає те, що зараз грає. |
| **Межа витрат** | Ти платиш Fireworks за те, що витратила модель. На 3 доларах за годину він зупиниться, і цю межу можна посунути. |

## Що залишає комп'ютер

Голос не залишає. Поки Flamewake працює, модель у Fireworks отримує твої слова, знімки екрана, заголовки вікон, сполучення клавіш робочого столу і його нотатки. Вікна 1Password, KeePassXC і Bitwarden спершу зафарбовуються чорним, і можна додати інші програми. Поки він відпочиває, нічого не надсилається.

Flamewake розуміє англійську, російську та українську. Його вікно говорить сімома мовами.

[Як він влаштований](../SPEC.md) · [Який він на вигляд](../DESIGN.md) · [Вікно](../ROOM.md) · [Плагін для Hyprland](../PLUGIN.md) · [MPL-2.0](../../LICENSE)
