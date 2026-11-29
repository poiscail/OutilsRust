---
name: captures
description: Prend des captures d'écran des outils d'Outils en lançant la version Linux dans un écran virtuel (Xvfb), pour montrer un nouvel outil ou faire une planche. Utiliser pour « montre-moi », « capture », « screenshot » d'un outil.
---

# Captures d'écran d'Outils (version Linux)

Le crate PC ne compile pas sous Linux (webkit) : on capture la version `linux/`,
qui partage les mêmes outils.

## Préparer (une fois par conteneur)

```bash
sudo apt-get install -y xvfb xdotool imagemagick libxkbcommon-x11-0
cd linux && cargo build --release
```

## Ouvrir un outil précis

`OUTILS_OUVRIR=<index>` ouvre directement l'outil numéro `<index>` dans la liste
de `fn outils()` de `linux/src/main.rs` (on compte à partir de 0, dans l'ordre du `vec!`).
Sans la variable, c'est l'Accueil.

```bash
Xvfb :99 -screen 0 1280x800x24 & export DISPLAY=:99
OUTILS_OUVRIR=12 ./linux/target/release/outils &
sleep 4 && import -window root /tmp/capture.png
```

- `xdotool mousemove X Y click 1` pour cliquer, `xdotool type "texte"` pour écrire,
  `xdotool mousedown 1 / mousemove / mouseup 1` pour dessiner, puis une nouvelle capture.
- Les réglages vont dans `$XDG_CONFIG_HOME/outils` (sinon `~/.config/outils`), et
  certains outils partagés avec le PC écrivent dans `$APPDATA/Outils/`. Pour partir
  d'un état propre, pointer `XDG_CONFIG_HOME` et `APPDATA` vers un dossier temporaire.
- Fermer l'appli (`kill`) entre deux outils.

## Limites

- Le conteneur cloud a très peu d'accès à internet : les outils en ligne (NASA,
  Lichess, Wikimédia…) s'afficheront sans leurs vraies données. Le dire sous la capture.
- Pour une planche : `montage capture-*.png -tile 4x -geometry +8+8 planche.png`.
- Ranger les captures à montrer dans `/mnt/project-files/` (sous-dossier daté), pas dans le dépôt.
