# FretCom pour le bureau

Application de bureau FretCom pour Mac et Windows : une fenêtre native qui ouvre app.fretcom.ch, avec l'écran de connexion habituel. Outil open source et gratuit : Tauri (licence MIT et Apache 2.0).

- Fabrication : onglet Actions, « Publier FretCom bureau », puis « Run workflow ».
- Résultat : une version GitHub contenant le `.dmg` (Mac, Apple Silicon et Intel) et l'installateur `.exe` (Windows).
- Nouvelle version : augmenter `version` dans `src-tauri/tauri.conf.json`, puis relancer la fabrication.
