//! Salle d'arcade, jeux 4 : course d'escargots, pyramide piégée, ninja des murs, toupies, bulldozer,
//! tir aux canards, rodéo, tour en équilibre, dérapage, pompier, livreur de pizzas, duel de cow-boys.
use crate::arcade::*;
use eframe::egui::{Color32, Key};
use std::f32::consts::TAU;

pub fn liste() -> Vec<Def> {
    vec![
        Def { nom: "🐌 Course d'escargots", aide: "Choisis ton escargot avec ← → et parie avec ↑ ↓, Espace pour lancer la course. Ne tombe pas à zéro pièce !", creer: || Box::new(Escargots::new()) },
        Def { nom: "🔺 Pyramide piégée", aide: "Flèches ou ZQSD pour avancer case par case jusqu'à la sortie. Pics, fléchettes et boulets !", creer: || Box::new(Pyramide::new()) },
        Def { nom: "🥷 Ninja des murs", aide: "Espace ou clic pour sauter d'un mur à l'autre. Évite les pics et les oiseaux.", creer: || Box::new(NinjaMurs::new()) },
        Def { nom: "🌀 Toupies", aide: "Flèches ou ZQSD pour pousser ta toupie. Cogne les autres pour les faire ralentir ou sortir.", creer: || Box::new(Toupies::new()) },
        Def { nom: "🚜 Bulldozer", aide: "Flèches ou ZQSD : pousse toutes les caisses sur les croix. R pour recommencer le niveau, N pour passer.", creer: || Box::new(Bulldozer::new()) },
        Def { nom: "🦆 Tir aux canards", aide: "Clique sur les canards. 3 cartouches par canard.", creer: || Box::new(Canards::new()) },
        Def { nom: "🐂 Rodéo", aide: "Le taureau te jette d'un côté : appuie sur la flèche de l'autre côté pour rester au centre.", creer: || Box::new(Rodeo::new()) },
        Def { nom: "🏗 Tour en équilibre", aide: "Clic ou Espace pour lâcher le bloc. Ce qui dépasse tombe : vise bien pour monter haut.", creer: || Box::new(TourEquilibre::new()) },
        Def { nom: "🚗 Dérapage", aide: "↑ accélère, ← → tourne. Dérape en travers pour marquer des points, sans toucher les plots. 60 secondes.", creer: || Box::new(Derapage::new()) },
        Def { nom: "🚒 Pompier", aide: "Flèches pour bouger, clic tenu pour arroser vers la souris. Recharge l'eau à la borne bleue.", creer: || Box::new(Pompier::new()) },
        Def { nom: "🍕 Livreur de pizzas", aide: "Flèches pour pédaler. Prends les pizzas à la pizzeria et livre la maison qui clignote avant qu'elles refroidissent.", creer: || Box::new(Livreur::new()) },
        Def { nom: "🤠 Duel de cow-boys", aide: "Attends « FEU ! » puis appuie le plus vite possible (Espace ou clic). À deux : J1 Espace, J2 Entrée.", creer: || Box::new(Duel::new()) },
    ]
}

// ---------------- Course d'escargots ----------------

pub struct Escargots {
    pieces: i64,
    choix: usize,
    mise: i64,
    pos: [f32; 6],
    elan: [f32; 6],
    course: bool,
    gagnant: Option<usize>,
    message: String,
}

const COULEURS_ESC: [Color32; 6] = [Color32::from_rgb(230, 70, 80), Color32::from_rgb(255, 170, 40), Color32::from_rgb(240, 220, 60), Color32::from_rgb(80, 200, 100), Color32::from_rgb(70, 140, 240), Color32::from_rgb(180, 90, 230)];
const NOMS_ESC: [&str; 6] = ["Turbo", "Bavette", "Coquille", "Limace Jr", "Fusée", "Mollo"];

impl Escargots {
    pub fn new() -> Self {
        Escargots { pieces: 100, choix: 0, mise: 10, pos: [0.0; 6], elan: [0.0; 6], course: false, gagnant: None, message: "Choisis ton escargot et ta mise".into() }
    }
}

impl Jeu for Escargots {
    fn maj(&mut self, dt: f32, e: &Entree) {
        if !self.course {
            if e.solo.appui[0] {
                self.choix = (self.choix + 5) % 6;
            }
            if e.solo.appui[1] {
                self.choix = (self.choix + 1) % 6;
            }
            if e.solo.appui[2] {
                self.mise = (self.mise + 10).min(self.pieces);
            }
            if e.solo.appui[3] {
                self.mise = (self.mise - 10).max(10);
            }
            if let (Some(s), true) = (e.souris, e.clic) {
                if s.x < 520.0 {
                    let k = ((s.y - 60.0) / 52.0).floor();
                    if (0.0..6.0).contains(&k) {
                        self.choix = k as usize;
                    }
                }
            }
            self.mise = self.mise.min(self.pieces).max(1);
            if e.solo.action() {
                self.course = true;
                self.pos = [0.0; 6];
                self.gagnant = None;
            }
            return;
        }
        for k in 0..6 {
            self.elan[k] -= dt;
            if self.elan[k] <= 0.0 && rnd() < dt * 0.8 {
                self.elan[k] = entre(0.3, 1.0);
            }
            let v = if self.elan[k] > 0.0 { entre(40.0, 90.0) } else { entre(8.0, 26.0) };
            self.pos[k] += v * dt;
        }
        if let Some(k) = (0..6).find(|k| self.pos[*k] >= 460.0) {
            self.course = false;
            self.gagnant = Some(k);
            if k == self.choix {
                self.pieces += self.mise * 5;
                self.message = format!("{} gagne ! Tu remportes {} pièces", NOMS_ESC[k], self.mise * 5);
            } else {
                self.pieces -= self.mise;
                self.message = format!("{} gagne. Tu perds {} pièces", NOMS_ESC[k], self.mise);
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(120, 180, 90));
        for k in 0..6 {
            let y = 60.0 + k as f32 * 52.0;
            t.rect(40.0, y, 480.0, 46.0, if k % 2 == 0 { rgb(110, 170, 80) } else { rgb(100, 160, 75) });
            if k == self.choix {
                t.cadre(40.0, y, 480.0, 46.0, 3.0, rgb(255, 230, 0));
            }
            let x = 50.0 + self.pos[k];
            t.rect_rond(x - 4.0, y + 28.0, 36.0, 10.0, 5.0, rgb(220, 200, 160));
            t.rond(x + 14.0, y + 22.0, 13.0, COULEURS_ESC[k]);
            t.cercle(x + 14.0, y + 22.0, 7.0, 2.0, Color32::from_black_alpha(80));
            t.trait_(x + 30.0, y + 30.0, x + 36.0, y + 14.0, 2.0, rgb(220, 200, 160));
            t.texte_g(530.0, y + 23.0, NOMS_ESC[k], 14.0, Color32::BLACK);
        }
        t.rect(510.0, 60.0, 4.0, 312.0, Color32::WHITE);
        t.texte_g(40.0, 25.0, &format!("💰 {} pièces · mise {} sur {} (paie ×5)", self.pieces, self.mise, NOMS_ESC[self.choix]), 16.0, Color32::BLACK);
        t.texte(320.0, 388.0, &self.message, 14.0, Color32::BLACK);
    }
    fn score(&self) -> i64 {
        self.pieces
    }
    fn fini(&self) -> bool {
        self.pieces <= 0
    }
}

// ---------------- Pyramide piégée ----------------

const PW: usize = 19;
const PH: usize = 12;

pub struct Pyramide {
    /// '#' mur, '.' sol, '^' pics, 'S' sortie, '>' lanceur de fléchettes, 'o' trésor
    carte: Vec<Vec<u8>>,
    x: usize,
    y: usize,
    temps: f32,
    fleches: Vec<(f32, f32, f32)>,
    boulets: Vec<(f32, f32, f32)>,
    vies: u32,
    niveau: u32,
    score: i64,
    abri: f32,
}

impl Pyramide {
    pub fn new() -> Self {
        let mut p = Pyramide { carte: vec![], x: 1, y: 1, temps: 0.0, fleches: vec![], boulets: vec![], vies: 3, niveau: 0, score: 0, abri: 1.5 };
        p.niveau_suivant();
        p
    }
    fn niveau_suivant(&mut self) {
        self.niveau += 1;
        // labyrinthe par creusement
        let mut c = vec![vec![b'#'; PW]; PH];
        let mut pile = vec![(1usize, 1usize)];
        c[1][1] = b'.';
        while let Some(&(x, y)) = pile.last() {
            let mut voisins = vec![];
            for (dx, dy) in [(2i32, 0i32), (-2, 0), (0, 2), (0, -2)] {
                let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                if nx > 0 && ny > 0 && (nx as usize) < PW - 1 && (ny as usize) < PH - 1 && c[ny as usize][nx as usize] == b'#' {
                    voisins.push((nx as usize, ny as usize));
                }
            }
            if voisins.is_empty() {
                pile.pop();
            } else {
                let (nx, ny) = voisins[de(voisins.len())];
                c[(y + ny) / 2][(x + nx) / 2] = b'.';
                c[ny][nx] = b'.';
                pile.push((nx, ny));
            }
        }
        // quelques trous en plus pour des chemins multiples
        for _ in 0..12 {
            let (x, y) = (1 + de(PW - 2), 1 + de(PH - 2));
            c[y][x] = b'.';
        }
        let n = 4 + self.niveau as usize * 2;
        for _ in 0..n {
            let (x, y) = (1 + de(PW - 2), 1 + de(PH - 2));
            if c[y][x] == b'.' && x + y > 3 {
                c[y][x] = if rnd() < 0.5 { b'^' } else { b'o' };
            }
        }
        for y in 1..PH - 1 {
            if y > 2 && rnd() < 0.15 + self.niveau as f32 * 0.03 && c[y][1] == b'.' {
                c[y][0] = b'>';
            }
        }
        c[PH - 2][PW - 2] = b'S';
        c[1][1] = b'.';
        self.carte = c;
        self.x = 1;
        self.y = 1;
        self.fleches.clear();
        let sols: Vec<(usize, usize)> = (3..PH - 1).flat_map(|y| (1..PW - 1).map(move |x| (x, y))).filter(|&(x, y)| self.carte[y][x] == b'.').collect();
        self.boulets = (0..self.niveau.min(4)).filter_map(|_| sols.get(de(sols.len().max(1)))).map(|&(x, y)| (x as f32, y as f32, if rnd() < 0.5 { 1.0 } else { -1.0 })).collect();
    }
    fn pics_sortis(&self) -> bool {
        (self.temps * 0.8).fract() < 0.4
    }
    fn blesse(&mut self) {
        if self.abri > 0.0 {
            return;
        }
        self.abri = 1.5;
        self.vies = self.vies.saturating_sub(1);
        self.x = 1;
        self.y = 1;
    }
}

impl Jeu for Pyramide {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.temps += dt;
        self.abri -= dt;
        let m = e.solo;
        let (dx, dy): (i32, i32) = if m.appui[0] { (-1, 0) } else if m.appui[1] { (1, 0) } else if m.appui[2] { (0, -1) } else if m.appui[3] { (0, 1) } else { (0, 0) };
        if dx != 0 || dy != 0 {
            let (nx, ny) = ((self.x as i32 + dx) as usize, (self.y as i32 + dy) as usize);
            if self.carte[ny][nx] != b'#' && self.carte[ny][nx] != b'>' {
                self.x = nx;
                self.y = ny;
            }
        }
        match self.carte[self.y][self.x] {
            b'o' => {
                self.score += 25;
                self.carte[self.y][self.x] = b'.';
            }
            b'S' => {
                self.score += 100 + self.niveau as i64 * 20;
                self.niveau_suivant();
                return;
            }
            b'^' if self.pics_sortis() => {
                self.blesse();
                return;
            }
            _ => {}
        }
        // lanceurs de fléchettes
        for y in 0..PH {
            if self.carte[y][0] == b'>' && rnd() < dt * 0.4 {
                self.fleches.push((0.5, y as f32, 6.0));
            }
        }
        for f in &mut self.fleches {
            f.0 += f.2 * dt;
            let cx = f.0 as usize;
            if cx >= PW || self.carte[f.1 as usize][cx.min(PW - 1)] == b'#' && cx > 0 {
                f.2 = 0.0;
            }
        }
        self.fleches.retain(|f| f.2 > 0.0);
        for b in &mut self.boulets {
            b.0 += b.2 * 3.0 * dt;
            let devant = (b.0 + b.2 * 0.5).round().clamp(0.0, PW as f32 - 1.0) as usize;
            if b.0 < 1.0 || b.0 > PW as f32 - 2.0 || self.carte[b.1.round() as usize][devant] == b'#' {
                b.2 = -b.2;
            }
        }
        let moi = (self.x as f32, self.y as f32);
        let touche = self.fleches.iter().any(|f| (f.0 - moi.0).abs() < 0.5 && (f.1 - moi.1).abs() < 0.1) || self.boulets.iter().any(|b| (b.0 - moi.0).abs() < 0.6 && (b.1.round() - moi.1).abs() < 0.1);
        if touche {
            self.blesse();
        }
    }
    fn dessiner(&self, t: &Toile) {
        let c = 30.0;
        let (ox, oy) = ((L - PW as f32 * c) / 2.0, 22.0);
        t.fond(rgb(40, 28, 16));
        for (y, ligne) in self.carte.iter().enumerate() {
            for (x, v) in ligne.iter().enumerate() {
                let (px, py) = (ox + x as f32 * c, oy + y as f32 * c);
                match v {
                    b'#' => t.rect(px, py, c, c, rgb(200, 160, 90)),
                    b'>' => {
                        t.rect(px, py, c, c, rgb(170, 130, 70));
                        t.rond(px + c - 4.0, py + c / 2.0, 4.0, Color32::BLACK);
                    }
                    _ => {
                        t.rect(px, py, c, c, rgb(90, 66, 40));
                        match v {
                            b'^' => {
                                let h = if self.pics_sortis() { 12.0 } else { 3.0 };
                                for k in 0..3 {
                                    let x0 = px + 4.0 + k as f32 * 8.0;
                                    t.poly(&[(x0, py + c - 6.0), (x0 + 4.0, py + c - 6.0 - h), (x0 + 8.0, py + c - 6.0)], gris(200));
                                }
                            }
                            b'o' => t.rond(px + c / 2.0, py + c / 2.0, 7.0, rgb(255, 210, 40)),
                            b'S' => t.texte(px + c / 2.0, py + c / 2.0, "🚪", 20.0, Color32::WHITE),
                            _ => {}
                        }
                    }
                }
            }
        }
        for f in &self.fleches {
            let (px, py) = (ox + f.0 * c + c / 2.0, oy + f.1 * c + c / 2.0);
            t.trait_(px - 10.0, py, px + 6.0, py, 2.0, gris(230));
        }
        for b in &self.boulets {
            t.rond(ox + b.0 * c + c / 2.0, oy + b.1.round() * c + c / 2.0, 12.0, gris(90));
        }
        let (px, py) = (ox + self.x as f32 * c + c / 2.0, oy + self.y as f32 * c + c / 2.0);
        t.rond(px, py, 10.0, rgb(80, 180, 255));
        t.rect(px - 10.0, py - 12.0, 20.0, 5.0, rgb(140, 90, 40));
        t.texte(320.0, 11.0, &format!("Niveau {} · ❤ {}", self.niveau, self.vies), 14.0, Color32::WHITE);
    }
    fn score(&self) -> i64 {
        self.score
    }
    fn fini(&self) -> bool {
        self.vies == 0
    }
}

// ---------------- Ninja des murs ----------------

pub struct NinjaMurs {
    cote: f32,
    x: f32,
    saut: Option<f32>,
    montee: f32,
    obstacles: Vec<(f32, u8)>, // hauteur monde, 0 pics à gauche, 1 pics à droite, 2 oiseau
    oiseaux: Vec<(f32, f32, f32)>,
    mort: bool,
}

const MUR_G: f32 = 220.0;
const MUR_D: f32 = 420.0;

impl NinjaMurs {
    pub fn new() -> Self {
        NinjaMurs { cote: -1.0, x: MUR_G + 12.0, saut: None, montee: 0.0, obstacles: vec![], oiseaux: vec![], mort: false }
    }
}

impl Jeu for NinjaMurs {
    fn maj(&mut self, dt: f32, e: &Entree) {
        let v = 160.0 + self.montee / 40.0;
        self.montee += v * dt;
        if self.saut.is_none() && (e.solo.action() || e.clic) {
            self.saut = Some(0.0);
        }
        if let Some(s) = &mut self.saut {
            *s += dt / 0.35;
            let depart = if self.cote < 0.0 { MUR_G + 12.0 } else { MUR_D - 12.0 };
            let arrivee = if self.cote < 0.0 { MUR_D - 12.0 } else { MUR_G + 12.0 };
            self.x = depart + (arrivee - depart) * s.min(1.0);
            if *s >= 1.0 {
                self.saut = None;
                self.cote = -self.cote;
            }
        }
        let haut = self.obstacles.last().map(|o| o.0).unwrap_or(self.montee + 200.0);
        if haut < self.montee + H + 100.0 {
            let y = haut + entre(110.0, 200.0);
            let sorte = if rnd() < 0.2 { 2 } else { de(2) as u8 };
            self.obstacles.push((y, sorte));
            if sorte == 2 {
                self.oiseaux.push((y, if rnd() < 0.5 { MUR_G } else { MUR_D }, if rnd() < 0.5 { 90.0 } else { -90.0 }));
            }
        }
        for o in &mut self.oiseaux {
            o.1 += o.2 * dt;
            if o.1 < MUR_G + 15.0 || o.1 > MUR_D - 15.0 {
                o.2 = -o.2;
            }
        }
        let y_moi = self.montee + 100.0;
        let mur = if self.saut.is_some() { 2 } else if self.cote < 0.0 { 0 } else { 1 };
        for o in &self.obstacles {
            if o.1 < 2 && o.1 == mur && (o.0 - y_moi).abs() < 26.0 {
                self.mort = true;
            }
        }
        for o in &self.oiseaux {
            if (o.0 - y_moi).abs() < 18.0 && (o.1 - self.x).abs() < 20.0 {
                self.mort = true;
            }
        }
        self.obstacles.retain(|o| o.0 > self.montee - 50.0);
        self.oiseaux.retain(|o| o.0 > self.montee - 50.0);
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(30, 30, 60));
        t.rect(MUR_G - 60.0, 0.0, 60.0, H, rgb(90, 70, 60));
        t.rect(MUR_D, 0.0, 60.0, H, rgb(90, 70, 60));
        let ecran = |y: f32| H - (y - self.montee);
        for k in 0..12 {
            let y = ecran(((self.montee / 40.0).floor() + k as f32) * 40.0);
            t.trait_(MUR_G - 60.0, y, MUR_G, y, 1.0, rgb(70, 55, 45));
            t.trait_(MUR_D, y, MUR_D + 60.0, y, 1.0, rgb(70, 55, 45));
        }
        for o in &self.obstacles {
            let y = ecran(o.0);
            match o.1 {
                0 => t.poly(&[(MUR_G, y - 16.0), (MUR_G + 22.0, y), (MUR_G, y + 16.0)], gris(200)),
                1 => t.poly(&[(MUR_D, y - 16.0), (MUR_D - 22.0, y), (MUR_D, y + 16.0)], gris(200)),
                _ => {}
            }
        }
        for o in &self.oiseaux {
            let y = ecran(o.0);
            t.rond(o.1, y, 10.0, rgb(220, 60, 60));
            t.poly(&[(o.1 - 4.0, y - 4.0), (o.1 - 16.0, y - 14.0), (o.1 + 2.0, y - 6.0)], rgb(180, 40, 40));
        }
        let y = ecran(self.montee + 100.0);
        t.rond(self.x, y, 11.0, rgb(20, 20, 20));
        t.rect(self.x - 10.0, y - 4.0, 20.0, 4.0, rgb(220, 40, 40));
        t.texte(320.0, 20.0, &format!("{:.0} m", self.montee / 20.0), 18.0, Color32::WHITE);
    }
    fn score(&self) -> i64 {
        (self.montee / 20.0) as i64
    }
    fn fini(&self) -> bool {
        self.mort
    }
}

// ---------------- Toupies ----------------

struct Toupie {
    p: (f32, f32),
    v: (f32, f32),
    tours: f32,
    angle: f32,
    couleur: Color32,
}

pub struct Toupies {
    t: Vec<Toupie>,
    manche: u32,
    gagnees: i64,
    pause: f32,
}

const BOL: f32 = 175.0;

impl Toupies {
    pub fn new() -> Self {
        let mut t = Toupies { t: vec![], manche: 0, gagnees: 0, pause: 0.0 };
        t.manche();
        t
    }
    fn manche(&mut self) {
        self.manche += 1;
        let couleurs = [rgb(255, 80, 120), rgb(80, 160, 255), rgb(255, 200, 60), rgb(120, 220, 120)];
        let n = (2 + self.manche).min(4);
        self.t = (0..n as usize).map(|k| {
            let a = k as f32 / n as f32 * TAU;
            Toupie { p: (320.0 + a.cos() * 120.0, 200.0 + a.sin() * 120.0), v: (0.0, 0.0), tours: 1.0, angle: 0.0, couleur: couleurs[k] }
        }).collect();
    }
    fn vivante(t: &Toupie) -> bool {
        t.tours > 0.0 && dist(t.p, (320.0, 200.0)) < BOL + 10.0
    }
}

impl Jeu for Toupies {
    fn maj(&mut self, dt: f32, e: &Entree) {
        if self.pause > 0.0 {
            self.pause -= dt;
            if self.pause <= 0.0 {
                self.manche();
            }
            return;
        }
        let n = self.t.len();
        let positions: Vec<(f32, f32, bool)> = self.t.iter().map(|t| (t.p.0, t.p.1, Self::vivante(t))).collect();
        for (k, to) in self.t.iter_mut().enumerate() {
            if !Self::vivante(to) {
                continue;
            }
            let (ax, ay) = if k == 0 {
                (e.solo.ax(), e.solo.ay())
            } else {
                let cible = positions.iter().enumerate().filter(|(j, p)| *j != k && p.2).map(|(_, p)| (p.0, p.1)).min_by(|a, b| dist(*a, to.p).partial_cmp(&dist(*b, to.p)).unwrap());
                match cible {
                    Some(c) => {
                        let (dx, dy) = (c.0 - to.p.0, c.1 - to.p.1);
                        let n = (dx * dx + dy * dy).sqrt().max(1.0);
                        (dx / n * 0.7, dy / n * 0.7)
                    }
                    None => (0.0, 0.0),
                }
            };
            // le bol ramène vers le centre
            let (cx, cy) = (320.0 - to.p.0, 200.0 - to.p.1);
            to.v.0 += (ax * 220.0 + cx * 2.2) * dt;
            to.v.1 += (ay * 220.0 + cy * 2.2) * dt;
            to.v.0 *= 0.99;
            to.v.1 *= 0.99;
            to.p.0 += to.v.0 * dt;
            to.p.1 += to.v.1 * dt;
            to.tours -= dt * 0.02;
            to.angle += to.tours * 20.0 * dt;
        }
        for i in 0..n {
            for j in i + 1..n {
                if !Self::vivante(&self.t[i]) || !Self::vivante(&self.t[j]) {
                    continue;
                }
                let d = dist(self.t[i].p, self.t[j].p);
                if d < 40.0 && d > 0.01 {
                    let nn = ((self.t[j].p.0 - self.t[i].p.0) / d, (self.t[j].p.1 - self.t[i].p.1) / d);
                    let rel = (self.t[i].v.0 - self.t[j].v.0) * nn.0 + (self.t[i].v.1 - self.t[j].v.1) * nn.1;
                    if rel > 0.0 {
                        // la toupie qui tourne le plus vite pousse plus fort
                        let fi = 1.0 + self.t[i].tours;
                        let fj = 1.0 + self.t[j].tours;
                        self.t[i].v.0 -= rel * nn.0 * fj;
                        self.t[i].v.1 -= rel * nn.1 * fj;
                        self.t[j].v.0 += rel * nn.0 * fi;
                        self.t[j].v.1 += rel * nn.1 * fi;
                        let choc = rel / 2000.0;
                        self.t[i].tours -= choc * fj;
                        self.t[j].tours -= choc * fi;
                    }
                    let p = (40.0 - d) / 2.0;
                    self.t[i].p.0 -= nn.0 * p;
                    self.t[i].p.1 -= nn.1 * p;
                    self.t[j].p.0 += nn.0 * p;
                    self.t[j].p.1 += nn.1 * p;
                }
            }
        }
        let vivantes: Vec<usize> = (0..n).filter(|k| Self::vivante(&self.t[*k])).collect();
        if !Self::vivante(&self.t[0]) {
            self.pause = -1.0;
        } else if vivantes.len() == 1 {
            self.gagnees += 1;
            self.t[0].tours = (self.t[0].tours + 0.3).min(1.0);
            self.pause = 1.5;
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(30, 30, 36));
        t.rond(320.0, 200.0, BOL + 14.0, rgb(160, 160, 170));
        t.rond(320.0, 200.0, BOL, rgb(200, 200, 210));
        t.rond(320.0, 200.0, BOL * 0.6, rgb(190, 190, 200));
        for to in &self.t {
            if !Self::vivante(to) {
                continue;
            }
            t.rond(to.p.0, to.p.1, 20.0, to.couleur);
            for k in 0..3 {
                let a = to.angle + k as f32 * TAU / 3.0;
                t.trait_(to.p.0, to.p.1, to.p.0 + a.cos() * 18.0, to.p.1 + a.sin() * 18.0, 3.0, Color32::from_black_alpha(90));
            }
            t.rond(to.p.0, to.p.1, 4.0, Color32::WHITE);
            t.jauge(to.p.0 - 18.0, to.p.1 - 30.0, 36.0, 4.0, to.tours, rgb(80, 230, 80));
        }
        t.texte(320.0, 16.0, &format!("Manche {} · ta toupie est la rose", self.manche), 15.0, Color32::WHITE);
    }
    fn score(&self) -> i64 {
        self.gagnees
    }
    fn fini(&self) -> bool {
        self.pause < 0.0
    }
}

// ---------------- Bulldozer (caisses à pousser) ----------------

const NIVEAUX_BULL: [&str; 6] = [
    "#######\n#.....#\n#.$.$.#\n#..@..#\n#.*.*.#\n#.....#\n#######",
    "########\n#..x...#\n#.$$...#\n#.@#x..#\n#......#\n########",
    "  #####\n###...#\n#x@$..#\n###.$x#\n#x##$.#\n#.#.x.##\n#$.*$$x#\n#...x..#\n########",
    "########\n#......#\n#.#$$#.#\n#.x@.x.#\n#.#xx#.#\n#..$$..#\n########",
    "#########\n#...#...#\n#.$.x.$.#\n#.#x@x#.#\n#.$.x.$.#\n#...#...#\n#########",
    "  ######\n  #....#\n###$$$.#\n#@.$xx.#\n#.$xxx##\n####..#\n   ####",
];

pub struct Bulldozer {
    niveau: usize,
    murs: Vec<Vec<bool>>,
    cibles: Vec<(i32, i32)>,
    caisses: Vec<(i32, i32)>,
    moi: (i32, i32),
    coups: u32,
    score: i64,
    dir: (i32, i32),
}

impl Bulldozer {
    pub fn new() -> Self {
        let mut b = Bulldozer { niveau: 0, murs: vec![], cibles: vec![], caisses: vec![], moi: (0, 0), coups: 0, score: 0, dir: (1, 0) };
        b.charger();
        b
    }
    fn charger(&mut self) {
        let texte = NIVEAUX_BULL[self.niveau % NIVEAUX_BULL.len()];
        self.murs.clear();
        self.cibles.clear();
        self.caisses.clear();
        self.coups = 0;
        for (y, l) in texte.lines().enumerate() {
            let mut ligne = vec![];
            for (x, c) in l.chars().enumerate() {
                let p = (x as i32, y as i32);
                ligne.push(c == '#');
                match c {
                    '@' => self.moi = p,
                    '$' => self.caisses.push(p),
                    'x' => self.cibles.push(p),
                    '*' => {
                        self.caisses.push(p);
                        self.cibles.push(p);
                    }
                    _ => {}
                }
            }
            self.murs.push(ligne);
        }
        // équilibre caisses / cibles si un niveau en a trop
        while self.cibles.len() > self.caisses.len() {
            self.cibles.pop();
        }
        while self.caisses.len() > self.cibles.len() {
            self.caisses.pop();
        }
    }
    fn mur(&self, p: (i32, i32)) -> bool {
        p.1 < 0 || p.0 < 0 || self.murs.get(p.1 as usize).and_then(|l| l.get(p.0 as usize)).copied().unwrap_or(true)
    }
}

impl Jeu for Bulldozer {
    fn maj(&mut self, _dt: f32, e: &Entree) {
        if e.appuie(Key::R) {
            self.charger();
            return;
        }
        if e.appuie(Key::N) {
            self.niveau += 1;
            self.charger();
            return;
        }
        let m = e.solo;
        let d = if m.appui[0] { (-1, 0) } else if m.appui[1] { (1, 0) } else if m.appui[2] { (0, -1) } else if m.appui[3] { (0, 1) } else { return };
        self.dir = d;
        let n = (self.moi.0 + d.0, self.moi.1 + d.1);
        if self.mur(n) {
            return;
        }
        if let Some(i) = self.caisses.iter().position(|c| *c == n) {
            let n2 = (n.0 + d.0, n.1 + d.1);
            if self.mur(n2) || self.caisses.contains(&n2) {
                return;
            }
            self.caisses[i] = n2;
        }
        self.moi = n;
        self.coups += 1;
        if self.caisses.iter().all(|c| self.cibles.contains(c)) {
            self.score += (200 - self.coups as i64).max(20);
            self.niveau += 1;
            self.charger();
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(60, 50, 40));
        let h = self.murs.len() as f32;
        let w = self.murs.iter().map(|l| l.len()).max().unwrap_or(1) as f32;
        let c = (340.0 / h).min(560.0 / w).min(44.0);
        let (ox, oy) = ((L - w * c) / 2.0, 40.0 + (340.0 - h * c) / 2.0);
        for (y, l) in self.murs.iter().enumerate() {
            for (x, m) in l.iter().enumerate() {
                let (px, py) = (ox + x as f32 * c, oy + y as f32 * c);
                if *m {
                    t.rect(px, py, c, c, rgb(140, 120, 100));
                } else {
                    t.rect(px, py, c, c, rgb(200, 180, 140));
                }
            }
        }
        for p in &self.cibles {
            let (px, py) = (ox + p.0 as f32 * c, oy + p.1 as f32 * c);
            t.trait_(px + 8.0, py + 8.0, px + c - 8.0, py + c - 8.0, 3.0, rgb(220, 50, 50));
            t.trait_(px + c - 8.0, py + 8.0, px + 8.0, py + c - 8.0, 3.0, rgb(220, 50, 50));
        }
        for p in &self.caisses {
            let (px, py) = (ox + p.0 as f32 * c, oy + p.1 as f32 * c);
            let ok = self.cibles.contains(p);
            t.rect_rond(px + 3.0, py + 3.0, c - 6.0, c - 6.0, 3.0, if ok { rgb(120, 200, 90) } else { rgb(190, 120, 50) });
            t.cadre(px + 7.0, py + 7.0, c - 14.0, c - 14.0, 2.0, Color32::from_black_alpha(80));
        }
        let (px, py) = (ox + self.moi.0 as f32 * c + c / 2.0, oy + self.moi.1 as f32 * c + c / 2.0);
        t.rect_rond(px - c * 0.35, py - c * 0.35, c * 0.7, c * 0.7, 4.0, rgb(255, 200, 30));
        t.trait_(px + self.dir.0 as f32 * c * 0.35 - self.dir.1 as f32 * c * 0.4, py + self.dir.1 as f32 * c * 0.35 - self.dir.0 as f32 * c * 0.4, px + self.dir.0 as f32 * c * 0.35 + self.dir.1 as f32 * c * 0.4, py + self.dir.1 as f32 * c * 0.35 + self.dir.0 as f32 * c * 0.4, 4.0, gris(60));
        t.texte(320.0, 18.0, &format!("Niveau {} · {} coups · R recommence, N passe", self.niveau + 1, self.coups), 15.0, Color32::WHITE);
    }
    fn score(&self) -> i64 {
        self.score
    }
    fn fini(&self) -> bool {
        false
    }
}

// ---------------- Tir aux canards ----------------

pub struct Canards {
    canard: Option<(f32, f32, f32, f32, f32)>,
    tombe: Option<(f32, f32)>,
    cartouches: u32,
    canards: u32,
    touches: i64,
    rates: u32,
    attente: f32,
    eclair: f32,
}

impl Canards {
    pub fn new() -> Self {
        Canards { canard: None, tombe: None, cartouches: 3, canards: 0, touches: 0, rates: 0, attente: 1.0, eclair: 0.0 }
    }
}

impl Jeu for Canards {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.eclair -= dt;
        if let Some(t) = &mut self.tombe {
            t.1 += 300.0 * dt;
            if t.1 > 330.0 {
                self.tombe = None;
                self.attente = 0.8;
            }
            return;
        }
        if self.canard.is_none() {
            self.attente -= dt;
            if self.attente <= 0.0 {
                self.canards += 1;
                self.cartouches = 3;
                let v = 140.0 + self.canards as f32 * 8.0;
                let a = entre(-2.6, -0.5);
                self.canard = Some((entre(100.0, 540.0), 320.0, a.cos() * v, a.sin() * v, 6.0));
            }
            return;
        }
        let c = self.canard.as_mut().unwrap();
        c.4 -= dt;
        c.0 += c.2 * dt;
        c.1 += c.3 * dt;
        if c.0 < 20.0 || c.0 > L - 20.0 {
            c.2 = -c.2;
        }
        if c.1 < 20.0 || c.1 > 300.0 {
            c.3 = -c.3;
        }
        if rnd() < dt * 0.8 {
            let v = (c.2 * c.2 + c.3 * c.3).sqrt();
            let a = entre(-2.8, -0.3);
            c.2 = a.cos() * v;
            c.3 = a.sin() * v;
        }
        let (cx, cy) = (c.0, c.1);
        let parti = c.4 <= 0.0 || self.cartouches == 0;
        if e.clic && self.cartouches > 0 {
            self.cartouches -= 1;
            self.eclair = 0.05;
            if let Some(s) = e.souris {
                if dist((s.x, s.y), (cx, cy)) < 24.0 {
                    self.touches += 1;
                    self.tombe = Some((cx, cy));
                    self.canard = None;
                    return;
                }
            }
        }
        if parti {
            if let Some(c) = &mut self.canard {
                c.3 = -260.0;
                c.2 = 0.0;
                if c.1 < -20.0 {
                    self.canard = None;
                    self.rates += 1;
                    self.attente = 0.8;
                }
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(if self.eclair > 0.0 { Color32::WHITE } else { rgb(110, 180, 250) });
        t.rect(0.0, 300.0, L, 100.0, rgb(80, 150, 60));
        for k in 0..12 {
            let x = k as f32 * 56.0;
            t.poly(&[(x, 310.0), (x + 28.0, 260.0), (x + 56.0, 310.0)], rgb(60, 130, 50));
        }
        let dessine = |x: f32, y: f32, vx: f32, mort: bool| {
            let d = if vx < 0.0 { -1.0 } else { 1.0 };
            t.rect_rond(x - 16.0, y - 8.0, 32.0, 16.0, 8.0, rgb(120, 80, 40));
            t.rond(x + d * 16.0, y - 10.0, 8.0, rgb(30, 120, 60));
            t.poly(&[(x + d * 22.0, y - 11.0), (x + d * 30.0, y - 8.0), (x + d * 22.0, y - 6.0)], rgb(255, 180, 0));
            if !mort {
                let aile = (x * 0.1).sin() * 10.0;
                t.poly(&[(x - 6.0, y - 4.0), (x + 6.0, y - 4.0), (x, y - 18.0 - aile)], rgb(150, 100, 60));
            } else {
                t.texte(x + d * 16.0, y - 10.0, "✕", 10.0, Color32::BLACK);
            }
        };
        if let Some(c) = self.canard {
            dessine(c.0, c.1, c.2, false);
        }
        if let Some(tb) = self.tombe {
            dessine(tb.0, tb.1, 1.0, true);
        }
        for k in 0..self.cartouches {
            t.rect_rond(20.0 + k as f32 * 14.0, 370.0, 9.0, 20.0, 3.0, rgb(220, 60, 40));
        }
        t.texte(320.0, 380.0, &format!("Touchés {} · ratés {}/5", self.touches, self.rates), 16.0, Color32::WHITE);
    }
    fn score(&self) -> i64 {
        self.touches
    }
    fn fini(&self) -> bool {
        self.rates >= 5
    }
}

// ---------------- Rodéo ----------------

pub struct Rodeo {
    penche: f32,
    vp: f32,
    temps: f32,
    secousse: f32,
    tombe: bool,
}

impl Rodeo {
    pub fn new() -> Self {
        Rodeo { penche: 0.0, vp: 0.0, temps: 0.0, secousse: 0.5, tombe: false }
    }
}

impl Jeu for Rodeo {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.temps += dt;
        self.secousse -= dt;
        let force = 1.0 + self.temps / 15.0;
        if self.secousse <= 0.0 {
            self.secousse = entre(0.4, 1.2) / force.sqrt();
            self.vp += entre(-1.6, 1.6) * force;
        }
        // tendance à tomber du côté où on penche
        self.vp += self.penche * 1.0 * dt;
        let mut corr = e.solo.ax();
        if corr == 0.0 {
            if let (Some(s), true) = (e.souris, e.tenu) {
                corr = if s.x < 320.0 { -1.0 } else { 1.0 };
            }
        }
        self.vp += corr * 4.0 * dt;
        self.vp *= 0.98;
        self.penche += self.vp * dt;
        if self.penche.abs() > 1.0 {
            self.tombe = true;
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(240, 200, 140));
        t.rect(0.0, 320.0, L, 80.0, rgb(190, 140, 80));
        let saut = (self.temps * 9.0).sin().abs() * 20.0;
        let (bx, by) = (320.0, 280.0 - saut);
        let ang = (self.temps * 5.0).sin() * 0.15;
        t.rect_rond(bx - 80.0, by - 30.0, 160.0, 60.0, 25.0, rgb(90, 50, 30));
        t.rond(bx + 85.0 * ang.cos().signum(), by - 20.0, 26.0, rgb(90, 50, 30));
        t.poly(&[(bx + 70.0, by - 40.0), (bx + 60.0, by - 62.0), (bx + 80.0, by - 42.0)], gris(240));
        t.poly(&[(bx + 100.0, by - 40.0), (bx + 110.0, by - 62.0), (bx + 90.0, by - 42.0)], gris(240));
        for dx in [-60.0, -30.0, 30.0, 60.0] {
            t.rect(bx + dx, by + 25.0, 10.0, 40.0 + saut, rgb(80, 45, 25));
        }
        // cavalier qui penche
        let a = self.penche * 1.3;
        let (hx, hy) = (bx + a.sin() * 60.0, by - 30.0 - a.cos() * 60.0);
        t.trait_(bx, by - 30.0, hx, hy, 8.0, rgb(60, 90, 200));
        t.rond(hx, hy - 10.0, 11.0, rgb(250, 210, 170));
        t.rect(hx - 16.0, hy - 24.0, 32.0, 6.0, rgb(130, 80, 30));
        t.rect(hx - 9.0, hy - 34.0, 18.0, 12.0, rgb(130, 80, 30));
        t.jauge(220.0, 30.0, 200.0, 10.0, 0.5 + self.penche / 2.0, if self.penche.abs() > 0.7 { rgb(255, 60, 60) } else { rgb(80, 200, 80) });
        t.trait_(320.0, 26.0, 320.0, 44.0, 2.0, Color32::BLACK);
        t.texte(320.0, 70.0, &format!("{:.1} s", self.temps), 26.0, Color32::BLACK);
    }
    fn score(&self) -> i64 {
        (self.temps * 10.0) as i64
    }
    fn fini(&self) -> bool {
        self.tombe
    }
}

// ---------------- Tour en équilibre ----------------

pub struct TourEquilibre {
    pile: Vec<(f32, f32)>,
    bloc: (f32, f32),
    sens: f32,
    tombe: Option<(f32, f32, f32)>,
    fini: bool,
    camera: f32,
    parfaits: u32,
}

const HB: f32 = 24.0;

impl TourEquilibre {
    pub fn new() -> Self {
        TourEquilibre { pile: vec![(220.0, 200.0)], bloc: (0.0, 200.0), sens: 1.0, tombe: None, fini: false, camera: 0.0, parfaits: 0 }
    }
}

impl Jeu for TourEquilibre {
    fn maj(&mut self, dt: f32, e: &Entree) {
        if let Some(t) = &mut self.tombe {
            t.1 += 400.0 * dt;
            if t.1 > H + 400.0 {
                self.tombe = None;
            }
        }
        let v = 200.0 + self.pile.len() as f32 * 12.0;
        self.bloc.0 += self.sens * v * dt;
        if self.bloc.0 < 0.0 || self.bloc.0 + self.bloc.1 > L {
            self.sens = -self.sens;
            self.bloc.0 = self.bloc.0.clamp(0.0, L - self.bloc.1);
        }
        let hauteur = self.pile.len() as f32 * HB;
        self.camera += ((hauteur - 220.0).max(0.0) - self.camera) * (dt * 4.0).min(1.0);
        if e.clic || e.solo.action() {
            let (px, pw) = *self.pile.last().unwrap();
            let (bx, bw) = self.bloc;
            let g = bx.max(px);
            let d = (bx + bw).min(px + pw);
            if d <= g {
                self.fini = true;
                self.tombe = Some((bx, 0.0, bw));
                return;
            }
            let (nx, nw) = if (bx - px).abs() < 4.0 {
                self.parfaits += 1;
                (px, pw)
            } else {
                // le morceau qui dépasse tombe
                if bx < px {
                    self.tombe = Some((bx, 0.0, px - bx));
                } else {
                    self.tombe = Some((d, 0.0, bx + bw - d));
                }
                (g, d - g)
            };
            self.pile.push((nx, nw));
            self.bloc = (if self.sens > 0.0 { 0.0 } else { L - nw }, nw);
        }
    }
    fn dessiner(&self, t: &Toile) {
        let h = self.pile.len() as f32;
        t.fond(Color32::from_rgb((140.0 - h * 2.0).max(10.0) as u8, (190.0 - h * 3.0).max(10.0) as u8, (240.0 - h * 2.0).max(40.0) as u8));
        let base = 380.0 + self.camera;
        for (k, (x, w)) in self.pile.iter().enumerate() {
            let y = base - (k as f32 + 1.0) * HB;
            let c = Color32::from_rgb((100 + k * 23 % 155) as u8, (180 + k * 11 % 75) as u8, (120 + k * 37 % 135) as u8);
            t.rect(*x, y, *w, HB - 1.0, c);
        }
        if !self.fini {
            let y = base - (h + 1.0) * HB - 30.0;
            t.rect(self.bloc.0, y, self.bloc.1, HB - 1.0, rgb(255, 230, 120));
            t.trait_(320.0, -10.0, self.bloc.0 + self.bloc.1 / 2.0, y, 1.0, gris(60));
        }
        if let Some((x, dy, w)) = self.tombe {
            t.rect(x, base - h * HB + dy, w, HB - 1.0, rgb(255, 150, 120));
        }
        t.texte(320.0, 20.0, &format!("Hauteur {} · parfaits {}", self.pile.len() - 1, self.parfaits), 18.0, Color32::WHITE);
    }
    fn score(&self) -> i64 {
        (self.pile.len() - 1) as i64 + self.parfaits as i64
    }
    fn fini(&self) -> bool {
        self.fini
    }
}

// ---------------- Dérapage ----------------

pub struct Derapage {
    p: (f32, f32),
    v: (f32, f32),
    a: f32,
    temps: f32,
    points: f32,
    combo: f32,
    plots: Vec<(f32, f32, bool)>,
    traces: Vec<(f32, f32)>,
}

impl Derapage {
    pub fn new() -> Self {
        let mut plots = vec![];
        for k in 0..10 {
            let a = k as f32 / 10.0 * TAU;
            plots.push((320.0 + a.cos() * 90.0, 200.0 + a.sin() * 60.0, false));
        }
        for k in 0..6 {
            plots.push((90.0 + k as f32 * 92.0, 50.0, false));
            plots.push((90.0 + k as f32 * 92.0, 350.0, false));
        }
        Derapage { p: (320.0, 330.0), v: (0.0, 0.0), a: 0.0, temps: 60.0, points: 0.0, combo: 0.0, plots, traces: vec![] }
    }
}

impl Jeu for Derapage {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.temps -= dt;
        let vitesse = (self.v.0 * self.v.0 + self.v.1 * self.v.1).sqrt();
        self.a += e.solo.ax() * 3.2 * dt * (vitesse / 150.0).min(1.0);
        let (c, s) = (self.a.cos(), self.a.sin());
        if e.solo.h || e.solo.a {
            self.v.0 += c * 300.0 * dt;
            self.v.1 += s * 300.0 * dt;
        }
        if e.solo.b {
            self.v.0 *= 0.96;
            self.v.1 *= 0.96;
        }
        // adhérence : la vitesse sur le côté diminue lentement (c'est ce qui fait déraper)
        let avant = self.v.0 * c + self.v.1 * s;
        let cote = -self.v.0 * s + self.v.1 * c;
        let cote = cote * 0.97f32.powf(dt * 60.0);
        let avant = avant * 0.995f32.powf(dt * 60.0);
        self.v = (avant * c - cote * s, avant * s + cote * c);
        self.p.0 += self.v.0 * dt;
        self.p.1 += self.v.1 * dt;
        if self.p.0 < 10.0 || self.p.0 > L - 10.0 || self.p.1 < 10.0 || self.p.1 > H - 10.0 {
            self.p = (self.p.0.clamp(10.0, L - 10.0), self.p.1.clamp(10.0, H - 10.0));
            self.v = (-self.v.0 * 0.3, -self.v.1 * 0.3);
            self.combo = 0.0;
        }
        let angle_glisse = (cote.abs() / (vitesse + 1.0)).min(1.0);
        if angle_glisse > 0.3 && vitesse > 120.0 {
            self.combo += dt;
            self.points += angle_glisse * vitesse * dt * 0.1 * (1.0 + self.combo);
            self.traces.push(self.p);
            if self.traces.len() > 400 {
                self.traces.remove(0);
            }
        } else {
            self.combo = (self.combo - dt * 2.0).max(0.0);
        }
        for pl in &mut self.plots {
            if !pl.2 && dist((pl.0, pl.1), self.p) < 14.0 {
                pl.2 = true;
                self.points = (self.points - 50.0).max(0.0);
                self.combo = 0.0;
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(gris(70));
        for k in 0..8 {
            t.trait_(k as f32 * 80.0 + 40.0, 0.0, k as f32 * 80.0 + 40.0, 20.0, 2.0, Color32::WHITE);
        }
        for tr in &self.traces {
            t.rond(tr.0, tr.1, 3.0, gris(40));
        }
        for pl in &self.plots {
            if pl.2 {
                t.rond(pl.0, pl.1, 6.0, rgb(160, 90, 40));
            } else {
                t.poly(&[(pl.0 - 7.0, pl.1 + 7.0), (pl.0, pl.1 - 9.0), (pl.0 + 7.0, pl.1 + 7.0)], rgb(255, 120, 0));
            }
        }
        let (c, s) = (self.a.cos(), self.a.sin());
        let q = |l: f32, w: f32| (self.p.0 + c * l - s * w, self.p.1 + s * l + c * w);
        t.poly(&[q(16.0, 8.0), q(16.0, -8.0), q(-16.0, -8.0), q(-16.0, 8.0)], rgb(230, 40, 60));
        t.poly(&[q(8.0, 6.0), q(8.0, -6.0), q(-2.0, -6.0), q(-2.0, 6.0)], rgb(60, 60, 80));
        t.texte(320.0, 200.0, &format!("{:.0}", self.points), 28.0, Color32::from_white_alpha(120));
        if self.combo > 0.3 {
            t.texte(320.0, 230.0, &format!("Dérapage ×{:.1}", 1.0 + self.combo), 16.0, rgb(255, 220, 60));
        }
        t.texte(320.0, 386.0, &format!("{:.0} s", self.temps.max(0.0)), 16.0, Color32::WHITE);
    }
    fn score(&self) -> i64 {
        self.points as i64
    }
    fn fini(&self) -> bool {
        self.temps <= 0.0
    }
}

// ---------------- Pompier ----------------

pub struct Pompier {
    p: (f32, f32),
    eau: f32,
    feux: Vec<(f32, f32, f32)>,
    jet: Vec<(f32, f32, f32, f32, f32)>,
    temps: f32,
    eteints: i64,
    brule: f32,
}

const FENETRES: [(f32, f32); 12] = [(100.0, 80.0), (160.0, 80.0), (100.0, 150.0), (160.0, 150.0), (290.0, 60.0), (350.0, 60.0), (290.0, 130.0), (350.0, 130.0), (480.0, 90.0), (540.0, 90.0), (480.0, 160.0), (540.0, 160.0)];

impl Pompier {
    pub fn new() -> Self {
        Pompier { p: (320.0, 340.0), eau: 1.0, feux: vec![], jet: vec![], temps: 0.0, eteints: 0, brule: 0.0 }
    }
}

impl Jeu for Pompier {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.temps += dt;
        self.p.0 = (self.p.0 + e.solo.ax() * 220.0 * dt).clamp(20.0, L - 20.0);
        if rnd() < dt * (0.4 + self.temps / 60.0) {
            let f = FENETRES[de(12)];
            if !self.feux.iter().any(|x| x.0 == f.0 && x.1 == f.1) {
                self.feux.push((f.0, f.1, 0.2));
            }
        }
        for f in &mut self.feux {
            f.2 = (f.2 + dt * 0.06).min(1.0);
        }
        // un gros feu s'étend
        let mut nouveaux = vec![];
        for f in &self.feux {
            if f.2 > 0.8 && rnd() < dt * 0.15 {
                let k = de(12);
                nouveaux.push((FENETRES[k].0, FENETRES[k].1, 0.2));
            }
        }
        for n in nouveaux {
            if !self.feux.iter().any(|x| x.0 == n.0 && x.1 == n.1) {
                self.feux.push(n);
            }
        }
        if dist(self.p, (600.0, 350.0)) < 40.0 {
            self.eau = (self.eau + dt * 0.6).min(1.0);
        }
        if e.tenu && self.eau > 0.0 {
            if let Some(s) = e.souris {
                let (dx, dy) = (s.x - self.p.0, s.y - (self.p.1 - 20.0));
                let n = (dx * dx + dy * dy).sqrt().max(1.0);
                self.jet.push((self.p.0, self.p.1 - 20.0, dx / n * 450.0 + entre(-20.0, 20.0), dy / n * 450.0 + entre(-20.0, 20.0), 0.8));
                self.eau -= dt * 0.15;
            }
        }
        for g in &mut self.jet {
            g.3 += 200.0 * dt;
            g.0 += g.2 * dt;
            g.1 += g.3 * dt;
            g.4 -= dt;
            for f in &mut self.feux {
                if dans(g.0, g.1, f.0 - 25.0, f.1 - 30.0, 50.0, 55.0) {
                    f.2 -= 0.04;
                    g.4 = 0.0;
                }
            }
        }
        self.jet.retain(|g| g.4 > 0.0);
        let avant = self.feux.len();
        self.feux.retain(|f| f.2 > 0.0);
        self.eteints += (avant - self.feux.len()) as i64;
        self.brule += self.feux.iter().map(|f| f.2).sum::<f32>() * dt * 0.02;
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(40, 40, 70));
        t.rect(0.0, 360.0, L, 40.0, gris(80));
        t.rect(70.0, 50.0, 150.0, 310.0, rgb(150, 90, 70));
        t.rect(260.0, 30.0, 150.0, 330.0, rgb(130, 120, 110));
        t.rect(450.0, 60.0, 150.0, 300.0, rgb(160, 130, 90));
        for f in FENETRES {
            t.rect(f.0 - 20.0, f.1 - 22.0, 40.0, 44.0, rgb(250, 240, 190));
        }
        for f in &self.feux {
            let h = 20.0 + f.2 * 40.0;
            let flic = (self.temps * 12.0 + f.0).sin() * 4.0;
            t.poly(&[(f.0 - 22.0, f.1 + 20.0), (f.0 + flic, f.1 + 20.0 - h), (f.0 + 22.0, f.1 + 20.0)], rgb(255, 110, 0));
            t.poly(&[(f.0 - 12.0, f.1 + 20.0), (f.0 - flic, f.1 + 20.0 - h * 0.6), (f.0 + 12.0, f.1 + 20.0)], rgb(255, 220, 60));
        }
        for g in &self.jet {
            t.rond(g.0, g.1, 3.0, rgb(120, 200, 255));
        }
        t.rect_rond(590.0, 330.0, 20.0, 30.0, 4.0, rgb(40, 110, 230));
        let (x, y) = self.p;
        t.rect_rond(x - 10.0, y - 30.0, 20.0, 30.0, 5.0, rgb(220, 40, 40));
        t.rond(x, y - 38.0, 8.0, rgb(250, 210, 170));
        t.rect(x - 10.0, y - 48.0, 20.0, 6.0, rgb(255, 210, 0));
        t.texte_g(10.0, 380.0, "Eau", 14.0, Color32::WHITE);
        t.jauge(45.0, 374.0, 120.0, 12.0, self.eau, rgb(60, 150, 255));
        t.texte_g(200.0, 380.0, "Dégâts", 14.0, Color32::WHITE);
        t.jauge(260.0, 374.0, 120.0, 12.0, self.brule, rgb(255, 80, 40));
    }
    fn score(&self) -> i64 {
        self.eteints * 10
    }
    fn fini(&self) -> bool {
        self.brule >= 1.0
    }
}

// ---------------- Livreur de pizzas ----------------

pub struct Livreur {
    p: (f32, f32),
    pizzas: u32,
    commande: Option<(usize, f32)>,
    voitures: Vec<(f32, f32, f32, f32)>,
    temps: f32,
    livrees: i64,
    tombe: f32,
    retards: u32,
}

const RUES_X: [f32; 4] = [80.0, 240.0, 400.0, 560.0];
const RUES_Y: [f32; 3] = [70.0, 200.0, 330.0];

fn maison(k: usize) -> (f32, f32) {
    let col = k % 3;
    let lig = k / 3;
    (160.0 + col as f32 * 160.0, 135.0 + lig as f32 * 130.0)
}

impl Livreur {
    pub fn new() -> Self {
        let mut voitures = vec![];
        for k in 0..3 {
            voitures.push((0.0 + k as f32 * 200.0, RUES_Y[k], if k % 2 == 0 { 140.0 } else { -140.0 }, 0.0));
        }
        for k in 0..2 {
            voitures.push((RUES_X[1 + k], 0.0 + k as f32 * 200.0, 0.0, if k % 2 == 0 { 120.0 } else { -120.0 }));
        }
        Livreur { p: (80.0, 330.0), pizzas: 0, commande: None, voitures, temps: 120.0, livrees: 0, tombe: 0.0, retards: 0 }
    }
    fn sur_rue(x: f32, y: f32) -> bool {
        RUES_X.iter().any(|r| (x - r).abs() < 18.0) || RUES_Y.iter().any(|r| (y - r).abs() < 18.0)
    }
}

impl Jeu for Livreur {
    fn maj(&mut self, dt: f32, e: &Entree) {
        self.temps -= dt;
        self.tombe -= dt;
        if self.tombe <= 0.0 {
            let (nx, ny) = (self.p.0 + e.solo.ax() * 170.0 * dt, self.p.1 + e.solo.ay() * 170.0 * dt);
            if Self::sur_rue(nx, self.p.1) {
                self.p.0 = nx.clamp(10.0, L - 10.0);
            }
            if Self::sur_rue(self.p.0, ny) {
                self.p.1 = ny.clamp(10.0, H - 10.0);
            }
        }
        if dist(self.p, (80.0, 330.0)) < 25.0 && self.pizzas < 3 {
            self.pizzas = 3;
        }
        if self.commande.is_none() {
            self.commande = Some((de(6), 25.0));
        }
        if let Some((k, reste)) = &mut self.commande {
            *reste -= dt;
            let m = maison(*k);
            if self.pizzas > 0 && dist(self.p, m) < 55.0 {
                self.pizzas -= 1;
                self.livrees += 1 + (*reste / 5.0) as i64;
                self.commande = None;
            } else if *reste <= 0.0 {
                self.retards += 1;
                self.commande = None;
            }
        }
        for v in &mut self.voitures {
            v.0 = (v.0 + v.2 * dt).rem_euclid(L + 60.0);
            v.1 = (v.1 + v.3 * dt).rem_euclid(H + 60.0);
            if self.tombe <= 0.0 && dist((v.0 - 30.0, v.1 - 30.0), self.p) < 22.0 {
                self.tombe = 1.5;
                self.pizzas = self.pizzas.saturating_sub(1);
            }
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(100, 170, 90));
        for r in RUES_X {
            t.rect(r - 18.0, 0.0, 36.0, H, gris(90));
        }
        for r in RUES_Y {
            t.rect(0.0, r - 18.0, L, 36.0, gris(90));
        }
        for k in 0..6 {
            let (x, y) = maison(k);
            let cible = self.commande.is_some_and(|c| c.0 == k);
            let clignote = cible && (self.temps * 4.0) as i32 % 2 == 0;
            t.rect(x - 30.0, y - 20.0, 60.0, 40.0, if clignote { rgb(255, 230, 90) } else { rgb(220, 200, 170) });
            t.poly(&[(x - 36.0, y - 20.0), (x, y - 44.0), (x + 36.0, y - 20.0)], rgb(180, 60, 50));
        }
        t.rect_rond(55.0, 345.0, 50.0, 36.0, 6.0, rgb(230, 70, 40));
        t.texte(80.0, 363.0, "🍕", 18.0, Color32::WHITE);
        for v in &self.voitures {
            let (x, y) = (v.0 - 30.0, v.1 - 30.0);
            if v.2 != 0.0 {
                t.rect_rond(x - 18.0, y - 9.0, 36.0, 18.0, 4.0, rgb(60, 100, 220));
            } else {
                t.rect_rond(x - 9.0, y - 18.0, 18.0, 36.0, 4.0, rgb(240, 200, 40));
            }
        }
        let (x, y) = self.p;
        let c = if self.tombe > 0.0 { gris(150) } else { rgb(255, 90, 150) };
        t.cercle(x - 7.0, y + 6.0, 5.0, 2.0, gris(20));
        t.cercle(x + 7.0, y + 6.0, 5.0, 2.0, gris(20));
        t.rond(x, y - 4.0, 7.0, c);
        for k in 0..self.pizzas {
            t.rect(x - 8.0, y - 18.0 - k as f32 * 4.0, 16.0, 3.0, rgb(230, 180, 90));
        }
        let reste = self.commande.map(|c| c.1).unwrap_or(0.0);
        t.texte(320.0, 14.0, &format!("{:.0} s · livrées {} · pizza chaude encore {:.0} s · en retard {}/3", self.temps.max(0.0), self.livrees, reste, self.retards), 13.0, Color32::WHITE);
    }
    fn score(&self) -> i64 {
        self.livrees
    }
    fn fini(&self) -> bool {
        self.temps <= 0.0 || self.retards >= 3
    }
}

// ---------------- Duel de cow-boys ----------------

pub struct Duel {
    attente: f32,
    feu: f32,
    resultat: Option<String>,
    victoires: [u32; 2],
    reflexe_ordi: f32,
    a_deux: bool,
    meilleur: f32,
    pause: f32,
    manche: u32,
    gagnant: Option<usize>,
}

impl Duel {
    pub fn new() -> Self {
        Duel { attente: entre(2.0, 5.0), feu: -1.0, resultat: None, victoires: [0; 2], reflexe_ordi: 0.6, a_deux: false, meilleur: 9.0, pause: 0.0, manche: 1, gagnant: None }
    }
    fn fin_manche(&mut self, gagnant: usize, texte: String) {
        self.victoires[gagnant] += 1;
        self.gagnant = Some(gagnant);
        self.resultat = Some(texte);
        self.pause = 2.0;
        if gagnant == 0 && !self.a_deux {
            self.reflexe_ordi = (self.reflexe_ordi * 0.88).max(0.22);
        }
    }
}

impl Jeu for Duel {
    fn maj(&mut self, dt: f32, e: &Entree) {
        if e.j2.action() {
            self.a_deux = true;
        }
        if self.pause > 0.0 {
            self.pause -= dt;
            if self.pause <= 0.0 {
                self.manche += 1;
                self.attente = entre(2.0, 5.0);
                self.feu = -1.0;
                self.resultat = None;
                self.gagnant = None;
            }
            return;
        }
        let j1 = e.j1.action() || e.clic;
        let j2 = self.a_deux && e.j2.action();
        if self.feu < 0.0 {
            self.attente -= dt;
            if j1 {
                self.fin_manche(1, "Trop tôt, joueur 1 ! Faute.".into());
                return;
            }
            if j2 {
                self.fin_manche(0, "Trop tôt, joueur 2 ! Faute.".into());
                return;
            }
            if self.attente <= 0.0 {
                self.feu = 0.0;
            }
            return;
        }
        self.feu += dt;
        if j1 {
            self.meilleur = self.meilleur.min(self.feu);
            self.fin_manche(0, format!("Joueur 1 dégaine en {:.0} ms !", self.feu * 1000.0));
        } else if j2 {
            self.fin_manche(1, format!("Joueur 2 dégaine en {:.0} ms !", self.feu * 1000.0));
        } else if !self.a_deux && self.feu >= self.reflexe_ordi {
            self.fin_manche(1, format!("L'ordi dégaine en {:.0} ms…", self.reflexe_ordi * 1000.0));
        }
    }
    fn dessiner(&self, t: &Toile) {
        t.fond(rgb(250, 180, 100));
        t.rond(320.0, 230.0, 60.0, rgb(255, 120, 60));
        t.rect(0.0, 250.0, L, 150.0, rgb(210, 160, 100));
        for (k, x) in [(0usize, 140.0f32), (1, 500.0)] {
            let perdu = self.gagnant.is_some_and(|g| g != k);
            let couleur = [rgb(60, 60, 120), rgb(120, 40, 40)][k];
            if perdu {
                t.rect_rond(x - 40.0, 300.0, 80.0, 18.0, 6.0, couleur);
                t.rond(x + if k == 0 { -46.0 } else { 46.0 }, 306.0, 10.0, rgb(240, 200, 160));
            } else {
                t.rect_rond(x - 14.0, 240.0, 28.0, 60.0, 6.0, couleur);
                t.rond(x, 228.0, 11.0, rgb(240, 200, 160));
                t.rect(x - 22.0, 214.0, 44.0, 5.0, rgb(110, 70, 30));
                t.rect(x - 12.0, 202.0, 24.0, 14.0, rgb(110, 70, 30));
                let sens = if k == 0 { 1.0 } else { -1.0 };
                if self.gagnant == Some(k) {
                    t.trait_(x, 255.0, x + sens * 36.0, 250.0, 4.0, gris(40));
                }
            }
        }
        if self.feu >= 0.0 && self.resultat.is_none() {
            t.texte(320.0, 100.0, "FEU !", 60.0, rgb(200, 0, 0));
        } else if self.resultat.is_none() {
            t.texte(320.0, 100.0, "Attends…", 30.0, rgb(80, 40, 20));
        }
        if let Some(r) = &self.resultat {
            t.texte(320.0, 100.0, r, 24.0, rgb(60, 20, 10));
        }
        let adv = if self.a_deux { "Joueur 2" } else { "Ordi" };
        t.texte(320.0, 30.0, &format!("Joueur 1 {} - {} {} · manche {}/9", self.victoires[0], self.victoires[1], adv, self.manche), 16.0, Color32::BLACK);
        if self.meilleur < 9.0 {
            t.texte(320.0, 380.0, &format!("Ton meilleur réflexe : {:.0} ms", self.meilleur * 1000.0), 14.0, Color32::BLACK);
        }
    }
    fn score(&self) -> i64 {
        self.victoires[0] as i64 * 100 + if self.meilleur < 9.0 { (1000.0 - self.meilleur * 1000.0).max(0.0) as i64 / 10 } else { 0 }
    }
    fn fini(&self) -> bool {
        self.victoires[0] >= 5 || self.victoires[1] >= 5
    }
}

