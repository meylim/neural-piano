# Identifier un autre piano · protocole de recherche

[Plan MIDI de 48 frappes](Piano-48.mid) · [Liste des départs](plan.csv) · [Entraînement](../README.md)

Le modèle distribué correspond à Meta Piano. Ce plan reprend le protocole de recherche Fab03. Les essais historiques du plan continu reposaient sur des notes isolées assemblées. Une capture physique contrôlée et la généralisation à un nouveau piano restent à démontrer. Ce fichier est une partition de calibration pour un instrument MIDI, trop longue pour la préécoute web de 60 s.

## 1. Capturer

- Utiliser son propre instrument ou des prises avec autorisation. Documenter l’instrument, l’accord, le placement des micros, le gain, le bruit ambiant, la date et les droits.
- Enregistrer une prise sèche continue en WAV 48 kHz, idéalement stéréo, sans contrôle automatique de niveau, réduction du bruit ni suppression du silence initial. Garder l’original intact, vérifier la saturation et consigner le décalage entre le MIDI et l’audio.
- Le plan coupe les trois pédales avant le départ. À 2 s commence une série de 16 hauteurs de 21 à 105 par pas de six, puis 108 inclus dans les seize. La répéter à 18, 66 et 114 de vélocité. Chaque frappe dure 9,6 s et les départs sont espacés de 12 s. La dernière note est relâchée à 575,6 s. Conserver la fin du son.
- Réserver d’autres touches, des reprises à quatre nuances, des répétitions et deux œuvres inédites pour la validation. Enregistrer aussi une session indépendante de pédales. Ne pas mélanger ces données avec l’apprentissage.

## 2. Contrôler et ajuster

Vérifier la correspondance des 48 attaques, l’octave, le bruit et l’énergie par canal. Identifier la fréquence et l’enveloppe des partiels, les désaccords, le niveau et le résidu d’attaque. Conserver les erreurs de chaque note et les empreintes des fichiers. Contrôler d’abord les huit extrémités du clavier à l’oreille. En cas de hauteur manquante ou de doute, refaire la prise.

L’identification d’une banque PN11, le calcul des commandes sur les 88 touches et leur adaptation à la vélocité sont des étapes distinctes. Les scripts historiques d’identification et les paires privées ne sont pas inclus dans ce dépôt. Les 48 frappes seules ne produisent pas automatiquement une banque prête à distribuer. Le codec tools/table.py vérifie une table déjà ajustée.

## 3. Entraîner et évaluer

Consulter les formats et les jeux de données attendus dans training/README.md. Utiliser un dossier neuf par expérience, conserver les graines, le matériel, les courbes et les divisions par instrument. Privilégier CUDA pour les entraînements si disponible. Ne jamais substituer une banque au témoin Meta avant de l’avoir testée séparément.

Évaluer au même MIDI et à niveau apparié. Publier séparément l’écart d’attaque, l’évolution des partiels, la décroissance, la répétition et la pédale. Comparer les résultats sur touches vues et inédites. Documenter les échecs. Une réduction d’erreur spectrale ne suffit pas pour conclure à une préférence.
