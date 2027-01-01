<h1 align="center"><img src="media/cover-fr.svg" width="100%" alt="Neural Piano"></h1>

<p align="center"><a href="https://piano.horiop.org/fr"><b>▶ Jouer en ligne</b></a>　·　<a href="media/film.mp4"><b>Film · 24 s</b></a>　·　<a href="KITS.md"><b>↓ Téléchargements</b></a>　·　<a href="assets/selected.nh"><b>Poids · 5,4 ko</b></a>　·　<a href="training/README.md"><b>Entraînement</b></a>　·　<a href="ECOSYSTEM.md"><b>MCP + Godot</b></a>　·　<a href="README.md"><b>English</b></a></p>

**Neural Piano** est un piano gratuit sur le Web, sous Windows et, à titre expérimental, sous Linux. Jouez avec votre clavier ou branchez un instrument MIDI. Un petit réseau neuronal façonne la frappe du marteau. Le moteur physique en Rust fait vibrer les cordes et laisse la note s’éteindre.

<p align="center"><b>Jouer en ligne</b>　<a href="https://piano.horiop.org/">English</a> · <a href="https://piano.horiop.org/fr">Français</a> · <a href="https://piano.horiop.org/de">Deutsch</a> · <a href="https://piano.horiop.org/ja">日本語</a> · <a href="https://piano.horiop.org/zh-hans">简体中文</a> · <a href="https://piano.horiop.org/es">Español</a> · <a href="https://piano.horiop.org/pt-br">Português (Brasil)</a></p>

[![Écouter le Clair de lune sur le Yamaha C5](media/listen-fr.svg)](media/clair-de-lune.mp3)

**Suivez la main gauche.** Quand la basse change, entendez-vous encore l’accord précédent sous les triolets ?　[Écouter Rive sur le droit Meta](media/rive.mp3)

<img src="media/rule.svg" width="100%" alt="">

## Studio　/　Quatre pianos sous les doigts

![Studio · Yamaha C5 · MIDI](media/studio-r10-fr.png)

**Essayer sans installer** · [Écouter Beethoven](https://piano.horiop.org/fr) ou [ouvrir le Studio](https://piano.horiop.org/fr#studio). Commencez à volume modéré. Pour garder le son de votre piano numérique, choisissez MIDI seul dans Pratiquer. [Versions hors ligne et sources](KITS.md)

Le Studio s’ouvre sur le **Yamaha C5**. Rejouez la même phrase sur le C3, le droit Meta et le Disklavier. Changez de toucher ou de salle. Sur le Web et sous Windows, vous pouvez enregistrer votre jeu et l’exporter en MIDI ou en WAV. Le son est calculé sur votre appareil.

**Comment naît une note ?** Sélectionnez **ⓘ** dans la barre du haut pour identifier l’instrument et le moteur actifs. Suivez le trajet d’une frappe, du marteau neuronal aux cordes qui vibrent. Dans les applications Windows et Linux, **F1** ouvre la même fiche.

[Web · Windows · Linux](KITS.md)　·　[Voir le film](media/film.mp4)　·　[Origine des banques](media/instruments.md)

### Écouter　/　Pratiquer

<p><img src="media/listen.jpg" width="49%" alt="Beethoven · Yamaha C5"> <img src="media/practice.jpg" width="49%" alt="MIDI · Guide de pratique"></p>

Écoutez Beethoven, Bach ou Chopin. Ralentissez quelques mesures et suivez les touches éclairées. Pour garder le son de votre piano numérique, activez **MIDI seul** dans Pratiquer. Le guide continue de défiler.

**Dix autres instruments en exploration.** Rhodes, Wurlitzer, vibraphone, harpe, basse, guitare, grosse caisse, caisse claire, tom et bongos. Les touches claires indiquent le registre disponible. Les pédales de piano y sont inactives.

<img src="media/rule.svg" width="100%" alt="">

## À l’oreille　/　Même note, trois moteurs

Un do sur le **piano droit Meta**, joué à la vélocité 85. La pédale descend à mi-course à 180 ms. La touche remonte à 440 ms et la pédale à 950 ms. Chaque fichier conserve son niveau d’origine.

| Écoute | Ce qui change |
|---|---|
| [▶ CX–36H](media/reference.wav) | Référence du Studio. Écoutez la fin de la note. |
| [▶ K](media/k.wav) | Profil stéréo W et mémoire par touche. La mémoire s’évalue sur des répétitions. |
| [▶ V39BT](media/bt.wav) | Tenue calibrée sur 63 touches du droit Meta. |

Comparez au casque, puis en mono. Une note isolée et des volumes différents ne permettent pas de classer ces moteurs. Le Disklavier propose CX et BT.

<img src="media/rule.svg" width="100%" alt="">

## Lisière　/　Une bande-son qui suit le jeu

![Lisière · Le lac de verre · Godot](media/lisiere.png)

Au bord du lac, la luciole avance au son du C5, de la harpe et du vibraphone. Quand elle descend les rapides, la guitare, la basse et les percussions prennent le relais. Dans *Les quatre rives*, Godot change la musique avec le parcours.

### MCP　/　Composer et réécouter

**[▶ Écouter Plané · 24 s](media/plane.wav)**　Le piano reste identique. Dans les quatre dernières mesures, la harpe répond au motif et le vibraphone descend. Ce travail d’arrangement a été réalisé avec un agent et le serveur MCP local.

Avec un client qui accepte l’audio, un agent peut écrire des pistes, écouter un rendu et comparer deux prises. Le jeu lit les morceaux préparés sans agent connecté. Le [kit Godot R3](KITS.md) inclut Les quatre rives et Plané. [Détails des intégrations](ECOSYSTEM.md)

<img src="media/rule.svg" width="100%" alt="">

## Sous le couvercle　/　Du MIDI aux cordes

![Touche, marteau, cordes et sortie stéréo](media/action-fr.svg)

Les deux réseaux du marteau tiennent dans un fichier de **5 445 octets**. Une table distincte couvre 88 touches et 127 vélocités, soit 11 176 combinaisons. À chaque frappe, le réseau tient aussi compte des pédales et de la frappe précédente. Le modèle physique prolonge les vibrations au fil du jeu. Chaque piano possède sa propre banque acoustique.

Les sources comprennent le moteur Rust, le marteau neuronal et la banque Meta. Les applications Windows et Linux sont proposées sous forme compilée. Le code de leur interface et le SDK RUI ne sont pas fournis.

### Rendre votre première note

Le dépôt fournit le moteur et le **droit Meta**. Depuis la racine d’une copie neuve, avec Python 3.12+ et Rust stable compatible avec l’édition 2024, lancez les commandes suivantes.

```sh
python -B training/package.py
python -B tools/table.py
python -B tools/phrase.py
cargo run --locked --release --bin render -- note.events note.wav
```

Ouvrez **note.wav** pour retrouver la référence CX–36H. Pour votre morceau, convertissez un fichier piano avec `python tools/midi.py morceau.mid morceau.events`. Passez ce fichier au moteur et choisissez un nouveau nom WAV. Ajoutez `--features k` ou `--features bt` séparément avant `--bin`.

[Rust](examples/note.rs)　·　[C / Windows](examples/piano.c)　·　[JavaScript](examples/jeu.js)　·　[Guide d’intégration](examples/README.md)

### Entraîner le marteau et étudier un autre piano

Commencez par [l’atelier GPU](training/WORKSHOP.md). Il apprend à retrouver les commandes de la table. Le [protocole de 48 frappes](training/capture/README.md) propose une prise de mesures pour un autre instrument. Les poids exportés et la table sont reproductibles à l’octet près. Refaire tout l’entraînement depuis les prises brutes exige encore des données de travail exclues de ce dépôt.

[Architecture](MODEL.md)　·　[Recette d’entraînement](training/README.md)　·　[Mesures et limites](ECOSYSTEM.md)　·　[Bibliographie](RECHERCHES.md)

<img src="media/rule.svg" width="100%" alt="">

## Un instrument à transmettre

J’ai créé Neural Piano pour que chacun puisse jouer gratuitement, comprendre comment fonctionne un instrument et construire le sien.

Je souhaite que les connaissances, les modèles et les outils développés au cours de ce projet puissent profiter à tous. Chacun doit pouvoir les étudier, les améliorer et les intégrer à ses propres créations.

À terme, je souhaite transmettre ce projet à une association à but non lucratif afin de préserver durablement cette vocation.

Je ne suis pas un pianiste expérimenté. Si vous jouez, j’aimerais savoir comment le clavier répond et à quel moment le son vous paraît moins naturel. [Me faire un retour](CONTRIBUTING.md).

**Sajid Latreche**　·　[neural-piano@horiop.org](mailto:neural-piano@horiop.org)

[Code Apache 2.0](LICENSES/Apache-2.0.txt)　·　[Modèles et documentation](RIGHTS.md)　·　[Crédits](CREDITS.md)　·　[Médias](MEDIA.md)　·　[Contribuer](CONTRIBUTING.md)　·　[Citer](CITATION.cff)


[CC BY 4.0 · Musiques et illustrations originales de Lisière](RIGHTS.md) · [Sajid Latreche](CREDITS.md)
