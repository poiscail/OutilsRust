//! Jeux originaux où l'on construit :
//! * 🏰 Tower defense : des tours à poser et à améliorer le long d'un chemin, vague après vague ;
//! * 🚂 Jeu de trains : poser les rails et les aiguillages pour que chaque train arrive à sa gare ;
//! * 🏘 Petite ville : routes, maisons, commerces, usines et parcs, une ville qui grandit toute seule.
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

/// Temps écoulé depuis la dernière image, borné (fenêtre en arrière-plan, pause).
fn pas(dernier: &mut Instant) -> f32 {
    let dt = dernier.elapsed().as_secs_f32().min(0.05);
    *dernier = Instant::now();
    dt
}

// ===================================================================================================
// 🏰 Tower defense
// ===================================================================================================

pub const LARG_TD: usize = 16;
pub const HAUT_TD: usize = 10;

/// Cartes : suite de cases du chemin (colonne, ligne), de l'entrée à la sortie.
pub fn chemin_td(carte: usize) -> Vec<(i32, i32)> {
    // points de passage, reliés en lignes droites
    let points: &[(i32, i32)] = match carte {
        0 => &[(-1, 2), (4, 2), (4, 7), (10, 7), (10, 2), (16, 2)],
        1 => &[(-1, 1), (13, 1), (13, 4), (2, 4), (2, 8), (16, 8)],
        _ => &[(-1, 5), (3, 5), (3, 1), (7, 1), (7, 8), (11, 8), (11, 3), (14, 3), (14, 6), (16, 6)],
    };
    let mut v = vec![points[0]];
    for w in points.windows(2) {
        let (mut x, mut y) = w[0];
        while (x, y) != w[1] {
            x += (w[1].0 - x).signum();
            y += (w[1].1 - y).signum();
            v.push((x, y));
        }
    }
    v
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tour {
    Canon,
    Glace,
    Eclair,
    Mortier,
}

impl Tour {
    pub const TOUTES: [Tour; 4] = [Tour::Canon, Tour::Glace, Tour::Eclair, Tour::Mortier];
    pub fn nom(self) -> &'static str {
        match self {
            Tour::Canon => "🔫 Canon",
            Tour::Glace => "❄ Glace",
            Tour::Eclair => "⚡ Éclair",
            Tour::Mortier => "💣 Mortier",
        }
    }
    pub fn prix(self) -> u32 {
        match self {
            Tour::Canon => 50,
            Tour::Glace => 70,
            Tour::Eclair => 110,
            Tour::Mortier => 140,
        }
    }
    /// (portée en cases, dégâts, cadence en tirs/s) selon le niveau 1..=3
    pub fn stats(self, niv: u8) -> (f32, f32, f32) {
        let k = niv as f32;
        match self {
            Tour::Canon => (2.6 + 0.3 * k, 6.0 * k * k.sqrt(), 1.6),
            Tour::Glace => (2.2 + 0.3 * k, 1.5 * k, 1.0),
            Tour::Eclair => (3.0 + 0.4 * k, 4.0 * k, 4.0),
            Tour::Mortier => (3.5 + 0.5 * k, 14.0 * k, 0.45),
        }
    }
    fn couleur(self) -> Color32 {
        match self {
            Tour::Canon => Color32::from_rgb(200, 200, 210),
            Tour::Glace => Color32::from_rgb(120, 210, 255),
            Tour::Eclair => OR,
            Tour::Mortier => Color32::from_rgb(230, 120, 60),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Ennemi {
    pub d: f32, // distance parcourue (en cases)
    pub pv: f32,
    pub pv_max: f32,
    pub vitesse: f32,
    pub lent: f32, // secondes de ralentissement restantes
    pub genre: u8, // 0 normal, 1 rapide, 2 costaud, 3 chef
}

pub struct PoseeTour {
    pub t: Tour,
    pub x: i32,
    pub y: i32,
    pub niv: u8,
    pub recharge: f32,
    pub tir: Option<(Pos2, f32)>,
}

/// Ennemis d'une vague : (genre, délai avant l'apparition).
pub fn vague(n: u32) -> Vec<(u8, f32)> {
    let mut v = vec![];
    let nb = 6 + n * 2;
    for k in 0..nb {
        let g = if n % 5 == 0 && k == nb - 1 { 3 } else if n >= 3 && k % 4 == 3 { 2 } else if n >= 2 && k % 3 == 1 { 1 } else { 0 };
        v.push((g, 0.8));
    }
    v
}

pub fn creer_ennemi(genre: u8, vague: u32) -> Ennemi {
    let f = 1.0 + vague as f32 * 0.22;
    let (pv, vit) = match genre {
        1 => (10.0, 2.6),
        2 => (40.0, 0.9),
        3 => (160.0, 0.7),
        _ => (16.0, 1.5),
    };
    Ennemi { d: 0.0, pv: pv * f, pv_max: pv * f, vitesse: vit, lent: 0.0, genre }
}

pub fn position_sur(chemin: &[(i32, i32)], d: f32) -> (f32, f32) {
    let k = (d.floor() as usize).min(chemin.len() - 1);
    let s = (k + 1).min(chemin.len() - 1);
    let f = d - k as f32;
    let (a, b) = (chemin[k], chemin[s]);
    (a.0 as f32 + (b.0 - a.0) as f32 * f + 0.5, a.1 as f32 + (b.1 - a.1) as f32 * f + 0.5)
}

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct RecordsTd {
    meilleure_vague: [u32; 3],
}

pub struct TowerDefense {
    carte: usize,
    chemin: Vec<(i32, i32)>,
    tours: Vec<PoseeTour>,
    ennemis: Vec<Ennemi>,
    a_venir: Vec<(u8, f32)>,
    attente: f32,
    or: u32,
    vies: u32,
    vague: u32,
    choix: Tour,
    choisie: Option<usize>,
    vitesse: f32,
    dernier: Instant,
    explosions: Vec<(Pos2, f32)>,
    rec: RecordsTd,
    auto: bool,
}

impl TowerDefense {
    pub fn new() -> Self {
        TowerDefense { carte: 0, chemin: chemin_td(0), tours: vec![], ennemis: vec![], a_venir: vec![], attente: 0.0, or: 150, vies: 20, vague: 0, choix: Tour::Canon, choisie: None, vitesse: 1.0, dernier: Instant::now(), explosions: vec![], rec: charger("tower_defense"), auto: false }
    }

    fn nouvelle(&mut self, carte: usize) {
        *self = TowerDefense { carte, chemin: chemin_td(carte), rec: std::mem::take(&mut self.rec), ..TowerDefense::new() };
    }

    fn sur_chemin(&self, x: i32, y: i32) -> bool {
        self.chemin.contains(&(x, y))
    }

    fn lancer_vague(&mut self) {
        self.vague += 1;
        self.a_venir = vague(self.vague);
        self.attente = 0.5;
    }

    /// Une étape de simulation (dt en secondes).
    pub fn avancer(&mut self, dt: f32) {
        if self.vies == 0 {
            return;
        }
        // apparitions
        if !self.a_venir.is_empty() {
            self.attente -= dt;
            if self.attente <= 0.0 {
                let (g, d) = self.a_venir.remove(0);
                self.ennemis.push(creer_ennemi(g, self.vague));
                self.attente = d;
            }
        } else if self.ennemis.is_empty() && self.auto && self.vague > 0 {
            self.lancer_vague();
        }
        let fin = (self.chemin.len() - 1) as f32;
        for e in &mut self.ennemis {
            let v = if e.lent > 0.0 { e.vitesse * 0.45 } else { e.vitesse };
            e.lent = (e.lent - dt).max(0.0);
            e.d += v * dt;
        }
        let avant = self.ennemis.len();
        self.ennemis.retain(|e| e.d < fin);
        let passes = (avant - self.ennemis.len()) as u32;
        self.vies = self.vies.saturating_sub(passes);
        // tirs
        let chemin = self.chemin.clone();
        for t in &mut self.tours {
            t.recharge -= dt;
            if let Some((_, ref mut d)) = t.tir {
                *d -= dt;
                if *d <= 0.0 {
                    t.tir = None;
                }
            }
            if t.recharge > 0.0 {
                continue;
            }
            let (portee, degats, cadence) = t.t.stats(t.niv);
            let c = (t.x as f32 + 0.5, t.y as f32 + 0.5);
            // cible : l'ennemi le plus avancé à portée
            let cible = self.ennemis.iter().enumerate().filter(|(_, e)| {
                let p = position_sur(&chemin, e.d);
                ((p.0 - c.0).powi(2) + (p.1 - c.1).powi(2)).sqrt() <= portee
            }).max_by(|a, b| a.1.d.total_cmp(&b.1.d)).map(|(k, _)| k);
            let Some(k) = cible else { continue };
            t.recharge = 1.0 / cadence;
            let p = position_sur(&chemin, self.ennemis[k].d);
            t.tir = Some((Pos2::new(p.0, p.1), 0.12));
            match t.t {
                Tour::Canon | Tour::Eclair => self.ennemis[k].pv -= degats,
                Tour::Glace => {
                    self.ennemis[k].pv -= degats;
                    self.ennemis[k].lent = 1.5 + t.niv as f32 * 0.5;
                }
                Tour::Mortier => {
                    for e in &mut self.ennemis {
                        let q = position_sur(&chemin, e.d);
                        if ((q.0 - p.0).powi(2) + (q.1 - p.1).powi(2)).sqrt() <= 1.2 {
                            e.pv -= degats;
                        }
                    }
                    self.explosions.push((Pos2::new(p.0, p.1), 0.3));
                }
            }
        }
        let mut gain = 0;
        self.ennemis.retain(|e| {
            if e.pv <= 0.0 {
                gain += match e.genre {
                    1 => 6,
                    2 => 12,
                    3 => 60,
                    _ => 5,
                };
                false
            } else {
                true
            }
        });
        self.or += gain;
        for x in &mut self.explosions {
            x.1 -= dt;
        }
        self.explosions.retain(|x| x.1 > 0.0);
        if self.vague > self.rec.meilleure_vague[self.carte] && self.vies > 0 && self.a_venir.is_empty() && self.ennemis.is_empty() {
            self.rec.meilleure_vague[self.carte] = self.vague;
            enregistrer("tower_defense", &self.rec);
        }
    }
}

impl Outil for TowerDefense {
    fn nom(&self) -> &'static str {
        "🏰 Tower defense"
    }
    fn cat(&self) -> Cat {
        Cat::Fun
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        let dt = pas(&mut self.dernier);
        for _ in 0..(self.vitesse as usize) {
            self.avancer(dt);
        }
        let en_cours = !self.a_venir.is_empty() || !self.ennemis.is_empty();
        if en_cours {
            ui.ctx().request_repaint();
        }
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(format!("❤ {}", self.vies)).size(18.0).color(ROSE).strong());
            ui.label(RichText::new(format!("🪙 {}", self.or)).size(18.0).color(OR).strong());
            ui.label(RichText::new(format!("🌊 vague {}", self.vague)).size(18.0));
            if ui.add_enabled(!en_cours && self.vies > 0, egui::Button::new(RichText::new("▶ Vague suivante").size(16.0))).clicked() {
                self.lancer_vague();
            }
            ui.checkbox(&mut self.auto, "enchaîner");
            ui.selectable_value(&mut self.vitesse, 1.0, "×1");
            ui.selectable_value(&mut self.vitesse, 2.0, "×2");
            ui.selectable_value(&mut self.vitesse, 4.0, "×4");
            ui.separator();
            for (k, n) in ["Prairie", "Serpent", "Labyrinthe"].iter().enumerate() {
                if ui.selectable_label(self.carte == k, *n).on_hover_text(format!("record : vague {}", self.rec.meilleure_vague[k])).clicked() {
                    self.nouvelle(k);
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            for t in Tour::TOUTES {
                let (p, d, c) = t.stats(1);
                if ui.selectable_label(self.choix == t, format!("{} ({} 🪙)", t.nom(), t.prix())).on_hover_text(format!("portée {p:.1} · dégâts {d:.0} · {c} tirs/s")).clicked() {
                    self.choix = t;
                    self.choisie = None;
                }
            }
        });
        if let Some(k) = self.choisie.filter(|k| *k < self.tours.len()) {
            let (t, niv) = (self.tours[k].t, self.tours[k].niv);
            let prix_up = t.prix() * niv as u32;
            let revente = t.prix() * niv as u32 / 2;
            ui.horizontal(|ui| {
                ui.label(format!("{} niveau {niv}", t.nom()));
                if niv < 3 && ui.add_enabled(self.or >= prix_up, egui::Button::new(format!("⬆ Améliorer ({prix_up} 🪙)"))).clicked() {
                    self.or -= prix_up;
                    self.tours[k].niv += 1;
                }
                if ui.button(format!("💰 Vendre (+{revente})")).clicked() {
                    self.or += revente;
                    self.tours.remove(k);
                    self.choisie = None;
                }
            });
        } else {
            ui.weak("Clique une case d'herbe pour poser la tour choisie, ou une tour pour l'améliorer.");
        }
        let c = (ui.available_width() / LARG_TD as f32).min((ui.available_height() - 30.0) / HAUT_TD as f32).clamp(22.0, 56.0);
        let (r, p) = ui.allocate_painter(Vec2::new(c * LARG_TD as f32, c * HAUT_TD as f32), Sense::click());
        let o = r.rect.min;
        let a_ecran = |x: f32, y: f32| o + Vec2::new(x * c, y * c);
        p.rect_filled(r.rect, 4.0, Color32::from_rgb(70, 120, 60));
        for &(x, y) in &self.chemin {
            if x >= 0 && x < LARG_TD as i32 {
                p.rect_filled(Rect::from_min_size(a_ecran(x as f32, y as f32), Vec2::splat(c)), 0.0, Color32::from_rgb(190, 160, 110));
            }
        }
        if let Some(fin) = self.chemin.last() {
            p.text(a_ecran(fin.0 as f32 - 0.5, fin.1 as f32 + 0.5), Align2::CENTER_CENTER, "🏰", FontId::proportional(c * 0.8), Color32::WHITE);
        }
        for (k, t) in self.tours.iter().enumerate() {
            let centre = a_ecran(t.x as f32 + 0.5, t.y as f32 + 0.5);
            p.circle_filled(centre, c * 0.38, Color32::from_gray(50));
            p.circle_filled(centre, c * 0.3, t.t.couleur());
            for n in 0..t.niv {
                p.circle_filled(centre + Vec2::new((n as f32 - 1.0) * c * 0.2, c * 0.42), c * 0.07, OR);
            }
            if self.choisie == Some(k) {
                p.circle_stroke(centre, t.t.stats(t.niv).0 * c, Stroke::new(1.5f32, Color32::WHITE));
            }
            if let Some((cible, _)) = t.tir {
                let q = a_ecran(cible.x, cible.y);
                p.line_segment([centre, q], Stroke::new(if t.t == Tour::Eclair { 2.5f32 } else { 1.5 }, t.t.couleur()));
            }
        }
        for e in &self.ennemis {
            let (x, y) = position_sur(&self.chemin, e.d);
            let q = a_ecran(x, y);
            let (ray, col) = match e.genre {
                1 => (0.22, Color32::from_rgb(240, 220, 80)),
                2 => (0.36, Color32::from_rgb(150, 60, 160)),
                3 => (0.45, Color32::from_rgb(200, 30, 30)),
                _ => (0.28, Color32::from_rgb(230, 90, 90)),
            };
            p.circle_filled(q, c * ray, if e.lent > 0.0 { col.lerp_to_gamma(Color32::from_rgb(140, 200, 255), 0.5) } else { col });
            let lg = c * 0.7;
            let barre = Rect::from_min_size(q + Vec2::new(-lg / 2.0, -c * 0.55), Vec2::new(lg, 4.0));
            p.rect_filled(barre, 0.0, Color32::from_gray(30));
            p.rect_filled(Rect::from_min_size(barre.min, Vec2::new(lg * (e.pv / e.pv_max).clamp(0.0, 1.0), 4.0)), 0.0, VERT);
        }
        for (q, t) in &self.explosions {
            p.circle_filled(a_ecran(q.x, q.y), c * 1.2 * (1.0 - t / 0.3 * 0.5), Color32::from_rgba_unmultiplied(255, 150, 50, 120));
        }
        if self.vies == 0 {
            p.rect_filled(r.rect, 4.0, Color32::from_black_alpha(150));
            p.text(r.rect.center(), Align2::CENTER_CENTER, format!("Perdu à la vague {}", self.vague), FontId::proportional(32.0), Color32::WHITE);
        }
        if r.clicked() {
            if let Some(m) = r.interact_pointer_pos() {
                let (x, y) = (((m.x - o.x) / c) as i32, ((m.y - o.y) / c) as i32);
                if let Some(k) = self.tours.iter().position(|t| t.x == x && t.y == y) {
                    self.choisie = Some(k);
                } else if !self.sur_chemin(x, y) && self.or >= self.choix.prix() && self.vies > 0 {
                    self.or -= self.choix.prix();
                    self.tours.push(PoseeTour { t: self.choix, x, y, niv: 1, recharge: 0.0, tir: None });
                    self.choisie = None;
                } else {
                    self.choisie = None;
                }
            }
        }
        if self.vies == 0 && ui.button("Rejouer").clicked() {
            self.nouvelle(self.carte);
        }
    }
}

// ===================================================================================================
// 🚂 Jeu de trains
// ===================================================================================================

/// Directions : 0 haut, 1 droite, 2 bas, 3 gauche.
const DX: [i32; 4] = [0, 1, 0, -1];
const DY: [i32; 4] = [-1, 0, 1, 0];

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Case {
    #[default]
    Vide,
    /// rails : bits des directions reliées (2 = voie, 3 = aiguillage), aiguillage : branche active
    Rail(u8, u8),
    Depot(u8),
    Gare(u8),
    Rocher,
}

/// Niveaux : carte en texte (A-C dépôts, a-c gares, # rocher) et départs (couleur, dépôt, secondes).
pub struct Niveau {
    pub carte: &'static [&'static str],
    pub departs: &'static [(u8, f32)],
}

pub const NIVEAUX_TRAINS: &[Niveau] = &[
    Niveau { carte: &["..........", "A........a", "..........", "..........", "B........b", ".........."], departs: &[(0, 0.0), (1, 2.0)] },
    Niveau { carte: &["..........", "A.......a.", "....#.....", "..........", "....#...b.", ".........."], departs: &[(0, 0.0), (1, 3.0), (0, 6.0), (1, 9.0)] },
    Niveau { carte: &["....a.....", "..........", "A...#.....", "..........", "..........", "....b....."], departs: &[(0, 0.0), (1, 4.0), (1, 8.0), (0, 12.0)] },
    Niveau { carte: &["a........b", "..........", "...####...", "..........", "..........", "....A....."], departs: &[(0, 0.0), (1, 4.0), (0, 8.0), (1, 12.0), (1, 15.0)] },
    Niveau { carte: &["a....#...c", ".....#....", "..........", "A.........", ".....#....", "b....#...."], departs: &[(0, 0.0), (1, 4.0), (2, 8.0), (1, 11.0), (2, 14.0), (0, 17.0)] },
];

pub fn lire_niveau(n: &Niveau) -> Vec<Vec<Case>> {
    n.carte.iter().map(|l| l.chars().map(|c| match c {
        'A'..='C' => Case::Depot(c as u8 - b'A'),
        'a'..='c' => Case::Gare(c as u8 - b'a'),
        '#' => Case::Rocher,
        _ => Case::Vide,
    }).collect()).collect()
}

/// Direction de sortie d'une case de rails pour un train entré par `entree` (côté d'où il vient).
/// Un aiguillage (3 côtés) a toujours un côté fermé : il se comporte comme une voie entre les deux autres.
pub fn sortie(c: Case, entree: u8) -> Option<u8> {
    let Case::Rail(bits, ferme) = c else { return None };
    let ouverts = if bits.count_ones() == 3 { bits & !(1 << ferme) } else { bits };
    if ouverts & (1 << entree) == 0 {
        return None;
    }
    (0..4).find(|d| *d != entree && ouverts & (1 << d) != 0)
}

#[derive(Clone, Debug)]
pub struct Train {
    pub couleur: u8,
    pub x: i32,
    pub y: i32,
    pub dir: u8,
    pub t: f32,
    pub fini: Option<bool>,
}

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct EtatTrains {
    reussis: Vec<bool>,
}

pub struct JeuTrains {
    niveau: usize,
    g: Vec<Vec<Case>>,
    trains: Vec<Train>,
    temps: f32,
    lance: bool,
    trace: Option<(i32, i32)>,
    dernier: Instant,
    e: EtatTrains,
    message: String,
    gomme: bool,
}

const COULEURS_TRAINS: [Color32; 3] = [Color32::from_rgb(230, 80, 80), Color32::from_rgb(80, 140, 240), Color32::from_rgb(240, 200, 60)];

impl JeuTrains {
    pub fn new() -> Self {
        let e: EtatTrains = charger("trains");
        let niveau = e.reussis.iter().position(|r| !r).unwrap_or(e.reussis.len()).min(NIVEAUX_TRAINS.len() - 1);
        JeuTrains { niveau, g: lire_niveau(&NIVEAUX_TRAINS[niveau]), trains: vec![], temps: 0.0, lance: false, trace: None, dernier: Instant::now(), e, message: String::new(), gomme: false }
    }

    fn charger(&mut self, n: usize) {
        self.niveau = n;
        self.g = lire_niveau(&NIVEAUX_TRAINS[n]);
        self.arreter();
    }

    fn arreter(&mut self) {
        self.trains.clear();
        self.temps = 0.0;
        self.lance = false;
        self.message.clear();
    }

    fn depot(&self) -> Vec<(i32, i32)> {
        let mut v = vec![];
        for (y, l) in self.g.iter().enumerate() {
            for (x, c) in l.iter().enumerate() {
                if let Case::Depot(_) = c {
                    v.push((x as i32, y as i32));
                }
            }
        }
        v
    }

    fn case(&self, x: i32, y: i32) -> Case {
        if y < 0 || x < 0 || y as usize >= self.g.len() || x as usize >= self.g[0].len() {
            return Case::Rocher;
        }
        self.g[y as usize][x as usize]
    }

    /// Relie deux cases voisines (glisser la souris).
    pub fn relier(&mut self, a: (i32, i32), b: (i32, i32)) {
        let Some(d) = (0..4u8).find(|d| a.0 + DX[*d as usize] == b.0 && a.1 + DY[*d as usize] == b.1) else { return };
        for (p, dir) in [(a, d), (b, (d + 2) % 4)] {
            let c = self.case(p.0, p.1);
            let nouv = match c {
                Case::Vide => Case::Rail(1 << dir, dir),
                Case::Rail(bits, actif) => {
                    let nb = bits | (1 << dir);
                    if nb.count_ones() > 3 {
                        c
                    } else {
                        Case::Rail(nb, if nb.count_ones() == 3 && bits.count_ones() == 2 { dir } else { actif })
                    }
                }
                autre => autre,
            };
            if p.1 >= 0 && (p.1 as usize) < self.g.len() && p.0 >= 0 && (p.0 as usize) < self.g[0].len() {
                self.g[p.1 as usize][p.0 as usize] = nouv;
            }
        }
    }

    pub fn avancer(&mut self, dt: f32) {
        if !self.lance {
            return;
        }
        let avant = self.temps;
        self.temps += dt;
        let depots = self.depot();
        for (k, (coul, t)) in NIVEAUX_TRAINS[self.niveau].departs.iter().enumerate() {
            if *t >= avant && *t < self.temps {
                let src = depots[(*coul as usize).min(depots.len().saturating_sub(1)) % depots.len().max(1)];
                let src = if depots.len() == 1 { depots[0] } else { src };
                // le train part du dépôt vers la case de rails voisine
                let dir = (0..4u8).find(|d| matches!(self.case(src.0 + DX[*d as usize], src.1 + DY[*d as usize]), Case::Rail(b, _) if b & (1 << ((d + 2) % 4)) != 0)).unwrap_or(1);
                let _ = k;
                self.trains.push(Train { couleur: *coul, x: src.0, y: src.1, dir, t: 0.0, fini: None });
            }
        }
        let vitesse = 1.6;
        let g = self.g.clone();
        let mut nouveaux = self.trains.clone();
        for tr in nouveaux.iter_mut().filter(|t| t.fini.is_none()) {
            tr.t += dt * vitesse;
            while tr.t >= 1.0 && tr.fini.is_none() {
                tr.t -= 1.0;
                let (nx, ny) = (tr.x + DX[tr.dir as usize], tr.y + DY[tr.dir as usize]);
                let c = if ny < 0 || nx < 0 || ny as usize >= g.len() || nx as usize >= g[0].len() { Case::Rocher } else { g[ny as usize][nx as usize] };
                tr.x = nx;
                tr.y = ny;
                match c {
                    Case::Gare(k) => tr.fini = Some(k == tr.couleur),
                    Case::Rail(..) => match sortie(c, (tr.dir + 2) % 4) {
                        Some(s) => tr.dir = s,
                        None => tr.fini = Some(false),
                    },
                    _ => tr.fini = Some(false),
                }
            }
        }
        // collisions
        for i in 0..nouveaux.len() {
            for j in 0..i {
                if nouveaux[i].fini.is_none() && nouveaux[j].fini.is_none() && nouveaux[i].x == nouveaux[j].x && nouveaux[i].y == nouveaux[j].y {
                    nouveaux[i].fini = Some(false);
                    nouveaux[j].fini = Some(false);
                }
            }
        }
        self.trains = nouveaux;
        let total = NIVEAUX_TRAINS[self.niveau].departs.len();
        if self.trains.iter().any(|t| t.fini == Some(false)) {
            self.message = "💥 Un train s'est perdu ou a eu un accident. Modifie les rails et relance.".into();
            self.lance = false;
        } else if self.trains.len() == total && self.trains.iter().all(|t| t.fini == Some(true)) {
            self.message = "🎉 Tous les trains sont arrivés à l'heure !".into();
            self.lance = false;
            if self.e.reussis.len() < NIVEAUX_TRAINS.len() {
                self.e.reussis.resize(NIVEAUX_TRAINS.len(), false);
            }
            self.e.reussis[self.niveau] = true;
            enregistrer("trains", &self.e);
        }
    }
}

impl Outil for JeuTrains {
    fn nom(&self) -> &'static str {
        "🚂 Jeu de trains"
    }
    fn cat(&self) -> Cat {
        Cat::Fun
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        let dt = pas(&mut self.dernier);
        self.avancer(dt);
        if self.lance {
            ui.ctx().request_repaint();
        }
        ui.horizontal_wrapped(|ui| {
            for k in 0..NIVEAUX_TRAINS.len() {
                let ok = self.e.reussis.get(k).copied().unwrap_or(false);
                if ui.selectable_label(self.niveau == k, format!("{}Niveau {}", if ok { "✅ " } else { "" }, k + 1)).clicked() {
                    self.charger(k);
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            if !self.lance {
                if ui.button(RichText::new("▶ Lancer les trains").size(16.0)).clicked() {
                    self.arreter();
                    self.lance = true;
                }
            } else if ui.button("⏹ Arrêter").clicked() {
                self.arreter();
            }
            ui.toggle_value(&mut self.gomme, "🧽 Gomme");
            if ui.button("🗑 Tout effacer").clicked() {
                self.charger(self.niveau);
            }
            ui.label(format!("{} trains · ⏱ {:.0} s", NIVEAUX_TRAINS[self.niveau].departs.len(), self.temps));
        });
        ui.weak("Glisse la souris pour poser des rails. Une case avec 3 rails est un aiguillage : le côté rouge est fermé, clique dessus pour en fermer un autre. Chaque train doit arriver à la gare de sa couleur.");
        if !self.message.is_empty() {
            ui.label(RichText::new(&self.message).size(16.0));
        }
        let (lw, lh) = (self.g[0].len(), self.g.len());
        let c = (ui.available_width() / lw as f32).min((ui.available_height() - 10.0) / lh as f32).clamp(20.0, 70.0);
        let (r, p) = ui.allocate_painter(Vec2::new(c * lw as f32, c * lh as f32), Sense::click_and_drag());
        let o = r.rect.min;
        p.rect_filled(r.rect, 4.0, Color32::from_rgb(90, 140, 80));
        let centre = |x: i32, y: i32| o + Vec2::new((x as f32 + 0.5) * c, (y as f32 + 0.5) * c);
        for y in 0..lh as i32 {
            for x in 0..lw as i32 {
                let cr = Rect::from_min_size(o + Vec2::new(x as f32 * c, y as f32 * c), Vec2::splat(c));
                p.rect_stroke(cr, 0.0, Stroke::new(0.5f32, Color32::from_black_alpha(30)), egui::StrokeKind::Inside);
                let q = centre(x, y);
                match self.case(x, y) {
                    Case::Rail(bits, actif) => {
                        for d in 0..4u8 {
                            if bits & (1 << d) != 0 {
                                let fin = q + Vec2::new(DX[d as usize] as f32, DY[d as usize] as f32) * c * 0.5;
                                let ferme = bits.count_ones() == 3 && d == actif;
                                let col = if ferme { Color32::from_rgb(200, 60, 60) } else { Color32::from_rgb(90, 60, 40) };
                                p.line_segment([q, fin], Stroke::new(c * 0.22, if ferme { Color32::from_gray(150) } else { Color32::from_rgb(150, 120, 80) }));
                                p.line_segment([q, fin], Stroke::new(c * 0.07, col));
                            }
                        }
                        if bits.count_ones() == 3 {
                            p.circle_filled(q, c * 0.12, OR);
                        }
                    }
                    Case::Depot(k) => {
                        p.rect_filled(cr.shrink(c * 0.1), 4.0, COULEURS_TRAINS[k as usize % 3].gamma_multiply(0.7));
                        p.text(q, Align2::CENTER_CENTER, "🏭", FontId::proportional(c * 0.5), Color32::WHITE);
                    }
                    Case::Gare(k) => {
                        p.rect_filled(cr.shrink(c * 0.1), 4.0, COULEURS_TRAINS[k as usize % 3]);
                        p.text(q, Align2::CENTER_CENTER, "🚉", FontId::proportional(c * 0.5), Color32::WHITE);
                    }
                    Case::Rocher => {
                        p.circle_filled(q, c * 0.38, Color32::from_gray(110));
                    }
                    Case::Vide => {}
                }
            }
        }
        for t in &self.trains {
            if t.fini.is_some() {
                continue;
            }
            let a = centre(t.x, t.y);
            let pos = a + Vec2::new(DX[t.dir as usize] as f32, DY[t.dir as usize] as f32) * c * t.t;
            p.rect_filled(Rect::from_center_size(pos, Vec2::splat(c * 0.45)), 4.0, COULEURS_TRAINS[t.couleur as usize % 3]);
            p.text(pos, Align2::CENTER_CENTER, "🚂", FontId::proportional(c * 0.35), Color32::WHITE);
        }
        // pose de rails à la souris
        let vers_case = |m: Pos2| (((m.x - o.x) / c).floor() as i32, ((m.y - o.y) / c).floor() as i32);
        if r.drag_started() {
            self.trace = r.interact_pointer_pos().map(vers_case);
        }
        if r.dragged() && !self.lance {
            if let (Some(a), Some(m)) = (self.trace, r.interact_pointer_pos()) {
                let b = vers_case(m);
                if b != a {
                    if (a.0 - b.0).abs() + (a.1 - b.1).abs() == 1 {
                        if self.gomme {
                            for q in [a, b] {
                                if let Case::Rail(..) = self.case(q.0, q.1) {
                                    self.g[q.1 as usize][q.0 as usize] = Case::Vide;
                                }
                            }
                        } else {
                            self.relier(a, b);
                        }
                    }
                    self.trace = Some(b);
                }
            }
        }
        if r.drag_stopped() {
            self.trace = None;
        }
        if r.clicked() {
            if let Some(m) = r.interact_pointer_pos() {
                let (x, y) = vers_case(m);
                if let Case::Rail(bits, actif) = self.case(x, y) {
                    if self.gomme {
                        self.g[y as usize][x as usize] = Case::Vide;
                    } else if bits.count_ones() == 3 {
                        // l'aiguillage ferme le côté suivant
                        let n = (1..4u8).map(|k| (actif + k) % 4).find(|d| bits & (1 << d) != 0).unwrap_or(actif);
                        self.g[y as usize][x as usize] = Case::Rail(bits, n);
                    }
                }
            }
        }
    }
}

// ===================================================================================================
// 🏘 Petite ville
// ===================================================================================================

pub const LV: usize = 24;
pub const HV: usize = 16;

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug, Default)]
pub enum Bat {
    #[default]
    Herbe,
    Route,
    Maison,
    Commerce,
    Usine,
    Parc,
    Centrale,
    Ecole,
}

impl Bat {
    pub const OUTILS: [Bat; 8] = [Bat::Route, Bat::Maison, Bat::Commerce, Bat::Usine, Bat::Parc, Bat::Centrale, Bat::Ecole, Bat::Herbe];
    pub fn nom(self) -> &'static str {
        match self {
            Bat::Herbe => "🚜 Raser",
            Bat::Route => "🛣 Route",
            Bat::Maison => "🏠 Maisons",
            Bat::Commerce => "🏪 Commerces",
            Bat::Usine => "🏭 Usine",
            Bat::Parc => "🌳 Parc",
            Bat::Centrale => "⚡ Centrale",
            Bat::Ecole => "🏫 École",
        }
    }
    pub fn prix(self) -> i64 {
        match self {
            Bat::Herbe => 5,
            Bat::Route => 10,
            Bat::Maison | Bat::Commerce => 30,
            Bat::Usine => 60,
            Bat::Parc => 40,
            Bat::Centrale => 400,
            Bat::Ecole => 250,
        }
    }
    fn couleur(self) -> Color32 {
        match self {
            Bat::Herbe => Color32::from_rgb(110, 170, 90),
            Bat::Route => Color32::from_gray(90),
            Bat::Maison => Color32::from_rgb(120, 200, 120),
            Bat::Commerce => Color32::from_rgb(110, 160, 230),
            Bat::Usine => Color32::from_rgb(220, 190, 80),
            Bat::Parc => Color32::from_rgb(60, 140, 60),
            Bat::Centrale => Color32::from_rgb(230, 120, 60),
            Bat::Ecole => Color32::from_rgb(200, 120, 200),
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Ville {
    pub g: Vec<Bat>,
    /// niveau de chaque bâtiment (0 = vide, 1..=3 qui grandit)
    pub n: Vec<u8>,
    pub argent: i64,
    pub mois: u32,
    pub impots: u8,
    pub nom: String,
}

impl Default for Ville {
    fn default() -> Self {
        Ville { g: vec![Bat::Herbe; LV * HV], n: vec![0; LV * HV], argent: 2000, mois: 0, impots: 10, nom: "Ma ville".into() }
    }
}

impl Ville {
    fn voisins(&self, k: usize, r: i32) -> impl Iterator<Item = usize> + '_ {
        let (x, y) = ((k % LV) as i32, (k / LV) as i32);
        (-r..=r).flat_map(move |dy| (-r..=r).map(move |dx| (x + dx, y + dy))).filter(|(a, b)| *a >= 0 && *b >= 0 && (*a as usize) < LV && (*b as usize) < HV).map(|(a, b)| b as usize * LV + a as usize)
    }

    pub fn pres_route(&self, k: usize) -> bool {
        self.voisins(k, 1).any(|v| self.g[v] == Bat::Route)
    }

    pub fn electricite(&self, k: usize) -> bool {
        self.voisins(k, 6).any(|v| self.g[v] == Bat::Centrale)
    }

    pub fn habitants(&self) -> u32 {
        self.g.iter().zip(&self.n).filter(|(b, _)| **b == Bat::Maison).map(|(_, n)| *n as u32 * 12).sum()
    }

    pub fn emplois(&self) -> u32 {
        self.g.iter().zip(&self.n).map(|(b, n)| match b {
            Bat::Commerce => *n as u32 * 8,
            Bat::Usine => *n as u32 * 14,
            _ => 0,
        }).sum()
    }

    /// Bonheur d'une maison (0..100) : parcs, école, pas trop de pollution, du travail.
    pub fn bonheur(&self, k: usize) -> i32 {
        let mut b = 50;
        b += self.voisins(k, 3).filter(|v| self.g[*v] == Bat::Parc).count().min(3) as i32 * 10;
        b -= self.voisins(k, 3).filter(|v| matches!(self.g[*v], Bat::Usine | Bat::Centrale)).count() as i32 * 12;
        if self.voisins(k, 7).any(|v| self.g[v] == Bat::Ecole) {
            b += 15;
        }
        b -= (self.impots as i32 - 10) * 3;
        b.clamp(0, 100)
    }

    /// Un mois passe : les bâtiments grandissent ou se vident, les impôts rentrent.
    pub fn mois_suivant(&mut self, r: &mut impl FnMut(usize) -> usize) {
        self.mois += 1;
        let (hab, emp) = (self.habitants(), self.emplois());
        let demande_maisons = emp + 24 > hab;
        let demande_emplois = hab > emp.saturating_sub(10);
        for k in 0..LV * HV {
            let b = self.g[k];
            if !matches!(b, Bat::Maison | Bat::Commerce | Bat::Usine) {
                continue;
            }
            let ok = self.pres_route(k) && self.electricite(k);
            let envie = match b {
                Bat::Maison => demande_maisons && self.bonheur(k) >= 40,
                Bat::Commerce => demande_emplois && hab >= 20,
                _ => demande_emplois,
            };
            if ok && envie && self.n[k] < 3 && r(3) == 0 {
                self.n[k] += 1;
            } else if (!ok || (b == Bat::Maison && self.bonheur(k) < 25)) && self.n[k] > 0 && r(4) == 0 {
                self.n[k] -= 1;
            }
        }
        let entretien: i64 = self.g.iter().map(|b| match b {
            Bat::Route => 1,
            Bat::Parc => 3,
            Bat::Centrale => 30,
            Bat::Ecole => 20,
            _ => 0,
        }).sum();
        let travail = hab.min(emp) as i64;
        self.argent += (hab as i64 + travail) * self.impots as i64 / 10 - entretien;
    }
}

pub struct PetiteVille {
    v: Ville,
    outil: Bat,
    marche: bool,
    vitesse: u64,
    dernier: Instant,
    message: String,
}

impl PetiteVille {
    pub fn new() -> Self {
        let v: Ville = charger("petite_ville");
        let v = if v.g.len() == LV * HV { v } else { Ville::default() };
        PetiteVille { v, outil: Bat::Route, marche: true, vitesse: 3, dernier: Instant::now(), message: String::new() }
    }

    fn poser(&mut self, k: usize) {
        let b = self.outil;
        if self.v.g[k] == b {
            return;
        }
        if self.v.argent < b.prix() {
            self.message = "Pas assez d'argent : attends que les impôts rentrent.".into();
            return;
        }
        self.v.argent -= b.prix();
        self.v.g[k] = b;
        self.v.n[k] = if matches!(b, Bat::Maison | Bat::Commerce | Bat::Usine) { 0 } else { 1 };
    }
}

impl Outil for PetiteVille {
    fn nom(&self) -> &'static str {
        "🏘 Petite ville"
    }
    fn cat(&self) -> Cat {
        Cat::Fun
    }
    fn tic(&mut self, _ctx: &egui::Context) {
        let periode = Duration::from_millis(6000 / self.vitesse.max(1));
        if self.marche && self.dernier.elapsed() >= periode {
            self.dernier = Instant::now();
            self.v.mois_suivant(&mut h);
            if self.v.mois % 6 == 0 {
                enregistrer("petite_ville", &self.v);
            }
        }
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        if self.marche {
            ui.ctx().request_repaint_after(Duration::from_millis(500));
        }
        let (hab, emp) = (self.v.habitants(), self.v.emplois());
        ui.horizontal_wrapped(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.v.nom).desired_width(120.0));
            ui.label(RichText::new(format!("👥 {hab}")).size(17.0).strong());
            ui.label(RichText::new(format!("💼 {emp} emplois")).size(17.0));
            ui.label(RichText::new(format!("💰 {} €", self.v.argent)).size(17.0).color(if self.v.argent < 0 { ROSE } else { OR }));
            ui.label(format!("📅 année {} mois {}", self.v.mois / 12 + 1, self.v.mois % 12 + 1));
            let t = if self.marche { "⏸" } else { "▶" };
            ui.toggle_value(&mut self.marche, t);
            // un curseur ne se coupe pas tout seul en fin de ligne
            if ui.available_size_before_wrap().x < 260.0 {
                ui.end_row();
            }
            ui.add(egui::Slider::new(&mut self.vitesse, 1..=10).text("vitesse"));
            if ui.available_size_before_wrap().x < 260.0 {
                ui.end_row();
            }
            ui.add(egui::Slider::new(&mut self.v.impots, 5..=20).text("% impôts"));
        });
        ui.horizontal_wrapped(|ui| {
            for b in Bat::OUTILS {
                if ui.selectable_label(self.outil == b, format!("{} ({} €)", b.nom(), b.prix())).clicked() {
                    self.outil = b;
                }
            }
            if ui.button("🆕 Nouvelle ville").clicked() {
                self.v = Ville::default();
            }
        });
        let conseil = if !self.v.g.contains(&Bat::Centrale) {
            "Commence par une ⚡ centrale : rien ne pousse sans électricité. Puis des routes, et des maisons à côté."
        } else if hab < 30 {
            "Pose des 🏠 maisons le long des routes, près de la centrale."
        } else if emp + 10 < hab {
            "Les habitants cherchent du travail : ajoute des 🏪 commerces et des 🏭 usines (loin des maisons, ça pollue)."
        } else {
            "Des 🌳 parcs et une 🏫 école rendent les gens heureux. Les impôts trop hauts les font partir."
        };
        ui.weak(conseil);
        if !self.message.is_empty() {
            ui.colored_label(ROSE, &self.message);
        }
        let c = (ui.available_width() / LV as f32).min((ui.available_height() - 10.0) / HV as f32).clamp(14.0, 48.0);
        let (r, p) = ui.allocate_painter(Vec2::new(c * LV as f32, c * HV as f32), Sense::click_and_drag());
        let o = r.rect.min;
        for k in 0..LV * HV {
            let cr = Rect::from_min_size(o + Vec2::new((k % LV) as f32 * c, (k / LV) as f32 * c), Vec2::splat(c));
            let b = self.v.g[k];
            p.rect_filled(cr, 0.0, Bat::Herbe.couleur());
            match b {
                Bat::Herbe => {}
                Bat::Route => {
                    p.rect_filled(cr, 0.0, b.couleur());
                    p.line_segment([cr.left_center(), cr.right_center()], Stroke::new(1.0f32, Color32::from_gray(160)));
                }
                Bat::Maison | Bat::Commerce | Bat::Usine => {
                    let n = self.v.n[k];
                    p.rect_filled(cr.shrink(1.0), 2.0, b.couleur().gamma_multiply(0.35));
                    if n > 0 {
                        let haut = c * (0.3 + 0.22 * n as f32);
                        let bat = Rect::from_min_max(Pos2::new(cr.min.x + c * 0.15, cr.max.y - haut - c * 0.05), Pos2::new(cr.max.x - c * 0.15, cr.max.y - c * 0.05));
                        p.rect_filled(bat, 2.0, b.couleur());
                        if b == Bat::Usine {
                            p.circle_filled(Pos2::new(bat.max.x - c * 0.1, bat.min.y - c * 0.1), c * 0.1, Color32::from_gray(200));
                        }
                    }
                    if !self.v.electricite(k) {
                        p.text(cr.center(), Align2::CENTER_CENTER, "⚡", FontId::proportional(c * 0.5), Color32::RED);
                    } else if !self.v.pres_route(k) {
                        p.text(cr.center(), Align2::CENTER_CENTER, "🛣", FontId::proportional(c * 0.45), Color32::RED);
                    }
                }
                _ => {
                    p.rect_filled(cr.shrink(1.0), 3.0, b.couleur());
                    let s = match b {
                        Bat::Parc => "🌳",
                        Bat::Centrale => "⚡",
                        _ => "🏫",
                    };
                    p.text(cr.center(), Align2::CENTER_CENTER, s, FontId::proportional(c * 0.6), Color32::WHITE);
                }
            }
        }
        if let Some(m) = r.hover_pos() {
            let (x, y) = (((m.x - o.x) / c) as usize, ((m.y - o.y) / c) as usize);
            if x < LV && y < HV {
                let k = y * LV + x;
                p.rect_stroke(Rect::from_min_size(o + Vec2::new(x as f32 * c, y as f32 * c), Vec2::splat(c)), 0.0, Stroke::new(2.0f32, Color32::WHITE), egui::StrokeKind::Inside);
                if (r.clicked() || r.dragged()) && r.interact_pointer_pos().is_some() {
                    self.message.clear();
                    self.poser(k);
                }
                if self.v.g[k] == Bat::Maison {
                    r.clone().on_hover_text(format!("Bonheur : {} %", self.v.bonheur(k)));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chemins() {
        for c in 0..3 {
            let v = chemin_td(c);
            assert!(v.len() > 16);
            assert!(v.windows(2).all(|w| (w[0].0 - w[1].0).abs() + (w[0].1 - w[1].1).abs() == 1));
            assert!(v.iter().all(|p| p.1 >= 0 && p.1 < HAUT_TD as i32));
        }
    }

    #[test]
    fn tours_gagnent_les_premieres_vagues() {
        let mut td = TowerDefense::new();
        for (x, y) in [(3, 3), (5, 5), (9, 6), (11, 3), (5, 3)] {
            td.tours.push(PoseeTour { t: Tour::Canon, x, y, niv: 2, recharge: 0.0, tir: None });
        }
        for _ in 0..3 {
            td.lancer_vague();
            for _ in 0..4000 {
                td.avancer(0.02);
            }
        }
        assert_eq!(td.vague, 3);
        assert!(td.vies > 10, "vies {}", td.vies);
        assert!(td.or > 150);
    }

    #[test]
    fn trains_niveau_1() {
        let mut j = JeuTrains { niveau: 0, g: lire_niveau(&NIVEAUX_TRAINS[0]), trains: vec![], temps: 0.0, lance: false, trace: None, dernier: Instant::now(), e: EtatTrains::default(), message: String::new(), gomme: false };
        for x in 0..9 {
            j.relier((x, 1), (x + 1, 1));
            j.relier((x, 4), (x + 1, 4));
        }
        j.lance = true;
        for _ in 0..1000 {
            j.avancer(0.02);
        }
        assert_eq!(j.trains.len(), 2);
        assert!(j.trains.iter().all(|t| t.fini == Some(true)), "{:?}", j.trains);
    }

    #[test]
    fn aiguillage() {
        // voie gauche-droite avec une branche vers le haut
        let bits = (1 << 0) | (1 << 1) | (1 << 3);
        assert_eq!(sortie(Case::Rail(bits, 0), 3), Some(1));
        assert_eq!(sortie(Case::Rail(bits, 1), 3), Some(0));
        assert_eq!(sortie(Case::Rail(bits, 1), 1), None);
    }

    #[test]
    fn ville_grandit() {
        let mut v = Ville::default();
        v.g[6 * LV + 5] = Bat::Centrale;
        for x in 0..10 {
            v.g[LV + x] = Bat::Route;
            v.g[2 * LV + x] = Bat::Maison;
        }
        v.g[10] = Bat::Commerce;
        v.g[11] = Bat::Commerce;
        v.g[LV + 10] = Bat::Route;
        v.g[LV + 11] = Bat::Route;
        let mut r = |n: usize| (n - 1).min(0);
        for _ in 0..30 {
            v.mois_suivant(&mut r);
        }
        assert!(v.habitants() > 50, "{}", v.habitants());
    }
}
