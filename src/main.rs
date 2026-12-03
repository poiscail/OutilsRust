#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Outils : tous les outils dans un seul programme.
mod bureau;
#[cfg(test)]
mod essai;
mod bureau_vivant;
mod bureau_vivant2;
mod atelier_ia;
mod zoo;
mod fichiers_plus;
mod photos_plus;
mod reseau_maison;
mod vie_privee;
mod message_secret;
mod creer_plus;
mod capture;
mod coeur;
mod coffre;
mod coffrefichiers;
mod creatif;
mod demarrage;
mod dependances;
mod discord;
mod convertisseur;
mod disque;
mod economiseur;
mod extras;
mod fiches;
mod menu;
mod moi;
mod fichiers2;
mod outil;
mod pdf;
mod dnd;
mod hosts;
mod images;
mod jeux2;
mod jeux3;
mod lanceur;
mod lanceurs;
mod jeux7;
mod dns_maison;
mod maintenance;
mod sauvegarde_auto;
mod indesirables;
mod nouveau_pc;
mod banc;
mod secu_reseau;
mod ports_risques;
mod secu_mdp;
mod secu_fichiers;
mod ctf;
mod secu_pc;
mod pratique;
mod upnp;
mod vpn;
mod musique;
mod createur;
mod profils;
mod fete;
mod atelier;
mod calque;
mod compagnon;
mod scene;
mod guide_jeu;
mod blocs;
mod apprendre;
mod ia;
mod detourage;
mod manette_virtuelle;
mod webcam_virtuelle;
mod navigateur;
mod nav_extensions;
mod physique;
mod espace;
mod jeux_plus;
mod creatif_plus;
mod logique;
mod multiroom;
mod vie;
mod robots;
mod annotation;
mod papiers;
mod sans_dossiers;
mod donjon;
mod agent;
mod bureau_infini;
mod catalogue_prix;
mod magasins;
mod ciel_direct;
mod dinosaures;
mod bourse;
mod jeux_mots;
mod echecs_problemes;
mod jeux_construire;
mod jeux_action;
mod jeux_plateau;
mod jeux_gestion;
mod jeux_sport;
mod jeux_detente;
mod monstres;
mod creatif5;
mod monde_direct;
mod tableau_blanc;
mod apprendre2;
mod reve;
mod course_fenetres;
mod honte;
mod meteo_bureau;
mod globe;
mod radar_bt;
mod arcade;
mod arcade1;
mod arcade2;
mod arcade3;
mod arcade4;
mod casse1;
mod casse2;
mod casse3;
mod casse4;
mod gestion1;
mod gestion2;
mod gestion3;
mod gestion4;
mod listes;
mod ludique;
mod macros;
mod majlogiciels;
mod minecraft;
mod minijeux;
mod minuteur;
mod mcplus;
mod mcplus2;
mod fichiers3;
mod systeme3;
mod quotidien2;
mod micro;
mod creatif2;
mod interface;
mod interface2;
mod jeux5;
mod fichiers5;
mod systeme5;
mod creatif4;
mod minijeux4;
mod recherche;
mod pont;
mod jeux6;
mod recuperer;
mod jeux4;
mod mcplus3;
mod fichiers4;
mod systeme4;
mod reseau3;
mod quotidien3;
mod creatif3;
mod minijeux3;
mod minijeux2;
mod mixeur;
mod moniteur;
mod mods;
mod notes;
mod optimiseur;
mod planif;
mod pressepapiers;
mod promos;
mod quotidien;
mod renommer;
mod reseau;
mod reseau2;
mod santedisque;
mod sauvegardes;
mod son;
mod speedrun;
mod steam2;
mod systeme;
mod systeme2;
mod tests_materiel;
mod telephone;
mod theme;
mod traducteur;
mod video;
mod viseur;
mod voix;
mod tradinstant;
mod tri;

use eframe::egui;
use outil::Cat;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering::Relaxed;
use std::time::{Duration, Instant};

/// Dossier "Outils" : le premier parent de l'exe qui contient OutilsRust.
fn racine() -> PathBuf {
    let exe = std::env::current_exe().unwrap_or_default();
    exe.ancestors().find(|d| d.join("OutilsRust").is_dir()).map(Path::to_path_buf)
        .unwrap_or_else(|| exe.parent().map(Path::to_path_buf).unwrap_or_default())
}

const ONGLETS: &[&str] = &[
    "🏠 Accueil", "📂 Tri Téléchargements", "🎮 Lanceur Jeux", "🔒 Coffre", "🌐 Traducteur", "📋 Presse-papiers",
    "⛏ Serveur Minecraft", "📊 Moniteur Jeu", "🚀 Optimiseur", "✏ Renommer", "⏱ Minuteur", "🎨 Personnaliser",
    "💽 Espace disque", "💾 Sauvegardes jeux", "🔁 Convertisseur", "📝 Notes", "📡 Réseau", "💬 Discord", "📸 Capture", "🎚 Mixeur audio", "🗓 Planificateur", "📱 Téléphone", "🌙 Ne pas déranger", "🔌 Démarrage PC", "🏷 Promos Steam", "🧩 Mods", "⬆ Mises à jour logiciels", "🩺 Santé des disques", "🗄 Coffre de fichiers", "🎯 Viseur", "⌨ Macros", "💭 Traduction instantanée", "🌌 Économiseur d'écran",
];
const PRESSE: usize = 5;
/// Catégorie de chaque onglet historique (None : l'Accueil, toujours en haut).
const CATS: [Option<Cat>; 33] = [
    None, Some(Cat::Fichiers), Some(Cat::Jeux), Some(Cat::Quotidien), Some(Cat::Quotidien), Some(Cat::Quotidien), Some(Cat::Minecraft),
    Some(Cat::Jeux), Some(Cat::Systeme), Some(Cat::Fichiers), Some(Cat::Quotidien), Some(Cat::Fun), Some(Cat::Fichiers), Some(Cat::Jeux),
    Some(Cat::Fichiers), Some(Cat::Quotidien), Some(Cat::Reseau), Some(Cat::Reseau), Some(Cat::Creatif), Some(Cat::Creatif), Some(Cat::Systeme),
    Some(Cat::Reseau), Some(Cat::Quotidien), Some(Cat::Systeme), Some(Cat::Jeux), Some(Cat::Jeux), Some(Cat::Systeme), Some(Cat::Systeme),
    Some(Cat::Fichiers), Some(Cat::Jeux), Some(Cat::Jeux), Some(Cat::Quotidien), Some(Cat::Fun),
];

fn go(octets: u64) -> String {
    format!("{:.0} Go", octets as f64 / (1u64 << 30) as f64)
}

struct App {
    tri: tri::Tri,
    lanceur: lanceur::Lanceur,
    coffre: coffre::CoffreUi,
    traducteur: traducteur::Traducteur,
    presse: pressepapiers::PressePapiers,
    minecraft: minecraft::Minecraft,
    moniteur: moniteur::Moniteur,
    optimiseur: optimiseur::Optimiseur,
    renommer: renommer::Renommer,
    minuteur: minuteur::Minuteur,
    disque: disque::Disque,
    sauvegardes: sauvegardes::Sauvegardes,
    convertisseur: convertisseur::Convertisseur,
    notes: notes::Notes,
    reseau: reseau::Reseau,
    discord: discord::Discord,
    capture: capture::Capture,
    mixeur: mixeur::Mixeur,
    planif: planif::Planif,
    telephone: telephone::Telephone,
    dnd: dnd::Dnd,
    demarrage: demarrage::DemarragePc,
    promos: promos::Promos,
    mods: mods::Mods,
    majlog: majlogiciels::MajLogiciels,
    sante: santedisque::SanteDisque,
    coffre_f: coffrefichiers::CoffreFichiers,
    viseur: viseur::Viseur,
    macros: macros::Macros,
    tradinstant: tradinstant::TradInstant,
    economiseur: economiseur::Economiseur,
    theme: theme::Theme,
    maj: systeme::MajPartagee,
    maj_ignoree: bool,
    disques: (Option<Instant>, Vec<(String, u64, u64)>),
    lance_au_demarrage: bool, // lancé par Windows : on démarre rangé
    onglet: usize,            // index dans ONGLETS, puis dans extras (à partir de ONGLETS.len())
    extras: Vec<Box<dyn outil::Outil>>,
    recherche: String,
    favoris: Vec<String>,
    palette: Option<(String, usize)>, // Ctrl+K : texte, ligne choisie
    plantages: usize,
    erreur_onglet: Option<(usize, String)>,
    dock: interface::Dock,
    notifs_ouvert: bool,
    visite: Option<usize>,
    mini: Option<egui::Vec2>, // mode mini : taille d'avant
    nouveautes: bool,
    tv: bool,
    manette: u16,
    accueil_cfg: moi::Accueil,
    edition_accueil: bool,
    nouveaux: menu::Nouveaux,
    aide: bool,
    precedent: String,
    premiere_image: bool,
    tablette: bool,
    tab_cat: Option<Cat>,
    code_profil: String,
}

impl App {
    fn new(cc: &eframe::CreationContext) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx); // jaquettes des jeux
        menu::charger_langue();
        systeme::nettoyer_ancienne();
        let racine = racine();
        let theme = theme::Theme::new(); // règle aussi notifications, zone et raccourci
        systeme::lancer(cc.egui_ctx.clone());
        coeur::raccourci_palette();
        systeme3::lancer_retardes();
        let maj = systeme::MajPartagee::default();
        if theme.r.maj {
            systeme::verifier(maj.clone());
        }
        let minecraft = minecraft::Minecraft::new();
        let sauvegardes = sauvegardes::Sauvegardes::new();
        let planif = planif::Planif::new(planif::Executeur { mc: minecraft.pilote(), jeux: sauvegardes.poignee() });
        let telephone = telephone::Telephone::new(minecraft.pilote());
        let moniteur = moniteur::Moniteur::new(&racine);
        let _ = telephone::MESURES.set(moniteur.lecteur());
        let extras = extras::tous(minecraft.pilote(), moniteur.lecteur());
        App {
            tri: tri::Tri::new(&racine), lanceur: lanceur::Lanceur::new(), coffre: coffre::CoffreUi::new(), traducteur: traducteur::Traducteur::new(),
            presse: pressepapiers::PressePapiers::new(), minecraft, moniteur,
            optimiseur: optimiseur::Optimiseur::new(), renommer: renommer::Renommer::new(), minuteur: minuteur::Minuteur::new(), disque: disque::Disque::new(), sauvegardes, convertisseur: convertisseur::Convertisseur::new(), notes: notes::Notes::new(), reseau: reseau::Reseau::new(), discord: discord::Discord::new(), capture: capture::Capture::new(), mixeur: mixeur::Mixeur::new(), planif, telephone, dnd: dnd::Dnd::new(), demarrage: demarrage::DemarragePc::new(), promos: promos::Promos::new(), mods: mods::Mods::new(), majlog: majlogiciels::MajLogiciels::new(),
            sante: santedisque::SanteDisque::new(), coffre_f: coffrefichiers::CoffreFichiers::new(), viseur: viseur::Viseur::new(), macros: macros::Macros::new(), tradinstant: tradinstant::TradInstant::new(),
            economiseur: economiseur::Economiseur::new(theme.dossier_fonds().to_path_buf()), theme, maj,
            maj_ignoree: false, disques: (None, vec![]), lance_au_demarrage: std::env::args().any(|a| a == "--demarrage"), onglet: 0, extras, favoris: outil::charger("onglets_favoris"), palette: None, plantages: coeur::nouveaux_plantages(), erreur_onglet: None, recherche: String::new(),
            dock: interface::Dock::new(), notifs_ouvert: false, visite: interface::visite_a_faire().then_some(0), mini: None, nouveautes: interface2::nouvelle_version(), tv: false, manette: 0,
            accueil_cfg: moi::Accueil::charger(), edition_accueil: false, nouveaux: menu::Nouveaux::default(), aide: false, precedent: String::new(), premiere_image: true,
            tablette: tablette_au_demarrage(), tab_cat: None, code_profil: String::new(),
        }
    }

    fn accueil(&mut self, ui: &mut egui::Ui) {
        use menu::t;
        ui.horizontal(|ui| {
            ui.heading(t("Accueil"));
            if ui.small_button(t("❓ Visite guidée")).clicked() {
                self.visite = Some(0);
            }
            if ui.selectable_label(self.edition_accueil, t("✏ Personnaliser l'accueil")).clicked() {
                self.edition_accueil = !self.edition_accueil;
            }
        });
        if self.edition_accueil {
            egui::Frame::group(ui.style()).show(ui, |ui| {
                self.accueil_cfg.editeur(ui);
                ui.weak(if menu::en() { "Tick the sections to show, reorder them, and hide a summary line with its ✖." } else { "Coche les sections à afficher, change leur ordre, et masque une ligne de résumé avec son ✖." });
                if ui.button(t("Terminé")).clicked() {
                    self.edition_accueil = false;
                }
            });
        }
        ui.add_space(8.0);
        let tous = self.entrees();
        let ordre: Vec<String> = self.accueil_cfg.ordre.iter().filter(|o| !self.accueil_cfg.cachees.contains(o)).cloned().collect();
        for section in ordre {
            match section.as_str() {
                "favoris" => {
                    if self.favoris.is_empty() {
                        continue;
                    }
                    ui.strong(t("Favoris"));
                    ui.horizontal_wrapped(|ui| {
                        for (i, n, _) in tous.iter().filter(|e| self.favoris.contains(&e.1)) {
                            if ui.add(egui::Button::new(menu::affiche(n)).min_size(egui::vec2(170.0, 34.0))).clicked() {
                                self.onglet = *i;
                            }
                        }
                    });
                }
                "recents" => {
                    let r = menu::recents();
                    if r.is_empty() {
                        continue;
                    }
                    ui.strong(t("🕘 Récents"));
                    ui.horizontal_wrapped(|ui| {
                        for n in r.iter().take(6) {
                            if let Some(e) = tous.iter().find(|e| e.1 == *n) {
                                if ui.button(menu::affiche(n)).clicked() {
                                    self.onglet = e.0;
                                }
                            }
                        }
                    });
                }
                "disques" => {
                    if self.disques.0.is_none_or(|t| t.elapsed() > Duration::from_secs(30)) {
                        self.disques = (Some(Instant::now()), systeme::disques());
                    }
                    ui.strong(t("Disques"));
                    for (d, libre, total) in &self.disques.1 {
                        let pris = 1.0 - *libre as f32 / (*total).max(1) as f32;
                        ui.horizontal(|ui| {
                            ui.label(d);
                            ui.add(egui::ProgressBar::new(pris).desired_width(260.0).text(format!("{} libres sur {}", go(*libre), go(*total))));
                        });
                    }
                }
                "resumes" => {
                    let coffre = match self.coffre.faibles() {
                        None => "Verrouillé".to_string(),
                        Some(0) => "Ouvert · aucun mot de passe faible".to_string(),
                        Some(n) => format!("Ouvert · {n} mot(s) de passe faible(s)"),
                    };
                    let mut lignes: Vec<(usize, String, String)> = [
                        (1, self.tri.resume()),
                        (6, self.minecraft.resume()),
                        (3, coffre),
                        (10, self.minuteur.resume()),
                        (13, self.sauvegardes.resume()),
                        (15, self.notes.resume()),
                        (18, self.capture.resume()),
                        (19, self.mixeur.resume()),
                        (20, self.planif.resume()),
                        (21, self.telephone.resume()),
                        (22, self.dnd.resume()),
                        (24, self.promos.resume()),
                        (27, self.sante.resume()),
                    ]
                    .into_iter()
                    .map(|(i, r)| (i, ONGLETS[i].to_string(), r))
                    .collect();
                    for (k, o) in self.extras.iter().enumerate() {
                        if let Some(r) = o.resume() {
                            lignes.push((ONGLETS.len() + k, o.nom().to_string(), r));
                        }
                    }
                    lignes.retain(|l| !self.accueil_cfg.resumes_caches.contains(&l.1));
                    let mut cacher = None;
                    let edition = self.edition_accueil;
                    egui::Grid::new("accueil").num_columns(3).spacing([16.0, 10.0]).show(ui, |ui| {
                        for (i, nom, texte) in lignes {
                            if ui.button(menu::affiche(&nom)).clicked() {
                                self.onglet = i;
                            }
                            ui.label(texte);
                            if edition && ui.small_button("✖").on_hover_text("Masquer cette ligne").clicked() {
                                cacher = Some(nom);
                            }
                            ui.end_row();
                        }
                        ui.label(t("🔄 Mise à jour"));
                        ui.horizontal(|ui| {
                            ui.label(self.maj.lock().unwrap().etat.clone());
                            if ui.small_button(t("Vérifier")).clicked() {
                                systeme::verifier(self.maj.clone());
                            }
                        });
                        ui.end_row();
                    });
                    if let Some(n) = cacher {
                        self.accueil_cfg.resumes_caches.push(n);
                        self.accueil_cfg.enregistrer();
                    }
                }
                "tous" => {
                    ui.strong(t("Tous les outils"));
                    for c in Cat::TOUTES {
                        ui.label(menu::cat(c));
                        ui.horizontal_wrapped(|ui| {
                            for (i, n, _) in tous.iter().filter(|e| e.2 == Some(c)) {
                                let r = ui.add(egui::Button::new(menu::affiche(n)).min_size(egui::vec2(170.0, 30.0)));
                                let r = match menu::description(n) {
                                    Some(d) => r.on_hover_text(d),
                                    None => r,
                                };
                                if r.clicked() {
                                    self.onglet = *i;
                                }
                            }
                        });
                    }
                }
                _ => {}
            }
            ui.add_space(8.0);
            ui.separator();
        }
    }

    /// (index, nom, catégorie) de tous les onglets.
    fn entrees(&self) -> Vec<(usize, String, Option<Cat>)> {
        let mut v: Vec<(usize, String, Option<Cat>)> = ONGLETS.iter().enumerate().map(|(i, n)| (i, n.to_string(), CATS[i])).collect();
        v.extend(self.extras.iter().enumerate().map(|(k, o)| (ONGLETS.len() + k, o.nom().to_string(), Some(o.cat()))));
        v
    }
}

impl Drop for App {
    fn drop(&mut self) {
        systeme::fin();
    }
}

impl eframe::App for App {
    /// Mode grand écran : la manette devient clavier (croix = Tab, A = Entrée, B = Échap, stick droit = défilement).
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        use interface2::boutons::*;
        let Some((b, defil)) = interface2::lire_manette() else { return };
        let nouveaux = interface2::appuyes(self.manette, b);
        self.manette = b;
        let premier_plan = ctx.input(|i| i.viewport().focused.unwrap_or(false));
        if nouveaux & START != 0 && premier_plan {
            self.basculer_tv(ctx);
        }
        if !self.tv || !premier_plan {
            return;
        }
        let touche = |k: egui::Key, maj: bool| egui::Event::Key { key: k, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers { shift: maj, ..Default::default() } };
        for (bouton, k, maj) in [(BAS, egui::Key::Tab, false), (HAUT, egui::Key::Tab, true), (GAUCHE, egui::Key::ArrowLeft, false), (DROITE, egui::Key::ArrowRight, false), (A, egui::Key::Enter, false), (B, egui::Key::Escape, false)] {
            if nouveaux & bouton != 0 {
                raw.events.push(touche(k, maj));
            }
        }
        if nouveaux & LB != 0 {
            self.onglet_voisin(-1);
        }
        if nouveaux & RB != 0 {
            self.onglet_voisin(1);
        }
        if nouveaux & BACK != 0 {
            self.onglet = 0;
        }
        if defil != 0.0 {
            raw.events.push(egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: egui::vec2(0.0, defil * 18.0), modifiers: Default::default() });
        }
    }

    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if std::mem::take(&mut self.lance_au_demarrage) {
            if self.theme.r.zone {
                systeme::cacher();
            } else {
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
            }
        }
        if systeme::QUITTER.load(Relaxed) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        } else if ctx.input(|i| i.viewport().close_requested()) && systeme::zone_active() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose); // fermer = ranger dans la zone de notification
            systeme::cacher();
        }
        self.theme.peindre(ctx); // avant les panneaux : le fond passe dessous
        self.tri.relever();
        self.coffre.tic(ctx);
        self.minecraft.tic();
        self.moniteur.tic(ctx);
        self.minuteur.tic();
        self.notes.tic(ctx);
        self.reseau.tic();
        self.viseur.tic();
        for o in &mut self.extras {
            o.tic(ctx);
        }
        let jeu = self.lanceur.jeu_actif();
        if let Ok(mut j) = outil::JEU_ACTIF.lock() {
            j.clone_from(&jeu);
        }
        if self.capture.tic(jeu.is_some()) {
            self.onglet = 18;
        }
        self.mixeur.tic(jeu.as_deref());
        self.dnd.tic(jeu.as_deref(), &self.mixeur);
        self.discord.tic(jeu, self.minecraft.statut());
        if self.presse.tic(ctx) {
            self.onglet = PRESSE;
        }
        if std::mem::take(&mut self.premiere_image) {
            if let Some(d) = moi::DEMARRE.get() {
                moi::PREMIERE_IMAGE.store(d.elapsed().as_millis() as usize, Relaxed);
            }
        }
        // mode sourdine : un jeu tourne et Outils est derrière → priorité basse et moins d'images
        let premier_plan = ctx.input(|i| i.viewport().focused.unwrap_or(true));
        let discret = moi::sourdine_active() && !premier_plan && outil::JEU_ACTIF.lock().map(|j| j.is_some()).unwrap_or(false);
        moi::appliquer_discret(discret);
        ctx.request_repaint_after(Duration::from_millis(if discret { 2000 } else if premier_plan { 500 } else { 1000 }));
        let dispo = self.maj.lock().unwrap().dispo.clone();
        if let (Some((version, _)), false) = (dispo, self.maj_ignoree) {
            egui::TopBottomPanel::top("maj").show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(format!("🔄 Nouvelle version {version} disponible."));
                    let notes = self.maj.lock().unwrap().notes.clone();
                    if !notes.trim().is_empty() {
                        ui.menu_button("Nouveautés", |ui| {
                            ui.set_max_width(420.0);
                            egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| ui.label(notes));
                        });
                    }
                    if ui.button("Installer et relancer").clicked() {
                        systeme::installer(self.maj.clone());
                    }
                    if ui.button("Plus tard").clicked() {
                        self.maj_ignoree = true;
                    }
                    ui.weak(self.maj.lock().unwrap().etat.clone());
                });
            });
        }
        // dock : favoris à jour, et clic dans le dock → ouvrir l'outil
        {
            let mut f = self.dock.favoris.lock().unwrap();
            if *f != self.favoris {
                f.clone_from(&self.favoris);
            }
        }
        if interface2::NOMS.lock().unwrap().is_empty() {
            *interface2::NOMS.lock().unwrap() = self.entrees().into_iter().skip(1).map(|e| e.1).collect();
        }
        let demande = interface2::OUVRIR.lock().unwrap().take();
        if let Some(n) = demande {
            if let Some(e) = self.entrees().into_iter().find(|e| e.1 == n) {
                self.onglet = e.0;
            }
            if self.mini.is_some() {
                self.sortir_mini(ctx);
            }
        }
        if self.nouveautes {
            interface2::fenetre_nouveautes(ctx, &mut self.nouveautes);
        }
        if self.tv {
            if (ctx.zoom_factor() - 1.6).abs() > 0.01 {
                ctx.set_zoom_factor(1.6);
            }
            ctx.request_repaint_after(Duration::from_millis(50));
        }
        let choix = self.dock.choix.lock().unwrap().take();
        if let Some(n) = choix {
            self.onglet = self.entrees().into_iter().find(|e| e.1 == n).map(|e| e.0).unwrap_or(0);
            if self.mini.is_some() {
                self.sortir_mini(ctx);
            }
        }
        self.dock.afficher(ctx);
        if let Some(mut e) = self.visite {
            self.visite = interface::visite(ctx, &mut e).then_some(e);
        }
        if self.notifs_ouvert {
            interface::fenetre_notifs(ctx, &mut self.notifs_ouvert);
        }
        if self.mini.is_some() {
            self.ui_mini(ctx);
            return;
        }
        if profils::ecran_code(ctx, &mut self.code_profil) {
            return;
        }
        if self.tablette {
            // gros boutons et interface agrandie (reprise si le thème change le zoom)
            let z = (self.theme.zoom() * 1.25).min(2.2);
            if (ctx.zoom_factor() - z).abs() > 0.01 {
                ctx.set_zoom_factor(z);
            }
            if ctx.style().spacing.interact_size.y < 39.0 {
                ctx.style_mut(|s| {
                    s.spacing.interact_size.y = 40.0;
                    s.spacing.button_padding = egui::vec2(12.0, 8.0);
                    s.spacing.scroll.bar_width = 14.0;
                });
            }
            self.barre_tablette(ctx);
        } else {
        egui::SidePanel::left("outils").exact_width(210.0).show(ctx, |ui| {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.heading("Outils");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("🎲").on_hover_text(menu::t("Ouvrir un outil au hasard")).clicked() {
                        self.onglet_hasard();
                    }
                    if ui.small_button("📺").on_hover_text("Mode grand écran, pilotable à la manette (Start pour sortir)").clicked() {
                        self.basculer_tv(ctx);
                    }
                    if ui.small_button("👆").on_hover_text("Mode tablette (grosses tuiles, pour l'écran tactile)").clicked() {
                        self.basculer_tablette(ctx);
                    }
                    if ui.small_button("🗗").on_hover_text("Mode mini (petite fenêtre toujours visible)").clicked() {
                        self.mini = Some(ctx.input(|i| i.viewport().inner_rect.map(|r| r.size())).unwrap_or(egui::vec2(1100.0, 720.0)));
                        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(340.0, 520.0)));
                        ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(egui::WindowLevel::AlwaysOnTop));
                    }
                    let dock = self.dock.actif.load(Relaxed);
                    if ui.selectable_label(dock, "📌").on_hover_text("Dock flottant avec tes favoris").clicked() {
                        self.dock.basculer(!dock);
                    }
                    let n = interface::non_lues();
                    let cloche = if n > 0 { format!("🔔{n}") } else { "🔔".into() };
                    if ui.add(egui::Button::new(egui::RichText::new(cloche).color(if n > 0 { egui::Color32::from_rgb(255, 120, 170) } else { ui.visuals().text_color() })).small()).on_hover_text("Notifications").clicked() {
                        self.notifs_ouvert = !self.notifs_ouvert;
                    }
                });
            });
            ui.separator();
            ui.add(egui::TextEdit::singleline(&mut self.recherche).hint_text(menu::t("🔍 Chercher un outil")).desired_width(f32::INFINITY))
                .on_hover_text(if menu::en() { "Type a tool name or what you want: \"slow pc\", \"wifi\", \"blurry photo\"…" } else { "Tape un nom d'outil ou ce que tu veux : « pc lent », « wifi », « photo floue »…" });
            let tous = self.entrees();
            let actuelle = tous.iter().find(|e| e.0 == self.onglet).and_then(|e| e.2);
            let noms: Vec<String> = tous.iter().skip(1).map(|e| e.1.clone()).collect();
            let nouveaux = self.nouveaux.liste(&noms);
            egui::ScrollArea::vertical().id_salt("menu").max_height(ui.available_height() - 24.0).show(ui, |ui| {
                if ui.selectable_label(self.onglet == 0, menu::t(ONGLETS[0])).clicked() {
                    self.onglet = 0;
                }
                let mut basculer_favori: Option<String> = None;
                let q = self.recherche.trim().to_string();
                if !q.is_empty() {
                    let trouves = menu::chercher(&tous, &q);
                    if trouves.is_empty() {
                        ui.weak(menu::t("Aucun outil ne correspond."));
                    }
                    for (i, n, _) in trouves {
                        let r = ui.selectable_label(self.onglet == *i, menu::affiche(n));
                        let r = match menu::description(n) {
                            Some(d) => r.on_hover_text(d),
                            None => r,
                        };
                        if r.clicked() {
                            self.onglet = *i;
                        }
                    }
                    return;
                }
                for (i, n, _) in tous.iter().filter(|e| self.favoris.contains(&e.1)) {
                    let r = ui.selectable_label(self.onglet == *i, format!("⭐ {}", menu::affiche(n)));
                    if r.clicked() {
                        self.onglet = *i;
                    }
                    r.context_menu(|ui| {
                        if ui.button(menu::t("Retirer des favoris")).clicked() {
                            basculer_favori = Some(n.clone());
                            ui.close_menu();
                        }
                    });
                }
                if !self.favoris.is_empty() {
                    ui.separator();
                }
                if !nouveaux.is_empty() {
                    let id = ui.make_persistent_id("nouveaux");
                    egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, true)
                        .show_header(ui, |ui| ui.strong(format!("{} ({})", menu::t("🆕 Nouveaux"), nouveaux.len())))
                        .body(|ui| {
                            for n in &nouveaux {
                                if let Some(e) = tous.iter().find(|e| e.1 == *n) {
                                    if ui.selectable_label(self.onglet == e.0, menu::affiche(n)).clicked() {
                                        self.onglet = e.0;
                                    }
                                }
                            }
                            if ui.small_button(menu::t("Tout marquer comme vu")).clicked() {
                                self.nouveaux.tout_vu(&noms);
                            }
                        });
                }
                for c in Cat::TOUTES {
                    let id = ui.make_persistent_id(("cat", c));
                    let etat = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, actuelle == Some(c));
                    etat.show_header(ui, |ui| ui.strong(menu::cat(c))).body(|ui| {
                        let mut groupes: Vec<(&str, Vec<&(usize, String, Option<Cat>)>)> = vec![];
                        for e in tous.iter().filter(|e| e.2 == Some(c)) {
                            let g = menu::sous_cat(&e.1, c);
                            match groupes.iter_mut().find(|x| x.0 == g) {
                                Some(x) => x.1.push(e),
                                None => groupes.push((g, vec![e])),
                            }
                        }
                        let plusieurs = groupes.len() > 1;
                        for (g, l) in groupes {
                            if plusieurs {
                                ui.add_space(2.0);
                                ui.label(egui::RichText::new(g).small().weak());
                            }
                            for (i, n, _) in l {
                                let neuf = nouveaux.contains(n);
                                let texte = if neuf { format!("{} 🆕", menu::affiche(n)) } else { menu::affiche(n) };
                                let r = ui.selectable_label(self.onglet == *i, texte).on_hover_text(menu::description(n).unwrap_or(menu::t("Clic droit : favori")));
                                if r.clicked() {
                                    self.onglet = *i;
                                }
                                r.context_menu(|ui| {
                                    if ui.button(if self.favoris.contains(n) { menu::t("Retirer des favoris") } else { menu::t("⭐ Ajouter aux favoris") }).clicked() {
                                        basculer_favori = Some(n.clone());
                                        ui.close_menu();
                                    }
                                });
                            }
                        }
                    });
                }
                if let Some(n) = basculer_favori {
                    if let Some(k) = self.favoris.iter().position(|f| *f == n) {
                        self.favoris.remove(k);
                    } else {
                        self.favoris.push(n);
                    }
                    outil::enregistrer("onglets_favoris", &self.favoris);
                }
            });
            ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                ui.horizontal(|ui| {
                    ui.weak(concat!("v", env!("CARGO_PKG_VERSION")));
                    if let Some(p) = profils::actif() {
                        ui.weak(format!("· 👤 {p}"));
                    }
                    let en = menu::en();
                    if ui.small_button(if en { "🌐 EN" } else { "🌐 FR" }).on_hover_text(if en { "Passer en français" } else { "Switch menus to English" }).clicked() {
                        menu::changer_langue(!en);
                    }
                });
            });

        });
        }
        let nom_onglet = self.entrees().into_iter().find(|e| e.0 == self.onglet).map(|e| e.1).unwrap_or_default();
        if let Ok(mut o) = coeur::ONGLET.lock() {
            o.clone_from(&nom_onglet);
        }
        interface::compter(&nom_onglet, ctx.input(|i| i.viewport().focused.unwrap_or(true)));
        if self.precedent != nom_onglet {
            self.precedent.clone_from(&nom_onglet);
            menu::ouvert(&nom_onglet);
            self.nouveaux.vu(&nom_onglet);
            self.aide = false;
        }
        egui::CentralPanel::default().show(ctx, |ui| {
            if self.plantages > 0 {
                ui.horizontal(|ui| {
                    ui.colored_label(egui::Color32::from_rgb(255, 170, 80), format!("💥 Outils a rencontré {} plantage(s) : un rapport est prêt.", self.plantages));
                    if ui.button("Voir").clicked() {
                        if let Some(k) = self.extras.iter().position(|o| o.nom().starts_with("📜")) {
                            self.onglet = ONGLETS.len() + k;
                        }
                        self.plantages = 0;
                    }
                    if ui.small_button("✖").clicked() {
                        coeur::marquer_vus();
                        self.plantages = 0;
                    }
                });
                ui.separator();
            }
            if let Some((o, m)) = self.erreur_onglet.clone().filter(|e| e.0 == self.onglet) {
                ui.colored_label(egui::Color32::LIGHT_RED, format!("💥 Cet onglet a planté : {m}"));
                ui.weak("Le reste d'Outils marche toujours. Le rapport est dans Système › Journal et plantages : envoie-le-moi.");
                if ui.button("Réessayer").clicked() {
                    self.erreur_onglet = None;
                }
                let _ = o;
                return;
            }
            let sensible = [3, 5].contains(&self.onglet) || ["Wi-Fi", "Coffre de fichiers", "Mots de passe"].iter().any(|x| nom_onglet.contains(x));
            if sensible && outil::STREAM.load(Relaxed) {
                ui.heading("🎥 Masqué pendant le stream");
                ui.weak("Le mode stream est actif (Jeux › Mode stream) : cet onglet contient des informations personnelles.");
                return;
            }
            if self.onglet != 0 {
                if let Some(d) = menu::description(&nom_onglet) {
                    let r = ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| ui.selectable_label(self.aide, "❓").on_hover_text(menu::t("Aide de cet outil")).clicked()).inner
                    });
                    if r.inner {
                        self.aide = !self.aide;
                    }
                    if self.aide {
                        egui::Frame::group(ui.style()).fill(ui.visuals().faint_bg_color).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.strong(format!("{} — {}", menu::affiche(&nom_onglet), menu::t("À quoi il sert")));
                            ui.label(d);
                            if let Some(f) = menu::fiche(&nom_onglet) {
                                if !f.mots.is_empty() {
                                    ui.weak(format!("{} {}", menu::t("Tu le trouves aussi en cherchant :"), f.mots.split(' ').collect::<Vec<_>>().join(", ")));
                                }
                            }
                            if menu::en() {
                                ui.weak(menu::t("Le contenu des outils reste en français pour l'instant."));
                            }
                        });
                    }
                }
            }
            let onglet = self.onglet;
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match onglet {
            0 if self.tablette => self.tuiles(ui),
            0 => self.accueil(ui),
            1 => self.tri.ui(ui),
            2 => self.lanceur.ui(ui),
            3 => self.coffre.ui(ui),
            4 => self.traducteur.ui(ui),
            5 => self.presse.ui(ui),
            6 => self.minecraft.ui(ui),
            7 => self.moniteur.ui(ui),
            8 => self.optimiseur.ui(ui),
            9 => self.renommer.ui(ui),
            10 => self.minuteur.ui(ui),
            11 => self.theme.ui(ui),
            12 => self.disque.ui(ui),
            13 => self.sauvegardes.ui(ui),
            14 => self.convertisseur.ui(ui),
            15 => self.notes.ui(ui),
            16 => self.reseau.ui(ui),
            17 => self.discord.ui(ui),
            18 => self.capture.ui(ui),
            19 => self.mixeur.ui(ui),
            20 => self.planif.ui(ui),
            21 => self.telephone.ui(ui),
            22 => self.dnd.ui(ui, &self.mixeur),
            24 => self.promos.ui(ui),
            25 => self.mods.ui(ui),
            26 => self.majlog.ui(ui),
            27 => self.sante.ui(ui),
            28 => self.coffre_f.ui(ui),
            29 => self.viseur.ui(ui),
            30 => self.macros.ui(ui),
            31 => self.tradinstant.ui(ui),
            32 => self.economiseur.ui(ui),
            23 => {
                if self.demarrage.ui(ui) {
                    self.onglet = 8;
                }
            }
            i => {
                if let Some(o) = self.extras.get_mut(i.wrapping_sub(ONGLETS.len())) {
                    o.ui(ui);
                }
            }
            }));
            if let Err(e) = r {
                let m = e.downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| e.downcast_ref::<String>().cloned()).unwrap_or_else(|| "erreur inconnue".into());
                self.erreur_onglet = Some((onglet, m));
                self.plantages = coeur::nouveaux_plantages();
            }
        });
        self.palette_ui(ctx);
    }
}

fn main() -> eframe::Result {
    let _ = moi::DEMARRE.set(Instant::now());
    coeur::activer_portable();
    profils::choisir_au_demarrage();
    coeur::installer_crochet();
    // lancé par Windows comme économiseur d'écran (Outils.scr) : /s plein écran, /p aperçu (ignoré)
    let arg = std::env::args().nth(1).map(|a| a.to_ascii_lowercase()).unwrap_or_default();
    let est_scr = std::env::current_exe().ok().and_then(|e| e.extension().map(|x| x.eq_ignore_ascii_case("scr"))).unwrap_or(false);
    if arg.starts_with("/p") {
        return Ok(());
    }
    if arg.starts_with("/s") || est_scr {
        return economiseur::lancer(); // la copie .scr ne lance jamais le hub
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1100.0, 720.0]).with_title("Outils"),
        ..Default::default()
    };
    eframe::run_native("Outils", options, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}

#[derive(Clone, Copy)]
enum Commande {
    Onglet(usize),
    Capture(i32),
    Veille,
    Verrouiller,
    ServeurDemarrer,
    ServeurArreter,
}

#[derive(serde::Serialize, serde::Deserialize, Default)]
#[serde(default)]
struct ReglagesTablette {
    actif: bool,
    /// passe tout seul en mode tablette quand le PC hybride est utilisé sans clavier
    auto: bool,
}

/// Le PC est-il utilisé comme une tablette (clavier détaché ou replié) ?
fn pc_en_tablette() -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CONVERTIBLESLATEMODE};
    unsafe { GetSystemMetrics(SM_CONVERTIBLESLATEMODE) == 0 }
}

fn tablette_au_demarrage() -> bool {
    let r: ReglagesTablette = outil::charger("tablette");
    r.actif || (r.auto && pc_en_tablette())
}

impl App {
    fn basculer_tablette(&mut self, ctx: &egui::Context) {
        self.tablette = !self.tablette;
        let mut r: ReglagesTablette = outil::charger("tablette");
        r.actif = self.tablette;
        outil::enregistrer("tablette", &r);
        self.tab_cat = None;
        if self.tablette {
            self.onglet = 0;
        } else {
            self.theme.reappliquer();
            ctx.style_mut(|s| {
                let d = egui::style::Spacing::default();
                (s.spacing.interact_size, s.spacing.button_padding, s.spacing.scroll) = (d.interact_size, d.button_padding, d.scroll);
            });
        }
    }

    /// Barre du haut du mode tablette : retour, accueil, recherche.
    fn barre_tablette(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("tablette").show(ctx, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let gros = |t: &str| egui::Button::new(egui::RichText::new(t).size(20.0)).min_size(egui::vec2(64.0, 48.0));
                if (self.onglet != 0 || self.tab_cat.is_some()) && ui.add(gros("⬅ Retour")).clicked() {
                    if self.onglet != 0 {
                        self.onglet = 0;
                    } else {
                        self.tab_cat = None;
                    }
                }
                if ui.add(gros("🏠")).clicked() {
                    self.onglet = 0;
                    self.tab_cat = None;
                }
                if ui.add(gros("🎲")).on_hover_text("Un outil au hasard").clicked() {
                    self.onglet_hasard();
                }
                let titre = if self.onglet != 0 {
                    menu::affiche(&self.entrees().into_iter().find(|e| e.0 == self.onglet).map(|e| e.1).unwrap_or_default())
                } else {
                    self.tab_cat.map(|c| menu::cat(c).to_string()).unwrap_or_else(|| "Outils".into())
                };
                ui.heading(titre);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(gros("🖥")).on_hover_text("Quitter le mode tablette").clicked() {
                        self.basculer_tablette(ctx);
                    }
                    if self.onglet == 0 {
                        ui.add(egui::TextEdit::singleline(&mut self.recherche).hint_text("🔎 Chercher un outil").desired_width(220.0).font(egui::TextStyle::Heading));
                    }
                });
            });
            ui.add_space(4.0);
        });
    }

    /// Accueil du mode tablette : grosses tuiles (catégories, puis outils).
    fn tuiles(&mut self, ui: &mut egui::Ui) {
        let tous = self.entrees();
        let q = self.recherche.trim().to_lowercase();
        let liste: Vec<(usize, String)> = if !q.is_empty() {
            tous.iter().filter(|e| e.0 != 0 && (e.1.to_lowercase().contains(&q) || menu::affiche(&e.1).to_lowercase().contains(&q))).map(|e| (e.0, e.1.clone())).collect()
        } else if let Some(c) = self.tab_cat {
            tous.iter().filter(|e| e.2 == Some(c)).map(|e| (e.0, e.1.clone())).collect()
        } else {
            Vec::new()
        };
        let cote = 150.0;
        let colonnes = ((ui.available_width() / (cote + 12.0)) as usize).max(2);
        egui::ScrollArea::vertical().show(ui, |ui| {
            if q.is_empty() && self.tab_cat.is_none() {
                if !self.favoris.is_empty() {
                    ui.strong("⭐ Favoris");
                    let fav: Vec<(usize, String)> = tous.iter().filter(|e| self.favoris.contains(&e.1)).map(|e| (e.0, e.1.clone())).collect();
                    self.grille_tuiles(ui, &fav, colonnes, cote);
                    ui.add_space(10.0);
                }
                ui.strong("Catégories");
                egui::Grid::new("tuiles_cat").spacing([12.0, 12.0]).show(ui, |ui| {
                    for (k, c) in Cat::TOUTES.iter().enumerate() {
                        let n = menu::cat(*c);
                        let (icone, texte) = n.split_once(' ').unwrap_or(("📁", n));
                        let b = egui::Button::new(egui::RichText::new(format!("{icone}\n{texte}")).size(22.0)).min_size(egui::vec2(cote, cote * 0.8)).wrap();
                        if ui.add(b).clicked() {
                            self.tab_cat = Some(*c);
                        }
                        if (k + 1) % colonnes == 0 {
                            ui.end_row();
                        }
                    }
                });
            } else {
                self.grille_tuiles(ui, &liste, colonnes, cote);
                if liste.is_empty() {
                    ui.weak("Aucun outil trouvé.");
                }
            }
        });
    }

    fn grille_tuiles(&mut self, ui: &mut egui::Ui, liste: &[(usize, String)], colonnes: usize, cote: f32) {
        egui::Grid::new(ui.next_auto_id()).spacing([12.0, 12.0]).show(ui, |ui| {
            for (k, (i, n)) in liste.iter().enumerate() {
                let nom = menu::affiche(n);
                let (icone, texte) = nom.split_once(' ').map(|(a, b)| (a.to_string(), b.to_string())).unwrap_or((interface::icone(n).to_string(), nom.clone()));
                let b = egui::Button::new(egui::RichText::new(format!("{icone}\n{texte}")).size(17.0)).min_size(egui::vec2(cote, cote * 0.75)).wrap();
                if ui.add_sized([cote, cote * 0.75], b).clicked() {
                    self.onglet = *i;
                    self.recherche.clear();
                }
                if (k + 1) % colonnes == 0 {
                    ui.end_row();
                }
            }
        });
    }

    fn basculer_tv(&mut self, ctx: &egui::Context) {
        self.tv = !self.tv;
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.tv));
        if !self.tv {
            self.theme.reappliquer();
        }
    }

    /// Ouvre un outil au hasard (jamais l'Accueil ni celui déjà ouvert).
    fn onglet_hasard(&mut self) {
        let v: Vec<usize> = self.entrees().into_iter().map(|e| e.0).filter(|i| *i != 0 && *i != self.onglet).collect();
        if !v.is_empty() {
            self.onglet = v[outil::hasard(v.len() as u64) as usize];
            self.recherche.clear();
        }
    }

    /// Outil précédent / suivant dans l'ordre du menu (bouton LB / RB).
    fn onglet_voisin(&mut self, sens: i32) {
        let v: Vec<usize> = self.entrees().into_iter().map(|e| e.0).collect();
        if let Some(k) = v.iter().position(|x| *x == self.onglet) {
            self.onglet = v[((k as i32 + sens).rem_euclid(v.len() as i32)) as usize];
        }
    }

    fn sortir_mini(&mut self, ctx: &egui::Context) {
        if let Some(t) = self.mini.take() {
            ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(egui::WindowLevel::Normal));
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(t));
        }
    }

    /// Mode mini : favoris et résumés dans une petite fenêtre toujours devant.
    fn ui_mini(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.strong("Outils");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("⤢ Agrandir").clicked() {
                        self.sortir_mini(ctx);
                    }
                    let n = interface::non_lues();
                    if ui.small_button(if n > 0 { format!("🔔{n}") } else { "🔔".into() }).clicked() {
                        self.notifs_ouvert = !self.notifs_ouvert;
                    }
                });
            });
            ui.separator();
            let tous = self.entrees();
            let mut ouvrir = None;
            ui.horizontal_wrapped(|ui| {
                for (i, n, _) in tous.iter().filter(|e| self.favoris.contains(&e.1)) {
                    if ui.add(egui::Button::new(egui::RichText::new(interface::icone(n)).size(20.0)).min_size(egui::vec2(40.0, 38.0))).on_hover_text(n.as_str()).clicked() {
                        ouvrir = Some(*i);
                    }
                }
            });
            if self.favoris.is_empty() {
                ui.weak("Ajoute des favoris (clic droit sur un outil du menu) pour les avoir ici.");
            }
            ui.separator();
            egui::ScrollArea::vertical().show(ui, |ui| {
                let mut lignes: Vec<(usize, String)> = vec![(6, self.minecraft.resume()), (10, self.minuteur.resume()), (20, self.planif.resume())];
                lignes.retain(|l| !l.1.is_empty());
                for (k, o) in self.extras.iter().enumerate() {
                    if let Some(r) = o.resume() {
                        lignes.push((ONGLETS.len() + k, r));
                    }
                }
                for (i, t) in lignes {
                    if ui.add(egui::Label::new(t).wrap().sense(egui::Sense::click())).on_hover_text("Ouvrir").clicked() {
                        ouvrir = Some(i);
                    }
                    ui.add_space(2.0);
                }
            });
            if let Some(i) = ouvrir {
                self.onglet = i;
                self.sortir_mini(ctx);
            }
        });
    }

    /// Ctrl+K : chercher un outil ou une action et la lancer au clavier.
    fn palette_ui(&mut self, ctx: &egui::Context) {
        let ouvrir = ctx.input_mut(|i| i.consume_shortcut(&egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, egui::Key::K)))
            || coeur::PALETTE.swap(false, Relaxed);
        if ouvrir {
            self.palette = Some((String::new(), 0));
        }
        let Some((mut q, mut sel)) = self.palette.clone() else { return };
        let mut lignes: Vec<(String, Commande)> = self.entrees().into_iter().map(|(i, n, _)| (n, Commande::Onglet(i))).collect();
        lignes.extend([
            ("✂ Capture d'une zone".to_string(), Commande::Capture(1)),
            ("🖥 Capture de l'écran entier".to_string(), Commande::Capture(3)),
            ("💧 Pipette".to_string(), Commande::Capture(4)),
            ("📏 Règle à l'écran".to_string(), Commande::Capture(5)),
            ("🌙 Mettre le PC en veille".to_string(), Commande::Veille),
            ("🔒 Verrouiller le PC".to_string(), Commande::Verrouiller),
            ("⛏ Démarrer le serveur Minecraft".to_string(), Commande::ServeurDemarrer),
            ("⛏ Arrêter le serveur Minecraft".to_string(), Commande::ServeurArreter),
        ]);
        let mut v: Vec<(usize, &(String, Commande))> = lignes.iter().filter_map(|l| coeur::correspond(&l.0, &q).or_else(|| menu::score(&l.0, &q).map(|s| 100_000 - s as usize)).map(|s| (s, l))).collect();
        v.sort_by_key(|x| x.0);
        let v: Vec<&(String, Commande)> = v.into_iter().map(|x| x.1).take(12).collect();
        let mut choisie: Option<Commande> = None;
        let mut fermer = false;
        egui::Window::new("palette").title_bar(false).resizable(false).fixed_size([460.0, 0.0]).anchor(egui::Align2::CENTER_TOP, [0.0, 80.0]).show(ctx, |ui| {
            let r = ui.add(egui::TextEdit::singleline(&mut q).hint_text("Chercher un outil ou une action…").desired_width(f32::INFINITY).font(egui::TextStyle::Heading));
            r.request_focus();
            if r.changed() {
                sel = 0;
            }
            ui.input(|i| {
                if i.key_pressed(egui::Key::ArrowDown) {
                    sel = (sel + 1).min(v.len().saturating_sub(1));
                }
                if i.key_pressed(egui::Key::ArrowUp) {
                    sel = sel.saturating_sub(1);
                }
                if i.key_pressed(egui::Key::Escape) {
                    fermer = true;
                }
                if i.key_pressed(egui::Key::Enter) {
                    choisie = v.get(sel).map(|l| l.1);
                }
            });
            for (k, (n, c)) in v.iter().enumerate() {
                if ui.selectable_label(k == sel, n).clicked() {
                    choisie = Some(*c);
                }
            }
            ui.weak("↑ ↓ pour choisir · Entrée pour lancer · Échap pour fermer · Ctrl+Alt+K de partout");
        });
        if let Some(c) = choisie {
            fermer = true;
            match c {
                Commande::Onglet(i) => self.onglet = i,
                Commande::Capture(k) => {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                    self.capture.declencher(k);
                }
                Commande::Veille => {
                    std::thread::spawn(|| {
                        std::thread::sleep(Duration::from_secs(1));
                        unsafe { windows_sys::Win32::System::Power::SetSuspendState(0, 0, 0) };
                    });
                }
                Commande::Verrouiller => unsafe {
                    windows_sys::Win32::System::Shutdown::LockWorkStation();
                },
                Commande::ServeurDemarrer => {
                    let p = self.minecraft.pilote();
                    std::thread::spawn(move || {
                        let _ = p.demarrer();
                    });
                }
                Commande::ServeurArreter => {
                    let p = self.minecraft.pilote();
                    std::thread::spawn(move || p.arreter());
                }
            }
        }
        self.palette = if fermer { None } else { Some((q, sel)) };
    }
}

#[cfg(test)]
mod essai_tous {
    use super::*;

    /// Ouvre chaque outil (les historiques et tous les autres) sur quelques images, sans fenêtre :
    /// `cargo test --release tous_les_outils -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn tous_les_outils() {
        // réglages dans un dossier jetable : l'essai ne touche pas aux vrais
        let d = essai::dossier_jetable();
        std::env::set_var("APPDATA", &d);
        std::env::set_var("LOCALAPPDATA", d.join("local"));
        let racine = racine();
        let theme = theme::Theme::new();
        let fonds = theme.dossier_fonds().to_path_buf();
        let minecraft = minecraft::Minecraft::new();
        let sauvegardes = sauvegardes::Sauvegardes::new();
        let planif = planif::Planif::new(planif::Executeur { mc: minecraft.pilote(), jeux: sauvegardes.poignee() });
        let telephone = telephone::Telephone::new(minecraft.pilote());
        let moniteur = moniteur::Moniteur::new(&racine);
        let _ = telephone::MESURES.set(moniteur.lecteur());
        let extras = extras::tous(minecraft.pilote(), moniteur.lecteur());
        let mut liste: Vec<essai::AEssayer> = vec![];
        macro_rules! ajoute {
            ($k:expr, $o:expr) => {{
                let mut o = $o;
                liste.push((ONGLETS[$k].to_string(), Box::new(move |ui: &mut egui::Ui| {
                    let _ = o.ui(ui);
                })));
            }};
        }
        ajoute!(1, tri::Tri::new(&racine));
        ajoute!(2, lanceur::Lanceur::new());
        ajoute!(3, coffre::CoffreUi::new());
        ajoute!(4, traducteur::Traducteur::new());
        ajoute!(5, pressepapiers::PressePapiers::new());
        ajoute!(6, minecraft);
        ajoute!(7, moniteur);
        ajoute!(8, optimiseur::Optimiseur::new());
        ajoute!(9, renommer::Renommer::new());
        ajoute!(10, minuteur::Minuteur::new());
        ajoute!(12, disque::Disque::new());
        ajoute!(13, sauvegardes);
        ajoute!(14, convertisseur::Convertisseur::new());
        ajoute!(15, notes::Notes::new());
        ajoute!(16, reseau::Reseau::new());
        ajoute!(17, discord::Discord::new());
        ajoute!(18, capture::Capture::new());
        ajoute!(19, mixeur::Mixeur::new());
        ajoute!(20, planif);
        ajoute!(21, telephone);
        {
            let (mut d, m) = (dnd::Dnd::new(), mixeur::Mixeur::new());
            liste.push((ONGLETS[22].to_string(), Box::new(move |ui: &mut egui::Ui| d.ui(ui, &m))));
        }
        ajoute!(23, demarrage::DemarragePc::new());
        ajoute!(24, promos::Promos::new());
        ajoute!(25, mods::Mods::new());
        ajoute!(26, majlogiciels::MajLogiciels::new());
        ajoute!(27, santedisque::SanteDisque::new());
        ajoute!(28, coffrefichiers::CoffreFichiers::new());
        ajoute!(29, viseur::Viseur::new());
        ajoute!(30, macros::Macros::new());
        ajoute!(31, tradinstant::TradInstant::new());
        ajoute!(32, economiseur::Economiseur::new(fonds));
        ajoute!(11, theme);
        for mut o in extras {
            liste.push((o.nom().to_string(), Box::new(move |ui: &mut egui::Ui| o.ui(ui))));
        }
        let r = essai::essayer(liste, 6, 1280.0, 800.0, None);
        let t = r.texte();
        println!("{t}");
        let _ = std::fs::write("essai_outils_windows.txt", &t);
        assert!(r.plantages.is_empty(), "des outils plantent :\n{t}");
    }
}
