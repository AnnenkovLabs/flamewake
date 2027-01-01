# Flamewake: how it looks and feels

Flamewake is fire that learned manners: alive, warm, exact, and gone when nobody needs it.

## The one rule: temperature is meaning

Everything in the product is one substance at different temperatures. Heat always says the same thing, so nobody has to learn it.

| Temperature | Colour | Means |
|---|---|---|
| white | `#FFF4DC` | happening this moment, may still change |
| gold | `#FFC06A` | just happened |
| flame | `#FF7A2F` | alive, the agent, what can be pressed |
| ember | `#D9480F` | cooling, seconds ago |
| coal | `#7A1B0C` | nearly out |
| ash | `#A8978B` | past, secondary |
| gas blue | `#6FB1FF` | one use only: Flamewake needs YOU. A hearth burning blue is the only alarm |

Surfaces: char `#0B0706` (window), soot `#140D0A` (cards, chips), bark `#1F1511` (raised, fields). Main text `#F8ECE1`. Hairlines `rgba(255,196,150,.10)`. There is no light theme: a hearth is dark. On the desktop everything must read on white pages and on black terminals.

Light behaves like light. A flame near an edge lights that edge: the hairline of a chip, a card or a button is brighter on the side of the nearest flame. This replaces shadows, gradients on surfaces and glows around boxes.

Things are made by heat and end by heat. They appear by condensing out of fire and leave by burning away along a ragged bright edge. Nothing fades or slides in from a side for decoration.

Molten things are liquid. Two hot bodies that come near each other pull together, join, and let go with a thin neck, like drops. Text inside always stays sharp.

## Letters

One family: **Geologica** (variable: weight, sharpness `SHRP`, slant; Latin and Cyrillic; OFL, bundled). Hot text is soft, cooled text is sharp: words that may still change have `SHRP 0` and weight 450 and are white to gold, words that are fixed have `SHRP 100` and weight 400 in the main text colour. A word cools in 450 ms. Sizes: 13 labels, 15 interface, 17 words on the desktop, 21 the user's words in the window, 34 and 56 titles with weight 300. Numbers are tabular. No italics, no capitals for labels.

## On the desktop

Drawn by one transparent surface on the GPU. When nothing moves, no frame is drawn. When nothing is shown, the surface does not exist.

### The spark: the agent's own pointer

Not an arrow with a colour. A blade of fire: a curved tongue whose sharp tip, upper left, is exactly the point it clicks. 30 px long. White at the tip, through gold and flame to a coal edge, with a 1.25 px char outline so it stands on white. Inside, the fire flows slowly from the tip to the tail.

- **Moving.** The body stretches along the direction of flight, up to 2.4 times at full speed, and the tip stays perfectly sharp. Behind it burns the path of the last 140 ms as a ribbon of flame that thins and tears into tongues. Sparks fly off when it accelerates or turns and fall with a little gravity. The stretch, the ribbon and real accumulated motion blur make 60 ms of travel read as a strike.
- **Press.** The blade flattens by 14 percent for 90 ms, and one ring of heat leaves the point, 4 to 30 px in 240 ms. Fast presses give separate rings. While the button is held the blade is white and drips embers; on release it springs back once.
- **Typing.** Every batch of characters throws two to five tiny sparks upward and lights the tip.
- **Waiting.** The blade draws itself together into a round coal that breathes every 4 s.
- **What it is doing** stands next to it on a small chip of soot, 13 px. The chip trails the spark by a soft spring (90 ms behind), so it feels carried. The side near the spark is lit.
- **Home.** When work is over for 2 s it flies back to the hearth in an arc and is swallowed like a drop.

### The hearth: what Flamewake is doing now

Bottom centre of the screen. Nothing is there while it rests.

- **Listening.** The moment the key goes down, within one frame, a low wave of heat runs outwards along the bottom edge of the screen and a flame stands up, 64 px. Its height and unrest are the voice. Two narrow slits of white light open in it: eyes. They blink now and then. This face is the whole character of the product. No mouth, no limbs, no emoji.
- **Thinking.** The flame tightens, rises, goes whiter and spins around its axis.
- **Working.** The flame sinks to a low bed of coals 24 px high, and the eyes follow the spark.
- **Waiting.** Coals that breathe every 4 s. Eyes closed.
- **Needs you.** Blue flame, eyes on the user's own pointer side (up), and the sentence on a chip.
- **Stopped** (Escape twice). Everything goes out in 160 ms: flames collapse, one curl of smoke. It must feel like a hand closing over a candle.

### Speed the user feels

The model needs half a second. The fire never does.

1. Key down: flame in the next frame.
2. First understood syllable: the spark tears off the hearth as a drop and hovers above it, awake. The hand is already moving before the plan exists.
3. First word of the plan: it leans and starts towards the middle of the window that will be used. When the exact point arrives, it bends its flight there without stopping.
4. It leaves fast and arrives soft. Ribbon and blur cover the distance, the ring lands together with the real press.
5. Words on the screen never wait for the final text: they arrive hot and cool down when they are certain.

None of this may lie: the spark never shows a press that did not happen, and nothing looks done before it is done.

### Words

Above the hearth, on a soot chip, at most 720 px and two lines. Each new word lands white, soft and 2 px low, and cools into place. Old lines burn away at the left. A finished phrase stays 1.2 s and is drawn down into the hearth: it feeds the fire.

### The fuse: five seconds to change your mind

Before something that cannot be undone, a chip with the act ("Отправляю Саше") buds from the hearth. Its own outline is the fuse: a white burning point runs along the edge and leaves a dark charred line behind. Next to the act: two small key caps "Esc Esc" and the word "отменить". When it burns out, the chip flashes once and goes. When cancelled, the point is snuffed with smoke, and the chip crumbles down.

### Marks and answers

A circle, box, arrow or line is drawn by a burning point in 300 ms, leaves a white line that cools to flame, and then stands still. What the agent answers stands in the middle above the hearth on pure black, 20 px, at most 680 px wide. It is shown while the model is still writing: each line runs in from the right edge to the left, hot where it enters and cooling on its way, and the next line begins when the one above it is a third in. Four lines take about 0.7 s. The box grows with the words, and only whole words are shown, so no word ever jumps to another line. An answer goes away after 4 s and 60 ms for every letter, or when the next one comes. Notes of the agent stay in the lower right corner, at most 420 px wide, and are printed in the same way. In calm mode the words simply stand there.

### Calm mode

Setting "Спокойно", on by itself when the system asks for less motion: no particles, ribbon, blur or breathing. The spark, the coals, the fuse and the colours stay. Everything must be understandable this way.

## The window: the hearth room

980 by 680, at least 720 by 560. No sidebar and no cards in a grid. The window is a dark room with a fire at the bottom, and heat rises.

- **The fire** burns along the bottom edge on the whole width, drawn live, low when idle, and it behaves like the hearth on the desktop: voice, thinking, working, blue.
- **The talk** rises from it. The newest thing is nearest to the fire and hot, older things rise and cool to ash. The user's words are large. Under them, what Flamewake does, one short line each, the current one burning. Finished steps fold into one line: "Сделано: 7 шагов за 12 с". A press opens them.
- **At the fire** there are the field "Сказать или написать", and the round molten button. Holding it talks. Around it the other actions bud out as drops when needed (stop, microphone, clear), and melt back in.
- **At the top**, three words: Беседа, Память, Настройки. The current one is hot. Changing the room sends a wave of heat from the pressed word through the whole window.
- **Memory** is a plain list of sentences that can be edited in place, with "Забыть", which burns the line away. Below it: words Flamewake should know how to spell.
- **Settings** are rows with a sentence each, grouped: Голос, Расходы, Приватность, Вид, Голова, Запуск. Every change works at once. There is no save button and no raw configuration.

Components: `distortion-waves` for changing rooms and steps, `metal-fx` as molten metal on the main button and the name, `liquid-gooey` for the drops. They use our colours, not their presets. One wave at a time, one piece of metal per view.

While the user's keyboard is in this window, ordinary answers appear in the talk and not on the desktop. Marks tied to a point stay on the desktop.

### First evening

Five steps, no tour.

1. **Dark.** A single spark in the black window follows the pointer. "Просто скажите." The language, and the button "Разжечь". Pressing it sends the first wave and the fire stands up.
2. **Голова.** One field for the Fireworks key, a link to the page where it is made, one sentence on what leaves the computer and what it costs. It is checked at once with a real request. A wrong key says what is wrong.
3. **Знакомство.** Flamewake looks at which programs and sites the user really uses and writes notes about them. It starts only with the user's click, says what it is looking at, and every note can be edited or forgotten at once. "Пропустить" is always there.
4. **Слух.** The flame moves with the voice of the user. Microphone, the key to hold. The step is done when the user has held it and said something, and the words stand in the air.
5. **Руки.** What the system still has to allow, each with its button and a live state. Then "Первое дело": hold the key and say "Открой терминал". The window steps aside and the real spark does it.

## Words of the interface

Short, plain, warm, no exclamation marks, no jokes in errors. Flamewake speaks of itself as "я" only in answers. Buttons say what happens: "Забыть", "Проверить ключ". An error says what happened and what to do. Never an em dash. Russian, Ukrainian and English are written separately, not translated word by word.

## What would make it cheap

Orange gradients on boxes, glow around everything, constant motion, a flame picture instead of a living one, particles without a cause, sounds, confetti, fire behind text that has to be read. Every flame on the screen has a reason that can be said in one sentence.
