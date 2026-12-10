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

## Version téléphone

L'appli téléphone tourne aussi dans une fenêtre de 412 × 870 (taille d'un téléphone) :

```bash
cd mobile && cargo build --release --example bureau
OUTILS_OUVRIR=12 OUTILS_MESURE=1 ./target/release/examples/bureau &
sleep 4 && import -window root -crop 412x870+0+0 /tmp/tel-12.png
```

- `OUTILS_OUVRIR` compte dans `catalogue()` de `mobile/src/lib.rs` (à partir de 0).
- `OUTILS_MESURE=1` écrit à chaque image `MESURE|numéro|nom|largeur du contenu|largeur dispo|zoom`.
  L'appli baisse le zoom jusqu'à 0,8 pour faire tenir un outil ; si la largeur du contenu dépasse
  encore la largeur dispo à 0,8, l'outil sort de l'écran. C'est souvent un curseur ou une rangée
  `ui.horizontal` : utiliser `ui.horizontal_wrapped` et `crate::outil::curseur(ui, egui::Slider…)`.

## Vérifier le programme PC et l'appli Android depuis Linux

```bash
sudo apt-get install -y gcc-mingw-w64-x86-64 && rustup target add x86_64-pc-windows-gnu
cargo check --target x86_64-pc-windows-gnu --tests      # programme PC (Windows)
```

Pour Android sans NDK, `zig` (`pip install ziglang`) sert de compilateur C pour `ring` :
un petit script `cc.sh` qui lance `python3 -m ziglang cc -target aarch64-linux-musl "$@"` (sans `--target=…`),
puis `CC_aarch64_linux_android=cc.sh AR_aarch64_linux_android=ar.sh cargo check --target aarch64-linux-android`.
Ça vérifie que le code compile ; ça ne fabrique pas l'APK.

## Limites

- Le conteneur cloud a très peu d'accès à internet : les outils en ligne (NASA,
  Lichess, Wikimédia…) s'afficheront sans leurs vraies données. Le dire sous la capture.
- Pour une planche : `montage capture-*.png -tile 4x -geometry +8+8 planche.png`.
- Ranger les captures à montrer dans `/mnt/project-files/` (sous-dossier daté), pas dans le dépôt.
