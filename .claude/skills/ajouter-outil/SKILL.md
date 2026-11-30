---
name: ajouter-outil
description: Ajoute un nouvel outil (jeu, outil du quotidien, découverte…) à Outils pour qu'il apparaisse à la fois sur PC, Linux et téléphone. Utiliser dès qu'on crée ou branche un nouvel outil dans ce dépôt.
---

# Ajouter un outil à Outils

Un outil est écrit une seule fois dans `src/` et partagé par les trois programmes :
PC (`src/`, egui), Linux (`linux/`, qui inclut les fichiers de `src/` par `#[path]`)
et téléphone (`mobile/`, pareil). Exemple complet : le commit `93e6b23`
(avions, aurores, dinosaures, bourse).

## Étapes (ne pas en oublier une)

1. **Le module** : `src/<nom>.rs`, une struct qui implémente le trait `Outil`
   de `src/outil.rs` (`nom()`, `cat()` parmi `Cat::Jeux, Minecraft, Fichiers,
   Systeme, Reseau, Quotidien, Creatif, Fun`, `ui()`, et si besoin `tic()` et `resume()`).
   Pas de code propre à Windows dans un outil partagé, ou alors derrière
   `#[cfg(windows)]` avec un repli.
2. **PC** :
   - `mod <nom>;` dans `src/main.rs` ;
   - une entrée dans `src/extras.rs`, fonction `tous(...)`, de préférence
     `paresseux("<emoji> <Nom>", Cat::<X>, move || Box::new(crate::<nom>::<Type>::new()))`
     (l'outil n'est construit qu'à la première ouverture) ;
   - une fiche dans `src/fiches.rs` (`FICHES`) : `nom` identique au `nom()` de l'outil,
     `en`, `mots` (mots-clés sans accents pour la recherche), `fr`, `en_desc`.
3. **Linux** (`linux/src/main.rs`) :
   - `#[path = "../../src/<nom>.rs"] mod <nom>;` avec les autres ;
   - `Box::new(<nom>::<Type>::new()),` dans `fn outils()`.
4. **Téléphone** (`mobile/src/lib.rs`) :
   - `#[path = "../../src/<nom>.rs"] mod <nom>;` ;
   - une ligne dans `catalogue()` :
     `f(paresseux("<emoji> <Nom>", outil::Cat::<X>, || Box::new(<nom>::<Type>::new())), "<Rubrique>", Aucun, "<phrase courte>"),`
     (`Aucun` = pas de pavé spécial ; voir `enum Pave` pour `Manette`, `Chiffres`…).
   - Si l'outil n'a pas de sens sur téléphone (souris, fenêtres du PC…), le dire et ne pas l'ajouter.
5. **Nouveautés** : une ligne dans la section `## Prochaine version` en haut de
   `NOUVEAUTES.md`, sous la bonne rubrique (Découvrir, Créer, Jeux, Réflexion…),
   en français simple, sans numéro de version.

## Règles du projet

- Ne jamais toucher aux numéros de version (`Cargo.toml`, `mobile/Cargo.toml`, `linux/Cargo.toml`).
- Ne pas ajouter de dépendance si une crate déjà présente fait l'affaire.
- Les textes visibles sont en français, avec la traduction anglaise dans la fiche.

## Vérifier

- `cargo build --release` dans `linux/` (le crate PC ne compile pas sous Linux à cause de webkit).
- `cargo check` dans `mobile/` si la cible Android est installée, sinon le dire.
- Sur Windows : `cargo test` et `cargo build --release` à la racine.
- Une capture de l'outil avec le skill `captures`.
