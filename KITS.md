# Neural Piano · 1.0

[Play online](https://piano.horiop.org/) · [Downloads](https://piano.horiop.org/downloads.html) · [English](README.md) · [Français](README.fr.md) · [Téléchargements](https://piano.horiop.org/downloads-fr.html)

| Edition | Getting started | Démarrage |
|---|---|---|
| Web | Extract the ZIP and open `Site/index.html` in Chrome or Edge. | Extrayez le ZIP et ouvrez `Site/fr.html` dans Chrome ou Edge. |
| Windows x64 | Extract and run `Piano.exe`. Use F3 to change language. Unsigned portable build. | Extrayez puis lancez `Piano.exe`. F3 change la langue. Version portable non signée. |
| Linux x86-64 | Experimental, tested in WSL. GTK 3 and ALSA required, glibc 2.39 recommended. Run `chmod +x piano`, then `./piano`. | Expérimental, testé sous WSL. GTK 3 et ALSA requis, glibc 2.39 recommandée. Lancez `chmod +x piano`, puis `./piano`. |
| Source | Rust engine, neural hammer and Meta upright bank. | Moteur Rust, marteau neuronal et banque du piano droit Meta. |
| Lisière | Import `Lisiere/project.godot` in Godot 4.5.1 and press F5. | Importez `Lisiere/project.godot` dans Godot 4.5.1 et appuyez sur F5. |
| Studio MCP | Optional. Use Node.js 22+ and follow `STUDIO.md`. | Facultatif. Utilisez Node.js 22+ et suivez `STUDIO.md`. |

On Android, macOS or iOS, use a browser. Native builds for these platforms are not included.

Sur Android, macOS et iOS, privilégiez le navigateur. Les applications natives pour ces plateformes ne sont pas incluses.

## Source package · Contenu des sources

The source package includes the Rust engine, the neural hammer and the Meta piano bank. Windows and Linux applications are distributed as binaries. Their user interface source code and the RUI SDK are not included. The command-line Windows player in `src/host` demonstrates the engine. Only the Windows and Linux desktop apps include compiled RUI components.

Les sources comprennent le moteur Rust, le marteau neuronal et la banque Meta. Les applications Windows et Linux sont proposées sous forme compilée. Le code de leur interface et le SDK RUI ne sont pas fournis. Le lecteur Windows en ligne de commande dans `src/host` illustre le moteur. Seules les applications graphiques Windows et Linux intègrent des composants RUI compilés.

## SHA-256

[All six checksums · Les six empreintes](https://piano.horiop.org/kits/SHA256.txt)

The source ZIP contains this document, so its own hash is published separately.

Le ZIP source contient ce fichier. Sa propre empreinte est donc publiée séparément.

- [Piano-G1-Web-1.0.zip](https://piano.horiop.org/kits/Piano-G1-Web-1.0.zip) · `650026e7a2d8d7d0319f54a20ffd63ff73dd0697f73045181bdb357294f0713d`
- [Piano-G1-Windows-x64-1.0.zip](https://piano.horiop.org/kits/Piano-G1-Windows-x64-1.0.zip) · `d85d4ff16b538cf8499ee39b1760127080557f0cce90cbdc918c445671f198c9`
- [Piano-G1-Linux-x86_64-experimental-1.0.zip](https://piano.horiop.org/kits/Piano-G1-Linux-x86_64-experimental-1.0.zip) · `6e11dc81e0456cb35fc0b4cf59cce16065e03808a331c231bf36593ec224ec16`
- [Lisiere-G1-1.0.zip](https://piano.horiop.org/kits/Lisiere-G1-1.0.zip) · `7eb855ba12215f2bef10b462d9896a14d24740b2155a245562fd0d64d60f789c`
- [Studio-MCP-G1-1.0.zip](https://piano.horiop.org/kits/Studio-MCP-G1-1.0.zip) · `08331281fd250c2c9dc46717aa1a1133de4ad0c94950d0b0f6d77c5891091aa9`
