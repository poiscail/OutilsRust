#![allow(dead_code, unused_imports)]
//! Outils sur téléphone Android.
//!
//! Les jeux et outils du quotidien sont **les mêmes fichiers que sur PC** (inclus avec `#[path]`) :
//! une correction ou un nouveau jeu profite aux deux versions. Ce qui est propre à Windows est mis de
//! côté avec `#[cfg(windows)]`, et quelques petits modules (`outil`, `creatif`, `systeme`…) remplacent
//! ceux du PC.
//!
//! Adaptations au tactile :
//! * accueil en grandes tuiles, un outil à la fois en plein écran, bouton ← (et touche Retour) ;
//! * manette tactile (flèches, Espace, Entrée) et pavé de chiffres pour les jeux pensés pour le clavier :
//!   les appuis sont transformés en vraies touches pour le jeu ;
//! * clavier à l'écran fiable pour tous les champs de texte (⌨ en haut) ;
//! * boutons et textes plus grands, défilement au doigt.

#[path = "../../src/minijeux.rs"]
mod minijeux;
#[path = "../../src/minijeux2.rs"]
mod minijeux2;
#[path = "../../src/minijeux3.rs"]
mod minijeux3;
#[path = "../../src/minijeux4.rs"]
mod minijeux4;
#[path = "../../src/ludique.rs"]
mod ludique;
#[path = "../../src/quotidien2.rs"]
mod quotidien2;
#[path = "../../src/quotidien3.rs"]
mod quotidien3;
#[path = "../../src/robots.rs"]
mod robots;
#[path = "../../src/vie.rs"]
mod vie;
#[path = "../../src/physique.rs"]
mod physique;
#[path = "../../src/fete.rs"]
mod fete;
#[path = "../../src/apprendre.rs"]
mod apprendre;
#[path = "../../src/espace.rs"]
mod espace;
#[path = "../../src/ciel_direct.rs"]
mod ciel_direct;
#[path = "../../src/dinosaures.rs"]
mod dinosaures;
#[path = "../../src/bourse.rs"]
mod bourse;
#[path = "../../src/jeux_mots.rs"]
mod jeux_mots;
#[path = "../../src/echecs_problemes.rs"]
mod echecs_problemes;
#[path = "../../src/jeux_construire.rs"]
mod jeux_construire;
#[path = "../../src/jeux_action.rs"]
mod jeux_action;
#[path = "../../src/jeux_plateau.rs"]
mod jeux_plateau;
#[path = "../../src/jeux_gestion.rs"]
mod jeux_gestion;
#[path = "../../src/jeux_sport.rs"]
mod jeux_sport;
#[path = "../../src/jeux_detente.rs"]
mod jeux_detente;
#[path = "../../src/monstres.rs"]
mod monstres;
#[path = "../../src/creatif5.rs"]
mod creatif5;
#[path = "../../src/reve.rs"]
mod reve;
#[path = "../../src/meteo_bureau.rs"]
mod meteo_bureau;
#[path = "../../src/globe.rs"]
mod globe;
#[path = "../../src/radar_bt.rs"]
mod radar_bt;
#[path = "../../src/arcade.rs"]
mod arcade;
#[path = "../../src/arcade1.rs"]
mod arcade1;
#[path = "../../src/arcade2.rs"]
mod arcade2;
#[path = "../../src/arcade3.rs"]
mod arcade3;
#[path = "../../src/arcade4.rs"]
mod arcade4;
#[path = "../../src/casse1.rs"]
mod casse1;
#[path = "../../src/casse2.rs"]
mod casse2;
#[path = "../../src/casse3.rs"]
mod casse3;
#[path = "../../src/casse4.rs"]
mod casse4;
#[path = "../../src/creer_plus.rs"]
mod creer_plus;
#[path = "../../src/message_secret.rs"]
mod message_secret;
#[path = "../../src/gestion1.rs"]
mod gestion1;
#[path = "../../src/gestion2.rs"]
mod gestion2;
#[path = "../../src/gestion3.rs"]
mod gestion3;
#[path = "../../src/gestion4.rs"]
mod gestion4;
mod radar_tel;
#[path = "../../src/monde_direct.rs"]
mod monde_direct;
#[path = "../../src/tableau_blanc.rs"]
mod tableau_blanc;
#[path = "../../src/apprendre2.rs"]
mod apprendre2;
#[path = "../../src/telechargements.rs"]
mod telechargements;
#[path = "../../src/donjon.rs"]
mod donjon;
mod sans_dossiers;
mod ciel_ar;
mod agent_tel;
mod avions_ar;

mod android;
mod appli;
mod batterie_tel;
mod optimiseur_tel;
mod traqueurs_tel;
mod optimiseur_secu;
mod adb_tel;
mod superpouvoirs_tel;
mod photos_tel;
mod partage_tel;
mod secu_tel;
mod scanner_tel;
mod son;
mod capteurs_tel;
mod capteurs_tel2;
mod commun;
mod creatif;
mod fichiers_tel;
mod jeux_tel;
mod jeux_tel2;
mod monpc;
mod pc_tel;
mod reseau_tel;
mod wifi_tel;
mod minecraft;
mod outil;
mod systeme;
mod telephone;

use eframe::egui::{self, Color32, Key, RichText, Vec2};
use outil::{charger, enregistrer, Outil};
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

const ROSE: Color32 = Color32::from_rgb(255, 95, 162);

/// Commandes tactiles dont un outil a besoin.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pave {
    Aucun,
    /// flèches + Espace + Entrée (+ ZQSD pour le 2e joueur)
    Manette,
    /// chiffres 1 à 9 et effacer
    Chiffres,
}

/// Police d'émojis monochrome complète (Noto Emoji, licence OFL) : sans elle, une bonne partie des
/// émojis des outils s'affichent en carrés vides (la police d'émojis d'Android est en couleur,
/// illisible pour egui).
pub const EMOJIS: &[u8] = include_bytes!("../../polices/NotoEmoji-Regular.ttf");

/// Polices : Roboto d'Android pour le texte (plus lisible que la police fine d'egui), puis les émojis
/// et les symboles d'Android (flèches, cartes, pièces d'échecs, idéogrammes…).
fn polices_du_telephone(ctx: &egui::Context) {
    let mut f = egui::FontDefinitions::default();
    for n in ["Roboto-Regular.ttf", "RobotoStatic-Regular.ttf"] {
        if let Ok(o) = std::fs::read(format!("/system/fonts/{n}")) {
            f.font_data.insert("texte".into(), std::sync::Arc::new(egui::FontData::from_owned(o)));
            f.families.entry(egui::FontFamily::Proportional).or_default().insert(0, "texte".into());
            break;
        }
    }
    f.font_data.insert("emojis".into(), std::sync::Arc::new(egui::FontData::from_static(EMOJIS)));
    for fam in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
        f.families.entry(fam).or_default().push("emojis".into());
    }
    for n in ["NotoSansSymbols-Regular-Subsetted.ttf", "NotoSansSymbols-Regular-Subsetted2.ttf", "NotoSansSymbols2-Regular.ttf", "NotoSansMath-Regular.ttf", "DroidSansFallback.ttf", "NotoSansCJK-Regular.ttc"] {
        if let Ok(o) = std::fs::read(format!("/system/fonts/{n}")) {
            f.font_data.insert(n.into(), std::sync::Arc::new(egui::FontData::from_owned(o)));
            for fam in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
                f.families.entry(fam).or_default().push(n.into());
            }
        }
    }
    ctx.set_fonts(f);
}

/// Nom d'une tuile, centré ligne par ligne et coupé entre les mots (à placer au centre de la tuile).
fn titre_tuile(ui: &egui::Ui, nom: &str, largeur: f32) -> std::sync::Arc<egui::Galley> {
    let titre = nom.split_once(' ').map_or(nom, |x| x.1);
    let mut job = egui::text::LayoutJob::simple(titre.to_string(), egui::FontId::proportional(14.5), ui.visuals().text_color(), largeur - 12.0);
    job.halign = egui::Align::Center;
    ui.fonts(|f| f.layout_job(job))
}

/// Le texte s'il est affichable, sinon le remplaçant.
fn ou(ui: &egui::Ui, texte: &'static str, remplacant: &'static str) -> &'static str {
    if ui.fonts(|f| f.has_glyphs(&egui::FontId::proportional(20.0), texte)) { texte } else { remplacant }
}

pub struct Fiche {
    pub outil: Box<dyn Outil>,
    pub rubrique: &'static str,
    pub pave: Pave,
    pub aide: &'static str,
}

pub const RUBRIQUES: [(&str, &str); 6] = [("🖥", "PC et réseau"), ("📱", "Téléphone"), ("🎮", "Jeux"), ("♟", "Réflexion"), ("🔭", "Sciences"), ("📆", "Au quotidien")];

/// Outil créé seulement à sa première ouverture : l'appli démarre plus vite et prend moins de
/// mémoire (le planétarium lit son catalogue d'étoiles, l'évolution lance un calcul…).
struct Paresseux {
    nom: &'static str,
    cat: outil::Cat,
    faire: Option<Box<dyn FnOnce() -> Box<dyn Outil>>>,
    o: Option<Box<dyn Outil>>,
}

fn paresseux(nom: &'static str, cat: outil::Cat, faire: impl FnOnce() -> Box<dyn Outil> + 'static) -> Box<dyn Outil> {
    Box::new(Paresseux { nom, cat, faire: Some(Box::new(faire)), o: None })
}

impl Outil for Paresseux {
    fn nom(&self) -> &'static str {
        self.nom
    }
    fn cat(&self) -> outil::Cat {
        self.cat
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        if self.o.is_none() {
            if let Some(f) = self.faire.take() {
                self.o = Some(f());
            }
        }
        if let Some(o) = &mut self.o {
            o.ui(ui);
        }
    }
    fn tic(&mut self, ctx: &egui::Context) {
        if let Some(o) = &mut self.o {
            o.tic(ctx);
        }
    }
    fn resume(&self) -> Option<String> {
        self.o.as_ref().and_then(|o| o.resume())
    }
}

pub fn catalogue() -> Vec<Fiche> {
    let f = |o: Box<dyn Outil>, rubrique, pave, aide| Fiche { outil: o, rubrique, pave, aide };
    use Pave::*;
    vec![
        // PC et réseau
        f(Box::new(monpc::MonPc::new()), "PC et réseau", Aucun, "Télécommande, état, jeux, fichiers, presse-papiers et Minecraft de ton PC (Outils ouvert sur le PC, même Wi-Fi)."),
        f(paresseux("🤖 Dire au PC quoi faire", outil::Cat::Reseau, || Box::new(agent_tel::AgentTel::new())), "PC et réseau", Aucun, "« Range mes téléchargements et préviens-moi » : le PC prépare un plan, tu valides, il le fait et te prévient à la fin."),
        f(Box::new(pc_tel::SourisClavier::new()), "PC et réseau", Aucun, "Le téléphone devient pavé tactile et clavier du PC, et montre son écran."),
        f(Box::new(pc_tel::Manette::new()), "PC et réseau", Aucun, "Le téléphone devient une manette pour les jeux du PC."),
        f(Box::new(pc_tel::EcranPc::new()), "PC et réseau", Aucun, "L'écran du PC en grand sur le téléphone : zoom à deux doigts, toucher pour cliquer."),
        f(Box::new(pc_tel::TeleTv::new()), "PC et réseau", Aucun, "Le PC branché à la télé : Netflix, YouTube, lecture, volume, depuis le canapé."),
        f(Box::new(pc_tel::WebcamMicro::new()), "PC et réseau", Aucun, "La caméra et le micro du téléphone pour le PC (OBS, Discord)."),
        f(Box::new(pc_tel::TraductionPhoto::new()), "PC et réseau", Aucun, "Vise un texte : il est lu par le PC et traduit."),
        f(Box::new(wifi_tel::Wifi::new()), "PC et réseau", Aucun, "Signal, appareils connectés, débit et ping."),
        f(Box::new(reseau_tel::MaBox::new()), "PC et réseau", Aucun, "Optimise ton Wi-Fi : diagnostic noté, meilleur canal, signal pièce par pièce, DNS, intrus, partage par QR code."),
        f(Box::new(secu_tel::AuditWifi::new()), "PC et réseau", Aucun, "Sécurité de ton Wi-Fi et des réseaux autour, faux Wi-Fi, appareils à risque de la maison."),
        f(Box::new(reseau_tel::Mobile::new()), "PC et réseau", Aucun, "Signal 4G/5G, données par appli et forfait, Wi-Fi ou 4G, économies de données, coupures."),
        f(paresseux("📡 Antennes 4G et 5G", outil::Cat::Reseau, || Box::new(monde_direct::Antennes::new())), "PC et réseau", Aucun, "Les antennes de téléphone autour de toi : opérateurs, 4G, 5G, distance."),
        f(paresseux("🖍 Tableau blanc partagé", outil::Cat::Creatif, || Box::new(tableau_blanc::TableauBlanc::new())), "PC et réseau", Aucun, "Dessinez à plusieurs sur les appareils de la maison, en même temps."),
        // Téléphone
        f(Box::new(fichiers_tel::FichiersTel::new()), "Téléphone", Aucun, "Espace, doublons, rangement, renommage, fichiers et applis louches. Rien n'est effacé sans passer par la corbeille d'Outils."),
        f(paresseux("⏬ Gestionnaire de téléchargements", outil::Cat::Fichiers, || Box::new(telechargements::Telechargements::new())), "Téléphone", Aucun, "Colle un lien vers un fichier : téléchargement avec pause et reprise, même si la connexion coupe."),
        f(Box::new(secu_tel::Permissions::new()), "Téléphone", Aucun, "Quelles applis ont accès à la caméra, au micro, à la position, aux SMS, aux contacts."),
        f(Box::new(batterie_tel::BatterieOutil::new()), "Téléphone", Aucun, "État de la batterie, autonomie, alerte de charge à 80 % et de surchauffe."),
        f(Box::new(optimiseur_tel::Optimiseur::new()), "Téléphone", Aucun, "Rend le téléphone plus rapide et plus discret : ménage des fichiers inutiles, blocage des pubs et traqueurs, applis jamais utilisées."),
        f(Box::new(photos_tel::Nettoyeur::new()), "Téléphone", Aucun, "Photos floues, rafales et vieilles captures d'écran, à trier en un geste."),
        f(Box::new(scanner_tel::Scanner::new()), "Téléphone", Aucun, "Photographie des pages, redressées et nettes, réunies en un PDF."),
        f(Box::new(photos_tel::Coffre::new()), "Téléphone", Aucun, "Photos cachées et chiffrées, protégées par un code."),
        f(Box::new(photos_tel::Compresseur::new()), "Téléphone", Aucun, "Réduire une vidéo pour WhatsApp ou Discord."),
        f(Box::new(partage_tel::PartageRecu::new()), "Téléphone", Aucun, "Ce que tu partages vers Outils depuis une autre appli : envoyer au PC, coffre, compresser, ranger."),
        f(Box::new(capteurs_tel::Lampe::new()), "Téléphone", Aucun, "Lampe, stroboscope et SOS."),
        f(Box::new(capteurs_tel::ScannerQr::new()), "Téléphone", Aucun, "Lit les QR codes ; celui d'Outils sur PC associe le téléphone."),
        f(Box::new(capteurs_tel::Boussole::new()), "Téléphone", Aucun, "Boussole et niveau à bulle."),
        f(Box::new(capteurs_tel::Sonometre::new()), "Téléphone", Aucun, "Niveau de bruit autour de toi."),
        f(Box::new(capteurs_tel::Sport::new()), "Téléphone", Aucun, "Podomètre, chrono à tours et fractionné."),
        f(Box::new(capteurs_tel2::Rapporteur::new()), "Téléphone", Aucun, "Pour accrocher un cadre bien droit, et mesurer un angle en posant le téléphone."),
        f(Box::new(capteurs_tel2::BoussoleLieu::new()), "Téléphone", Aucun, "Une flèche vers La Mecque, chez toi ou n'importe quel lieu, avec la distance."),
        f(Box::new(capteurs_tel2::Altimetre::new()), "Téléphone", Aucun, "Altitude et dénivelé de la randonnée grâce au baromètre du téléphone."),
        f(Box::new(capteurs_tel2::BadgesNfc::new()), "Téléphone", Aucun, "Lire les badges NFC, et en créer qui ouvrent un lien ou allument la lampe."),
        // Jeux
        f(Box::new(jeux_tel::Labyrinthe::new()), "Jeux", Aucun, "Incline le téléphone pour guider la bille."),
        f(Box::new(jeux_tel::FaceAFace::new()), "Jeux", Aucun, "À deux sur le même écran : réflexes et air hockey."),
        f(Box::new(jeux_tel::Badges::new()), "Jeux", Aucun, "Les succès gagnés dans tous les jeux."),
        f(Box::new(jeux_tel2::Classement::new()), "Jeux", Aucun, "Compare tes scores avec tes amis (sudoku du jour, labyrinthe, réflexes, rythme, badges)."),
        f(Box::new(jeux_tel2::BoulesDeNeige::new()), "Jeux", Aucun, "Bataille de boules de neige à deux, ou contre le téléphone."),
        f(Box::new(jeux_tel2::Rythme::new()), "Jeux", Aucun, "Touche les notes en rythme sur la musique."),
        f(Box::new(minijeux::MiniJeux::new()), "Jeux", Manette, "12 jeux : serpent, casse-briques, démineur, blocs qui tombent… Utilise la manette en bas."),
        f(Box::new(minijeux4::Cartes::new()), "Jeux", Aucun, "Huit américain et bataille contre le téléphone."),
        f(Box::new(minijeux3::Solitaire::new()), "Jeux", Aucun, "Touche une carte puis l'endroit où la poser."),
        f(Box::new(minijeux4::Navale::new()), "Jeux", Aucun, "Contre le téléphone, ou contre un PC / un autre téléphone sur le même Wi-Fi."),
        f(Box::new(minijeux4::SnakeDeux::new()), "Jeux", Manette, "En réseau avec un PC ou un téléphone : la manette en bas dirige ton serpent."),
        f(Box::new(minijeux3::ADeux::new()), "Jeux", Aucun, "Morpion et 4 en ligne à deux sur le même téléphone : passez-vous-le !"),
        f(Box::new(minijeux3::Reseau::new()), "Jeux", Aucun, "4 en ligne et morpion contre un PC ou un téléphone du même Wi-Fi."),
        f(Box::new(minijeux3::Clicker::new()), "Jeux", Aucun, "Tape sur le dango !"),
        f(Box::new(ludique::Reflexes::new()), "Jeux", Aucun, "Touche l'écran dès que la couleur change."),
        f(Box::new(capteurs_tel2::Secoue::new()), "Jeux", Aucun, "Secoue le téléphone pour lancer les dés ou interroger la balle magique."),
        f(paresseux("⚔ Donjon du ménage", outil::Cat::Fun, || Box::new(sans_dossiers::DonjonTel(donjon::Donjon::new()))), "Téléphone", Aucun, "Les fichiers inutiles du téléphone (doublons, vieux APK, téléchargements ratés, dossiers vides…) deviennent des monstres. Les vaincre les met dans la corbeille d'Outils."),
        f(paresseux("🤖 Combat de robots codés", outil::Cat::Fun, || Box::new(robots::CombatRobots::new())), "Jeux", Aucun, "Programme ton robot avec des règles « Si… alors… » et fais-le combattre. Partage-le avec un code."),
        f(paresseux("🎡 Roue de la fortune", outil::Cat::Fun, || Box::new(fete::Roue::new())), "Jeux", Aucun, "Une roue à faire tourner : qui fait la vaisselle, quel jeu, quel film…"),
        f(paresseux("🔐 Escape game", outil::Cat::Fun, || Box::new(fete::EscapeGame::new())), "Jeux", Aucun, "Crée des énigmes à résoudre entre amis."),
        f(Box::new(minijeux4::CourseFrappe::new()), "Jeux", Aucun, "Course de frappe contre un PC ou un téléphone du même Wi-Fi (clavier ⌨ en haut)."),
        f(paresseux("🏰 Tower defense", outil::Cat::Fun, || Box::new(jeux_construire::TowerDefense::new())), "Jeux", Aucun, "Pose des tours le long du chemin pour arrêter les vagues de monstres."),
        f(paresseux("🚂 Jeu de trains", outil::Cat::Fun, || Box::new(jeux_construire::JeuTrains::new())), "Jeux", Aucun, "Pose des rails et des aiguillages pour amener chaque train à sa gare."),
        f(paresseux("🏘 Petite ville", outil::Cat::Fun, || Box::new(jeux_construire::PetiteVille::new())), "Jeux", Aucun, "Construis ta ville : maisons, routes, magasins, parcs. Elle grandit toute seule."),
        f(paresseux("🎣 Pêche", outil::Cat::Fun, || Box::new(jeux_action::Peche::new())), "Jeux", Aucun, "Lance ta ligne, attends que ça morde et remplis ton carnet de poissons."),
        f(paresseux("⚽ Tirs au but", outil::Cat::Fun, || Box::new(jeux_action::TirsAuBut::new())), "Jeux", Aucun, "Tire et arrête les penalties, seul ou à deux."),
        f(paresseux("🎲 Jeu de l'oie et petits chevaux", outil::Cat::Fun, || Box::new(jeux_plateau::JeuxPlateau::new())), "Jeux", Aucun, "Les deux classiques, de 2 à 4 joueurs, avec l'ordinateur s'il manque du monde."),
        f(paresseux("🍳 Cuisine à deux", outil::Cat::Fun, || Box::new(jeux_plateau::Cuisine::new())), "Jeux", Aucun, "Préparez les commandes avant la fin du temps, à deux sur le même écran."),
        f(paresseux("🏪 Ma boutique", outil::Cat::Fun, || Box::new(jeux_gestion::MaBoutique::new())), "Jeux", Aucun, "Achète, fixe tes prix et fais grandir ta boutique."),
        f(paresseux("🌾 Petite ferme", outil::Cat::Fun, || Box::new(jeux_gestion::PetiteFerme::new())), "Jeux", Aucun, "Plante, arrose et récolte : ça pousse même quand l'appli est fermée."),
        f(paresseux("⛳ Golf miniature", outil::Cat::Fun, || Box::new(jeux_sport::Golf::new())), "Jeux", Aucun, "9 trous et un éditeur pour dessiner tes parcours. Tire la balle comme un lance-pierre."),
        f(paresseux("🎱 Billard", outil::Cat::Fun, || Box::new(jeux_sport::Billard::new())), "Jeux", Aucun, "Billard à 8 boules, à deux ou contre l'ordi."),
        f(paresseux("🎳 Bowling et pétanque", outil::Cat::Fun, || Box::new(jeux_sport::Boulodrome::new())), "Jeux", Aucun, "Bowling en 10 manches et pétanque contre l'ordi."),
        f(paresseux("💣 Bataille de chars", outil::Cat::Fun, || Box::new(jeux_sport::Chars::new())), "Jeux", Aucun, "Angle, force et vent : les explosions creusent le terrain."),
        f(paresseux("🎡 Parc d'attractions", outil::Cat::Fun, || Box::new(jeux_detente::ParcAttractions::new())), "Jeux", Aucun, "Allées, manèges et stands pour des visiteurs exigeants."),
        f(paresseux("🐠 Aquarium", outil::Cat::Fun, || Box::new(jeux_detente::Aquarium::new())), "Jeux", Aucun, "Nourris et soigne tes poissons : ils vivent même quand l'appli est fermée."),
        f(paresseux("🖍 Monstres dessinés", outil::Cat::Fun, || Box::new(monstres::MonstresDessines::new())), "Jeux", Aucun, "Dessine un monstre avec le doigt : il prend vie et se bat."),
        f(paresseux("🏝 Survie sur une île", outil::Cat::Fun, || Box::new(jeux_detente::Survie::new())), "Jeux", Aucun, "Touche où aller et la case à récolter. Survis aux nuits et construis un radeau."),
        // Réflexion
        f(paresseux("🀄 Mahjong solitaire", outil::Cat::Fun, || Box::new(jeux_detente::Mahjong::new())), "Réflexion", Aucun, "Touche deux tuiles identiques et libres pour les retirer."),
        f(Box::new(minijeux4::SudokuJour::new()), "Réflexion", Chiffres, "La même grille pour tout le monde chaque jour. Touche une case puis un chiffre."),
        f(Box::new(minijeux3::Echecs::new()), "Réflexion", Aucun, "Touche une pièce puis sa case d'arrivée."),
        f(Box::new(minijeux4::Dames::new()), "Réflexion", Aucun, "Dames 10×10, règles internationales."),
        f(Box::new(minijeux4::QuizDrapeaux::new()), "Réflexion", Aucun, "100 pays : drapeaux et capitales."),
        f(Box::new(minijeux3::MotsMeles::new()), "Réflexion", Aucun, "Glisse le doigt sur les lettres d'un mot."),
        f(Box::new(minijeux3::Frappe::new()), "Réflexion", Aucun, "Vitesse de frappe (clavier ⌨ en haut)."),
        f(paresseux("🔢 Le compte est bon et le mot le plus long", outil::Cat::Fun, || Box::new(jeux_mots::ChiffresLettres::new())), "Réflexion", Aucun, "Le jeu télé : tombe pile sur le nombre avec six plaques, puis le mot le plus long avec neuf lettres."),
        f(paresseux("🔀 Anagrammes du jour", outil::Cat::Fun, || Box::new(jeux_mots::Anagrammes::new())), "Réflexion", Aucun, "Cinq mots mélangés chaque jour, les mêmes pour tout le monde."),
        f(paresseux("♞ Problèmes d'échecs du jour", outil::Cat::Fun, || Box::new(echecs_problemes::ProblemesEchecs::new())), "Réflexion", Aucun, "Un problème d'échecs par jour : mat en 1, 2 ou 3 coups."),
        f(paresseux("🧠 Jeux de mémoire du jour", outil::Cat::Fun, || Box::new(apprendre2::Memoire::new())), "Réflexion", Aucun, "Quatre petits jeux de mémoire par jour : couleurs, chiffres, grille, visages."),
        // Sciences
        f(paresseux("✈ Avions au-dessus de chez toi", outil::Cat::Fun, || Box::new(ciel_direct::Avions::new())), "Sciences", Aucun, "Les avions qui passent en ce moment : compagnie, d'où ils viennent, où ils vont."),
        f(paresseux("✈ Viser un avion", outil::Cat::Fun, || Box::new(avions_ar::AvionsAr::new())), "Sciences", Aucun, "Pointe le téléphone vers un avion dans le ciel : Outils te dit lequel c'est."),
        f(Box::new(ciel_direct::Aurores::new()), "Sciences", Aucun, "Météo de l'espace et chances de voir une aurore boréale ce soir, avec alerte."),
        f(paresseux("🦖 Dinosaures", outil::Cat::Fun, || Box::new(dinosaures::Dinosaures::new())), "Sciences", Aucun, "40 dinosaures et reptiles géants : fiches, taille comparée à toi, frise du temps, quiz."),
        f(paresseux("🔭 Ciel en réalité augmentée", outil::Cat::Fun, || Box::new(ciel_ar::CielAr::new())), "Sciences", Aucun, "Pointe le téléphone vers le ciel : les étoiles, planètes et constellations apparaissent là où elles sont vraiment."),
        f(paresseux("🌌 Planétarium", outil::Cat::Fun, || Box::new(espace::Planetarium::new())), "Sciences", Aucun, "Le ciel de ce soir au-dessus de chez toi : étoiles, planètes, constellations."),
        f(paresseux("🪐 Système solaire en 3D", outil::Cat::Fun, || Box::new(espace::SystemeSolaire::new())), "Sciences", Aucun, "Les planètes qui tournent ; glisse pour tourner, accélère le temps."),
        f(paresseux("🧪 Simulateur de physique", outil::Cat::Fun, || Box::new(physique::Physique::new())), "Sciences", Aucun, "Balles, ressorts et dominos : touche pour lancer, glisse pour tirer."),
        f(paresseux("🐇 Simulateur d'écosystème", outil::Cat::Fun, || Box::new(vie::EcosystemeOutil::new())), "Sciences", Aucun, "Herbe, lapins et renards dont les gènes évoluent."),
        f(paresseux("🧬 Évolution en direct", outil::Cat::Fun, || Box::new(vie::Evolution::new())), "Sciences", Aucun, "Des créatures apprennent toutes seules à avancer, génération après génération."),
        f(paresseux("🧮 Aide aux maths", outil::Cat::Quotidien, || Box::new(apprendre::Maths::new())), "Sciences", Aucun, "Équations, fractions, géométrie, avec les étapes expliquées."),
        f(paresseux("🧪 Tableau périodique", outil::Cat::Quotidien, || Box::new(apprendre::Periodique::new())), "Sciences", Aucun, "Tous les éléments, avec leur fiche et un quiz."),
        f(paresseux("🐜 Fourmilière", outil::Cat::Fun, || Box::new(jeux_gestion::Fourmiliere::new())), "Sciences", Aucun, "Une colonie de fourmis qui creuse, cherche à manger et grandit."),
        f(paresseux("📹 Webcams du monde", outil::Cat::Fun, || Box::new(monde_direct::Webcams::new())), "Sciences", Aucun, "Des webcams en direct partout dans le monde : plages, villes, montagnes, animaux."),
        f(paresseux("🌠 Image de l'espace du jour", outil::Cat::Fun, || Box::new(monde_direct::ImageEspace::new())), "Sciences", Aucun, "La photo d'astronomie du jour de la NASA, expliquée en français."),
        f(paresseux("🔤 Alphabets du monde", outil::Cat::Quotidien, || Box::new(apprendre2::Alphabets::new())), "Sciences", Aucun, "Apprends à lire le grec, le russe, le japonais, le coréen, l'arabe et l'hébreu."),
        f(paresseux("🤟 Langue des signes", outil::Cat::Quotidien, || Box::new(apprendre2::LangueDesSignes::new())), "Sciences", Aucun, "L'alphabet de la langue des signes française et des mots de base en vidéo."),
        // Au quotidien
        f(Box::new(quotidien2::Meteo::new()), "Au quotidien", Aucun, "Prévisions heure par heure et sur 7 jours."),
        f(Box::new(quotidien2::Agenda::new()), "Au quotidien", Aucun, "Événements et rappels (affichés quand l'appli est ouverte)."),
        f(Box::new(quotidien3::Ecole::new()), "Au quotidien", Aucun, "Emploi du temps et devoirs."),
        f(Box::new(quotidien3::ComptesRebours::new()), "Au quotidien", Aucun, "Vacances, anniversaires, sorties de jeux…"),
        f(Box::new(quotidien3::Calculatrice::new()), "Au quotidien", Aucun, "Calculs, unités et devises."),
        f(Box::new(quotidien2::EauCalories::new()), "Au quotidien", Aucun, "Verres d'eau et calories de la journée."),
        f(Box::new(quotidien3::Actus::new()), "Au quotidien", Aucun, "Actus de tes sites préférés (RSS)."),
        f(paresseux("📊 Bourse pour de faux", outil::Cat::Fun, || Box::new(bourse::Bourse::new())), "Au quotidien", Aucun, "10 000 € pour de faux à placer sur de vraies actions, et un classement entre amis."),
        f(Box::new(ludique::Des::new()), "Au quotidien", Aucun, "Dés, pile ou face, tirage au sort."),
        f(Box::new(ludique::MotsDePasse::new()), "Au quotidien", Aucun, "Mots de passe solides."),
        f(paresseux("📜 Créateur d'affiches", outil::Cat::Creatif, || Box::new(creatif5::Affiches::new())), "Au quotidien", Aucun, "Affiches pour une fête, un objet perdu, une annonce, à imprimer."),
        f(paresseux("🌙 Le PC qui rêve", outil::Cat::Creatif, || Box::new(reve::PcReve::new())), "Au quotidien", Aucun, "Chaque nuit, une image de rêve et un petit récit tirés de tes photos, musiques et téléchargements du jour."),
        f(paresseux("🌦 Météo sur le bureau", outil::Cat::Fun, || Box::new(meteo_bureau::MeteoBureau::new())), "Sciences", Aucun, "La vraie météo de dehors en animation : pluie, neige qui s'entasse, éclairs, feuilles au vent."),
        f(paresseux("📡 Radar Bluetooth", outil::Cat::Reseau, || Box::new(radar_tel::RadarTel::new())), "Téléphone", Aucun, "Les appareils Bluetooth autour de toi sur un radar. Marche : si le signal monte, tu chauffes (pratique pour des écouteurs perdus)."),
        f(paresseux("🕹 Salle d'arcade", outil::Cat::Fun, || Box::new(arcade::Arcade::new())), "Jeux", Aucun, "Des dizaines de petits jeux d'action, avec des boutons à l'écran."),
        f(paresseux("🧩 Salle des casse-têtes", outil::Cat::Fun, || Box::new(arcade::Arcade::casse_tetes())), "Réflexion", Aucun, "Des dizaines de casse-têtes et jeux de réflexion : tuyaux, kakuro, ponts, tangram, pentominos, dominos…"),
        f(paresseux("🏗 Salle de gestion", outil::Cat::Fun, || Box::new(arcade::Arcade::gestion())), "Jeux", Aucun, "Des dizaines de petits jeux de simulation et de gestion : zoo, burgers, club de foot, colonie sur Mars, aéroport…"),
        f(paresseux("🌍 Petit globe", outil::Cat::Creatif, || Box::new(globe::Globe::new())), "Sciences", Aucun, "Une planète miniature à modeler avec le doigt : terres, mers, villes, saisons."),
        f(paresseux("🔁 Motifs sans couture", outil::Cat::Creatif, || Box::new(creatif5::Motifs::new())), "Au quotidien", Aucun, "Des motifs qui se répètent à l'infini, pour un fond d'écran ou du papier cadeau."),
        f(paresseux("🃏 Cartes de créatures", outil::Cat::Creatif, || Box::new(creer_plus::CartesCreatures::new())), "Au quotidien", Aucun, "Invente tes créatures et leurs attaques, et fais-en des cartes à imprimer."),
        f(paresseux("⏳ Dessin au sable", outil::Cat::Creatif, || Box::new(creer_plus::Sable::new())), "Jeux", Aucun, "Du sable de couleur qui tombe sous ton doigt, de l'eau et des murs de pierre."),
        f(paresseux("✉ Message chiffré pour un ami", outil::Cat::Quotidien, || Box::new(message_secret::ChiffrerTexte::new())), "Au quotidien", Aucun, "Un texte illisible sauf pour qui connaît le mot de passe."),
    ]
}

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Reglages {
    favoris: Vec<String>,
    recents: Vec<String>,
    taille: f32,
    clair: bool,
    /// 0 = comme Android, 1 = sombre, 2 = clair
    theme: u8,
    veille: bool,
    maj_verifiee: u64,
}

/// Touches à rejouer au jeu à l'image suivante.
#[derive(Default)]
struct Injection {
    touches: Vec<Key>,
    texte: String,
}

impl Injection {
    fn appliquer(&mut self, ctx: &egui::Context) {
        if self.touches.is_empty() && self.texte.is_empty() {
            return;
        }
        let touches = std::mem::take(&mut self.touches);
        let texte = std::mem::take(&mut self.texte);
        ctx.input_mut(|i| {
            if !texte.is_empty() {
                i.events.push(egui::Event::Text(texte));
            }
            for k in touches {
                let m = egui::Modifiers::NONE;
                i.events.push(egui::Event::Key { key: k, physical_key: None, pressed: true, repeat: false, modifiers: m });
                i.events.push(egui::Event::Key { key: k, physical_key: None, pressed: false, repeat: false, modifiers: m });
            }
        });
    }
}

pub struct App {
    fiches: Vec<Fiche>,
    ouvert: Option<usize>,
    partage_vu: usize,
    partage_verifie: Instant,
    reglages: Reglages,
    recherche: String,
    clavier: bool,
    majuscules: bool,
    injection: Injection,
    toast: Option<(String, Instant)>,
    joueur2: bool,
    parametres: bool,
    e: commun::Etat,
    theme_verifie: Instant,
    sombre: bool,
}

impl App {
    pub fn new(cc: &eframe::CreationContext) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        polices_du_telephone(&cc.egui_ctx);
        let mut reglages: Reglages = charger("telephone");
        if reglages.taille == 0.0 {
            reglages.taille = 1.0;
        }
        // essai sur PC : OUTILS_OUVRIR=numéro ouvre directement un outil
        let fiches = catalogue();
        let ouvert = std::env::var("OUTILS_OUVRIR").ok().and_then(|x| x.parse().ok()).filter(|k| *k < fiches.len());
        if android::version_android() >= 33 && !android::a_permission("android.permission.POST_NOTIFICATIONS") {
            android::demander(&["android.permission.POST_NOTIFICATIONS"]);
        }
        if reglages.theme == 0 && reglages.clair {
            reglages.theme = 2; // ancien réglage
        }
        if reglages.veille {
            android::veille(true);
        }
        if commun::maintenant() > reglages.maj_verifiee + 86_400 {
            reglages.maj_verifiee = commun::maintenant();
            enregistrer("telephone", &reglages);
            std::thread::spawn(|| {
                let _ = appli::verifier();
            });
        }
        let a = App { fiches, ouvert, partage_vu: 0, partage_verifie: Instant::now(), reglages, recherche: String::new(), clavier: false, majuscules: false, injection: Injection::default(), toast: None, joueur2: false, parametres: false, e: Default::default(), theme_verifie: Instant::now(), sombre: true };
        a.style(&cc.egui_ctx);
        a
    }

    fn style(&self, ctx: &egui::Context) {
        let sombre = match self.reglages.theme {
            1 => true,
            2 => false,
            _ => android::mode_sombre(),
        };
        ctx.set_visuals(if sombre { egui::Visuals::dark() } else { egui::Visuals::light() });
        ctx.style_mut(|s| {
            let t = self.reglages.taille;
            for (st, taille) in [(egui::TextStyle::Body, 17.0), (egui::TextStyle::Button, 17.0), (egui::TextStyle::Heading, 24.0), (egui::TextStyle::Small, 13.0), (egui::TextStyle::Monospace, 15.0)] {
                s.text_styles.insert(st.clone(), egui::FontId::new(taille * t, if st == egui::TextStyle::Monospace { egui::FontFamily::Monospace } else { egui::FontFamily::Proportional }));
            }
            // cibles assez grandes pour un doigt
            s.spacing.button_padding = Vec2::new(14.0, 9.0);
            s.spacing.interact_size = Vec2::new(44.0, 40.0);
            s.spacing.item_spacing = Vec2::new(10.0, 9.0);
            s.spacing.scroll.bar_width = 6.0;
            // un écran de téléphone fait ~360 points de large : curseurs et champs plus courts pour tenir sur une ligne
            s.spacing.slider_width = 140.0;
            s.spacing.text_edit_width = 180.0;
            s.visuals.selection.bg_fill = ROSE.gamma_multiply(0.6);
            s.visuals.hyperlink_color = ROSE;
        });
    }

    fn ouvrir(&mut self, k: usize) {
        self.ouvert = Some(k);
        let nom = self.fiches[k].outil.nom().to_string();
        self.reglages.recents.retain(|n| *n != nom);
        self.reglages.recents.insert(0, nom);
        self.reglages.recents.truncate(6);
        enregistrer("telephone", &self.reglages);
    }

    fn tuile(&mut self, ui: &mut egui::Ui, k: usize, largeur: f32, hauteur: f32) {
        let nom = self.fiches[k].outil.nom();
        let (icone, _) = nom.split_once(' ').unwrap_or(("•", nom));
        let icone = if ui.fonts(|f| f.has_glyphs(&egui::FontId::proportional(32.0), icone)) { icone } else { "✦" };
        let fav = self.reglages.favoris.iter().any(|f| f == nom);
        let (r, rep) = ui.allocate_exact_size(Vec2::new(largeur, hauteur), egui::Sense::click());
        let fond = if rep.is_pointer_button_down_on() { ROSE.gamma_multiply(0.35) } else { ui.visuals().faint_bg_color };
        ui.painter().rect_filled(r, 14.0, fond);
        ui.painter().rect_stroke(r, 14.0, egui::Stroke::new(1.0_f32, ui.visuals().widgets.noninteractive.bg_stroke.color), egui::StrokeKind::Inside);
        ui.painter().text(r.center_top() + Vec2::new(0.0, 30.0), egui::Align2::CENTER_CENTER, icone, egui::FontId::proportional(32.0), ui.visuals().strong_text_color());
        ui.painter().galley(egui::pos2(r.center().x, r.top() + 56.0), titre_tuile(ui, nom, largeur), ui.visuals().text_color());
        if fav {
            ui.painter().text(r.right_top() + Vec2::new(-12.0, 12.0), egui::Align2::CENTER_CENTER, "★", egui::FontId::proportional(14.0), Color32::from_rgb(250, 210, 90));
        }
        if rep.clicked() {
            self.ouvrir(k);
        }
        if rep.long_touched() || rep.secondary_clicked() {
            let n = nom.to_string();
            if fav {
                self.reglages.favoris.retain(|f| *f != n);
                self.toast = Some(("Retiré des favoris".into(), Instant::now()));
            } else {
                self.reglages.favoris.push(n);
                self.toast = Some(("★ Ajouté aux favoris".into(), Instant::now()));
            }
            enregistrer("telephone", &self.reglages);
        }
    }

    fn grille(&mut self, ui: &mut egui::Ui, liste: &[usize]) {
        let colonnes = ((ui.available_width() / 150.0).floor() as usize).clamp(2, 6);
        let esp = 10.0;
        let largeur = (ui.available_width() - esp * (colonnes as f32 - 1.0)) / colonnes as f32;
        for ligne in liste.chunks(colonnes) {
            // la rangée grandit si un nom prend 3 lignes, au lieu que le texte déborde de la tuile
            let hauteur = ligne.iter().map(|&k| 64.0 + titre_tuile(ui, self.fiches[k].outil.nom(), largeur).size().y).fold(92.0, f32::max);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = esp;
                for &k in ligne {
                    self.tuile(ui, k, largeur, hauteur);
                }
            });
        }
    }

    fn accueil(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Outils").size(30.0).strong().color(ROSE));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button(RichText::new("⚙").size(20.0)).clicked() {
                    self.parametres = true;
                }
                if ui.button("A+").clicked() {
                    self.reglages.taille = (self.reglages.taille + 0.1).min(1.6);
                    enregistrer("telephone", &self.reglages);
                    self.style(ui.ctx());
                }
                if ui.button("A−").clicked() {
                    self.reglages.taille = (self.reglages.taille - 0.1).max(0.8);
                    enregistrer("telephone", &self.reglages);
                    self.style(ui.ctx());
                }
            });
        });
        if let Some((v, _)) = appli::MAJ.lock().unwrap().clone() {
            if ui.add(egui::Button::new(RichText::new(format!("⬆ Nouvelle version {v} disponible : touche pour l'installer")).strong()).fill(ROSE.gamma_multiply(0.5)).min_size(Vec2::new(ui.available_width(), 40.0))).clicked() {
                self.parametres = true;
            }
        }
        let r = ui.add(egui::TextEdit::singleline(&mut self.recherche).hint_text("🔎 Chercher un jeu ou un outil").desired_width(f32::INFINITY).margin(Vec2::new(10.0, 8.0)));
        if r.gained_focus() {
            self.clavier = true;
        }
        let q = self.recherche.trim().to_lowercase();
        if !q.is_empty() {
            let liste: Vec<usize> = (0..self.fiches.len()).filter(|k| self.fiches[*k].outil.nom().to_lowercase().contains(&q) || self.fiches[*k].aide.to_lowercase().contains(&q)).collect();
            if liste.is_empty() {
                ui.weak("Rien trouvé.");
            }
            self.grille(ui, &liste);
            return;
        }
        let trouver = |noms: &[String], fiches: &[Fiche]| -> Vec<usize> { noms.iter().filter_map(|n| fiches.iter().position(|f| f.outil.nom() == n)).collect() };
        let fav = trouver(&self.reglages.favoris, &self.fiches);
        if !fav.is_empty() {
            ui.add_space(6.0);
            ui.label(RichText::new("★ Favoris").size(19.0).strong());
            self.grille(ui, &fav);
        }
        let rec: Vec<usize> = trouver(&self.reglages.recents, &self.fiches).into_iter().filter(|k| !fav.contains(k)).take(4).collect();
        if !rec.is_empty() {
            ui.add_space(6.0);
            ui.label(RichText::new("🕘 Récents").size(19.0).strong());
            self.grille(ui, &rec);
        }
        for (icone, nom) in RUBRIQUES {
            let liste: Vec<usize> = (0..self.fiches.len()).filter(|k| self.fiches[*k].rubrique == nom).collect();
            ui.add_space(8.0);
            ui.label(RichText::new(format!("{icone} {nom}")).size(19.0).strong());
            self.grille(ui, &liste);
        }
        ui.add_space(10.0);
        ui.weak("Appui long sur une tuile : l'ajouter aux favoris. Les jeux en réseau marchent avec Outils sur PC, sur le même Wi-Fi.");
    }

    /// Affiche l'outil ouvert. Les jeux pensés pour un écran de PC (plateaux de 600 px…) dépassent :
    /// on baisse alors le zoom de l'appli juste assez pour qu'ils tiennent en largeur (egui recalcule
    /// tout, appuis compris), et on revient au zoom normal en quittant l'outil.
    fn outil_ajuste(&mut self, ui: &mut egui::Ui, k: usize) {
        let dispo = ui.available_width();
        let mut deborde = 0.0f32;
        egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
            ui.set_max_width(dispo);
            ui.weak(self.fiches[k].aide);
            ui.separator();
            let debut = ui.min_rect().left();
            self.fiches[k].outil.ui(ui);
            ui.add_space(30.0);
            deborde = ui.min_rect().right() - debut;
        });
        // exemple bureau : OUTILS_MESURE=1 dit si l'outil sort de l'écran (OUTILS_LARGEUR=360 pour un petit téléphone)
        #[cfg(not(target_os = "android"))]
        if std::env::var("OUTILS_MESURE").is_ok() {
            eprintln!("MESURE {} dispo={dispo:.0} deborde={deborde:.0} zoom={:.2}", self.fiches[k].outil.nom(), ui.ctx().zoom_factor());
        }
        // pas pendant une image de mise en place (grilles, fenêtres…) : elle déborde souvent une seule fois
        if deborde > dispo + 12.0 && !ui.ctx().will_discard() {
            let z = (ui.ctx().zoom_factor() * dispo / deborde).max(0.8); // en dessous, le texte devient illisible : on fait défiler
            if z < ui.ctx().zoom_factor() - 0.01 {
                ui.ctx().set_zoom_factor(z);
            }
        }
    }

    /// Paramètres : apparence, veille, mises à jour, sauvegarde.
    fn parametres_ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if ui.add(egui::Button::new(RichText::new(ou(ui, "⬅", "<")).size(24.0)).min_size(Vec2::new(52.0, 44.0))).clicked() {
                self.parametres = false;
            }
            ui.heading("Paramètres");
        });
        commun::etat_ui(ui, &self.e);
        let mut change = false;
        ui.label(RichText::new("🎨 Apparence").size(19.0).strong());
        ui.horizontal(|ui| {
            for (k, n) in ["Comme le téléphone", "Sombre", "Clair"].iter().enumerate() {
                change |= ui.selectable_value(&mut self.reglages.theme, k as u8, *n).changed();
            }
        });
        ui.horizontal(|ui| {
            ui.label("Taille du texte");
            if ui.button("A−").clicked() {
                self.reglages.taille = (self.reglages.taille - 0.1).max(0.8);
                change = true;
            }
            if ui.button("A+").clicked() {
                self.reglages.taille = (self.reglages.taille + 0.1).min(1.6);
                change = true;
            }
        });
        ui.separator();
        ui.label(RichText::new("🔔 Rester actif quand l'appli est fermée").size(19.0).strong());
        if ui.checkbox(&mut self.reglages.veille, "Garder Outils en veille (rappels, coupures, intrus, forfait, « faire sonner » depuis le PC)").changed() {
            android::veille(self.reglages.veille);
            change = true;
        }
        ui.weak("Une petite notification permanente l'indique : c'est obligatoire sur Android.");
        if android::version_android() >= 33 && !android::a_permission("android.permission.POST_NOTIFICATIONS") {
            ui.colored_label(commun::ORANGE, "Les notifications d'Outils sont bloquées : tu ne verras ni rappels, ni alertes (intrus, forfait, batterie, messages du PC).");
            if ui.button("🔔 Autoriser les notifications").clicked() {
                android::demander(&["android.permission.POST_NOTIFICATIONS"]);
            }
            commun::refus_ui(ui, "android.permission.POST_NOTIFICATIONS");
        }
        if self.reglages.veille && !android::sans_optimisation_batterie() && ui.button("🔋 Ne pas couper Outils pour économiser la batterie").clicked() {
            android::ouvrir_reglage("android.settings.IGNORE_BATTERY_OPTIMIZATION_SETTINGS", false);
            self.e.lock().unwrap().1 = "Dans la liste : Outils › « Ne pas optimiser ».".into();
        }
        ui.separator();
        ui.label(RichText::new("⬆ Mises à jour").size(19.0).strong());
        ui.label(format!("Version installée : {}", appli::VERSION));
        let maj = appli::MAJ.lock().unwrap().clone();
        match maj {
            Some((v, url)) => {
                ui.label(RichText::new(format!("Nouvelle version {v} disponible !")).strong().color(commun::VERT));
                if !android::peut_installer() {
                    ui.weak("Android doit d'abord autoriser Outils à installer ses mises à jour.");
                    if ui.button("Autoriser").clicked() {
                        android::ouvrir_reglage("android.settings.MANAGE_UNKNOWN_APP_SOURCES", true);
                    }
                } else if commun::gros_bouton(ui, "⬇ Télécharger et installer") {
                    commun::en_fond(&self.e, "Téléchargement…", move || appli::installer(&url).map(|_| "Confirme l'installation dans la fenêtre d'Android.".into()));
                }
            }
            None => {
                if ui.button("Vérifier maintenant").clicked() {
                    commun::en_fond(&self.e, "Vérification…", || Ok(match appli::verifier()? {
                        Some((v, _)) => format!("Version {v} disponible"),
                        None => "✔ Tu as la dernière version.".into(),
                    }));
                }
            }
        }
        ui.separator();
        ui.label(RichText::new("💾 Sauvegarde").size(19.0).strong());
        ui.weak("Favoris, records, badges, agenda, réglages… dans un fichier (Téléchargements › Outils), à garder ou à envoyer au PC.");
        ui.horizontal_wrapped(|ui| {
            if ui.button("💾 Sauvegarder").clicked() {
                commun::en_fond(&self.e, "Sauvegarde…", || appli::sauvegarder().map(|p| format!("✔ {}", p.display())));
            }
            let pc: Option<monpc::Pc> = charger("pc");
            if let Some(pc) = pc.filter(|p| !p.ip.is_empty()) {
                if ui.button("🖥 Sauvegarder sur le PC").clicked() {
                    commun::en_fond(&self.e, "Envoi au PC…", move || {
                        let p = appli::sauvegarder()?;
                        let b = std::fs::read(&p).map_err(|e| e.to_string())?;
                        pc.post(&format!("/envoyer?nom={}", monpc::encoder(&p.file_name().unwrap_or_default().to_string_lossy())), &b)?;
                        Ok("✔ Sauvegarde envoyée au PC (Téléchargements › Depuis le téléphone)".into())
                    });
                }
            }
        });
        for p in appli::sauvegardes().into_iter().take(5) {
            ui.horizontal(|ui| {
                ui.label(p.file_name().unwrap_or_default().to_string_lossy());
                if ui.small_button("↩ Restaurer").clicked() {
                    let r = std::fs::read_to_string(&p).map_err(|e| e.to_string()).and_then(|t| serde_json::from_str(&t).map_err(|e| e.to_string())).and_then(|j| appli::restaurer_json(&j, &appli::dossier_donnees()));
                    match r {
                        Ok(n) => {
                            self.e.lock().unwrap().1 = format!("✔ {n} fichiers restaurés : l'appli redémarre.");
                            // les outils relisent leurs réglages au lancement
                            android::arriere_plan();
                            std::process::exit(0);
                        }
                        Err(e) => self.e.lock().unwrap().1 = format!("✖ {e}"),
                    }
                }
            });
        }
        if change {
            enregistrer("telephone", &self.reglages);
            self.style(ui.ctx());
        }
    }

    /// Manette tactile : chaque appui devient une vraie touche pour le jeu.
    fn manette(&mut self, ui: &mut egui::Ui) {
        let t = 64.0;
        let bouton = |ui: &mut egui::Ui, texte: &str| ui.add_sized([t, t], egui::Button::new(RichText::new(texte).size(26.0)).corner_radius(t / 2.0)).clicked();
        ui.horizontal(|ui| {
            ui.checkbox(&mut self.joueur2, "2e joueur (ZQSD)");
        });
        ui.horizontal(|ui| {
            // croix directionnelle
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.add_space(t + 8.0);
                    if bouton(ui, ou(ui, "⬆", "^")) {
                        self.injection.touches.push(if self.joueur2 { Key::Z } else { Key::ArrowUp });
                    }
                });
                ui.horizontal(|ui| {
                    if bouton(ui, ou(ui, "⬅", "<")) {
                        self.injection.touches.push(if self.joueur2 { Key::Q } else { Key::ArrowLeft });
                    }
                    ui.add_space(t + 8.0);
                    if bouton(ui, ou(ui, "➡", ">")) {
                        self.injection.touches.push(if self.joueur2 { Key::D } else { Key::ArrowRight });
                    }
                });
                ui.horizontal(|ui| {
                    ui.add_space(t + 8.0);
                    if bouton(ui, ou(ui, "⬇", "v")) {
                        self.injection.touches.push(if self.joueur2 { Key::S } else { Key::ArrowDown });
                    }
                });
            });
            ui.add_space(24.0);
            ui.vertical(|ui| {
                ui.add_space(t / 2.0);
                if ui.add_sized([t * 1.6, t], egui::Button::new(RichText::new("Espace").size(18.0))).clicked() {
                    self.injection.touches.push(Key::Space);
                }
                if ui.add_sized([t * 1.6, t], egui::Button::new(RichText::new("Entrée").size(18.0))).clicked() {
                    self.injection.touches.push(Key::Enter);
                }
            });
        });
    }

    fn chiffres(&mut self, ui: &mut egui::Ui) {
        let touches = [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5, Key::Num6, Key::Num7, Key::Num8, Key::Num9];
        let l = ((ui.available_width() - 9.0 * 4.0) / 10.0).clamp(26.0, 60.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            ui.spacing_mut().button_padding = Vec2::new(2.0, 2.0);
            for (k, t) in touches.iter().enumerate() {
                if ui.add_sized([l, l * 1.1], egui::Button::new(RichText::new((k + 1).to_string()).size(24.0).strong())).clicked() {
                    self.injection.touches.push(*t);
                }
            }
            if ui.add_sized([l, l * 1.1], egui::Button::new(RichText::new("✖").size(22.0))).clicked() {
                self.injection.touches.push(Key::Backspace);
            }
        });
    }

    /// Clavier à l'écran : marche pour tous les champs de texte, même si le clavier d'Android ne s'ouvre pas.
    fn clavier(&mut self, ui: &mut egui::Ui) {
        let lignes: [&str; 4] = if self.majuscules { ["AZERTYUIOP", "QSDFGHJKLM", "WXCVBN'-", "1234567890"] } else { ["azertyuiop", "qsdfghjklm", "wxcvbné'", "1234567890"] };
        let l = ((ui.available_width() - 9.0 * 4.0) / 10.0).clamp(24.0, 56.0);
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
        ui.spacing_mut().button_padding = Vec2::new(2.0, 2.0);
        for ligne in lignes {
            ui.horizontal(|ui| {
                for c in ligne.chars() {
                    if ui.add_sized([l, l * 1.05], egui::Button::new(RichText::new(c.to_string()).size(19.0))).clicked() {
                        self.injection.texte.push(c);
                    }
                }
            });
        }
        ui.horizontal(|ui| {
            if ui.add_sized([l * 1.5, l], egui::SelectableLabel::new(self.majuscules, RichText::new("⇧").size(20.0))).clicked() {
                self.majuscules = !self.majuscules;
            }
            for c in ['à', 'è', 'ç', ',', '.', '?'] {
                if ui.add_sized([l * 0.9, l], egui::Button::new(RichText::new(c.to_string()).size(18.0))).clicked() {
                    self.injection.texte.push(c);
                }
            }
            if ui.add_sized([l * 2.0, l], egui::Button::new("espace")).clicked() {
                self.injection.texte.push(' ');
            }
            if ui.add_sized([l * 1.3, l], egui::Button::new(RichText::new("✖").size(20.0))).clicked() {
                self.injection.touches.push(Key::Backspace);
            }
            if ui.add_sized([l * 1.3, l], egui::Button::new(RichText::new("⏎").size(20.0))).clicked() {
                self.injection.touches.push(Key::Enter);
            }
        });
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.injection.appliquer(ctx);
        // Échap (clavier branché) : comme ←
        let retour = ctx.input(|i| i.key_pressed(Key::Escape));
        if retour {
            if self.clavier {
                self.clavier = false;
            } else if self.parametres {
                self.parametres = false;
            } else if self.ouvert.is_some() {
                self.ouvert = None;
            } else {
                android::arriere_plan();
            }
        }
        // thème « comme Android » : suit le mode sombre du téléphone
        if self.reglages.theme == 0 && self.theme_verifie.elapsed() > Duration::from_secs(3) {
            self.theme_verifie = Instant::now();
            let s = android::mode_sombre();
            if s != self.sombre {
                self.sombre = s;
                self.style(ctx);
            }
        }
        for f in self.fiches.iter_mut() {
            f.outil.tic(ctx);
        }
        // un outil passe la main à un autre, ou quelque chose vient d'être partagé vers Outils
        let mut a_ouvrir = outil::OUVRIR.lock().ok().and_then(|mut o| o.take());
        if self.partage_verifie.elapsed() > Duration::from_millis(1500) {
            self.partage_verifie = Instant::now();
            let n = partage_tel::en_attente();
            if n > 0 && n != self.partage_vu {
                a_ouvrir = Some("📥 Reçu par partage".into());
            }
            self.partage_vu = n;
        }
        if let Some(nom) = a_ouvrir {
            if let Some(k) = self.fiches.iter().position(|f| f.outil.nom() == nom) {
                self.parametres = false;
                self.ouvrir(k);
            }
        }
        if let Some((t, m)) = systeme::NOTIFICATIONS.lock().ok().and_then(|mut n| n.pop()) {
            self.toast = Some((format!("{t} — {m}"), Instant::now()));
        }
        let ouvert = self.ouvert;
        egui::TopBottomPanel::top("haut").show(ctx, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ouvert.is_some() && ui.add(egui::Button::new(RichText::new(ou(ui, "⬅", "<")).size(24.0)).min_size(Vec2::new(52.0, 44.0))).clicked() {
                    self.ouvert = None;
                    self.clavier = false;
                }
                // boutons de droite d'abord : le titre prend la place qui reste, coupé par « … » s'il est trop long
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.toggle_value(&mut self.clavier, RichText::new("⌨").size(22.0));
                    if ui.add(egui::Button::new(RichText::new(ou(ui, "🎲", "?")).size(22.0))).on_hover_text("Un outil au hasard").clicked() {
                        let v: Vec<usize> = (0..self.fiches.len()).filter(|k| Some(*k) != ouvert).collect();
                        if !v.is_empty() {
                            self.ouvrir(v[outil::hasard(v.len() as u64) as usize]);
                            self.clavier = false;
                        }
                    }
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| match ouvert {
                        Some(k) => {
                            let nom = self.fiches[k].outil.nom();
                            let nom = if ui.fonts(|f| f.has_glyphs(&egui::FontId::proportional(20.0), nom)) { nom } else { nom.split_once(' ').map_or(nom, |x| x.1) };
                            ui.add(egui::Label::new(RichText::new(nom).size(20.0).strong()).truncate());
                        }
                        None => {
                            ui.label(RichText::new("Accueil").size(18.0).weak());
                        }
                    });
                });
            });
            ui.add_space(2.0);
        });
        if let Some((t, quand)) = &self.toast {
            if quand.elapsed() < Duration::from_secs(4) {
                egui::TopBottomPanel::top("toast").show(ctx, |ui| {
                    ui.label(RichText::new(t).color(Color32::WHITE).strong());
                });
                ctx.request_repaint_after(Duration::from_millis(500));
            } else {
                self.toast = None;
            }
        }
        // commandes en bas : clavier, manette ou chiffres
        let pave = ouvert.map(|k| self.fiches[k].pave).unwrap_or(Pave::Aucun);
        if self.clavier || pave != Pave::Aucun {
            egui::TopBottomPanel::bottom("bas").show(ctx, |ui| {
                ui.add_space(6.0);
                if self.clavier {
                    self.clavier(ui);
                } else if pave == Pave::Manette {
                    self.manette(ui);
                } else {
                    self.chiffres(ui);
                }
                ui.add_space(10.0);
            });
        }
        if self.parametres {
            egui::CentralPanel::default().show(ctx, |ui| {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| self.parametres_ui(ui));
            });
            return;
        }
        egui::CentralPanel::default().show(ctx, |ui| match self.ouvert {
            None => {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| self.accueil(ui));
            }
            Some(k) => self.outil_ajuste(ui, k),
        });
        // de retour à l'accueil : zoom adapté à la largeur de l'écran
        let z = zoom_ecran(ctx);
        if (self.ouvert.is_none() && (ctx.zoom_factor() - z).abs() > 0.01) || ctx.zoom_factor() > z + 0.01 {
            ctx.set_zoom_factor(z);
        }
    }
}

/// Zoom qui donne à chaque téléphone la même mise en page qu'un écran de 360 points (celle sur laquelle
/// tous les outils sont vérifiés) : plus petit sur un écran étroit, un peu plus grand sur un grand écran,
/// sans jamais étirer le texte (egui redessine les lettres à la bonne taille).
fn zoom_ecran(ctx: &egui::Context) -> f32 {
    // largeur réelle de l'écran (en dp d'Android), sans le zoom
    let largeur = ctx.input(|i| i.screen_rect.width() * i.pixels_per_point / i.viewport().native_pixels_per_point.unwrap_or(i.pixels_per_point));
    (largeur / 360.0).clamp(0.8, 1.1)
}

/// Point d'entrée Android.
#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    android_logger::init_once(android_logger::Config::default().with_max_level(log::LevelFilter::Info).with_tag("Outils"));
    if let Some(d) = app.internal_data_path() {
        let _ = outil::DOSSIER.set(d);
    }
    let options = eframe::NativeOptions { android_app: Some(app), ..Default::default() };
    let r = eframe::run_native("Outils", options, Box::new(|cc| Ok(Box::new(App::new(cc)))));
    if let Err(e) = r {
        log::error!("Outils : {e}");
    }
}

/// Pour essayer l'appli sur PC : `cargo run --example bureau`.
pub fn lancer_bureau() -> eframe::Result {
    let largeur = std::env::var("OUTILS_LARGEUR").ok().and_then(|x| x.parse().ok()).unwrap_or(412.0);
    let options = eframe::NativeOptions { viewport: egui::ViewportBuilder::default().with_inner_size([largeur, 870.0]), ..Default::default() };
    eframe::run_native("Outils (téléphone)", options, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}
