# Feedback · Vos impressions

[Neural Piano](README.md) · [Français](#français)

## Tell me what you hear

Which piano and engine did you use? Which notes or passage sounded different from what you expected? Tell me about your device and pedal. If you have them, include the sample rate, note numbers, velocities, pedal values and timestamp.

Open a short issue first. Use a brief original sequence. Keep private recordings, machine identifiers, personal data and local paths out of public reports. For sensitive issues, write to [neural-piano@horiop.org](mailto:neural-piano@horiop.org).

## Contribute a change

```sh
cargo test --locked --release
python -B tools/test_midi.py
python -B training/package.py
python -B tools/table.py
```

Keep the reference sound unchanged unless a comparison documents the intent. Include provenance and terms for new data. No secrets, downloads or networking in the audio path. Explain the invariants of any unsafe Rust block in a `// SAFETY:` comment.

## Français

Pour un retour d’écoute, précisez le piano, le moteur, les notes ou le passage, la pédale et votre appareil. Décrivez ce que vous espériez entendre et ce qui vous a surpris. Si vous partagez un exemple, choisissez un court motif de votre composition. Évitez les chemins locaux, données personnelles et enregistrements confidentiels.

Pour une contribution, lancez les tests ci-dessus. Indiquez la provenance et la licence de tout nouvel élément. Documentez les invariants de chaque bloc Rust unsafe avec un commentaire `// SAFETY:`.

Pour un signalement confidentiel, écrivez à [neural-piano@horiop.org](mailto:neural-piano@horiop.org).

Si vous les connaissez, précisez aussi la fréquence d’échantillonnage, les numéros de notes, les vélocités, les valeurs de pédale et le minutage. Préservez le son de référence, sauf si un comparatif justifie le changement. Aucun secret, téléchargement ni accès réseau dans le traitement audio.
