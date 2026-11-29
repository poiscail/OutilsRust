---
name: publier
description: Publie une nouvelle version d'Outils (PC, téléphone, Linux) : numéros, NOUVEAUTES.md, construction des fichiers dans release/ et étapes de la release GitHub. Utiliser seulement quand l'utilisateur dit qu'il veut publier, ou pour /publier.
disable-model-invocation: true
---

# Publier une version d'Outils

Ne rien publier ni changer de version sans que l'utilisateur l'ait demandé.

## 1. Proposer les numéros et attendre

- Lire les versions actuelles : `Cargo.toml` (PC), `mobile/Cargo.toml` (téléphone),
  `linux/Cargo.toml` (Linux).
- Lire `## Prochaine version` dans `NOUVEAUTES.md` et proposer les trois nouveaux
  numéros (nouveaux outils : version mineure +1 ; corrections seules : correctif +1),
  plus un titre court pour la version.
- **Attendre son accord** avant toute modification.

## 2. NOUVEAUTES.md

Renommer `## Prochaine version` en `## <version PC> — <titre>` (même forme que
les sections plus bas, par ex. `## 0.18.0 — Catalogue de prix, …`), et y dire
aussi les versions téléphone et Linux si elles changent.

## 3. Versions et construction

Changer `version = "…"` dans les trois `Cargo.toml`, puis construire :

- **PC** : `Outils.exe`. Toolchain `stable-x86_64-pc-windows-gnu` + MinGW (voir
  `README.md`, « Compiler ») : `cargo test` puis `cargo build --release` à la racine,
  sur le PC Windows de l'utilisateur. L'exe est dans `target\release\Outils.exe`.
- **Téléphone** : `mobile/construire.sh` (variables `ANDROID_HOME`,
  `ANDROID_NDK_ROOT`, `CLE`, `MOT_DE_PASSE`). Le code de version Android est
  calculé depuis `mobile/Cargo.toml`. Résultat : `mobile/target/apk/Outils.apk`.
  Ne jamais écrire la clé ou le mot de passe dans le dépôt.
- **Linux** : dans `linux/`, `cargo zigbuild --release --target x86_64-unknown-linux-gnu.2.31`
  (compatible glibc 2.30+). Archive `Outils-linux/` contenant le binaire `outils`
  et les fichiers de `linux/paquet/` (`installer.sh`, `outils.desktop`,
  `outils.png`, `LISEZMOI.txt`).

Mettre dans `release/` (et retirer les anciens fichiers de version) :
- `Outils.exe` ;
- `Outils-<version téléphone>.apk` ;
- `Outils-linux-<version Linux>.tar.gz`.

Si une construction est impossible ici (pas de Windows, pas de SDK Android, pas
de zig), le dire clairement et indiquer où la lancer, au lieu de livrer un fichier ancien.

## 4. Release GitHub

- Le tag est la **version PC** (par ex. `v0.19.0`, même forme que les tags existants : vérifier avec `git tag`).
- Donner à l'utilisateur les liens et les étapes : créer la release sur ce tag,
  coller la section de `NOUVEAUTES.md` comme description, joindre les trois fichiers
  de `release/`. La mise à jour automatique du PC télécharge l'exe de la dernière release.
