//! Jeux à plusieurs sur le même écran :
//! * 🎲 Jeu de l'oie et petits chevaux (2 à 4 joueurs, humains ou ordinateur) ;
//! * 🍳 Cuisine en temps limité, à deux sur le même clavier.
use crate::outil::{charger, enregistrer, hasard, Cat, Outil};
use eframe::egui::{self, Align2, Color32, FontId, Key, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use std::time::{Duration, Instant};

const ROSE: Color32 = Color32::from_rgb(255, 95, 162);
const OR: Color32 = Color32::from_rgb(250, 210, 90);
const VERT: Color32 = Color32::from_rgb(110, 200, 120);

pub const COULEURS: [Color32; 4] = [Color32::from_rgb(230, 70, 70), Color32::from_rgb(70, 130, 230), Color32::from_rgb(70, 180, 90), Color32::from_rgb(240, 200, 50)];
pub const NOMS_COULEURS: [&str; 4] = ["Rouge", "Bleu", "Vert", "Jaune"];

fn de() -> u8 {
    hasard(6) as u8 + 1
}

fn pas(dernier: &mut Instant) -> f32 {
    let dt = dernier.elapsed().as_secs_f32().min(0.05);
    *dernier = Instant::now();
    dt
}

// ===================================================================================================
// Jeu de l'oie (règles traditionnelles)
// ===================================================================================================

pub const OIES: [u8; 13] = [5, 9, 14, 18, 23, 27, 32, 36, 41, 45, 50, 54, 59];

#[derive(Clone, Debug, Default)]
pub struct JoueurOie {
    pub case: u8,
    /// tours à passer (hôtel)
    pub passe: u8,
    /// coincé au puits ou en prison jusqu'à ce qu'un autre arrive
    pub bloque: bool,
}

/// Applique un lancer (somme des deux dés) et renvoie la nouvelle case et un message.
pub fn coup_oie(depart: u8, d1: u8, d2: u8, premier_tour: bool) -> (u8, String) {
    let total = d1 + d2;
    // règles du premier lancer : 6+3 → 26, 5+4 → 53
    if premier_tour && total == 9 {
        return if d1 == 6 || d2 == 6 { (26, "6 et 3 au premier lancer : direction la case 26 !".into()) } else { (53, "5 et 4 au premier lancer : direction la case 53 !".into()) };
    }
    let mut c = depart as i32 + total as i32;
    let mut msg = String::new();
    let mut sens = 1;
    if c > 63 {
        c = 126 - c; // on recule de ce qui dépasse
        sens = -1;
        msg.push_str("Trop loin : on recule ! ");
    }
    // oies : on rejoue la même distance (plusieurs fois si besoin)
    let mut garde = 0;
    while OIES.contains(&(c as u8)) && garde < 10 {
        msg.push_str(&format!("Une oie en {c} : on avance encore de {total}. "));
        c += sens * total as i32;
        if c > 63 {
            c = 126 - c;
            sens = -1;
        }
        garde += 1;
    }
    match c {
        6 => {
            msg.push_str("Le pont : direction la case 12. ");
            c = 12;
        }
        42 => {
            msg.push_str("Le labyrinthe : retour en 30. ");
            c = 30;
        }
        58 => {
            msg.push_str("La tête de mort : retour au début ! ");
            c = 0;
        }
        19 => msg.push_str("L'hôtel : passe 2 tours. "),
        31 => msg.push_str("Le puits : attends qu'un autre joueur vienne te délivrer. "),
        52 => msg.push_str("La prison : attends qu'un autre joueur vienne te libérer. "),
        63 => msg.push_str("🏆 Arrivé au jardin de l'oie ! "),
        _ => {}
    }
    (c.clamp(0, 63) as u8, msg)
}

/// Coordonnées d'une case (0..=63) sur une spirale de 8 × 8 cases.
pub fn case_spirale(k: u8) -> (i32, i32) {
    let mut v = vec![];
    let (mut x0, mut y0, mut x1, mut y1) = (0i32, 0i32, 8i32, 8i32);
    while x0 < x1 && y0 < y1 {
        for x in x0..x1 {
            v.push((x, y1 - 1));
        }
        for y in (y0..y1 - 1).rev() {
            v.push((x1 - 1, y));
        }
        if y1 - 1 > y0 {
            for x in (x0..x1 - 1).rev() {
                v.push((x, y0));
            }
        }
        if x1 - 1 > x0 {
            for y in y0 + 1..y1 - 1 {
                v.push((x0, y));
            }
        }
        x0 += 1;
        y0 += 1;
        x1 -= 1;
        y1 -= 1;
    }
    v.get(k as usize).copied().unwrap_or((4, 4))
}

// ===================================================================================================
// Petits chevaux
// ===================================================================================================

/// Les 52 cases du tour, sur une grille 15 × 15 (ligne, colonne), départ du rouge en 0.
pub fn tour_chevaux() -> Vec<(i32, i32)> {
    let mut v = vec![];
    v.extend((1..=5).map(|c| (6, c)));
    v.extend((0..=5).rev().map(|l| (l, 6)));
    v.push((0, 7));
    v.extend((0..=5).map(|l| (l, 8)));
    v.extend((9..=14).map(|c| (6, c)));
    v.push((7, 14));
    v.extend((9..=14).rev().map(|c| (8, c)));
    v.extend((9..=14).map(|l| (l, 8)));
    v.push((14, 7));
    v.extend((9..=14).rev().map(|l| (l, 6)));
    v.extend((0..=5).rev().map(|c| (8, c)));
    v.push((7, 0));
    v.push((6, 0));
    v
}

/// Escalier final (6 marches) de chaque couleur.
pub fn escalier(couleur: usize, marche: usize) -> (i32, i32) {
    let m = marche as i32 + 1;
    match couleur {
        0 => (7, m),
        1 => (m, 7),
        2 => (7, 14 - m),
        _ => (14 - m, 7),
    }
}

/// Position d'un cheval : -1 à l'écurie, 0..=50 sur le tour (relatif à sa couleur), 51..=56 sur l'escalier (56 = arrivé).
pub type Cheval = i32;

/// Peut-on jouer ce cheval avec ce dé ? Renvoie la nouvelle position.
pub fn bouger_cheval(p: Cheval, d: u8) -> Option<Cheval> {
    if p == -1 {
        return (d == 6).then_some(0);
    }
    let n = p + d as i32;
    (n <= 56).then_some(n)
}

/// Case absolue (0..52) d'un cheval sur le tour.
pub fn case_absolue(couleur: usize, p: Cheval) -> Option<usize> {
    (0..=50).contains(&p).then(|| (p as usize + couleur * 13) % 52)
}

#[derive(PartialEq, Clone, Copy)]
enum Jeu {
    Oie,
    Chevaux,
}

pub struct JeuxPlateau {
    jeu: Jeu,
    nb: usize,
    ordi: [bool; 4],
    tour: usize,
    des: (u8, u8),
    lance: bool,
    journal: Vec<String>,
    oie: Vec<JoueurOie>,
    premier: Vec<bool>,
    chevaux: Vec<[Cheval; 4]>,
    gagnant: Option<usize>,
    pause_ordi: Instant,
    chemin: Vec<(i32, i32)>,
}

impl JeuxPlateau {
    pub fn new() -> Self {
        let mut j = JeuxPlateau { jeu: Jeu::Oie, nb: 2, ordi: [false, true, true, true], tour: 0, des: (0, 0), lance: false, journal: vec![], oie: vec![], premier: vec![], chevaux: vec![], gagnant: None, pause_ordi: Instant::now(), chemin: tour_chevaux() };
        j.nouvelle();
        j
    }

    fn nouvelle(&mut self) {
        self.oie = vec![JoueurOie::default(); self.nb];
        self.premier = vec![true; self.nb];
        self.chevaux = vec![[-1; 4]; self.nb];
        self.tour = 0;
        self.lance = false;
        self.gagnant = None;
        self.journal = vec!["Nouvelle partie !".into()];
        self.des = (0, 0);
    }

    fn noter(&mut self, s: String) {
        self.journal.push(format!("{} : {s}", NOMS_COULEURS[self.tour]));
        if self.journal.len() > 8 {
            self.journal.remove(0);
        }
    }

    fn suivant(&mut self) {
        self.tour = (self.tour + 1) % self.nb;
        self.lance = false;
        self.pause_ordi = Instant::now();
    }

    fn jouer_oie(&mut self) {
        let k = self.tour;
        if self.oie[k].passe > 0 {
            self.oie[k].passe -= 1;
            self.noter("passe son tour à l'hôtel.".into());
            self.suivant();
            return;
        }
        if self.oie[k].bloque {
            self.noter("attend toujours d'être délivré.".into());
            self.suivant();
            return;
        }
        let (d1, d2) = (de(), de());
        self.des = (d1, d2);
        let (c, msg) = coup_oie(self.oie[k].case, d1, d2, self.premier[k]);
        self.premier[k] = false;
        self.oie[k].case = c;
        self.noter(format!("{d1}+{d2} → case {c}. {msg}"));
        if c == 19 {
            self.oie[k].passe = 2;
        }
        if c == 31 || c == 52 {
            // celui qui y était est délivré
            for (j, o) in self.oie.iter_mut().enumerate() {
                if j != k && o.case == c && o.bloque {
                    o.bloque = false;
                }
            }
            self.oie[k].bloque = true;
        }
        if c == 63 {
            self.gagnant = Some(k);
            return;
        }
        self.suivant();
    }

    /// Chevaux jouables avec le dé courant.
    fn jouables(&self) -> Vec<usize> {
        let d = self.des.0;
        (0..4).filter(|c| bouger_cheval(self.chevaux[self.tour][*c], d).is_some()).collect()
    }

    fn jouer_cheval(&mut self, c: usize) {
        let k = self.tour;
        let d = self.des.0;
        let Some(n) = bouger_cheval(self.chevaux[k][c], d) else { return };
        self.chevaux[k][c] = n;
        let mut msg = if n == 0 { "sort un cheval de l'écurie.".to_string() } else if n == 56 { "🏁 un cheval arrive !".to_string() } else { format!("avance de {d}.") };
        // prise : un cheval adverse seul sur la case retourne à l'écurie
        if let Some(a) = case_absolue(k, n) {
            for j in 0..self.nb {
                if j == k {
                    continue;
                }
                for cv in 0..4 {
                    if case_absolue(j, self.chevaux[j][cv]) == Some(a) {
                        self.chevaux[j][cv] = -1;
                        msg.push_str(&format!(" Il renvoie un cheval {} à l'écurie !", NOMS_COULEURS[j].to_lowercase()));
                    }
                }
            }
        }
        self.noter(msg);
        if self.chevaux[k].iter().all(|p| *p == 56) {
            self.gagnant = Some(k);
            return;
        }
        if d == 6 {
            self.lance = false; // un 6 : on rejoue
            self.pause_ordi = Instant::now();
        } else {
            self.suivant();
        }
    }

    fn lancer_chevaux(&mut self) {
        self.des = (de(), 0);
        self.lance = true;
        if self.jouables().is_empty() {
            self.noter(format!("fait {} : aucun cheval ne peut bouger.", self.des.0));
            self.suivant();
        }
    }

    /// Choix de l'ordinateur : prendre, sinon sortir, sinon avancer le plus avancé.
    fn choix_ordi(&self) -> Option<usize> {
        let j = self.jouables();
        let k = self.tour;
        let d = self.des.0;
        let prend = |c: &usize| {
            let n = bouger_cheval(self.chevaux[k][*c], d).unwrap();
            let a = case_absolue(k, n);
            a.is_some() && (0..self.nb).any(|o| o != k && self.chevaux[o].iter().any(|p| case_absolue(o, *p) == a))
        };
        j.iter().copied().find(prend).or_else(|| j.iter().copied().find(|c| self.chevaux[k][*c] == -1)).or_else(|| j.iter().copied().max_by_key(|c| self.chevaux[k][*c]))
    }
}

impl Outil for JeuxPlateau {
    fn nom(&self) -> &'static str {
        "🎲 Jeu de l'oie et petits chevaux"
    }
    fn cat(&self) -> Cat {
        Cat::Fun
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            if ui.selectable_label(self.jeu == Jeu::Oie, RichText::new("🪿 Jeu de l'oie").size(17.0)).clicked() {
                self.jeu = Jeu::Oie;
                self.nouvelle();
            }
            if ui.selectable_label(self.jeu == Jeu::Chevaux, RichText::new("🐴 Petits chevaux").size(17.0)).clicked() {
                self.jeu = Jeu::Chevaux;
                self.nouvelle();
            }
            ui.separator();
            for n in 2..=4 {
                if ui.selectable_label(self.nb == n, format!("{n} joueurs")).clicked() {
                    self.nb = n;
                    self.nouvelle();
                }
            }
            for k in 0..self.nb {
                let t = RichText::new(format!("{} {}", NOMS_COULEURS[k], if self.ordi[k] { "🤖" } else { "🙂" })).color(COULEURS[k]);
                ui.toggle_value(&mut self.ordi[k], t);
            }
            if ui.button("🔄 Nouvelle partie").clicked() {
                self.nouvelle();
            }
        });
        if let Some(g) = self.gagnant {
            ui.label(RichText::new(format!("🏆 {} gagne la partie !", NOMS_COULEURS[g])).size(24.0).color(COULEURS[g]).strong());
        } else {
            let ordi = self.ordi[self.tour];
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(format!("Au tour de {} {}", NOMS_COULEURS[self.tour], if ordi { "🤖" } else { "" })).size(18.0).color(COULEURS[self.tour]).strong());
                if self.des.0 > 0 {
                    let f = ['⚀', '⚁', '⚂', '⚃', '⚄', '⚅'];
                    let mut t = f[self.des.0 as usize - 1].to_string();
                    if self.des.1 > 0 {
                        t.push(' ');
                        t.push(f[self.des.1 as usize - 1]);
                    }
                    ui.label(RichText::new(t).size(30.0));
                }
                if !ordi && !self.lance && ui.button(RichText::new("🎲 Lancer").size(18.0)).clicked() {
                    match self.jeu {
                        Jeu::Oie => self.jouer_oie(),
                        Jeu::Chevaux => self.lancer_chevaux(),
                    }
                }
                if !ordi && self.lance {
                    ui.label("Clique un cheval qui peut bouger (entouré).");
                }
            });
            // l'ordinateur joue tout seul, à un rythme lisible
            if ordi {
                ui.ctx().request_repaint_after(Duration::from_millis(200));
                if self.pause_ordi.elapsed() > Duration::from_millis(900) {
                    self.pause_ordi = Instant::now();
                    match self.jeu {
                        Jeu::Oie => self.jouer_oie(),
                        Jeu::Chevaux => {
                            if !self.lance {
                                self.lancer_chevaux();
                            } else if let Some(c) = self.choix_ordi() {
                                self.jouer_cheval(c);
                            }
                        }
                    }
                }
            }
        }
        for l in self.journal.iter().rev().take(3) {
            ui.weak(l);
        }
        let taille = (ui.available_width()).min(ui.available_height() - 4.0).max(300.0);
        match self.jeu {
            Jeu::Oie => {
                let c = (ui.available_width() / 8.0).min((ui.available_height() - 4.0) / 8.0).clamp(40.0, 110.0);
                let (r, p) = ui.allocate_painter(Vec2::new(c * 8.0, c * 8.0), Sense::hover());
                let o = r.rect.min;
                p.rect_filled(r.rect, 8.0, Color32::from_rgb(60, 110, 70));
                for k in 0..=63u8 {
                    let (x, y) = case_spirale(k);
                    let cr = Rect::from_min_size(o + Vec2::new(x as f32 * c, y as f32 * c), Vec2::splat(c)).shrink(2.0);
                    let fond = if OIES.contains(&k) {
                        Color32::from_rgb(250, 245, 230)
                    } else if [6, 19, 31, 42, 52, 58].contains(&k) {
                        Color32::from_rgb(240, 170, 120)
                    } else if k == 63 {
                        OR
                    } else {
                        Color32::from_rgb(230, 210, 160)
                    };
                    p.rect_filled(cr, 6.0, fond);
                    p.text(cr.left_top() + Vec2::new(4.0, 2.0), Align2::LEFT_TOP, k.to_string(), FontId::proportional(c * 0.18), Color32::from_gray(80));
                    let s = match k {
                        0 => "🚩",
                        6 => "🌉",
                        19 => "🏨",
                        31 => "🕳",
                        42 => "🌀",
                        52 => "🔒",
                        58 => "💀",
                        63 => "🏆",
                        k if OIES.contains(&k) => "🪿",
                        _ => "",
                    };
                    p.text(cr.center(), Align2::CENTER_CENTER, s, FontId::proportional(c * 0.4), Color32::from_gray(60));
                }
                for (k, j) in self.oie.iter().enumerate() {
                    let (x, y) = case_spirale(j.case);
                    let decal = Vec2::new((k % 2) as f32 * 0.3 - 0.15, (k / 2) as f32 * 0.3 - 0.05) * c;
                    let q = o + Vec2::new((x as f32 + 0.5) * c, (y as f32 + 0.6) * c) + decal;
                    p.circle_filled(q, c * 0.14, COULEURS[k]);
                    p.circle_stroke(q, c * 0.14, Stroke::new(2.0f32, if k == self.tour { Color32::WHITE } else { Color32::BLACK }));
                }
            }
            Jeu::Chevaux => {
                let c = taille / 15.0;
                let (r, p) = ui.allocate_painter(Vec2::splat(c * 15.0), Sense::click());
                let o = r.rect.min;
                let case_rect = |l: i32, col: i32| Rect::from_min_size(o + Vec2::new(col as f32 * c, l as f32 * c), Vec2::splat(c));
                p.rect_filled(r.rect, 6.0, Color32::from_rgb(245, 240, 230));
                // écuries dans les coins
                for (k, (l, col)) in [(0, 0), (0, 9), (9, 9), (9, 0)].iter().enumerate() {
                    let e = Rect::from_min_size(o + Vec2::new(*col as f32 * c, *l as f32 * c), Vec2::splat(c * 6.0));
                    p.rect_filled(e.shrink(4.0), 10.0, COULEURS[k].gamma_multiply(0.85));
                    p.rect_filled(e.shrink(c * 1.2), 8.0, Color32::from_rgb(245, 240, 230));
                }
                for (i, (l, col)) in self.chemin.iter().enumerate() {
                    let fond = match i {
                        0 => COULEURS[0].gamma_multiply(0.6),
                        13 => COULEURS[1].gamma_multiply(0.6),
                        26 => COULEURS[2].gamma_multiply(0.6),
                        39 => COULEURS[3].gamma_multiply(0.6),
                        _ => Color32::WHITE,
                    };
                    p.rect_filled(case_rect(*l, *col).shrink(1.0), 2.0, fond);
                    p.rect_stroke(case_rect(*l, *col).shrink(1.0), 2.0, Stroke::new(1.0f32, Color32::from_gray(160)), egui::StrokeKind::Inside);
                }
                for k in 0..4 {
                    for m in 0..6 {
                        let (l, col) = escalier(k, m);
                        p.rect_filled(case_rect(l, col).shrink(1.0), 2.0, COULEURS[k].gamma_multiply(0.5 + m as f32 * 0.08));
                        p.text(case_rect(l, col).center(), Align2::CENTER_CENTER, (m + 1).to_string(), FontId::proportional(c * 0.4), Color32::WHITE);
                    }
                }
                p.rect_filled(case_rect(6, 6).union(case_rect(8, 8)), 4.0, OR);
                p.text(case_rect(7, 7).center(), Align2::CENTER_CENTER, "🏁", FontId::proportional(c * 0.9), Color32::WHITE);
                let jouables = if self.lance && self.gagnant.is_none() { self.jouables() } else { vec![] };
                let mut clic = None;
                let souris = r.interact_pointer_pos().filter(|_| r.clicked());
                for k in 0..self.nb {
                    for cv in 0..4 {
                        let pos = self.chevaux[k][cv];
                        let centre = if pos == -1 {
                            let (l0, c0) = [(0, 0), (0, 9), (9, 9), (9, 0)][k];
                            o + Vec2::new((c0 as f32 + 2.2 + (cv % 2) as f32 * 1.6) * c, (l0 as f32 + 2.2 + (cv / 2) as f32 * 1.6) * c)
                        } else if pos <= 50 {
                            let (l, col) = self.chemin[case_absolue(k, pos).unwrap()];
                            case_rect(l, col).center() + Vec2::new(cv as f32 * 0.08 - 0.12, 0.0) * c
                        } else if pos < 56 {
                            let (l, col) = escalier(k, (pos - 51) as usize);
                            case_rect(l, col).center()
                        } else {
                            case_rect(7, 7).center() + Vec2::new([-0.6, 0.6, -0.6, 0.6][k], [-0.6, -0.6, 0.6, 0.6][k]) * c * 0.8 + Vec2::new(cv as f32 * 0.12, 0.0) * c
                        };
                        p.circle_filled(centre, c * 0.33, COULEURS[k]);
                        p.text(centre, Align2::CENTER_CENTER, "♞", FontId::proportional(c * 0.45), Color32::WHITE);
                        if k == self.tour && jouables.contains(&cv) && !self.ordi[k] {
                            p.circle_stroke(centre, c * 0.42, Stroke::new(3.0f32, Color32::BLACK));
                            if let Some(m) = souris {
                                if (m - centre).length() < c * 0.45 {
                                    clic = Some(cv);
                                }
                            }
                        }
                    }
                }
                if let Some(cv) = clic {
                    self.jouer_cheval(cv);
                }
            }
        }
    }
}

// ===================================================================================================
// 🍳 Cuisine à deux
// ===================================================================================================

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ingr {
    Tomate,
    Salade,
    Pain,
    Steak,
    Oignon,
}

impl Ingr {
    fn emoji(self) -> &'static str {
        match self {
            Ingr::Tomate => "🍅",
            Ingr::Salade => "🥬",
            Ingr::Pain => "🍞",
            Ingr::Steak => "🥩",
            Ingr::Oignon => "🧅",
        }
    }
}

/// Un aliment : ingrédient, coupé, cuit (0..1 cuisson, >1.6 brûlé).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Aliment {
    pub i: Ingr,
    pub coupe: bool,
    pub cuisson: f32,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Objet {
    Aliment(Aliment),
    Assiette(Vec<Aliment>),
    Marmite(Vec<Aliment>, f32),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Poste {
    Sol,
    Plan,
    Caisse(Ingr),
    Planche,
    Feu,
    Assiettes,
    Passe,
    Poubelle,
}

/// Recettes : nom, emoji, contenu attendu (ingrédient, coupé, cuit)
pub const RECETTES: &[(&str, &str, &[(Ingr, bool, bool)])] = &[
    ("Salade", "🥗", &[(Ingr::Salade, true, false), (Ingr::Tomate, true, false)]),
    ("Soupe de tomates", "🍲", &[(Ingr::Tomate, true, true), (Ingr::Tomate, true, true), (Ingr::Tomate, true, true)]),
    ("Soupe à l'oignon", "🥣", &[(Ingr::Oignon, true, true), (Ingr::Oignon, true, true), (Ingr::Oignon, true, true)]),
    ("Burger", "🍔", &[(Ingr::Pain, false, false), (Ingr::Steak, false, true), (Ingr::Salade, true, false)]),
];

/// L'assiette correspond-elle à la recette ?
pub fn conforme(a: &[Aliment], r: usize) -> bool {
    let mut voulu: Vec<(Ingr, bool, bool)> = RECETTES[r].2.to_vec();
    if a.len() != voulu.len() {
        return false;
    }
    for x in a {
        let cuit = x.cuisson >= 1.0 && x.cuisson < 1.6;
        if x.cuisson >= 1.6 {
            return false;
        }
        match voulu.iter().position(|v| v.0 == x.i && v.1 == x.coupe && v.2 == cuit) {
            Some(k) => {
                voulu.remove(k);
            }
            None => return false,
        }
    }
    true
}

const CUISINE: [&str; 7] = ["PPPTSPOPP", "P.......P", "C...P...F", "B...P...F", "A...P...P", "P.......X", "PPDNPPPPG"];

pub struct Cuisinier {
    pub p: Pos2,
    pub dir: Vec2,
    pub tient: Option<Objet>,
    pub couleur: Color32,
}

pub struct Cuisine {
    grille: Vec<Vec<Poste>>,
    objets: Vec<Vec<Option<Objet>>>,
    coupe: Vec<Vec<f32>>,
    joueurs: [Cuisinier; 2],
    commandes: Vec<(usize, f32)>,
    score: i32,
    temps: f32,
    duree: f32,
    prochaine: f32,
    lance: bool,
    dernier: Instant,
    record: i32,
    message: (String, f32),
}

impl Cuisine {
    pub fn new() -> Self {
        let grille: Vec<Vec<Poste>> = CUISINE.iter().map(|l| l.chars().map(|c| match c {
            'P' => Poste::Plan,
            'T' => Poste::Caisse(Ingr::Tomate),
            'S' => Poste::Caisse(Ingr::Salade),
            'O' => Poste::Caisse(Ingr::Oignon),
            'D' => Poste::Caisse(Ingr::Pain),
            'N' => Poste::Caisse(Ingr::Steak),
            'C' | 'B' => Poste::Planche,
            'F' => Poste::Feu,
            'A' => Poste::Assiettes,
            'X' => Poste::Passe,
            'G' => Poste::Poubelle,
            _ => Poste::Sol,
        }).collect()).collect();
        let (h, l) = (grille.len(), grille[0].len());
        let mut objets = vec![vec![None; l]; h];
        // une marmite sur chaque feu
        for y in 0..h {
            for x in 0..l {
                if grille[y][x] == Poste::Feu {
                    objets[y][x] = Some(Objet::Marmite(vec![], 0.0));
                }
            }
        }
        // la ligne du milieu sépare un peu les deux cuisiniers (mais on peut se passer les objets)
        let _ = &mut objets;
        Cuisine { grille, objets, coupe: vec![vec![0.0; l]; h], joueurs: [Cuisinier { p: Pos2::new(2.5, 3.5), dir: Vec2::new(1.0, 0.0), tient: None, couleur: ROSE }, Cuisinier { p: Pos2::new(6.5, 3.5), dir: Vec2::new(-1.0, 0.0), tient: None, couleur: Color32::from_rgb(90, 160, 255) }], commandes: vec![], score: 0, temps: 0.0, duree: 180.0, prochaine: 0.0, lance: false, dernier: Instant::now(), record: charger::<Option<i32>>("cuisine_record").unwrap_or(0), message: (String::new(), 0.0) }
    }

    fn libre(&self, p: Pos2) -> bool {
        let (x, y) = (p.x.floor() as i32, p.y.floor() as i32);
        y >= 0 && x >= 0 && (y as usize) < self.grille.len() && (x as usize) < self.grille[0].len() && self.grille[y as usize][x as usize] == Poste::Sol
    }

    fn deplacer(&mut self, k: usize, d: Vec2, dt: f32) {
        if d == Vec2::ZERO {
            return;
        }
        let d = d.normalized();
        self.joueurs[k].dir = d;
        let v = d * 3.2 * dt;
        let r = 0.3;
        for axe in [Vec2::new(v.x, 0.0), Vec2::new(0.0, v.y)] {
            let n = self.joueurs[k].p + axe;
            let coins = [n + Vec2::new(-r, -r), n + Vec2::new(r, -r), n + Vec2::new(-r, r), n + Vec2::new(r, r)];
            let autre = self.joueurs[1 - k].p;
            if coins.iter().all(|c| self.libre(*c)) && (n - autre).length() > 0.55 {
                self.joueurs[k].p = n;
            }
        }
    }

    /// Case visée (devant le cuisinier).
    fn visee(&self, k: usize) -> (usize, usize) {
        let j = &self.joueurs[k];
        let d = j.dir;
        let d = if d.x.abs() > d.y.abs() { Vec2::new(d.x.signum(), 0.0) } else { Vec2::new(0.0, d.y.signum()) };
        let q = j.p + d * 0.8;
        (q.x.floor().clamp(0.0, (self.grille[0].len() - 1) as f32) as usize, q.y.floor().clamp(0.0, (self.grille.len() - 1) as f32) as usize)
    }

    /// Prendre / poser.
    fn action(&mut self, k: usize) {
        let (x, y) = self.visee(k);
        let poste = self.grille[y][x];
        let tient = self.joueurs[k].tient.take();
        let sur = self.objets[y][x].take();
        let (main, table) = match (poste, tient, sur) {
            (Poste::Caisse(i), None, None) => (Some(Objet::Aliment(Aliment { i, coupe: false, cuisson: 0.0 })), None),
            (Poste::Assiettes, None, None) => (Some(Objet::Assiette(vec![])), None),
            (Poste::Poubelle, Some(Objet::Assiette(_)), s) => (Some(Objet::Assiette(vec![])), s),
            (Poste::Poubelle, Some(Objet::Marmite(..)), s) => (Some(Objet::Marmite(vec![], 0.0)), s),
            (Poste::Poubelle, Some(_), s) => (None, s),
            (Poste::Passe, Some(Objet::Assiette(a)), s) => {
                match self.commandes.iter().position(|(r, _)| conforme(&a, *r)) {
                    Some(c) => {
                        let (r, reste) = self.commandes.remove(c);
                        let gain = 20 + (reste / 6.0) as i32;
                        self.score += gain;
                        self.message = (format!("✅ {} servi : +{gain}", RECETTES[r].0), 2.0);
                    }
                    None => {
                        self.message = ("❌ Personne n'a commandé ça".into(), 2.0);
                        self.score -= 5;
                    }
                }
                (None, s)
            }
            // poser sur un plan, une planche ou un feu vide
            (Poste::Plan | Poste::Planche | Poste::Feu, Some(o), None) => {
                if poste == Poste::Feu && !matches!(o, Objet::Marmite(..)) {
                    (Some(o), None)
                } else {
                    self.coupe[y][x] = 0.0;
                    (None, Some(o))
                }
            }
            // reprendre
            (_, None, Some(o)) => (Some(o), None),
            // ajouter un aliment dans une assiette ou une marmite posée
            (_, Some(Objet::Aliment(a)), Some(Objet::Assiette(mut v))) if v.len() < 3 => {
                v.push(a);
                (None, Some(Objet::Assiette(v)))
            }
            (_, Some(Objet::Aliment(a)), Some(Objet::Marmite(mut v, t))) if v.len() < 3 && a.coupe && matches!(a.i, Ingr::Tomate | Ingr::Oignon) => {
                v.push(a);
                (None, Some(Objet::Marmite(v, t * 0.5)))
            }
            (_, Some(Objet::Aliment(a)), Some(Objet::Marmite(v, t))) if a.i == Ingr::Steak && v.is_empty() => (None, Some(Objet::Marmite(vec![a], t))),
            // verser une marmite dans une assiette
            (_, Some(Objet::Assiette(mut v)), Some(Objet::Marmite(m, t))) if !m.is_empty() && v.len() + m.len() <= 3 => {
                v.extend(m.iter().map(|a| Aliment { cuisson: t, ..*a }));
                (Some(Objet::Assiette(v)), Some(Objet::Marmite(vec![], 0.0)))
            }
            (_, Some(Objet::Marmite(m, t)), Some(Objet::Assiette(mut v))) if !m.is_empty() && v.len() + m.len() <= 3 => {
                v.extend(m.iter().map(|a| Aliment { cuisson: t, ..*a }));
                (Some(Objet::Marmite(vec![], 0.0)), Some(Objet::Assiette(v)))
            }
            (_, Some(Objet::Assiette(mut v)), Some(Objet::Aliment(a))) if v.len() < 3 => {
                v.push(a);
                (Some(Objet::Assiette(v)), None)
            }
            (_, t, s) => (t, s),
        };
        self.joueurs[k].tient = main;
        self.objets[y][x] = table;
    }

    /// Couper (touche maintenue).
    fn couper(&mut self, k: usize, dt: f32) {
        let (x, y) = self.visee(k);
        if self.grille[y][x] != Poste::Planche {
            return;
        }
        if let Some(Objet::Aliment(a)) = &mut self.objets[y][x] {
            if !a.coupe && a.i != Ingr::Steak && a.i != Ingr::Pain {
                self.coupe[y][x] += dt / 1.5;
                if self.coupe[y][x] >= 1.0 {
                    a.coupe = true;
                }
            }
        }
    }

    pub fn avancer(&mut self, dt: f32) {
        self.temps += dt;
        self.message.1 -= dt;
        // cuisson
        for y in 0..self.grille.len() {
            for x in 0..self.grille[0].len() {
                if self.grille[y][x] == Poste::Feu {
                    if let Some(Objet::Marmite(v, t)) = &mut self.objets[y][x] {
                        let plein = if v.first().is_some_and(|a| a.i == Ingr::Steak) { 1 } else { 3 };
                        if v.len() >= plein {
                            *t += dt / 8.0;
                        }
                    }
                }
            }
        }
        // commandes
        for c in &mut self.commandes {
            c.1 -= dt;
        }
        let ratees = self.commandes.iter().filter(|c| c.1 <= 0.0).count() as i32;
        if ratees > 0 {
            self.score -= 10 * ratees;
            self.message = ("⌛ Une commande est partie…".into(), 2.0);
        }
        self.commandes.retain(|c| c.1 > 0.0);
        self.prochaine -= dt;
        if self.prochaine <= 0.0 && self.commandes.len() < 4 {
            self.commandes.push((hasard(RECETTES.len() as u64) as usize, 70.0));
            self.prochaine = 22.0;
        }
        if self.temps >= self.duree {
            self.lance = false;
            if self.score > self.record {
                self.record = self.score;
                enregistrer("cuisine_record", &Some(self.record));
            }
        }
    }
}

fn dessiner_objet(p: &egui::Painter, o: &Objet, c: Pos2, t: f32) {
    let f = FontId::proportional(t);
    match o {
        Objet::Aliment(a) => {
            p.text(c, Align2::CENTER_CENTER, a.i.emoji(), f, Color32::WHITE);
            if a.coupe {
                p.text(c + Vec2::new(t * 0.4, t * 0.3), Align2::CENTER_CENTER, "🔪", FontId::proportional(t * 0.45), Color32::WHITE);
            }
        }
        Objet::Assiette(v) => {
            p.circle_filled(c, t * 0.55, Color32::WHITE);
            p.circle_stroke(c, t * 0.55, Stroke::new(1.0f32, Color32::GRAY));
            for (k, a) in v.iter().enumerate() {
                let q = c + Vec2::angled(k as f32 * 2.1) * t * 0.22;
                p.text(q, Align2::CENTER_CENTER, a.i.emoji(), FontId::proportional(t * 0.5), if a.cuisson >= 1.6 { Color32::DARK_GRAY } else { Color32::WHITE });
            }
        }
        Objet::Marmite(v, cuisson) => {
            p.circle_filled(c, t * 0.5, Color32::from_gray(70));
            for (k, a) in v.iter().enumerate() {
                p.text(c + Vec2::new(k as f32 * t * 0.25 - t * 0.25, 0.0), Align2::CENTER_CENTER, a.i.emoji(), FontId::proportional(t * 0.4), Color32::WHITE);
            }
            if !v.is_empty() {
                let j = Rect::from_min_size(c + Vec2::new(-t * 0.5, t * 0.55), Vec2::new(t, 5.0));
                p.rect_filled(j, 2.0, Color32::BLACK);
                let col = if *cuisson >= 1.6 { Color32::from_gray(40) } else if *cuisson >= 1.0 { if *cuisson > 1.3 { Color32::RED } else { VERT } } else { OR };
                p.rect_filled(Rect::from_min_size(j.min, Vec2::new(t * cuisson.min(1.0), 5.0)), 2.0, col);
                if *cuisson >= 1.6 {
                    p.text(c - Vec2::new(0.0, t * 0.6), Align2::CENTER_CENTER, "🔥", FontId::proportional(t * 0.5), Color32::WHITE);
                }
            }
        }
    }
}

impl Outil for Cuisine {
    fn nom(&self) -> &'static str {
        "🍳 Cuisine à deux"
    }
    fn cat(&self) -> Cat {
        Cat::Fun
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        let dt = pas(&mut self.dernier);
        if self.lance {
            ui.ctx().request_repaint();
            let (d0, d1, a0, a1, c0, c1) = ui.input(|i| {
                let k = |a: Key| i.key_down(a) as i32 as f32;
                let d0 = Vec2::new(k(Key::D) - k(Key::Q).max(k(Key::A)), k(Key::S) - k(Key::Z).max(k(Key::W)));
                let d1 = Vec2::new(k(Key::ArrowRight) - k(Key::ArrowLeft), k(Key::ArrowDown) - k(Key::ArrowUp));
                (d0, d1, i.key_pressed(Key::E), i.key_pressed(Key::Enter), i.key_down(Key::F), i.modifiers.shift || i.key_down(Key::Backspace))
            });
            self.deplacer(0, d0, dt);
            self.deplacer(1, d1, dt);
            if a0 {
                self.action(0);
            }
            if a1 {
                self.action(1);
            }
            if c0 {
                self.couper(0, dt);
            }
            if c1 {
                self.couper(1, dt);
            }
            self.avancer(dt);
        }
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(format!("⭐ {}", self.score)).size(22.0).strong().color(OR));
            ui.label(RichText::new(format!("⏱ {:.0} s", (self.duree - self.temps).max(0.0))).size(20.0));
            ui.weak(format!("record {}", self.record));
            if ui.button(RichText::new(if self.lance { "🔄 Recommencer" } else { "▶ Ouvrir le restaurant" }).size(16.0)).clicked() {
                let rec = self.record;
                *self = Cuisine::new();
                self.record = rec;
                self.lance = true;
            }
        });
        ui.weak("🟪 ZQSD (ou WASD) bouger · E prendre/poser · F couper   |   🟦 flèches bouger · Entrée prendre/poser · Maj couper. Les soupes cuisent quand la marmite a 3 légumes coupés, le steak tout seul. Sers à la passe 🛎.");
        ui.horizontal_wrapped(|ui| {
            for (r, reste) in &self.commandes {
                let (nom, em, contenu) = RECETTES[*r];
                let detail: String = contenu.iter().map(|(i, coupe, cuit)| format!("{}{}{}", i.emoji(), if *coupe { "🔪" } else { "" }, if *cuit { "🔥" } else { "" })).collect::<Vec<_>>().join(" ");
                ui.group(|ui| {
                    ui.label(RichText::new(format!("{em} {nom}")).strong());
                    ui.label(detail);
                    ui.add(egui::ProgressBar::new(reste / 70.0).desired_width(120.0).fill(if *reste < 20.0 { Color32::RED } else { VERT }));
                });
            }
        });
        if self.message.1 > 0.0 {
            ui.label(RichText::new(&self.message.0).size(16.0));
        }
        let (lw, lh) = (self.grille[0].len(), self.grille.len());
        let c = (ui.available_width() / lw as f32).min((ui.available_height() - 4.0) / lh as f32).clamp(36.0, 90.0);
        let (r, p) = ui.allocate_painter(Vec2::new(c * lw as f32, c * lh as f32), Sense::hover());
        let o = r.rect.min;
        for y in 0..lh {
            for x in 0..lw {
                let cr = Rect::from_min_size(o + Vec2::new(x as f32 * c, y as f32 * c), Vec2::splat(c));
                let (fond, s) = match self.grille[y][x] {
                    Poste::Sol => (if (x + y) % 2 == 0 { Color32::from_rgb(220, 215, 200) } else { Color32::from_rgb(205, 200, 185) }, ""),
                    Poste::Plan => (Color32::from_rgb(150, 110, 80), ""),
                    Poste::Caisse(i) => (Color32::from_rgb(120, 85, 55), i.emoji()),
                    Poste::Planche => (Color32::from_rgb(190, 150, 100), "🔪"),
                    Poste::Feu => (Color32::from_rgb(60, 60, 70), "🔥"),
                    Poste::Assiettes => (Color32::from_rgb(150, 110, 80), "🍽"),
                    Poste::Passe => (Color32::from_rgb(90, 140, 200), "🛎"),
                    Poste::Poubelle => (Color32::from_gray(80), "🗑"),
                };
                p.rect_filled(cr, 2.0, fond);
                if !s.is_empty() && self.objets[y][x].is_none() {
                    p.text(cr.center(), Align2::CENTER_CENTER, s, FontId::proportional(c * 0.45), Color32::from_white_alpha(160));
                }
                if let Some(ob) = &self.objets[y][x] {
                    dessiner_objet(&p, ob, cr.center(), c * 0.6);
                }
                if self.grille[y][x] == Poste::Planche && self.coupe[y][x] > 0.0 && self.coupe[y][x] < 1.0 {
                    p.rect_filled(Rect::from_min_size(cr.left_bottom() - Vec2::new(0.0, 6.0), Vec2::new(c * self.coupe[y][x], 5.0)), 0.0, VERT);
                }
            }
        }
        for (k, j) in self.joueurs.iter().enumerate() {
            let q = o + j.p.to_vec2() * c;
            let (vx, vy) = self.visee(k);
            p.rect_stroke(Rect::from_min_size(o + Vec2::new(vx as f32 * c, vy as f32 * c), Vec2::splat(c)), 2.0, Stroke::new(2.0f32, j.couleur.gamma_multiply(0.7)), egui::StrokeKind::Inside);
            p.circle_filled(q, c * 0.3, j.couleur);
            p.circle_filled(q + j.dir * c * 0.18, c * 0.08, Color32::WHITE);
            p.text(q - Vec2::new(0.0, c * 0.2), Align2::CENTER_CENTER, "👨‍🍳", FontId::proportional(c * 0.3), Color32::WHITE);
            if let Some(ob) = &j.tient {
                dessiner_objet(&p, ob, q + j.dir * c * 0.35, c * 0.45);
            }
        }
        if !self.lance && self.temps > 0.0 {
            p.rect_filled(r.rect, 0.0, Color32::from_black_alpha(140));
            p.text(r.rect.center(), Align2::CENTER_CENTER, format!("Service terminé : {} points", self.score), FontId::proportional(36.0), Color32::WHITE);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oie() {
        assert_eq!(coup_oie(0, 6, 3, true).0, 26);
        assert_eq!(coup_oie(0, 4, 5, true).0, 53);
        assert_eq!(coup_oie(0, 3, 3, false).0, 12); // le pont
        assert_eq!(coup_oie(1, 2, 2, false).0, 13); // oie en 5 → 9 (oie) → 13
        assert_eq!(coup_oie(60, 3, 3, false).0, 60); // 66 → recule à 60
        assert_eq!(coup_oie(50, 4, 4, false).0, 0); // 58 : tête de mort
        let cases: std::collections::HashSet<(i32, i32)> = (0..=63).map(case_spirale).collect();
        assert_eq!(cases.len(), 64);
    }

    #[test]
    fn chevaux() {
        let t = tour_chevaux();
        assert_eq!(t.len(), 52);
        let uniques: std::collections::HashSet<_> = t.iter().collect();
        assert_eq!(uniques.len(), 52);
        assert!(t.windows(2).all(|w| (w[0].0 - w[1].0).abs() + (w[0].1 - w[1].1).abs() <= 2));
        assert_eq!(t[13], (1, 8));
        assert_eq!(t[26], (8, 13));
        assert_eq!(t[39], (13, 6));
        assert_eq!(bouger_cheval(-1, 5), None);
        assert_eq!(bouger_cheval(-1, 6), Some(0));
        assert_eq!(bouger_cheval(53, 4), None);
        assert_eq!(case_absolue(1, 0), Some(13));
        // une partie entre ordinateurs se termine
        let mut j = JeuxPlateau::new();
        j.jeu = Jeu::Chevaux;
        j.nb = 4;
        j.nouvelle();
        for _ in 0..20_000 {
            if j.gagnant.is_some() {
                break;
            }
            if !j.lance {
                j.lancer_chevaux();
            } else if let Some(c) = j.choix_ordi() {
                j.jouer_cheval(c);
            }
        }
        assert!(j.gagnant.is_some());
    }

    #[test]
    fn recettes() {
        let a = |i, coupe, cuisson| Aliment { i, coupe, cuisson };
        assert!(conforme(&[a(Ingr::Tomate, true, 0.0), a(Ingr::Salade, true, 0.0)], 0));
        assert!(!conforme(&[a(Ingr::Tomate, false, 0.0), a(Ingr::Salade, true, 0.0)], 0));
        assert!(conforme(&[a(Ingr::Tomate, true, 1.2); 3], 1));
        assert!(!conforme(&[a(Ingr::Tomate, true, 1.8); 3], 1));
        assert!(conforme(&[a(Ingr::Pain, false, 0.0), a(Ingr::Steak, false, 1.1), a(Ingr::Salade, true, 0.0)], 3));
    }

    #[test]
    fn cuisine_salade() {
        let mut c = Cuisine::new();
        // le cuisinier 0 prend une salade dans la caisse (en haut, colonne 4)
        c.joueurs[0].p = Pos2::new(4.5, 1.5);
        c.joueurs[0].dir = Vec2::new(0.0, -1.0);
        c.action(0);
        assert!(matches!(c.joueurs[0].tient, Some(Objet::Aliment(Aliment { i: Ingr::Salade, .. }))));
        // la pose sur la planche (colonne 0, ligne 2) et la coupe
        c.joueurs[0].p = Pos2::new(1.5, 2.5);
        c.joueurs[0].dir = Vec2::new(-1.0, 0.0);
        c.action(0);
        for _ in 0..100 {
            c.couper(0, 0.02);
        }
        assert!(matches!(c.objets[2][0], Some(Objet::Aliment(Aliment { coupe: true, .. }))));
    }
}
