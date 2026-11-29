//! Jeux calmes et de gestion originaux :
//! * 🀄 Mahjong solitaire : retirer les tuiles libres par paires (3 plateaux, toujours faisables) ;
//! * 🎡 Parc d'attractions : allées, manèges, stands, visiteurs qui ont faim, soif et envie de frissons ;
//! * 🐠 Aquarium : nourrir, nettoyer, acheter et faire grandir ses poissons (le temps passe même Outils fermé) ;
//! * 🏝 Survie sur une île : bois, pierre, eau, feu, cabane, nuits froides… et un radeau pour partir.
use crate::outil::{charger, enregistrer, hasard, Cat, Outil};
use eframe::egui::{self, Align2, Color32, FontId, Key, Pos2, Rect, RichText, Sense, Shape, Stroke, Vec2};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::f32::consts::TAU;
use std::time::{Duration, Instant};

const OR: Color32 = Color32::from_rgb(250, 210, 90);
const VERT: Color32 = Color32::from_rgb(110, 200, 120);
const ROUGE: Color32 = Color32::from_rgb(230, 90, 80);

fn h(n: usize) -> usize {
    hasard(n.max(1) as u64) as usize
}

fn alea() -> f32 {
    hasard(1_000_000) as f32 / 1_000_000.0
}

fn pas(dernier: &mut Instant) -> f32 {
    let dt = dernier.elapsed().as_secs_f32().min(0.05);
    *dernier = Instant::now();
    dt
}

fn maintenant() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0)
}

fn melanger<T>(v: &mut [T]) {
    for i in (1..v.len()).rev() {
        v.swap(i, h(i + 1));
    }
}

fn jauge(ui: &mut egui::Ui, nom: &str, v: f32, coul: Color32) {
    ui.label(nom);
    let (r, p) = ui.allocate_painter(Vec2::new(70.0, 12.0), Sense::hover());
    p.rect_filled(r.rect, 3.0, Color32::from_black_alpha(120));
    let c = if v < 0.25 { ROUGE } else { coul };
    p.rect_filled(Rect::from_min_size(r.rect.min, Vec2::new(70.0 * v.clamp(0.0, 1.0), 12.0)), 3.0, c);
}

// ===================================================================================================
// 🀄 Mahjong solitaire
// ===================================================================================================

/// 36 sortes de tuiles, en 3 familles (couleur du bord).
pub const SYMBOLES: [&str; 36] = [
    "🍎", "🍐", "🍊", "🍋", "🍌", "🍉", "🍇", "🍓", "🍒", "🍑", "🍍", "🥕", //
    "🐶", "🐱", "🐭", "🐰", "🦊", "🐻", "🐼", "🐨", "🐯", "🦁", "🐮", "🐷", //
    "⭐", "🌙", "☀", "⚡", "❄", "🔥", "💧", "🌸", "🍀", "🍄", "🌵", "🌈",
];
const FAMILLES: [Color32; 3] = [Color32::from_rgb(220, 80, 70), Color32::from_rgb(70, 140, 220), Color32::from_rgb(90, 170, 90)];
pub const PLATEAUX: [&str; 3] = ["Pyramide", "Croix", "Forteresse"];

/// Position d'une tuile : x et y en demi-tuiles, z = étage.
pub type Place = (i32, i32, i32);

pub fn plateau(k: usize) -> Vec<Place> {
    let mut v = vec![];
    let bloc = |x0: i32, x1: i32, y0: i32, y1: i32, z: i32, v: &mut Vec<Place>| {
        for x in x0..x1 {
            for y in y0..y1 {
                v.push((x * 2, y * 2, z));
            }
        }
    };
    match k {
        0 => {
            bloc(0, 12, 0, 8, 0, &mut v);
            bloc(3, 9, 2, 6, 1, &mut v);
            bloc(4, 8, 3, 5, 2, &mut v);
            bloc(5, 7, 3, 4, 3, &mut v);
        }
        1 => {
            for x in 0..14 {
                for y in 0..10 {
                    if (3..7).contains(&y) || (5..9).contains(&x) {
                        v.push((x * 2, y * 2, 0));
                    }
                }
            }
            for x in 2..12 {
                for y in 2..8 {
                    if (4..6).contains(&y) || (6..8).contains(&x) {
                        v.push((x * 2, y * 2, 1));
                    }
                }
            }
            bloc(6, 8, 4, 6, 2, &mut v);
        }
        _ => {
            bloc(0, 10, 0, 8, 0, &mut v);
            for x in 0..10 {
                for y in 0..8 {
                    if x == 0 || x == 9 || y == 0 || y == 7 {
                        v.push((x * 2, y * 2, 1));
                    }
                }
            }
            for (x, y) in [(0, 0), (9, 0), (0, 7), (9, 7)] {
                v.push((x * 2, y * 2, 2));
                v.push((x * 2, y * 2, 3));
            }
        }
    }
    v
}

/// Une tuile est libre si rien n'est posé dessus et si son côté gauche ou droit est dégagé.
pub fn libre(places: &[Place], presentes: &[bool], i: usize) -> bool {
    let (x, y, z) = places[i];
    let mut gauche = false;
    let mut droite = false;
    for (j, &(a, b, c)) in places.iter().enumerate() {
        if j == i || !presentes[j] {
            continue;
        }
        if c == z + 1 && (a - x).abs() < 2 && (b - y).abs() < 2 {
            return false;
        }
        if c == z && (b - y).abs() < 2 {
            if a == x - 2 {
                gauche = true;
            }
            if a == x + 2 {
                droite = true;
            }
        }
    }
    !(gauche && droite)
}

/// Distribue les tuiles de façon à ce que la partie soit toujours faisable :
/// on retire des paires libres au hasard, et chaque paire retirée reçoit le même symbole.
pub fn distribuer(places: &[Place], presentes: &[bool]) -> Option<Vec<usize>> {
    let n = presentes.iter().filter(|p| **p).count();
    for _ in 0..200 {
        let mut reste = presentes.to_vec();
        let mut paires = vec![];
        let mut ok = true;
        for _ in 0..n / 2 {
            let libres: Vec<usize> = (0..places.len()).filter(|i| reste[*i] && libre(places, &reste, *i)).collect();
            if libres.len() < 2 {
                ok = false;
                break;
            }
            let a = libres[h(libres.len())];
            let mut b = libres[h(libres.len())];
            while b == a {
                b = libres[h(libres.len())];
            }
            reste[a] = false;
            reste[b] = false;
            paires.push((a, b));
        }
        if ok {
            let mut sortes: Vec<usize> = (0..paires.len()).map(|k| k % SYMBOLES.len()).collect();
            melanger(&mut sortes);
            let mut s = vec![usize::MAX; places.len()];
            for (k, (a, b)) in paires.iter().enumerate() {
                s[*a] = sortes[k];
                s[*b] = sortes[k];
            }
            return Some(s);
        }
    }
    None
}

pub struct Mahjong {
    pub choix: usize,
    pub places: Vec<Place>,
    pub sortes: Vec<usize>,
    pub presentes: Vec<bool>,
    selection: Option<usize>,
    indice: Option<(usize, usize)>,
    historique: Vec<(usize, usize)>,
    debut: Instant,
    fin: Option<f32>,
    records: Vec<Option<f32>>,
}

impl Mahjong {
    pub fn new() -> Self {
        let mut m = Mahjong { choix: 0, places: vec![], sortes: vec![], presentes: vec![], selection: None, indice: None, historique: vec![], debut: Instant::now(), fin: None, records: charger::<Vec<Option<f32>>>("mahjong_records") };
        m.records.resize(PLATEAUX.len(), None);
        m.nouvelle();
        m
    }

    fn nouvelle(&mut self) {
        self.places = plateau(self.choix);
        self.presentes = vec![true; self.places.len()];
        self.sortes = distribuer(&self.places, &self.presentes).unwrap_or_else(|| (0..self.places.len()).map(|k| (k / 2) % 36).collect());
        self.selection = None;
        self.indice = None;
        self.historique.clear();
        self.debut = Instant::now();
        self.fin = None;
    }

    pub fn coups(&self) -> Vec<(usize, usize)> {
        let libres: Vec<usize> = (0..self.places.len()).filter(|i| self.presentes[*i] && libre(&self.places, &self.presentes, *i)).collect();
        let mut v = vec![];
        for (k, a) in libres.iter().enumerate() {
            for b in &libres[k + 1..] {
                if self.sortes[*a] == self.sortes[*b] {
                    v.push((*a, *b));
                }
            }
        }
        v
    }

    fn remelanger(&mut self) {
        if let Some(s) = distribuer(&self.places, &self.presentes) {
            for i in 0..self.places.len() {
                if self.presentes[i] {
                    self.sortes[i] = s[i];
                }
            }
        }
        self.selection = None;
        self.indice = None;
    }
}

impl Outil for Mahjong {
    fn nom(&self) -> &'static str {
        "🀄 Mahjong solitaire"
    }
    fn cat(&self) -> Cat {
        Cat::Fun
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.ctx().request_repaint_after(Duration::from_millis(250));
        let reste = self.presentes.iter().filter(|p| **p).count();
        let coups = self.coups();
        ui.horizontal_wrapped(|ui| {
            for (k, n) in PLATEAUX.iter().enumerate() {
                if ui.selectable_label(self.choix == k, *n).clicked() {
                    self.choix = k;
                    self.nouvelle();
                }
            }
            ui.separator();
            if ui.button("↺ Nouvelle donne").clicked() {
                self.nouvelle();
            }
            if ui.add_enabled(!self.historique.is_empty(), egui::Button::new("↶ Annuler")).clicked() {
                if let Some((a, b)) = self.historique.pop() {
                    self.presentes[a] = true;
                    self.presentes[b] = true;
                    self.fin = None;
                }
            }
            if ui.button("💡 Indice").clicked() {
                self.indice = coups.first().copied();
            }
            if ui.button("🔀 Mélanger").clicked() {
                self.remelanger();
            }
        });
        let t = self.fin.unwrap_or(self.debut.elapsed().as_secs_f32());
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("{reste} tuiles · {} paire(s) possible(s) · ⏱ {}:{:02}", coups.len(), t as u32 / 60, t as u32 % 60)).size(15.0));
            if let Some(r) = self.records[self.choix] {
                ui.label(RichText::new(format!("🏆 {}:{:02}", r as u32 / 60, r as u32 % 60)).color(OR));
            }
        });
        if reste == 0 {
            ui.label(RichText::new("Bravo, tout est dégagé ! 🎉").size(22.0).color(OR));
        } else if coups.is_empty() {
            ui.label(RichText::new("Plus aucune paire libre : annule ou mélange les tuiles qui restent.").color(ROUGE));
        } else {
            ui.weak("Clique deux tuiles identiques et libres (rien dessus, et un côté gauche ou droit dégagé).");
        }
        // dessin
        let largeur = self.places.iter().map(|p| p.0).max().unwrap_or(0) as f32 / 2.0 + 1.0;
        let hauteur = self.places.iter().map(|p| p.1).max().unwrap_or(0) as f32 / 2.0 + 1.0;
        let dispo = Vec2::new(ui.available_width(), (ui.available_height() - 10.0).max(260.0));
        let (r, p) = ui.allocate_painter(dispo, Sense::click());
        let tw = ((dispo.x - 40.0) / largeur).min((dispo.y - 40.0) / hauteur / 1.3);
        let th = tw * 1.3;
        let ep = tw * 0.16;
        let o = r.rect.center() - Vec2::new(largeur * tw, hauteur * th) / 2.0;
        let mut ordre: Vec<usize> = (0..self.places.len()).filter(|i| self.presentes[*i]).collect();
        ordre.sort_by_key(|i| (self.places[*i].2, self.places[*i].1, -self.places[*i].0));
        let rect_de = |pl: Place| Rect::from_min_size(o + Vec2::new(pl.0 as f32 / 2.0 * tw - pl.2 as f32 * ep, pl.1 as f32 / 2.0 * th - pl.2 as f32 * ep), Vec2::new(tw, th));
        let mut clic = None;
        if let Some(q) = r.interact_pointer_pos().filter(|_| r.clicked()) {
            clic = ordre.iter().rev().find(|i| rect_de(self.places[**i]).contains(q)).copied();
        }
        for i in &ordre {
            let pl = self.places[*i];
            let tr = rect_de(pl).shrink(1.0);
            let est_libre = libre(&self.places, &self.presentes, *i);
            p.rect_filled(tr.translate(Vec2::splat(ep)), 5.0, Color32::from_rgb(120, 95, 60));
            p.rect_filled(tr.translate(Vec2::splat(ep * 0.5)), 5.0, Color32::from_rgb(170, 140, 100));
            let fond = if Some(*i) == self.selection {
                Color32::from_rgb(255, 230, 140)
            } else if self.indice.map_or(false, |(a, b)| a == *i || b == *i) {
                Color32::from_rgb(190, 240, 190)
            } else if est_libre {
                Color32::from_rgb(250, 245, 230)
            } else {
                Color32::from_rgb(215, 205, 185)
            };
            p.rect_filled(tr, 5.0, fond);
            let s = self.sortes[*i].min(35);
            p.rect_stroke(tr, 5.0, Stroke::new(2.0f32, FAMILLES[s / 12]), egui::StrokeKind::Inside);
            p.text(tr.center(), Align2::CENTER_CENTER, SYMBOLES[s], FontId::proportional(tw * 0.62), Color32::BLACK);
        }
        if let Some(i) = clic {
            if libre(&self.places, &self.presentes, i) {
                match self.selection {
                    Some(a) if a == i => self.selection = None,
                    Some(a) if self.sortes[a] == self.sortes[i] => {
                        self.presentes[a] = false;
                        self.presentes[i] = false;
                        self.historique.push((a, i));
                        self.selection = None;
                        self.indice = None;
                        if self.presentes.iter().all(|p| !*p) {
                            let t = self.debut.elapsed().as_secs_f32();
                            self.fin = Some(t);
                            if self.records[self.choix].map_or(true, |r| t < r) {
                                self.records[self.choix] = Some(t);
                                enregistrer("mahjong_records", &self.records);
                            }
                        }
                    }
                    _ => self.selection = Some(i),
                }
            }
        }
    }
}

// ===================================================================================================
// 🎡 Parc d'attractions
// ===================================================================================================

pub const PARC_L: usize = 24;
pub const PARC_H: usize = 16;

/// (nom, emoji, prix de construction, ticket, places, durée en s, frissons 0..10)
pub const ATTRACTIONS: [(&str, &str, i64, i64, usize, f32, u32); 6] = [
    ("Carrousel", "🎠", 300, 2, 8, 6.0, 1),
    ("Grande roue", "🎡", 800, 3, 12, 10.0, 3),
    ("Bateau", "⛵", 1000, 3, 10, 7.0, 5),
    ("Auto-tamponneuses", "🚗", 1200, 4, 8, 7.0, 5),
    ("Maison hantée", "👻", 1500, 4, 6, 8.0, 7),
    ("Montagnes russes", "🎢", 2500, 6, 10, 9.0, 9),
];
/// (nom, emoji, prix, ce qu'il vend : 0 = à manger, 1 = à boire, 2 = toilettes, 3 = décor)
pub const STANDS: [(&str, &str, i64, i64, u8); 6] = [
    ("Frites", "🍟", 250, 3, 0),
    ("Glaces", "🍦", 200, 2, 0),
    ("Boissons", "🥤", 200, 2, 1),
    ("Toilettes", "🚻", 150, 0, 2),
    ("Arbre", "🌳", 20, 0, 3),
    ("Fleurs", "🌷", 15, 0, 3),
];

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug, Default)]
pub enum Case {
    #[default]
    Herbe,
    Allee,
    Entree,
    Attraction(usize),
    Stand(usize),
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Parc {
    pub cases: Vec<Case>,
    pub argent: i64,
    pub jour: u32,
    pub reputation: f32,
    pub entree: i64,
    pub agents: u32,
    pub salete: Vec<u8>,
    pub visiteurs_total: u64,
    pub recette_jour: i64,
    pub hier: String,
}

impl Default for Parc {
    fn default() -> Self {
        let mut cases = vec![Case::Herbe; PARC_L * PARC_H];
        let y = PARC_H / 2;
        cases[y * PARC_L] = Case::Entree;
        for x in 1..5 {
            cases[y * PARC_L + x] = Case::Allee;
        }
        Parc { cases, argent: 5000, jour: 1, reputation: 0.5, entree: 5, agents: 0, salete: vec![0; PARC_L * PARC_H], visiteurs_total: 0, recette_jour: 0, hier: String::new() }
    }
}

#[derive(Clone, Debug)]
pub struct Visiteur {
    pub p: Vec2,
    pub vers: (usize, usize),
    pub de: (usize, usize),
    pub faim: f32,
    pub soif: f32,
    pub pipi: f32,
    pub energie: f32,
    pub bonheur: f32,
    pub argent: i64,
    pub courage: u32,
    pub dedans: Option<(usize, f32)>,
    pub part: bool,
    pub faits: Vec<usize>,
    pub couleur: Color32,
}

const VOISINS: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

impl Parc {
    pub fn case(&self, x: usize, y: usize) -> Case {
        self.cases[y * PARC_L + x]
    }

    fn voisins(x: usize, y: usize) -> impl Iterator<Item = (usize, usize)> {
        VOISINS.iter().filter_map(move |(dx, dy)| {
            let (a, b) = (x as i32 + dx, y as i32 + dy);
            (a >= 0 && b >= 0 && (a as usize) < PARC_L && (b as usize) < PARC_H).then_some((a as usize, b as usize))
        })
    }

    pub fn marchable(&self, x: usize, y: usize) -> bool {
        matches!(self.case(x, y), Case::Allee | Case::Entree)
    }

    /// Distance de chaque case d'allée jusqu'à l'entrée (pour que les visiteurs sachent repartir).
    pub fn distances(&self) -> Vec<u32> {
        let mut d = vec![u32::MAX; PARC_L * PARC_H];
        let mut file = VecDeque::new();
        let e = (0, PARC_H / 2);
        d[e.1 * PARC_L] = 0;
        file.push_back(e);
        while let Some((x, y)) = file.pop_front() {
            for (a, b) in Parc::voisins(x, y) {
                if self.marchable(a, b) && d[b * PARC_L + a] == u32::MAX {
                    d[b * PARC_L + a] = d[y * PARC_L + x] + 1;
                    file.push_back((a, b));
                }
            }
        }
        d
    }

    /// Une attraction ou un stand est utilisable s'il touche une allée reliée à l'entrée.
    pub fn relie(&self, x: usize, y: usize, d: &[u32]) -> bool {
        Parc::voisins(x, y).any(|(a, b)| self.marchable(a, b) && d[b * PARC_L + a] != u32::MAX)
    }

    pub fn entretien(&self) -> i64 {
        let mut t = self.agents as i64 * 60;
        for c in &self.cases {
            match c {
                Case::Attraction(k) => t += ATTRACTIONS[*k].2 / 25,
                Case::Stand(k) if STANDS[*k].4 < 3 => t += 10,
                _ => {}
            }
        }
        t
    }
}

pub struct ParcAttractions {
    pub parc: Parc,
    pub visiteurs: Vec<Visiteur>,
    outil: Option<Case>,
    demolir: bool,
    vitesse: u32,
    horloge: f32,
    sauve: Instant,
    dernier: Instant,
    dist: Vec<u32>,
    files: Vec<usize>,
    msg: String,
}

pub const JOURNEE: f32 = 180.0;

impl ParcAttractions {
    pub fn new() -> Self {
        let mut parc: Parc = charger("parc_attractions");
        if parc.cases.len() != PARC_L * PARC_H {
            parc = Parc::default();
        }
        parc.salete.resize(PARC_L * PARC_H, 0);
        let dist = parc.distances();
        ParcAttractions { parc, visiteurs: vec![], outil: Some(Case::Allee), demolir: false, vitesse: 1, horloge: 0.0, sauve: Instant::now(), dernier: Instant::now(), dist, files: vec![0; PARC_L * PARC_H], msg: String::new() }
    }

    fn prix(c: Case) -> i64 {
        match c {
            Case::Allee => 10,
            Case::Attraction(k) => ATTRACTIONS[k].2,
            Case::Stand(k) => STANDS[k].2,
            _ => 0,
        }
    }

    pub fn poser(&mut self, x: usize, y: usize, c: Case) -> bool {
        let actuelle = self.parc.case(x, y);
        if actuelle == Case::Entree || actuelle == c {
            return false;
        }
        let cout = ParcAttractions::prix(c);
        if self.parc.argent < cout {
            self.msg = "Pas assez d'argent.".into();
            return false;
        }
        if actuelle != Case::Herbe {
            self.parc.argent += ParcAttractions::prix(actuelle) / 2;
        }
        self.parc.argent -= cout;
        self.parc.cases[y * PARC_L + x] = c;
        self.dist = self.parc.distances();
        true
    }

    /// Fait vivre le parc pendant `dt` secondes.
    pub fn avancer(&mut self, dt: f32) {
        let parc = &mut self.parc;
        self.horloge += dt;
        // arrivée de visiteurs
        let attirance: f32 = parc.cases.iter().map(|c| if let Case::Attraction(k) = c { 0.4 + ATTRACTIONS[*k].6 as f32 * 0.08 } else { 0.0 }).sum();
        let taux = (0.05 + attirance * 0.12) * (0.4 + parc.reputation) * (1.0 - parc.entree as f32 / 30.0).max(0.0);
        if self.visiteurs.len() < 200 && alea() < taux * dt {
            let argent = 20 + h(60) as i64;
            if argent > parc.entree {
                parc.argent += parc.entree;
                parc.recette_jour += parc.entree;
                parc.visiteurs_total += 1;
                let e = (0, PARC_H / 2);
                self.visiteurs.push(Visiteur {
                    p: Vec2::new(0.5, e.1 as f32 + 0.5),
                    vers: e,
                    de: e,
                    faim: alea() * 0.3,
                    soif: alea() * 0.3,
                    pipi: alea() * 0.2,
                    energie: 0.8 + alea() * 0.2,
                    bonheur: 0.7,
                    argent: argent - parc.entree,
                    courage: h(11) as u32,
                    dedans: None,
                    part: false,
                    faits: vec![],
                    couleur: Color32::from_rgb(80 + h(170) as u8, 80 + h(170) as u8, 80 + h(170) as u8),
                });
            }
        }
        let dist = &self.dist;
        for f in self.files.iter_mut() {
            *f = 0;
        }
        for v in self.visiteurs.iter() {
            if let Some((i, _)) = v.dedans {
                self.files[i] += 1;
            }
        }
        let mut partis = vec![];
        for (n, v) in self.visiteurs.iter_mut().enumerate() {
            if let Some((i, reste)) = &mut v.dedans {
                *reste -= dt;
                if *reste <= 0.0 {
                    let _ = i;
                    v.dedans = None;
                }
                continue;
            }
            v.faim += dt * 0.006;
            v.soif += dt * 0.008;
            v.pipi += dt * 0.005;
            v.energie -= dt * 0.0035;
            let (cx, cy) = (v.vers.0 as f32 + 0.5, v.vers.1 as f32 + 0.5);
            let cible = Vec2::new(cx, cy);
            let d = cible - v.p;
            if d.length() > 0.05 {
                v.p += d.normalized() * (1.6 * dt).min(d.length());
                continue;
            }
            let (x, y) = v.vers;
            if v.part && (x, y) == (0, PARC_H / 2) {
                partis.push(n);
                continue;
            }
            if !parc.marchable(x, y) {
                // l'allée a été démolie sous ses pieds : il s'en va
                partis.push(n);
                continue;
            }
            // saleté et décor
            let s = parc.salete[y * PARC_L + x] as f32;
            v.bonheur -= s * 0.002;
            if Parc::voisins(x, y).any(|(a, b)| matches!(parc.case(a, b), Case::Stand(k) if STANDS[k].4 == 3)) {
                v.bonheur += 0.01;
            }
            if v.faim > 0.8 || v.soif > 0.8 || v.pipi > 0.9 {
                v.bonheur -= 0.02;
            }
            v.bonheur = v.bonheur.clamp(0.0, 1.0);
            if !v.part && (v.energie <= 0.0 || v.bonheur < 0.15 || v.argent <= 1) {
                v.part = true;
            }
            // utiliser ce qui est autour
            if !v.part {
                let mut entre = None;
                for (a, b) in Parc::voisins(x, y) {
                    let i = b * PARC_L + a;
                    match parc.case(a, b) {
                        Case::Attraction(k) => {
                            let (_, _, _, ticket, places, duree, frisson) = ATTRACTIONS[k];
                            let envie = !v.faits.contains(&i) && frisson <= v.courage + 2 && v.argent >= ticket && self.files[i] < places && v.faim < 0.85;
                            if envie && alea() < 0.6 {
                                v.argent -= ticket;
                                parc.argent += ticket;
                                parc.recette_jour += ticket;
                                v.faits.push(i);
                                v.bonheur = (v.bonheur + 0.12 + frisson as f32 * 0.01).min(1.0);
                                v.energie -= 0.05;
                                if frisson >= 7 && v.faim > 0.5 {
                                    parc.salete[y * PARC_L + x] = parc.salete[y * PARC_L + x].saturating_add(3); // nausée…
                                }
                                self.files[i] += 1;
                                entre = Some((i, duree));
                                break;
                            }
                        }
                        Case::Stand(k) => {
                            let (_, _, _, prix, sorte) = STANDS[k];
                            let besoin = match sorte {
                                0 => v.faim > 0.45,
                                1 => v.soif > 0.45,
                                2 => v.pipi > 0.5,
                                _ => false,
                            };
                            if besoin && v.argent >= prix {
                                v.argent -= prix;
                                parc.argent += prix;
                                parc.recette_jour += prix;
                                match sorte {
                                    0 => v.faim = 0.0,
                                    1 => v.soif = 0.0,
                                    _ => v.pipi = 0.0,
                                }
                                if sorte < 2 && alea() < 0.35 {
                                    parc.salete[y * PARC_L + x] = parc.salete[y * PARC_L + x].saturating_add(1);
                                }
                                v.bonheur = (v.bonheur + 0.05).min(1.0);
                                entre = Some((i, 2.0));
                                break;
                            }
                        }
                        _ => {}
                    }
                }
                if entre.is_some() {
                    v.dedans = entre;
                    continue;
                }
            }
            // choisir la prochaine case
            let mut choix: Vec<(usize, usize)> = Parc::voisins(x, y).filter(|(a, b)| parc.marchable(*a, *b)).collect();
            if v.part {
                choix.sort_by_key(|(a, b)| dist[b * PARC_L + a]);
                choix.truncate(1);
            } else if choix.len() > 1 {
                choix.retain(|c| *c != v.de);
            }
            if let Some(c) = choix.get(h(choix.len())) {
                v.de = (x, y);
                v.vers = *c;
            }
        }
        for n in partis.iter().rev() {
            let v = self.visiteurs.remove(*n);
            parc.reputation = parc.reputation * 0.97 + v.bonheur * 0.03;
        }
        // nettoyage
        if parc.agents > 0 && alea() < parc.agents as f32 * 0.8 * dt {
            if let Some(i) = (0..parc.salete.len()).filter(|i| parc.salete[*i] > 0).max_by_key(|i| parc.salete[*i]) {
                parc.salete[i] -= 1;
            }
        }
        // fin de journée
        if self.horloge >= JOURNEE {
            self.horloge = 0.0;
            let e = parc.entretien();
            parc.argent -= e;
            parc.hier = format!("Jour {} : {} € de recettes, {} € d'entretien, réputation {:.0} %.", parc.jour, parc.recette_jour, e, parc.reputation * 100.0);
            parc.recette_jour = 0;
            parc.jour += 1;
            enregistrer("parc_attractions", &self.parc);
        }
    }
}

impl Outil for ParcAttractions {
    fn nom(&self) -> &'static str {
        "🎡 Parc d'attractions"
    }
    fn cat(&self) -> Cat {
        Cat::Fun
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        let dt = pas(&mut self.dernier);
        ui.ctx().request_repaint_after(Duration::from_millis(33));
        for _ in 0..self.vitesse {
            self.avancer(dt);
        }
        if self.sauve.elapsed() > Duration::from_secs(20) {
            self.sauve = Instant::now();
            enregistrer("parc_attractions", &self.parc);
        }
        ui.horizontal_wrapped(|ui| {
            let c = if self.parc.argent < 0 { ROUGE } else { OR };
            ui.label(RichText::new(format!("💶 {} €", self.parc.argent)).size(20.0).strong().color(c));
            ui.label(RichText::new(format!("Jour {} · {:.0} %", self.parc.jour, self.horloge / JOURNEE * 100.0)).size(15.0));
            ui.label(format!("· 👥 {} dans le parc · ⭐ réputation {:.0} %", self.visiteurs.len(), self.parc.reputation * 100.0));
            ui.separator();
            for (v, t) in [(0, "⏸"), (1, "▶"), (3, "⏩")] {
                ui.selectable_value(&mut self.vitesse, v, t);
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("Entrée :");
            ui.add(egui::DragValue::new(&mut self.parc.entree).range(0..=25).suffix(" €"));
            ui.label("Agents d'entretien :");
            ui.add(egui::DragValue::new(&mut self.parc.agents).range(0..=10));
            ui.weak(format!("(entretien par jour : {} €)", self.parc.entretien()));
            if ui.button("🗑 Recommencer le parc").clicked() {
                self.parc = Parc::default();
                self.visiteurs.clear();
                self.dist = self.parc.distances();
                enregistrer("parc_attractions", &self.parc);
            }
        });
        ui.horizontal_wrapped(|ui| {
            if ui.selectable_label(!self.demolir && self.outil == Some(Case::Allee), "🟫 Allée · 10 €").clicked() {
                self.outil = Some(Case::Allee);
                self.demolir = false;
            }
            for (k, (nom, em, prix, ticket, _, _, fr)) in ATTRACTIONS.iter().enumerate() {
                if ui.selectable_label(!self.demolir && self.outil == Some(Case::Attraction(k)), format!("{em} {nom} · {prix} €")).on_hover_text(format!("Ticket {ticket} € · frissons {fr}/10")).clicked() {
                    self.outil = Some(Case::Attraction(k));
                    self.demolir = false;
                }
            }
            for (k, (nom, em, prix, _, _)) in STANDS.iter().enumerate() {
                if ui.selectable_label(!self.demolir && self.outil == Some(Case::Stand(k)), format!("{em} {nom} · {prix} €")).clicked() {
                    self.outil = Some(Case::Stand(k));
                    self.demolir = false;
                }
            }
            if ui.selectable_label(self.demolir, "🧨 Démolir (rend la moitié)").clicked() {
                self.demolir = true;
            }
        });
        if !self.parc.hier.is_empty() {
            ui.weak(&self.parc.hier);
        }
        if !self.msg.is_empty() {
            ui.label(RichText::new(&self.msg).color(ROUGE));
        }
        let dispo = Vec2::new(ui.available_width(), (ui.available_height() - 6.0).max(240.0));
        let (r, p) = ui.allocate_painter(dispo, Sense::click_and_drag());
        let c = (dispo.x / PARC_L as f32).min(dispo.y / PARC_H as f32);
        let o = r.rect.center() - Vec2::new(PARC_L as f32, PARC_H as f32) * c / 2.0;
        let cell = |x: usize, y: usize| Rect::from_min_size(o + Vec2::new(x as f32, y as f32) * c, Vec2::splat(c));
        if r.clicked() || r.dragged() {
            if let Some(q) = r.interact_pointer_pos() {
                let (fx, fy) = ((q.x - o.x) / c, (q.y - o.y) / c);
                if fx >= 0.0 && fy >= 0.0 && (fx as usize) < PARC_L && (fy as usize) < PARC_H {
                    let (x, y) = (fx as usize, fy as usize);
                    let glisse_ok = r.clicked() || matches!(self.outil, Some(Case::Allee)) || self.demolir;
                    if glisse_ok {
                        self.msg.clear();
                        if self.demolir {
                            let a = self.parc.case(x, y);
                            if a != Case::Herbe && a != Case::Entree {
                                self.parc.argent += ParcAttractions::prix(a) / 2;
                                self.parc.cases[y * PARC_L + x] = Case::Herbe;
                                self.dist = self.parc.distances();
                            }
                        } else if let Some(o) = self.outil {
                            self.poser(x, y, o);
                        }
                    }
                }
            }
        }
        p.rect_filled(cell(0, 0).union(cell(PARC_L - 1, PARC_H - 1)), 4.0, Color32::from_rgb(100, 170, 90));
        for y in 0..PARC_H {
            for x in 0..PARC_L {
                let cr = cell(x, y);
                match self.parc.case(x, y) {
                    Case::Herbe => {
                        if (x * 7 + y * 13) % 5 == 0 {
                            p.circle_filled(cr.center() + Vec2::new(c * 0.2, -c * 0.1), 1.5, Color32::from_rgb(80, 150, 70));
                        }
                    }
                    Case::Allee => {
                        p.rect_filled(cr.shrink(0.5), 2.0, Color32::from_rgb(200, 185, 150));
                        let s = self.parc.salete[y * PARC_L + x];
                        for k in 0..s.min(6) {
                            p.circle_filled(cr.min + Vec2::new(c * (0.2 + 0.13 * k as f32), c * (0.3 + 0.07 * (k % 3) as f32)), 1.6, Color32::from_rgb(110, 90, 60));
                        }
                    }
                    Case::Entree => {
                        p.rect_filled(cr.shrink(0.5), 2.0, Color32::from_rgb(230, 90, 90));
                        p.text(cr.center(), Align2::CENTER_CENTER, "🎟", FontId::proportional(c * 0.7), Color32::WHITE);
                    }
                    Case::Attraction(k) | Case::Stand(k) => {
                        let attr = matches!(self.parc.case(x, y), Case::Attraction(_));
                        let em = if attr { ATTRACTIONS[k].1 } else { STANDS[k].1 };
                        let deco = !attr && STANDS[k].4 == 3;
                        if !deco {
                            p.rect_filled(cr.shrink(1.0), 4.0, Color32::from_rgb(240, 225, 200));
                        }
                        p.text(cr.center(), Align2::CENTER_CENTER, em, FontId::proportional(c * 0.75), Color32::WHITE);
                        if !deco && !self.parc.relie(x, y, &self.dist) {
                            p.text(cr.right_top(), Align2::RIGHT_TOP, "⚠", FontId::proportional(c * 0.4), ROUGE);
                        }
                        let n = self.files[y * PARC_L + x];
                        if n > 0 {
                            p.text(cr.left_bottom(), Align2::LEFT_BOTTOM, n.to_string(), FontId::proportional(c * 0.35), Color32::BLACK);
                        }
                    }
                }
            }
        }
        for v in &self.visiteurs {
            if v.dedans.is_some() {
                continue;
            }
            let q = o + v.p * c;
            p.circle_filled(q, (c * 0.14).max(2.0), v.couleur);
            if v.bonheur < 0.3 {
                p.circle_filled(q - Vec2::new(0.0, c * 0.22), 1.5, ROUGE);
            }
        }
        if let Some(q) = r.hover_pos() {
            let (fx, fy) = ((q.x - o.x) / c, (q.y - o.y) / c);
            if fx >= 0.0 && fy >= 0.0 && (fx as usize) < PARC_L && (fy as usize) < PARC_H {
                p.rect_stroke(cell(fx as usize, fy as usize), 2.0, Stroke::new(2.0f32, Color32::WHITE), egui::StrokeKind::Inside);
            }
        }
        if self.parc.cases.iter().all(|c| !matches!(c, Case::Attraction(_))) {
            p.text(r.rect.center(), Align2::CENTER_CENTER, "Trace des allées depuis l'entrée 🎟 et pose une première attraction à côté !", FontId::proportional(18.0), Color32::WHITE);
        }
    }
}

// ===================================================================================================
// 🐠 Aquarium
// ===================================================================================================

/// (nom, couleur, taille, prix, prix de revente adulte, mange les restes)
pub const ESPECES: [(&str, (u8, u8, u8), f32, u32, u32, bool); 8] = [
    ("Guppy", (255, 140, 60), 0.6, 5, 4, false),
    ("Néon", (60, 160, 255), 0.5, 6, 4, false),
    ("Poisson rouge", (255, 120, 20), 0.9, 8, 6, false),
    ("Platy", (250, 210, 60), 0.7, 8, 6, false),
    ("Combattant", (200, 40, 90), 0.9, 15, 10, false),
    ("Scalaire", (230, 230, 200), 1.1, 20, 15, false),
    ("Poisson-clown", (255, 110, 30), 0.8, 25, 18, false),
    ("Corydoras", (170, 150, 120), 0.7, 12, 8, true),
];
/// (nom, prix)
pub const DECORS: [(&str, u32); 4] = [("Plante", 10), ("Château", 30), ("Coffre au trésor", 25), ("Filtre amélioré", 60)];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Poisson {
    pub espece: usize,
    pub nom: String,
    pub age: f64,
    pub faim: f32,
    pub sante: f32,
    pub femelle: bool,
}

impl Default for Poisson {
    fn default() -> Self {
        Poisson { espece: 0, nom: String::new(), age: 0.0, faim: 0.2, sante: 1.0, femelle: false }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Bac {
    pub poissons: Vec<Poisson>,
    pub sale: f32,
    pub pieces: u32,
    pub plantes: u32,
    pub chateau: bool,
    pub coffre: bool,
    pub filtre: bool,
    pub vu: f64,
    pub gain: f64,
    pub souvenirs: Vec<String>,
    pub naissances: u32,
}

impl Default for Bac {
    fn default() -> Self {
        Bac {
            poissons: vec![
                Poisson { espece: 0, nom: "Bulle".into(), age: 3600.0 * 30.0, femelle: false, ..Default::default() },
                Poisson { espece: 0, nom: "Perle".into(), age: 3600.0 * 30.0, femelle: true, ..Default::default() },
            ],
            sale: 0.1,
            pieces: 30,
            plantes: 1,
            chateau: false,
            coffre: false,
            filtre: false,
            vu: maintenant(),
            gain: 0.0,
            souvenirs: vec![],
            naissances: 0,
        }
    }
}

const NOMS: [&str; 24] = ["Bulle", "Perle", "Nemo", "Flocon", "Caramel", "Éclair", "Pépite", "Plouf", "Saphir", "Mango", "Coco", "Zébulon", "Rubis", "Biscotte", "Tic", "Tac", "Paprika", "Nuage", "Sushi", "Olive", "Praline", "Galet", "Corail", "Tornade"];

impl Bac {
    pub fn adulte(p: &Poisson) -> bool {
        p.age > 3600.0 * 24.0
    }

    /// Fait passer `dt` secondes de vraie vie dans l'aquarium.
    pub fn vivre(&mut self, mut dt: f64) {
        while dt > 0.0 {
            let d = dt.min(60.0);
            dt -= d;
            let n = self.poissons.len() as f32;
            let nettoyeurs = self.poissons.iter().filter(|p| ESPECES[p.espece].5).count() as f32;
            // l'eau se salit en ~2 jours avec 6 poissons, moins avec des plantes et un bon filtre
            let vitesse = n * 0.0000016 / (1.0 + self.plantes as f32 * 0.15 + nettoyeurs * 0.3) * if self.filtre { 0.5 } else { 1.0 };
            self.sale = (self.sale + vitesse * d as f32).min(1.0);
            for p in self.poissons.iter_mut() {
                p.age += d;
                p.faim = (p.faim + d as f32 / (3600.0 * 10.0)).min(1.0);
                let mal = (p.faim > 0.85) as u8 as f32 + (self.sale > 0.7) as u8 as f32;
                if mal > 0.0 {
                    p.sante -= mal * d as f32 / (3600.0 * 8.0);
                } else {
                    p.sante = (p.sante + d as f32 / (3600.0 * 4.0)).min(1.0);
                }
            }
            let morts: Vec<usize> = (0..self.poissons.len()).filter(|k| self.poissons[*k].sante <= 0.0).collect();
            for k in morts.iter().rev() {
                let p = self.poissons.remove(*k);
                self.souvenirs.push(format!("{} ({})", p.nom, ESPECES[p.espece].0));
            }
            // revenus : chaque poisson heureux rapporte un peu
            let heureux = self.poissons.iter().filter(|p| p.sante > 0.7 && p.faim < 0.6).count() as f64;
            self.gain += heureux * d / 900.0 * (1.0 + (self.chateau as u8 + self.coffre as u8) as f64 * 0.1);
            if self.gain >= 1.0 {
                self.pieces += self.gain as u32;
                self.gain -= self.gain.floor();
            }
            // naissances
            if self.poissons.len() < 30 && self.sale < 0.5 {
                for e in 0..ESPECES.len() {
                    let ok = |f: bool| self.poissons.iter().any(|p| p.espece == e && p.femelle == f && Bac::adulte(p) && p.faim < 0.5 && p.sante > 0.8);
                    if ok(true) && ok(false) && alea() < (d / (3600.0 * 12.0)) as f32 {
                        let nom = NOMS[h(NOMS.len())].to_string();
                        self.poissons.push(Poisson { espece: e, nom, age: 0.0, faim: 0.3, sante: 1.0, femelle: alea() < 0.5 });
                        self.naissances += 1;
                    }
                }
            }
        }
    }
}

#[derive(Clone, Debug)]
struct Nageur {
    p: Vec2,
    v: Vec2,
    cible: Vec2,
}

pub struct Aquarium {
    pub bac: Bac,
    nageurs: Vec<Nageur>,
    miettes: Vec<Vec2>,
    bulles: Vec<Vec2>,
    vu: Instant,
    dernier: Instant,
    temps: f32,
    msg: String,
    absence: Option<String>,
}

impl Aquarium {
    pub fn new() -> Self {
        let mut bac: Bac = charger("aquarium");
        if bac.vu == 0.0 {
            bac = Bac::default();
        }
        let absent = (maintenant() - bac.vu).clamp(0.0, 3600.0 * 24.0 * 5.0);
        let avant = (bac.poissons.len(), bac.naissances, bac.souvenirs.len());
        bac.vivre(absent);
        bac.vu = maintenant();
        let absence = (absent > 3600.0).then(|| {
            let mut m = format!("Pendant ton absence ({:.0} h) : ", absent / 3600.0);
            let nes = bac.naissances - avant.1;
            let morts = bac.souvenirs.len() - avant.2;
            if nes > 0 {
                m.push_str(&format!("{nes} bébé(s) est/sont né(s) ! "));
            }
            if morts > 0 {
                m.push_str(&format!("{morts} poisson(s) n'a/ont pas survécu. "));
            }
            if nes == 0 && morts == 0 {
                m.push_str("tout le monde va bien. ");
            }
            let _ = avant.0;
            m
        });
        Aquarium { bac, nageurs: vec![], miettes: vec![], bulles: vec![], vu: Instant::now(), dernier: Instant::now(), temps: 0.0, msg: String::new(), absence }
    }

    fn sauver(&mut self) {
        self.bac.vu = maintenant();
        enregistrer("aquarium", &self.bac);
    }
}

impl Outil for Aquarium {
    fn nom(&self) -> &'static str {
        "🐠 Aquarium"
    }
    fn cat(&self) -> Cat {
        Cat::Fun
    }
    fn resume(&self) -> Option<String> {
        let faim = self.bac.poissons.iter().filter(|p| p.faim > 0.7).count();
        if faim > 0 {
            Some(format!("{faim} poisson(s) ont faim dans l'aquarium"))
        } else if self.bac.sale > 0.6 {
            Some("L'eau de l'aquarium est sale".into())
        } else {
            None
        }
    }
    fn tic(&mut self, _ctx: &egui::Context) {
        if self.vu.elapsed() > Duration::from_secs(10) {
            let d = self.vu.elapsed().as_secs_f64();
            self.vu = Instant::now();
            self.bac.vivre(d);
            self.sauver();
        }
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        let dt = pas(&mut self.dernier);
        self.temps += dt;
        ui.ctx().request_repaint_after(Duration::from_millis(33));
        let mut change = false;
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(format!("🪙 {}", self.bac.pieces)).size(20.0).strong().color(OR));
            ui.label(format!("· {} poisson(s) · {} naissance(s)", self.bac.poissons.len(), self.bac.naissances));
            jauge(ui, "Eau propre", 1.0 - self.bac.sale, Color32::from_rgb(90, 170, 240));
            if ui.add_enabled(self.bac.pieces >= 2, egui::Button::new("🪣 Changer l'eau (2 🪙)")).clicked() {
                self.bac.pieces -= 2;
                self.bac.sale = 0.0;
                change = true;
            }
        });
        if let Some(a) = &self.absence {
            ui.label(RichText::new(a).color(OR));
        }
        ui.weak("Clique dans l'eau pour donner à manger. Les poissons bien nourris dans une eau propre rapportent des pièces et font des bébés. Le temps passe même quand Outils est fermé.");
        ui.horizontal_wrapped(|ui| {
            ui.label("Acheter :");
            for (k, (nom, _, _, prix, _, _)) in ESPECES.iter().enumerate() {
                if ui.add_enabled(self.bac.pieces >= *prix && self.bac.poissons.len() < 30, egui::Button::new(format!("{nom} · {prix} 🪙"))).clicked() {
                    self.bac.pieces -= prix;
                    let nom = NOMS[h(NOMS.len())].to_string();
                    self.bac.poissons.push(Poisson { espece: k, nom: nom.clone(), age: 3600.0 * 20.0, faim: 0.3, sante: 1.0, femelle: alea() < 0.5 });
                    self.msg = format!("Bienvenue à {nom} !");
                    change = true;
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("Décor :");
            for (k, (nom, prix)) in DECORS.iter().enumerate() {
                let deja = match k {
                    0 => self.bac.plantes >= 8,
                    1 => self.bac.chateau,
                    2 => self.bac.coffre,
                    _ => self.bac.filtre,
                };
                let txt = if k == 0 { format!("🌿 {nom} ({}/8) · {prix} 🪙", self.bac.plantes) } else { format!("{nom} · {prix} 🪙") };
                if ui.add_enabled(!deja && self.bac.pieces >= *prix, egui::Button::new(txt)).clicked() {
                    self.bac.pieces -= prix;
                    match k {
                        0 => self.bac.plantes += 1,
                        1 => self.bac.chateau = true,
                        2 => self.bac.coffre = true,
                        _ => self.bac.filtre = true,
                    }
                    change = true;
                }
            }
        });
        if !self.msg.is_empty() {
            ui.label(RichText::new(&self.msg).color(VERT));
        }
        let dispo = Vec2::new(ui.available_width(), (ui.available_height() - 110.0).max(240.0));
        let (r, p) = ui.allocate_painter(dispo, Sense::click());
        let rect = r.rect;
        let sable = rect.bottom() - rect.height() * 0.12;
        // eau
        let propre = Color32::from_rgb(40, 110, 180);
        let trouble = Color32::from_rgb(90, 120, 70);
        let eau = propre.lerp_to_gamma(trouble, self.bac.sale);
        p.rect_filled(rect, 8.0, eau);
        for k in 0..6 {
            let x = rect.left() + rect.width() * (k as f32 / 6.0 + 0.05 * (self.temps * 0.3 + k as f32).sin());
            p.add(Shape::convex_polygon(vec![Pos2::new(x, rect.top()), Pos2::new(x + 40.0, rect.top()), Pos2::new(x + 90.0, sable), Pos2::new(x + 60.0, sable)], Color32::from_white_alpha(8), Stroke::NONE));
        }
        p.rect_filled(Rect::from_min_max(Pos2::new(rect.left(), sable), rect.max), 8.0, Color32::from_rgb(220, 195, 140));
        for k in 0..40 {
            let x = rect.left() + (k as f32 * 97.0) % rect.width();
            p.circle_filled(Pos2::new(x, sable + 6.0 + (k % 5) as f32 * 5.0), 2.0, Color32::from_rgb(190, 165, 115));
        }
        // décor
        if self.bac.chateau {
            let b = Pos2::new(rect.left() + rect.width() * 0.75, sable + 4.0);
            p.rect_filled(Rect::from_min_max(b - Vec2::new(40.0, 70.0), b + Vec2::new(40.0, 0.0)), 2.0, Color32::from_rgb(150, 140, 130));
            for t in [-40.0, 20.0] {
                p.rect_filled(Rect::from_min_size(b + Vec2::new(t, -100.0), Vec2::new(20.0, 100.0)), 2.0, Color32::from_rgb(130, 120, 110));
            }
            p.rect_filled(Rect::from_min_max(b - Vec2::new(10.0, 30.0), b + Vec2::new(10.0, 0.0)), 8.0, Color32::from_rgb(40, 40, 50));
        }
        if self.bac.coffre {
            let b = Pos2::new(rect.left() + rect.width() * 0.3, sable + 2.0);
            p.rect_filled(Rect::from_min_max(b - Vec2::new(28.0, 24.0), b + Vec2::new(28.0, 0.0)), 3.0, Color32::from_rgb(130, 80, 40));
            p.rect_filled(Rect::from_min_max(b - Vec2::new(28.0, 34.0), b + Vec2::new(28.0, -22.0)), 6.0, Color32::from_rgb(150, 95, 50));
            p.circle_filled(b - Vec2::new(0.0, 20.0), 4.0, OR);
            if (self.temps * 0.5).sin() > 0.9 {
                self.bulles.push(Vec2::new(b.x - rect.left(), b.y - 30.0 - rect.top()));
            }
        }
        for k in 0..self.bac.plantes {
            let x = rect.left() + rect.width() * (0.06 + 0.12 * k as f32);
            let haut = 60.0 + (k * 23 % 50) as f32;
            for f in 0..3 {
                let mut pts = vec![];
                for s in 0..=8 {
                    let t = s as f32 / 8.0;
                    pts.push(Pos2::new(x + f as f32 * 6.0 + (self.temps * 1.2 + t * 3.0 + k as f32).sin() * 6.0 * t, sable + 6.0 - haut * t));
                }
                p.add(Shape::line(pts, Stroke::new(4.0f32, Color32::from_rgb(50, 150 + (f * 20) as u8, 70))));
            }
        }
        // bulles du filtre
        if alea() < dt * if self.bac.filtre { 8.0 } else { 3.0 } {
            self.bulles.push(Vec2::new(rect.width() - 20.0 + alea() * 8.0, rect.height() * 0.88));
        }
        for b in self.bulles.iter_mut() {
            b.y -= dt * 60.0;
            b.x += (self.temps * 3.0 + b.y * 0.05).sin() * 0.3;
        }
        self.bulles.retain(|b| b.y > 0.0);
        for b in &self.bulles {
            p.circle_stroke(rect.min + *b, 3.0, Stroke::new(1.0f32, Color32::from_white_alpha(150)));
        }
        // nourriture
        if let Some(q) = r.interact_pointer_pos().filter(|_| r.clicked()) {
            for _ in 0..4 {
                self.miettes.push(q - rect.min + Vec2::new(alea() * 20.0 - 10.0, alea() * 6.0));
            }
        }
        let fond = sable - rect.top();
        for m in self.miettes.iter_mut() {
            if m.y < fond {
                m.y += dt * 25.0;
            }
        }
        // nageurs : un par poisson
        while self.nageurs.len() < self.bac.poissons.len() {
            let q = Vec2::new(alea() * rect.width(), alea() * fond * 0.8 + 20.0);
            self.nageurs.push(Nageur { p: q, v: Vec2::ZERO, cible: q });
        }
        self.nageurs.truncate(self.bac.poissons.len());
        let mut survol = None;
        let mut mange = vec![];
        for (k, (n, f)) in self.nageurs.iter_mut().zip(self.bac.poissons.iter_mut()).enumerate() {
            let (_, coul, taille, _, _, fond_mange) = ESPECES[f.espece];
            let echelle = taille * (0.45 + 0.55 * ((f.age / (3600.0 * 24.0)) as f32).min(1.0)) * 42.0;
            // vers la miette la plus proche si faim
            let proche = self.miettes.iter().enumerate().filter(|(_, m)| !fond_mange || m.y >= fond - 2.0 || true).min_by(|a, b| (*a.1 - n.p).length().total_cmp(&(*b.1 - n.p).length())).map(|(i, m)| (i, *m));
            if let (Some((i, m)), true) = (proche, f.faim > 0.05) {
                n.cible = m;
                if (m - n.p).length() < echelle * 0.6 {
                    mange.push(i);
                    f.faim = (f.faim - 0.15).max(0.0);
                }
            } else if (n.cible - n.p).length() < 10.0 || alea() < dt * 0.2 {
                let bas = if fond_mange { fond * 0.75 } else { 20.0 };
                n.cible = Vec2::new(30.0 + alea() * (rect.width() - 60.0), bas + alea() * (fond - bas - 20.0).max(10.0));
            }
            let vmax = if f.faim > 0.05 && proche.is_some() { 90.0 } else { 35.0 } * (0.5 + f.sante * 0.5);
            let voulu = (n.cible - n.p).normalized() * vmax;
            n.v += (voulu - n.v) * (dt * 1.5).min(1.0);
            n.p += n.v * dt;
            n.p.x = n.p.x.clamp(10.0, rect.width() - 10.0);
            n.p.y = n.p.y.clamp(10.0, fond - 5.0);
            // dessin
            let c = rect.min + n.p;
            let sens = if n.v.x >= 0.0 { 1.0 } else { -1.0 };
            let base = Color32::from_rgb(coul.0, coul.1, coul.2);
            let couleur = if f.sante < 0.4 { base.lerp_to_gamma(Color32::GRAY, 0.6) } else { base };
            let bat = (self.temps * 8.0 + k as f32).sin() * 0.25;
            let queue = c - Vec2::new(sens * echelle * 0.55, 0.0);
            p.add(Shape::convex_polygon(vec![queue, queue - Vec2::new(sens * echelle * 0.45, echelle * (0.35 + bat)), queue - Vec2::new(sens * echelle * 0.45, -echelle * (0.35 - bat))], couleur, Stroke::NONE));
            let corps: Vec<Pos2> = (0..16).map(|i| {
                let a = i as f32 / 16.0 * TAU;
                c + Vec2::new(a.cos() * echelle * 0.6, a.sin() * echelle * if f.espece == 5 { 0.55 } else { 0.32 })
            }).collect();
            p.add(Shape::convex_polygon(corps, couleur, Stroke::NONE));
            if f.espece == 6 {
                for b in [-0.15, 0.2] {
                    p.line_segment([c + Vec2::new(b * echelle, -echelle * 0.3), c + Vec2::new(b * echelle, echelle * 0.3)], Stroke::new(echelle * 0.12, Color32::WHITE));
                }
            }
            p.circle_filled(c + Vec2::new(sens * echelle * 0.32, -echelle * 0.06), (echelle * 0.08).max(1.5), Color32::BLACK);
            if r.hover_pos().map_or(false, |h| (h - c).length() < echelle * 0.7) {
                survol = Some(k);
            }
        }
        mange.sort_unstable();
        mange.dedup();
        for i in mange.iter().rev() {
            if *i < self.miettes.len() {
                self.miettes.remove(*i);
            }
        }
        // les restes au fond salissent l'eau
        let au_fond = self.miettes.iter().filter(|m| m.y >= fond - 1.0).count();
        if au_fond > 12 {
            self.miettes.retain(|m| m.y < fond - 1.0);
            self.bac.sale = (self.bac.sale + 0.03).min(1.0);
        }
        for m in &self.miettes {
            p.circle_filled(rect.min + *m, 2.0, Color32::from_rgb(200, 150, 80));
        }
        if let Some(k) = survol {
            let f = &self.bac.poissons[k];
            let c = rect.min + self.nageurs[k].p;
            let txt = format!("{} {} · {} · {}\nfaim {:.0} % · santé {:.0} %", f.nom, if f.femelle { "♀" } else { "♂" }, ESPECES[f.espece].0, if Bac::adulte(f) { "adulte" } else { "bébé" }, f.faim * 100.0, f.sante * 100.0);
            p.text(c - Vec2::new(0.0, 26.0), Align2::CENTER_BOTTOM, txt, FontId::proportional(13.0), Color32::WHITE);
        }
        // liste des poissons
        egui::ScrollArea::horizontal().max_height(90.0).show(ui, |ui| {
            ui.horizontal(|ui| {
                let mut vendre = None;
                for (k, f) in self.bac.poissons.iter().enumerate() {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(format!("{} {}", f.nom, if f.femelle { "♀" } else { "♂" })).strong());
                        ui.weak(ESPECES[f.espece].0);
                        let (_, _, _, _, revente, _) = ESPECES[f.espece];
                        if Bac::adulte(f) && ui.small_button(format!("Vendre {revente} 🪙")).clicked() {
                            vendre = Some(k);
                        }
                    });
                    ui.separator();
                }
                if let Some(k) = vendre {
                    let f = self.bac.poissons.remove(k);
                    self.bac.pieces += ESPECES[f.espece].4;
                    self.msg = format!("{} est parti dans un autre aquarium.", f.nom);
                    change = true;
                }
            });
        });
        if change {
            self.sauver();
        }
    }
}

// ===================================================================================================
// 🏝 Survie sur une île
// ===================================================================================================

pub const ILE_L: usize = 64;
pub const ILE_H: usize = 48;
/// Durée d'une journée (jour + nuit) en secondes.
pub const JOUR: f32 = 240.0;

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Sol {
    #[default]
    Mer,
    Lagon,
    Sable,
    Herbe,
    Arbre,
    Palmier,
    Rocher,
    Buisson,
    BuissonVide,
    Source,
    Souche,
    Feu,
    FeuEteint,
    Cabane,
    Collecteur,
    Radeau,
}

impl Sol {
    pub fn bloque(self) -> bool {
        matches!(self, Sol::Mer | Sol::Lagon | Sol::Arbre | Sol::Palmier | Sol::Rocher | Sol::Buisson | Sol::BuissonVide | Sol::Source | Sol::Feu | Sol::FeuEteint | Sol::Collecteur | Sol::Radeau)
    }
}

/// (nom, bois, pierre, fibres, noix de coco)
pub const RECETTES: [(&str, u32, u32, u32, u32); 7] = [
    ("🪓 Hache", 3, 2, 0, 0),
    ("🔱 Lance", 4, 1, 1, 0),
    ("🥥 Gourde", 0, 0, 1, 2),
    ("🔥 Feu de camp", 5, 3, 0, 0),
    ("🌧 Collecteur de pluie", 6, 0, 4, 0),
    ("🛖 Cabane", 20, 4, 10, 0),
    ("⛵ Radeau", 40, 0, 20, 0),
];

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Ile {
    pub carte: Vec<Sol>,
    /// pour les souches, buissons vides et feux : heure (en jours) où ça repousse ou s'éteint
    pub minuteurs: Vec<(usize, f32)>,
    pub x: f32,
    pub y: f32,
    pub temps: f32,
    pub faim: f32,
    pub soif: f32,
    pub energie: f32,
    pub sante: f32,
    pub bois: u32,
    pub pierre: u32,
    pub fibres: u32,
    pub baies: u32,
    pub coco: u32,
    pub poisson: u32,
    pub grille: u32,
    pub gourde: u32,
    pub hache: bool,
    pub lance: bool,
    pub a_gourde: bool,
    pub pluie: f32,
    pub collecteur_eau: u32,
    pub fini: Option<String>,
    pub record: u32,
}

impl Default for Ile {
    fn default() -> Self {
        Ile::generer(0)
    }
}

impl Ile {
    pub fn generer(record: u32) -> Self {
        let mut carte = vec![Sol::Mer; ILE_L * ILE_H];
        let ph: Vec<f32> = (0..6).map(|_| alea() * TAU).collect();
        for y in 0..ILE_H {
            for x in 0..ILE_L {
                let (u, v) = ((x as f32 - ILE_L as f32 / 2.0) / (ILE_L as f32 / 2.0), (y as f32 - ILE_H as f32 / 2.0) / (ILE_H as f32 / 2.0));
                let d = (u * u + v * v).sqrt();
                let bruit = 0.12 * (u * 5.0 + ph[0]).sin() * (v * 4.0 + ph[1]).cos() + 0.07 * (u * 11.0 + ph[2]).sin() + 0.06 * (v * 9.0 + ph[3]).cos();
                let a = 1.0 - d + bruit;
                let foret = (u * 7.0 + ph[4]).sin() * (v * 6.0 + ph[5]).cos();
                carte[y * ILE_L + x] = if a < 0.12 {
                    Sol::Mer
                } else if a < 0.2 {
                    Sol::Lagon
                } else if a < 0.3 {
                    if alea() < 0.06 { Sol::Palmier } else { Sol::Sable }
                } else if a > 0.85 && alea() < 0.3 {
                    Sol::Rocher
                } else if foret > 0.25 && alea() < 0.6 {
                    Sol::Arbre
                } else if alea() < 0.06 {
                    Sol::Buisson
                } else if alea() < 0.015 {
                    Sol::Rocher
                } else {
                    Sol::Herbe
                };
            }
        }
        // sources d'eau douce
        let herbes: Vec<usize> = (0..carte.len()).filter(|i| carte[*i] == Sol::Herbe).collect();
        for _ in 0..3 {
            if let Some(i) = herbes.get(h(herbes.len())) {
                carte[*i] = Sol::Source;
            }
        }
        // départ : la case libre la plus proche du centre
        let c = (ILE_L / 2, ILE_H / 2);
        let depart = (0..carte.len()).filter(|i| matches!(carte[*i], Sol::Herbe | Sol::Sable)).min_by_key(|i| {
            let (x, y) = (i % ILE_L, i / ILE_L);
            (x as i32 - c.0 as i32).pow(2) + (y as i32 - c.1 as i32).pow(2)
        }).unwrap_or(c.1 * ILE_L + c.0);
        Ile { carte, minuteurs: vec![], x: (depart % ILE_L) as f32 + 0.5, y: (depart / ILE_L) as f32 + 0.5, temps: 0.25, faim: 1.0, soif: 1.0, energie: 1.0, sante: 1.0, bois: 0, pierre: 0, fibres: 0, baies: 0, coco: 0, poisson: 0, grille: 0, gourde: 0, hache: false, lance: false, a_gourde: false, pluie: 0.0, collecteur_eau: 0, fini: None, record }
    }

    pub fn sol(&self, x: i32, y: i32) -> Sol {
        if x < 0 || y < 0 || x as usize >= ILE_L || y as usize >= ILE_H {
            Sol::Mer
        } else {
            self.carte[y as usize * ILE_L + x as usize]
        }
    }

    fn poser(&mut self, x: i32, y: i32, s: Sol) {
        if x >= 0 && y >= 0 && (x as usize) < ILE_L && (y as usize) < ILE_H {
            self.carte[y as usize * ILE_L + x as usize] = s;
        }
    }

    pub fn jour(&self) -> u32 {
        self.temps as u32 + 1
    }

    /// 0 = plein jour, 1 = nuit noire.
    pub fn nuit(&self) -> f32 {
        let t = self.temps.fract();
        // jour de 0.2 à 0.75, nuit de 0.8 à 0.15
        let n = ((t - 0.475).abs() - 0.28) / 0.06;
        n.clamp(0.0, 1.0)
    }

    pub fn pres_du_feu(&self) -> bool {
        let (px, py) = (self.x as i32, self.y as i32);
        (-3..=3).any(|dx| (-3..=3).any(|dy| self.sol(px + dx, py + dy) == Sol::Feu))
    }

    pub fn peut(&self, k: usize) -> bool {
        let (_, b, p, f, c) = RECETTES[k];
        let deja = match k {
            0 => self.hache,
            1 => self.lance,
            2 => self.a_gourde,
            _ => false,
        };
        !deja && self.bois >= b && self.pierre >= p && self.fibres >= f && self.coco >= c
    }

    /// Le temps passe : besoins, santé, minuteurs, pluie.
    pub fn vivre(&mut self, dt: f32) {
        if self.fini.is_some() {
            return;
        }
        let jours = dt / JOUR;
        self.temps += jours;
        self.faim -= jours / 1.6;
        self.soif -= jours / 1.0;
        self.energie -= jours / 1.3;
        let froid = self.nuit() > 0.5 && !self.pres_du_feu() && self.sol(self.x as i32, self.y as i32) != Sol::Cabane;
        let mal = (self.faim <= 0.0) as u8 + (self.soif <= 0.0) as u8 + froid as u8 + (self.energie <= 0.0) as u8;
        if mal > 0 {
            self.sante -= mal as f32 * jours * 1.2;
        } else if self.faim > 0.4 && self.soif > 0.4 {
            self.sante = (self.sante + jours * 0.8).min(1.0);
        }
        self.faim = self.faim.clamp(0.0, 1.0);
        self.soif = self.soif.clamp(0.0, 1.0);
        self.energie = self.energie.clamp(0.0, 1.0);
        // pluie de temps en temps
        if self.pluie > 0.0 {
            self.pluie -= jours;
            if alea() < jours * 20.0 {
                self.collecteur_eau = (self.collecteur_eau + self.carte.iter().filter(|s| **s == Sol::Collecteur).count() as u32).min(10);
            }
        } else if alea() < jours * 1.5 {
            self.pluie = 0.08 + alea() * 0.1;
        }
        // repousse et feux
        let t = self.temps;
        let mut garde = vec![];
        for (i, fin) in std::mem::take(&mut self.minuteurs) {
            if t >= fin {
                self.carte[i] = match self.carte[i] {
                    Sol::Souche => Sol::Arbre,
                    Sol::BuissonVide => Sol::Buisson,
                    Sol::Feu => Sol::FeuEteint,
                    s => s,
                };
            } else {
                garde.push((i, fin));
            }
        }
        self.minuteurs = garde;
        if self.sante <= 0.0 {
            self.sante = 0.0;
            let j = self.jour();
            self.record = self.record.max(j - 1);
            self.fini = Some(format!("Tu n'as pas survécu… {} jour(s) sur l'île.", j - 1));
        }
    }

    /// Récolter ou utiliser la case (x, y) : renvoie un petit message.
    pub fn agir(&mut self, x: i32, y: i32) -> Option<String> {
        let i = y as usize * ILE_L + x as usize;
        let s = self.sol(x, y);
        let t = self.temps;
        self.energie -= 0.004;
        match s {
            Sol::Arbre => {
                let n = if self.hache { 3 } else { 1 };
                self.bois += n;
                if alea() < 0.4 {
                    self.fibres += 1;
                }
                if self.hache || alea() < 0.25 {
                    self.poser(x, y, Sol::Souche);
                    self.minuteurs.push((i, t + 2.0));
                }
                Some(format!("+{n} bois"))
            }
            Sol::Palmier => {
                self.coco += 1;
                if alea() < 0.5 {
                    self.fibres += 1;
                }
                if alea() < 0.3 {
                    self.bois += 1;
                }
                Some("+1 noix de coco".into())
            }
            Sol::Rocher => {
                self.pierre += 1;
                Some("+1 pierre".into())
            }
            Sol::Buisson => {
                self.baies += 2 + h(3) as u32;
                self.fibres += 1;
                self.poser(x, y, Sol::BuissonVide);
                self.minuteurs.push((i, t + 1.0));
                Some("Des baies et des fibres !".into())
            }
            Sol::Herbe => {
                if alea() < 0.3 {
                    self.fibres += 1;
                    Some("+1 fibre".into())
                } else {
                    None
                }
            }
            Sol::Source => {
                self.soif = 1.0;
                if self.a_gourde {
                    self.gourde = 3;
                }
                Some(if self.a_gourde { "Tu bois et remplis ta gourde." } else { "Tu bois à la source." }.into())
            }
            Sol::Collecteur => {
                if self.collecteur_eau > 0 {
                    self.collecteur_eau -= 1;
                    self.soif = (self.soif + 0.5).min(1.0);
                    Some("Tu bois l'eau de pluie.".into())
                } else {
                    Some("Le collecteur est vide : attends la pluie.".into())
                }
            }
            Sol::Lagon | Sol::Mer => {
                if self.lance {
                    if alea() < 0.35 {
                        self.poisson += 1;
                        Some("🐟 Un poisson !".into())
                    } else {
                        Some("Raté, le poisson a filé.".into())
                    }
                } else {
                    Some("Il te faudrait une lance pour pêcher.".into())
                }
            }
            Sol::Sable => {
                if alea() < 0.15 {
                    self.pierre += 1;
                    Some("Un galet : +1 pierre".into())
                } else {
                    None
                }
            }
            Sol::Feu | Sol::FeuEteint => {
                if self.poisson > 0 && s == Sol::Feu {
                    self.poisson -= 1;
                    self.grille += 1;
                    Some("Poisson grillé !".into())
                } else if self.bois >= 2 {
                    self.bois -= 2;
                    self.poser(x, y, Sol::Feu);
                    self.minuteurs.retain(|m| m.0 != i);
                    self.minuteurs.push((i, t + 1.0));
                    Some("Tu ravives le feu (2 bois).".into())
                } else {
                    Some("Il faut 2 bois pour le feu.".into())
                }
            }
            Sol::Radeau => {
                let j = self.jour();
                self.record = self.record.max(j);
                self.fini = Some(format!("⛵ Tu quittes l'île au jour {j}. Bravo, tu es sauvé !"));
                None
            }
            _ => None,
        }
    }

    pub fn fabriquer(&mut self, k: usize, devant: (i32, i32)) -> Result<String, String> {
        if !self.peut(k) {
            return Err("Il te manque des matériaux.".into());
        }
        let place = match k {
            3 | 4 | 5 => {
                let s = self.sol(devant.0, devant.1);
                if !matches!(s, Sol::Herbe | Sol::Sable) {
                    return Err("Mets-toi face à une case d'herbe ou de sable libre.".into());
                }
                true
            }
            6 => {
                let s = self.sol(devant.0, devant.1);
                if s != Sol::Lagon {
                    return Err("Le radeau se construit face à l'eau peu profonde (lagon).".into());
                }
                true
            }
            _ => false,
        };
        let (nom, b, p, f, c) = RECETTES[k];
        self.bois -= b;
        self.pierre -= p;
        self.fibres -= f;
        self.coco -= c;
        match k {
            0 => self.hache = true,
            1 => self.lance = true,
            2 => {
                self.a_gourde = true;
                self.gourde = 0;
            }
            _ => {}
        }
        if place {
            let s = [Sol::Feu, Sol::Collecteur, Sol::Cabane, Sol::Radeau][k - 3];
            self.poser(devant.0, devant.1, s);
            if s == Sol::Feu {
                self.minuteurs.push((devant.1 as usize * ILE_L + devant.0 as usize, self.temps + 1.0));
            }
        }
        Ok(format!("{nom} fabriqué !"))
    }

    /// Dormir dans la cabane : on passe au matin et on récupère.
    pub fn dormir(&mut self) -> String {
        let t = self.temps.fract();
        let reste = if t > 0.2 { 1.2 - t } else { 0.2 - t };
        self.temps += reste;
        self.energie = 1.0;
        self.faim = (self.faim - reste * 0.3).max(0.0);
        self.soif = (self.soif - reste * 0.4).max(0.0);
        "Bonne nuit… Tu te réveilles reposé.".into()
    }
}

pub struct Survie {
    pub ile: Ile,
    regard: (i32, i32),
    msg: (String, Instant),
    dernier: Instant,
    sauve: Instant,
    action: Option<Instant>,
    destination: Option<Vec2>,
}

impl Survie {
    pub fn new() -> Self {
        let mut ile: Ile = charger("survie_ile");
        if ile.carte.len() != ILE_L * ILE_H {
            ile = Ile::generer(0);
        }
        Survie { ile, regard: (1, 0), msg: (String::new(), Instant::now()), dernier: Instant::now(), sauve: Instant::now(), action: None, destination: None }
    }

    fn dire(&mut self, m: impl Into<String>) {
        self.msg = (m.into(), Instant::now());
    }

    fn devant(&self) -> (i32, i32) {
        (self.ile.x.floor() as i32 + self.regard.0, self.ile.y.floor() as i32 + self.regard.1)
    }

    fn bouger(&mut self, d: Vec2, dt: f32) {
        if d.length() < 0.01 {
            return;
        }
        let d = d.normalized();
        if d.x.abs() > d.y.abs() {
            self.regard = (d.x.signum() as i32, 0);
        } else {
            self.regard = (0, d.y.signum() as i32);
        }
        let v = 4.0 * dt * if self.ile.energie < 0.15 { 0.5 } else { 1.0 };
        let (nx, ny) = (self.ile.x + d.x * v, self.ile.y + d.y * v);
        let r = 0.3;
        let libre = |il: &Ile, x: f32, y: f32| -> bool { [(-r, -r), (r, -r), (-r, r), (r, r)].iter().all(|(a, b)| !il.sol((x + a).floor() as i32, (y + b).floor() as i32).bloque()) };
        if libre(&self.ile, nx, self.ile.y) {
            self.ile.x = nx;
        }
        if libre(&self.ile, self.ile.x, ny) {
            self.ile.y = ny;
        }
    }
}

impl Outil for Survie {
    fn nom(&self) -> &'static str {
        "🏝 Survie sur une île"
    }
    fn cat(&self) -> Cat {
        Cat::Fun
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        let dt = pas(&mut self.dernier);
        ui.ctx().request_repaint_after(Duration::from_millis(16));
        self.ile.vivre(dt);
        if self.sauve.elapsed() > Duration::from_secs(10) {
            self.sauve = Instant::now();
            enregistrer("survie_ile", &self.ile);
        }
        let il = &self.ile;
        ui.horizontal_wrapped(|ui| {
            let t = il.temps.fract();
            let moment = if il.nuit() > 0.5 { "🌙 nuit" } else if t < 0.3 { "🌅 matin" } else if t < 0.6 { "☀ journée" } else { "🌇 soir" };
            ui.label(RichText::new(format!("Jour {} · {moment}{}", il.jour(), if il.pluie > 0.0 { " · 🌧 pluie" } else { "" })).size(17.0).strong());
            jauge(ui, "🍖", il.faim, OR);
            jauge(ui, "💧", il.soif, Color32::from_rgb(90, 170, 240));
            jauge(ui, "⚡", il.energie, Color32::from_rgb(200, 200, 90));
            jauge(ui, "❤", il.sante, ROUGE.lerp_to_gamma(VERT, 0.5));
            if il.record > 0 {
                ui.label(RichText::new(format!("🏆 record : {} jour(s)", il.record)).color(OR));
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.label(format!("🪵 {} · 🪨 {} · 🌾 {} fibres · 🥥 {} · 🫐 {} baies · 🐟 {} · 🍢 {}{}", il.bois, il.pierre, il.fibres, il.coco, il.baies, il.poisson, il.grille, if il.a_gourde { format!(" · gourde {}/3", il.gourde) } else { String::new() }));
        });
        let mut msg = None;
        ui.horizontal_wrapped(|ui| {
            let il = &mut self.ile;
            if ui.add_enabled(il.baies > 0, egui::Button::new("Manger des baies")).clicked() {
                il.baies -= 1;
                il.faim = (il.faim + 0.12).min(1.0);
            }
            if ui.add_enabled(il.coco > 0, egui::Button::new("Ouvrir une noix de coco")).clicked() {
                il.coco -= 1;
                il.faim = (il.faim + 0.08).min(1.0);
                il.soif = (il.soif + 0.25).min(1.0);
            }
            if ui.add_enabled(il.grille > 0, egui::Button::new("Manger un poisson grillé")).clicked() {
                il.grille -= 1;
                il.faim = (il.faim + 0.4).min(1.0);
            }
            if ui.add_enabled(il.poisson > 0, egui::Button::new("Poisson cru (risqué)")).clicked() {
                il.poisson -= 1;
                il.faim = (il.faim + 0.15).min(1.0);
                if alea() < 0.4 {
                    il.sante -= 0.15;
                    msg = Some("Beurk… tu as mal au ventre.".to_string());
                }
            }
            if ui.add_enabled(il.gourde > 0, egui::Button::new("Boire à la gourde")).clicked() {
                il.gourde -= 1;
                il.soif = (il.soif + 0.4).min(1.0);
            }
            let dans_cabane = Parc::voisins(il.x as usize, il.y as usize).chain([(il.x as usize, il.y as usize)]).any(|(a, b)| il.sol(a as i32, b as i32) == Sol::Cabane);
            if ui.add_enabled(dans_cabane && (il.nuit() > 0.2 || il.energie < 0.5), egui::Button::new("😴 Dormir dans la cabane")).clicked() {
                msg = Some(il.dormir());
            }
        });
        let devant = self.devant();
        ui.horizontal_wrapped(|ui| {
            ui.label("Fabriquer :");
            for k in 0..RECETTES.len() {
                let (nom, b, p, f, c) = RECETTES[k];
                let mut besoin = vec![];
                if b > 0 {
                    besoin.push(format!("{b} bois"));
                }
                if p > 0 {
                    besoin.push(format!("{p} pierre"));
                }
                if f > 0 {
                    besoin.push(format!("{f} fibres"));
                }
                if c > 0 {
                    besoin.push(format!("{c} coco"));
                }
                if ui.add_enabled(self.ile.peut(k), egui::Button::new(nom)).on_hover_text(besoin.join(", ")).on_disabled_hover_text(format!("Il faut : {}", besoin.join(", "))).clicked() {
                    msg = Some(match self.ile.fabriquer(k, devant) {
                        Ok(m) | Err(m) => m,
                    });
                }
            }
            if ui.button("🗺 Nouvelle île").clicked() {
                let r = self.ile.record;
                self.ile = Ile::generer(r);
                enregistrer("survie_ile", &self.ile);
            }
        });
        if let Some(m) = msg {
            self.dire(m);
        }
        ui.weak("ZQSD / WASD / flèches pour marcher (ou clique où aller), Espace ou clic sur la case devant toi pour récolter. Fais du feu avant la nuit, construis une cabane… et un radeau pour partir !");
        // carte
        let dispo = Vec2::new(ui.available_width(), (ui.available_height() - 6.0).max(260.0));
        let (r, p) = ui.allocate_painter(dispo, Sense::click());
        let fini = self.ile.fini.clone();
        if fini.is_none() {
            let (mut dx, mut dy) = (0.0, 0.0);
            let mut agir = false;
            ui.input(|i| {
                if i.key_down(Key::ArrowLeft) || i.key_down(Key::Q) || i.key_down(Key::A) {
                    dx -= 1.0;
                }
                if i.key_down(Key::ArrowRight) || i.key_down(Key::D) {
                    dx += 1.0;
                }
                if i.key_down(Key::ArrowUp) || i.key_down(Key::Z) || i.key_down(Key::W) {
                    dy -= 1.0;
                }
                if i.key_down(Key::ArrowDown) || i.key_down(Key::S) {
                    dy += 1.0;
                }
                agir = i.key_pressed(Key::Space) || i.key_pressed(Key::E);
            });
            let clavier = Vec2::new(dx, dy);
            if clavier.length() > 0.0 {
                self.destination = None;
                self.bouger(clavier, dt);
            }
            let t = 30.0f32.min(dispo.x / 14.0);
            let centre = r.rect.center();
            let monde = |q: Pos2, il: &Ile| Vec2::new(il.x + (q.x - centre.x) / t, il.y + (q.y - centre.y) / t);
            if let Some(q) = r.interact_pointer_pos().filter(|_| r.clicked()) {
                let m = monde(q, &self.ile);
                let (cx, cy) = (m.x.floor() as i32, m.y.floor() as i32);
                let (px, py) = (self.ile.x.floor() as i32, self.ile.y.floor() as i32);
                if (cx - px).abs() + (cy - py).abs() == 1 || ((cx - px).abs() <= 1 && (cy - py).abs() <= 1 && self.ile.sol(cx, cy) != Sol::Herbe) {
                    self.regard = ((cx - px).signum(), if cx != px { 0 } else { (cy - py).signum() });
                    if cx != px && cy != py {
                        self.regard = ((cx - px).signum(), (cy - py).signum());
                    }
                    agir = true;
                } else {
                    self.destination = Some(Vec2::new(cx as f32 + 0.5, cy as f32 + 0.5));
                }
            }
            if let Some(d) = self.destination {
                let v = d - Vec2::new(self.ile.x, self.ile.y);
                if v.length() < 0.15 {
                    self.destination = None;
                } else {
                    let avant = (self.ile.x, self.ile.y);
                    self.bouger(v, dt);
                    if avant == (self.ile.x, self.ile.y) {
                        self.destination = None; // bloqué
                    }
                }
            }
            let pret = self.action.map_or(true, |a| a.elapsed() > Duration::from_millis(if self.ile.hache { 250 } else { 450 }));
            if agir && pret {
                self.action = Some(Instant::now());
                let (x, y) = self.devant();
                if let Some(m) = self.ile.agir(x, y) {
                    self.dire(m);
                }
            }
            // dessin des cases visibles
            let il = &self.ile;
            let (nx, ny) = ((dispo.x / t / 2.0) as i32 + 2, (dispo.y / t / 2.0) as i32 + 2);
            let p2 = p.with_clip_rect(r.rect);
            for cy in (il.y as i32 - ny)..=(il.y as i32 + ny) {
                for cx in (il.x as i32 - nx)..=(il.x as i32 + nx) {
                    let q = centre + Vec2::new(cx as f32 - il.x, cy as f32 - il.y) * t;
                    let cr = Rect::from_min_size(q, Vec2::splat(t + 0.5));
                    let s = il.sol(cx, cy);
                    let fond = match s {
                        Sol::Mer => Color32::from_rgb(30, 90, 170),
                        Sol::Lagon => Color32::from_rgb(60, 170, 200),
                        Sol::Sable | Sol::Palmier | Sol::Radeau => Color32::from_rgb(235, 215, 150),
                        _ => Color32::from_rgb(110, 175, 80),
                    };
                    p2.rect_filled(cr, 0.0, fond);
                    let c = cr.center();
                    match s {
                        Sol::Mer if (cx + cy + (il.temps * 600.0) as i32 / 10) % 7 == 0 => {
                            p2.line_segment([c - Vec2::new(t * 0.25, 0.0), c + Vec2::new(t * 0.25, 0.0)], Stroke::new(1.0f32, Color32::from_white_alpha(60)));
                        }
                        Sol::Arbre => {
                            p2.rect_filled(Rect::from_center_size(c + Vec2::new(0.0, t * 0.25), Vec2::new(t * 0.15, t * 0.4)), 1.0, Color32::from_rgb(110, 70, 40));
                            p2.circle_filled(c - Vec2::new(0.0, t * 0.08), t * 0.38, Color32::from_rgb(40, 120, 50));
                        }
                        Sol::Souche => {
                            p2.circle_filled(c, t * 0.15, Color32::from_rgb(130, 90, 50));
                        }
                        Sol::Palmier => {
                            p2.line_segment([c + Vec2::new(0.0, t * 0.4), c - Vec2::new(-t * 0.08, t * 0.2)], Stroke::new(t * 0.1, Color32::from_rgb(140, 100, 60)));
                            for a in 0..5 {
                                let ang = a as f32 / 5.0 * TAU;
                                p2.line_segment([c - Vec2::new(-t * 0.08, t * 0.2), c - Vec2::new(-t * 0.08, t * 0.2) + Vec2::new(ang.cos(), ang.sin() * 0.6) * t * 0.4], Stroke::new(t * 0.08, Color32::from_rgb(60, 150, 60)));
                            }
                            p2.circle_filled(c - Vec2::new(-t * 0.08, t * 0.12), t * 0.07, Color32::from_rgb(120, 80, 40));
                        }
                        Sol::Rocher => {
                            p2.circle_filled(c + Vec2::new(0.0, t * 0.05), t * 0.38, Color32::from_rgb(130, 130, 135));
                            p2.circle_filled(c - Vec2::new(t * 0.1, t * 0.08), t * 0.15, Color32::from_rgb(160, 160, 165));
                        }
                        Sol::Buisson | Sol::BuissonVide => {
                            p2.circle_filled(c, t * 0.33, Color32::from_rgb(60, 140, 60));
                            if s == Sol::Buisson {
                                for k in 0..4 {
                                    let a = k as f32 * 1.7;
                                    p2.circle_filled(c + Vec2::new(a.cos(), a.sin()) * t * 0.18, t * 0.06, Color32::from_rgb(160, 40, 120));
                                }
                            }
                        }
                        Sol::Source => {
                            p2.circle_filled(c, t * 0.4, Color32::from_rgb(90, 170, 240));
                            p2.circle_stroke(c, t * (0.15 + 0.1 * (il.temps * 300.0).sin().abs()), Stroke::new(1.0f32, Color32::WHITE));
                        }
                        Sol::Feu | Sol::FeuEteint => {
                            for k in 0..3 {
                                let a = k as f32 / 3.0 * TAU;
                                p2.line_segment([c + Vec2::new(a.cos(), a.sin()) * t * 0.3, c - Vec2::new(a.cos(), a.sin()) * t * 0.3], Stroke::new(t * 0.08, Color32::from_rgb(100, 70, 40)));
                            }
                            if s == Sol::Feu {
                                let f = (il.temps * 2000.0).sin() * 0.05;
                                p2.add(Shape::convex_polygon(vec![c + Vec2::new(-t * 0.2, t * 0.1), c + Vec2::new(0.0, -t * (0.4 + f)), c + Vec2::new(t * 0.2, t * 0.1)], Color32::from_rgb(255, 140, 30), Stroke::NONE));
                                p2.add(Shape::convex_polygon(vec![c + Vec2::new(-t * 0.1, t * 0.1), c + Vec2::new(0.0, -t * 0.2), c + Vec2::new(t * 0.1, t * 0.1)], Color32::from_rgb(255, 230, 80), Stroke::NONE));
                            }
                        }
                        Sol::Cabane => {
                            p2.rect_filled(Rect::from_center_size(c + Vec2::new(0.0, t * 0.12), Vec2::new(t * 0.8, t * 0.5)), 1.0, Color32::from_rgb(150, 105, 60));
                            p2.add(Shape::convex_polygon(vec![c + Vec2::new(-t * 0.5, -t * 0.12), c + Vec2::new(0.0, -t * 0.5), c + Vec2::new(t * 0.5, -t * 0.12)], Color32::from_rgb(200, 170, 90), Stroke::NONE));
                            p2.rect_filled(Rect::from_center_size(c + Vec2::new(0.0, t * 0.22), Vec2::new(t * 0.18, t * 0.3)), 1.0, Color32::from_rgb(60, 40, 20));
                        }
                        Sol::Collecteur => {
                            p2.rect_filled(Rect::from_center_size(c, Vec2::new(t * 0.6, t * 0.5)), 2.0, Color32::from_rgb(140, 100, 60));
                            let n = il.collecteur_eau as f32 / 10.0;
                            p2.rect_filled(Rect::from_min_max(Pos2::new(c.x - t * 0.25, c.y + t * 0.2 - t * 0.4 * n), Pos2::new(c.x + t * 0.25, c.y + t * 0.2)), 1.0, Color32::from_rgb(90, 170, 240));
                        }
                        Sol::Radeau => {
                            for k in 0..4 {
                                p2.rect_filled(Rect::from_center_size(c + Vec2::new((k as f32 - 1.5) * t * 0.2, 0.0), Vec2::new(t * 0.17, t * 0.8)), 2.0, Color32::from_rgb(150, 100, 55));
                            }
                            p2.line_segment([c, c - Vec2::new(0.0, t * 0.7)], Stroke::new(2.0f32, Color32::from_rgb(90, 60, 30)));
                            p2.add(Shape::convex_polygon(vec![c - Vec2::new(0.0, t * 0.7), c - Vec2::new(-t * 0.35, t * 0.25), c - Vec2::new(0.0, t * 0.2)], Color32::WHITE, Stroke::NONE));
                        }
                        _ => {}
                    }
                }
            }
            // case visée
            let (vx, vy) = self.devant();
            let q = centre + Vec2::new(vx as f32 - il.x, vy as f32 - il.y) * t;
            p2.rect_stroke(Rect::from_min_size(q, Vec2::splat(t)), 3.0, Stroke::new(2.0f32, Color32::from_white_alpha(160)), egui::StrokeKind::Inside);
            // personnage
            p2.circle_filled(centre + Vec2::new(0.0, t * 0.3), t * 0.25, Color32::from_black_alpha(50));
            p2.circle_filled(centre, t * 0.3, Color32::from_rgb(240, 200, 160));
            p2.circle_filled(centre + Vec2::new(self.regard.0 as f32, self.regard.1 as f32) * t * 0.15 - Vec2::new(t * 0.08, 0.0), t * 0.05, Color32::BLACK);
            p2.circle_filled(centre + Vec2::new(self.regard.0 as f32, self.regard.1 as f32) * t * 0.15 + Vec2::new(t * 0.08, 0.0), t * 0.05, Color32::BLACK);
            p2.rect_filled(Rect::from_center_size(centre - Vec2::new(0.0, t * 0.27), Vec2::new(t * 0.5, t * 0.1)), 2.0, Color32::from_rgb(200, 60, 50));
            // nuit : assombrir, sauf autour des feux et du joueur
            let n = il.nuit();
            if n > 0.0 {
                p2.rect_filled(r.rect, 0.0, Color32::from_rgba_unmultiplied(10, 10, 40, (n * 170.0) as u8));
                for cy in (il.y as i32 - ny)..=(il.y as i32 + ny) {
                    for cx in (il.x as i32 - nx)..=(il.x as i32 + nx) {
                        if il.sol(cx, cy) == Sol::Feu {
                            let c = centre + Vec2::new(cx as f32 + 0.5 - il.x, cy as f32 + 0.5 - il.y) * t;
                            for k in 1..=4 {
                                p2.circle_filled(c, t * k as f32 * 0.8, Color32::from_rgba_unmultiplied(255, 160, 60, (n * 18.0) as u8));
                            }
                        }
                    }
                }
            }
            if il.pluie > 0.0 {
                for k in 0..80 {
                    let x = r.rect.left() + ((k * 137) as f32 + il.temps * 9000.0) % r.rect.width();
                    let y = r.rect.top() + ((k * 71) as f32 + il.temps * 40000.0) % r.rect.height();
                    p2.line_segment([Pos2::new(x, y), Pos2::new(x - 3.0, y + 10.0)], Stroke::new(1.0f32, Color32::from_white_alpha(90)));
                }
            }
            // mini-carte
            let mc = Rect::from_min_size(r.rect.right_top() + Vec2::new(-(ILE_L as f32) * 2.0 - 8.0, 8.0), Vec2::new(ILE_L as f32 * 2.0, ILE_H as f32 * 2.0));
            p2.rect_filled(mc, 2.0, Color32::from_black_alpha(140));
            for y in (0..ILE_H).step_by(1) {
                for x in (0..ILE_L).step_by(1) {
                    let s = il.carte[y * ILE_L + x];
                    if s == Sol::Mer {
                        continue;
                    }
                    let c = match s {
                        Sol::Lagon => Color32::from_rgb(60, 170, 200),
                        Sol::Sable | Sol::Palmier => Color32::from_rgb(235, 215, 150),
                        Sol::Arbre => Color32::from_rgb(40, 120, 50),
                        Sol::Rocher => Color32::GRAY,
                        Sol::Source => Color32::from_rgb(90, 170, 240),
                        Sol::Cabane | Sol::Feu | Sol::Radeau => ROUGE,
                        _ => Color32::from_rgb(110, 175, 80),
                    };
                    p2.rect_filled(Rect::from_min_size(mc.min + Vec2::new(x as f32 * 2.0, y as f32 * 2.0), Vec2::splat(2.0)), 0.0, c);
                }
            }
            p2.circle_filled(mc.min + Vec2::new(il.x * 2.0, il.y * 2.0), 2.5, Color32::WHITE);
            if self.msg.1.elapsed() < Duration::from_secs(3) && !self.msg.0.is_empty() {
                p2.text(centre - Vec2::new(0.0, t * 0.9), Align2::CENTER_BOTTOM, &self.msg.0, FontId::proportional(16.0), Color32::WHITE);
            }
        } else if let Some(f) = fini {
            p.rect_filled(r.rect, 8.0, Color32::from_rgb(30, 60, 100));
            p.text(r.rect.center(), Align2::CENTER_CENTER, f, FontId::proportional(26.0), Color32::WHITE);
            p.text(r.rect.center() + Vec2::new(0.0, 40.0), Align2::CENTER_CENTER, "Clique sur « 🗺 Nouvelle île » pour recommencer.", FontId::proportional(16.0), Color32::LIGHT_GRAY);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn mahjong_faisable() {
        for k in 0..PLATEAUX.len() {
            let places = plateau(k);
            assert!(places.len() % 2 == 0, "plateau {k} : {} tuiles", places.len());
            let uniq: HashSet<Place> = places.iter().copied().collect();
            assert_eq!(uniq.len(), places.len());
            let mut m = Mahjong::new();
            m.choix = k;
            m.nouvelle();
            // résout en jouant toujours un coup possible (le premier) : pas forcément gagnant,
            // mais la distribution doit au moins proposer des coups au départ
            assert!(!m.coups().is_empty());
            for s in 0..36 {
                let n = m.sortes.iter().filter(|x| **x == s).count();
                assert!(n % 2 == 0);
            }
        }
    }

    #[test]
    fn mahjong_libre() {
        let places = vec![(0, 0, 0), (2, 0, 0), (4, 0, 0), (2, 0, 1)];
        let pr = vec![true; 4];
        assert!(libre(&places, &pr, 0));
        assert!(!libre(&places, &pr, 1));
        assert!(libre(&places, &pr, 3));
        assert!(libre(&places, &pr, 2));
    }

    #[test]
    fn parc() {
        let mut pa = ParcAttractions::new();
        pa.parc = Parc::default();
        pa.dist = pa.parc.distances();
        let y = PARC_H / 2;
        assert!(pa.poser(5, y, Case::Allee));
        assert!(pa.poser(6, y, Case::Allee));
        assert!(pa.poser(5, y - 1, Case::Attraction(0)));
        assert!(pa.poser(6, y + 1, Case::Stand(0)));
        assert!(pa.parc.relie(5, y - 1, &pa.dist));
        assert!(!pa.parc.relie(20, 2, &pa.dist));
        let avant = pa.parc.argent;
        for _ in 0..(60 * 120) {
            pa.avancer(1.0 / 60.0);
        }
        assert!(pa.parc.visiteurs_total > 0, "des visiteurs arrivent");
        assert!(pa.parc.argent > avant, "le parc gagne de l'argent : {} → {}", avant, pa.parc.argent);
    }

    #[test]
    fn aquarium() {
        let mut b = Bac::default();
        b.vivre(3600.0 * 6.0);
        assert_eq!(b.poissons.len() >= 2, true);
        assert!(b.poissons.iter().all(|p| p.faim > 0.5));
        // sans manger pendant longtemps, les poissons meurent
        let mut b = Bac::default();
        b.vivre(3600.0 * 24.0 * 4.0);
        assert!(b.poissons.is_empty());
        assert!(b.souvenirs.len() >= 2, "les deux, et peut-être un bébé né entre-temps");
        // bien nourris dans une eau propre, ils rapportent
        let mut b = Bac::default();
        let p0 = b.pieces;
        for _ in 0..12 {
            for p in b.poissons.iter_mut() {
                p.faim = 0.0;
            }
            b.sale = 0.0;
            b.vivre(3600.0);
        }
        assert!(b.pieces > p0);
    }

    #[test]
    fn ile() {
        let mut il = Ile::generer(0);
        assert!(!il.sol(il.x as i32, il.y as i32).bloque());
        assert!(il.carte.iter().any(|s| *s == Sol::Source));
        assert!(il.carte.iter().filter(|s| **s == Sol::Arbre).count() > 20);
        assert_eq!(il.sol(0, 0), Sol::Mer);
        // récolter un arbre
        let i = il.carte.iter().position(|s| *s == Sol::Arbre).unwrap();
        il.agir((i % ILE_L) as i32, (i / ILE_L) as i32);
        assert!(il.bois >= 1);
        // fabriquer une hache
        il.bois = 3;
        il.pierre = 2;
        assert!(il.fabriquer(0, (0, 0)).is_ok());
        assert!(il.hache && il.bois == 0);
        // sans manger ni boire, on finit par mourir
        for _ in 0..(JOUR as usize * 10) {
            il.vivre(1.0);
        }
        assert!(il.fini.is_some());
        // la nuit et le jour
        let mut il = Ile::generer(0);
        il.temps = 1.5;
        assert_eq!(il.nuit(), 0.0);
        il.temps = 1.95;
        assert_eq!(il.nuit(), 1.0);
        il.temps = 1.9;
        let m = il.dormir();
        assert!(!m.is_empty());
        assert!((il.temps.fract() - 0.2).abs() < 0.01);
    }
}
