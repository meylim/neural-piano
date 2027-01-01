<h1 align="center"><img src="media/cover-en.svg" width="100%" alt="Neural Piano"></h1>

<p align="center"><a href="https://piano.horiop.org/"><b>▶ Play online</b></a>　·　<a href="media/film.mp4"><b>Film · 24s</b></a>　·　<a href="KITS.md"><b>↓ Downloads</b></a>　·　<a href="assets/selected.nh"><b>Weights · 5.4 kB</b></a>　·　<a href="training/README.md"><b>Training</b></a>　·　<a href="ECOSYSTEM.md"><b>MCP + Godot</b></a>　·　<a href="README.fr.md"><b>Français</b></a></p>

**Neural Piano** is a free piano for the browser, Windows and Linux (experimental). Play it from your computer keyboard or plug in a MIDI instrument. A small neural network shapes the hammer strike. A physical model in Rust lets the strings ring and fade.

<p align="center"><b>Play online</b>　<a href="https://piano.horiop.org/">English</a> · <a href="https://piano.horiop.org/fr">Français</a> · <a href="https://piano.horiop.org/de">Deutsch</a> · <a href="https://piano.horiop.org/ja">日本語</a> · <a href="https://piano.horiop.org/zh-hans">简体中文</a> · <a href="https://piano.horiop.org/es">Español</a> · <a href="https://piano.horiop.org/pt-br">Português (Brasil)</a></p>

[![Play the Moonlight Sonata on the Yamaha C5](media/listen-en.svg)](media/clair-de-lune.mp3)

**Follow the left hand.** When the bass changes, can you still hear the previous chord under the triplets?　[Listen to Rive on the Meta upright](media/rive.mp3)

<img src="media/rule.svg" width="100%" alt="">

## Studio　/　Four pianos at your fingertips

![Studio · Yamaha C5 · MIDI](media/studio-r10-en.png)

**Play in your browser** · [Listen to Beethoven](https://piano.horiop.org/) or [open Studio](https://piano.horiop.org/#studio). Start at a moderate level. Prefer your own digital piano? Choose MIDI only in Practice. [Offline builds and source](KITS.md)

Studio opens on the **Yamaha C5**. Play the same phrase on the C3, the Meta upright and the Disklavier. Adjust the touch or room. The Web and Windows editions can record and export MIDI or WAV. Audio is rendered on your device.

**How does a note take shape?** Select **ⓘ** in the top bar to see which instrument and engine you’re using. Follow a keystroke from the neural hammer to the vibrating strings. In the Windows and Linux apps, **F1** opens the same panel.

[Web · Windows · Linux](KITS.md)　·　[Watch the film](media/film.mp4)　·　[Instrument sources](media/instruments.md)

### Listen　/　Practice

<p><img src="media/listen.jpg" width="49%" alt="Beethoven · Yamaha C5"> <img src="media/practice.jpg" width="49%" alt="MIDI · Practice guide"></p>

Start with Beethoven, Bach or Chopin. Slow down a few bars and follow the lit keys. To hear your own digital piano, turn on **MIDI only** in Practice. The visual guide keeps moving.

**Ten experimental instruments.** Rhodes, Wurlitzer, vibraphone, harp, bass, guitar, kick, snare, tom and bongos. The lighter keys show the playable range. Piano pedals are inactive for these instruments.

<img src="media/rule.svg" width="100%" alt="">

## Listening room　/　One note, three engines

Middle C on the **Meta upright**, velocity 85. Half pedal at 180 ms, key up at 440 ms, pedal up at 950 ms. Each file retains its original level.

| Listen | What changes |
|---|---|
| [▶ CX–36H](media/reference.wav) | Studio reference. Listen to the tail. |
| [▶ K](media/k.wav) | W stereo profile and per-key memory. Repeated notes are needed to judge memory. |
| [▶ V39BT](media/bt.wav) | Sustain calibrated on 63 keys of the Meta upright. |

Try headphones, then mono. One isolated note at different levels cannot establish a preference. Disklavier supports CX and BT.

<img src="media/rule.svg" width="100%" alt="">

## Lisière　/　A score that follows the player

![Lisière · Le lac de verre · Godot](media/lisiere.png)

On the lakeshore, the firefly moves to a C5, harp and vibraphone. Guitar, bass and drums take over as it descends the rapids. In *Les quatre rives*, Godot changes the music as you move.

### MCP　/　Compose and listen back

**[▶ Listen to Plané · 24s](media/plane.wav)**　The piano part stays the same. In the last four bars, the harp answers the motif and the vibraphone descends. An agent and the local MCP server were used to arrange this version.

With an audio-capable client, an agent can write tracks, listen to a render and compare two takes. The game plays prepared music without a connected agent. The [Godot R3 kit](KITS.md) includes Les quatre rives and Plané. [Integration notes](ECOSYSTEM.md)

<img src="media/rule.svg" width="100%" alt="">

## Under the lid　/　From MIDI to strings

![Key, hammer, strings and stereo output](media/action-en.svg)

The hammer’s two learned components fit in a **5,445-byte** file. A separate table covers 88 keys at 127 velocities, or 11,176 combinations. At each strike, the network also takes the pedals and the previous strike into account. The physical model carries the vibrations forward as you play. Each piano has its own acoustic bank.

The source package includes the Rust engine, the neural hammer and the Meta piano bank. Windows and Linux applications are distributed as binaries. Their user interface source code and the RUI SDK are not included.

### Render your first note

This repository ships the engine and **Meta upright**. From the root of a fresh checkout, use Python 3.12+ and a stable Rust toolchain supporting edition 2024.

```sh
python -B training/package.py
python -B tools/table.py
python -B tools/phrase.py
cargo run --locked --release --bin render -- note.events note.wav
```

Open **note.wav** to hear CX–36H. To play your own piano score, run `python tools/midi.py piece.mid piece.events`. Pass the events to the renderer with a new WAV filename. Add either `--features k` or `--features bt` before `--bin` for the other engines.

[Rust](examples/note.rs)　·　[C / Windows](examples/piano.c)　·　[JavaScript](examples/jeu.js)　·　[Integration guide](examples/README.md)

### Train the hammer and study another piano

Start with the [GPU workshop](training/WORKSHOP.md) to learn the control table. The [48-strike protocol](training/capture/README.md) describes a capture session for a new instrument. The exported weights and table rebuild byte for byte. Full training from raw recordings still requires working data outside this repository.

[Architecture](MODEL.md)　·　[Training recipe](training/README.md)　·　[Measurements and limits](ECOSYSTEM.md)　·　[References](RECHERCHES.md)

<img src="media/rule.svg" width="100%" alt="">

## An instrument to pass on

I created Neural Piano with a simple goal in mind. I want anyone to be able to play for free, understand how an instrument works and build their own.

I want everyone to benefit from the knowledge, models and tools developed through this project. Anyone should be able to study them, improve them and use them in their own creations.

In time, I hope to entrust this project to a nonprofit association so it can carry that mission forward for years to come.

I’m still learning the piano. If you play, I’d love to know how the keys respond and where the sound feels unnatural. [Tell me what you heard](CONTRIBUTING.md).

**Sajid Latreche**　·　[neural-piano@horiop.org](mailto:neural-piano@horiop.org)

[Apache 2.0 code](LICENSES/Apache-2.0.txt)　·　[Models and docs](RIGHTS.md)　·　[Credits](CREDITS.md)　·　[Media](MEDIA.md)　·　[Contribute](CONTRIBUTING.md)　·　[Cite](CITATION.cff)


[CC BY 4.0 · Original music and Lisière artwork](RIGHTS.md) · [Sajid Latreche](CREDITS.md)
