# Studio · MIDI · MCP · Godot

[Back to the piano](README.md) · [Kits](KITS.md) · [Français](#français) · [Accueil en français](README.fr.md)

| Where to start | What you can do |
|---|---|
| Web · Windows | Listen, practice, play via MIDI and record. Studio opens on the Yamaha C5. |
| Rust | The engine in this repository loads the Meta upright. The [examples](examples/README.md) also list prerequisites for C and JavaScript. |
| MCP | An optional server lets an agent write a score, render tracks and revise an arrangement. The musician can listen to the alternatives. |
| Godot | The game plays prepared tracks. Events along the route control playback and transitions. |

## Deux battements · Plané

[Listen to Plané](media/plane.wav) · 90 BPM · piano, harp, Rhodes and vibraphone. The agent compared two loudness-matched passages in mono at 16 kHz. It could recognize its own arrangement. These votes do not measure human preference. *Les quatre rives* R3 includes Plané.

### Historical measurements and limits · RC1

The reference engine rendered a 2.95-second note in stereo at 48 kHz. All three engines used the same events. Five Rust tests and three MIDI tests passed on the Windows development PC. The exported hammer and all 11,176 reconstructed controls matched the repository data byte for byte.

The optimized Web players preserved the first four seconds of Beethoven across 14 instruments. The latest historical trial took about 6.5 to 7.3 seconds to prepare a score on the experimental percussion instruments. An earlier run reached 28.5 seconds. Preparation time is separate from keyboard latency. Physical latency and listener preference remain unverified.

### Release 1.0

The Web, Windows and Linux players add up to 12 dB of gain with a stereo limiter and 48 frames of lookahead at 48 kHz. The measurements above predate this processing. The browser exports dry WAV files. Windows captures the processed output.

## Français

| Usage | Fonctionnement |
|---|---|
| Web · Windows | Écouter, pratiquer, jouer en MIDI et enregistrer. Yamaha C5 à l’ouverture. |
| Rust | Le moteur embarqué dans ce dépôt charge le droit Meta. Les [exemples](examples/README.md) détaillent aussi les prérequis C et JavaScript. |
| MCP | Le serveur facultatif permet à un agent de préparer une partition, rendre les pistes et réviser le résultat. Le musicien peut écouter les variantes. |
| Godot | Les pistes sont rendues à l’avance. Les événements du parcours pilotent la lecture et les transitions. |

### Deux battements · Plané

[Écouter Plané](media/plane.wav) · 90 BPM · piano, harpe, Rhodes et vibraphone. L’agent a comparé deux passages en mono à 16 kHz, après égalisation de niveau. Il pouvait reconnaître son arrangement. Ces votes ne mesurent pas une préférence humaine. Les quatre rives R3 inclut Plané.

### Mesures historiques et limites · RC1

Le moteur de référence a rendu une note de 2,95 s à 48 kHz en stéréo. Les trois moteurs utilisent les mêmes événements. Sur le PC Windows de développement, cinq tests Rust et trois tests MIDI ont réussi. L’export du marteau et la reconstruction des 11 176 commandes sont identiques aux données du dépôt. Les versions Web optimisées ont conservé les empreintes des quatre premières secondes de Beethoven sur 14 instruments. La préparation du morceau sur les percussions expérimentales a pris environ 6,5 à 7,3 s au dernier essai. Un essai antérieur a atteint 28,5 s. Le temps de préparation ne mesure pas la latence clavier. La préférence humaine et la latence physique restent à mesurer.

### Sortie 1.0

Le lecteur Web, Windows et Linux ajoute un gain maximal de 12 dB et un limiteur stéréo avec 48 trames d’anticipation à 48 kHz. Les mesures historiques décrivent le moteur avant ce traitement. Le WAV exporté du navigateur reste sec. Sous Windows, l’enregistrement de la sortie inclut le traitement.

[Windows, Linux, Web, MCP, Godot](KITS.md)
