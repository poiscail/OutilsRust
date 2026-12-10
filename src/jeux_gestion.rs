//! Jeux de gestion originaux :
//! * 🏪 Ma boutique : acheter le stock, fixer les prix, attirer les clients, jour après jour ;
//! * 🐜 Fourmilière : une colonie qui creuse, cherche à manger et grandit ;
//! * 🌾 Petite ferme : semer, arroser, récolter, s'occuper des animaux (le temps passe même Outils fermé).
use crate::outil::{charger, enregistrer, hasard, Cat, Outil};
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

const ROSE: Color32 = Color32::from_rgb(255, 95, 162);
const OR: Color32 = Color32::from_rgb(250, 210, 90);
const VERT: Color32 = Color32::from_rgb(110, 200, 120);

fn h(n: usize) -> usize {
    hasard(n as u64) as usize
}

fn alea() -> f32 {
    hasard(1_000_000) as f32 / 1_000_000.0
}

fn maintenant() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0)
}

// ===================================================================================================
// 🏪 Ma boutique
// ===================================================================================================

/// Produits : (nom, prix d'achat au grossiste, prix « normal » attendu par les clients, demande de base)
pub const PRODUITS: &[(&str, f64, f64, f64)] = &[
    ("🥖 Baguettes", 0.35, 1.10, 40.0),
    ("🥐 Croissants", 0.40, 1.30, 25.0),
    ("🍬 Bonbons", 0.80, 2.50, 15.0),
    ("🍦 Glaces", 1.00, 3.00, 12.0),
    ("📰 Journaux", 1.20, 2.20, 10.0),
    ("🧸 Peluches", 6.00, 18.00, 3.0),
    ("🎮 Jeux vidéo", 30.00, 60.00, 1.5),
    ("☂ Parapluies", 4.00, 12.00, 2.0),
];

pub const AMELIORATIONS: &[(&str, f64, &str)] = &[
    ("🪟 Belle vitrine", 300.0, "+20 % de clients"),
    ("📣 Publicité dans le quartier", 600.0, "+30 % de clients"),
    ("🧑 Un vendeur", 900.0, "les clients n'attendent plus (+25 %)"),
    ("❄ Congélateur", 400.0, "les glaces ne fondent plus la nuit"),
    ("🏬 Agrandissement", 2500.0, "+50 % de clients"),
];

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Boutique {
    pub jour: u32,
    pub argent: f64,
    pub stock: Vec<u32>,
    pub prix: Vec<f64>,
    pub reputation: f64,
    pub ameliorations: Vec<bool>,
    pub historique: Vec<f64>,
    pub rapport: Vec<String>,
    pub meteo: u8, // 0 soleil, 1 pluie, 2 canicule
}

impl Default for Boutique {
    fn default() -> Self {
        Boutique { jour: 1, argent: 200.0, stock: vec![0; PRODUITS.len()], prix: PRODUITS.iter().map(|p| p.2).collect(), reputation: 0.5, ameliorations: vec![false; AMELIORATIONS.len()], historique: vec![200.0], rapport: vec![], meteo: 0 }
    }
}

impl Boutique {
    pub fn affluence(&self) -> f64 {
        let mut f = 0.5 + self.reputation;
        for (k, m) in [1.2, 1.3, 1.25, 1.0, 1.5].iter().enumerate() {
            if self.ameliorations.get(k).copied().unwrap_or(false) {
                f *= m;
            }
        }
        f
    }

    /// Une journée de vente. `r` : hasard 0..1.
    pub fn journee(&mut self, r: &mut impl FnMut() -> f64) {
        let mut lignes = vec![];
        let meteo = self.meteo;
        let mut recette = 0.0;
        let mut satisfaits = 0.0;
        let mut decus = 0.0;
        for k in 0..PRODUITS.len() {
            let (nom, _, normal, base) = PRODUITS[k];
            let mut demande = base * self.affluence();
            match (k, meteo) {
                (3, 2) => demande *= 3.0,
                (3, 1) => demande *= 0.3,
                (7, 1) => demande *= 6.0,
                (7, _) => demande *= 0.2,
                _ => {}
            }
            // élasticité au prix : trop cher, peu d'acheteurs ; pas cher, davantage
            let rapport = self.prix[k] / normal;
            demande *= (2.0 - rapport).clamp(0.0, 1.8).powf(1.5);
            let voulus = (demande * (0.8 + r() * 0.4)).round() as u32;
            let vendus = voulus.min(self.stock[k]);
            self.stock[k] -= vendus;
            recette += vendus as f64 * self.prix[k];
            satisfaits += vendus as f64 * (1.2 - rapport).max(0.0);
            decus += (voulus - vendus) as f64;
            if voulus > 0 {
                lignes.push(format!("{nom} : {vendus} vendus{}", if voulus > vendus { format!(" ({} clients repartis sans rien)", voulus - vendus) } else { String::new() }));
            }
        }
        // les produits frais se perdent
        let mut perdus = 0;
        for k in [0usize, 1] {
            perdus += self.stock[k];
            self.stock[k] = 0;
        }
        if !self.ameliorations[3] && self.stock[3] > 0 && meteo == 2 {
            perdus += self.stock[3];
            self.stock[3] = 0;
        }
        if perdus > 0 {
            lignes.push(format!("🗑 {perdus} produits frais jetés en fin de journée"));
        }
        let loyer = 20.0 + if self.ameliorations[2] { 40.0 } else { 0.0 } + if self.ameliorations[4] { 30.0 } else { 0.0 };
        self.argent += recette - loyer;
        self.reputation = (self.reputation + satisfaits * 0.002 - decus * 0.003).clamp(0.1, 2.5);
        lignes.insert(0, format!("Jour {} : +{recette:.2} € de ventes, −{loyer:.0} € de loyer et salaires", self.jour));
        self.rapport = lignes;
        self.jour += 1;
        self.historique.push(self.argent);
        self.meteo = if r() < 0.2 { 1 } else if r() < 0.12 { 2 } else { 0 };
    }
}

pub struct MaBoutique {
    b: Boutique,
    commande: Vec<u32>,
}

impl MaBoutique {
    pub fn new() -> Self {
        let b: Boutique = charger("ma_boutique");
        let b = if b.stock.len() == PRODUITS.len() { b } else { Boutique::default() };
        MaBoutique { commande: vec![0; PRODUITS.len()], b }
    }
}

impl Outil for MaBoutique {
    fn nom(&self) -> &'static str {
        "🏪 Ma boutique"
    }
    fn cat(&self) -> Cat {
        Cat::Fun
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        let b = &mut self.b;
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(format!("📅 Jour {}", b.jour)).size(18.0).strong());
            ui.label(RichText::new(format!("💰 {:.2} €", b.argent)).size(18.0).color(if b.argent < 0.0 { ROSE } else { OR }).strong());
            ui.label(RichText::new(format!("⭐ réputation {:.0} %", b.reputation * 40.0)).size(16.0));
            ui.label(RichText::new(["☀ Demain : beau temps", "🌧 Demain : pluie", "🔥 Demain : canicule"][b.meteo as usize]).size(16.0));
            if ui.button("🆕 Recommencer").clicked() {
                *b = Boutique::default();
            }
        });
        if b.argent >= 10_000.0 {
            ui.label(RichText::new("🏆 10 000 € : ta boutique est une réussite !").color(VERT).size(18.0));
        }
        ui.weak("Commande ton stock chez le grossiste, règle tes prix, puis ouvre la boutique. Baguettes et croissants ne se gardent pas. Trop cher : les clients partent ; rupture de stock : ta réputation baisse.");
        let mut total = 0.0;
        // le tableau défile tout seul en largeur : sur téléphone, le reste de la page garde la largeur de l'écran
        egui::ScrollArea::horizontal().id_salt("boutique_large").show(ui, |ui| egui::Grid::new("boutique").striped(true).num_columns(6).show(ui, |ui| {
            for t in ["Produit", "En stock", "Prix d'achat", "Commander", "Prix de vente", "Marge"] {
                ui.strong(t);
            }
            ui.end_row();
            for k in 0..PRODUITS.len() {
                let (nom, achat, normal, _) = PRODUITS[k];
                ui.label(nom);
                ui.label(b.stock[k].to_string());
                ui.label(format!("{achat:.2} €"));
                ui.horizontal_wrapped(|ui| {
                    for n in [1u32, 10, 50] {
                        if ui.small_button(format!("+{n}")).clicked() {
                            self.commande[k] += n;
                        }
                    }
                    if self.commande[k] > 0 {
                        ui.label(RichText::new(format!("{}", self.commande[k])).color(OR));
                        if ui.small_button("✖").clicked() {
                            self.commande[k] = 0;
                        }
                    }
                });
                total += self.commande[k] as f64 * achat;
                ui.add(egui::DragValue::new(&mut b.prix[k]).speed(0.05).range(0.05..=999.0).suffix(" €").fixed_decimals(2)).on_hover_text(format!("Les clients trouvent normal : {normal:.2} €"));
                let m = b.prix[k] - achat;
                ui.label(RichText::new(format!("{m:+.2} €")).color(if m <= 0.0 { ROSE } else { VERT }));
                ui.end_row();
            }
        }));
        ui.horizontal_wrapped(|ui| {
            if total > 0.0 {
                let ok = total <= b.argent;
                if ui.add_enabled(ok, egui::Button::new(RichText::new(format!("📦 Payer la commande ({total:.2} €)")).size(16.0))).clicked() {
                    b.argent -= total;
                    for k in 0..PRODUITS.len() {
                        b.stock[k] += self.commande[k];
                        self.commande[k] = 0;
                    }
                }
                if !ok {
                    ui.colored_label(ROSE, "pas assez d'argent");
                }
            }
            if ui.button(RichText::new("🔓 Ouvrir la boutique pour la journée").size(16.0)).clicked() {
                b.journee(&mut || alea() as f64);
                enregistrer("ma_boutique", b);
            }
        });
        ui.horizontal_wrapped(|ui| {
            for (k, (nom, prix, effet)) in AMELIORATIONS.iter().enumerate() {
                if b.ameliorations[k] {
                    ui.label(RichText::new(format!("✅ {nom}")).color(VERT));
                } else if ui.add_enabled(b.argent >= *prix, egui::Button::new(format!("{nom} ({prix:.0} €)"))).on_hover_text(*effet).clicked() {
                    b.argent -= prix;
                    b.ameliorations[k] = true;
                }
            }
        });
        if !b.rapport.is_empty() {
            ui.group(|ui| {
                for l in &b.rapport {
                    ui.label(l);
                }
            });
        }
        // courbe de l'argent
        if b.historique.len() > 1 {
            let (r, p) = ui.allocate_painter(Vec2::new(ui.available_width().min(600.0), 110.0), Sense::hover());
            p.rect_filled(r.rect, 4.0, Color32::from_black_alpha(60));
            let v = &b.historique[b.historique.len().saturating_sub(60)..];
            let (mn, mx) = v.iter().fold((f64::MAX, f64::MIN), |(a, c), x| (a.min(*x), c.max(*x)));
            let pts: Vec<Pos2> = v.iter().enumerate().map(|(k, x)| Pos2::new(r.rect.left() + r.rect.width() * k as f32 / (v.len() - 1) as f32, r.rect.bottom() - 6.0 - (r.rect.height() - 12.0) * ((x - mn) / (mx - mn).max(1.0)) as f32)).collect();
            p.add(egui::Shape::line(pts, Stroke::new(2.0f32, OR)));
            p.text(r.rect.left_top() + Vec2::new(6.0, 4.0), Align2::LEFT_TOP, format!("💰 de {mn:.0} à {mx:.0} €"), FontId::proportional(12.0), Color32::GRAY);
        }
    }
}

// ===================================================================================================
// 🐜 Fourmilière
// ===================================================================================================

pub const LF: usize = 80;
pub const HF: usize = 50;
pub const SURFACE: usize = 10;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Role {
    Ouvriere,
    Soldat,
}

#[derive(Clone, Debug)]
pub struct Fourmi {
    pub p: Pos2,
    pub cible: Option<Pos2>,
    pub porte: bool,
    pub role: Role,
    pub age: f32,
}

pub struct Colonie {
    /// terre creusée ?
    pub creuse: Vec<bool>,
    pub fourmis: Vec<Fourmi>,
    pub nourriture: f32,
    pub oeufs: f32,
    pub miettes: Vec<(Pos2, f32)>,
    pub entree: Pos2,
    pub reine: Pos2,
    pub soldats_voulus: f32,
    pub araignee: Option<(Pos2, f32)>,
    pub jours: f32,
    pub morts: u32,
}

impl Colonie {
    pub fn new() -> Self {
        let mut creuse = vec![false; LF * HF];
        let entree = Pos2::new(LF as f32 / 2.0, SURFACE as f32);
        let reine = Pos2::new(LF as f32 / 2.0, SURFACE as f32 + 10.0);
        for y in SURFACE..SURFACE + 12 {
            creuse[y * LF + LF / 2] = true;
        }
        for x in LF / 2 - 3..LF / 2 + 4 {
            for y in SURFACE + 9..SURFACE + 12 {
                creuse[y * LF + x] = true;
            }
        }
        let fourmis = (0..8).map(|k| Fourmi { p: reine, cible: None, porte: false, role: if k == 0 { Role::Soldat } else { Role::Ouvriere }, age: 0.0 }).collect();
        Colonie { creuse, fourmis, nourriture: 20.0, oeufs: 0.0, miettes: vec![(Pos2::new(15.0, SURFACE as f32 - 0.5), 30.0)], entree, reine, soldats_voulus: 0.15, araignee: None, jours: 0.0, morts: 0 }
    }

    #[allow(dead_code)]
    pub fn est_creuse(&self, x: i32, y: i32) -> bool {
        if y < SURFACE as i32 {
            return true;
        }
        x >= 0 && y >= 0 && (x as usize) < LF && (y as usize) < HF && self.creuse[y as usize * LF + x as usize]
    }

    /// Creuse une nouvelle chambre quand la colonie grandit.
    fn agrandir(&mut self) {
        let n = self.fourmis.len();
        let chambres = 1 + n / 12;
        let deja = self.creuse.iter().filter(|c| **c).count();
        if deja > chambres * 45 + 20 {
            return;
        }
        // part d'une case creusée au hasard et creuse vers le bas ou le côté
        let creuses: Vec<usize> = (0..LF * HF).filter(|k| self.creuse[*k]).collect();
        let depart = creuses[h(creuses.len())];
        let (mut x, mut y) = ((depart % LF) as i32, (depart / LF) as i32);
        let dir = [(1, 0), (-1, 0), (0, 1), (1, 1), (-1, 1)][h(5)];
        for _ in 0..6 + h(8) {
            x = (x + dir.0).clamp(1, LF as i32 - 2);
            y = (y + dir.1).clamp(SURFACE as i32, HF as i32 - 2);
            self.creuse[y as usize * LF + x as usize] = true;
        }
        for dx in -2..=2 {
            for dy in 0..2 {
                let (a, b) = ((x + dx).clamp(1, LF as i32 - 2), (y + dy).clamp(SURFACE as i32, HF as i32 - 2));
                self.creuse[b as usize * LF + a as usize] = true;
            }
        }
    }

    pub fn avancer(&mut self, dt: f32) {
        self.jours += dt / 60.0;
        // la reine pond si la colonie a de quoi manger
        if self.nourriture > 5.0 {
            self.oeufs += dt * 0.08;
            self.nourriture -= dt * 0.08;
        }
        if self.oeufs >= 1.0 {
            self.oeufs -= 1.0;
            let soldats = self.fourmis.iter().filter(|f| f.role == Role::Soldat).count() as f32;
            let role = if soldats < self.fourmis.len() as f32 * self.soldats_voulus { Role::Soldat } else { Role::Ouvriere };
            self.fourmis.push(Fourmi { p: self.reine, cible: None, porte: false, role, age: 0.0 });
            if self.fourmis.len() % 6 == 0 {
                self.agrandir();
            }
        }
        // tout le monde mange un peu
        self.nourriture -= dt * self.fourmis.len() as f32 * 0.004;
        if self.nourriture < 0.0 {
            self.nourriture = 0.0;
            if alea() < dt * 0.05 && self.fourmis.len() > 1 {
                self.fourmis.pop();
                self.morts += 1;
            }
        }
        // araignée de temps en temps
        if self.araignee.is_none() && self.fourmis.len() > 15 && alea() < dt * 0.004 {
            self.araignee = Some((Pos2::new(if alea() < 0.5 { 0.0 } else { LF as f32 }, SURFACE as f32 - 1.0), 30.0));
        }
        let entree = self.entree;
        let reine = self.reine;
        let miettes: Vec<Pos2> = self.miettes.iter().filter(|m| m.1 > 0.0).map(|m| m.0).collect();
        let araignee = self.araignee.map(|a| a.0);
        let mut depose = 0.0;
        let mut ramasses: Vec<usize> = vec![];
        let mut coups = 0.0;
        let mut victimes = 0;
        for f in &mut self.fourmis {
            f.age += dt;
            let sous_terre = f.p.y >= SURFACE as f32;
            // choix de la cible
            let but = match (f.role, f.porte, araignee) {
                (Role::Soldat, _, Some(a)) => {
                    if sous_terre && (f.p.x - entree.x).abs() > 0.5 { Pos2::new(entree.x, f.p.y.min(entree.y + 1.0) - 1.0) } else { a }
                }
                (_, true, _) => {
                    if sous_terre || (f.p - entree).length() < 1.0 { reine } else { entree }
                }
                (Role::Ouvriere, false, _) if !miettes.is_empty() => {
                    let m = *miettes.iter().min_by(|a, b| (**a - f.p).length().total_cmp(&(**b - f.p).length())).unwrap();
                    if sous_terre && (f.p - entree).length() > 1.0 { entree } else { m }
                }
                _ => f.cible.unwrap_or(reine),
            };
            // dans le nid, on suit le puits central jusqu'à l'entrée puis on va tout droit
            let mut d = but - f.p;
            if sous_terre && but.y < SURFACE as f32 && (f.p.x - entree.x).abs() > 0.3 {
                d = Vec2::new(entree.x - f.p.x, 0.0);
            }
            if d.length() > 0.05 {
                let v = if f.role == Role::Soldat { 7.0 } else { 6.0 };
                f.p += d.normalized() * (v * dt).min(d.length());
            } else if f.cible.is_some() {
                f.cible = None;
            }
            // errance au repos
            if f.cible.is_none() && !f.porte && (miettes.is_empty() || f.role == Role::Soldat) && araignee.is_none() && alea() < dt * 0.5 {
                f.cible = Some(Pos2::new(reine.x + (alea() - 0.5) * 8.0, reine.y + (alea() - 0.5) * 2.0));
            }
            if !f.porte && f.role == Role::Ouvriere {
                for (k, m) in miettes.iter().enumerate() {
                    if (f.p - *m).length() < 0.8 {
                        f.porte = true;
                        ramasses.push(k);
                        break;
                    }
                }
            }
            if f.porte && (f.p - reine).length() < 1.5 {
                f.porte = false;
                depose += 1.0;
            }
            if let Some(a) = araignee {
                if (f.p - a).length() < 1.5 {
                    coups += if f.role == Role::Soldat { 1.5 } else { 0.4 } * dt;
                    if alea() < dt * if f.role == Role::Soldat { 0.15 } else { 0.4 } {
                        victimes += 1;
                    }
                }
            }
        }
        self.nourriture += depose;
        let vivantes: Vec<(Pos2, f32)> = self.miettes.iter().copied().filter(|m| m.1 > 0.0).collect();
        self.miettes = vivantes;
        for k in ramasses {
            if let Some(m) = self.miettes.get_mut(k) {
                m.1 -= 1.0;
            }
        }
        self.miettes.retain(|m| m.1 > 0.0);
        // de nouvelles miettes tombent parfois
        if self.miettes.len() < 2 && alea() < dt * 0.03 {
            self.miettes.push((Pos2::new(4.0 + alea() * (LF as f32 - 8.0), SURFACE as f32 - 0.5), 10.0 + alea() * 20.0));
        }
        for _ in 0..victimes.min(self.fourmis.len().saturating_sub(1)) {
            let k = h(self.fourmis.len());
            self.fourmis.remove(k);
            self.morts += 1;
        }
        if let Some((p, pv)) = &mut self.araignee {
            *pv -= coups;
            // l'araignée avance vers l'entrée
            let d = entree - *p;
            if d.length() > 1.0 {
                *p += d.normalized() * 3.0 * dt;
            }
            if *pv <= 0.0 {
                self.miettes.push((*p, 25.0)); // l'araignée vaincue nourrit la colonie
                self.araignee = None;
            }
        }
    }
}

pub struct Fourmiliere {
    c: Colonie,
    dernier: Instant,
    vitesse: f32,
}

impl Fourmiliere {
    pub fn new() -> Self {
        Fourmiliere { c: Colonie::new(), dernier: Instant::now(), vitesse: 1.0 }
    }
}

impl Outil for Fourmiliere {
    fn nom(&self) -> &'static str {
        "🐜 Fourmilière"
    }
    fn cat(&self) -> Cat {
        Cat::Fun
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        let dt = self.dernier.elapsed().as_secs_f32().min(0.05);
        self.dernier = Instant::now();
        for _ in 0..self.vitesse as usize {
            self.c.avancer(dt);
        }
        ui.ctx().request_repaint_after(Duration::from_millis(30));
        let c = &mut self.c;
        let soldats = c.fourmis.iter().filter(|f| f.role == Role::Soldat).count();
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(format!("🐜 {} fourmis", c.fourmis.len())).size(18.0).strong());
            ui.label(format!("🛡 {soldats} soldats"));
            ui.label(RichText::new(format!("🍯 {:.0} réserves", c.nourriture)).color(if c.nourriture < 3.0 { ROSE } else { OR }));
            ui.label(format!("📅 jour {:.0}", c.jours + 1.0));
            if c.morts > 0 {
                ui.weak(format!("✝ {}", c.morts));
            }
            if ui.available_size_before_wrap().x < 330.0 {
                ui.end_row(); // le curseur ne se coupe pas tout seul en fin de ligne
            }
            ui.add(egui::Slider::new(&mut c.soldats_voulus, 0.0..=0.6).text("part de soldats").custom_formatter(|v, _| format!("{:.0} %", v * 100.0)));
            ui.selectable_value(&mut self.vitesse, 1.0, "×1");
            ui.selectable_value(&mut self.vitesse, 3.0, "×3");
            if ui.button("🆕 Nouvelle colonie").clicked() {
                *c = Colonie::new();
            }
        });
        if c.araignee.is_some() {
            ui.label(RichText::new("🕷 Une araignée attaque ! Les soldats sortent la combattre.").color(ROSE).size(16.0));
        } else {
            ui.weak("Clique à la surface pour faire tomber des miettes : les ouvrières vont les chercher, la reine pond, le nid s'agrandit.");
        }
        let e = (ui.available_width() / LF as f32).min((ui.available_height() - 4.0) / HF as f32).clamp(4.0, 16.0);
        let (r, p) = ui.allocate_painter(Vec2::new(e * LF as f32, e * HF as f32), Sense::click());
        let o = r.rect.min;
        let ecran = |q: Pos2| o + q.to_vec2() * e;
        // ciel, herbe, terre
        p.rect_filled(Rect::from_min_size(o, Vec2::new(e * LF as f32, e * SURFACE as f32)), 0.0, Color32::from_rgb(150, 200, 240));
        p.rect_filled(Rect::from_min_size(o + Vec2::new(0.0, e * SURFACE as f32), Vec2::new(e * LF as f32, e * (HF - SURFACE) as f32)), 0.0, Color32::from_rgb(120, 85, 55));
        for x in 0..LF {
            let hh = 1.0 + ((x * 7) % 5) as f32 * 0.4;
            p.line_segment([ecran(Pos2::new(x as f32 + 0.5, SURFACE as f32)), ecran(Pos2::new(x as f32 + 0.3, SURFACE as f32 - hh))], Stroke::new(1.5f32, Color32::from_rgb(70, 150, 60)));
        }
        for y in SURFACE..HF {
            for x in 0..LF {
                if c.creuse[y * LF + x] {
                    p.rect_filled(Rect::from_min_size(ecran(Pos2::new(x as f32, y as f32)), Vec2::splat(e + 0.5)), 0.0, Color32::from_rgb(60, 40, 25));
                }
            }
        }
        for (m, q) in &c.miettes {
            p.circle_filled(ecran(*m), e * (0.5 + q / 30.0), Color32::from_rgb(240, 220, 150));
        }
        // reine
        p.circle_filled(ecran(c.reine), e * 1.1, Color32::from_rgb(160, 40, 40));
        p.text(ecran(c.reine) - Vec2::new(0.0, e * 1.8), Align2::CENTER_CENTER, "👑", FontId::proportional(e * 1.4), Color32::WHITE);
        for f in &c.fourmis {
            let q = ecran(f.p);
            let col = if f.role == Role::Soldat { Color32::from_rgb(180, 30, 30) } else { Color32::from_rgb(20, 20, 20) };
            p.circle_filled(q, e * 0.35, col);
            p.circle_filled(q + Vec2::new(e * 0.4, 0.0), e * 0.25, col);
            if f.porte {
                p.circle_filled(q - Vec2::new(0.0, e * 0.4), e * 0.25, Color32::from_rgb(240, 220, 150));
            }
        }
        if let Some((a, pv)) = c.araignee {
            p.text(ecran(a), Align2::CENTER_CENTER, "🕷", FontId::proportional(e * 3.5), Color32::BLACK);
            p.rect_filled(Rect::from_min_size(ecran(a) - Vec2::new(e * 1.5, e * 2.5), Vec2::new(e * 3.0 * pv / 30.0, 3.0)), 0.0, ROSE);
        }
        if r.clicked() {
            if let Some(m) = r.interact_pointer_pos() {
                let x = ((m.x - o.x) / e).clamp(1.0, LF as f32 - 1.0);
                if (m.y - o.y) / e < SURFACE as f32 + 1.0 {
                    c.miettes.push((Pos2::new(x, SURFACE as f32 - 0.5), 15.0));
                }
            }
        }
    }
}

// ===================================================================================================
// 🌾 Petite ferme
// ===================================================================================================

/// Cultures : (nom, emoji, prix de la graine, prix de vente, minutes pour pousser)
pub const CULTURES: &[(&str, &str, u32, u32, f64)] = &[
    ("Radis", "🌱", 2, 5, 2.0),
    ("Carottes", "🥕", 5, 14, 6.0),
    ("Blé", "🌾", 4, 12, 10.0),
    ("Tomates", "🍅", 10, 30, 20.0),
    ("Fraises", "🍓", 20, 60, 45.0),
    ("Citrouilles", "🎃", 40, 140, 120.0),
];

/// Animaux : (nom, emoji, prix, produit, valeur du produit, minutes entre deux produits)
pub const ANIMAUX: &[(&str, &str, u32, &str, u32, f64)] = &[("Poule", "🐔", 60, "🥚", 8, 5.0), ("Vache", "🐄", 400, "🥛", 40, 15.0), ("Mouton", "🐑", 250, "🧶", 35, 20.0)];

#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(default)]
pub struct Parcelle {
    pub culture: Option<usize>,
    pub plante: f64,
    /// arrosée jusqu'à (horodatage) : sans eau, la plante pousse deux fois moins vite
    pub eau_jusqua: f64,
    pub pousse: f64,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Animal {
    pub espece: usize,
    pub dernier: f64,
    pub nourri_jusqua: f64,
}

impl Default for Animal {
    fn default() -> Self {
        Animal { espece: 0, dernier: maintenant(), nourri_jusqua: maintenant() }
    }
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Ferme {
    pub pieces: u32,
    pub parcelles: Vec<Parcelle>,
    pub animaux: Vec<Animal>,
    pub grange: Vec<(String, u32, u32)>,
    pub foin: u32,
    pub maj: f64,
    pub niveau_xp: u32,
}

impl Default for Ferme {
    fn default() -> Self {
        Ferme { pieces: 30, parcelles: vec![Parcelle::default(); 12], animaux: vec![], grange: vec![], foin: 5, maj: maintenant(), niveau_xp: 0 }
    }
}

impl Ferme {
    /// Fait pousser jusqu'à l'instant `t` (aussi le temps passé Outils fermé).
    pub fn pousser(&mut self, t: f64) {
        let dt = (t - self.maj).max(0.0);
        for p in &mut self.parcelles {
            if p.culture.is_some() {
                let mouille = (p.eau_jusqua - self.maj).clamp(0.0, dt);
                p.pousse += mouille + (dt - mouille) * 0.5;
            }
        }
        self.maj = t;
    }

    pub fn pret(&self, k: usize) -> bool {
        let p = &self.parcelles[k];
        p.culture.is_some_and(|c| p.pousse >= CULTURES[c].4 * 60.0)
    }

    pub fn ranger(&mut self, nom: &str, valeur: u32) {
        match self.grange.iter_mut().find(|g| g.0 == nom) {
            Some(g) => g.1 += 1,
            None => self.grange.push((nom.to_string(), 1, valeur)),
        }
    }

    pub fn produits_animaux(&mut self, t: f64) {
        let mut sortis = vec![];
        for a in &mut self.animaux {
            let (_, _, _, prod, val, minutes) = ANIMAUX[a.espece];
            // un animal non nourri ne produit plus
            let limite = t.min(a.nourri_jusqua);
            while a.dernier + minutes * 60.0 <= limite {
                a.dernier += minutes * 60.0;
                sortis.push((prod, val));
            }
            if t > a.nourri_jusqua {
                a.dernier = a.dernier.max(a.nourri_jusqua.min(t));
            }
        }
        for (p, v) in sortis {
            self.ranger(p, v);
        }
    }
}

pub struct PetiteFerme {
    f: Ferme,
    graine: usize,
    vu: Instant,
}

impl PetiteFerme {
    pub fn new() -> Self {
        let mut f: Ferme = charger("petite_ferme");
        if f.parcelles.is_empty() {
            f = Ferme::default();
        }
        PetiteFerme { f, graine: 0, vu: Instant::now() }
    }
}

impl Outil for PetiteFerme {
    fn nom(&self) -> &'static str {
        "🌾 Petite ferme"
    }
    fn cat(&self) -> Cat {
        Cat::Fun
    }
    fn resume(&self) -> Option<String> {
        let n = (0..self.f.parcelles.len()).filter(|k| self.f.pret(*k)).count();
        (n > 0).then(|| format!("{n} récolte(s) prête(s) à la ferme"))
    }
    fn tic(&mut self, _ctx: &egui::Context) {
        if self.vu.elapsed() > Duration::from_secs(5) {
            self.vu = Instant::now();
            let t = maintenant();
            self.f.pousser(t);
            self.f.produits_animaux(t);
        }
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.ctx().request_repaint_after(Duration::from_secs(1));
        let t = maintenant();
        self.f.pousser(t);
        let f = &mut self.f;
        let mut change = false;
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(format!("🪙 {}", f.pieces)).size(20.0).color(OR).strong());
            ui.label(RichText::new(format!("🌿 foin : {}", f.foin)).size(16.0));
            if ui.add_enabled(f.pieces >= 5, egui::Button::new("Acheter 5 bottes de foin (5 🪙)")).clicked() {
                f.pieces -= 5;
                f.foin += 5;
                change = true;
            }
        });
        ui.weak("Choisis une graine, clique une parcelle vide pour semer, 💧 pour arroser (pousse 2× plus vite pendant 10 min), et clique pour récolter. Les plantes poussent même quand Outils est fermé.");
        ui.horizontal_wrapped(|ui| {
            for (k, (nom, em, prix, vente, min)) in CULTURES.iter().enumerate() {
                let txt = format!("{em} {nom} · {prix} 🪙 → {vente} 🪙 · {}", if *min < 60.0 { format!("{min:.0} min") } else { format!("{:.0} h", min / 60.0) });
                if ui.selectable_label(self.graine == k, txt).clicked() {
                    self.graine = k;
                }
            }
        });
        // champ
        let cols = 6;
        let lignes = f.parcelles.len().div_ceil(cols);
        let c = (ui.available_width() / cols as f32).min(110.0);
        let (r, p) = ui.allocate_painter(Vec2::new(c * cols as f32, c * lignes as f32), Sense::click());
        let mut clic = None;
        let souris = r.interact_pointer_pos().filter(|_| r.clicked());
        for k in 0..f.parcelles.len() {
            let cr = Rect::from_min_size(r.rect.min + Vec2::new((k % cols) as f32 * c, (k / cols) as f32 * c), Vec2::splat(c)).shrink(4.0);
            let pa = &f.parcelles[k];
            let mouillee = pa.eau_jusqua > t;
            p.rect_filled(cr, 8.0, if mouillee { Color32::from_rgb(90, 60, 40) } else { Color32::from_rgb(150, 110, 70) });
            for s in 0..4 {
                let y = cr.top() + cr.height() * (0.2 + s as f32 * 0.2);
                p.line_segment([Pos2::new(cr.left() + 6.0, y), Pos2::new(cr.right() - 6.0, y)], Stroke::new(1.0f32, Color32::from_black_alpha(40)));
            }
            if let Some(cu) = pa.culture {
                let (_, em, _, _, min) = CULTURES[cu];
                let avance = (pa.pousse / (min * 60.0)).min(1.0) as f32;
                let s = if avance >= 1.0 { em } else if avance > 0.5 { "🌿" } else { "🌱" };
                p.text(cr.center(), Align2::CENTER_CENTER, s, FontId::proportional(c * (0.25 + 0.3 * avance)), Color32::WHITE);
                if avance < 1.0 {
                    let reste = (min * 60.0 - pa.pousse).max(0.0) / if mouillee { 1.0 } else { 0.5 };
                    p.rect_filled(Rect::from_min_size(cr.left_bottom() - Vec2::new(-6.0, 10.0), Vec2::new((cr.width() - 12.0) * avance, 5.0)), 2.0, VERT);
                    p.text(cr.center_top() + Vec2::new(0.0, 10.0), Align2::CENTER_CENTER, if reste > 3600.0 { format!("{:.1} h", reste / 3600.0) } else { format!("{:.0} min", (reste / 60.0).ceil()) }, FontId::proportional(11.0), Color32::WHITE);
                } else {
                    p.rect_stroke(cr, 8.0, Stroke::new(3.0f32, OR), egui::StrokeKind::Inside);
                }
            } else {
                p.text(cr.center(), Align2::CENTER_CENTER, "＋", FontId::proportional(c * 0.3), Color32::from_white_alpha(80));
            }
            if !mouillee && pa.culture.is_some() {
                p.text(cr.right_top() + Vec2::new(-12.0, 12.0), Align2::CENTER_CENTER, "💧", FontId::proportional(14.0), Color32::WHITE);
            }
            if let Some(m) = souris {
                if cr.contains(m) {
                    clic = Some((k, m.x > cr.right() - 26.0 && m.y < cr.top() + 26.0));
                }
            }
        }
        if let Some((k, arroser)) = clic {
            if f.pret(k) {
                let cu = f.parcelles[k].culture.unwrap();
                let (nom, _, _, vente, _) = CULTURES[cu];
                f.ranger(nom, vente);
                f.parcelles[k] = Parcelle::default();
                f.niveau_xp += 1;
            } else if f.parcelles[k].culture.is_some() && (arroser || f.parcelles[k].eau_jusqua <= t) {
                f.parcelles[k].eau_jusqua = t + 600.0;
            } else if f.parcelles[k].culture.is_none() && f.pieces >= CULTURES[self.graine].2 {
                f.pieces -= CULTURES[self.graine].2;
                f.parcelles[k] = Parcelle { culture: Some(self.graine), plante: t, eau_jusqua: 0.0, pousse: 0.0 };
            }
            change = true;
        }
        ui.horizontal_wrapped(|ui| {
            let prix = 25 * (f.parcelles.len() as u32 - 10);
            if f.parcelles.len() < 30 && ui.add_enabled(f.pieces >= prix, egui::Button::new(format!("🟫 Nouvelle parcelle ({prix} 🪙)"))).clicked() {
                f.pieces -= prix;
                f.parcelles.push(Parcelle::default());
                change = true;
            }
            if ui.button("💧 Tout arroser").clicked() {
                for p in &mut f.parcelles {
                    if p.culture.is_some() {
                        p.eau_jusqua = t + 600.0;
                    }
                }
                change = true;
            }
        });
        ui.separator();
        // animaux
        f.produits_animaux(t);
        ui.horizontal_wrapped(|ui| {
            for (k, (nom, em, prix, prod, _, min)) in ANIMAUX.iter().enumerate() {
                if ui.add_enabled(f.pieces >= *prix, egui::Button::new(format!("{em} {nom} ({prix} 🪙) → {prod} toutes les {min:.0} min"))).clicked() {
                    f.pieces -= prix;
                    f.animaux.push(Animal { espece: k, dernier: t, nourri_jusqua: t + 3600.0 });
                    change = true;
                }
            }
        });
        let mut nourrir = None;
        ui.horizontal_wrapped(|ui| {
            for (k, a) in f.animaux.iter().enumerate() {
                let faim = a.nourri_jusqua < t;
                let (_, em, ..) = ANIMAUX[a.espece];
                let b = ui.button(RichText::new(format!("{em}{}", if faim { " 😟" } else { "" })).size(22.0)).on_hover_text(if faim { "A faim : clique pour donner une botte de foin (1 h de nourriture)".to_string() } else { format!("Nourri encore {:.0} min", (a.nourri_jusqua - t) / 60.0) });
                if b.clicked() {
                    nourrir = Some(k);
                }
            }
        });
        if let Some(k) = nourrir {
            if f.foin > 0 {
                f.foin -= 1;
                let a = &mut f.animaux[k];
                a.nourri_jusqua = a.nourri_jusqua.max(t) + 3600.0;
                if a.dernier < t - 1.0 && a.nourri_jusqua > t {
                    a.dernier = a.dernier.max(t - 1.0);
                }
                change = true;
            }
        }
        // grange et marché
        ui.horizontal_wrapped(|ui| {
            ui.strong("🏚 Grange :");
            if f.grange.is_empty() {
                ui.weak("vide");
            }
            for (nom, n, v) in &f.grange {
                ui.label(format!("{nom} ×{n} ({v} 🪙)"));
            }
            let total: u32 = f.grange.iter().map(|g| g.1 * g.2).sum();
            if total > 0 && ui.button(RichText::new(format!("🛒 Tout vendre au marché (+{total} 🪙)")).size(16.0)).clicked() {
                f.pieces += total;
                f.grange.clear();
                change = true;
            }
        });
        if change {
            enregistrer("petite_ferme", &*f);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boutique() {
        let mut b = Boutique::default();
        b.stock = vec![50; PRODUITS.len()];
        let mut r = || 0.5;
        b.meteo = 0;
        b.journee(&mut r);
        assert!(b.argent > 200.0, "{}", b.argent);
        assert_eq!(b.stock[0], 0); // pain jeté
        // trop cher : presque rien de vendu
        let mut c = Boutique::default();
        c.stock = vec![50; PRODUITS.len()];
        c.prix = PRODUITS.iter().map(|p| p.2 * 2.5).collect();
        c.journee(&mut r);
        assert!(c.argent < 200.0);
    }

    #[test]
    fn colonie_grandit() {
        let mut c = Colonie::new();
        c.miettes = vec![(Pos2::new(30.0, SURFACE as f32 - 0.5), 200.0)];
        let n0 = c.fourmis.len();
        // au plus haut : des fourmis meurent aussi au hasard, la taille finale seule rendait le test instable (~1 %)
        let mut max = n0;
        for _ in 0..(120 * 50) {
            c.avancer(0.02);
            max = max.max(c.fourmis.len());
        }
        assert!(max > n0, "{max} fourmis au plus");
        assert!(c.fourmis.iter().all(|f| f.p.x.is_finite()));
    }

    #[test]
    fn ferme() {
        let mut f = Ferme::default();
        let t0 = f.maj;
        f.parcelles[0] = Parcelle { culture: Some(0), plante: t0, eau_jusqua: t0 + 600.0, pousse: 0.0 };
        f.parcelles[1] = Parcelle { culture: Some(0), plante: t0, eau_jusqua: 0.0, pousse: 0.0 };
        f.pousser(t0 + 121.0);
        assert!(f.pret(0));
        assert!(!f.pret(1)); // sans eau : deux fois plus lent
        f.pousser(t0 + 241.0);
        assert!(f.pret(1));
        f.animaux.push(Animal { espece: 0, dernier: t0, nourri_jusqua: t0 + 3600.0 });
        f.produits_animaux(t0 + 2.0 * 3600.0);
        assert_eq!(f.grange.iter().find(|g| g.0 == "🥚").map(|g| g.1), Some(12)); // nourrie 1 h : 12 œufs, pas plus
    }
}
