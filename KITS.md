# Neural Piano · 1.0

[Play online](https://piano.horiop.org/) · [Downloads](https://piano.horiop.org/downloads.html) · [English](README.md) · [Français](README.fr.md) · [Téléchargements](https://piano.horiop.org/downloads-fr.html)

| Edition | Getting started | Démarrage |
|---|---|---|
| Web | Extract the ZIP and open `Site/index.html` in Chrome or Edge. | Extrayez le ZIP et ouvrez `Site/fr.html` dans Chrome ou Edge. |
| Windows x64 | Extract and run `Piano.exe`. Use F3 to change language. Unsigned portable build. | Extrayez puis lancez `Piano.exe`. F3 change la langue. Version portable non signée. |
| Linux x86-64 | Experimental. GTK 3 and ALSA required, glibc 2.39 recommended. Run `chmod +x piano`, then `./piano`. | Expérimental. GTK 3 et ALSA requis, glibc 2.39 recommandée. Lancez `chmod +x piano`, puis `./piano`. |
| Source | Rust engine, neural hammer and Meta upright bank. | Moteur Rust, marteau neuronal et banque du piano droit Meta. |
| Lisière | Import `Lisiere/project.godot` in Godot 4.5.1 and press F5. | Importez `Lisiere/project.godot` dans Godot 4.5.1 et appuyez sur F5. |
| Studio MCP | Optional. Use Node.js 22+ and follow `STUDIO.md`. | Facultatif. Utilisez Node.js 22+ et suivez `STUDIO.md`. |

Select **ⓘ** in the top bar to see how the current instrument works. In the Windows and Linux apps you can also press **F1**. Press **Esc** to close the panel.

Sélectionnez **ⓘ** dans la barre du haut pour découvrir le fonctionnement de l’instrument sélectionné. Dans les applications Windows et Linux, vous pouvez aussi utiliser **F1**. **Échap** ferme la fiche.

**Linux.** The engine was tested in a Linux container. The desktop interface, audio output and MIDI input still need testing on a physical Linux system.

**Linux.** Le moteur a été testé en conteneur Linux. L’interface graphique, la sortie audio et l’entrée MIDI restent à vérifier sur un ordinateur sous Linux.

On Android, macOS or iOS, use a browser. Native builds for these platforms are not included.

Sur Android, macOS et iOS, privilégiez le navigateur. Les applications natives pour ces plateformes ne sont pas incluses.

## Source package · Contenu des sources

The source package includes the Rust engine, the neural hammer and the Meta piano bank. Windows and Linux applications are distributed as binaries. Their user interface source code and the RUI SDK are not included. The command-line Windows player in `src/host` demonstrates the engine. Only the Windows and Linux desktop apps include compiled RUI components.

Les sources comprennent le moteur Rust, le marteau neuronal et la banque Meta. Les applications Windows et Linux sont proposées sous forme compilée. Le code de leur interface et le SDK RUI ne sont pas fournis. Le lecteur Windows en ligne de commande dans `src/host` illustre le moteur. Seules les applications graphiques Windows et Linux intègrent des composants RUI compilés.

## SHA-256

[All six checksums · Les six empreintes](https://piano.horiop.org/kits/SHA256.txt)

The source ZIP contains this document, so its own hash is published separately.

Le ZIP source contient ce fichier. Sa propre empreinte est donc publiée séparément.

- [Piano-G1-Web-1.0.zip](https://piano.horiop.org/kits/Piano-G1-Web-1.0.zip) · `0e2e31db2651410390442e325591d644a98fa1ab4d035fcf82f37e49f3a72aaa`
- [Piano-G1-Windows-x64-1.0.zip](https://piano.horiop.org/kits/Piano-G1-Windows-x64-1.0.zip) · `a0a2d0c9b6bfa8b4d216f42e9c440f4588c5256a77187869dc70326892514134`
- [Piano-G1-Linux-x86_64-experimental-1.0.zip](https://piano.horiop.org/kits/Piano-G1-Linux-x86_64-experimental-1.0.zip) · `cef7a4e7154c64520e28c249cce7a980e11d09ed08b0df691dc41e9fbd04cfea`
- [Lisiere-G1-1.0.zip](https://piano.horiop.org/kits/Lisiere-G1-1.0.zip) · `7eb855ba12215f2bef10b462d9896a14d24740b2155a245562fd0d64d60f789c`
- [Studio-MCP-G1-1.0.zip](https://piano.horiop.org/kits/Studio-MCP-G1-1.0.zip) · `08331281fd250c2c9dc46717aa1a1133de4ad0c94950d0b0f6d77c5891091aa9`
